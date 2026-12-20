//! Prints an HTML file to PDF with headless system Chrome over the DevTools protocol.
//!
//! This replaces the Playwright call of the Node version and reproduces what Playwright 1.65 sent:
//! the same Chrome switches, the same page setup (1280x720 viewport, Windows default fonts, emulated
//! media), a wait for the page's load event, and the same `Page.printToPDF` parameters.

use std::fs;
use std::io::ErrorKind;
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use serde_json::{Value, json};
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Message, WebSocket};

use crate::Result;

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

/// The switches Playwright 1.65 passes to Chrome for a headless launch.
const CHROME_SWITCHES: &[&str] = &[
    "--disable-field-trial-config",
    "--disable-background-networking",
    "--disable-background-timer-throttling",
    "--disable-backgrounding-occluded-windows",
    "--disable-back-forward-cache",
    "--disable-breakpad",
    "--disable-component-extensions-with-background-pages",
    "--disable-component-update",
    "--no-default-browser-check",
    "--disable-default-apps",
    "--disable-dev-shm-usage",
    "--disable-edgeupdater",
    "--disable-extensions",
    "--disable-features=AvoidUnnecessaryBeforeUnloadCheckSync,DestroyProfileOnBrowserClose,HttpsUpgrades,\
     HttpsFirstBalancedModeAutoEnable,LensOverlay,MediaRouter,PaintHolding,ThirdPartyStoragePartitioning,\
     AvoidCorsURLLoaderRestartOnRedirect,TcpPortRandomizationWin,OptimizationHints,NetworkTimeServiceQuerying,\
     AimEnabled,PreconnectToSearch,msForceBrowserSignIn,msEdgeUpdateLaunchServicesPreferredVersion",
    "--enable-features=CDPScreenshotNewSurface,SkipListAccountsWithoutGaiaCookies",
    "--allow-pre-commit-input",
    "--disable-hang-monitor",
    "--disable-ipc-flooding-protection",
    "--disable-popup-blocking",
    "--disable-prompt-on-repost",
    "--disable-renderer-backgrounding",
    "--disable-updater-scheduler",
    "--force-color-profile=srgb",
    "--metrics-recording-only",
    "--no-first-run",
    "--password-store=basic",
    "--use-mock-keychain",
    "--no-service-autorun",
    "--disable-search-engine-choice-screen",
    "--unsafely-disable-devtools-self-xss-warnings",
    "--enable-unsafe-swiftshader",
    "--edge-skip-compat-layer-relaunch",
    "--disable-stack-profiler",
    "--disable-infobars",
    "--disable-sync",
    "--do-not-de-elevate",
    "--headless",
    "--hide-scrollbars",
    "--mute-audio",
    "--blink-settings=primaryHoverType=2,availableHoverTypes=2,primaryPointerType=4,availablePointerTypes=4",
    "--no-sandbox",
    "--remote-debugging-port=0",
    // Chrome writes its user agent into the PDF's Creator field; a neutral one keeps the builder's
    // operating system and browser version out of published PDFs.
    "--user-agent=saidso build-paper",
];

/// How long to wait for Chrome to start, and for any one DevTools reply or event.
const TIMEOUT: Duration = Duration::from_secs(60);

/// Page header and footer, as HTML templates (Chrome fills in elements such as `<span class="pageNumber">`).
pub struct HeaderFooter<'a> {
    pub header: &'a str,
    pub footer: &'a str,
}

/// Prints `html` to `pdf`: A4, 22 mm margins (20 mm at the bottom), backgrounds printed, with the given
/// header and footer.
pub fn print_to_pdf(html: &Path, pdf: &Path, templates: &HeaderFooter) -> Result<()> {
    let chrome = Chrome::launch()?;
    let mut cdp = Cdp::connect(&chrome.endpoint()?)?;
    let result = print_page(&mut cdp, html, templates);
    // Chrome may drop the connection before it answers; it is killed below if it doesn't exit.
    let _ = cdp.send(None, "Browser.close", json!({}));
    chrome.close();
    fs::write(pdf, result?).map_err(|e| format!("{}: {e}", pdf.display()))
}

fn print_page(cdp: &mut Cdp, html: &Path, templates: &HeaderFooter) -> Result<Vec<u8>> {
    let target = cdp.call(None, "Target.createTarget", json!({ "url": "about:blank" }))?;
    let attached = cdp.call(
        None,
        "Target.attachToTarget",
        json!({ "targetId": target["targetId"], "flatten": true }),
    )?;
    let session = attached["sessionId"]
        .as_str()
        .ok_or("Chrome gave no session id")?
        .to_string();
    let session = Some(session.as_str());
    cdp.call(session, "Page.enable", json!({}))?;
    cdp.call(
        session,
        "Emulation.setFocusEmulationEnabled",
        json!({ "enabled": true }),
    )?;
    cdp.call(
        session,
        "Emulation.setDeviceMetricsOverride",
        json!({
            "mobile": false, "width": 1280, "height": 720, "screenWidth": 1280, "screenHeight": 720,
            "deviceScaleFactor": 1, "screenOrientation": { "angle": 0, "type": "landscapePrimary" },
            "dontSetVisibleSize": false
        }),
    )?;
    cdp.call(session, "Page.setFontFamilies", windows_font_families())?;
    cdp.call(
        session,
        "Emulation.setEmulatedMedia",
        json!({ "media": "", "features": [
            { "name": "prefers-color-scheme", "value": "light" },
            { "name": "prefers-reduced-motion", "value": "no-preference" },
            { "name": "forced-colors", "value": "none" },
            { "name": "prefers-contrast", "value": "no-preference" }
        ] }),
    )?;

    cdp.events.clear();
    let navigation = cdp.call(session, "Page.navigate", json!({ "url": file_url(html) }))?;
    if let Some(error) = navigation["errorText"].as_str() {
        return Err(format!("could not open {}: {error}", html.display()));
    }
    cdp.wait_for_event(session, "Page.loadEventFired")?;

    // Playwright's A4 size in inches, and its millimetre conversion (3.78 px per mm, 96 px per inch).
    let mm = |v: f64| v * 3.78 / 96.0;
    let printed = cdp.call(
        session,
        "Page.printToPDF",
        json!({
            "transferMode": "ReturnAsStream",
            "landscape": false,
            "displayHeaderFooter": true,
            "headerTemplate": templates.header,
            "footerTemplate": templates.footer,
            "printBackground": true,
            "scale": 1,
            "paperWidth": 8.27,
            "paperHeight": 11.7,
            "marginTop": mm(22.0),
            "marginBottom": mm(20.0),
            "marginLeft": mm(22.0),
            "marginRight": mm(22.0),
            "pageRanges": "",
            "preferCSSPageSize": false,
            "generateTaggedPDF": false,
            "generateDocumentOutline": false
        }),
    )?;
    let handle = printed["stream"].clone();
    let mut bytes = Vec::new();
    loop {
        let chunk = cdp.call(session, "IO.read", json!({ "handle": handle }))?;
        let data = chunk["data"].as_str().unwrap_or("");
        if chunk["base64Encoded"].as_bool() == Some(true) {
            bytes.extend(BASE64.decode(data).map_err(|e| format!("PDF stream: {e}"))?);
        } else {
            bytes.extend(data.as_bytes());
        }
        if chunk["eof"].as_bool() == Some(true) {
            break;
        }
    }
    cdp.call(session, "IO.close", json!({ "handle": handle }))?;
    Ok(bytes)
}

/// The default font families Playwright sets for headless Chrome on Windows.
fn windows_font_families() -> Value {
    json!({
        "fontFamilies": {
            "standard": "Times New Roman", "fixed": "Consolas", "serif": "Times New Roman",
            "sansSerif": "Arial", "cursive": "Comic Sans MS", "fantasy": "Impact"
        },
        "forScripts": [
            { "script": "cyrl", "fontFamilies": {
                "standard": "Times New Roman", "fixed": "Courier New", "serif": "Times New Roman", "sansSerif": "Arial" } },
            { "script": "arab", "fontFamilies": { "fixed": "Courier New", "sansSerif": "Segoe UI" } },
            { "script": "grek", "fontFamilies": {
                "standard": "Times New Roman", "fixed": "Courier New", "serif": "Times New Roman", "sansSerif": "Arial" } },
            { "script": "jpan", "fontFamilies": {
                "standard": ",Meiryo,Yu Gothic", "fixed": "MS Gothic", "serif": ",Yu Mincho,MS PMincho",
                "sansSerif": ",Meiryo,Yu Gothic" } },
            { "script": "hang", "fontFamilies": {
                "standard": "Malgun Gothic", "fixed": "Gulimche", "serif": "Batang", "sansSerif": "Malgun Gothic",
                "cursive": "Gungsuh" } },
            { "script": "hans", "fontFamilies": {
                "standard": "Microsoft YaHei", "fixed": "NSimsun", "serif": "Simsun", "sansSerif": "Microsoft YaHei",
                "cursive": "KaiTi" } },
            { "script": "hant", "fontFamilies": {
                "standard": "Microsoft JhengHei", "fixed": "MingLiU", "serif": "PMingLiU",
                "sansSerif": "Microsoft JhengHei", "cursive": "DFKai-SB" } }
        ]
    })
}

/// A `file://` URL for an absolute path, like Node's `pathToFileURL(path).href`.
fn file_url(path: &Path) -> String {
    let path = path.to_string_lossy().replace('\\', "/");
    let mut url = String::from(if path.starts_with('/') { "file://" } else { "file:///" });
    for b in path.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~/:".contains(&b) {
            url.push(b as char);
        } else {
            url.push_str(&format!("%{b:02X}"));
        }
    }
    url
}

/// A headless Chrome process with its own temporary profile folder, killed and cleaned up on drop.
struct Chrome {
    process: Child,
    profile: PathBuf,
}

impl Chrome {
    fn launch() -> Result<Self> {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        let profile = std::env::temp_dir().join(format!("evidence-chrome-{}-{stamp}", std::process::id()));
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
        Ok(Self { process, profile })
    }

    /// The browser's DevTools WebSocket URL, which Chrome writes to `DevToolsActivePort` in the profile.
    fn endpoint(&self) -> Result<String> {
        let file = self.profile.join("DevToolsActivePort");
        let start = Instant::now();
        while start.elapsed() < TIMEOUT {
            if let Ok(text) = fs::read_to_string(&file)
                && let Some((port, path)) = text.trim().split_once('\n')
            {
                return Ok(format!("ws://127.0.0.1:{}{}", port.trim(), path.trim()));
            }
            sleep(Duration::from_millis(50));
        }
        Err("Chrome did not open its DevTools port".into())
    }

    /// Waits a few seconds for Chrome to exit after `Browser.close`; the rest happens on drop.
    fn close(mut self) {
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(5) {
            if !matches!(self.process.try_wait(), Ok(None)) {
                break;
            }
            sleep(Duration::from_millis(50));
        }
    }
}

impl Drop for Chrome {
    fn drop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
        // Chrome's child processes can hold profile files for a moment after it exits.
        for _ in 0..40 {
            match fs::remove_dir_all(&self.profile) {
                Err(e) if e.kind() != ErrorKind::NotFound => sleep(Duration::from_millis(50)),
                _ => break,
            }
        }
    }
}

/// A DevTools protocol connection to the browser.
struct Cdp {
    socket: WebSocket<MaybeTlsStream<TcpStream>>,
    next_id: u64,
    /// Events received while waiting for replies, oldest first.
    events: Vec<Value>,
}

impl Cdp {
    fn connect(url: &str) -> Result<Self> {
        let (socket, _) = tungstenite::connect(url).map_err(|e| format!("DevTools connection: {e}"))?;
        if let MaybeTlsStream::Plain(stream) = socket.get_ref() {
            stream
                .set_read_timeout(Some(TIMEOUT))
                .map_err(|e| format!("DevTools connection: {e}"))?;
        }
        Ok(Self {
            socket,
            next_id: 1,
            events: Vec::new(),
        })
    }

    /// Sends a command and returns its id.
    fn send(&mut self, session: Option<&str>, method: &str, params: Value) -> Result<u64> {
        let id = self.next_id;
        self.next_id += 1;
        let mut message = json!({ "id": id, "method": method, "params": params });
        if let Some(session) = session {
            message["sessionId"] = json!(session);
        }
        self.socket
            .send(Message::text(message.to_string()))
            .map_err(|e| format!("DevTools {method}: {e}"))?;
        Ok(id)
    }

    /// Sends a command and waits for its result.
    fn call(&mut self, session: Option<&str>, method: &str, params: Value) -> Result<Value> {
        let id = self.send(session, method, params)?;
        loop {
            let mut message = self.receive()?;
            if message["id"].as_u64() == Some(id) {
                if let Some(error) = message.get("error") {
                    return Err(format!("DevTools {method}: {error}"));
                }
                return Ok(message["result"].take());
            }
            if message.get("method").is_some() {
                self.events.push(message);
            }
        }
    }

    /// Waits for an event of the given session (one already received counts).
    fn wait_for_event(&mut self, session: Option<&str>, method: &str) -> Result<Value> {
        let is_match = |m: &Value| m["method"] == method && m["sessionId"].as_str() == session;
        if let Some(i) = self.events.iter().position(is_match) {
            return Ok(self.events.remove(i));
        }
        loop {
            let message = self.receive()?;
            if is_match(&message) {
                return Ok(message);
            }
        }
    }

    fn receive(&mut self) -> Result<Value> {
        loop {
            match self.socket.read().map_err(|e| format!("DevTools connection: {e}"))? {
                Message::Text(text) => {
                    return serde_json::from_str(text.as_str()).map_err(|e| format!("DevTools message: {e}"));
                }
                Message::Close(_) => return Err("Chrome closed the DevTools connection".into()),
                _ => {}
            }
        }
    }
}
