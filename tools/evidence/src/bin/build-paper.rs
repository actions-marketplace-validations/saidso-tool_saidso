//! Builds a review paper from papers/src/<name>.html + papers/src/<name>-refs.json into papers/<name>.html and
//! .pdf, and refuses to build when a statement isn't backed by the evidence file.
//!
//! Usage (from the project folder): cargo run --release --bin build-paper -- <name> [--no-pdf] [--dir <folder>]
//! (`--dir` defaults to `papers`; the release paper is built with `--dir paper`)
//!
//! Authoring rules: paper/AUTHORING.md. The PDF is printed with headless Chrome
//! (C:\Program Files\Google\Chrome\Application\chrome.exe).

use std::collections::{HashMap, HashSet};
use std::fs;
use std::process::ExitCode;

use evidence_tools::chrome_pdf::{self, HeaderFooter};
use evidence_tools::{
    PrivateTerms, Result, en_us, finish, js_prefix, js_string, js_trim, js_truthy, js_ws, re, read_text, utf16_len,
    write_text,
};
use serde_json::{Map, Value};
use unicode_normalization::UnicodeNormalization;

/// Verdict keywords from most to least severe.
const VERDICT_KEYS: [(&str, &str); 5] = [
    ("contradicted", "Contradicted"),
    ("not in source", "Not in source"),
    ("unverifiable", "Unverifiable"),
    ("roughly right", "Roughly right"),
    ("exact", "Exact"),
];
/// Verdicts a statement may not rest on (unless it is about the error).
const BAD: [&str; 3] = ["Contradicted", "Not in source", "Unverifiable"];
/// Columns of the verdict table.
const VERDICT_COLUMNS: [&str; 6] = [
    "Exact",
    "Roughly right",
    "Contradicted",
    "Not in source",
    "Unverifiable",
    "Other",
];

fn main() -> ExitCode {
    finish(run())
}

fn run() -> Result<ExitCode> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(name) = args.first() else {
        eprintln!("usage: cargo run --release --bin build-paper -- <name> [--no-pdf] [--dir <folder>]");
        return Ok(ExitCode::from(2));
    };
    let no_pdf = args.iter().any(|a| a == "--no-pdf");
    // The folder holding src/, style.css and the built output: papers/ (drafts) unless --dir names another,
    // such as paper/ for the release paper.
    let dir = args
        .iter()
        .position(|a| a == "--dir")
        .and_then(|i| args.get(i + 1))
        .map_or("papers", String::as_str);
    let root = evidence_tools::project_root()?;
    let papers = root.join(dir);
    let src_path = papers.join("src").join(format!("{name}.html"));
    let refs_path = papers.join("src").join(format!("{name}-refs.json"));
    let private_terms = PrivateTerms::load(&root)?;
    let mut log = Log::default();

    let claims = Claims::parse(&read_text(&root.join("docs").join("research").join("evidence.md"))?)?;

    // references
    let refs: Map<String, Value> = if refs_path.exists() {
        match serde_json::from_str(&read_text(&refs_path)?).map_err(|e| format!("{}: {e}", refs_path.display()))? {
            Value::Object(refs) => refs,
            _ => return Err(format!("{}: not a JSON object", refs_path.display())),
        }
    } else {
        log.err(format!("missing {}", refs_path.display()));
        Map::new()
    };
    let arxiv = arxiv_records(&root.join("docs").join("research").join("checks"))?;
    check_refs(&refs, &claims, &arxiv, &mut log);

    // source
    let src = read_text(&src_path)?;
    let Some(meta_block) = re!(r#"(?s)<script type="application/json" id="meta">(.*?)</script>"#).captures(&src) else {
        eprintln!("no meta block");
        return Ok(ExitCode::FAILURE);
    };
    let meta: Value = serde_json::from_str(&meta_block[1]).map_err(|e| format!("meta block: {e}"))?;
    let src = src.replacen(&meta_block[0], "", 1);
    if private_terms.found_in(&src)
        || private_terms.found_in(&Value::Object(refs.clone()).to_string())
        || private_terms.found_in(&meta.to_string())
    {
        log.err("blocked private term found (see paper/AUTHORING.md)".into());
    }

    let src = fill_verdict_tables(&src, &claims);
    let mut numbering = Numbering::default();
    let src = numbering.headings(&src);
    let src = numbering.tables(&src);
    let src = numbering.cross_references(&src, &mut log);
    let (src, statements) = evidence_statements(&src, &claims, &refs, &mut log);
    let (mut src, order) = citations(&src, &refs, &mut log);
    for k in refs.keys() {
        if !order.contains(k) {
            log.warn(format!("ref {k} is never cited"));
        }
    }
    let backmatter = src.find(r#"<section class="backmatter""#);
    check_public_body(&src[..backmatter.unwrap_or(src.len())], &mut log);
    if backmatter.is_none() {
        log.err(r#"no <section class="backmatter"> (declarations go there)"#.into());
    } else {
        let end = src
            .rfind("</section>")
            .unwrap_or_else(|| src.len() - src.chars().last().map_or(0, char::len_utf8));
        src.insert_str(end, &appendix(&refs, &order, &statements));
    }

    let css = read_text(&papers.join("style.css"))?;
    let title = esc(&js_string(meta.get("title")));
    let html = format!(
        r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<meta name="description" content="{}">
<style>{css}</style></head>
<body><article class="paper">
<header class="titleblock">
<div class="kicker">{} · {}</div>
<h1>{title}</h1>
<div class="authors">{}</div>
<div class="dates">{}</div>
</header>
{src}
</article></body></html>"#,
        esc(&meta_text(&meta, "description", "")),
        esc(&meta_text(&meta, "kicker", "Working paper")),
        esc(&meta_text(&meta, "type", "Scoping review")),
        esc(&meta_text(&meta, "authors", "")),
        esc(&meta_text(&meta, "dateline", "")),
    );
    if private_terms.found_in(&html) {
        log.err("blocked private term in output".into());
    }

    let out = papers.join(format!("{name}.html"));
    println!(
        "{name}: {} evidence statements, {} references, {} tables, {} sections",
        statements.len(),
        order.len(),
        numbering.tables,
        numbering.h2
    );
    for w in &log.warnings {
        println!("WARN  {w}");
    }
    for e in &log.errors {
        println!("ERROR {e}");
    }
    if !log.errors.is_empty() {
        println!("{} errors: not built", log.errors.len());
        return Ok(ExitCode::FAILURE);
    }
    write_text(&out, &html)?;
    println!("wrote {}", out.display());
    if !no_pdf {
        let pdf = papers.join(format!("{name}.pdf"));
        let short_title = if js_truthy(meta.get("shortTitle")) {
            meta.get("shortTitle")
        } else {
            meta.get("title")
        };
        let header = format!(
            r#"<div style="font-family: Cambria, Georgia, serif; font-size:8px; color:#555; width:100%; padding:0 22mm; display:flex; justify-content:space-between;"><span>{}</span><span>{}</span></div>"#,
            esc(&js_string(short_title)),
            esc(&meta_text(&meta, "kicker", "Working paper"))
        );
        let footer = r#"<div style="font-family: Cambria, Georgia, serif; font-size:8px; color:#555; width:100%; text-align:center;"><span class="pageNumber"></span></div>"#;
        chrome_pdf::print_to_pdf(
            &out,
            &pdf,
            &HeaderFooter {
                header: &header,
                footer,
            },
        )?;
        println!("wrote {}", pdf.display());
    }
    Ok(ExitCode::SUCCESS)
}

/// Build errors and warnings, in the order found.
#[derive(Default)]
struct Log {
    errors: Vec<String>,
    warnings: Vec<String>,
}

impl Log {
    fn err(&mut self, message: String) {
        self.errors.push(message);
    }

    fn warn(&mut self, message: String) {
        self.warnings.push(message);
    }
}

// ---------- docs/research/evidence.md claims ----------

struct Claim {
    id: String,
    verdict: String,
    url: String,
    /// The run the claim was checked in ("r3"), or "".
    run: String,
    /// The row, plus the section text when the table has no Source URL column (for number checks).
    text: String,
}

/// The claims of docs/research/evidence.md Part 3, in file order.
struct Claims {
    list: Vec<Claim>,
    by_id: HashMap<String, usize>,
}

impl Claims {
    fn parse(evidence: &str) -> Result<Self> {
        let url_re = re!(concat!(r"https?://[^", js_ws!(), "|)]+"));
        let mut claims = Claims {
            list: Vec::new(),
            by_id: HashMap::new(),
        };
        let mut header: Option<Vec<String>> = None;
        let (mut ctx, mut ctx_url, mut prev_url) = (String::new(), String::new(), String::new());
        let mut in_claims = false;
        for l in evidence.split('\n') {
            if l.starts_with("## 3.") {
                in_claims = true;
            } else if l.starts_with("## 4.") {
                in_claims = false;
            }
            if !in_claims {
                continue;
            }
            if let Some(heading) = l.strip_prefix("### ") {
                ctx = heading.to_string();
                ctx_url.clear();
                header = None;
                continue;
            }
            if !l.starts_with('|') {
                if let Some(m) = url_re.find(l)
                    && ctx_url.is_empty()
                {
                    ctx_url = m.as_str().to_string();
                }
                if !js_trim(l).is_empty() {
                    ctx = format!("{ctx} {l}");
                }
                continue;
            }
            let cells = table_cells(l);
            let first = cells.first().map_or("", String::as_str);
            if re!("^-+$").is_match(first) {
                continue;
            }
            if cells.is_empty() || !re!("^C-[0-9]+$").is_match(first) {
                header = Some(cells);
                continue;
            }
            let Some(header) = &header else { continue };
            // Like JavaScript's Object.fromEntries: with repeated column names, the last one wins.
            let field = |name: &str| {
                header
                    .iter()
                    .rposition(|h| h == name)
                    .map(|i| cells.get(i).cloned().unwrap_or_default())
            };
            if header.first().map(String::as_str) != Some("ID") {
                // "Notes on earlier claims" (On | Note | Source | Added): attach the note to the claim it
                // corrects, never replace it.
                if let Some(&i) = claims.by_id.get(first) {
                    claims.list[i].text += &format!(" NOTE: {l}");
                }
                continue;
            }
            if claims.by_id.contains_key(first) {
                eprintln!("evidence.md: duplicate claim ID {first}; keeping the first row");
                continue;
            }
            let url = match field("Source URL") {
                None => ctx_url.clone(),
                Some(u) if re!("https?:").is_match(&u) => url_re
                    .find(&u)
                    .ok_or_else(|| format!("evidence.md: {first}: unreadable Source URL {u}"))?
                    .as_str()
                    .to_string(),
                Some(u) if re!(r"(?i-u)^same(?-u:\b)").is_match(&u) => prev_url.clone(),
                // a description such as "paper" or "Atlas blog": source unknown, so never guess
                Some(_) => String::new(),
            };
            prev_url = url.clone();
            let checked = field("Checked").unwrap_or_default();
            let run = re!(r"\((r[0-9]+)")
                .captures(&checked)
                .map_or(String::new(), |c| c[1].to_string());
            let context = if header.iter().any(|h| h == "Source URL") {
                ""
            } else {
                &ctx
            };
            claims.by_id.insert(first.to_string(), claims.list.len());
            claims.list.push(Claim {
                id: first.to_string(),
                verdict: field("Verdict").unwrap_or_else(|| "Unverifiable (cited but not checked)".into()),
                url,
                run,
                text: format!("{l} {context}"),
            });
        }
        Ok(claims)
    }

    fn get(&self, id: &str) -> Option<&Claim> {
        self.by_id.get(id).map(|&i| &self.list[i])
    }
}

/// The cells of a table row, trimmed; `\|` doesn't split.
fn table_cells(line: &str) -> Vec<String> {
    let mut cells = vec![String::new()];
    let mut prev = None;
    for c in line.chars() {
        if c == '|' && prev != Some('\\') {
            cells.push(String::new());
        } else if let Some(cell) = cells.last_mut() {
            cell.push(c);
        }
        prev = Some(c);
    }
    let n = cells.len();
    cells
        .into_iter()
        .take(n.saturating_sub(1))
        .skip(1)
        .map(|c| js_trim(&c).to_string())
        .collect()
}

/// The verdict's first keyword: what the row mainly says. Used to decide whether a claim can back a statement.
fn verdict_class(verdict: &str) -> &'static str {
    let s = verdict.to_lowercase().replace('*', "");
    VERDICT_KEYS
        .iter()
        .filter_map(|&(key, label)| s.find(key).map(|i| (i, label)))
        .min_by_key(|&(i, _)| i)
        .map_or("Other", |(_, label)| label)
}

/// The counting rule the check files use: the most severe bolded verdict, else the first verdict word.
fn verdict_tally(verdict: &str) -> &'static str {
    let bold: Vec<String> = re!(r"\*\*([^*]+)\*\*")
        .captures_iter(verdict)
        .map(|c| c[1].to_lowercase())
        .collect();
    VERDICT_KEYS
        .iter()
        .find(|(key, _)| bold.iter().any(|b| b.contains(key)))
        .map_or_else(|| verdict_class(verdict), |&(_, label)| label)
}

/// For a mixed verdict (mainly fine, but partly bad), the bad part.
fn mixed_bad(verdict: &str) -> Option<&'static str> {
    let tally = verdict_tally(verdict);
    (BAD.contains(&tally) && !BAD.contains(&verdict_class(verdict))).then_some(tally)
}

/// A URL in comparable form: `arxiv:<id>` for arXiv papers, else without scheme, www., fragment, trailing
/// slashes and .md/.html.
fn norm_url(url: &str) -> String {
    if url.is_empty() {
        return String::new();
    }
    if let Some(c) = re!(r"(?i-u)arxiv\.org/(?:abs|pdf|html)/([0-9]{4}\.[0-9]{4,5})").captures(url) {
        return format!("arxiv:{}", &c[1]);
    }
    let u = js_trim(url).to_lowercase();
    let u = re!("^https?://").replace(&u, "");
    let u = re!(r"^www\.").replace(&u, "");
    let u = re!("[#][^\n\r\u{2028}\u{2029}]*$").replace(&u, "");
    let u = re!("/+$").replace(&u, "");
    re!(r"\.(md|html?)$").replace(&u, "").into_owned()
}

// ---------- numbers ----------

/// The numbers in a text, with thousands separators and leading zeros removed.
fn nums_of(text: &str) -> Vec<String> {
    let mut t: String = text
        .chars()
        .map(|c| match c {
            '\u{2009}' | '\u{202F}' | '\u{A0}' => ' ',
            '\u{2212}' => '-',
            c => c,
        })
        .collect();
    for _ in 0..3 {
        t = join_thousands(&t);
    }
    re!(r"[0-9]+(?:\.[0-9]+)?")
        .find_iter(&t)
        .map(|m| {
            let n = m.as_str();
            let zeros = n.len() - n.trim_start_matches('0').len();
            // Leading zeros go, but a zero before a decimal point or at the end stays.
            let keep_one = !n[zeros..].starts_with(|c: char| c.is_ascii_digit());
            n[zeros.saturating_sub(usize::from(keep_one))..].to_string()
        })
        .collect()
}

/// One pass of JavaScript's `t.replace(/(\d),(\d{3})(?!\d)/g, "$1$2")`.
fn join_thousands(t: &str) -> String {
    let chars: Vec<char> = t.chars().collect();
    let digit = |i: usize| chars.get(i).is_some_and(char::is_ascii_digit);
    let mut out = String::with_capacity(t.len());
    let mut i = 0;
    while i < chars.len() {
        if digit(i) && chars.get(i + 1) == Some(&',') && (2..5).all(|k| digit(i + k)) && !digit(i + 5) {
            out.push(chars[i]);
            out.extend(&chars[i + 2..i + 5]);
            i += 5;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

fn is_year(n: &str) -> bool {
    re!("^(19[89][0-9]|20[0-2][0-9])$").is_match(n)
}

// ---------- references ----------

/// Title and authors of arXiv papers by ID (without version), from checks/*/arxiv.tsv.
fn arxiv_records(checks: &std::path::Path) -> Result<HashMap<String, (String, String)>> {
    let mut folders: Vec<String> = fs::read_dir(checks)
        .map_err(|e| format!("{}: {e}", checks.display()))?
        .filter_map(|entry| entry.ok().map(|e| e.file_name().to_string_lossy().into_owned()))
        .collect();
    folders.sort();
    let mut records = HashMap::new();
    for folder in folders {
        let path = checks.join(folder).join("arxiv.tsv");
        if !path.exists() {
            continue;
        }
        for line in read_text(&path)?.split('\n') {
            let c: Vec<&str> = line.split('\t').collect();
            if let Some(&title) = c.get(2)
                && !c[0].is_empty()
                && !title.is_empty()
            {
                let id = re!("v[0-9]+$").replace(c[0], "").into_owned();
                records.insert(id, (title.to_string(), c.get(3).unwrap_or(&"").to_string()));
            }
        }
    }
    Ok(records)
}

/// Lower-case letters and digits only.
fn alnum(s: &str) -> String {
    s.to_lowercase()
        .nfkd()
        .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        .collect()
}

/// A reference's author names (none if `authors` is missing or not a list).
fn authors_of(r: &Value) -> Vec<String> {
    let Some(authors) = r.get("authors").and_then(Value::as_array) else {
        return Vec::new();
    };
    authors
        .iter()
        .map(|a| if a.is_null() { String::new() } else { js_string(Some(a)) })
        .collect()
}

/// A reference's URL in comparable form.
fn ref_url(r: &Value) -> String {
    norm_url(r.get("url").and_then(Value::as_str).unwrap_or_default())
}

fn check_refs(refs: &Map<String, Value>, claims: &Claims, arxiv: &HashMap<String, (String, String)>, log: &mut Log) {
    let claim_urls: HashSet<String> = claims.list.iter().map(|c| norm_url(&c.url)).collect();
    for (k, r) in refs {
        if !js_truthy(r.get("title")) || !js_truthy(r.get("url")) {
            log.err(format!("ref {k}: needs title and url"));
        }
        let authors = authors_of(r);
        if authors.is_empty() && !js_truthy(r.get("org")) {
            log.warn(format!("ref {k}: no authors and no organisation author (org)"));
        }
        if !authors.is_empty() && js_truthy(r.get("org")) {
            log.warn(format!("ref {k}: has both authors and org; org is ignored"));
        }
        let url = ref_url(r);
        if !claim_urls.contains(&url) {
            log.warn(format!(
                "ref {k}: url not cited by any claim in evidence.md ({})",
                js_string(r.get("url"))
            ));
        }
        let Some(id) = url.strip_prefix("arxiv:") else {
            continue;
        };
        if let Some((title, record_authors)) = arxiv.get(id) {
            if alnum(title) != alnum(&js_string(r.get("title"))) {
                log.err(format!("ref {k}: title differs from arXiv record: \"{title}\""));
            }
            let first_author = authors.first().cloned().unwrap_or_default();
            let surname = re!(concat!("[", js_ws!(), "]+"))
                .split(&first_author)
                .last()
                .unwrap_or_default();
            if !surname.is_empty() && !alnum(record_authors).contains(&alnum(surname)) {
                log.err(format!(
                    "ref {k}: first author \"{surname}\" not in arXiv record: {record_authors}"
                ));
            }
        } else {
            log.warn(format!(
                "ref {k}: arXiv {id} not in checks/*-arxiv.tsv, title and authors unchecked"
            ));
        }
    }
}

// ---------- verdict table and claim counts for the methods section ----------

/// The runs in a list such as "r2, r4-r6".
fn runs_of(list: &str) -> Vec<String> {
    list.split(',')
        .map(js_trim)
        .flat_map(|x| match re!("^r([0-9]+)-r([0-9]+)$").captures(x) {
            Some(c) => {
                let (from, to): (u64, u64) = (c[1].parse().unwrap_or(0), c[2].parse().unwrap_or(0));
                (from..=to).map(|i| format!("r{i}")).collect()
            }
            None => vec![x.to_string()],
        })
        .collect()
}

/// Fills in `{{verdicts:runs}}` (the verdict table body) and `{{claims:runs}}` (the number of claims).
fn fill_verdict_tables(src: &str, claims: &Claims) -> String {
    let src = re!(r"\{\{verdicts:([^}]+)\}\}").replace_all(src, |c: &regex::Captures| {
        let rows: Vec<(String, usize, HashMap<&str, usize>)> = runs_of(&c[1])
            .into_iter()
            .map(|run| {
                let mut counts = HashMap::new();
                let mut n = 0;
                for claim in claims.list.iter().filter(|claim| claim.run == run) {
                    *counts.entry(verdict_tally(&claim.verdict)).or_insert(0) += 1;
                    n += 1;
                }
                (run, n, counts)
            })
            .collect();
        let count = |counts: &HashMap<&str, usize>, col: &str| counts.get(col).copied().unwrap_or(0);
        let all: usize = rows.iter().map(|r| r.1).sum();
        let mut html = format!(
            r#"<thead><tr><th>Report</th><th class="num">Claims checked</th>{}</tr></thead><tbody>"#,
            VERDICT_COLUMNS
                .map(|col| format!(r#"<th class="num">{col}</th>"#))
                .concat()
        );
        for (run, n, counts) in &rows {
            html += &format!(
                r#"<tr><td>Report {}</td><td class="num">{}</td>{}</tr>"#,
                run.chars().skip(1).collect::<String>(),
                en_us(*n),
                VERDICT_COLUMNS
                    .map(|col| format!(r#"<td class="num">{}</td>"#, en_us(count(counts, col))))
                    .concat()
            );
        }
        let totals = VERDICT_COLUMNS.map(|col| {
            let total: usize = rows.iter().map(|r| count(&r.2, col)).sum();
            format!(
                r#"<td class="num">{}<span class="pct"> ({}%)</span></td>"#,
                en_us(total),
                to_fixed_1(100.0 * total as f64 / all as f64)
            )
        });
        html + &format!(
            r#"<tr class="total"><td>Total</td><td class="num">{}</td>{}</tr></tbody>"#,
            en_us(all),
            totals.concat()
        )
    });
    re!(r"\{\{claims:([^}]+)\}\}")
        .replace_all(&src, |c: &regex::Captures| {
            let runs = runs_of(&c[1]);
            en_us(claims.list.iter().filter(|claim| runs.contains(&claim.run)).count())
        })
        .into_owned()
}

/// JavaScript's `x.toFixed(1)` for a non-negative number (an exact tie rounds up).
fn to_fixed_1(x: f64) -> String {
    let quarters = x * 4.0;
    let tie = quarters.fract() == 0.0 && quarters % 2.0 == 1.0;
    format!("{:.1}", if tie { x + 0.05 } else { x })
}

// ---------- headings and tables: numbering ----------

/// Section and table numbers, and the label of every element a cross-reference can point to.
#[derive(Default)]
struct Numbering {
    h2: usize,
    h3: usize,
    h4: usize,
    tables: usize,
    labels: HashMap<String, String>,
}

impl Numbering {
    /// Numbers `<h2>`/`<h3>`/`<h4>` headings (unless class "unnumbered") and gives every heading an id.
    fn headings(&mut self, src: &str) -> String {
        let mut out = String::with_capacity(src.len());
        let mut pos = 0;
        let mut search = 0;
        while let Some(found) = src[search..].find("<h") {
            let start = search + found;
            search = start + 1;
            let Some(heading) = parse_heading(src, start) else {
                continue;
            };
            out += &src[pos..start];
            out += &self.number_heading(&heading);
            pos = heading.end;
            search = heading.end;
        }
        out + &src[pos..]
    }

    fn number_heading(&mut self, h: &Heading) -> String {
        let (tag, inner) = (h.tag, h.inner);
        let mut attrs = h.attrs.to_string();
        let id = match re!(r#"id="([^"]+)""#).captures(&attrs) {
            Some(c) => c[1].to_string(),
            None => {
                let id = format!("sec-{}", slug(inner));
                attrs += &format!(r#" id="{id}""#);
                id
            }
        };
        if re!(r#"class="[^"]*unnumbered"#).is_match(&attrs) {
            return format!("<{tag}{attrs}>{inner}</{tag}>");
        }
        let num = if tag == "h2" {
            self.h2 += 1;
            self.h3 = 0;
            self.h4 = 0;
            self.h2.to_string()
        } else if tag == "h3" {
            self.h3 += 1;
            self.h4 = 0;
            format!("{}.{}", self.h2, self.h3)
        } else {
            self.h4 += 1;
            format!("{}.{}.{}", self.h2, self.h3, self.h4)
        };
        self.labels.insert(id, format!("Section {num}"));
        format!(r#"<{tag}{attrs} data-num="{num}"><span class="secnum">{num}</span>{inner}</{tag}>"#)
    }

    /// Numbers the tables that have a caption.
    fn tables(&mut self, src: &str) -> String {
        re!(concat!("<table([^>]*)>([", js_ws!(), "]*)<caption>"))
            .replace_all(src, |c: &regex::Captures| {
                self.tables += 1;
                let attrs = &c[1];
                if let Some(id) = re!(r#"id="([^"]+)""#).captures(attrs) {
                    self.labels.insert(id[1].to_string(), format!("Table {}", self.tables));
                }
                format!(
                    r#"<table{attrs}>{}<caption><span class="label">Table {}.</span> "#,
                    &c[2], self.tables
                )
            })
            .into_owned()
    }

    /// Replaces `[[id]]` with a link labelled "Section n" or "Table n".
    fn cross_references(&self, src: &str, log: &mut Log) -> String {
        re!(r"\[\[([a-z0-9-]+)\]\]")
            .replace_all(src, |c: &regex::Captures| match self.labels.get(&c[1]) {
                Some(label) => format!(r##"<a class="xref" href="#{}">{label}</a>"##, &c[1]),
                None => {
                    log.err(format!("cross-reference [[{}]] has no target", &c[1]));
                    c[0].to_string()
                }
            })
            .into_owned()
    }
}

/// An `<h2>`, `<h3>` or `<h4>` element in the source.
struct Heading<'a> {
    tag: &'a str,
    attrs: &'a str,
    inner: &'a str,
    /// Where the element ends in the source.
    end: usize,
}

/// The heading starting at `start`, as JavaScript's `/<(h2|h3|h4)([^>]*)>([\s\S]*?)<\/\1>/` matches it.
fn parse_heading(src: &str, start: usize) -> Option<Heading<'_>> {
    let tag = src
        .get(start + 1..start + 3)
        .filter(|t| *t == "h2" || *t == "h3" || *t == "h4")?;
    let attrs_start = start + 3;
    let attrs_end = attrs_start + src[attrs_start..].find('>')?;
    let inner_start = attrs_end + 1;
    let close = format!("</{tag}>");
    let inner_end = inner_start + src[inner_start..].find(&close)?;
    Some(Heading {
        tag,
        attrs: &src[attrs_start..attrs_end],
        inner: &src[inner_start..inner_end],
        end: inner_end + close.len(),
    })
}

/// An id made from a heading's text.
fn slug(s: &str) -> String {
    let s = s.to_lowercase();
    let s = re!("<[^>]+>").replace_all(&s, "");
    let s = re!("[^a-z0-9]+").replace_all(&s, "-");
    re!("^-|-$").replace_all(&s, "").into_owned()
}

// ---------- evidence statements ----------

struct Statement {
    n: usize,
    /// The number of the section it is in.
    sec: String,
    text: String,
    ids: Vec<String>,
    calc: Option<String>,
    refuted: bool,
}

/// The first `units` UTF-16 units of `s`, cut back to the end of the last whole word so the appendix
/// never shows half a word. Falls back to the plain cut when the text has no space in its second half.
fn word_prefix(s: &str, units: usize) -> String {
    let cut = js_prefix(s, units);
    let next = s[cut.len().min(s.len())..].chars().next();
    if cut.len() <= s.len() && s.is_char_boundary(cut.len()) && next.is_none_or(char::is_whitespace) {
        return cut.trim_end().to_string();
    }
    match cut.rfind(char::is_whitespace) {
        Some(i) if i >= cut.len() / 2 => cut[..i]
            .trim_end_matches(|c: char| c.is_whitespace() || ",;:([{\"“‘-–".contains(c))
            .to_string(),
        _ => cut,
    }
}

/// Checks each `<ev c="C-1, C-2" [calc="…"] [refuted]>…</ev>` statement against its claims and turns it into a
/// numbered span.
fn evidence_statements(
    src: &str,
    claims: &Claims,
    refs: &Map<String, Value>,
    log: &mut Log,
) -> (String, Vec<Statement>) {
    let mut statements = Vec::new();
    let out = re!(concat!("<ev[", js_ws!(), "]+([^>]*)>((?s:.)*?)</ev>"))
        .replace_all(src, |c: &regex::Captures| {
            let (attrs, inner) = (&c[1], &c[2]);
            let ids: Vec<String> = re!(concat!("[", js_ws!(), ",]+"))
                .split(re!(r#"c="([^"]*)""#).captures(attrs).map_or("", |a| a.get(1).map_or("", |m| m.as_str())))
                .filter(|id| !id.is_empty())
                .map(str::to_string)
                .collect();
            let calc = re!(r#"calc="([^"]*)""#)
                .captures(attrs)
                .map(|a| a[1].to_string())
                .filter(|calc| !calc.is_empty());
            let refuted = re!(r"(?-u:\b)refuted(?-u:\b)").is_match(attrs);
            let n = statements.len() + 1;
            let text = plain(inner);
            let before = &src[..c.get(0).map_or(0, |m| m.start())];
            let sec = re!(r#"data-num="([0-9.]+)""#)
                .captures_iter(before)
                .last()
                .map_or(String::new(), |h| h[1].to_string());
            if ids.is_empty() {
                log.err(format!("S{n}: no claim IDs: \"{}\"", js_prefix(&text, 70)));
            }
            let rows: Vec<Option<&Claim>> = ids.iter().map(|id| claims.get(id)).collect();
            for (id, row) in ids.iter().zip(&rows) {
                if row.is_none() {
                    log.err(format!("S{n}: unknown claim {id}"));
                }
            }
            let ok: Vec<&Claim> = rows.into_iter().flatten().collect();
            for claim in &ok {
                let class = verdict_class(&claim.verdict);
                if BAD.contains(&class) && !refuted {
                    log.err(format!(
                        "S{n}: cites {} whose verdict is {class}; rephrase, or mark refuted if the statement is about the error",
                        claim.id
                    ));
                }
            }
            for claim in &ok {
                if let Some(bad) = mixed_bad(&claim.verdict)
                    && !refuted
                {
                    log.warn(format!(
                        "S{n}: {} is mixed (part of it is {bad}); make sure the statement uses only the part that held",
                        claim.id
                    ));
                }
            }
            let have: HashSet<String> = ok.iter().flat_map(|claim| nums_of(&claim.text)).collect();
            let calc_nums: HashSet<String> = calc.as_deref().map(nums_of).unwrap_or_default().into_iter().collect();
            let mut missing: Vec<String> = Vec::new();
            for x in nums_of(&text) {
                if !have.contains(&x) && !is_year(&x) && !calc_nums.contains(&x) && !missing.contains(&x) {
                    missing.push(x);
                }
            }
            if !missing.is_empty() {
                log.err(format!(
                    "S{n}: numbers not in cited claims {}: {} | \"{}\"",
                    ids.join(","),
                    missing.join(", "),
                    js_prefix(&text, 90)
                ));
            }
            if let Some(calc) = &calc {
                let inputs: Vec<String> = nums_of(calc.split('=').next().unwrap_or_default())
                    .into_iter()
                    .filter(|x| !have.contains(x))
                    .collect();
                if !inputs.is_empty() {
                    log.err(format!("S{n}: calc inputs not in cited claims: {}", inputs.join(", ")));
                }
            }
            let keys: Vec<&str> = re!("@([A-Za-z0-9_-]+)")
                .captures_iter(inner)
                .map(|k| k.get(1).map_or("", |m| m.as_str()))
                .collect();
            if keys.is_empty() {
                log.warn(format!("S{n}: no reference cited: \"{}\"", js_prefix(&text, 70)));
            }
            let mut claim_urls: Vec<String> = Vec::new();
            for claim in &ok {
                let url = norm_url(&claim.url);
                if !claim_urls.contains(&url) {
                    claim_urls.push(url);
                }
            }
            for k in keys {
                if let Some(r) = refs.get(k).filter(|r| js_truthy(Some(r)))
                    && !claim_urls.contains(&ref_url(r))
                {
                    log.warn(format!(
                        "S{n}: [@{k}] ({}) is not the source of any cited claim ({})",
                        js_string(r.get("url")),
                        claim_urls.join(" ")
                    ));
                }
            }
            let span = format!(r#"<span class="ev" id="s{n}" data-c="{}">{inner}</span>"#, ids.join(" "));
            statements.push(Statement { n, sec, text, ids, calc, refuted });
            span
        })
        .into_owned();
    (out, statements)
}

/// The text of an HTML fragment, without tags, citations and cross-references.
fn plain(html: &str) -> String {
    let s = re!("<[^>]+>").replace_all(html, "");
    let s = re!(r"\[@[^\]]+\]").replace_all(&s, "");
    let s = re!(r"\[\[[^\]]+\]\]").replace_all(&s, "");
    let s = re!("&[a-z]+;").replace_all(&s, " ");
    let s = re!(concat!("[", js_ws!(), "]+")).replace_all(&s, " ");
    let s = re!(concat!("[", js_ws!(), "]+([.,;:)])")).replace_all(&s, "$1");
    js_trim(&s).to_string()
}

// ---------- citations, numbered by first appearance ----------

/// Replaces `[@key; @key2]` with numbered links; returns the keys in citation order.
fn citations(src: &str, refs: &Map<String, Value>, log: &mut Log) -> (String, Vec<String>) {
    let mut order: Vec<String> = Vec::new();
    let out = re!(r"\[(@[^\]]+)\]")
        .replace_all(src, |c: &regex::Captures| {
            let keys: Vec<String> = re!(concat!(";[", js_ws!(), "]*"))
                .split(&c[1])
                .map(|k| js_trim(k.strip_prefix('@').unwrap_or(k)).to_string())
                .collect();
            let mut links: Vec<(usize, String)> = keys
                .iter()
                .map(|k| {
                    let num = if js_truthy(refs.get(k)) {
                        if !order.contains(k) {
                            order.push(k.clone());
                        }
                        (order.iter().position(|o| o == k).unwrap_or(0) + 1).to_string()
                    } else {
                        log.err(format!("unknown reference [@{k}]"));
                        "?".to_string()
                    };
                    (
                        num.parse().unwrap_or(usize::MAX),
                        format!(r##"<a href="#ref-{k}">{num}</a>"##),
                    )
                })
                .collect();
            // Numeric order inside one citation, each source once.
            links.sort();
            links.dedup();
            let links: Vec<String> = links.into_iter().map(|(_, l)| l).collect();
            format!(r#"<span class="cite">[{}]</span>"#, links.join(", "))
        })
        .into_owned();
    (out, order)
}

/// Public-style body: no internal IDs before the back matter.
fn check_public_body(body: &str, log: &mut Log) {
    let body = re!("<[^>]+>").replace_all(body, " ");
    for (pattern, what) in [
        (re!(r"(?-u:\b)C-[0-9]{2,4}(?-u:\b)"), "claim ID"),
        (re!(r"(?-u:\b)r[0-9]{1,2}(?-u:\b)"), "run number"),
        (re!(r"evidence\.md|checks/|reports/"), "internal file path"),
    ] {
        if let Some(m) = pattern.find(&body) {
            log.err(format!(
                "{what} \"{}\" in the main text; keep these in the appendix",
                m.as_str()
            ));
        }
    }
}

// ---------- references and appendix ----------

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// A meta field as text, or `default` if it is missing or empty.
fn meta_text(meta: &Value, key: &str, default: &str) -> String {
    if js_truthy(meta.get(key)) {
        js_string(meta.get(key))
    } else {
        default.to_string()
    }
}

fn author_list(a: &[String]) -> String {
    match a.len() {
        0..=2 => a.join(" and "),
        7.. => format!("{} et al.", a[0]),
        n => format!("{}, and {}", a[..n - 1].join(", "), a[n - 1]),
    }
}

/// One entry of the reference list.
fn reference_entry(k: &str, i: usize, r: &Value) -> String {
    let field = |name: &str| r.get(name);
    let authors = authors_of(r);
    let mut parts = Vec::new();
    if !authors.is_empty() {
        parts.push(format!("{},", esc(&author_list(&authors))));
    } else if js_truthy(field("org")) {
        // organisation as author (corporate authorship)
        parts.push(format!("{},", esc(&js_string(field("org")))));
    }
    parts.push(format!("“{},”", esc(&js_string(field("title")))));
    let venue_is_org = js_truthy(field("org")) && authors.is_empty() && field("venue") == field("org");
    if js_truthy(field("venue")) && !venue_is_org {
        parts.push(format!("<i>{}</i>,", esc(&js_string(field("venue")))));
    }
    let date = ["date", "year"]
        .into_iter()
        .map(field)
        .find(|v| js_truthy(*v))
        .map_or("n.d.".into(), js_string);
    parts.push(format!("{}.", esc(date.strip_suffix('.').unwrap_or(&date))));
    if js_truthy(field("note")) {
        parts.push(format!("{}.", esc(&js_string(field("note")))));
    }
    let url = esc(&js_string(field("url")));
    parts.push(format!(r#"[Online]. Available: <a href="{url}">{url}</a>"#));
    if js_truthy(field("accessed")) {
        parts.push(format!("(accessed {})", esc(&js_string(field("accessed")))));
    }
    format!(
        r#"<li id="ref-{k}"><span class="refnum">[{}]</span> {}</li>"#,
        i + 1,
        parts.join(" ")
    )
}

/// The reference list and the evidence map (Appendix A).
fn appendix(refs: &Map<String, Value>, order: &[String], statements: &[Statement]) -> String {
    let references: Vec<String> = order
        .iter()
        .enumerate()
        .map(|(i, k)| reference_entry(k, i, &refs[k.as_str()]))
        .collect();
    let rows: Vec<String> = statements
        .iter()
        .map(|s| {
            let text = if utf16_len(&s.text) > 110 { format!("{}…", word_prefix(&s.text, 107)) } else { s.text.clone() };
            let calc = s
                .calc
                .as_ref()
                .map_or(String::new(), |calc| format!(r#"<br><span class="calc">calculated: {}</span>"#, esc(calc)));
            let refuted = if s.refuted { r#"<br><span class="calc">describes an error in a report</span>"# } else { "" };
            format!(
                r##"<tr><td><a href="#s{n}">S{n}</a></td><td>{}</td><td>{}{calc}{refuted}</td><td class="ids">{}</td></tr>"##,
                if s.sec.is_empty() { "Abs." } else { s.sec.as_str() },
                esc(&text),
                s.ids.iter().map(|id| format!("<span>{id}</span>")).collect::<Vec<_>>().join(", "),
                n = s.n
            )
        })
        .collect();
    format!(
        r#"
<h2 class="unnumbered" id="references">References</h2>
<ol class="references">
{}
</ol>
<h2 class="unnumbered" id="appendix-evidence-map">Appendix A. Evidence map</h2>
<p class="small">Each evidence statement in the text is listed with the claim IDs it rests on in the project's claim log, where every claim has its verdict, the source sentence and the URL. Report <i>n</i> in the text is run r<i>n</i> in the claim log. Statements marked “calculated” combine figures from the cited claims; the calculation is shown.</p>
<table class="evmap"><thead><tr><th>#</th><th>Sec.</th><th>Statement (start)</th><th>Claim IDs</th></tr></thead><tbody>
{}
</tbody></table>"#,
        references.join("\n"),
        rows.join("\n")
    )
}
