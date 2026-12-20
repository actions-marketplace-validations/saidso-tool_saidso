//! Makes a readable Markdown copy of a saved Gemini share-page text, and checks it.
//!
//! Usage:
//!   `cargo run --release --bin readable-report -- docs/research/reports/r02/saved.md docs/research/reports/r02/report.md`  (convert, check, write)
//!   `cargo run --release --bin readable-report -- --check docs/research/reports/r02/saved.md docs/research/reports/r02/report.md`  (re-check an existing copy)
//!   `--debug` lists each table and heading found on stderr.
//!
//! The saved text (document.body.innerText) has no headings and its tables are one cell
//! per line. This rebuilds headings and tables. Wording is never changed: only whitespace
//! and Markdown markup are added, the share page's menu text is dropped, and in maths
//! formulas the duplicate italic glyphs are dropped.
//!
//! The check: after removing whitespace, zero-width characters, math-italic glyphs, the
//! characters # * | - and backslash, "<br>", the repeated row labels, and lines starting
//! with ">" (notes added at the top), both texts must be identical, character for
//! character. A copy that fails is not written.
//!
//! String handling follows Python's (the original was Python): `\s` and `strip()` use
//! Python's white space, and lengths and offsets count code points.

use std::process::ExitCode;
use std::sync::LazyLock;

use regex::Regex;
use research_tools::read_text_python;

const USAGE: &str = "Make a readable Markdown copy of a saved Gemini share-page text, and check it.

    cargo run --release --bin readable-report -- reports/saved/r2.md reports/r2.md        # convert, check, write
    cargo run --release --bin readable-report -- --check reports/saved/r2.md reports/r2.md  # re-check an existing copy

The saved text (document.body.innerText) has no headings and its tables are one
cell per line. This rebuilds headings and tables. Wording is never changed: only
whitespace and Markdown markup are added, the share page's menu text is dropped,
and in maths formulas the duplicate italic glyphs are dropped.

The check: after removing whitespace, zero-width characters, math-italic glyphs,
the characters # * | - and backslash, \"<br>\", the repeated row labels, and lines starting
with \">\" (notes added at the top), both texts must be identical, character for
character. A copy that fails is not written.
";

/// Zero-width characters.
const ZW: &str = "\u{200b}\u{200c}\u{200d}\u{feff}";
/// Python's `\s` (`str.isspace`), for use inside a regex character class.
const PY_SPACE: &str =
    r"\t\n\x0B\x0C\r\x1C-\x1F \x85\xA0\u{1680}\u{2000}-\u{200A}\u{2028}\u{2029}\u{202F}\u{205F}\u{3000}";
/// Python's `\w` for text, for use inside a regex character class.
const PY_WORD: &str = r"\p{L}\p{N}_";

/// Mathematical alphanumeric symbols (KaTeX's italic glyphs).
fn is_math(c: char) -> bool {
    ('\u{1D400}'..='\u{1D7FF}').contains(&c)
}

/// Python's `str.isspace` for one character.
fn is_py_space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

/// `s.strip()`.
fn strip(s: &str) -> &str {
    s.trim_matches(is_py_space)
}

/// `s.strip(chars)`.
fn strip_chars<'a>(s: &'a str, chars: &str) -> &'a str {
    s.trim_matches(|c| chars.contains(c))
}

/// `len(s)` in code points.
fn len(s: &str) -> usize {
    s.chars().count()
}

/// `s[start:end]` in code points.
fn slice(s: &str, start: usize, end: usize) -> String {
    s.chars().skip(start).take(end.saturating_sub(start)).collect()
}

/// `f"{n:,}"`.
fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(d);
    }
    out
}

/// Python's `repr` of a string, for an error message: control, space-like and
/// zero-width characters are escaped.
fn repr(s: &str) -> String {
    let quote = if s.contains('\'') && !s.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::from(quote);
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\t' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if c.is_control() || (c != ' ' && is_py_space(c)) || ZW.contains(c) || c == '\u{ad}' => {
                let code = c as u32;
                if code <= 0xff {
                    out.push_str(&format!("\\x{code:02x}"));
                } else {
                    out.push_str(&format!("\\u{code:04x}"));
                }
            }
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

/// The saved lines, without the share page's "Gemini" title and closing menu text.
fn load(path: &str) -> Result<Vec<String>, String> {
    let mut lines: Vec<String> = read_text_python(path)?.split('\n').map(str::to_string).collect();
    if lines.first().is_some_and(|l| strip(l) == "Gemini") {
        lines.remove(0);
    }
    if let Some(i) = lines.iter().rposition(|l| strip(l) == "Report unsafe content") {
        lines.truncate(i);
    }
    Ok(lines)
}

/// KaTeX formulas come out as one glyph per line (an italic math copy plus a plain copy,
/// zero-width spaces, stray tabs). Joins each such run back into the surrounding sentence
/// and drops the italic duplicate glyphs.
fn fix_math(lines: &[String]) -> Vec<String> {
    let edge = format!(" \t{ZW}");
    let short = |l: &str| len(strip_chars(l, &edge)) <= 25;
    let has_math = |l: &str| l.chars().any(is_math);
    let is_frag = |l: &str| short(l) || has_math(l);
    let (mut out, mut i, n): (Vec<String>, usize, usize) = (Vec::new(), 0, lines.len());
    while i < n {
        if has_math(&lines[i]) && short(&lines[i]) {
            // The run starts here; the previous output line is the sentence it belongs to.
            let mut j = i;
            while j < n && (strip_chars(&lines[j], &edge).is_empty() || is_frag(&lines[j])) {
                j += 1;
            }
            let joined: String = lines[i..j]
                .iter()
                .filter(|l| {
                    !strip_chars(l, &edge).is_empty()
                        && !l.chars().all(|c| is_math(c) || is_py_space(c) || ZW.contains(c))
                })
                .flat_map(|l| l.chars().filter(|&c| c != '\t' && !ZW.contains(c) && !is_math(c)))
                .collect();
            let prev = if out.last().is_some_and(|l| !strip(l).is_empty()) {
                out.pop()
            } else {
                None
            };
            let next = (j < n && !strip(&lines[j]).is_empty()).then(|| lines[j].clone());
            i = j + usize::from(next.is_some());
            out.push(format!(
                "{}{joined}{}",
                prev.unwrap_or_default(),
                next.unwrap_or_default()
            ));
            continue;
        }
        out.push(lines[i].clone());
        i += 1;
    }
    out
}

/// A table header: no leading blank, at least one tab, and every cell non-empty.
fn is_header(line: &str) -> bool {
    match line.chars().next() {
        None | Some(' ' | '\t' | '\u{a0}') => false,
        _ => line.contains('\t') && line.split('\t').all(|c| !strip(c).is_empty()),
    }
}

/// A cell's paragraphs.
fn paras(cell: &str) -> Vec<String> {
    static BREAK: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!(r"\n[{PY_SPACE}]*\n")).unwrap());
    BREAK
        .split(strip(cell))
        .map(strip)
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect()
}

struct Table {
    header: Vec<String>,
    rows: Vec<Vec<String>>,
    /// The line after the table.
    next: usize,
}

/// `lines[start]` is a header line. Reads rows of cells separated by tabs, where a cell
/// may span lines and a row ends at the end of the line its last cell starts on.
fn parse_table(lines: &[String], start: usize) -> Result<Table, String> {
    let header: Vec<String> = lines[start].split('\t').map(|c| strip(c).to_string()).collect();
    let width = header.len();
    let rest = lines[start + 1..].join("\n");
    let line_of = |offset: usize| start + 1 + rest[..offset].matches('\n').count();
    let mut pos = 0;
    let mut rows = Vec::new();
    while let Some(t1) = rest[pos..].find('\t').map(|t| pos + t) {
        let c1 = &rest[pos..t1];
        // Stop if c1 does not look like a first cell, or the tab is on a new header line.
        let line_start = rest[..t1].rfind('\n').map_or(0, |b| b + 1);
        let line_end = rest[t1..].find('\n').map_or(rest.len(), |b| t1 + b);
        let tab_line = &rest[line_start..line_end];
        let nonempty = c1.split('\n').filter(|l| !strip_chars(l, " \u{a0}").is_empty()).count();
        if nonempty > 3 || len(strip(c1)) > 400 {
            break;
        }
        // A header-shaped line is a compact row only if it has the same width and nothing precedes it.
        if is_header(tab_line) && (nonempty > 1 || tab_line.split('\t').count() != width) {
            break;
        }
        let mut cells = vec![c1.to_string()];
        let mut p = t1 + 1;
        let mut complete = true;
        for _ in 0..width - 2 {
            let Some(t) = rest[p..].find('\t').map(|t| p + t) else {
                complete = false;
                break;
            };
            cells.push(rest[p..t].to_string());
            p = t + 1;
        }
        if !complete {
            break;
        }
        // Last cell: from p to the end of the line its content starts on
        // (Gemini ends a table row with a newline; the next row's first cell follows).
        let after = &rest[p..];
        let cs = p + after.len() - after.trim_start_matches([' ', '\n', '\u{a0}']).len();
        let ce = rest[cs..].find('\n').map_or(rest.len(), |b| cs + b);
        if rest[cs..ce].contains('\t') {
            return Err(format!(
                "ValueError: misaligned row near line {}: {}",
                line_of(cs),
                repr(&slice(&rest[cs..], 0, 80))
            ));
        }
        cells.push(rest[p..ce].to_string());
        rows.push(cells);
        pos = ce;
    }
    // pos is the newline ending the last row (or the end of the text): resume on the next line.
    Ok(Table {
        header,
        rows,
        next: line_of(pos) + 1,
    })
}

static NUMBERED: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!(r"^\d+\.[{PY_SPACE}]")).unwrap());

fn heading_level(s: &str, first: bool) -> usize {
    static LEVEL2: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(
            r"^(?:(?:Question|Questions)[{PY_SPACE}]*\(?\d|Part [{PY_WORD}]+:|Conclusion|Methodolog|Top Three|Three Studies|Studies That Would|Summary|Executive)"
        ))
        .unwrap()
    });
    // `Q\d\b` and `Registry\b`: the next character must not be a word character.
    static Q_NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^Q\d").unwrap());
    static WORD_START: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!("^[{PY_WORD}]")).unwrap());
    let word_ends = |prefix_len: usize| !WORD_START.is_match(&s[prefix_len..]);
    let q_number = Q_NUMBER.find(s).is_some_and(|m| word_ends(m.end()));
    let registry = s.starts_with("Registry") && word_ends("Registry".len());
    if first {
        1
    } else if LEVEL2.is_match(s) || q_number || registry || s.contains("Would Most Change") {
        2
    } else if NUMBERED.is_match(s) {
        4
    } else {
        3
    }
}

fn is_heading(s: &str) -> bool {
    static QUOTED: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!(":[{PY_SPACE}]*[\"“]")).unwrap());
    let s = strip_chars(s, " \u{a0}");
    let limit = if NUMBERED.is_match(s) && s.contains(" — ") {
        260
    } else {
        160
    };
    if s.is_empty() || len(s) > limit || s.contains('\t') {
        return false;
    }
    // "Label: "quoted finding"" is a paragraph, not a heading.
    if QUOTED.is_match(s) {
        return false;
    }
    let ends_like_sentence = s.ends_with(['.', ',', ';', ':']);
    if ends_like_sentence || ["http", "\"", "(", "“"].iter().any(|p| s.starts_with(p)) {
        return false;
    }
    !s.chars().next().is_some_and(char::is_lowercase)
}

/// Renders a table as a Markdown pipe table, or, when cells are long, as one block per
/// row (first cell in bold, then one bullet per column). Returns the lines and whether
/// it used blocks.
fn render_table(header: &[String], rows: &[Vec<String>]) -> (Vec<String>, bool) {
    let width = header.len();
    let longest = rows.iter().flatten().map(|c| len(strip(c))).max().unwrap_or(0);
    let mut out = Vec::new();
    if longest > 160 || (width >= 5 && longest > 60) {
        for row in rows {
            if let Some((name, more)) = paras(&row[0]).split_first() {
                out.push(format!("**{}**", name.replace("**", "")));
                for p in more {
                    out.push(String::new());
                    out.push(p.clone());
                }
                out.push(String::new());
            }
            for (label, cell) in header[1..].iter().zip(&row[1..]) {
                let ps = paras(cell);
                let Some((lead, more)) = ps.split_first() else {
                    out.push(format!("- **{label}:**"));
                    continue;
                };
                out.push(format!("- **{label}:** {lead}"));
                for p in more {
                    out.push(String::new());
                    out.push(format!("  {}", p.replace('\n', "\n  ")));
                }
            }
            out.push(String::new());
        }
        return (out, true);
    }
    let esc = |s: &str| s.replace('|', "\\|");
    let cell = |c: &str| {
        paras(c)
            .iter()
            .map(|p| esc(p).replace('\n', "<br>"))
            .collect::<Vec<_>>()
            .join("<br>")
    };
    out.push(format!(
        "| {} |",
        header.iter().map(|h| esc(h)).collect::<Vec<_>>().join(" | ")
    ));
    out.push(format!("|{}", "---|".repeat(width)));
    for row in rows {
        out.push(format!(
            "| {} |",
            row.iter().map(|c| cell(c)).collect::<Vec<_>>().join(" | ")
        ));
    }
    out.push(String::new());
    (out, false)
}

/// The readable lines, and the header lines of tables rendered as blocks.
fn convert(lines: &[String], debug: bool) -> Result<(Vec<String>, Vec<String>), String> {
    let edge = format!(" \t\u{a0}{ZW}");
    let (mut out, mut block_headers) = (Vec::new(), Vec::new());
    let (mut i, mut first) = (0, true);
    while i < lines.len() {
        let line = &lines[i];
        let s = strip_chars(line, &edge);
        if s.is_empty() {
            i += 1;
            continue;
        }
        if is_header(line) {
            let table = parse_table(lines, i)?;
            if !table.rows.is_empty() {
                let (block, as_blocks) = render_table(&table.header, &table.rows);
                if as_blocks {
                    block_headers.push(line.clone());
                }
                if debug {
                    let firsts: Vec<String> = table
                        .rows
                        .iter()
                        .take(50)
                        .map(|r| paras(&r[0]).first().map(|p| slice(p, 0, 30)).unwrap_or_default())
                        .collect();
                    eprintln!(
                        "TABLE line {}: {} cols, {} rows, {}; first cells: {}",
                        i + 1,
                        table.header.len(),
                        table.rows.len(),
                        if as_blocks { "records" } else { "pipe" },
                        firsts.join(" / ")
                    );
                }
                out.extend(block);
                i = table.next;
                continue;
            }
        }
        if is_heading(s) {
            let level = heading_level(s, first);
            if debug {
                eprintln!("H{level} line {}: {s}", i + 1);
            }
            out.push(format!("{} {s}", "#".repeat(level)));
        } else {
            // Gemini puts a literal "* " or "- " at line start only for bullets; keep text as is.
            out.push(line.trim_end_matches(is_py_space).to_string());
        }
        out.push(String::new());
        first = false;
        i += 1;
    }
    while out.last().is_some_and(String::is_empty) {
        out.pop();
    }
    Ok((out, block_headers))
}

/// "OK: ..." if the readable text keeps every character of the saved text, in order.
fn check(saved: &[String], block_headers: &[String], readable: &str) -> Result<String, String> {
    let mut raw = saved.to_vec();
    let mut labels: Vec<String> = Vec::new();
    for header in block_headers {
        // Block-style tables repeat the header labels per row instead.
        let at = raw
            .iter()
            .position(|l| l == header)
            .ok_or("ValueError: list.remove(x): x not in list")?;
        raw.remove(at);
        for label in header.split('\t').skip(1).map(strip) {
            if !labels.iter().any(|l| l == label) {
                labels.push(label.to_string());
            }
        }
    }
    labels.sort_by_key(|l| std::cmp::Reverse(len(l)));
    let mut out = readable
        .split('\n')
        .filter(|l| !l.starts_with('>'))
        .collect::<Vec<_>>()
        .join("\n");
    out = out.replace("<br>", "");
    for label in &labels {
        out = out.replace(&format!("- **{label}:**"), "");
    }
    let norm = |s: &str| -> Vec<char> {
        s.chars()
            .filter(|&c| !(is_py_space(c) || ZW.contains(c) || is_math(c) || "#*|\\-".contains(c)))
            .collect()
    };
    let (a, b) = (norm(&raw.join("\n")), norm(&out));
    if a == b {
        return Ok(format!("OK: {} characters match", thousands(a.len())));
    }
    let shorter = a.len().min(b.len());
    let i = (0..shorter).find(|&k| a[k] != b[k]).unwrap_or(shorter);
    let around = |v: &[char]| -> String {
        let from = i.saturating_sub(80).min(v.len());
        v[from..(i + 80).min(v.len())].iter().collect()
    };
    Ok(format!(
        "MISMATCH at character {i} (saved {}, readable {})\n  saved:    {}\n  readable: {}",
        thousands(a.len()),
        thousands(b.len()),
        around(&a),
        around(&b)
    ))
}

fn run() -> Result<ExitCode, String> {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let paths: Vec<&String> = argv.iter().filter(|a| !a.starts_with("--")).collect();
    let [src, dst] = paths[..] else {
        eprintln!("{USAGE}");
        return Ok(ExitCode::FAILURE);
    };
    let flag = |name: &str| argv.iter().any(|a| a == name);
    let lines = load(src)?;
    let (out, block_headers) = convert(&fix_math(&lines), flag("--debug"))?;
    let text = if flag("--check") {
        read_text_python(dst)?
    } else {
        out.join("\n") + "\n"
    };
    let result = check(&lines, &block_headers, &text)?;
    println!("{dst}: {result}");
    if !result.starts_with("OK") {
        return Ok(ExitCode::FAILURE);
    }
    if !flag("--check") {
        std::fs::write(dst, &text).map_err(|e| format!("{dst}: {e}"))?;
    }
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    run().unwrap_or_else(|error| {
        eprintln!("{error}");
        ExitCode::FAILURE
    })
}
