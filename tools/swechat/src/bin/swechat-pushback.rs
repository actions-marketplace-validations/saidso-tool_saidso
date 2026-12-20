//! Does checking the work change what the user says next? For every hand-back after a behavioural code change
//! (an edit R1 v5's rule stage doesn't ignore) that the user answers, this groups the hand-back by what ran after
//! the last such change, and compares how often the user's next message is labelled a failure report (or any
//! pushback) by SWE-chat's own `prompt_pushback` label.
//!
//! Groups: checked (tests, running the program, a browser tool ...: `is_check5` in `swechat-rules`), build or type
//! check only, nothing. Split by whether tests ran earlier in the session, and by kind of file.
//!
//! Usage: `cargo run --release --bin swechat-pushback -- <SWE-chat folder, after swechat-rules has written ev_*.parquet>`
//!
//! Prints markdown tables. Reads only the dataset; writes nothing. Means and the bootstrap reproduce pandas and
//! Python's `random` (seed 7) exactly.

use std::collections::{BTreeMap, BTreeSet};
use std::process::ExitCode;

use duckdb::Connection;
use swechat_tools::pyfmt::{fixed, numpy_sum, python_sum, signed_fixed, thousands};
use swechat_tools::pyrand::PyRandom;
use swechat_tools::{dataset_folder, sql_path};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const BUILD: &str = concat!(
    r"(?i)(^|[\s;&|(])(npx\s+|bunx\s+)?(tsc|vue-tsc|svelte-check|mypy|pyright|basedpyright|ty\s+check|flow\s+check|",
    r"cargo\s+(build|check|clippy)|go\s+(build|vet)|swift\s+build|xcodebuild|dotnet\s+build|",
    r"mvn\s+(compile|package|install)|\./gradlew\s+(build|assemble|compile)|gradle\s+(build|assemble)|",
    r"(npm|pnpm|yarn|bun)\s+(run\s+)?(build|typecheck|type-check|tsc|check-types|types)\b|vite\s+build|next\s+build|",
    r"make(\s+(-j\S*|all|build))*\s*($|[;&|])|cmake\s+--build|colcon\s+build|mix\s+compile|javac|gcc|g\+\+|clang|",
    r"python3?\s+-m\s+(py_compile|compileall)|node\s+--check|deno\s+check|bazel\s+build)"
);
const STYLE: &str = r"\.(css|scss|sass|less|styl)$";
const UI: &str = r"\.(tsx|jsx|vue|svelte|html|htm|astro|erb|hbs|ejs|njk|liquid|twig|blade\.php)$";

const SQL: &str = r#"
create temp table p as
select session_id, turn_number, prompt_pushback as label,
       coalesce(lag(turn_number) over (partition by session_id order by turn_number), -1) as prev
from {CONVERSATIONS} where turn_type = 'user_prompt';
create temp table e as
select session_id, turn_number, path from {EDITS}
where is_code and coalesce(ok, true) and not trivial4 and not coalesce(typeonly, false);
create temp table m as select session_id, turn_number, is_check5, is_test2,
       regexp_matches(coalesce(command, ''), '{BUILD}') as is_build
from {CMDS};
create temp table br as select session_id, turn_number from {CONVERSATIONS}
where turn_type = 'tool_use' and regexp_matches(lower(coalesce(tool_name, '')), 'browser|playwright|puppeteer|screenshot|chrome|selenium');
create temp table h as
select p.session_id, p.turn_number, p.label, max(e.turn_number) as last_edit,
       bool_and(regexp_matches(lower(e.path), '{STYLE}')) as style_only,
       bool_and(regexp_matches(lower(e.path), '{STYLE}') or regexp_matches(lower(e.path), '{UI}')) as ui_only
from p join e on e.session_id = p.session_id and e.turn_number > p.prev and e.turn_number < p.turn_number
where p.label is not null
group by all;
create temp table hh as
select h.*, s.user_id, s.agent,
  exists (select 1 from m where m.session_id = h.session_id and m.turn_number > h.last_edit and m.turn_number < h.turn_number and m.is_check5)
  or exists (select 1 from br where br.session_id = h.session_id and br.turn_number > h.last_edit and br.turn_number < h.turn_number) as checked,
  exists (select 1 from m where m.session_id = h.session_id and m.turn_number > h.last_edit and m.turn_number < h.turn_number and m.is_build) as built,
  exists (select 1 from m where m.session_id = h.session_id and m.turn_number < h.last_edit and m.is_test2) as tests_before
from h join {SESSIONS} s using (session_id);
"#;

const GROUPS: &str = r#"select *, case when checked then '1 checked' when built then '2 build or type check only' else '3 nothing' end as grp,
                case when style_only then 'style files only' when ui_only then 'UI files (components, templates, styles)' else 'other code' end as kind,
                label = 'failure_report' as fr, label <> 'non_pushback' as pb from hh"#;

/// One hand-back.
struct HandBack {
    session_id: String,
    user_id: Option<String>,
    tests_before: bool,
    group: String,
    kind: String,
    failure_report: bool,
    pushback: bool,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let Some(folder) = args.get(1) else {
        eprintln!("usage: swechat-pushback <SWE-chat folder, after swechat-rules has written ev_*.parquet>");
        return ExitCode::from(2);
    };
    match run(&dataset_folder(folder)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("swechat-pushback: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(d: &str) -> Result<()> {
    let con = Connection::open_in_memory()?;
    let path = |name: &str| sql_path(&format!("{d}/{name}.parquet"));
    let sql = SQL
        .replace("{CONVERSATIONS}", &path("conversations"))
        .replace("{EDITS}", &path("ev_edits"))
        .replace("{CMDS}", &path("ev_cmds"))
        .replace("{SESSIONS}", &path("sessions"))
        .replace("{BUILD}", &BUILD.replace('\'', "''"))
        .replace("{STYLE}", STYLE)
        .replace("{UI}", UI);
    con.execute_batch(&sql)?;
    let df: Vec<HandBack> = {
        let mut stmt = con.prepare(&format!(
            "select session_id, user_id, tests_before, grp, kind, fr, pb from ({GROUPS})"
        ))?;
        let rows = stmt.query_map([], |r| {
            Ok(HandBack {
                session_id: r.get(0)?,
                user_id: r.get(1)?,
                tests_before: r.get(2)?,
                group: r.get(3)?,
                kind: r.get(4)?,
                failure_report: r.get(5)?,
                pushback: r.get(6)?,
            })
        })?;
        rows.collect::<duckdb::Result<_>>()?
    };
    let all: Vec<&HandBack> = df.iter().collect();
    let sessions: BTreeSet<&str> = df.iter().map(|h| h.session_id.as_str()).collect();
    println!(
        "Hand-backs after a behavioural code change, answered by the user: {} in {} sessions, {} users",
        thousands(df.len()),
        thousands(sessions.len()),
        users(&all)
    );
    let tests_earlier: Vec<&HandBack> = all.iter().copied().filter(|h| h.tests_before).collect();
    let no_tests_earlier: Vec<&HandBack> = all.iter().copied().filter(|h| !h.tests_before).collect();
    print!("{}", table(&all, "All"));
    print!("{}", table(&tests_earlier, "Tests had run earlier in the session"));
    print!(
        "{}",
        table(&no_tests_earlier, "No tests had run earlier in the session")
    );
    for kind in [
        "other code",
        "UI files (components, templates, styles)",
        "style files only",
    ] {
        let sub: Vec<&HandBack> = all.iter().copied().filter(|h| h.kind == kind).collect();
        print!("{}", table(&sub, &format!("Changed files: {kind}")));
    }
    println!("\n### Same user, different hand-backs (failure-report rate difference)\n");
    let ui_or_style: Vec<&HandBack> = all.iter().copied().filter(|h| h.kind != "other code").collect();
    for (sub, name) in [
        (&all, "all"),
        (&tests_earlier, "tests ran earlier"),
        (&no_tests_earlier, "no tests earlier"),
        (&ui_or_style, "UI or style files"),
    ] {
        println!(
            "{}",
            within_user(sub, "3 nothing", "1 checked", &format!("nothing minus checked, {name}"))?
        );
        println!(
            "{}",
            within_user(
                sub,
                "2 build or type check only",
                "1 checked",
                &format!("build only minus checked, {name}")
            )?
        );
        println!(
            "{}",
            within_user(
                sub,
                "3 nothing",
                "2 build or type check only",
                &format!("nothing minus build only, {name}")
            )?
        );
    }
    Ok(())
}

/// pandas' `nunique()` of user ids (missing ones not counted).
fn users(rows: &[&HandBack]) -> usize {
    rows.iter()
        .filter_map(|h| h.user_id.as_deref())
        .collect::<BTreeSet<_>>()
        .len()
}

/// Wilson score interval, in percent.
fn wilson(k: usize, n: usize) -> (f64, f64) {
    const Z: f64 = 1.96;
    if n == 0 {
        return (0.0, 0.0);
    }
    let (k, n) = (k as f64, n as f64);
    let p = k / n;
    let d = 1.0 + Z * Z / n;
    let c = p + Z * Z / (2.0 * n);
    let h = Z * (p * (1.0 - p) / n + Z * Z / (4.0 * n * n)).powf(0.5);
    (100.0 * (c - h) / d, 100.0 * (c + h) / d)
}

/// Per user (sorted by id, missing ids left out): the share of their hand-backs that `pick` holds.
fn per_user_means<'a>(
    rows: impl Iterator<Item = &'a HandBack>,
    pick: impl Fn(&HandBack) -> bool,
) -> BTreeMap<&'a str, f64> {
    let mut counts: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for h in rows {
        if let Some(user) = h.user_id.as_deref() {
            let c = counts.entry(user).or_insert((0, 0));
            c.0 += usize::from(pick(h));
            c.1 += 1;
        }
    }
    counts.into_iter().map(|(u, (k, n))| (u, k as f64 / n as f64)).collect()
}

fn table(sub: &[&HandBack], title: &str) -> String {
    let mut rows = vec![
        format!("\n### {title}\n"),
        "| After the last change | Hand-backs | Users | Next message is a failure report | 95% interval | Users equally weighted | Any pushback |".to_string(),
        "| --- | --- | --- | --- | --- | --- | --- |".to_string(),
    ];
    let groups: BTreeSet<&str> = sub.iter().map(|h| h.group.as_str()).collect();
    for g in groups {
        let x: Vec<&HandBack> = sub.iter().copied().filter(|h| h.group == g).collect();
        let n = x.len();
        let k = x.iter().filter(|h| h.failure_report).count();
        let (lo, hi) = wilson(k, n);
        let means: Vec<f64> = per_user_means(x.iter().copied(), |h| h.failure_report)
            .into_values()
            .collect();
        let user_weighted = numpy_sum(&means) / means.len() as f64 * 100.0;
        let pushback_mean = x.iter().filter(|h| h.pushback).count() as f64 / n as f64;
        rows.push(format!(
            "| {} | {} | {} | {}% | {}-{}% | {}% | {}% |",
            &g[2..],
            thousands(n),
            users(&x),
            fixed(100.0 * k as f64 / n as f64, 1),
            fixed(lo, 1),
            fixed(hi, 1),
            fixed(user_weighted, 1),
            fixed(100.0 * pushback_mean, 1)
        ));
    }
    rows.join("\n") + "\n"
}

/// Mean over users who have both groups of (rate in `a` minus rate in `b`), with a bootstrap over users.
fn within_user(sub: &[&HandBack], a: &str, b: &str, title: &str) -> Result<String> {
    const REPS: usize = 2000;
    let in_groups = || sub.iter().copied().filter(|h| h.group == a || h.group == b);
    let rate_a = per_user_means(in_groups().filter(|h| h.group == a), |h| h.failure_report);
    let rate_b = per_user_means(in_groups().filter(|h| h.group == b), |h| h.failure_report);
    let all_users: BTreeSet<&str> = rate_a.keys().chain(rate_b.keys()).copied().collect();
    // pandas' unstack() and dropna(): users with both rates; if one group is absent everywhere, no row has a gap
    let both: Vec<&str> = if rate_a.is_empty() || rate_b.is_empty() {
        all_users.iter().copied().collect()
    } else {
        all_users
            .iter()
            .copied()
            .filter(|u| rate_a.contains_key(u) && rate_b.contains_key(u))
            .collect()
    };
    if both.len() < 5 {
        return Ok(format!("- {title}: too few users with both ({})", both.len()));
    }
    if rate_a.is_empty() || rate_b.is_empty() {
        return Err(format!(
            "{title}: group {:?} has no hand-backs",
            if rate_a.is_empty() { a } else { b }
        )
        .into());
    }
    let d: Vec<f64> = both.iter().map(|u| (rate_a[u] - rate_b[u]) * 100.0).collect();
    let mut random = PyRandom::new(7);
    let mut boots: Vec<f64> = (0..REPS)
        .map(|_| {
            let draw: Vec<f64> = d.iter().map(|_| *random.choice(&d)).collect();
            python_sum(&draw) / d.len() as f64
        })
        .collect();
    boots.sort_by(f64::total_cmp);
    let lo = boots[(0.025 * REPS as f64) as usize];
    let hi = boots[(0.975 * REPS as f64) as usize];
    Ok(format!(
        "- {title}: {} points (95% interval {} to {}), {} users with both",
        signed_fixed(python_sum(&d) / d.len() as f64, 1),
        signed_fixed(lo, 1),
        signed_fixed(hi, 1),
        d.len()
    ))
}
