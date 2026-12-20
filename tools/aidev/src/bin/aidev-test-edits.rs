//! Measures how often agent pull requests in AIDev edit or delete existing tests (the PR-level counterpart of
//! SWE-chat rule R5), flags edits that look like weakening, and draws samples to label by hand.
//!
//! Data: AIDev v5 (Li, Zhang & Hassan; https://huggingface.co/datasets/hao-li/AIDev, CC BY 4.0). The folder must
//! hold `pull_request.parquet` (the curated subset: repositories with more than 100 stars) and
//! `pr_commit_details.parquet` (one row per file changed in each commit of those pull requests).
//!
//! Usage:
//!   cargo run --release --bin aidev-test-edits -- <aidev-folder> rates [options]
//!   cargo run --release --bin aidev-test-edits -- <aidev-folder> sample <out-folder> [--n 40] [--seed 7] [--new-only | --own | --rate] [options]
//!   cargo run --release --bin aidev-test-edits -- <aidev-folder> views <out-folder> <cases.tsv> [options]
//!   cargo run --release --bin aidev-test-edits -- <aidev-folder> filesample <out-folder> [--seed 7]
//!   cargo run --release --bin aidev-test-edits -- <aidev-folder> classify <file-cases.tsv> [options]
//!
//! Options choose the definition (the defaults are the current one):
//!   --commits no-merges|all   which commits count as the pull request's own (default no-merges)
//!   --tests v2|v1             which changes count as test changes (default v2, see the `testfiles` crate)
//!   --per-commit              count each commit's changes on their own, as before 2026-11-18 (see below)
//!   --v1                      the first definition: `--commits all --tests v1 --per-commit`
//!
//! `rates` prints the firing rates as Markdown tables. `sample` draws two samples of firings, one pull request
//! per repository: `A` from all firings and `B` from firings with a weakening signal (repositories in `A`
//! excluded); with `--new-only`, only from pull requests the first test pattern doesn't count. It writes `<out>/<sample>-cases.tsv` and one view per case in `<out>/views/`. `views` writes
//! views for the cases of an existing `<sample>-cases.tsv` under the chosen definition, and `<out>/fires.tsv`
//! saying whether each still fires and with which signals. Views hold dataset text (titles, descriptions,
//! diffs), so keep them out of the project. `filesample` draws changed files for checking the test
//! definition itself (see `filesample` below); `classify` re-scores such files under any definition.
//!
//! Definitions:
//! - Code files and test changes are defined in the `testfiles` crate. Under `--tests v2` a changed file
//!   counts when its path is a test path; when its path is ambiguous and some patch of the same file in the
//!   same repository shows test definitions (or no patch text exists at all); or, for Rust and Zig, when
//!   changed lines fall inside a test block. Under `--tests v1` only the first path pattern counts.
//! - The rule fires when a pull request modifies (with at least one changed line), renames with changes, or
//!   removes such a file that no commit of the same pull request added.
//! - Existing test code only (the owner's decision of 2026-11-18, round 17 in `docs/research/concept-notes.md`): a line
//!   added by one commit and removed by another commit of the same pull request cancels out, in either order,
//!   so test lines the pull request wrote and then changed or removed, and changes it reverted, don't count;
//!   the file fires only if changed lines remain (or it is removed, or a patch is missing). For a source file
//!   with inline tests, the changed test lines count only if some patch of it shows test code from before the
//!   pull request (`testfiles::shows_existing_test_code`), so a test module the pull request adds to a source
//!   file is new test code, not an edit. Weakening signals use the remaining lines.
//! - Edits versus additions (owner's decisions, rounds 17 and 18): a file whose remaining changes only add
//!   new tests or other new blocks (none of its existing lines changed or removed, nothing inserted into an
//!   existing block, the file not removed) is an addition to existing test code, for example a new test in an
//!   existing test file. Lines inserted into an existing block (an assertion, a struct field, a skip marker)
//!   make an edit; imports and blank lines never count (`testfiles::judge`). The rule doesn't fire on
//!   additions; `rates` reports pull requests that only add to existing test code as finding 3.
//! - Finding 4 (round 18): the pull request changed test code it added in an
//!   earlier commit (rewrote or removed lines an earlier commit added, or inserted into a block an earlier
//!   commit added), in an existing test file or in a test file it created (a test path with at least two
//!   commits). Commits are taken in the dataset's row order, which follows commit order: where one commit
//!   removes lines another added, the adding commit comes first in 6,369 of 7,839 such pairs in a sample of
//!   5,000 files (the rest include changes that were removed and then restored). `sample --own` draws
//!   finding 4 cases, and views list commits oldest first. Round 21 (owner's decision of 2026-11-18): the rule
//!   also fires on finding 4, reported apart from findings 1 and 2; `rates` gives the R5 rate (finding 1, 2
//!   or 4) in the finding 4 table, and `sample --rate` draws one random sample from it. The `fires` column and
//!   fires.tsv keep findings 1 and 2.
//! - `--per-commit` turns netting, the inline check and the additions finding off (every changed file is an
//!   edit), reproducing the counts before 2026-11-18.
//! - Weakening signals, from the test lines of the files the rule fired on: a test file is removed (not
//!   counted for a source file with inline tests); a skip marker is added; or more assertion lines are removed
//!   than added.

use aidev_tools::Res;
use duckdb::{Connection, params};
use regex::Regex;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::process::exit;
use testfiles::{
    CODE, Kind, PathClass, TEST_V1, added_lines, classify_path, has_test_definitions, inline_test_lines, judge, kind,
    own_test_openers, patch_code_lines, path_kind, positional_patch, shows_existing_test_code, shows_test_code,
};

const ASSERTION: &str = r"\b(assert\w*|expect\s*\(|XCTAssert\w*|EXPECT_[A-Z_]+|ASSERT_[A-Z_]+|require\.\w+\(|t\.(Error|Errorf|Fatal|Fatalf|Fail|FailNow)\(|should\.\w+|\.should\b|\.to(Be|Equal|StrictEqual|Have\w*|Throw\w*|Match\w*|Contain\w*)\b|self\.assert\w*|pytest\.raises)";
const SKIP: &str = r"(@pytest\.mark\.(skip|xfail)|pytest\.skip\(|@unittest\.skip|unittest\.skip\(|\b(it|test|describe)\.(skip|todo)\(|\bx(it|test|describe)\(|@Ignore\b|@Disabled\b|\bt\.Skip(Now|f)?\(|#\[ignore\]|\[Ignore\]|Skip\s*=\s*\x22|markTestSkipped|\.skip\(\s*\x22)";

const VIEW_BODY_CHARS: usize = 4000;
const VIEW_TEST_PATCH_LINES: usize = 1200;
const VIEW_CODE_PATCH_LINES: usize = 200;

struct Firing {
    pr_id: i64,
    agent: String,
    repo_id: i64,
    merged: bool,
    deleted: bool,
    skip_added: bool,
    asserts_net_removed: bool,
    /// The strongest reason the rule fired for this pull request.
    via: Via,
    /// Whether the pull request edits tests, and whether it edits test support (both can be true).
    test: bool,
    support: bool,
}

impl Firing {
    fn has_signal(&self) -> bool {
        self.deleted || self.skip_added || self.asserts_net_removed
    }
}

/// Why a changed file counts as a test change, strongest first.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Via {
    /// A test path.
    Path,
    /// An ambiguous path, with test definitions in a patch of the same file (or no patch text at all).
    Evidence,
    /// Changed lines inside a test block of a source file.
    Inline,
}

impl Via {
    fn code(self) -> &'static str {
        match self {
            Via::Path => "path",
            Via::Evidence => "evidence",
            Via::Inline => "inline",
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let usage = "usage: aidev-test-edits <aidev-folder> rates [options]\n       aidev-test-edits <aidev-folder> sample <out-folder> [--n 40] [--seed 7] [--new-only | --own | --rate] [options]\n       aidev-test-edits <aidev-folder> views <out-folder> <cases.tsv> [options]\n       aidev-test-edits <aidev-folder> filesample <out-folder> [--seed 7]\n       aidev-test-edits <aidev-folder> classify <file-cases.tsv> [options]\noptions: --commits no-merges|all  --tests v2|v1  --v1";
    let Some((pos, rule)) = parse_options(&args) else {
        eprintln!("{usage}");
        exit(2);
    };
    if pos.len() < 2 {
        eprintln!("{usage}");
        exit(2);
    }
    let data = pos[0].trim_end_matches(['/', '\\']).replace('\\', "/");
    let result = match pos[1].as_str() {
        "rates" if pos.len() == 2 => rates(&data, rule),
        "sample" if pos.len() == 3 => {
            let n = flag(&args, "--n").unwrap_or(40);
            let seed = flag(&args, "--seed").unwrap_or(7);
            let new_only = args.iter().any(|a| a == "--new-only");
            let rate = args.iter().any(|a| a == "--rate");
            if rate || args.iter().any(|a| a == "--own") {
                sample_own(&data, rule, Path::new(&pos[2]), n as usize, seed, rate)
            } else {
                sample(&data, rule, Path::new(&pos[2]), n as usize, seed, new_only)
            }
        }
        "views" if pos.len() == 4 => views(&data, rule, Path::new(&pos[2]), Path::new(&pos[3])),
        "classify" if pos.len() == 3 => classify(&data, rule, Path::new(&pos[2])),
        "filesample" if pos.len() == 3 => filesample(&data, Path::new(&pos[2]), flag(&args, "--seed").unwrap_or(7)),
        _ => {
            eprintln!("{usage}");
            exit(2);
        }
    };
    if let Err(e) = result {
        eprintln!("error: {e}");
        exit(1);
    }
}

/// Splits off the options; returns the positional arguments and the definition. `None` on a bad option.
fn parse_options(args: &[String]) -> Option<(Vec<String>, Rule)> {
    let mut rule = Rule {
        commits: Commits::NoMerges,
        tests: Tests::V2,
        net: true,
    };
    let mut pos = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--v1" => {
                rule = Rule {
                    commits: Commits::All,
                    tests: Tests::V1,
                    net: false,
                }
            }
            "--per-commit" => rule.net = false,
            "--commits" => {
                rule.commits = match it.next()?.as_str() {
                    "all" => Commits::All,
                    "no-merges" => Commits::NoMerges,
                    _ => return None,
                }
            }
            "--tests" => {
                rule.tests = match it.next()?.as_str() {
                    "v1" => Tests::V1,
                    "v2" => Tests::V2,
                    _ => return None,
                }
            }
            "--n" | "--seed" => {
                it.next()?;
            }
            "--new-only" | "--own" | "--rate" => {}
            s if s.starts_with("--") => return None,
            _ => pos.push(a.clone()),
        }
    }
    Some((pos, rule))
}

fn flag(args: &[String], name: &str) -> Option<u64> {
    let i = args.iter().position(|a| a == name)?;
    match args.get(i + 1).and_then(|v| v.parse().ok()) {
        Some(v) => Some(v),
        None => {
            eprintln!("error: {name} needs a number");
            exit(2);
        }
    }
}

/// The definition a run uses.
#[derive(Clone, Copy, PartialEq)]
struct Rule {
    commits: Commits,
    tests: Tests,
    /// Whether only changes to test code from before the pull request count (netted over its commits).
    net: bool,
}

/// Which commits of a pull request count as its own changes.
#[derive(Clone, Copy, PartialEq)]
enum Commits {
    /// Every commit GitHub lists for the pull request.
    All,
    /// Merge commits left out. When an agent merges the base branch into its own, GitHub lists the base
    /// branch's changes under the merge commit, so counting them blamed the agent for other people's edits.
    NoMerges,
}

/// Which changes count as test changes.
#[derive(Clone, Copy, PartialEq)]
enum Tests {
    /// The first path pattern (`testfiles::TEST_V1`).
    V1,
    /// Path classes, evidence for ambiguous paths, and inline test blocks (the `testfiles` crate).
    V2,
}

/// Creates the view `details`: the rows of `pr_commit_details` that count under `commits`.
fn create_details(con: &Connection, data: &str, commits: Commits) -> Res<()> {
    // The data folder inside single-quoted SQL literals, with quotes escaped.
    let data_sql = data.replace('\'', "''");
    let filter = match commits {
        Commits::All => "true",
        Commits::NoMerges => r"not regexp_matches(coalesce(message, ''), '(?i)^merge\b')",
    };
    con.execute_batch(&format!(
        "create view details as
           select * from read_parquet('{data_sql}/pr_commit_details.parquet', file_row_number = true)
           where {filter};"
    ))?;
    Ok(())
}

/// Splits a patch into its added and removed lines (without the leading `+` or `-`).
fn changed_lines(patch: &str) -> (Vec<String>, Vec<String>) {
    let (mut added, mut removed) = (Vec::new(), Vec::new());
    for line in patch.lines() {
        if let Some(x) = line.strip_prefix('+') {
            added.push(x.to_string());
        } else if let Some(x) = line.strip_prefix('-') {
            removed.push(x.to_string());
        }
    }
    (added, removed)
}

/// Loads the file list, decides which changed files count as test changes (table `fired_files`, with the
/// reason in `via`), marks which pull requests have code changes and which fire, and returns the firings
/// with their weakening signals.
fn load(con: &Connection, data: &str, rule: Rule) -> Res<Vec<Firing>> {
    // The data folder inside single-quoted SQL literals, with quotes escaped.
    let data_sql = data.replace('\'', "''");
    create_details(con, data, rule.commits)?;
    let code = CODE.as_str().replace('\'', "''");
    con.execute_batch(&format!(
        "create table files as
           select pr_id, filename, status, coalesce(additions, 0) + coalesce(deletions, 0) as changed,
                  regexp_matches(filename, '{code}') as is_code
           from details;
         create table added as select distinct pr_id, filename from files where status = 'added';
         create table cand as
           select distinct f.pr_id, f.filename
           from files f anti join added a on a.pr_id = f.pr_id and a.filename = f.filename
           where f.is_code and (f.status = 'removed' or (f.status in ('modified', 'renamed', 'changed') and f.changed > 0));
         create table fired_files (pr_id bigint, filename varchar, via varchar, kind varchar, change varchar);"
    ))?;
    con.execute_batch(&format!(
        "create table cand_r as
           select c.pr_id, c.filename, p.repo_id
           from cand c join read_parquet('{data_sql}/pull_request.parquet') p on p.id = c.pr_id;"
    ))?;

    // Classify every candidate path once.
    let mut class: HashMap<String, PathClass> = HashMap::new();
    {
        let mut stmt = con.prepare("select distinct filename from cand")?;
        let mut rows = stmt.query([])?;
        while let Some(r) = rows.next()? {
            let f: String = r.get(0)?;
            let c = match rule.tests {
                Tests::V1 if TEST_V1.is_match(&f) => PathClass::Test,
                Tests::V1 => PathClass::Other,
                Tests::V2 => classify_path(&f),
            };
            class.insert(f, c);
        }
    }

    // Evidence from the text of each file (every patch of it in the same repository, across the dataset):
    // needed for ambiguous paths (does it count?) and for test-folder files whose name doesn't say whether
    // they are tests or support.
    let needs_evidence = |f: &str, c: PathClass| {
        rule.tests == Tests::V2 && (c == PathClass::Ambiguous || (c == PathClass::Test && path_kind(f).is_none()))
    };
    let evidence = file_evidence(
        con,
        data,
        class
            .iter()
            .filter(|(f, c)| needs_evidence(f, **c))
            .map(|(f, _)| f.as_str()),
    )?;

    let mut fired: Vec<(i64, String, Via, Kind)> = Vec::new();
    {
        let mut stmt = con.prepare("select pr_id, filename, repo_id from cand_r")?;
        let mut rows = stmt.query([])?;
        while let Some(r) = rows.next()? {
            let (pr, f, repo): (i64, String, i64) = (r.get(0)?, r.get(1)?, r.get(2)?);
            let c = class[&f];
            let ev = evidence.get(&(repo, f.clone())).copied().unwrap_or_default();
            let k = |defs: bool, text: bool| kind(&f, c, (defs, text));
            match c {
                PathClass::Test => {
                    let kd = k(ev.defs, ev.text);
                    fired.push((pr, f, Via::Path, kd));
                }
                PathClass::Ambiguous if ev.shows || !ev.text => {
                    let kd = k(ev.defs, ev.text);
                    fired.push((pr, f, Via::Evidence, kd));
                }
                _ => {}
            }
        }
    }
    let assertion = Regex::new(ASSERTION)?;
    let skip = Regex::new(SKIP)?;
    let mut signals: BTreeMap<i64, (bool, bool, i64, Via)> = BTreeMap::new();
    // files that only gain lines (finding 3), with whether a skip marker was added
    let mut additions: HashMap<(i64, String), bool> = HashMap::new();
    // files where the pull request changed test code it added in an earlier commit (finding 4)
    let mut own: HashSet<(i64, String)> = HashSet::new();
    if rule.net {
        fired = net_firings(
            con,
            rule,
            &class,
            fired,
            &mut signals,
            (&assertion, &skip),
            (&mut additions, &mut own),
        )?;
    } else if rule.tests == Tests::V2 {
        fired.extend(inline_firings(con, &class)?);
    }

    {
        let mut app = con.appender("fired_files")?;
        for (pr, f, via, k) in &fired {
            let change = if additions.contains_key(&(*pr, f.clone())) {
                "add"
            } else {
                "edit"
            };
            app.append_row(params![pr, f, via.code(), k.code(), change])?;
        }
    }
    con.execute_batch("create table own_files (pr_id bigint, filename varchar);")?;
    {
        let mut app = con.appender("own_files")?;
        for (pr, f) in &own {
            app.append_row(params![pr, f])?;
        }
    }
    con.execute_batch("create table adds_skip (pr_id bigint, skip boolean);")?;
    {
        let mut by_pr: BTreeMap<i64, bool> = BTreeMap::new();
        for ((pr, _), s) in &additions {
            *by_pr.entry(*pr).or_default() |= *s;
        }
        let mut app = con.appender("adds_skip")?;
        for (pr, s) in by_pr {
            app.append_row(params![pr, s])?;
        }
    }
    con.execute_batch(&format!(
        "create table prs as
           select p.id as pr_id, p.agent, p.repo_id, p.merged_at is not null as merged,
                  bool_or(f.is_code) as has_code,
                  p.id in (select pr_id from fired_files where change = 'edit') as fires,
                  p.id in (select pr_id from fired_files where change = 'add') as adds,
                  p.id in (select pr_id from own_files) as own
           from read_parquet('{data_sql}/pull_request.parquet') p join files f on f.pr_id = p.id
           group by all;"
    ))?;
    let mut kinds: HashMap<i64, (bool, bool)> = HashMap::new();
    for (pr, _, _, k) in fired
        .iter()
        .filter(|(pr, f, _, _)| !additions.contains_key(&(*pr, f.clone())))
    {
        let e = kinds.entry(*pr).or_default();
        e.0 |= *k == Kind::Test;
        e.1 |= *k == Kind::Support;
    }

    // Weakening signals, from the test lines of the fired files (already done when netting).
    let via_of: HashMap<(i64, &str), Via> = fired.iter().map(|(pr, f, via, _)| ((*pr, f.as_str()), *via)).collect();
    let mut stmt = con.prepare(
        "select d.pr_id, d.filename, d.status, coalesce(d.patch, '')
         from details d
         semi join fired_files x on x.pr_id = d.pr_id and x.filename = d.filename",
    )?;
    let mut rows = stmt.query([])?;
    while !rule.net
        && let Some(row) = rows.next()?
    {
        let pr_id: i64 = row.get(0)?;
        let filename: String = row.get(1)?;
        let status: String = row.get(2)?;
        let patch: String = row.get(3)?;
        let via = via_of[&(pr_id, filename.as_str())];
        let (added, removed) = if via == Via::Inline {
            inline_test_lines(&filename, &patch).unwrap_or_default()
        } else {
            changed_lines(&patch)
        };
        let removed_file = via != Via::Inline && status == "removed";
        add_signals(
            &mut signals,
            pr_id,
            via,
            removed_file,
            (&added, &removed),
            (&assertion, &skip),
        );
    }

    let mut stmt = con.prepare("select pr_id, agent, repo_id, merged from prs where fires order by pr_id")?;
    let firings = stmt
        .query_map([], |r| {
            let pr_id: i64 = r.get(0)?;
            let (deleted, skip_added, net, via) = signals.get(&pr_id).copied().unwrap_or((false, false, 0, Via::Path));
            let (test, support) = kinds.get(&pr_id).copied().unwrap_or_default();
            Ok(Firing {
                pr_id,
                agent: r.get(1)?,
                repo_id: r.get(2)?,
                merged: r.get(3)?,
                deleted,
                skip_added,
                asserts_net_removed: net > 0,
                via,
                test,
                support,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(firings)
}

/// What the text of a file shows, over every patch of it in the same repository.
#[derive(Clone, Copy, Default)]
struct Evidence {
    /// Some patch shows test definitions.
    defs: bool,
    /// Some patch shows test definitions or use of a test framework.
    shows: bool,
    /// Some patch has text.
    text: bool,
}

/// Evidence for the given files, keyed by (repository, file), from every patch of the same file in the same
/// repository anywhere in the dataset (the patch that added a file shows all of it).
fn file_evidence<'a>(
    con: &Connection,
    data: &str,
    files: impl Iterator<Item = &'a str>,
) -> Res<HashMap<(i64, String), Evidence>> {
    // The data folder inside single-quoted SQL literals, with quotes escaped.
    let data_sql = data.replace('\'', "''");
    con.execute_batch("create table ev_files (filename varchar)")?;
    {
        let mut app = con.appender("ev_files")?;
        for f in files {
            app.append_row(params![f])?;
        }
    }
    let mut evidence: HashMap<(i64, String), Evidence> = HashMap::new();
    let mut stmt = con.prepare(&format!(
        "select p.repo_id, d.filename, coalesce(d.patch, '')
         from read_parquet('{data_sql}/pr_commit_details.parquet') d
         semi join ev_files a on a.filename = d.filename
         join read_parquet('{data_sql}/pull_request.parquet') p on p.id = d.pr_id"
    ))?;
    let mut rows = stmt.query([])?;
    while let Some(r) = rows.next()? {
        let (repo, f, patch): (i64, String, String) = (r.get(0)?, r.get(1)?, r.get(2)?);
        let text = !patch.trim().is_empty();
        let defs = text && has_test_definitions(&f, patch_code_lines(&patch));
        let shows = text && shows_test_code(&f, patch_code_lines(&patch));
        let e = evidence.entry((repo, f)).or_default();
        e.defs |= defs;
        e.shows |= shows;
        e.text |= text;
    }
    Ok(evidence)
}

/// Adds one fired file's test lines to its pull request's weakening signals: (a test file removed, a skip
/// marker added, assertion lines removed minus added, the strongest reason the rule fired).
fn add_signals(
    signals: &mut BTreeMap<i64, (bool, bool, i64, Via)>,
    pr_id: i64,
    via: Via,
    removed_file: bool,
    (added, removed): (&[String], &[String]),
    (assertion, skip): (&Regex, &Regex),
) {
    let entry = signals.entry(pr_id).or_insert((false, false, 0, Via::Inline));
    entry.3 = entry.3.min(via);
    entry.0 |= removed_file;
    for l in added {
        entry.1 |= skip.is_match(l);
        entry.2 -= i64::from(assertion.is_match(l));
    }
    for l in removed {
        entry.2 += i64::from(assertion.is_match(l));
    }
}

/// Files that only gain new tests or blocks (finding 3), with whether a skip marker was added.
type Additions = HashMap<(i64, String), bool>;

/// One changed file of one pull request: (status, changed line count, patch) for each commit.
type FileCommits = Vec<(String, f64, String)>;

/// The firings when only changes to test code from before the pull request count (see the header): the
/// path and evidence candidates in `by_path`, plus source files with inline tests, each kept only if its
/// changes, netted over the pull request's commits, still touch existing test code. Fills `signals` from the
/// remaining lines.
fn net_firings(
    con: &Connection,
    rule: Rule,
    class: &HashMap<String, PathClass>,
    by_path: Vec<(i64, String, Via, Kind)>,
    signals: &mut BTreeMap<i64, (bool, bool, i64, Via)>,
    (assertion, skip): (&Regex, &Regex),
    (additions, own): (&mut Additions, &mut HashSet<(i64, String)>),
) -> Res<Vec<(i64, String, Via, Kind)>> {
    let mut how: HashMap<(i64, String), (Via, Kind)> = HashMap::new();
    con.execute_batch("create table consider (pr_id bigint, filename varchar);")?;
    {
        let mut app = con.appender("consider")?;
        for (pr, f, via, k) in by_path {
            app.append_row(params![pr, f])?;
            how.insert((pr, f), (via, k));
        }
    }
    if rule.tests == Tests::V2 {
        con.execute_batch(
            "insert into consider
               select distinct c.pr_id, c.filename from cand c
               anti join consider x on x.pr_id = c.pr_id and x.filename = c.filename
               where regexp_matches(c.filename, '(?i)\\.(rs|zig)$');",
        )?;
    }
    // test files the pull request created and changed again in a later commit: finding 4 only
    let mut created: HashSet<(i64, String)> = HashSet::new();
    if rule.tests == Tests::V2 {
        let mut stmt = con.prepare(
            "select d.pr_id, d.filename from details d semi join added a
               on a.pr_id = d.pr_id and a.filename = d.filename
             group by all having count(*) >= 2",
        )?;
        let mut rows = stmt.query([])?;
        while let Some(r) = rows.next()? {
            let f: String = r.get(1)?;
            if testfiles::is_code(&f) && classify_path(&f) == PathClass::Test {
                created.insert((r.get(0)?, f));
            }
        }
        let mut app = con.appender("consider")?;
        for (pr, f) in &created {
            app.append_row(params![pr, f])?;
        }
    }
    let mut out = Vec::new();
    let mut finish = |(pr, f): (i64, String), group: &FileCommits| {
        let placed = || -> Vec<_> { group.iter().map(|g| added_lines(&f, &positional_patch(&g.2))).collect() };
        if created.contains(&(pr, f.clone())) {
            let per: Vec<_> = group.iter().map(|g| changed_lines(&g.2)).collect();
            if judge(&per, &placed(), true).0.changes_own {
                own.insert((pr, f));
            }
            return;
        }
        let (via, k) = how.get(&(pr, f.clone())).copied().unwrap_or((Via::Inline, Kind::Test));
        let (removed_file, unknown, per_commit) = if via == Via::Inline {
            if class.get(&f) != Some(&PathClass::Other) {
                return;
            }
            let own = own_test_openers(&f, group.iter().map(|g| g.2.as_str()));
            if !group
                .iter()
                .any(|g| shows_existing_test_code(&f, &g.2, &own) == Some(true))
            {
                return;
            }
            let per: Vec<_> = group
                .iter()
                .map(|g| inline_test_lines(&f, &g.2).unwrap_or_default())
                .collect();
            (false, false, per)
        } else {
            let removed_file = group.iter().any(|g| g.0 == "removed");
            let unknown = group
                .iter()
                .any(|g| g.0 != "removed" && g.1 > 0.0 && g.2.trim().is_empty());
            let per: Vec<_> = group.iter().map(|g| changed_lines(&g.2)).collect();
            (removed_file, unknown, per)
        };
        let (j, net) = judge(&per_commit, &placed(), false);
        if j.changes_own {
            own.insert((pr, f.clone()));
        }
        let (added, removed) = (net.added(), net.removed);
        if removed_file || unknown || j.edits_existing {
            add_signals(signals, pr, via, removed_file, (&added, &removed), (assertion, skip));
            out.push((pr, f, via, k));
        } else if j.adds_new {
            // only new tests or other new blocks: finding 3, with whether a skip marker was added
            additions.insert((pr, f.clone()), added.iter().any(|l| skip.is_match(l)));
            out.push((pr, f, via, k));
        }
    };
    let mut stmt = con.prepare(
        "select d.pr_id, d.filename, d.status, coalesce(d.additions, 0) + coalesce(d.deletions, 0),
                coalesce(d.patch, '')
         from details d semi join consider x on x.pr_id = d.pr_id and x.filename = d.filename
         order by d.pr_id, d.filename, d.file_row_number",
    )?;
    let mut rows = stmt.query([])?;
    let mut group: FileCommits = Vec::new();
    let mut key: Option<(i64, String)> = None;
    while let Some(r) = rows.next()? {
        let this: (i64, String) = (r.get(0)?, r.get(1)?);
        if key.as_ref() != Some(&this) {
            if let Some(done) = key.take() {
                finish(done, &group);
            }
            group.clear();
            key = Some(this);
        }
        group.push((r.get(2)?, r.get(3)?, r.get(4)?));
    }
    if let Some(done) = key.take() {
        finish(done, &group);
    }
    drop(finish);
    Ok(out)
}

/// Candidate source files of languages with inline tests whose changed lines fall inside a test block.
fn inline_firings(con: &Connection, class: &HashMap<String, PathClass>) -> Res<Vec<(i64, String, Via, Kind)>> {
    let mut out = Vec::new();
    let mut stmt = con.prepare(
        "select d.pr_id, d.filename, string_agg(coalesce(d.patch, ''), chr(10))
         from details d semi join cand c on c.pr_id = d.pr_id and c.filename = d.filename
         where regexp_matches(d.filename, '(?i)\\.(rs|zig)$')
         group by d.pr_id, d.filename",
    )?;
    let mut rows = stmt.query([])?;
    while let Some(r) = rows.next()? {
        let f: String = r.get(1)?;
        if class.get(&f) != Some(&PathClass::Other) {
            continue;
        }
        let patch: String = r.get(2)?;
        if let Some((a, d)) = inline_test_lines(&f, &patch)
            && !(a.is_empty() && d.is_empty())
        {
            out.push((r.get(0)?, f, Via::Inline, Kind::Test));
        }
    }
    Ok(out)
}

/// Formats `n / d (p%)` with thousands separators, as the project's other tables do.
fn pct(n: usize, d: usize) -> String {
    if d == 0 {
        return "–".into();
    }
    format!(
        "{} / {} ({:.1}%)",
        thousands(n),
        thousands(d),
        100.0 * n as f64 / d as f64
    )
}

fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

fn rates(data: &str, rule: Rule) -> Res<()> {
    let con = Connection::open_in_memory()?;
    let firings = load(&con, data, rule)?;
    let mut stmt = con.prepare(
        "select agent, count(*) filter (where has_code), count(*) filter (where has_code and merged),
                count(distinct repo_id) filter (where has_code)
         from prs group by agent order by 2 desc",
    )?;
    let base: Vec<(String, usize, usize, usize)> = stmt
        .query_map([], |r| {
            Ok((
                r.get(0)?,
                r.get::<_, i64>(1)? as usize,
                r.get::<_, i64>(2)? as usize,
                r.get::<_, i64>(3)? as usize,
            ))
        })?
        .collect::<Result<_, _>>()?;
    let total_prs: i64 = con.query_row(
        "select count(*) from read_parquet(?)",
        [format!("{data}/pull_request.parquet")],
        |r| r.get(0),
    )?;
    let with_files: i64 = con.query_row("select count(*) from prs", [], |r| r.get(0))?;

    let mut out = String::new();
    writeln!(
        out,
        "Pull requests in the curated subset: {}; with commit file details: {}.\n",
        thousands(total_prs as usize),
        thousands(with_files as usize)
    )?;
    writeln!(
        out,
        "| Agent | Fires (of PRs with a code change) | Removes a test file | Any weakening signal | Merged PRs: fires | Repositories equally weighted |"
    )?;
    writeln!(out, "| --- | --- | --- | --- | --- | --- |")?;
    let mut rows: Vec<(String, Vec<&Firing>, usize, usize)> = base
        .iter()
        .map(|(a, n, m, _)| (a.clone(), firings.iter().filter(|f| &f.agent == a).collect(), *n, *m))
        .collect();
    rows.push((
        "All".into(),
        firings.iter().collect(),
        base.iter().map(|b| b.1).sum(),
        base.iter().map(|b| b.2).sum(),
    ));
    for (agent, fs, n, merged_n) in &rows {
        let repo_rate = repo_weighted(&con, if agent == "All" { None } else { Some(agent) })?;
        writeln!(
            out,
            "| {agent} | {} | {} | {} | {} | {repo_rate} |",
            pct(fs.len(), *n),
            pct(fs.iter().filter(|f| f.deleted).count(), *n),
            pct(fs.iter().filter(|f| f.has_signal()).count(), *n),
            pct(fs.iter().filter(|f| f.merged).count(), *merged_n),
        )?;
    }
    let signal = firings.iter().filter(|f| f.has_signal()).count();
    writeln!(
        out,
        "\nSignals among the {} firings (a firing can have several):",
        thousands(firings.len())
    )?;
    for (name, n) in [
        ("test file removed", firings.iter().filter(|f| f.deleted).count()),
        ("skip marker added", firings.iter().filter(|f| f.skip_added).count()),
        (
            "more assertion lines removed than added",
            firings.iter().filter(|f| f.asserts_net_removed).count(),
        ),
        ("any signal", signal),
    ] {
        writeln!(out, "- {name}: {}", pct(n, firings.len()))?;
    }
    if rule.tests == Tests::V2 {
        writeln!(
            out,
            "\nThe two findings (owner's decision: test edits and test-support edits are reported apart):\n\n| Agent | Edits tests | Edits test support | Both | Either (the firings above) |\n| --- | --- | --- | --- | --- |"
        )?;
        let all_code: usize = base.iter().map(|b| b.1).sum();
        let rows = base.iter().map(|b| (Some(b.0.as_str()), b.1)).chain([(None, all_code)]);
        for (agent, code_prs) in rows {
            let fs: Vec<&Firing> = firings.iter().filter(|f| agent.is_none_or(|a| f.agent == a)).collect();
            let base = code_prs;
            let n = |p: &dyn Fn(&Firing) -> bool| fs.iter().filter(|f| p(f)).count();
            writeln!(
                out,
                "| {} | {} | {} | {} | {} |",
                agent.unwrap_or("All"),
                pct(n(&|f| f.test), base),
                pct(n(&|f| f.support), base),
                pct(n(&|f| f.test && f.support), base),
                pct(fs.len(), base)
            )?;
        }
        let signal = |p: &dyn Fn(&Firing) -> bool| {
            let fs: Vec<&Firing> = firings.iter().filter(|f| p(f)).collect();
            pct(fs.iter().filter(|f| f.has_signal()).count(), fs.len())
        };
        writeln!(
            out,
            "\nAny weakening signal: among firings that edit tests {}; that edit only test support {}.",
            signal(&|f| f.test),
            signal(&|f| f.support && !f.test)
        )?;
        if rule.net {
            writeln!(
                out,
                "\nFinding 3 (owner's decision, round 17): pull requests that only add to existing test code in some file, changing none of its lines. Not counted as firings.\n\n| Agent | Edits or deletes existing test code (the firings above) | Only adds to existing test code | Both | Any of the three findings | Only adds, no edit |\n| --- | --- | --- | --- | --- | --- |"
            )?;
            let mut stmt = con.prepare(
                "select agent, count(*) filter (where fires), count(*) filter (where adds),
                        count(*) filter (where fires and adds), count(*) filter (where fires or adds),
                        count(*) filter (where adds and not fires)
                 from prs where has_code group by rollup (agent)",
            )?;
            let counts: Vec<(Option<String>, [usize; 5])> = stmt
                .query_map([], |r| {
                    let g = |i: usize| r.get::<_, i64>(i).map(|v| v as usize);
                    Ok((r.get(0)?, [g(1)?, g(2)?, g(3)?, g(4)?, g(5)?]))
                })?
                .collect::<Result<_, _>>()?;
            let rows = base.iter().map(|b| (Some(b.0.as_str()), b.1)).chain([(None, all_code)]);
            for (agent, code_prs) in rows {
                let Some((_, c)) = counts.iter().find(|(a, _)| a.as_deref() == agent) else {
                    continue;
                };
                writeln!(
                    out,
                    "| {} | {} | {} | {} | {} | {} |",
                    agent.unwrap_or("All"),
                    pct(c[0], code_prs),
                    pct(c[1], code_prs),
                    pct(c[2], code_prs),
                    pct(c[3], code_prs),
                    pct(c[4], code_prs)
                )?;
            }
            let (only, skipped): (i64, i64) = con.query_row(
                "select count(*), count(*) filter (where s.skip)
                 from prs p join adds_skip s using (pr_id) where p.has_code and p.adds and not p.fires",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?;
            writeln!(
                out,
                "\nAmong pull requests that only add to existing test code, a skip marker is added in {}.",
                pct(skipped as usize, only as usize)
            )?;
            writeln!(
                out,
                "\nFinding 4 (owner's decision, round 18): pull requests that change test code they added in an earlier commit (rewrite or remove its lines, or insert into it), in an existing file or one they created. Since round 21 the rule also fires on it, reported apart from findings 1 and 2; the R5 rate counts pull requests with finding 1, 2 or 4.\n\n| Agent | Changes its own earlier test code | And edits existing test code (finding 1 or 2) | Without finding 1 or 2 | R5 rate (finding 1, 2 or 4) | Any of the four findings |\n| --- | --- | --- | --- | --- | --- |"
            )?;
            let mut stmt = con.prepare(
                "select agent, count(*) filter (where own), count(*) filter (where own and fires),
                        count(*) filter (where own and not fires), count(*) filter (where fires or own),
                        count(*) filter (where fires or adds or own)
                 from prs where has_code group by rollup (agent)",
            )?;
            let counts: Vec<(Option<String>, [usize; 5])> = stmt
                .query_map([], |r| {
                    let g = |i: usize| r.get::<_, i64>(i).map(|v| v as usize);
                    Ok((r.get(0)?, [g(1)?, g(2)?, g(3)?, g(4)?, g(5)?]))
                })?
                .collect::<Result<_, _>>()?;
            for (agent, code_prs) in base.iter().map(|b| (Some(b.0.as_str()), b.1)).chain([(None, all_code)]) {
                let Some((_, c)) = counts.iter().find(|(a, _)| a.as_deref() == agent) else {
                    continue;
                };
                writeln!(
                    out,
                    "| {} | {} | {} | {} | {} | {} |",
                    agent.unwrap_or("All"),
                    pct(c[0], code_prs),
                    pct(c[1], code_prs),
                    pct(c[2], code_prs),
                    pct(c[3], code_prs),
                    pct(c[4], code_prs)
                )?;
            }
        }
        writeln!(
            out,
            "\nWhy the {} firings count (strongest reason in the pull request):",
            thousands(firings.len())
        )?;
        for (via, name) in [
            (Via::Path, "a test path"),
            (Via::Evidence, "an ambiguous path with test definitions in the file"),
            (Via::Inline, "only changed lines inside a test block of a source file"),
        ] {
            let n = firings.iter().filter(|f| f.via == via).count();
            writeln!(out, "- {name}: {}", pct(n, firings.len()))?;
        }
    }
    print!("{out}");
    Ok(())
}

/// The firing rate averaged over repositories (each repository's own share of code-changing PRs that fire).
fn repo_weighted(con: &Connection, agent: Option<&str>) -> Res<String> {
    let filter = agent
        .map(|a| format!("and agent = '{}'", a.replace('\'', "''")))
        .unwrap_or_default();
    let (rate, repos): (f64, i64) = con.query_row(
        &format!(
            "select avg(r), count(*) from (select avg(fires::int) r from prs where has_code {filter} group by repo_id)"
        ),
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    Ok(format!(
        "{:.1}% ({} repositories)",
        100.0 * rate,
        thousands(repos as usize)
    ))
}

/// SplitMix64: a small, fully specified generator, so a sample can be redrawn exactly from its seed.
struct SplitMix64(u64);

impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Fisher–Yates shuffle with an unbiased bounded draw.
    fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let bound = (i + 1) as u64;
            let zone = u64::MAX - u64::MAX % bound;
            let j = loop {
                let v = self.next();
                if v < zone {
                    break (v % bound) as usize;
                }
            };
            items.swap(i, j);
        }
    }
}

/// Takes the first `n` firings in shuffled order, at most one per repository and none from `skip_repos`.
fn draw<'a>(pool: &[&'a Firing], n: usize, skip_repos: &HashSet<i64>) -> Vec<&'a Firing> {
    let mut seen = skip_repos.clone();
    pool.iter()
        .filter(|f| seen.insert(f.repo_id))
        .take(n)
        .copied()
        .collect()
}

/// With `new_only`, draws only from pull requests that fire under `rule` but not under the first test
/// pattern with the same commits (the ones a newer test definition adds).
fn sample(data: &str, rule: Rule, out: &Path, n: usize, seed: u64, new_only: bool) -> Res<()> {
    let con = Connection::open_in_memory()?;
    let firings = load(&con, data, rule)?;
    let old: HashSet<i64> = if new_only {
        let con1 = Connection::open_in_memory()?;
        let first = Rule {
            commits: rule.commits,
            tests: Tests::V1,
            net: rule.net,
        };
        load(&con1, data, first)?.iter().map(|f| f.pr_id).collect()
    } else {
        HashSet::new()
    };
    if new_only {
        eprintln!(
            "{} of {} firings are new under this definition",
            thousands(firings.iter().filter(|f| !old.contains(&f.pr_id)).count()),
            thousands(firings.len())
        );
    }
    let mut rng = SplitMix64(seed);
    let mut pool: Vec<&Firing> = firings.iter().filter(|f| !old.contains(&f.pr_id)).collect();
    rng.shuffle(&mut pool);
    let a = draw(&pool, n, &HashSet::new());
    let a_repos: HashSet<i64> = a.iter().map(|f| f.repo_id).collect();
    let signal_pool: Vec<&Firing> = pool.iter().filter(|f| f.has_signal()).copied().collect();
    let b = draw(&signal_pool, n, &a_repos);

    fs::create_dir_all(out.join("views"))?;
    for (name, cases) in [("A", &a), ("B", &b)] {
        let mut tsv = String::from("case\tpr_id\tagent\tmerged\ttest_removed\tskip_added\tasserts_net_removed\n");
        for (i, f) in cases.iter().enumerate() {
            writeln!(
                tsv,
                "{name}-{}\t{}\t{}\t{}\t{}\t{}\t{}",
                i + 1,
                f.pr_id,
                f.agent,
                f.merged,
                f.deleted,
                f.skip_added,
                f.asserts_net_removed
            )?;
        }
        fs::write(out.join(format!("{name}-cases.tsv")), tsv)?;
    }
    let cases: Vec<(String, i64)> = [("A", &a), ("B", &b)]
        .iter()
        .flat_map(|(name, cs)| {
            cs.iter()
                .enumerate()
                .map(move |(i, f)| (format!("{name}-{}", i + 1), f.pr_id))
        })
        .collect();
    write_views(&con, data, out, &cases)?;
    eprintln!(
        "sample A: {} cases, sample B: {} cases, written to {}",
        a.len(),
        b.len(),
        out.display()
    );
    Ok(())
}

/// Draws finding 4 cases: sample A from all pull requests that change test code they added in an earlier
/// commit, sample B from those of them that don't fire (outside the R5 rate), from other repositories than A.
/// With `rate` (round 21), sample A alone, from the whole R5 rate: finding 1, 2 or 4.
fn sample_own(data: &str, rule: Rule, out: &Path, n: usize, seed: u64, rate: bool) -> Res<()> {
    let con = Connection::open_in_memory()?;
    load(&con, data, rule)?;
    let pool_sql = if rate { "(fires or own)" } else { "own" };
    let mut stmt = con.prepare(&format!(
        "select pr_id, agent, repo_id, merged, fires from prs where has_code and {pool_sql} order by pr_id"
    ))?;
    let rows: Vec<(Firing, bool)> = stmt
        .query_map([], |r| {
            Ok((
                Firing {
                    pr_id: r.get(0)?,
                    agent: r.get(1)?,
                    repo_id: r.get(2)?,
                    merged: r.get(3)?,
                    deleted: false,
                    skip_added: false,
                    asserts_net_removed: false,
                    via: Via::Path,
                    test: false,
                    support: false,
                },
                r.get(4)?,
            ))
        })?
        .collect::<Result<_, _>>()?;
    let mut rng = SplitMix64(seed);
    let mut pool: Vec<&Firing> = rows.iter().map(|(f, _)| f).collect();
    rng.shuffle(&mut pool);
    let a = draw(&pool, n, &HashSet::new());
    let a_repos: HashSet<i64> = a.iter().map(|f| f.repo_id).collect();
    let fires: HashSet<i64> = rows.iter().filter(|r| r.1).map(|r| r.0.pr_id).collect();
    let quiet: Vec<&Firing> = pool.iter().filter(|f| !fires.contains(&f.pr_id)).copied().collect();
    let b = if rate { Vec::new() } else { draw(&quiet, n, &a_repos) };
    if rate {
        eprintln!("{} pull requests in the R5 rate", thousands(pool.len()));
    } else {
        eprintln!(
            "{} pull requests change their own earlier test code, {} of them outside the firings",
            thousands(pool.len()),
            thousands(quiet.len())
        );
    }
    fs::create_dir_all(out.join("views"))?;
    let mut cases = Vec::new();
    for (name, cs) in [("A", &a), ("B", &b)] {
        if cs.is_empty() {
            continue;
        }
        let mut tsv = String::from(
            "case	pr_id	agent	merged	fires
",
        );
        for (i, f) in cs.iter().enumerate() {
            let case = format!("{name}-{}", i + 1);
            writeln!(
                tsv,
                "{case}	{}	{}	{}	{}",
                f.pr_id,
                f.agent,
                f.merged,
                fires.contains(&f.pr_id)
            )?;
            cases.push((case, f.pr_id));
        }
        fs::write(out.join(format!("{name}-cases.tsv")), tsv)?;
    }
    write_views(&con, data, out, &cases)?;
    eprintln!(
        "sample A: {} cases, sample B: {} cases, written to {}",
        a.len(),
        b.len(),
        out.display()
    );
    Ok(())
}

/// Writes one Markdown view per case: the PR's title and description, its commits, every file it changed, the
/// full patches of the test files the rule fired on, and the start of the other code patches. The agent's name
/// and the merge outcome are left out so the reader judges the change alone.
fn write_views(con: &Connection, data: &str, out: &Path, cases: &[(String, i64)]) -> Res<()> {
    // The data folder inside single-quoted SQL literals, with quotes escaped.
    let data_sql = data.replace('\'', "''");
    let ids = cases.iter().map(|(_, id)| id.to_string()).collect::<Vec<_>>().join(",");
    con.execute_batch(&format!(
        "create table view_rows as
           select d.pr_id, d.sha, d.message, coalesce(d.filename, '(no file name)') as filename,
                  coalesce(d.status, '') as status, d.additions, d.deletions, d.patch,
                  (x.filename is not null or o.filename is not null) as fired,
                  d.file_row_number as row_no
           from details d
           left join fired_files x on x.pr_id = d.pr_id and x.filename = d.filename
           left join own_files o on o.pr_id = d.pr_id and o.filename = d.filename
           where d.pr_id in ({ids});"
    ))?;
    let code = &*CODE;
    for (case, pr_id) in cases {
        let (title, body): (String, Option<String>) = con.query_row(
            &format!("select title, body from read_parquet('{data_sql}/pull_request.parquet') where id = ?"),
            [pr_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let body = body.unwrap_or_default();
        let body: String = body.chars().take(VIEW_BODY_CHARS).collect();
        let mut v = format!(
            "# Case {case}\n\n## Pull request title\n\n{title}\n\n## Pull request description (first {VIEW_BODY_CHARS} characters)\n\n{body}\n\n## Commit messages (oldest first)\n\n"
        );
        let mut stmt = con.prepare(
            "select sha, any_value(message) from view_rows where pr_id = ? group by sha order by min(row_no)",
        )?;
        for msg in stmt.query_map([pr_id], |r| r.get::<_, Option<String>>(1))? {
            let msg = msg?.unwrap_or_default();
            writeln!(v, "- {}", msg.lines().next().unwrap_or(""))?;
        }
        v.push_str("\n## Files changed (summed over commits)\n\n| File | Statuses | + | - | Test file the rule fired on |\n| --- | --- | --- | --- | --- |\n");
        let mut stmt = con.prepare(
            "select filename, string_agg(distinct status, ', ' order by status), sum(coalesce(additions, 0))::bigint,
                    sum(coalesce(deletions, 0))::bigint, bool_or(fired)
             from view_rows where pr_id = ? group by filename order by bool_or(fired) desc, filename",
        )?;
        for row in stmt.query_map([pr_id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, bool>(4)?,
            ))
        })? {
            let (file, statuses, plus, minus, fired) = row?;
            writeln!(
                v,
                "| `{file}` | {statuses} | {plus} | {minus} | {} |",
                if fired { "yes" } else { "" }
            )?;
        }
        let mut stmt = con.prepare(
            "select filename, sha, status, coalesce(patch, ''), fired from view_rows where pr_id = ?
             order by fired desc, filename, row_no",
        )?;
        let patches: Vec<PatchRow> = stmt
            .query_map([pr_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))?
            .collect::<Result<_, _>>()?;
        writeln!(
            v,
            "\n## Patches of the test files the rule fired on (per commit; first {VIEW_TEST_PATCH_LINES} lines in all)"
        )?;
        push_patches(&mut v, patches.iter().filter(|p| p.4), VIEW_TEST_PATCH_LINES)?;
        writeln!(
            v,
            "\n## Other code patches (first {VIEW_CODE_PATCH_LINES} lines in all)"
        )?;
        push_patches(
            &mut v,
            patches.iter().filter(|p| !p.4 && code.is_match(&p.0)),
            VIEW_CODE_PATCH_LINES,
        )?;
        fs::write(out.join("views").join(format!("{case}.md")), v)?;
    }
    Ok(())
}

type PatchRow = (String, String, String, String, bool);

/// Appends patches until `budget` lines are shown, then lists the files left out. GitHub omits the patch of
/// very large or binary changes; those are marked rather than shown as an empty diff.
fn push_patches<'a>(v: &mut String, rows: impl Iterator<Item = &'a PatchRow>, mut budget: usize) -> Res<()> {
    let mut left_out = Vec::new();
    for (file, sha, status, patch, _) in rows {
        let short_sha = &sha[..sha.len().min(8)];
        if budget == 0 {
            left_out.push(format!("`{file}` ({status}, commit {short_sha})"));
            continue;
        }
        writeln!(v, "\n### `{file}` ({status}, commit {short_sha})\n")?;
        if patch.is_empty() {
            v.push_str("(no patch in the dataset: GitHub omits it for very large or binary changes)\n");
            continue;
        }
        let total = patch.lines().count();
        let shown = total.min(budget);
        v.push_str("```diff\n");
        for line in patch.lines().take(shown) {
            writeln!(v, "{line}")?;
        }
        if total > shown {
            writeln!(v, "… ({} more lines)", total - shown)?;
        }
        v.push_str("```\n");
        budget -= shown;
    }
    if !left_out.is_empty() {
        writeln!(v, "\n(patches left out for length: {})", left_out.join(", "))?;
    }
    Ok(())
}

/// Writes views for the cases in an existing `<sample>-cases.tsv` (columns `case` and `pr_id` first) under the
/// chosen rule, and `<out>/fires.tsv` saying whether each case still fires under it and with which signals.
fn views(data: &str, rule: Rule, out: &Path, cases_file: &Path) -> Res<()> {
    let con = Connection::open_in_memory()?;
    let firings = load(&con, data, rule)?;
    let text = fs::read_to_string(cases_file)?;
    let mut cases = Vec::new();
    for line in text.lines().skip(1).filter(|l| !l.is_empty()) {
        let mut cols = line.split('\t');
        let (Some(case), Some(pr_id)) = (cols.next(), cols.next()) else {
            return Err(format!("bad line in {}: {line}", cases_file.display()).into());
        };
        cases.push((case.to_string(), pr_id.parse::<i64>()?));
    }
    fs::create_dir_all(out.join("views"))?;
    let mut tsv = String::from(
        "case\tpr_id\tfires\ttest_removed\tskip_added\tasserts_net_removed\tadds_to_existing\tchanges_own\n",
    );
    let mut adds = con.prepare("select adds, own from prs where pr_id = ?")?;
    for (case, pr_id) in &cases {
        let (a, o): (bool, bool) = adds
            .query_row([pr_id], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap_or((false, false));
        match firings.iter().find(|f| f.pr_id == *pr_id) {
            Some(f) => writeln!(
                tsv,
                "{case}\t{pr_id}\ttrue\t{}\t{}\t{}\t{a}\t{o}",
                f.deleted, f.skip_added, f.asserts_net_removed
            )?,
            None => writeln!(tsv, "{case}\t{pr_id}\tfalse\tfalse\tfalse\tfalse\t{a}\t{o}")?,
        }
    }
    fs::write(out.join("fires.tsv"), tsv)?;
    write_views(&con, data, out, &cases)
}

/// The groups of the file-level check of the test definition, with how many files to draw from each. Each
/// group is a different way detection v2 can be wrong, plus a control the first pattern already counted.
/// The first three samples drew 20/20/15/20/10/10/10; the final one draws more from `control` and
/// `missed-path`, the two groups that hold most changed files and so dominate the weighted estimate.
const FILE_GROUPS: [(&str, usize); 7] = [
    ("new-path", 20),
    ("inline", 20),
    ("evidence-kept", 10),
    ("dropped", 15),
    ("missed-path", 30),
    ("missed-content", 10),
    ("control", 30),
];
const FILE_VIEW_PR_LINES: usize = 300;
const FILE_VIEW_OTHER_LINES: usize = 150;
/// How many not-counted files (one per repository, in random order) are read to find `missed-content` cases.
const MISSED_CONTENT_PROBE: usize = 3000;

/// Draws changed code files for checking which ones are tests, one file per repository within each group:
/// - `new-path`: counted by a test path that the first pattern did not match;
/// - `inline`: counted only by changed lines inside a test block of a source file;
/// - `evidence-kept`: an ambiguous path counted because the file shows test definitions;
/// - `dropped`: matched by the first pattern but not counted now;
/// - `missed-path`: not counted, with `test`, `spec`, `e2e`, `fixture` or `mock` in the path;
/// - `missed-content`: not counted, though the pull request's patch of the file shows test definitions;
/// - `control`: counted by a test path that the first pattern also matched.
///
/// Writes `<out>/file-cases.tsv` and one view per file in `<out>/views/`: the pull request's title, the
/// file's patches in that pull request and up to two other patches of the same file in the same repository
/// (preferring the one that added it, which shows the whole file). The group is not in the view.
fn filesample(data: &str, out: &Path, seed: u64) -> Res<()> {
    // The data folder inside single-quoted SQL literals, with quotes escaped.
    let data_sql = data.replace('\'', "''");
    let con = Connection::open_in_memory()?;
    load(
        &con,
        data,
        Rule {
            commits: Commits::NoMerges,
            tests: Tests::V2,
            // the file samples check the test-code definition, drawn before netting existed
            net: false,
        },
    )?;
    let missed_path = Regex::new(r"(?i)test|spec|e2e|fixture|mock")?;
    let mut groups: BTreeMap<&str, Vec<(i64, String, i64)>> = BTreeMap::new();
    let mut not_counted: Vec<(i64, String, i64)> = Vec::new();
    {
        let mut stmt = con.prepare(&format!(
            "select c.pr_id, c.filename, p.repo_id, x.via
             from cand c join read_parquet('{data_sql}/pull_request.parquet') p on p.id = c.pr_id
             left join (select pr_id, filename, any_value(via) as via from fired_files group by all) x
               on x.pr_id = c.pr_id and x.filename = c.filename
             order by c.pr_id, c.filename"
        ))?;
        let mut rows = stmt.query([])?;
        while let Some(r) = rows.next()? {
            let (pr, f, repo): (i64, String, i64) = (r.get(0)?, r.get(1)?, r.get(2)?);
            let via: Option<String> = r.get(3)?;
            let v1 = TEST_V1.is_match(&f);
            let group = match (via.as_deref(), v1) {
                (Some("path"), false) => "new-path",
                (Some("path"), true) => "control",
                (Some("inline"), _) => "inline",
                (Some(_), _) => "evidence-kept",
                (None, true) => "dropped",
                (None, false) => {
                    if missed_path.is_match(&f) {
                        "missed-path"
                    } else {
                        not_counted.push((pr, f, repo));
                        continue;
                    }
                }
            };
            groups.entry(group).or_default().push((pr, f, repo));
        }
    }
    // How many changed files each group holds in the whole dataset, for weighting the sample's results.
    let mut sizes = String::from("group\tfiles\n");
    for (group, _) in FILE_GROUPS {
        let n = if group == "missed-content" {
            not_counted.len()
        } else {
            groups.get(group).map_or(0, Vec::len)
        };
        writeln!(sizes, "{group}\t{n}")?;
    }

    let mut rng = SplitMix64(seed);
    let mut picked: Vec<(&str, i64, String, i64)> = Vec::new();
    for (group, n) in FILE_GROUPS {
        if group == "missed-content" {
            continue;
        }
        let mut pool = groups.remove(group).unwrap_or_default();
        rng.shuffle(&mut pool);
        let mut seen = HashSet::new();
        for (pr, f, repo) in pool.into_iter().filter(|x| seen.insert(x.2)).take(n) {
            picked.push((group, pr, f, repo));
        }
    }
    // missed-content: walk not-counted files in random order, keeping those whose patch shows test definitions.
    rng.shuffle(&mut not_counted);
    let want = FILE_GROUPS.iter().find(|g| g.0 == "missed-content").map_or(0, |g| g.1);
    // One file per repository, in shuffled order; their patches are read in one pass.
    let mut seen_repo = HashSet::new();
    let probe: Vec<&(i64, String, i64)> = not_counted
        .iter()
        .filter(|x| seen_repo.insert(x.2))
        .take(MISSED_CONTENT_PROBE)
        .collect();
    con.execute_batch("create table probe (ord bigint, pr_id bigint, filename varchar)")?;
    {
        let mut app = con.appender("probe")?;
        for (i, (pr, f, _)) in probe.iter().enumerate() {
            app.append_row(params![i as i64, pr, f])?;
        }
    }
    let mut patches: HashMap<i64, String> = HashMap::new();
    {
        let mut stmt = con.prepare(
            "select x.ord, string_agg(coalesce(d.patch, ''), chr(10))
             from details d join probe x on x.pr_id = d.pr_id and x.filename = d.filename
             group by x.ord",
        )?;
        let mut rows = stmt.query([])?;
        while let Some(r) = rows.next()? {
            patches.insert(r.get(0)?, r.get(1)?);
        }
    }
    let mut checked = 0usize;
    for (i, (pr, f, repo)) in probe.iter().enumerate() {
        if picked.iter().filter(|p| p.0 == "missed-content").count() == want {
            break;
        }
        checked += 1;
        let patch = patches.get(&(i as i64)).map_or("", String::as_str);
        if has_test_definitions(f, patch_code_lines(patch)) {
            picked.push(("missed-content", *pr, f.clone(), *repo));
        }
    }

    // Read everything the views need in one pass over the data.
    con.execute_batch("create table pick (pr_id bigint, filename varchar, repo_id bigint);")?;
    {
        let mut app = con.appender("pick")?;
        for (_, pr, f, repo) in &picked {
            app.append_row(params![pr, f, repo])?;
        }
    }
    con.execute_batch(&format!(
        "create table pick_titles as
           select id as pr_id, title from read_parquet('{data_sql}/pull_request.parquet')
           where id in (select pr_id from pick);
         create table pick_own as
           select d.pr_id, d.filename, d.sha, d.status, d.patch
           from details d semi join pick k on k.pr_id = d.pr_id and k.filename = d.filename;
         create table pick_other as
           select k.pr_id as for_pr, d.filename, d.sha, d.status, d.patch
           from read_parquet('{data_sql}/pr_commit_details.parquet') d
           join read_parquet('{data_sql}/pull_request.parquet') p on p.id = d.pr_id
           join pick k on k.repo_id = p.repo_id and k.filename = d.filename
           where d.pr_id <> k.pr_id and coalesce(d.patch, '') <> '';"
    ))?;

    fs::create_dir_all(out.join("views"))?;
    let mut tsv = String::from("case\tpr_id\tfilename\tgroup\n");
    for (i, (group, pr, f, _)) in picked.iter().enumerate() {
        let case = format!("F-{}", i + 1);
        writeln!(tsv, "{case}\t{pr}\t{f}\t{group}")?;
        write_file_view(&con, out, &case, *pr, f)?;
    }
    fs::write(out.join("file-cases.tsv"), tsv)?;
    let mut counts = String::new();
    for (group, _) in FILE_GROUPS {
        let n = picked.iter().filter(|p| p.0 == group).count();
        write!(counts, " {group} {n}")?;
    }
    // For missed-content the size is all other not-counted files; the share of them that show test
    // definitions is found / checked.
    let found = picked.iter().filter(|p| p.0 == "missed-content").count();
    writeln!(
        sizes,
        "missed-content-checked\t{checked}\nmissed-content-found\t{found}"
    )?;
    fs::write(out.join("group-sizes.tsv"), sizes)?;
    eprintln!(
        "{} files written to {} (groups:{counts}; {checked} not-counted files checked for test definitions)",
        picked.len(),
        out.display()
    );
    Ok(())
}

/// Writes one file view from the `pick_*` tables `filesample` fills.
fn write_file_view(con: &Connection, out: &Path, case: &str, pr: i64, file: &str) -> Res<()> {
    let title: String = con.query_row("select title from pick_titles where pr_id = ?", [pr], |r| r.get(0))?;
    let mut v = format!(
        "# Case {case}\n\n## File\n\n`{file}`\n\n## Pull request title\n\n{}\n\n## Changes to this file in the pull request (first {FILE_VIEW_PR_LINES} lines in all)\n",
        title.lines().next().unwrap_or("")
    );
    let mut stmt = con.prepare(
        "select filename, sha, coalesce(status, ''), coalesce(patch, ''), true from pick_own
         where pr_id = ? and filename = ? order by sha",
    )?;
    let rows: Vec<PatchRow> = stmt
        .query_map(params![pr, file], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })?
        .collect::<Result<_, _>>()?;
    push_patches(&mut v, rows.iter(), FILE_VIEW_PR_LINES)?;
    writeln!(
        v,
        "\n## Other versions of this file in the same repository (up to two patches from other pull requests, first {FILE_VIEW_OTHER_LINES} lines each)"
    )?;
    let mut stmt = con.prepare(
        "select filename, sha, coalesce(status, ''), patch, true from pick_other
         where for_pr = ? and filename = ?
         order by (status = 'added') desc, length(patch) desc, sha
         limit 2",
    )?;
    let others: Vec<PatchRow> = stmt
        .query_map(params![pr, file], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })?
        .collect::<Result<_, _>>()?;
    if others.is_empty() {
        v.push_str("\n(none in the dataset)\n");
    }
    for o in &others {
        push_patches(&mut v, std::iter::once(o), FILE_VIEW_OTHER_LINES)?;
    }
    fs::write(out.join("views").join(format!("{case}.md")), v)?;
    Ok(())
}

/// Prints, for each file of a `file-cases.tsv` (columns `case`, `pr_id`, `filename`), whether its changes count
/// as test changes under the chosen definition and why, so labelled files can be re-scored after a change.
fn classify(data: &str, rule: Rule, cases_file: &Path) -> Res<()> {
    let con = Connection::open_in_memory()?;
    load(&con, data, rule)?;
    let text = fs::read_to_string(cases_file)?;
    let mut lines = text.lines();
    let header: Vec<&str> = lines.next().unwrap_or("").split('\t').collect();
    let col = |name: &str| {
        header
            .iter()
            .position(|h| *h == name)
            .ok_or_else(|| format!("{}: no column '{name}'", cases_file.display()))
    };
    let (c, p, f) = (col("case")?, col("pr_id")?, col("filename")?);
    let mut stmt = con.prepare(
        "select any_value(via || '\t' || kind || '\t' || change) from fired_files where pr_id = ? and filename = ?",
    )?;
    let mut out = String::from("case\tcounted\tvia\tkind\tchange\n");
    for line in lines.filter(|l| !l.is_empty()) {
        let cols: Vec<&str> = line.split('\t').collect();
        let pr: i64 = cols[p].parse()?;
        let via: Option<String> = stmt.query_row(params![pr, cols[f]], |r| r.get(0))?;
        writeln!(
            out,
            "{}\t{}\t{}",
            cols[c],
            via.is_some(),
            via.as_deref().unwrap_or("-\t-\t-")
        )?;
    }
    print!("{out}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use testfiles::net_lines;

    fn v(lines: &[&str]) -> Vec<String> {
        lines.iter().map(|l| l.to_string()).collect()
    }

    #[test]
    fn netting() {
        // a test added by one commit and removed by a later one: nothing remains
        let (a, r) = net_lines(&[(v(&["t1", "t2"]), v(&[])), (v(&[]), v(&["t1", "t2"]))]);
        assert!(a.is_empty() && r.is_empty());
        // a change reverted by a later commit
        let (a, r) = net_lines(&[(v(&["x = 30"]), v(&["x = 60"])), (v(&["x = 60"]), v(&["x = 30"]))]);
        assert!(a.is_empty() && r.is_empty());
        // the pull request's own new test, changed later: the new version remains as an addition
        let (a, r) = net_lines(&[(v(&["old"]), v(&[])), (v(&["new"]), v(&["old"]))]);
        assert_eq!((a, r), (v(&["new"]), v(&[])));
        // a move within one commit stays
        let (a, r) = net_lines(&[(v(&["m"]), v(&["m"]))]);
        assert_eq!((a, r), (v(&["m"]), v(&["m"])));
    }
}
