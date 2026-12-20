//! Cross-tabulates Stack Overflow Developer Survey 2026 answers by company size
//! (OrgSize), with "Just me" as its own band.
//!
//! Usage: `cargo run --release --bin so-orgsize-xtab -- <folder holding survey_results_public.csv saved as public.csv>`
//!
//! Data: https://github.com/StackExchange/Survey/raw/refs/heads/main/packages/archive/2026/survey_results_public.csv
//!
//! Prints one Markdown table per question: the ten most common answers (ties in order of
//! first appearance) and the share of each band's respondents giving each. The CSV is
//! read as Python's `csv.DictReader` reads a file opened in text mode.

use std::collections::HashMap;
use std::process::ExitCode;

use research_tools::read_text_python;

const BANDS: [&str; 5] = ["Just me", "<20", "20-99", "100-999", "1000+"];
/// Question columns, and whether each allows several answers (separated by ";").
const QUESTIONS: [(&str, bool); 8] = [
    ("AITrust", false),
    ("AIComplex", false),
    ("AIToolSwitch", false),
    ("AIAdopt", true),
    ("AIAvoid", false),
    ("AIToken", true),
    ("KnowAgentTrust", false),
    ("AICodeAgentHaveWorkedWith", true),
];
const TOP: usize = 10;
/// Python's `csv.field_size_limit()` default, in characters.
const FIELD_LIMIT: usize = 131_072;

/// The band index for an OrgSize answer; `None` for blanks, "NA" and "I don't know".
fn band(org_size: &str) -> Option<usize> {
    match org_size {
        o if o.starts_with("Just me") => Some(0),
        "Less than 20 employees" => Some(1),
        "20 to 99 employees" => Some(2),
        "100 to 499 employees" | "500 to 999 employees" => Some(3),
        "" | "NA" | "I don\u{2019}t know" => None,
        _ => Some(4),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    StartRecord,
    StartField,
    InField,
    InQuotedField,
    QuoteInQuotedField,
    EatNewline,
}

/// Python's `csv.reader` (excel dialect) over text with newlines already normalised to
/// "\n": every line ends with an end-of-line event, a quoted field may span lines, and
/// an empty line is an empty record.
fn parse_csv(text: &str) -> Result<Vec<Vec<String>>, String> {
    let mut records = Vec::new();
    let (mut fields, mut field) = (Vec::new(), String::new());
    let mut field_len = 0;
    let mut state = State::StartRecord;
    let mut line_no = 0;
    // Each line's characters, then `None` for the end of the line.
    for line in text.split_inclusive('\n') {
        line_no += 1;
        for c in line.chars().map(Some).chain([None]) {
            let mut save = false;
            let mut add = None;
            state = match (state, c) {
                (State::StartRecord, None) => State::StartRecord,
                (State::StartRecord | State::StartField, Some('\n')) => {
                    if state == State::StartField {
                        save = true;
                    }
                    State::EatNewline
                }
                (State::StartField, None) => {
                    save = true;
                    State::StartRecord
                }
                (State::StartRecord | State::StartField, Some('"')) => State::InQuotedField,
                (State::StartRecord | State::StartField, Some(',')) => {
                    save = true;
                    State::StartField
                }
                (State::StartRecord | State::StartField, Some(c)) => {
                    add = Some(c);
                    State::InField
                }
                (State::InField | State::QuoteInQuotedField, Some('\n')) => {
                    save = true;
                    State::EatNewline
                }
                (State::InField | State::QuoteInQuotedField, None) => {
                    save = true;
                    State::StartRecord
                }
                (State::InField | State::QuoteInQuotedField, Some(',')) => {
                    save = true;
                    State::StartField
                }
                (State::QuoteInQuotedField, Some('"')) => {
                    add = Some('"');
                    State::InQuotedField
                }
                (State::InField | State::QuoteInQuotedField, Some(c)) => {
                    add = Some(c);
                    State::InField
                }
                (State::InQuotedField, None) => State::InQuotedField,
                (State::InQuotedField, Some('"')) => State::QuoteInQuotedField,
                (State::InQuotedField, Some(c)) => {
                    add = Some(c);
                    State::InQuotedField
                }
                (State::EatNewline, Some('\n')) => State::EatNewline,
                (State::EatNewline, None) => State::StartRecord,
                (State::EatNewline, Some(_)) => {
                    return Err(format!(
                        "_csv.Error: line {line_no}: new-line character seen in unquoted field"
                    ));
                }
            };
            if let Some(c) = add {
                if field_len >= FIELD_LIMIT {
                    return Err(format!(
                        "_csv.Error: line {line_no}: field larger than field limit ({FIELD_LIMIT})"
                    ));
                }
                field.push(c);
                field_len += 1;
            }
            if save {
                fields.push(std::mem::take(&mut field));
                field_len = 0;
            }
        }
        if state == State::StartRecord {
            records.push(std::mem::take(&mut fields));
        }
    }
    // End of data inside a record (only possible within a quoted field).
    if field_len != 0 || state == State::InQuotedField {
        fields.push(field);
        records.push(fields);
    }
    Ok(records)
}

/// Prints the table for one question; fails as Python would on a band with no
/// respondents to it.
fn print_table(rows: &[Vec<String>], column: &HashMap<&str, usize>, question: &str, multi: bool) -> Result<(), String> {
    // `None`: no such column; `Some(None)`: a short row (Python's DictReader gives None).
    fn cell<'a>(column: &HashMap<&str, usize>, row: &'a [String], name: &str) -> Option<Option<&'a str>> {
        column.get(name).map(|&i| row.get(i).map(String::as_str))
    }
    let mut respondents = [0usize; 5];
    let mut counts: [HashMap<&str, usize>; 5] = Default::default();
    // Every answer with its total, in order of first appearance.
    let mut totals: Vec<(&str, usize)> = Vec::new();
    let mut position: HashMap<&str, usize> = HashMap::new();
    for row in rows {
        let org_size = match cell(column, row, "OrgSize") {
            None => "",
            Some(Some(value)) => value,
            Some(None) => {
                return Err("AttributeError: 'NoneType' object has no attribute 'startswith'".into());
            }
        };
        let value = cell(column, row, question).flatten().unwrap_or("");
        let Some(b) = band(org_size) else { continue };
        if value.is_empty() || value == "NA" {
            continue;
        }
        respondents[b] += 1;
        let answers: Vec<&str> = if multi { value.split(';').collect() } else { vec![value] };
        for answer in answers {
            *counts[b].entry(answer).or_default() += 1;
            let at = *position.entry(answer).or_insert_with(|| {
                totals.push((answer, 0));
                totals.len() - 1
            });
            totals[at].1 += 1;
        }
    }
    let band_sizes: Vec<String> = BANDS.iter().zip(respondents).map(|(b, n)| format!("{b} {n}")).collect();
    let mut out = vec![
        String::new(),
        format!("### {question} (respondents per band: {})", band_sizes.join(", ")),
        String::new(),
        format!("| Answer | {} |", BANDS.join(" | ")),
        format!("{}|", "|---".repeat(BANDS.len() + 1)),
    ];
    totals.sort_by_key(|&(_, total)| std::cmp::Reverse(total)); // stable: ties keep first-seen order
    for &(answer, _) in totals.iter().take(TOP) {
        let mut shares = Vec::new();
        for b in 0..BANDS.len() {
            if respondents[b] == 0 {
                return Err("ZeroDivisionError: division by zero".into());
            }
            let count = counts[b].get(answer).copied().unwrap_or(0);
            shares.push(format!("{:.0}%", (100 * count) as f64 / respondents[b] as f64));
        }
        let label: String = answer.chars().take(80).collect();
        out.push(format!("| {label} | {} |", shares.join(" | ")));
    }
    println!("{}", out.join("\n"));
    Ok(())
}

fn run() -> Result<(), String> {
    let folder = std::env::args().nth(1).ok_or("IndexError: list index out of range")?;
    let path = format!("{folder}/public.csv");
    let text = read_text_python(&path)?;
    let mut records = parse_csv(&text)?.into_iter();
    let header = records.next().unwrap_or_default();
    // Like dict(zip(...)): a repeated column name keeps its last position.
    let column: HashMap<&str, usize> = header.iter().enumerate().map(|(i, name)| (name.as_str(), i)).collect();
    let rows: Vec<Vec<String>> = records.filter(|r| !r.is_empty()).collect();
    for (question, multi) in QUESTIONS {
        print_table(&rows, &column, question, multi)?;
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
