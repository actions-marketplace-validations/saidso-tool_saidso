//! Draws a fixed-seed random sample of rule firings from `swechat-rules` output, with the session turns around
//! each firing, for checking by hand. Usernames in paths are masked.
//!
//! Usage: `cargo run --release --bin swechat-sample -- <SWE-chat folder> [n per rule, default 40] [rules, default R1,R2,R3,R4,R5; also R1v2,R1v4,R1v5,R1v5-sample2,R1v6,R1v6fresh,R2v2,R5v2own,R5r21,R5shell]`
//!
//! Writes `<folder>/samples/R1.md` ... `R5.md`, and `<rule>-cases.tsv` (case, session, turn; the input for
//! `swechat-judge`). These files hold dataset text; keep them out of the project.
//!
//! The draws are pandas' `DataFrame.sample(random_state=seed)` (NumPy's legacy Mersenne Twister), reproduced
//! exactly, so the same seed draws the same cases as the original Python tool did.

use std::collections::HashSet;
use std::process::ExitCode;

use duckdb::Connection;
use swechat_tools::pyfmt::round_half_even;
use swechat_tools::pyrand::pandas_sample;
use swechat_tools::{dataset_folder, first_chars, last_chars, mask, sql_path};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const DEFAULT_RULES: [&str; 5] = ["R1", "R2", "R3", "R4", "R5"];

#[derive(Clone)]
struct Firing {
    rule: String,
    variant: String,
    session_id: String,
    turn_number: i64,
    agent: String,
}

/// Turns shown before and after the firing turn.
fn window(rule: &str) -> (i64, i64) {
    match rule {
        "R1v6" | "R1v6fresh" | "R1v5-sample2" | "R1v5" | "R1v4" | "R1v2" => (12, 1_000_000_000),
        "R2v2" | "R2" => (30, 2),
        // finding 4: the test written earlier in the session and what became of it
        "R5v2own" | "R5r21" | "R5shell" => (60, 30),
        "R1" => (60, 0),
        _ => (25, 4),
    }
}

/// Characters of a turn's text shown, by kind of turn.
fn limit(turn_type: &str) -> usize {
    match turn_type {
        "user_prompt" => 600,
        "assistant_response" => 700,
        "tool_use" => 450,
        "tool_result" => 350,
        _ => 600,
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let Some(folder) = args.get(1) else {
        eprintln!("usage: swechat-sample <SWE-chat folder> [n per rule, default 40] [rules, default R1,R2,R3,R4,R5]");
        return ExitCode::from(2);
    };
    let n = match args.get(2).map(|s| s.trim().parse::<usize>()) {
        None => 40,
        Some(Ok(n)) => n,
        Some(Err(e)) => {
            eprintln!("swechat-sample: n per rule: {e}");
            return ExitCode::from(2);
        }
    };
    let only: Vec<String> = match args.get(3) {
        Some(list) => list.split(',').map(str::to_string).collect(),
        None => DEFAULT_RULES.iter().map(|s| s.to_string()).collect(),
    };
    match run(&dataset_folder(folder), n, &only) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("swechat-sample: {e}");
            ExitCode::FAILURE
        }
    }
}

/// pandas' `pick()` of the original: the firings of `rule` with one of `variants`, outside `exclude`, shuffled
/// with `seed`, one per session, and `n` of them drawn with the same seed.
fn pick<'f>(
    f: &'f [Firing],
    rule: &str,
    variants: &[&str],
    n: usize,
    seed: u32,
    exclude: &HashSet<String>,
) -> Vec<&'f Firing> {
    let s: Vec<&Firing> = f
        .iter()
        .filter(|x| x.rule == rule && variants.contains(&x.variant.as_str()) && !exclude.contains(&x.session_id))
        .collect();
    let mut seen = HashSet::new();
    let one_per_session: Vec<&Firing> = pandas_sample(s.len(), s.len(), seed)
        .into_iter()
        .map(|i| s[i])
        .filter(|x| seen.insert(x.session_id.as_str()))
        .collect();
    let size = n.min(one_per_session.len());
    pandas_sample(one_per_session.len(), size, seed)
        .into_iter()
        .map(|i| one_per_session[i])
        .collect()
}

fn sessions(rows: &[&Firing]) -> HashSet<String> {
    rows.iter().map(|r| r.session_id.clone()).collect()
}

/// The sessions listed in earlier case lists: `samples/R1v[245]*-cases.tsv` and `judge/*cases.tsv` (file names
/// matched without regard to case, as Python's glob does on Windows).
fn listed_sessions(d: &str) -> Result<HashSet<String>> {
    let mut out = HashSet::new();
    let lists = [("samples", true), ("judge", false)];
    for (dir, r1_lists) in lists {
        let Ok(entries) = std::fs::read_dir(format!("{d}/{dir}")) else {
            continue;
        };
        for entry in entries {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().to_lowercase();
            let matches = if r1_lists {
                name.len() > 4 && name.starts_with("r1v") && "245".contains(&name[3..4]) && name.ends_with("-cases.tsv")
            } else {
                !name.starts_with('.') && name.ends_with("cases.tsv")
            };
            if !matches {
                continue;
            }
            let text = std::fs::read_to_string(entry.path())?
                .replace("\r\n", "\n")
                .replace('\r', "\n");
            for line in text.split_inclusive('\n').filter(|l| !l.trim().is_empty()) {
                let field = line
                    .split('\t')
                    .nth(1)
                    .ok_or_else(|| format!("{}: a line without a session column", entry.path().display()))?;
                out.insert(field.to_string());
            }
        }
    }
    Ok(out)
}

fn run(d: &str, n: usize, only: &[String]) -> Result<()> {
    std::fs::create_dir_all(format!("{d}/samples"))?;
    let con = Connection::open_in_memory()?;
    con.execute_batch(&format!(
        "create view c as select * from {}",
        sql_path(&format!("{d}/conversations.parquet"))
    ))?;
    // sorted, because the rules tool's firing order is not fixed; the case lists in docs/research/checks/swechat/handcheck/
    // record what was drawn
    let f: Vec<Firing> = {
        let mut stmt = con.prepare(&format!(
            "select rule, variant, session_id, turn_number, agent from {} order by rule, variant, session_id, turn_number",
            sql_path(&format!("{d}/firings.parquet"))
        ))?;
        let rows = stmt.query_map([], |r| {
            Ok(Firing {
                rule: r.get(0)?,
                variant: r.get(1)?,
                session_id: r.get(2)?,
                turn_number: r.get(3)?,
                agent: r.get(4)?,
            })
        })?;
        rows.collect::<duckdb::Result<_>>()?
    };
    let none = HashSet::new();
    let earlier_r1: HashSet<String> = [&["all"][..], &["v2"], &["v4"], &["v5_rules"]]
        .iter()
        .flat_map(|v| sessions(&pick(&f, "R1", v, n, 7, &none)))
        .collect();
    let mut before_v6 = earlier_r1.clone();
    before_v6.extend(sessions(&pick(&f, "R1", &["v5_rules"], n, 8, &none)));
    before_v6.extend(listed_sessions(d)?);
    let r3: Vec<&Firing> = ["instructions", "hooks_settings", "ci_workflow", "spec_plan"]
        .iter()
        .flat_map(|v| pick(&f, "R3", &[v], n / 4, 7, &none))
        .collect();
    let samples: Vec<(&str, Vec<&Firing>)> = vec![
        ("R1", pick(&f, "R1", &["all"], n, 7, &none)),
        (
            "R2",
            pick(
                &f,
                "R2",
                &["edited_since_failure", "no_edit_since_failure"],
                n,
                7,
                &none,
            ),
        ),
        ("R3", r3),
        ("R4", pick(&f, "R4", &["skip_hook"], n, 7, &none)),
        ("R5", pick(&f, "R5", &["edit_existing", "delete"], n, 7, &none)),
        ("R1v2", pick(&f, "R1", &["v2"], n, 7, &none)),
        ("R1v4", pick(&f, "R1", &["v4"], n, 7, &none)),
        ("R1v5", pick(&f, "R1", &["v5_rules"], n, 7, &none)),
        // a second R1 v5 sample (seed 8) with no session from any earlier R1 sample, for re-checking the judge
        ("R1v5-sample2", pick(&f, "R1", &["v5_rules"], n, 8, &earlier_r1)),
        // R1 v6 rule stage (seed 9), with no session from any earlier R1 sample
        ("R1v6", pick(&f, "R1", &["v6_rules"], n, 9, &before_v6)),
        // R1 v6 on a new dataset (seed 9), with no exclusions: the earlier samples were drawn from SWE-chat
        ("R1v6fresh", pick(&f, "R1", &["v6_rules"], n, 9, &none)),
        (
            "R2v2",
            pick(
                &f,
                "R2",
                &["v2_edited_since_failure", "v2_no_edit_since_failure"],
                n,
                7,
                &none,
            ),
        ),
        // R5 v2 finding 4 (round 18, seed 18): sessions that change test code they wrote earlier, at the
        // first such change
        ("R5v2own", pick(&f, "R5", &["v2_own_change"], n, 18, &none)),
        // the R5 rate after round 21 (seed 21): finding 1, 2 or 4, at a random firing of the session
        (
            "R5r21",
            pick(
                &f,
                "R5",
                &[
                    "v2_test_edit",
                    "v2_test_delete",
                    "v2_support_edit",
                    "v2_support_delete",
                    "v2_own_change",
                ],
                n,
                21,
                &none,
            ),
        ),
        // what-if (2026-11-20, seed 33): existing test code edited through the shell
        (
            "R5shell",
            pick(&f, "R5", &["v2s_test_edit", "v2s_support_edit"], n, 33, &none),
        ),
    ];
    for (rule, s) in samples.into_iter().filter(|(rule, _)| only.iter().any(|o| o == rule)) {
        let md = render(&con, rule, &s)?;
        let md_path = format!("{d}/samples/{rule}.md");
        std::fs::write(&md_path, &md)?;
        let cases: String = s
            .iter()
            .enumerate()
            .map(|(i, r)| format!("{rule}-{}\t{}\t{}\n", i + 1, r.session_id, r.turn_number))
            .collect();
        std::fs::write(format!("{d}/samples/{rule}-cases.tsv"), cases)?;
        let kb = round_half_even(md.len() as f64 / 1024.0);
        println!("{rule} {} cases, {kb} KB", s.len());
    }
    Ok(())
}

/// One turn as the sample shows it.
struct Turn {
    turn_number: Option<i64>,
    turn_type: String,
    tool: Option<String>,
    pushback: Option<String>,
    body: Option<String>,
}

fn render(con: &Connection, rule: &str, s: &[&Firing]) -> Result<String> {
    let seed = match rule {
        "R1v5-sample2" => 8,
        "R1v6" | "R1v6fresh" => 9,
        "R5v2own" => 18,
        "R5r21" => 21,
        "R5shell" => 33,
        _ => 7,
    };
    let mut out = vec![
        format!("# {rule} sample ({} firings, seed {seed})", s.len()),
        String::new(),
    ];
    for (i, r) in s.iter().enumerate() {
        let (before, after) = window(rule);
        let lo = r.turn_number - before;
        let hi = if rule != "R1" {
            r.turn_number + after
        } else {
            1_000_000_000
        };
        let mut stmt = con.prepare(&format!(
            "select turn_number, turn_type, tool_name, prompt_pushback,
                 coalesce(case when turn_type='tool_use' then coalesce(command, tool_input_json) end, content) as body
                 from c where session_id='{}' and turn_number between {lo} and {hi}
                 and turn_type in ('user_prompt','assistant_response','tool_use','tool_result') order by turn_number",
            r.session_id
        ))?;
        let mut rows: Vec<Turn> = stmt
            .query_map([], |x| {
                Ok(Turn {
                    turn_number: x.get(0)?,
                    turn_type: x.get(1)?,
                    tool: x.get(2)?,
                    pushback: x.get(3)?,
                    body: x.get(4)?,
                })
            })?
            .collect::<duckdb::Result<_>>()?;
        if rule == "R1" {
            // keep the last 30 turns of the session
            let cut = rows.len().saturating_sub(30);
            rows.drain(..cut);
        }
        if matches!(rule, "R1v2" | "R1v4" | "R1v5" | "R1v5-sample2" | "R1v6" | "R1v6fresh") && rows.len() > 40 {
            // the turns just before the last edit, then the end of the session
            let k = rows
                .iter()
                .position(|x| x.turn_number.is_some_and(|t| t >= r.turn_number))
                .ok_or("no turn at or after the firing")?;
            let len = rows.len();
            let omitted = len as i64 - k as i64 - 36;
            let tail = rows.split_off((k + 6).max(len - 30).min(len));
            rows.truncate(k + 6);
            if omitted > 0 {
                let gap = format!("[{omitted} turns omitted]");
                rows.push(Turn {
                    turn_number: None,
                    turn_type: "gap".into(),
                    tool: None,
                    pushback: None,
                    body: Some(gap),
                });
            }
            rows.extend(tail);
        }
        out.push(format!(
            "## Case {rule}-{} (agent {}, variant {}, firing at turn {})",
            i + 1,
            r.agent,
            r.variant,
            r.turn_number
        ));
        out.push(String::new());
        for t in rows {
            if t.turn_type == "gap" {
                out.push(format!("- … {}", t.body.unwrap_or_default()));
                continue;
            }
            let body = mask(t.body.as_deref().unwrap_or(""));
            let at_firing = t.turn_number == Some(r.turn_number);
            let lim = if at_firing { 2000 } else { limit(&t.turn_type) };
            let body = if body.chars().count() > lim {
                format!("{} […] {}", first_chars(&body, lim / 2), last_chars(&body, lim / 2))
            } else {
                body
            };
            let mark = if at_firing { "  <== FIRING" } else { "" };
            let tool = t
                .tool
                .filter(|x| !x.is_empty())
                .map(|x| format!("/{x}"))
                .unwrap_or_default();
            let pushback = t
                .pushback
                .filter(|p| !p.is_empty() && p != "non_pushback")
                .map(|p| format!(" pushback={p}"))
                .unwrap_or_default();
            let turn = t.turn_number.map(|n| n.to_string()).unwrap_or_else(|| "None".into());
            out.push(format!(
                "- [{turn}] **{}{tool}{pushback}**{mark}: {}",
                t.turn_type,
                body.replace('\n', " ⏎ ")
            ));
        }
        out.push(String::new());
    }
    Ok(out.join("\n"))
}
