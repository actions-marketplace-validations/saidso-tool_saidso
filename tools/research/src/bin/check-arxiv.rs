//! Looks up every arXiv ID in a file via the arXiv API and prints title and authors.
//!
//! Usage: `cargo run --release --bin check-arxiv -- docs/research/reports/r02/urls.txt`
//! (or a report .md file)
//!
//! Prints one tab-separated line per ID: ID, first-version date, title, up to six
//! authors; or "ID<TAB>NOT FOUND". Then "N of M IDs found" on stderr.

use std::collections::{BTreeSet, HashMap};
use std::process::ExitCode;
use std::sync::LazyLock;

use regex::Regex;
use research_tools::http::fetch;
use research_tools::{js, read_text_lossy};

static ARXIV_LINK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"arxiv\.org/(?:abs|pdf|html)/([0-9]{4}\.[0-9]{4,5})").unwrap());
static ENTRY_ID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<id>http://arxiv\.org/abs/([^<]+)</id>").unwrap());
static VERSION_SUFFIX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"v[0-9]+$").unwrap());
static TITLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)<title>(.*?)</title>").unwrap());
static AUTHOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<name>([^<]+)</name>").unwrap());
static PUBLISHED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"<published>([^<]+)<").unwrap());
static SPACES: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!("[{}]+", js::SPACE_CLASS)).unwrap());

/// What the API says about one paper; a missing title or date prints as "undefined".
struct Paper {
    date: Option<String>,
    title: Option<String>,
    authors: Vec<String>,
}

fn or_undefined(value: &Option<String>) -> &str {
    value.as_deref().unwrap_or("undefined")
}

fn parse_entry(entry: &str) -> Option<(String, Paper)> {
    let id = VERSION_SUFFIX.replace(&ENTRY_ID.captures(entry)?[1], "").into_owned();
    if id.is_empty() {
        return None;
    }
    let title = TITLE
        .captures(entry)
        .map(|c| js::trim(&SPACES.replace_all(&c[1], " ")).to_string());
    let authors = AUTHOR.captures_iter(entry).map(|c| c[1].to_string()).collect();
    let date = PUBLISHED.captures(entry).map(|c| js::slice_to(&c[1], 10));
    Some((id, Paper { date, title, authors }))
}

fn main() -> ExitCode {
    let Some(path) = std::env::args().nth(1) else {
        eprintln!("Usage: cargo run --release --bin check-arxiv -- <file>");
        return ExitCode::FAILURE;
    };
    let text = match read_text_lossy(&path) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    let ids: Vec<String> = ARXIV_LINK
        .captures_iter(&text)
        .map(|c| c[1].to_string())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let query = format!(
        "https://export.arxiv.org/api/query?id_list={}&max_results={}",
        ids.join(","),
        ids.len()
    );
    let xml = match fetch(&query, &[], None) {
        Ok(response) => response.text(),
        Err(error) => {
            eprintln!("TypeError: {}", error.message());
            return ExitCode::FAILURE;
        }
    };
    let found: HashMap<String, Paper> = xml.split("<entry>").skip(1).filter_map(parse_entry).collect();
    for id in &ids {
        match found.get(id) {
            Some(paper) => {
                let shown = paper.authors.iter().take(6).cloned().collect::<Vec<_>>().join(", ");
                let more = if paper.authors.len() > 6 { ", et al." } else { "" };
                println!(
                    "{id}\t{}\t{}\t{shown}{more}",
                    or_undefined(&paper.date),
                    or_undefined(&paper.title)
                );
            }
            None => println!("{id}\tNOT FOUND"),
        }
    }
    eprintln!("{} of {} IDs found", found.len(), ids.len());
    ExitCode::SUCCESS
}
