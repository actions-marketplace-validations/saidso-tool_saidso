//! Downloads every cited source once and extracts plain text, so claims can be checked
//! against local copies.
//!
//! Usage: `cargo run --release --bin fetch-sources -- docs/research/reports/r02/urls.txt`
//!
//! Writes sources/<slug>.(pdf|html) and sources/<slug>.txt, plus sources/index.tsv
//! (url -> slug, status). A URL whose .txt exists is skipped ("cached"). PDF text comes
//! from `pdftotext -layout`. Sources are untrusted data: they live in their own folder
//! and are only read, never executed.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::process::{Command, ExitCode};
use std::sync::LazyLock;
use std::time::Duration;

use regex::Regex;
use research_tools::http::fetch;
use research_tools::{js, project_root, read_url_list};

const USER_AGENT: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0 Safari/537.36";
const TIMEOUT: Duration = Duration::from_secs(60);

/// The file name stem for a URL: scheme and "www." dropped, runs of other characters
/// than letters, digits and dots replaced by "_", at most 120 characters.
fn slug(url: &str) -> String {
    static SCHEME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^https?://(www\.)?").unwrap());
    static OTHER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[^a-zA-Z0-9.]+").unwrap());
    let mut slug = OTHER.replace_all(&SCHEME.replace(url, ""), "_").into_owned();
    slug.truncate(120); // ASCII only by now
    slug
}

/// Rough HTML to text: drops scripts, styles and tags, decodes a few entities, and
/// squeezes blank space. Tag names match ASCII case-insensitively, as in JavaScript.
fn html_to_text(html: &str) -> String {
    static STEPS: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| {
        let space = js::SPACE_CLASS;
        [
            (r"(?s)<(?i-u:script).*?</(?i-u:script)>".to_string(), " "),
            (r"(?s)<(?i-u:style).*?</(?i-u:style)>".to_string(), " "),
            (r"<(?i-u:br|p|div|li|tr|h[0-9])[^>]*>".to_string(), "\n"),
            (r"<[^>]+>".to_string(), " "),
            ("&nbsp;".to_string(), " "),
            ("&amp;".to_string(), "&"),
            ("&lt;".to_string(), "<"),
            ("&gt;".to_string(), ">"),
            ("&#39;|&rsquo;".to_string(), "'"),
            ("&quot;|&ldquo;|&rdquo;".to_string(), "\""),
            ("[ \t]+".to_string(), " "),
            (format!(r"\n[{space}]*\n+"), "\n"),
        ]
        .into_iter()
        .map(|(pattern, with)| (Regex::new(&pattern).unwrap(), with))
        .collect()
    });
    let mut text = html.to_string();
    for (pattern, with) in STEPS.iter() {
        text = pattern.replace_all(&text, *with).into_owned();
    }
    js::trim(&text).to_string()
}

/// Runs `pdftotext` as Node's `execFileSync` does: its stderr is passed through, and a
/// failure becomes an error with Node's message.
fn pdf_to_text(pdf: &Path, txt: &Path) -> Result<(), String> {
    let args = ["-layout", "-enc", "UTF-8"];
    let output = Command::new("pdftotext")
        .args(args)
        .arg(pdf)
        .arg(txt)
        .output()
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => "spawnSync pdftotext ENOENT".to_string(),
            _ => format!("spawnSync pdftotext {e}"),
        })?;
    std::io::stderr().write_all(&output.stderr).ok();
    if output.status.success() {
        return Ok(());
    }
    let mut message = format!(
        "Command failed: pdftotext {} {} {}",
        args.join(" "),
        pdf.display(),
        txt.display()
    );
    if !output.stderr.is_empty() {
        message.push('\n');
        message.push_str(&String::from_utf8_lossy(&output.stderr));
    }
    Err(message)
}

/// Downloads one URL and writes its files; `Ok(status)` for any HTTP status.
fn save(url: &str, dir: &Path, slug: &str, txt: &Path) -> Result<u16, String> {
    let response = fetch(url, &[("user-agent", USER_AGENT)], Some(TIMEOUT)).map_err(|e| e.message())?;
    if response.status != 200 {
        return Ok(response.status);
    }
    let write = |path: &Path, bytes: &[u8]| fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()));
    if response.body.starts_with(b"%PDF-") {
        let pdf = dir.join(format!("{slug}.pdf"));
        write(&pdf, &response.body)?;
        pdf_to_text(&pdf, txt)?;
    } else {
        write(&dir.join(format!("{slug}.html")), &response.body)?;
        write(txt, html_to_text(&String::from_utf8_lossy(&response.body)).as_bytes())?;
    }
    Ok(200)
}

fn append_line(path: &Path, line: &str) -> Result<(), String> {
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut f| f.write_all(format!("{line}\n").as_bytes()))
        .map_err(|e| format!("{}: {e}", path.display()))
}

fn run(list: Option<String>) -> Result<(), String> {
    let dir = project_root()?.join("sources");
    fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let list = list.ok_or("Usage: cargo run --release --bin fetch-sources -- <url-list>")?;
    let index = dir.join("index.tsv");
    // A failed URL is retried on every run; write its row only once, so reruns don't add duplicates.
    let mut rows: std::collections::HashSet<String> = fs::read_to_string(&index)
        .unwrap_or_default()
        .lines()
        .map(str::to_string)
        .collect();
    let mut add_row = |row: String| -> Result<(), String> {
        if rows.insert(row.clone()) {
            append_line(&index, &row)?;
        }
        Ok(())
    };
    for url in read_url_list(&list)? {
        let slug = slug(&url);
        let txt = dir.join(format!("{slug}.txt"));
        if txt.exists() {
            println!("cached\t{slug}");
            continue;
        }
        match save(&url, &dir, &slug, &txt) {
            Ok(200) => {
                add_row(format!("{url}\t{slug}\t200"))?;
                println!("ok\t{slug}");
            }
            Ok(status) => {
                add_row(format!("{url}\t{slug}\t{status}"))?;
                println!("{status}\t{slug}");
            }
            Err(message) => {
                // One row per URL: tabs and line breaks in the message would break the TSV.
                let message = message.split_whitespace().collect::<Vec<_>>().join(" ");
                add_row(format!("{url}\t{slug}\tERR {message}"))?;
                println!("ERR\t{slug}\t{message}");
            }
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(std::env::args().nth(1)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
