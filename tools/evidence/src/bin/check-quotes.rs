//! Checks that every quote in a report's quote table appears in the local text copy of its cited source.
//!
//! Usage: cargo run --release --bin check-quotes -- docs/research/reports/r07/report.md [more files...]
//!
//! Quote table rows: `| Q-A-1 | claim | quote | slug | url |`, in every "## Quote table" section.
//! Prints one TSV line per quote: id, status (FOUND / PARTIAL nn% / NOT FOUND / NO SOURCE), slug, start of
//! quote; then the count per status as JSON on stderr.
//!
//! Quote IDs in each file must run 1..n per prefix with no gaps, letter suffixes or duplicates. Each problem
//! is printed as a `NUMBERING` line.
//!
//! The exit code is 1 if any quote is not FOUND (PARTIAL, NOT FOUND or NO SOURCE) or any NUMBERING problem
//! is printed; 0 only when every quote is found and the numbering is clean.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use evidence_tools::{
    Hyphens, Result, Tally, finish, js_prefix, js_trim, js_ws, loose, normalize_quote, re, read_text,
};

fn main() -> ExitCode {
    finish(run())
}

fn run() -> Result<ExitCode> {
    let mut sources = LooseSources::new(&evidence_tools::project_root()?);
    let mut tally = Tally::default();
    let mut numbering_ok = true;
    let mut quotes_ok = true;
    for file in std::env::args().skip(1) {
        let text = read_text(Path::new(&file))?;
        let mut ids: Vec<String> = Vec::new();
        for line in quote_tables(&text).split('\n') {
            let cells: Vec<&str> = line.split('|').map(js_trim).collect();
            if cells.len() < 6 || !re!(r"^Q-[A-Z]+-[0-9]+").is_match(cells[1]) {
                continue;
            }
            let id = cells[1];
            ids.push(id.to_string());
            let quote = re!(r#"^["“]|["”]$"#).replace_all(cells[3], "");
            let quote = re!(concat!("[", js_ws!(), r"]*(?:\.\.\.|…)[", js_ws!(), "]*")).replace_all(&quote, " … ");
            let slug = cells[4].replace('`', "");
            let slug = slug.strip_suffix(".txt").unwrap_or(&slug);
            let status = match sources.get(slug)? {
                None => "NO SOURCE".to_string(),
                Some(hay) => match_status(hay, &quote),
            };
            if status != "FOUND" {
                quotes_ok = false;
            }
            tally.add(status.split(' ').next().unwrap_or_default());
            println!("{id}\t{status}\t{slug}\t{}", js_prefix(&quote, 70));
        }
        for problem in numbering_problems(&ids) {
            numbering_ok = false;
            tally.add("NUMBERING");
            println!("NUMBERING\t{file}\t{problem}");
        }
    }
    eprintln!("{}", tally.to_json());
    Ok(if numbering_ok && quotes_ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

/// Quote IDs in one file must run 1..n per prefix (`Q-HA-1`, `Q-HA-2`, …), with no gaps, no letter
/// suffixes (`Q-HA-18b`) and no duplicates. Returns one message per problem.
fn numbering_problems(ids: &[String]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut by_prefix: HashMap<&str, Vec<u64>> = HashMap::new();
    for id in ids {
        let Some(caps) = re!(r"^Q-([A-Z]+)-([0-9]+)([a-z]*)$").captures(id) else {
            problems.push(format!("{id}: malformed ID (expected Q-<letters>-<number>)"));
            continue;
        };
        if !caps[3].is_empty() {
            problems.push(format!("{id}: letter suffix; renumber instead"));
        }
        let prefix = caps.get(1).map_or("", |m| m.as_str());
        by_prefix.entry(prefix).or_default().push(caps[2].parse().unwrap_or(0));
    }
    let mut prefixes: Vec<_> = by_prefix.into_iter().collect();
    prefixes.sort();
    for (prefix, mut nums) in prefixes {
        nums.sort_unstable();
        for pair in nums.windows(2) {
            if pair[0] == pair[1] {
                problems.push(format!("Q-{prefix}-{}: duplicate", pair[0]));
            }
        }
        nums.dedup();
        let max = nums.last().copied().unwrap_or(0);
        let missing: Vec<String> = (1..=max)
            .filter(|n| nums.binary_search(n).is_err())
            .map(|n| format!("Q-{prefix}-{n}"))
            .collect();
        if !missing.is_empty() {
            problems.push(format!("missing {}; renumber so IDs run 1..n", missing.join(", ")));
        }
    }
    problems
}

/// The quote table sections of a report (a combined report has one per part), each up to the next heading.
fn quote_tables(text: &str) -> String {
    re!(concat!(r"(?mR)^## Quote table[", js_ws!(), "]*$"))
        .split(text)
        .skip(1)
        .map(|section| re!(r"(?mR)^#{1,2} ").split(section).next().unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\n")
}

/// FOUND if every part of the quote (split at " … ") is in the source; otherwise PARTIAL with the share of
/// the longest run of words found, if that is at least 60%, else NOT FOUND.
fn match_status(hay: &str, quote: &str) -> String {
    let in_source = |text: &str| hay.contains(&loose(text, Hyphens::Rejoin));
    let parts: Vec<String> = quote
        .split(" … ")
        .map(|p| loose(p, Hyphens::Rejoin))
        .filter(|p| !p.is_empty())
        .collect();
    if parts.iter().all(|p| hay.contains(p.as_str())) {
        return "FOUND".into();
    }
    let normalized = normalize_quote(quote, Hyphens::Rejoin);
    let words: Vec<&str> = normalized.split(' ').collect();
    let mut best = 0;
    for i in 0..words.len() {
        let mut j = words.len();
        while j > i + best {
            if in_source(&words[i..j].join(" ")) {
                best = j - i;
                break;
            }
            j -= 1;
        }
    }
    if best as f64 / words.len() as f64 >= 0.6 {
        format!("PARTIAL {}%", (100.0 * best as f64 / words.len() as f64).round())
    } else {
        "NOT FOUND".into()
    }
}

/// Saved source texts in `sources/`, each loaded once, in the loose form used for matching.
struct LooseSources {
    dir: PathBuf,
    cache: HashMap<String, Option<String>>,
}

impl LooseSources {
    fn new(root: &Path) -> Self {
        Self {
            dir: root.join("sources"),
            cache: HashMap::new(),
        }
    }

    /// The loose text of `sources/<slug>.txt`, or `None` if there is no such file.
    fn get(&mut self, slug: &str) -> Result<Option<&str>> {
        if !self.cache.contains_key(slug) {
            let path = self.dir.join(format!("{slug}.txt"));
            let text = if path.exists() {
                Some(loose(&read_text(&path)?, Hyphens::Rejoin))
            } else {
                None
            };
            self.cache.insert(slug.to_string(), text);
        }
        Ok(self.cache[slug].as_deref())
    }
}
