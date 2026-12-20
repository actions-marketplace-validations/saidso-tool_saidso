//! Saves a Gemini share page's text, every URL in it, and its SHA-256; warns on duplicates.
//!
//! Usage (from the project folder): `cargo run --release --bin save-share -- <share-url> <name>`
//!   e.g. `cargo run --release --bin save-share -- https://share.gemini.google/... r12`
//!
//! Writes docs/research/reports/<name>/saved.md (the page text as is) and urls.txt beside it, and
//! appends to docs/research/reports/hashes.tsv. Then make the readable copy:
//!   `cargo run --release --bin readable-report -- docs/research/reports/<name>/saved.md docs/research/reports/<name>/report.md`
//!
//! Read-only: opens the public share page in headless system Chrome (over the DevTools
//! protocol, with a fresh throwaway profile), no sign-in, never clicks or posts. It waits
//! for the page to load and the network to go idle (90 s at most), then 3 s more, and
//! reads `document.body.innerText` and every link's `href`.

use std::collections::{HashSet, VecDeque};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode, Stdio};
use std::sync::LazyLock;
use std::thread;
use std::time::{Duration, Instant};

use regex::Regex;
use research_tools::{is_page_shell, js, research_dir};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tungstenite::{Message, WebSocket};

/// Chrome's executable: `CHROME_PATH` if set, else the usual install location for this system.
fn chrome_path() -> String {
    if let Some(p) = std::env::var_os("CHROME_PATH").filter(|p| !p.is_empty()) {
        return p.to_string_lossy().into_owned();
    }
    if cfg!(windows) {
        r"C:\Program Files\Google\Chrome\Application\chrome.exe".to_string()
    } else if cfg!(target_os = "macos") {
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome".to_string()
    } else {
        "google-chrome".to_string()
    }
}
/// The switches of Playwright's headless Chrome that affect how a page loads and renders.
const CHROME_SWITCHES: &[&str] = &[
    "--headless",
    "--hide-scrollbars",
    "--mute-audio",
    "--blink-settings=primaryHoverType=2,availableHoverTypes=2,primaryPointerType=4,availablePointerTypes=4",
    "--window-size=1280,720",
    "--disable-background-networking",
    "--disable-background-timer-throttling",
    "--disable-backgrounding-occluded-windows",
    "--disable-renderer-backgrounding",
    "--disable-back-forward-cache",
    "--disable-component-update",
    "--disable-default-apps",
    "--disable-extensions",
    "--disable-popup-blocking",
    "--disable-sync",
    "--force-color-profile=srgb",
    "--no-default-browser-check",
    "--no-first-run",
    "--password-store=basic",
    "--remote-debugging-port=0",
];
const NAVIGATION_TIMEOUT: Duration = Duration::from_secs(90);
const SETTLE: Duration = Duration::from_secs(3);
const STARTUP_TIMEOUT: Duration = Duration::from_secs(30);
const CALL_TIMEOUT: Duration = Duration::from_secs(30);

/// Headless Chrome with a throwaway profile; killed and cleaned up when dropped.
struct Chrome {
    process: Child,
    profile: PathBuf,
}

impl Chrome {
    /// Starts Chrome and returns it with the port of its DevTools endpoint and the
    /// browser target's path.
    fn launch() -> Result<(Chrome, u16, String), String> {
        let profile = std::env::temp_dir().join(format!("save-share-{}", std::process::id()));
        fs::create_dir_all(&profile).map_err(|e| format!("{}: {e}", profile.display()))?;
        let process = Command::new(chrome_path())
            .args(CHROME_SWITCHES)
            .arg(format!("--user-data-dir={}", profile.display()))
            .arg("about:blank")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("{}: {e}", chrome_path()))?;
        let chrome = Chrome { process, profile };
        // Chrome writes the port it picked and the browser target's path here.
        let port_file = chrome.profile.join("DevToolsActivePort");
        let started = Instant::now();
        loop {
            if let Ok(text) = fs::read_to_string(&port_file) {
                let mut lines = text.lines();
                if let (Some(Ok(port)), Some(path)) = (lines.next().map(str::parse), lines.next()) {
                    return Ok((chrome, port, path.to_string()));
                }
            }
            if started.elapsed() > STARTUP_TIMEOUT {
                return Err("Chrome did not open its DevTools port".to_string());
            }
            thread::sleep(Duration::from_millis(100));
        }
    }
}

impl Drop for Chrome {
    fn drop(&mut self) {
        let closed_at = Instant::now();
        while matches!(self.process.try_wait(), Ok(None)) && closed_at.elapsed() < Duration::from_secs(5) {
            thread::sleep(Duration::from_millis(100));
        }
        self.process.kill().ok();
        self.process.wait().ok();
        // Chrome's helpers may hold profile files for a moment after it exits.
        for _ in 0..20 {
            if fs::remove_dir_all(&self.profile).is_ok() || !self.profile.exists() {
                break;
            }
            thread::sleep(Duration::from_millis(250));
        }
    }
}

/// A DevTools protocol connection to the browser.
struct DevTools {
    socket: WebSocket<TcpStream>,
    next_id: u64,
    /// Events that arrived while waiting for a command's reply.
    events: VecDeque<Value>,
}

impl DevTools {
    fn connect(port: u16, path: &str) -> Result<DevTools, String> {
        let stream = TcpStream::connect(("127.0.0.1", port)).map_err(|e| format!("DevTools: {e}"))?;
        let (socket, _) = tungstenite::client(format!("ws://127.0.0.1:{port}{path}"), stream)
            .map_err(|e| format!("DevTools: {e}"))?;
        Ok(DevTools {
            socket,
            next_id: 0,
            events: VecDeque::new(),
        })
    }

    /// The next message, waiting until `deadline` at most.
    fn receive(&mut self, deadline: Instant) -> Result<Option<Value>, String> {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Ok(None);
        }
        self.socket
            .get_ref()
            .set_read_timeout(Some(left))
            .map_err(|e| e.to_string())?;
        match self.socket.read() {
            Ok(Message::Text(text)) => serde_json::from_str(&text).map(Some).map_err(|e| e.to_string()),
            Ok(_) => Ok(Some(Value::Null)),
            Err(tungstenite::Error::Io(e))
                if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) =>
            {
                Ok(None)
            }
            Err(e) => Err(format!("DevTools: {e}")),
        }
    }

    /// Sends a command (to a page session if given) and returns its result.
    fn call(&mut self, method: &str, params: Value, session: Option<&str>) -> Result<Value, String> {
        self.next_id += 1;
        let id = self.next_id;
        let mut command = json!({ "id": id, "method": method, "params": params });
        if let Some(session) = session {
            command["sessionId"] = json!(session);
        }
        self.socket
            .send(Message::text(command.to_string()))
            .map_err(|e| format!("DevTools: {e}"))?;
        let deadline = Instant::now() + CALL_TIMEOUT;
        loop {
            let message = self.receive(deadline)?.ok_or_else(|| format!("{method}: no reply"))?;
            if message["id"] == id {
                if let Some(error) = message.get("error") {
                    return Err(format!("{method}: {error}"));
                }
                return Ok(message["result"].clone());
            }
            if message.get("method").is_some() {
                self.events.push_back(message);
            }
        }
    }

    /// The next event, buffered ones first.
    fn event(&mut self, deadline: Instant) -> Result<Option<Value>, String> {
        if let Some(event) = self.events.pop_front() {
            return Ok(Some(event));
        }
        loop {
            match self.receive(deadline)? {
                Some(message) if message.get("method").is_some() => return Ok(Some(message)),
                Some(_) => {}
                None => return Ok(None),
            }
        }
    }
}

/// Opens `url` in a 1280x720 page and waits as Playwright's `goto(url, { waitUntil:
/// "networkidle" })` then `waitForTimeout(3000)` do; returns the page text and link
/// targets.
fn read_page(url: &str) -> Result<(String, Vec<String>), String> {
    let (_chrome, port, path) = Chrome::launch()?;
    let mut devtools = DevTools::connect(port, &path)?;
    let target = devtools.call("Target.createTarget", json!({ "url": "about:blank" }), None)?;
    let attached = devtools.call(
        "Target.attachToTarget",
        json!({ "targetId": target["targetId"], "flatten": true }),
        None,
    )?;
    let session = attached["sessionId"].as_str().ok_or("no DevTools session")?.to_string();
    let session = Some(session.as_str());
    devtools.call("Page.enable", json!({}), session)?;
    devtools.call("Page.setLifecycleEventsEnabled", json!({ "enabled": true }), session)?;
    devtools.call(
        "Emulation.setDeviceMetricsOverride",
        json!({
            "mobile": false, "width": 1280, "height": 720, "screenWidth": 1280, "screenHeight": 720,
            "deviceScaleFactor": 1, "screenOrientation": { "angle": 0, "type": "landscapePrimary" }
        }),
        session,
    )?;
    let navigation = devtools.call("Page.navigate", json!({ "url": url }), session)?;
    if let Some(error) = navigation["errorText"].as_str().filter(|e| !e.is_empty()) {
        return Err(format!("page.goto: {error} at {url}"));
    }
    // Wait until the main frame's current document has fired "load" and gone network-idle
    // (no requests for 500 ms). A new document (e.g. a client-side redirect) starts over.
    let deadline = Instant::now() + NAVIGATION_TIMEOUT;
    let mut committed = false;
    let mut reached: HashSet<String> = HashSet::new();
    while !(reached.contains("load") && reached.contains("networkIdle")) {
        let event = devtools
            .event(deadline)?
            .ok_or_else(|| format!("page.goto: Timeout {}ms exceeded.", NAVIGATION_TIMEOUT.as_millis()))?;
        let params = &event["params"];
        if event["method"] != "Page.lifecycleEvent" || params["frameId"] != navigation["frameId"] {
            continue;
        }
        let name = params["name"].as_str().unwrap_or_default();
        if name == "init" {
            committed |= params["loaderId"] == navigation["loaderId"];
            reached.clear();
        } else if committed {
            reached.insert(name.to_string());
        }
    }
    thread::sleep(SETTLE);
    let evaluate = |devtools: &mut DevTools, expression: &str| -> Result<Value, String> {
        let reply = devtools.call(
            "Runtime.evaluate",
            json!({ "expression": expression, "returnByValue": true }),
            session,
        )?;
        if let Some(exception) = reply.get("exceptionDetails") {
            return Err(format!("page.evaluate: {exception}"));
        }
        Ok(reply["result"]["value"].clone())
    };
    let text = evaluate(&mut devtools, "document.body.innerText")?
        .as_str()
        .ok_or("page text is not a string")?
        .to_string();
    let hrefs = evaluate(
        &mut devtools,
        r#"[...document.querySelectorAll("a[href]")].map((a) => a.href)"#,
    )?;
    let hrefs = hrefs
        .as_array()
        .ok_or("links are not a list")?
        .iter()
        .map(|h| h.as_str().unwrap_or_default().to_string())
        .collect();
    devtools.call("Browser.close", json!({}), None).ok();
    Ok((text, hrefs))
}

/// The distinct URLs in the page text, then the distinct http(s) link targets that are not
/// page-shell links, each without trailing punctuation.
fn distinct_urls(text: &str, hrefs: &[String]) -> Vec<String> {
    static IN_TEXT: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(&format!(r#"https?://[^{}`'"<>)\]]+"#, js::SPACE_CLASS)).unwrap());
    let clean = |u: &str| u.trim_end_matches(['.', ',', ';', ':']).to_string();
    let in_text = IN_TEXT.find_iter(text).map(|m| clean(m.as_str()));
    let linked = hrefs
        .iter()
        .map(|h| clean(h))
        .filter(|u| (u.starts_with("http:") || u.starts_with("https:")) && !is_page_shell(u));
    let mut seen = HashSet::new();
    in_text.chain(linked).filter(|u| seen.insert(u.clone())).collect()
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

fn run(args: &[String]) -> Result<(), String> {
    let reports = research_dir()?.join("reports");
    let [url, name, ..] = args else {
        return Err("Usage: cargo run --release --bin save-share -- <share-url> <name>".to_string());
    };
    if url.is_empty() || name.is_empty() {
        return Err("Usage: cargo run --release --bin save-share -- <share-url> <name>".to_string());
    }
    // One folder per run: saved.md, urls.txt, and later the readable report.md.
    let run_dir = reports.join(name);
    if run_dir.exists() {
        return Err(format!("{} already exists; pick another name.", run_dir.display()));
    }
    fs::create_dir_all(&run_dir).map_err(|e| format!("{}: {e}", run_dir.display()))?;
    let out_md = run_dir.join("saved.md");

    let (text, hrefs) = read_page(url)?;
    let urls = distinct_urls(&text, &hrefs);
    write(&out_md, &text)?;
    write(&run_dir.join("urls.txt"), &urls.join("\n"))?;

    // Hash after normalising whitespace, so re-renders of the same report still match.
    static SPACES: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!("[{}]+", js::SPACE_CLASS)).unwrap());
    let normalised = SPACES.replace_all(&text, " ");
    let sha: String = Sha256::digest(js::trim(&normalised).as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let hash_file = reports.join("hashes.tsv");
    let prior = fs::read(&hash_file)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default();
    let duplicate = prior
        .split('\n')
        .filter(|l| !l.is_empty())
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .find(|fields| fields.get(1) == Some(&sha.as_str()));
    let saved_at = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%S%.3fZ");
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(&hash_file)
        .and_then(|mut f| f.write_all(format!("{name}\t{sha}\t{saved_at}\t{url}\n").as_bytes()))
        .map_err(|e| format!("{}: {e}", hash_file.display()))?;

    println!(
        "{} chars, {} distinct URLs, sha256 {}…",
        js::length(&text),
        urls.len(),
        &sha[..16]
    );
    if let Some(fields) = duplicate {
        println!(
            "DUPLICATE: identical to {} (saved {})",
            fields[0],
            fields.get(2).copied().unwrap_or("undefined")
        );
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
