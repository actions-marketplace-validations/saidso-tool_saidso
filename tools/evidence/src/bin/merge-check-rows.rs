//! Builds docs/research/evidence.md rows from the claims tables in checks/<run>/part-?.md, with permanent IDs.
//!
//! Usage: cargo run --release --bin merge-check-rows -- r3 307 share.gemini.google/XXXX > rows.md
//!
//! Arguments: the run, the first free claim number, and the run's share link. Writes the rows (to splice
//! into docs/research/evidence.md Part 3) to stdout, and the last ID used and the verdict counts to stderr.

use std::process::ExitCode;
use std::sync::LazyLock;

use evidence_tools::regex::Regex;
use evidence_tools::{Result, Tally, finish, js_trim, js_ws, re, read_text};

/// Verdict kinds from most to least severe, with the words that mark them.
static VERDICT_KINDS: LazyLock<[(&str, Regex); 5]> = LazyLock::new(|| {
    [
        ("Contradicted", "contradicted"),
        ("Not in source", "not in source|not reported|not found"),
        ("Unverifiable", "unverifiable"),
        ("Roughly right", "roughly right"),
        ("Exact", "exact"),
    ]
    .map(|(kind, words)| (kind, Regex::new(&format!("(?i-u){words}")).expect("valid regex")))
});

fn main() -> ExitCode {
    finish(run())
}

fn run() -> Result<ExitCode> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (Some(run), Some(Ok(first_id)), Some(link)) = (
        args.first(),
        args.get(1).map(|n| js_trim(n).parse::<u64>()),
        args.get(2),
    ) else {
        eprintln!("usage: cargo run --release --bin merge-check-rows -- <run> <first claim number> <share link>");
        return Ok(ExitCode::from(2));
    };
    let root = evidence_tools::project_root()?;
    let mut next = first_id;
    let mut counts = Tally::default();
    let today = evidence_tools::today_utc();
    let mut out = format!(
        "### {run} claims (checked {today})\n\nFrom `reports/{run}.md` ({link}). Full notes per part, including ratings and flags, are in `checks/{run}/part-A.md` onward; the summary is in `checks/{run}/check.md`. Part = which check file and row the claim came from.\n\n\
         | ID | Part | Study | Claim as reported | Verdict | Source quote | Source URL | Checked |\n| --- | --- | --- | --- | --- | --- | --- | --- |\n"
    );
    for part in ["A", "B", "C", "D", "E", "F"] {
        let file = root
            .join("docs")
            .join("research")
            .join("checks")
            .join(run)
            .join(format!("part-{part}.md"));
        if !file.exists() {
            continue;
        }
        let text = read_text(&file)?;
        let lines: Vec<&str> = re!(r"\r?\n").split(&text).collect();
        let Some(header) = lines.iter().position(|l| {
            re!(concat!(
                r"^\|[",
                js_ws!(),
                "]*#[",
                js_ws!(),
                r"]*\|[",
                js_ws!(),
                "]*Study[",
                js_ws!(),
                r"]*\|"
            ))
            .is_match(l)
        }) else {
            eprintln!("no claims table in {}", file.display());
            continue;
        };
        for line in lines.iter().skip(header + 2).take_while(|l| l.starts_with('|')) {
            let cells = split_row(line);
            if cells.len() < 6 {
                continue;
            }
            let (num, study, claim, verdict) = (&cells[0], &cells[1], &cells[2], &cells[3]);
            let url = &cells[cells.len() - 1];
            let quote = cells[4..cells.len() - 1].join(" / ");
            let kind = verdict_kind(verdict);
            counts.add(kind);
            let num = re!("^[A-F]-").replace(num, "");
            out += &format!(
                "| C-{next:03} | {part}-{num} | {study} | {claim} | {verdict} | {quote} | {url} | {today} ({run}) |\n"
            );
            next += 1;
        }
    }
    print!("{out}");
    eprintln!("last ID C-{} {}", next as i128 - 1, counts.to_json());
    Ok(ExitCode::SUCCESS)
}

/// The cells of a table row, trimmed; `\|` stays inside a cell.
fn split_row(line: &str) -> Vec<String> {
    let mut cells = Vec::new();
    let mut cur = String::new();
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' && chars.peek() == Some(&'|') {
            cur.push_str("\\|");
            chars.next();
        } else if c == '|' {
            cells.push(js_trim(&cur).to_string());
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    cells.push(js_trim(&cur).to_string());
    let n = cells.len();
    cells.into_iter().take(n.saturating_sub(1)).skip(1).collect()
}

/// The most severe verdict word in bold; if none is bold, the first verdict word in the text, else "Other".
fn verdict_kind(verdict: &str) -> &'static str {
    let bold: Vec<&str> = re!(r"\*\*([^*]+)\*\*")
        .captures_iter(verdict)
        .map(|c| c.get(1).map_or("", |m| m.as_str()))
        .collect();
    let bold = bold.join(" ");
    if let Some((kind, _)) = VERDICT_KINDS.iter().find(|(_, words)| words.is_match(&bold)) {
        return kind;
    }
    VERDICT_KINDS
        .iter()
        .filter_map(|(kind, words)| words.find(verdict).map(|m| (m.start(), *kind)))
        .min_by_key(|&(start, _)| start)
        .map_or("Other", |(_, kind)| kind)
}
