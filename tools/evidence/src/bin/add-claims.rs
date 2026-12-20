//! Adds claim rows to docs/research/evidence.md, but only when every quote is found word for word in the saved source copy.
//!
//! Usage (from the project folder): cargo run --release --bin add-claims -- <rows.json> [--dry]
//!
//! rows.json: `[{ "study": "Rahman et al. v2", "claim": "N and design", "url": "https://arxiv.org/abs/…",
//!               "quotes": ["exact sentence from the source", "another"], "note": "optional verdict detail" }]`
//! The url must be in sources/index.tsv (it picks the saved copy); `"url": "same"` repeats the previous row's.
//! Quotes may use " … " to skip text. Rows are appended to the section "### Corrections found while writing
//! the review papers" with the next free IDs, and the IDs are printed. Nothing is written if any quote fails,
//! or if a row contains a term from the private-term list (`.private-terms`).

use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread::sleep;
use std::time::Duration;

use evidence_tools::{
    Hyphens, PrivateTerms, Result, finish, js_prefix, js_string, js_trim, js_truthy, js_ws, loose, re, read_text,
    write_text,
};
use serde_json::Value;

const SECTION: &str = "### Corrections found while writing the review papers";

fn main() -> ExitCode {
    finish(run())
}

fn run() -> Result<ExitCode> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(file) = args.first() else {
        eprintln!("usage: cargo run --release --bin add-claims -- <rows.json> [--dry]");
        return Ok(ExitCode::from(2));
    };
    let dry = args.get(1).is_some_and(|flag| flag == "--dry");
    let root = evidence_tools::project_root()?;
    let rows: Value = serde_json::from_str(&read_text(Path::new(file))?).map_err(|e| format!("{file}: {e}"))?;
    let rows = rows.as_array().ok_or_else(|| format!("{file}: not a list of rows"))?;
    let private_terms = PrivateTerms::load(&root)?;
    let sources = SavedSources::load(&root)?;

    let mut problems = Vec::new();
    let mut built = Vec::new();
    let mut prev_url: Option<Value> = None;
    for (i, row) in rows.iter().enumerate() {
        let n = i + 1;
        let url = if row.get("url").and_then(Value::as_str) == Some("same") {
            prev_url.clone()
        } else {
            row.get("url").cloned()
        };
        prev_url = url.clone();
        let (slug, text) = sources.text_for(url.as_ref().and_then(Value::as_str))?;
        let Some(text) = text.filter(|t| !t.is_empty()) else {
            problems.push(format!("row {n}: no saved text for {}", js_string(url.as_ref())));
            continue;
        };
        let slug = slug.unwrap_or_default();
        let quotes = quotes_of(row, n)?;
        let hay = loose(&text, Hyphens::Keep);
        for q in &quotes {
            let parts: Vec<String> = re!(concat!("[", js_ws!(), r"]*(?:…|\.\.\.)[", js_ws!(), "]*"))
                .split(q)
                .map(|p| loose(p, Hyphens::Keep))
                .filter(|p| !p.is_empty())
                .collect();
            if parts.is_empty() || !parts.iter().all(|p| hay.contains(p.as_str())) {
                problems.push(format!(
                    "row {n}: quote not in sources/{slug}: \"{}\"",
                    js_prefix(q, 90)
                ));
            }
        }
        if quotes.is_empty() {
            problems.push(format!("row {n}: no quotes"));
        }
        if private_terms.found_in(&row.to_string()) {
            problems.push(format!("row {n}: blocked private term"));
        }
        built.push(row_after_id(row, &slug, &quotes, url.as_ref()));
    }
    if !problems.is_empty() {
        for problem in &problems {
            println!("REJECT {problem}");
        }
        println!("{} problems: nothing written", problems.len());
        return Ok(ExitCode::FAILURE);
    }
    if dry {
        println!("{} rows OK (dry run)", rows.len());
        return Ok(ExitCode::SUCCESS);
    }

    let research = root.join("docs").join("research");
    let lock = research.join("evidence.md.lock");
    let mut locked = false;
    for _ in 0..200 {
        if OpenOptions::new().write(true).create_new(true).open(&lock).is_ok() {
            locked = true;
            break;
        }
        sleep(Duration::from_millis(50));
    }
    if !locked {
        eprintln!("evidence.md is locked (delete evidence.md.lock if no other run is active)");
        return Ok(ExitCode::FAILURE);
    }
    let ids = append_rows(&research.join("evidence.md"), &built);
    fs::remove_file(&lock).map_err(|e| format!("{}: {e}", lock.display()))?;
    for (id, row) in ids?.iter().zip(rows) {
        println!("{id}\t{}: {}", js_string(row.get("study")), js_string(row.get("claim")));
    }
    Ok(ExitCode::SUCCESS)
}

/// Appends the rows to the corrections section with the next free claim IDs, which it returns.
fn append_rows(path: &Path, rows: &[String]) -> Result<Vec<String>> {
    let s = read_text(path)?;
    let last = re!(r"(?mR)^\| C-([0-9]+) ")
        .captures_iter(&s)
        .filter_map(|c| c[1].parse::<u64>().ok())
        .max()
        .ok_or("no claim IDs in evidence.md")?;
    let head = s.find(SECTION).ok_or("section not found")?;
    let end = head + s[head..].find("\n---\n").ok_or("section not found")?;
    let ids: Vec<String> = (last + 1..).take(rows.len()).map(|n| format!("C-{n}")).collect();
    let lines: Vec<String> = ids.iter().zip(rows).map(|(id, row)| format!("| {id}{row}")).collect();
    let before = &s[..end];
    let trimmed = before.trim_end_matches('\n');
    let before = if trimmed.len() < before.len() {
        format!("{trimmed}\n")
    } else {
        before.to_string()
    };
    write_text(path, &format!("{before}{}\n{}", lines.join("\n"), &s[end..]))?;
    Ok(ids)
}

/// The row's quotes; a missing or empty `quotes` gives none.
fn quotes_of(row: &Value, n: usize) -> Result<Vec<String>> {
    match row.get("quotes") {
        Some(Value::Array(items)) => items
            .iter()
            .map(|q| {
                q.as_str()
                    .map(str::to_string)
                    .ok_or_else(|| format!("row {n}: quotes must be text"))
            })
            .collect(),
        q if !js_truthy(q) => Ok(Vec::new()),
        _ => Err(format!("row {n}: quotes must be a list")),
    }
}

/// The docs/research/evidence.md table row for a claim, without the leading `| <ID>`.
fn row_after_id(row: &Value, slug: &str, quotes: &[String], url: Option<&Value>) -> String {
    let study = cell(row.get("study"));
    let claim = cell(row.get("claim"));
    let note = if js_truthy(row.get("note")) {
        format!("; {}", cell(row.get("note")))
    } else {
        String::new()
    };
    let quotes: Vec<String> = quotes.iter().map(|q| format!("\"{}\"", cell_text(q))).collect();
    format!(
        " | – | {study} | {claim} | Exact (quote matched to saved copy `sources/{slug}`{note}) | {} | {} | {} (papers) |",
        quotes.join(" / "),
        js_string(url),
        evidence_tools::today_utc()
    )
}

/// A table cell from a JSON value (`null` or missing gives an empty cell).
fn cell(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        v => cell_text(&js_string(v)),
    }
}

/// Escapes `|` and puts the text on one line.
fn cell_text(s: &str) -> String {
    let s = s.replace('|', "\\|");
    re!(concat!("[", js_ws!(), "]*\n[", js_ws!(), "]*"))
        .replace_all(&s, " ")
        .into_owned()
}

/// The saved copies listed in sources/index.tsv, by URL.
struct SavedSources {
    dir: PathBuf,
    index: HashMap<String, String>,
}

impl SavedSources {
    fn load(root: &Path) -> Result<Self> {
        let dir = root.join("sources");
        let mut index = HashMap::new();
        for line in read_text(&dir.join("index.tsv"))?.split('\n') {
            let mut fields = line.split('\t');
            if let (Some(url), Some(file)) = (fields.next(), fields.next())
                && !url.is_empty()
                && !file.is_empty()
            {
                index.insert(js_trim(url).to_string(), js_trim(file).to_string());
            }
        }
        Ok(Self { dir, index })
    }

    /// The saved text for a URL, from `<file>.txt` with the file's .pdf/.html extension replaced, or else
    /// `<file>.txt`, with the name it was read from. Without a text copy the text is `None` and the name is
    /// the indexed file (or `None` if the URL isn't indexed).
    fn text_for(&self, url: Option<&str>) -> Result<(Option<String>, Option<String>)> {
        let Some(file) = url.and_then(|u| self.index.get(u)) else {
            return Ok((None, None));
        };
        let stem = re!(r"(?i)\.(pdf|html?)$").replace(file, "");
        for name in [format!("{stem}.txt"), format!("{file}.txt")] {
            let path = self.dir.join(&name);
            if path.exists() {
                return Ok((Some(name), Some(read_text(&path)?)));
            }
        }
        Ok((Some(file.clone()), None))
    }
}
