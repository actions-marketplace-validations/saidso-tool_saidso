//! Looks up arXiv IDs via their abs pages (title, authors, v1 date, version count); the
//! export API is rate-limited.
//!
//! Usage: `cargo run --release --bin check-arxiv-abs -- <file with IDs>`
//!
//! Prints one tab-separated line per ID: ID, HTTP status, title, up to four authors,
//! "v1 <submission date>", "versions <count>"; or "ID<TAB>ERR <message>". One request
//! every 1.2 s.

use std::collections::BTreeSet;
use std::process::ExitCode;
use std::sync::LazyLock;
use std::thread;
use std::time::Duration;

use regex::Regex;
use research_tools::http::{FetchError, fetch};
use research_tools::{js, read_text_lossy};

const USER_AGENT: &str = "saidso-evidence-check/0.1";
const PAUSE: Duration = Duration::from_millis(1200);

static ARXIV_ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?-u:\b)[0-9]{4}\.[0-9]{4,5}(?-u:\b)").unwrap());
static TITLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"name="citation_title" content="([^"]*)""#).unwrap());
static AUTHOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"name="citation_author" content="([^"]*)""#).unwrap());
static V1_DATE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(&format!(r"\[v1\][^<]*</strong>[{}]*([^<]*)", js::SPACE_CLASS)).unwrap());
static VERSION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[v[0-9]+\]").unwrap());

/// Decodes the three entities arXiv uses in meta tags.
fn decode_entities(s: &str) -> String {
    s.replace("&#39;", "'").replace("&quot;", "\"").replace("&amp;", "&")
}

fn describe(id: &str) -> Result<String, FetchError> {
    let response = fetch(
        &format!("https://arxiv.org/abs/{id}"),
        &[("User-Agent", USER_AGENT)],
        None,
    )?;
    let html = response.text();
    let title = TITLE
        .captures(&html)
        .map(|c| decode_entities(&c[1]))
        .unwrap_or_default();
    let authors: Vec<String> = AUTHOR.captures_iter(&html).map(|c| decode_entities(&c[1])).collect();
    let mut shown = authors.iter().take(4).cloned().collect::<Vec<_>>().join("; ");
    if authors.len() > 4 {
        shown.push_str(&format!(" +{}", authors.len() - 4));
    }
    let submitted = V1_DATE.captures(&html).map(|c| c[1].to_string()).unwrap_or_default();
    let versions = VERSION.find_iter(&html).count();
    Ok(format!(
        "{id}\t{}\t{title}\t{shown}\tv1 {}\tversions {versions}",
        response.status,
        js::slice_to(js::trim(&submitted), 16)
    ))
}

fn main() -> ExitCode {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("Usage: cargo run --release --bin check-arxiv-abs -- <file with IDs>");
        return ExitCode::FAILURE;
    };
    let text = match read_text_lossy(&path) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    let ids: BTreeSet<&str> = ARXIV_ID.find_iter(&text).map(|m| m.as_str()).collect();
    for id in ids {
        match describe(id) {
            Ok(line) => println!("{line}"),
            Err(error) => println!("{id}\tERR {}", error.message()),
        }
        thread::sleep(PAUSE);
    }
    ExitCode::SUCCESS
}
