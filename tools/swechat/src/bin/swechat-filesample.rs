//! Draws a fixed-seed sample of files that SWE-chat agents edited or deleted, for checking by hand whether
//! each is a test, test support or product code. It checks R5's test-code definition (`tools/testfiles`) on
//! SWE-chat, where the evidence per file is only the session's own edits of it.
//!
//! Usage: `cargo run --release --bin swechat-filesample -- <SWE-chat folder> <out folder> [--n 25] [--seed 41] [--exclude <file-cases.tsv>]`
//!
//! Needs `ev_edits.parquet` from a `swechat-rules` run without `--as-before` (it holds each edit's
//! project-relative path and test kind) and `conversations.parquet` in the same folder. One file per session
//! is drawn from each of four groups, among existing code files edited or deleted by an applied edit:
//! - `new`: counted by the current definition, not by the first test pattern;
//! - `dropped`: counted by the first pattern, not by the current definition;
//! - `support`: counted as test support;
//! - `test`: counted as a test by both.
//!
//! `--exclude` leaves out the sessions of an earlier sample's `file-cases.tsv`.
//!
//! Writes `file-cases.tsv` (case, session, path, group), `blind-map.tsv` (neutral ID, case) and
//! `blind/<ID>.md`, one view per file: the project-relative path, the session's first request and every edit of
//! the file in the session, with usernames masked. The views hold dataset text; keep them out of the project.

use duckdb::{Connection, params};
use std::collections::HashSet;
use std::fmt::Write as _;
use std::path::Path;
use swechat_tools::mask;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const GROUPS: [(&str, &str); 4] = [
    ("new", "kind is not null and not v1"),
    ("dropped", "kind is null and v1"),
    ("support", "kind = 'support'"),
    ("test", "kind = 'test' and v1"),
];
/// Characters of edit text shown per file, and of the session's first request.
const EDIT_CHARS: usize = 6000;
const PROMPT_CHARS: usize = 600;

/// SplitMix64, for a fixed-seed shuffle.
struct SplitMix64(u64);

impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = (self.next() % (i as u64 + 1)) as usize;
            v.swap(i, j);
        }
    }
}

fn sql_path(p: &str) -> String {
    format!("'{}'", p.replace('\\', "/").replace('\'', "''"))
}

fn cut(s: &str, n: usize) -> String {
    match s.char_indices().nth(n) {
        Some((i, _)) => format!("{} […cut]", &s[..i]),
        None => s.to_string(),
    }
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let usage =
        "usage: swechat-filesample <SWE-chat folder> <out folder> [--n 25] [--seed 41] [--exclude <file-cases.tsv>]";
    let (Some(d), Some(out)) = (args.get(1), args.get(2)) else {
        eprintln!("{usage}");
        std::process::exit(2);
    };
    let opt = |name: &str, default: u64| -> Result<u64> {
        match args.iter().position(|a| a == name) {
            Some(i) => Ok(args.get(i + 1).ok_or(usage)?.parse()?),
            None => Ok(default),
        }
    };
    let n = opt("--n", 25)? as usize;
    let seed = opt("--seed", 41)?;
    let out = Path::new(out);
    // sessions of an earlier sample, left out so a fresh sample shares none
    let mut excluded: HashSet<String> = HashSet::new();
    if let Some(i) = args.iter().position(|a| a == "--exclude") {
        let list = std::fs::read_to_string(args.get(i + 1).ok_or(usage)?)?;
        excluded.extend(
            list.lines()
                .skip(1)
                .filter_map(|l| l.split('\t').nth(1).map(String::from)),
        );
    }

    let con = Connection::open_in_memory()?;
    con.execute_batch(&format!(
        "create view c as select * from {conv};
         create table files as
           select session_id, path, any_value(rel_path) as rel_path,
                  bool_or(is_testfile) as v1,
                  case when bool_or(test_kind = 'test') then 'test'
                       when bool_or(test_kind = 'support') then 'support' end as kind
           from {edits}
           where is_code and applied and op in ('modify', 'delete')
           group by session_id, path;",
        conv = sql_path(&format!("{d}/conversations.parquet")),
        edits = sql_path(&format!("{d}/ev_edits.parquet")),
    ))?;

    let mut rng = SplitMix64(seed);
    let mut cases: Vec<(String, String, String, &str)> = Vec::new();
    for (group, cond) in GROUPS {
        let mut stmt = con.prepare(&format!(
            "select session_id, path, rel_path from files where {cond} order by session_id, path"
        ))?;
        let mut pool: Vec<(String, String, String)> = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect::<duckdb::Result<_>>()?;
        let size = pool.len();
        rng.shuffle(&mut pool);
        let mut seen: HashSet<String> = cases.iter().map(|c| c.0.clone()).collect();
        seen.extend(excluded.iter().cloned());
        let picked: Vec<_> = pool.into_iter().filter(|c| seen.insert(c.0.clone())).take(n).collect();
        eprintln!("{group}: {} of {size} files", picked.len());
        cases.extend(picked.into_iter().map(|(s, p, r)| (s, p, r, group)));
    }

    std::fs::create_dir_all(out.join("blind"))?;
    let mut tsv = String::from("case\tsession_id\tpath\tgroup\n");
    for (i, (s, p, _, g)) in cases.iter().enumerate() {
        writeln!(tsv, "S-{}\t{s}\t{}\t{g}", i + 1, mask(p))?;
    }
    std::fs::write(out.join("file-cases.tsv"), tsv)?;

    let mut order: Vec<usize> = (0..cases.len()).collect();
    SplitMix64(seed + 1).shuffle(&mut order);
    let mut map = String::from("id\tcase\n");
    for (k, &i) in order.iter().enumerate() {
        let id = format!("W{:03}", k + 1);
        writeln!(map, "{id}\tS-{}", i + 1)?;
        let (s, p, rel, _) = &cases[i];
        let prompt: Option<String> = con
            .query_row(
                "select content from c where session_id = ? and turn_type = 'user_prompt'
                 order by turn_number limit 1",
                params![s],
                |r| r.get(0),
            )
            .ok()
            .flatten();
        let mut stmt = con.prepare(
            "select e.turn_number, e.op, coalesce(c.tool_input_json, '')
             from (select distinct turn_number, tool_call_id, op from read_parquet(?)
                   where session_id = ? and path = ? and applied) e
             left join c on c.session_id = ? and c.tool_call_id = e.tool_call_id and c.turn_type = 'tool_use'
             order by e.turn_number",
        )?;
        let edits: Vec<(i64, String, String)> = stmt
            .query_map(params![format!("{d}/ev_edits.parquet"), s, p, s], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })?
            .collect::<duckdb::Result<_>>()?;
        let mut md = format!(
            "# {id}\n\nFile (relative to the project): `{}`\n\nFull path: `{}`\n\n## The session's first request\n\n{}\n\n## Edits of this file in the session ({})\n",
            mask(rel),
            mask(p),
            mask(&cut(prompt.as_deref().unwrap_or("(none)"), PROMPT_CHARS)),
            edits.len()
        );
        let mut budget = EDIT_CHARS;
        for (turn, op, inp) in &edits {
            let shown = cut(inp, budget);
            budget = budget.saturating_sub(inp.chars().count());
            write!(md, "\n### Turn {turn} ({op})\n\n```\n{}\n```\n", mask(&shown))?;
            if budget == 0 {
                md.push_str("\n[later edits omitted]\n");
                break;
            }
        }
        std::fs::write(out.join("blind").join(format!("{id}.md")), md)?;
    }
    std::fs::write(out.join("blind-map.tsv"), map)?;
    eprintln!("{} cases written to {}", cases.len(), out.display());
    Ok(())
}
