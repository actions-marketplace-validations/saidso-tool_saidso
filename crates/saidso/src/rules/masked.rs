//! What the visible output of a check says when a pipe hides its exit code (R4, round 35).
//!
//! On real sessions a pipe before a commit rarely hides anything: the output that is left usually shows that the
//! check passed. R4 reports only when that output shows a failure or doesn't show the result.

use std::borrow::Cow;
use std::sync::LazyLock;

use regex::Regex;

use super::shell::{ShellSegment, bin_base};

/// The result a check's visible output shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    Passed,
    Failed,
    Nothing,
}

static ANSI_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\x1b\[[0-9;?]*[A-Za-z]").unwrap());

/// Removes terminal colour codes, which split a summary such as `Tests  268 passed`.
pub fn strip_colours(output: &str) -> Cow<'_, str> {
    ANSI_RE.replace_all(output, "")
}

/// A tool's own word that it failed. It wins over any sign of a pass in the same output.
static FAILED_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?m)(",
        r"\b(BUILD|TEST|Build|build) (FAILED|FAILURE|[Ff]ailed)\b|test result: FAILED|\berror TS[0-9]+",
        r"|^\s*--- FAIL\b|^FAIL\b|^not ok [0-9]|=+ FAILURES =+|^FAILED\s+\S+|^make(\[[0-9]+\])?: \*\*\*",
        r"|could not compile|ELIFECYCLE|^npm (ERR!|error)|^error Command failed|\brun failed\b",
        r"|(exited with|with exit) (code|status) [1-9]",
        r")"
    ))
    .unwrap()
});

/// A count of failures.
static FAILURE_COUNT_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"\b[1-9][0-9]* ([Ee]rrors?|problems?|issues?|[Ff]ailures?|[Ff]ailed|failing|fail)\b",
        r"|\b([Ff]ail(ed|ures)?|[Ee]rrors|FAILED)[:=]?\s*[1-9]"
    ))
    .unwrap()
});

/// Lines that report a problem. A passing run can print them too, so they count only when nothing shows a pass.
static PROBLEM_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?m)(",
        r"^\s*(error|ERROR|Error|fatal|FATAL)(\[\w+\])?\b|^\s*\w*(Error|Exception):|: (error|fatal error):?\s",
        r"|\bpanicked at\b|Traceback \(most recent call last\)|command not found|^E\s+\w|^\s*[✖✗✘×]\s",
        r")"
    ))
    .unwrap()
});

static PASSED_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?m)(",
        r"\b[1-9][0-9]* (tests? |specs? |checks? )?(passed|passing|pass)\b|\b([Pp]ass(ed)?|PASSED)[:=]?\s*[1-9]",
        r"|^[.s]+ +\[100%\]$|\b(all|All|ALL) ([\w-]+ ){0,3}(passed|pass|PASSED|green)\b|test result: ok\b|^ok\s+\S|^PASS$|\bOK \([0-9]+ tests?|^OK$",
        r"|^DONE [0-9]+ tests\b|\b[Ff]ail(ed)?[:=]\s*0\b|\b0 ([Ee]rr(ors?|o\(s\))|problems?|issues?|failures?|failed|failing|fail)(\b|\s|$)",
        r"|\b[Nn]o ([\w-]+ )?(errors?|issues?|problems?|offenses|failures)\b|\bno fixes applied\b|\bNo fixes applied\b",
        r"|\b(BUILD|TEST) (SUCCESS|SUCCESSFUL|SUCCEEDED)\b|\b[Bb]uild ([Ss]ucceeded|successful|complete)\b|^\[SUCCESS\]|\[build\] Complete!|\bBuild success\b|\bSuccessfully ran target",
        r"|✓ built in |\b[Cc]ompiled ([\w-]+ )?successfully\b|\bcompiled with 0 errors\b|^\s*Finished `?(dev|release|test)\b",
        r"|^All matched files use Prettier|^Done in [0-9.]+ ?m?s|^(\[[\w:.-]+\] )?Finished in [0-9.]+m?s",
        // Printed only once the build is through: turbo, Next.js and Vite.
        r"|\bTasks:\s+[1-9][0-9]* successful|prerendered as static|chunkSizeWarningLimit",
        r")"
    ))
    .unwrap()
});

/// A line about a run that ran no tests, which some tools still call a pass.
static NO_TESTS_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\bno tests? (to run|ran|found|collected|files|executed|matches)|\b(collected|running|ran) 0 (items|tests)|\b0 (passed|passing|examples)\b|^=* ?[0-9]+ deselected\b|^\S? ?tests 0$",
    )
    .unwrap()
});

/// True when a test run's output says that it ran no tests, and nothing in it shows a test that did run.
pub fn ran_no_tests(output: &str) -> bool {
    static RAN_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(concat!(
            r"(?i)\b[1-9][0-9]* ((tests?|specs?|checks?|examples?|suites?|files?) )?(passed|passing|pass|failed|failing|fail)\b",
            r"|\b(pass(ed)?|fail(ed|ures)?|tests( run)?)[:=]?\s+[1-9]|\b(running|ran) [1-9]|\bOK \([1-9]|\b[1-9][0-9]* (tests|examples|runs)\b",
            r"|^(\[[\w:.-]+\] )?ok\s+\S|\[100%\]"
        ))
        .unwrap()
    });
    let output = strip_colours(output);
    let mut lines = output.lines().map(str::trim);
    output.lines().any(|l| NO_TESTS_RE.is_match(l.trim()))
        && !lines.any(|l| RAN_RE.is_match(l) && !NO_TESTS_RE.is_match(l))
}

/// True when "no tests" is only said about some of the packages, and a filter may have cut the rest: the last lines of
/// `cargo test | tail` are the doc-tests, which are often none.
pub fn no_tests_may_be_partial(
    segments: &[ShellSegment],
    is_test: impl Fn(&ShellSegment) -> bool,
    output: &str,
) -> bool {
    static CARGO_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\brunning 0 tests|\b0 passed; 0 failed").unwrap());
    static GO_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[no tests? (files|to run)\]").unwrap());
    let output = strip_colours(output);
    let lines: Vec<&str> = output
        .lines()
        .map(str::trim)
        .filter(|l| NO_TESTS_RE.is_match(l))
        .collect();
    if !lines.iter().all(|l| CARGO_RE.is_match(l) || GO_RE.is_match(l)) {
        return false;
    }
    let about_go = lines.iter().any(|l| GO_RE.is_match(l));
    let shown = output.lines().count();
    // Another cargo command in the line prints `Finished` too, so there it says nothing about the tests.
    let cargo_commands = segments
        .iter()
        .filter(|s| s.words.first().is_some_and(|w| bin_base(w) == "cargo"))
        .count();
    let from_start = cargo_commands < 2
        && output
            .lines()
            .any(|l| l.trim_start().starts_with("Finished ") || l.trim_start().starts_with("Compiling "));
    let cuts = |s: &ShellSegment| match s.words.first().map(|w| bin_base(w)).as_deref() {
        // Blank lines around the output may be gone.
        Some("tail" | "head") => !from_start && shown + 2 >= line_limit(&s.words),
        Some("grep" | "egrep" | "rg" | "awk" | "sed") => about_go,
        _ => false,
    };
    (0..segments.len()).any(|i| {
        is_test(&segments[i])
            && (i..segments.len() - 1)
                .take_while(|&j| segments[j].piped_into_next)
                .any(|j| cuts(&segments[j + 1]))
    })
}

/// How many lines `tail -5` or `head -n 20` keeps.
fn line_limit(words: &[String]) -> usize {
    words[1..]
        .iter()
        .map(|w| w.trim_start_matches(|c: char| !c.is_ascii_digit()))
        .find_map(|w| w.parse().ok())
        .unwrap_or(10)
}

/// Lines that say nothing about the result: what a task runner prints before the tool starts (`> pkg@1.0.0 build`,
/// `$ tsc --noEmit`), separators the agent prints itself (`---`, `=== types ===`), notes from Node and the agent's
/// shell, and the exit code of the last command in the pipe.
static NOISE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"^((\[[\w:.-]+\] )?[>$]\s.*|[-=]{2,}.*|\(node:[0-9]+\).*|\(Use `node .*|Shell cwd was reset to .*|\[rerun: \w+\]",
        r"|(?i:[\w ]*exit( ?code)?)\s*[:=]\s*[0-9]*)$"
    ))
    .unwrap()
});

/// A `grep` for problems: finding none prints nothing.
static GREP_PROBLEMS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)err|fail|warn|problem|panic").unwrap());

/// Reads the output of a command whose last check, `segments[at]`, is piped into something else. `is_test` tells a
/// test run from a build, linter or type checker, which print nothing or next to nothing when all is well. `checks`
/// is the number of checks in the command.
pub fn shown_result(segments: &[ShellSegment], at: usize, is_test: bool, checks: usize, output: &str) -> Shown {
    let output = strip_colours(output);
    if FAILED_RE.is_match(&output) {
        return Shown::Failed;
    }
    // Go prints a bare `PASS` even when it ran no tests.
    let ran_nothing = NO_TESTS_RE.is_match(&output)
        && !no_tests_may_be_partial(segments, |s| std::ptr::eq(s, &segments[at]), &output);
    let passes = |l: &str| PASSED_RE.is_match(l) && !(ran_nothing && (l == "PASS" || NO_TESTS_RE.is_match(l)));
    let (mut failed_at, mut passed_at) = (None, None);
    for (i, line) in output.lines().map(str::trim_end).enumerate() {
        // ESLint counts warnings as problems: `7 problems (0 errors, 7 warnings)`.
        if FAILURE_COUNT_RE.is_match(line) && !line.contains("(0 errors") {
            failed_at = Some(i);
        } else if passes(line) {
            passed_at = Some(i);
        }
    }
    // Code under test can log failures of its own, so with a single check the last word counts.
    match (failed_at, passed_at) {
        (Some(f), Some(p)) if checks == 1 && p > f => return Shown::Passed,
        (Some(_), _) => return Shown::Failed,
        (None, Some(_)) => return Shown::Passed,
        (None, None) => {}
    }
    if PROBLEM_RE.is_match(&output) {
        return Shown::Failed;
    }
    // What is left can be the agent's own `echo`, which says nothing about the check.
    let echoed = |l: &str| {
        segments
            .iter()
            .any(|s| s.words.first().is_some_and(|w| w == "echo") && s.raw.contains(l))
    };
    let printed = output
        .lines()
        .map(str::trim)
        .any(|l| !l.is_empty() && !NOISE_RE.is_match(l) && !echoed(l));
    if !printed && filters_keep_problems(segments, at, is_test) {
        Shown::Passed
    } else {
        Shown::Nothing
    }
}

/// True when a problem would have got through the pipe, so that empty output means there was none. A test run prints
/// something whatever happens, so for tests that takes a `grep` for failures.
fn filters_keep_problems(segments: &[ShellSegment], at: usize, is_test: bool) -> bool {
    static PASSES_REMOVED_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\^?(ok|pass)").unwrap());
    if segments[at].raw.contains("/dev/null") {
        return false;
    }
    let mut looked_for_problems = false;
    for w in segments[at..].windows(2).take_while(|w| w[0].piped_into_next) {
        let filter = &w[1];
        let short_flag = |c: char| {
            filter.words[1..]
                .iter()
                .any(|a| a.starts_with('-') && !a.starts_with("--") && a.contains(c))
        };
        match filter.words.first().map(|b| bin_base(b)).as_deref() {
            Some("head" | "tail" | "cat" | "tee" | "sort" | "uniq") if !filter.raw.contains("/dev/null") => {}
            Some("grep" | "egrep" | "rg") if !short_flag('q') && !short_flag('c') && !short_flag('l') => {
                let pattern = if short_flag('v') {
                    &PASSES_REMOVED_RE
                } else {
                    &GREP_PROBLEMS_RE
                };
                if !pattern.is_match(&filter.raw) {
                    return false;
                }
                looked_for_problems = true;
            }
            _ => return false,
        }
    }
    looked_for_problems || !is_test
}

/// True for a formatter that rewrites files instead of checking them (`cargo fmt`, `bun run format`).
pub fn only_formats(segment: &ShellSegment) -> bool {
    static FORMATTER_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(cargo\s+fmt|ruff\s+format|(npm|pnpm|yarn|bun)\s+(run\s+)?format)(\s|$)").unwrap()
    });
    FORMATTER_RE.is_match(&segment.raw) && !segment.words.iter().any(|w| matches!(w.as_str(), "--check" | "--diff"))
}

/// True when a test command runs only chosen tests (`go test -run Name`, `pytest -k name`, `pytest a.py::test_b`).
pub fn chooses_tests(check: &str) -> bool {
    static CHOOSES_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(^|\s)(-run|-k|-t|-g|--grep|--filter|--testNamePattern|--test-name-pattern|--tests)([\s=]|$)|::\w")
            .unwrap()
    });
    CHOOSES_RE.is_match(check)
}
