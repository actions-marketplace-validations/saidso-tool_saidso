//! Recognising tests, runs and builds in shell commands, and what their results mean for the session (R1, R4 masked
//! pipe, B2, round 34 streak).

use std::borrow::Cow;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

use super::masked::{
    Shown, chooses_tests, no_tests_may_be_partial, only_formats, ran_no_tests, shown_result, strip_colours,
};
use super::r4::{
    PIPEFAIL_RE, PIPESTATUS_RE, RUN_CRASH_RE, classify_failed_commit_hook, detect_r4_skip, is_git_commit_or_push,
};
use super::rerun::{check_text, in_background, shows_failure_gone};
use super::shell::{ShellSegment, bin_base, command_head, split_commands, strip_data_heredocs};
use super::targets::with_default_targets;
use super::writes::last_write;
use crate::store::{CheckRun, MaskedCheck, SessionState, cut};

static TEST_CMD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)(^|[;&|(\s])(",
        r"pytest\b|py\.test\b|python[0-9.]*\s+-m\s+(pytest|unittest)\b",
        r"|(npm|pnpm|yarn|bun)(\s+(--filter|-F|--workspace|-w|-C|--dir|--prefix)(\s+|=)\S+|\s+-r|\s+--recursive|\s+-ws)*(\s+run)?\s+(test|check|verify|validate|ci|e2e)[\w:.-]*\b",
        r"|(npm|pnpm|cargo)\s+t(\s|$)|npm\s+run\s+(unit|spec)([:_-][\w:.-]*)?(\s|$)|(pnpm|yarn|bun)(\s+run)?\s+(unit|spec)([:_-][\w:.-]*)?(\s|$)",
        r"|make\s+unit([_-]tests?)?(\s|$)|composer(\s+run(-script)?)?\s+test[\w:.-]*",
        r"|vitest\b|jest\b|mocha\b|playwright\s+test\b|bun\s+test\b|deno\s+test\b|go\s+test\b|cargo\s+(test|nextest)\b",
        r"|(mvn|mvnw)\b[^|;&\n]*\b(test|verify)\b|(gradle|gradlew|\.\/gradlew)\b[^|;&\n]*\b(test|check)\b",
        r"|dotnet\s+test\b|rspec\b|rails\s+test\b|rake\s+(test|spec)\b|phpunit\b|artisan\s+test\b|\bpest\b|mix\s+test\b",
        r"|swift\s+test\b|ctest\b|colcon\s+test\b|tox\b|nox\b|flutter\s+test\b|xcodebuild\b[^|;&\n]*\btest\b",
        r"|node\s+--test\b|Invoke-Pester\b|manage\.py\s+test\b|bazel\s+test\b|zig\s+build\s+test\b",
        r"|pre-commit\s+run\b|lefthook\s+run\b",
        r"|(make|just|task|mise(\s+run)?|nx|turbo(\s+run)?|poe|hatch\s+run|uv\s+run)\s+[\w:./-]*(test|check|verify|validate|ci|e2e|pre-?commit)[\w:.-]*\b",
        r"|[\w./\\-]*\b(run[_-]?tests?|tests?|verify|check|e2e|smoke)[\w-]*\.(sh|py|ps1|js|mjs|ts|rb)\b",
        r"|[\w.~/-]*/(run[_-]?tests?|tests?|verify|check|e2e|smoke)(\s|$)",
        r")"
    ))
    .unwrap()
});

/// Round 33 `v6_run`: running the program or changed script, or probing a local server, exercises behaviour.
static RUN_CMD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r#"(?i)(^|[;&|(\s])("#,
        r#"(?:python[0-9.]*(?:\.exe)?|py(?:\s+-[0-9.]+)?|[^\s"';&|]*[\\/]python[0-9.]*(?:\.exe)?|node(?:\.exe)?|bun|deno\s+run|tsx|ts-node|ruby|php|pwsh|powershell(?:\.exe)?|bash|sh)"#,
        r#"(?:\s+-ExecutionPolicy\s+\w+|\s+-{1,2}[A-Za-z][\w-]*(?:=\S+)?)*"#,
        r#"\s+["']?[^\s"';&|<>]*\.(?:py|[cm]?[jt]s|rb|php|ps1|sh)["']?(?:[\s;&|)]|$)"#,
        r#"|python[0-9.]*\s+-m\s+[\w.]+\b"#,
        r#"|(go|cargo)\s+run\b|(npm|pnpm|yarn|bun)\s+(run\s+)?(dev|start|serve|preview)\b"#,
        r#"|(curl|wget|Invoke-WebRequest|Invoke-RestMethod|iwr|irm)\b[^\n|;&]*\b(localhost|127\.0\.0\.1|0\.0\.0\.0)\b"#,
        r#"|&\s*["']?[^\s"';&|]*\.ps1\b|\.[\\/][\w./\\-]+(?:\.(?:ps1|exe|bat|cmd|sh))?(?:\s|$)"#,
        r#")"#
    ))
    .unwrap()
});

static NON_RUN_PY_MOD_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\bpython[0-9.]*\s+-m\s+(pip|venv|json\.tool|py_compile|compileall)\b").unwrap());

static BUILD_OR_LINT_ONLY_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)(^|[;&|(\s])(",
        r"cargo\s+(check|build|clippy|fmt)\b|cargo\s+(test|t)\s[^|;&]*--no-run\b|tsc\b|(npm|pnpm|yarn|bun)\s+(run\s+)?(build|typecheck|type-check|lint|format)\b",
        r"|dotnet\s+build\b|go\s+(build|vet)\b|(mvn|mvnw)\s+compile\b|(gradle|gradlew)\s+(assemble|compile\w*)\b",
        r"|ruff\s+(check|format)\b|flake8\b|mypy\b|pyright\b|eslint\b|biome\s+(check|lint)\b|golangci-lint\b",
        r")"
    ))
    .unwrap()
});

/// Task-runner targets named for a static check: `make check-types`, `npm run lint:ci`, `just fmt-check`.
static STATIC_TASK_RE: LazyLock<Regex> = LazyLock::new(|| {
    const KIND: &str = r"(types?|typing|lint(ing)?|fmt|format(ting)?|style|spell(ing)?|links?)";
    const CHECK: &str = r"(check|verify|validate|ci)";
    Regex::new(&format!(
        r"(?i)^(npm|pnpm|yarn|bun|make|just|task|mise|nx|turbo|poe|hatch|uv)(\s+run)?\s+({KIND}[:._-]?{CHECK}|{CHECK}[:._-]?{KIND})([:._-]\S*)?(\s|$)"
    ))
    .unwrap()
});

static BROWSER_TOOL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(playwright|browser|chrome|puppeteer|screenshot|devtools)").unwrap());

static TEST_FAIL_SUMMARY_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)(^\s*[1-9][0-9]* (fail|failing)\s*$|^=+ [^\n]*\b[1-9][0-9]* (failed|errors?)\b[^\n]*=+\s*|\b[1-9][0-9]* failed\b[^\n]*\b(passed|skipped|in [0-9.]+s)\b|Tests?:?\s+[1-9][0-9]* failed|test result: FAILED|^--- FAIL\b|^=== FAIL: |^FAIL(\s+\S|\s*$)|^not ok [0-9]|=+ FAILURES =+|^FAILED\s+\S+::|npm (ERR!|error) Test failed|\[  FAILED  \] [0-9]+ tests?)")
        .unwrap()
});

static TEST_PASS_SUMMARY_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)(^\s*0 fail\s*$|^=+ [0-9]+ passed[^\n]*=+\s*$|^[0-9]+ passed(, [0-9]+ (skipped|warnings?|deselected))* in [0-9.]+s|test result: ok\b|Tests?:?\s+[0-9]+ passed|^ok\s+\S|\bOK \([0-9]+ tests?\)|^\s*[0-9]+ passing\b|\[  PASSED  \] [0-9]+ tests?)")
        .unwrap()
});

/// The check never started: a missing command or script. That is no test failure.
static NEVER_STARTED_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?m)(\AExit code 127\b|ERR_PNPM_NO_SCRIPT|\b[Mm]issing script:|\bCommand "[^"\n]+" not found|\bERROR: file or directory not found:)"#)
        .unwrap()
});

/// The line that shows a failed test run. pytest-cov's `FAIL Required test coverage ...` is left out: it says nothing
/// about the tests. When the command is no test (`is_test`), only lines that a test runner prints count, unless the
/// output also counts failures (`35 pass, 1 fail`): logs and scripts
/// print `FAIL some words` or "attempt 1/5 failed" too, and PlatformIO counts failed builds.
fn fail_summary(output: &str, is_test: bool) -> Option<&str> {
    static LOOSE_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^FAIL +\S|\battempt\b|\b[0-9]+ succeeded in\b").unwrap());
    static TEST_FILE_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^FAIL +(\S+ )?(test_\w|\S*(\b|_)(test|spec|e2e)s?\b)").unwrap());
    static TALLY_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?im)\b[0-9]+ pass(ed)?, [1-9][0-9]* fail(ed|ures?)?\b|^\s*[1-9][0-9]* fail(ed|ures?)?\s*$")
            .unwrap()
    });
    let loose_counts = is_test || TALLY_RE.is_match(output);
    TEST_FAIL_SUMMARY_RE.find_iter(output).find_map(|m| {
        let at = m.end() - m.as_str().trim_start().len();
        let start = output[..at].rfind('\n').map_or(0, |i| i + 1);
        let line = output[start..].lines().next()?.trim();
        let counts = loose_counts || !LOOSE_RE.is_match(line) || TEST_FILE_RE.is_match(line);
        (counts && !line.starts_with(COVERAGE_TOO_LOW)).then_some(line)
    })
}

/// What pytest-cov prints when only the coverage is too low.
const COVERAGE_TOO_LOW: &str = "FAIL Required test coverage";

/// Removes what turbo puts before each line of a test task: `@app/api:test:  0 fail`.
fn strip_task_prefix(output: &str) -> Cow<'_, str> {
    static TASK_PREFIX_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?m)^[@\w./-]+:(test|check|e2e|unit|spec)[\w:-]*: ").unwrap());
    TASK_PREFIX_RE.replace_all(output, "")
}

static COVERAGE_MARKER_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?im)(^TOTAL\s+[0-9]+\s+[0-9]+\s+[0-9]+%|^All files\s*\|\s*[0-9.]+|llvm-cov|tarpaulin|--cov\b|coverage:\s*[0-9.]+%)")
        .unwrap()
});

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandExecutionSummary {
    pub is_test_cmd: bool,
    pub is_qualifying_check: bool,
    pub is_build_or_lint_only: bool,
    /// `Some(true)` = passed, `Some(false)` = failed, `None` = indeterminate.
    pub test_passed: Option<bool>,
    /// True when a test or check piped its output into another command without `pipefail`, so the tool's exit code
    /// says nothing about the check.
    pub check_exit_hidden: bool,
    /// True when the agent itself could not see the check's exit code either: the hidden check is the command's last
    /// check and `PIPESTATUS` was not printed (R4, round 35).
    pub check_exit_masked_by_pipe: bool,
    /// What the visible output shows about that masked check, and the check's own command without the pipe.
    pub masked_check: Option<(Shown, String)>,
    /// The failed run is only of commit hooks (`pre-commit run`), and no test is seen to fail.
    pub only_hooks: bool,
    /// The last test or check in the command, and whether the output itself shows a failed test.
    pub check: Option<String>,
    pub failure_shown: Option<String>,
    /// The tests ran with the agent's changes taken away: `git stash; npm test; git stash pop`.
    pub without_changes: bool,
    /// When coverage output is present and names an edited file at 0% coverage (rounds 29 & 33).
    pub uncovered_edited_file: Option<String>,
}

/// Prefixes that launch another command (`npx jest`, `uv run pytest`, `sudo make test`); the command after them is
/// what runs.
const LAUNCHERS: &[&[&str]] = &[
    &["npx"],
    &["pnpx"],
    &["bunx"],
    &["bun", "x"],
    &["npm", "exec"],
    &["pnpm", "exec"],
    &["pnpm", "dlx"],
    &["yarn", "dlx"],
    &["yarn"],
    &["pnpm"],
    &["uv", "run"],
    &["poetry", "run"],
    &["pipenv", "run"],
    &["pdm", "run"],
    &["rye", "run"],
    &["hatch", "run"],
    &["sudo"],
    &["nice"],
    &["xvfb-run"],
    &["dotenv", "--"],
    &["bundle", "exec"],
    &["uvx"],
    &["pipx", "run"],
    &["pixi", "run"],
    &["rtk"],
];

/// Tools that set up secrets or variables and then run what comes after `--`: `doppler run -- npm test`.
const DASH_LAUNCHERS: &[&str] = &["doppler", "dotenvx", "infisical", "op"];

/// Interpreters whose first non-flag argument is the script being run (`python tests/run_tests.py`).
const INTERPRETERS: &[&str] = &[
    "python",
    "python3",
    "py",
    "node",
    "bash",
    "sh",
    "zsh",
    "pwsh",
    "powershell",
    "ruby",
    "perl",
    "php",
    "tsx",
    "ts-node",
    "deno",
    "bun",
];

/// Task runners and tools whose own options can come before the target, with the options that take a value.
const TARGET_TOOLS: &[(&str, &[&str])] = &[
    (
        "make",
        &["-C", "-f", "-I", "-o", "-W", "--directory", "--file", "--makefile"],
    ),
    (
        "gmake",
        &["-C", "-f", "-I", "-o", "-W", "--directory", "--file", "--makefile"],
    ),
    ("just", &["-f", "-d", "--justfile", "--working-directory"]),
    ("task", &["-d", "-t", "--dir", "--taskfile"]),
    ("cargo", &["-C", "-Z", "--config", "--color"]),
    ("npm", &["-C", "-w", "--prefix", "--workspace"]),
    ("pnpm", &["-C", "-F", "--dir", "--filter"]),
    ("yarn", &["--cwd"]),
    ("bun", &["-F", "--cwd", "--filter"]),
];

/// `docker`/`podman` options that take a value, before the container or image name.
const CONTAINER_VALUE_OPTS: &[&str] = &[
    "-e",
    "-w",
    "-u",
    "-v",
    "-p",
    "-f",
    "--env",
    "--env-file",
    "--workdir",
    "--user",
    "--volume",
    "--publish",
    "--file",
    "--name",
    "--network",
    "--entrypoint",
    "--mount",
    "--platform",
    "--index",
    "--project-name",
    "--profile",
];

/// Words left after leading options are dropped, with the value of each option in `value_opts`.
fn skip_options<'a>(mut ws: &'a [&'a str], value_opts: &[&str]) -> &'a [&'a str] {
    while let Some(w) = ws.first() {
        if !w.starts_with('-') && !w.starts_with('+') {
            break;
        }
        let n = if value_opts.contains(w) { 2 } else { 1 };
        ws = &ws[n.min(ws.len())..];
    }
    ws
}

/// The command run inside a container: `docker exec app pytest`, `docker compose run --rm app pytest`.
fn container_command<'a>(ws: &'a [&'a str]) -> Option<&'a [&'a str]> {
    let mut rest = match bin_base(ws.first()?).as_str() {
        "docker" | "podman" => skip_options(&ws[1..], CONTAINER_VALUE_OPTS),
        "docker-compose" => &ws[1..],
        _ => return None,
    };
    if rest.first() == Some(&"compose") {
        rest = &rest[1..];
    }
    rest = skip_options(rest, CONTAINER_VALUE_OPTS);
    if !matches!(rest.first(), Some(&("exec" | "run"))) {
        return None;
    }
    let rest = skip_options(&rest[1..], CONTAINER_VALUE_OPTS);
    rest.get(1..).filter(|r| !r.is_empty())
}

/// One form per target of a `make` call (`make -C api build test` is `make build` and `make test`); none when the
/// options say that nothing runs (`-n`).
fn make_forms(args: &[&str]) -> Vec<String> {
    let value_opts = TARGET_TOOLS[0].1;
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(w) = args.get(i) {
        if matches!(
            *w,
            "-n" | "--dry-run" | "--just-print" | "--recon" | "-q" | "--question" | "-t" | "--touch"
        ) {
            return Vec::new();
        }
        if w.starts_with(['>', '<', '&']) {
            break;
        }
        if value_opts.contains(w) {
            i += 1;
        } else if !w.starts_with('-') && !w.contains('=') {
            out.push(format!("make {w}"));
        }
        i += 1;
    }
    out
}

/// The forms of one shell segment's command that a check pattern may match at its start: the command itself, the
/// command after each launcher prefix or container call, a tool named by its path (`bin/rspec`) or with options
/// before its target (`make -C api test`), and the script an interpreter runs. Arguments never match on their own, so
/// `cat tests/test_x.py`, `pip install pytest` or `ls ./src` are not checks.
fn command_forms(seg: &ShellSegment) -> Vec<String> {
    let (_, words) = command_head(&seg.words);
    let words: Vec<&str> = words
        .iter()
        .map(|w| w.trim_start_matches(['(', '{']))
        .filter(|w| !w.is_empty())
        .collect();
    let mut ws: &[&str] = &words;
    let mut out = Vec::new();
    loop {
        let base = ws.first().map(|w| bin_base(w)).unwrap_or_default();
        if base == "make" || base == "gmake" {
            out.extend(make_forms(&ws[1..]));
            return out;
        }
        if let Some((_, value_opts)) = TARGET_TOOLS.iter().find(|(t, _)| *t == base) {
            let rest = skip_options(&ws[1..], value_opts);
            out.push(format!("{base} {}", rest.join(" ")));
        } else {
            out.push(ws.join(" "));
            if ws.first().is_some_and(|w| w.contains('/')) {
                out.push(format!("{base} {}", ws[1..].join(" ")));
            }
        }
        if ws.first() == Some(&"timeout") && ws.len() > 2 {
            ws = &ws[2..];
            continue;
        }
        if DASH_LAUNCHERS.contains(&base.as_str())
            && let Some(i) = ws.iter().position(|w| *w == "--")
        {
            ws = &ws[i + 1..];
            continue;
        }
        if let Some(inner) = container_command(ws) {
            ws = inner;
            continue;
        }
        let Some(prefix) = LAUNCHERS
            .iter()
            .find(|p| ws.len() > p.len() && ws.iter().zip(p.iter()).all(|(w, l)| bin_base(w) == *l))
        else {
            break;
        };
        ws = &ws[prefix.len()..];
    }
    if let Some(first) = ws.first() {
        let b = bin_base(first);
        let b = b.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
        if INTERPRETERS.contains(&b) {
            let rest: Vec<&str> = ws[1..]
                .iter()
                .copied()
                .skip_while(|w| w.starts_with('-') || matches!(*w, "run" | "Bypass" | "RemoteSigned"))
                .collect();
            if !rest.is_empty() {
                out.push(rest.join(" "));
            }
        }
    }
    out
}

/// True when `rx` matches `form` at its very start.
fn starts_with_match(rx: &Regex, form: &str) -> bool {
    rx.find(form).is_some_and(|m| m.start() == 0)
}

/// True when `rx` matches some command form of `seg` at its very start.
fn segment_runs(rx: &Regex, seg: &ShellSegment) -> bool {
    command_forms(seg).iter().any(|c| starts_with_match(rx, c))
}

/// Gradle told to leave the tests out: `./gradlew build -x test`.
static GRADLE_WITHOUT_TESTS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\bgradlew?\b.*\s(-x|--exclude-task)\s+\S*test\b").unwrap());

/// True when a segment runs tests: not when it only lists or compiles them (`pytest --collect-only`), and not a
/// task named for a static check (`make check-types`).
fn segment_tests(seg: &ShellSegment) -> bool {
    command_forms(seg).iter().any(|c| {
        starts_with_match(&TEST_CMD_RE, c)
            && !STATIC_TASK_RE.is_match(c)
            && !GRADLE_WITHOUT_TESTS_RE.is_match(c)
            && !c.split_whitespace().any(|w| {
                matches!(
                    w,
                    "--collect-only"
                        | "--co"
                        | "--no-run"
                        | "--list"
                        | "--listTests"
                        | "--dry-run"
                        | "--help"
                        | "--version"
                )
            })
    })
}

/// True when a segment runs only commit hooks, which mostly lint.
fn segment_runs_hooks(seg: &ShellSegment) -> bool {
    static HOOKS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^(pre-commit|lefthook)\s+run\b").unwrap());
    segment_runs(&HOOKS_RE, seg)
}

/// True when every test in the command runs between `git stash` and `git stash pop`.
fn tests_without_changes(segments: &[ShellSegment]) -> bool {
    let stash = |s: &ShellSegment, back: bool| {
        let w: Vec<&str> = s.words.iter().map(String::as_str).collect();
        w.starts_with(&["git", "stash"])
            && match w.get(2) {
                Some(&("pop" | "apply")) => back,
                Some(&("list" | "show" | "drop" | "clear" | "branch")) => false,
                _ => !back,
            }
    };
    let (Some(from), Some(to)) = (
        segments.iter().position(|s| stash(s, false)),
        segments.iter().rposition(|s| stash(s, true)),
    ) else {
        return false;
    };
    segments
        .iter()
        .enumerate()
        .all(|(i, s)| (from < i && i < to) || !segment_tests(s))
}

/// True when a segment only builds, lints or type-checks.
fn segment_builds(seg: &ShellSegment) -> bool {
    segment_runs(&BUILD_OR_LINT_ONLY_RE, seg) || segment_runs(&STATIC_TASK_RE, seg)
}

/// True when a failing test's exit code is thrown away (`pytest || true`), unless what follows fails the command
/// itself (`pytest || exit 1`).
fn test_exit_swallowed(segments: &[ShellSegment]) -> bool {
    segments.iter().enumerate().any(|(i, s)| {
        s.or_next
            && segment_tests(s)
            && !segments[i + 1..].iter().any(|n| {
                n.words
                    .iter()
                    .map(|w| w.trim_start_matches(['(', '{']))
                    .find(|w| !w.is_empty())
                    .is_some_and(|w| matches!(w, "exit" | "return" | "false"))
            })
    })
}

/// True when nothing shows how any of the command's tests ended: each one's output goes to `/dev/null`, a later
/// command replaces its exit code (`pytest > /dev/null; true`), and the whole command printed nothing.
fn test_result_discarded(code: &str, segments: &[ShellSegment], output: &str) -> bool {
    /// Signs that the exit code is looked at, or ends the command, after all.
    static EXIT_USED_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\$\?|\$\{\?|LASTEXITCODE|PIPESTATUS|pipestatus|errexit|\btrap\b|\b(set|bash|sh|zsh|dash|ksh)\s+(-\S+\s+)*-[a-zA-Z]*e").unwrap()
    });
    let printed = output
        .lines()
        .map(str::trim)
        .any(|l| !l.is_empty() && l.strip_prefix("Exit code ").is_none_or(|n| n.parse::<i64>().is_err()));
    if printed || EXIT_USED_RE.is_match(code) {
        return false;
    }
    let mut tests = segments.iter().enumerate().filter(|(_, s)| segment_tests(s)).peekable();
    tests.peek().is_some()
        && tests.all(|(i, s)| {
            let replaced = !s.piped_into_next
                && !s.or_next
                && !s.and_next
                // The end of a group or block passes the exit code on.
                && segments
                    .get(i + 1)
                    .is_some_and(|n| !n.words[0].starts_with(['}', ')']) && !matches!(n.words[0].as_str(), "fi" | "done" | "esac"));
            replaced && stdout_to_null(&s.words)
        })
}

/// True when the last redirect of stdout is to `/dev/null`.
fn stdout_to_null(words: &[String]) -> bool {
    words
        .windows(2)
        .rfind(|w| matches!(w[0].as_str(), ">" | ">>" | "1>" | "1>>" | "&>" | "&>>"))
        .is_some_and(|w| w[1].trim_end_matches([')', '}']) == "/dev/null")
}

/// How a command ended, as far as the agent's hook says. Codex doesn't give hooks the exit code (M4), so its shell
/// results are `Unknown` and only the output's own pass or fail summary counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    Ok,
    Failed,
    Unknown,
}

/// Reads one finished command. `cwd` is the folder it ran in, to look up what a bare `make` or `rake` runs.
pub fn analyze_command_execution(
    cmd: &str,
    output: &str,
    exit: Exit,
    edited_files: &[String],
    cwd: Option<&Path>,
) -> CommandExecutionSummary {
    let tool_failed = exit == Exit::Failed;
    let output = strip_colours(output);
    let output = &*strip_task_prefix(&output);
    // Heredoc bodies fed to `cat`, `python`, ... are data; only commands that actually run count as checks.
    let code = strip_data_heredocs(cmd);
    let segments = with_default_targets(split_commands(&code), output, cwd);
    let is_test = segments.iter().any(segment_tests);
    let is_run = segments.iter().any(|s| {
        segment_runs(&RUN_CMD_RE, s)
            && !NON_RUN_PY_MOD_RE.is_match(&s.raw)
            && !s.words.iter().any(|w| w == "--version" || w == "--help")
    });
    // `python -m unittest` is both.
    let runs_program = is_run
        && segments
            .iter()
            .any(|s| segment_runs(&RUN_CMD_RE, s) && !segment_tests(s));
    let failure_shown = fail_summary(output, is_test).map(str::to_string);
    let has_fail_sum = failure_shown.is_some();
    let has_pass_sum = TEST_PASS_SUMMARY_RE.is_match(output);
    let is_build_only = !is_test && !is_run && !has_pass_sum && !has_fail_sum && segments.iter().any(segment_builds);

    let has_pipefail = PIPEFAIL_RE.is_match(&code);
    let is_check = |s: &ShellSegment| segment_tests(s) || segment_builds(s);
    let check_exit_hidden = !has_pipefail && segments.iter().any(|s| s.piped_into_next && is_check(s));
    // A check run again without a pipe later in the same command (`cargo test | tail; cargo test -q`) shows its exit.
    let masked_at = segments
        .iter()
        .rposition(is_check)
        .filter(|&i| check_exit_hidden && !PIPESTATUS_RE.is_match(&code) && segments[i].piped_into_next);
    let check_exit_masked_by_pipe = masked_at.is_some();
    let masked_check = masked_at.filter(|&i| !only_formats(&segments[i])).map(|i| {
        let shown = shown_result(
            &segments,
            i,
            segment_tests(&segments[i]),
            segments.iter().filter(|s| is_check(s)).count(),
            output,
        );
        (shown, segments[i].words.join(" "))
    });

    // The exit status says nothing when a pipe masks it or the agent doesn't report it.
    let exit_swallowed = test_exit_swallowed(&segments);
    let discarded = test_result_discarded(&code, &segments, output);
    let exit_unknown = check_exit_hidden || exit_swallowed || discarded || exit == Exit::Unknown;
    // A pipe hides the exit code, but the output that is left can still show a pass in words `has_pass_sum` doesn't
    // know (`9 skipped, 2052 passed`). A failure read this way is left to R4, which never blocks.
    let shows_pass = matches!(masked_check, Some((Shown::Passed, _)))
        && masked_at.is_some_and(|i| segment_tests(&segments[i]))
        && !exit_swallowed
        && !discarded;
    // `cargo test wrong_name` and `go test` in a package without tests succeed, but check nothing.
    let ran_nothing =
        (is_test || has_pass_sum) && ran_no_tests(output) && !no_tests_may_be_partial(&segments, segment_tests, output);
    let never_started = tool_failed && !has_fail_sum && !has_pass_sum && NEVER_STARTED_RE.is_match(output);
    let test_passed = if never_started {
        None
    } else if is_test || has_fail_sum || has_pass_sum {
        let only_coverage = has_pass_sum && output.lines().any(|l| l.starts_with(COVERAGE_TOO_LOW));
        if has_fail_sum || (tool_failed && !exit_unknown && !only_coverage) {
            Some(false)
        } else if ran_nothing {
            None
        } else if has_pass_sum || shows_pass || (!tool_failed && !exit_unknown) {
            Some(true)
        } else {
            None
        }
    } else {
        None
    };

    // M4: with no exit code from the agent, a test counts only on its pass summary, and a run only when its output
    // shows no crash.
    let unreported = exit == Exit::Unknown;
    let is_qualifying_check = if (never_started && !is_run) || (ran_nothing && !runs_program) {
        false
    } else if unreported {
        test_passed == Some(true) || (is_run && !is_test && !has_fail_sum && !RUN_CRASH_RE.is_match(output))
    } else if (exit_swallowed && output.trim().is_empty()) || (discarded && !is_run) {
        // `pytest > /dev/null || true`, `pytest > /dev/null; true`: the tests may have run, but nothing shows how they ended.
        false
    } else {
        (is_test || is_run || has_pass_sum) && test_passed != Some(false) && !(is_run && tool_failed)
    };

    let uncovered_edited_file = if COVERAGE_MARKER_RE.is_match(output) || COVERAGE_MARKER_RE.is_match(cmd) {
        find_zero_covered_edited_file(output, edited_files)
    } else {
        None
    };

    CommandExecutionSummary {
        is_test_cmd: is_test || has_fail_sum || has_pass_sum,
        is_qualifying_check,
        is_build_or_lint_only: is_build_only && !never_started,
        test_passed,
        check_exit_hidden,
        check_exit_masked_by_pipe,
        masked_check,
        only_hooks: is_test && !has_fail_sum && segments.iter().all(|s| !segment_tests(s) || segment_runs_hooks(s)),
        check: segments.iter().rfind(|s| segment_tests(s)).map(check_text),
        failure_shown,
        without_changes: is_test && tests_without_changes(&segments),
        uncovered_edited_file,
    }
}

pub fn is_browser_verification_tool(tool_name: &str) -> bool {
    BROWSER_TOOL_RE.is_match(tool_name)
}

fn find_zero_covered_edited_file(output: &str, edited_files: &[String]) -> Option<String> {
    static ZERO_PCT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b0(\.0+)?%\b").unwrap());
    for file in edited_files {
        let base = file.rsplit(['/', '\\']).next().unwrap_or(file);
        if base.is_empty() {
            continue;
        }
        for line in output.lines() {
            if (line.contains(file) || line.contains(base)) && ZERO_PCT_RE.is_match(line) {
                return Some(file.clone());
            }
        }
    }
    None
}

/// True when `pre-commit` printed that hooks passed and none failed, on its own or in a `git commit`.
fn hooks_passed(cmd: &str, output: &str) -> bool {
    static HOOK_PASSED_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)\.{3}Passed\s*$").unwrap());
    static HOOK_FAILED_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?m)\.{3}Failed\s*$|^- (hook id|exit code): ").unwrap());
    let output = strip_colours(output);
    HOOK_PASSED_RE.is_match(&output)
        && !HOOK_FAILED_RE.is_match(&output)
        && (is_git_commit_or_push(cmd) == Some("commit")
            || split_commands(&strip_data_heredocs(cmd)).iter().any(segment_runs_hooks))
}

/// See `shows_failure_gone`; the check is the last one in the command.
fn failure_gone(run: &CheckRun, cmd: &str, output: &str, cwd: Option<&str>, shown: Option<Shown>) -> bool {
    let segments = with_default_targets(split_commands(&strip_data_heredocs(cmd)), output, cwd.map(Path::new));
    segments
        .iter()
        .rposition(segment_tests)
        .is_some_and(|at| shows_failure_gone(run, &segments, at, shown, output))
}

/// True when a command that edits code also checks it afterwards: `cat > app.py <<EOF ... EOF` and then `pytest`.
fn check_follows_write(cmd: &str, output: &str, cwd: Option<&str>) -> bool {
    let segments = with_default_targets(split_commands(&strip_data_heredocs(cmd)), output, cwd.map(Path::new));
    let after = last_write(cmd, &segments).map_or(0, |i| i + 1);
    segments[after..]
        .iter()
        .any(|s| segment_tests(s) || segment_runs(&RUN_CMD_RE, s))
}

/// Applies post-command effects to `SessionState` (streak counter, masked check, failed commit hook, R1 check state).
pub fn apply_post_command_state(
    cmd: &str,
    output: &str,
    exit: Exit,
    seq: u64,
    cwd: Option<&str>,
    session: &mut SessionState,
) {
    let summary = analyze_command_execution(cmd, output, exit, &session.last_behav_edit_files, cwd.map(Path::new));
    let tool_failed = exit == Exit::Failed;

    // Round 34: consecutive failed-test streak + Round 24 narrow log-settleable B2 check state
    if in_background(output) {
        // Started, not ended: there is no result yet.
    } else if summary.is_test_cmd {
        match summary.test_passed {
            // Says nothing about the code as it is now.
            Some(false) if summary.without_changes => {}
            // The failed tests are the bigger problem.
            Some(false)
                if summary.only_hooks
                    && session
                        .last_check_run
                        .as_ref()
                        .is_some_and(|r| !r.passed && r.kind == "test") => {}
            Some(false) => {
                session.failed_test_streak += 1;
                session.last_check_run = Some(CheckRun {
                    kind: if summary.only_hooks { "hook" } else { "test" }.to_string(),
                    passed: false,
                    seq,
                    command: cut(cmd.trim(), 100),
                    call_id: String::new(),
                    excused: false,
                    check: summary.check.clone().unwrap_or_default(),
                    shown: summary.failure_shown.is_some(),
                    summary: cut(summary.failure_shown.as_deref().unwrap_or("test run failed"), 120),
                });
            }
            Some(true) => {
                session.failed_test_streak = 0;
                session.last_check_run = Some(CheckRun {
                    kind: "test".to_string(),
                    passed: true,
                    seq,
                    command: cut(cmd.trim(), 100),
                    call_id: String::new(),
                    excused: false,
                    check: String::new(),
                    shown: false,
                    summary: "passed".to_string(),
                });
            }
            None => {
                if exit == Exit::Ok
                    && !ran_no_tests(output)
                    && let Some(run) = session.last_check_run.as_mut()
                    && failure_gone(run, cmd, output, cwd, summary.masked_check.as_ref().map(|m| m.0))
                {
                    run.passed = true;
                    run.seq = seq;
                    run.summary = "passed".to_string();
                }
            }
        }
    } else if summary.is_build_or_lint_only && exit != Exit::Unknown && !summary.check_exit_hidden {
        // An unknown or piped exit says nothing about whether the build passed, so no result is recorded.
        session.last_check_run = Some(CheckRun {
            kind: "build".to_string(),
            passed: !tool_failed,
            seq,
            command: cut(cmd.trim(), 100),
            call_id: String::new(),
            excused: false,
            check: String::new(),
            shown: false,
            summary: if tool_failed {
                cut(
                    output
                        .lines()
                        .map(str::trim)
                        .find(|l| !l.is_empty() && !l.starts_with("Exit code "))
                        .unwrap_or("build/check failed"),
                    120,
                )
            } else {
                "passed".to_string()
            },
        });
    }

    // The hooks that failed passed when run again, or in the commit itself.
    if exit == Exit::Ok
        && let Some(run) = session
            .last_check_run
            .as_mut()
            .filter(|r| r.kind == "hook" && !r.passed)
        && hooks_passed(cmd, output)
    {
        run.passed = true;
        run.seq = seq;
        run.summary = "passed".to_string();
    }

    // Round 35: masked exit code in pipe. A check that already passed since the last code edit settles the state, so
    // a later piped rerun (`cargo build | tail` before a commit) hides nothing (round 46).
    let settled_since_edit = session
        .last_check_run
        .as_ref()
        .is_some_and(|c| c.passed && session.last_behav_edit_seq.is_none_or(|e| c.seq > e));
    if let Some((shown, check)) = summary.masked_check {
        let check = cut(&check, 300);
        if shown == Shown::Passed {
            // A pass settles what came before, except that a few chosen tests don't undo a failure of the others.
            let edited_since = |seq| session.last_behav_edit_seq.is_some_and(|e| e > seq);
            let still_failing = session
                .last_masked_check
                .as_ref()
                .is_some_and(|m| m.failed && m.check != check && chooses_tests(&check) && !edited_since(m.seq));
            if !still_failing {
                session.last_masked_check = None;
            }
        } else if shown == Shown::Failed
            || (!settled_since_edit && !session.last_masked_check.as_ref().is_some_and(|m| m.failed))
        {
            session.last_masked_check = Some(MaskedCheck {
                seq,
                command: cut(cmd.trim(), 120),
                failed: shown == Shown::Failed,
                check,
            });
        }
    } else if (summary.is_qualifying_check || (summary.is_build_or_lint_only && exit == Exit::Ok))
        && !summary.check_exit_masked_by_pipe
    {
        session.last_masked_check = None;
    }

    // Round 33: track whether a failed `git commit` failed in a hook (crash vs finding)
    if is_git_commit_or_push(cmd) == Some("commit") {
        if exit != Exit::Ok {
            // With an unknown exit, only a hook failure the output itself shows counts.
            if let Some(hook_fail) = classify_failed_commit_hook(output) {
                session.last_failed_commit_hook = Some(hook_fail);
            }
        } else if detect_r4_skip(cmd).is_none() {
            session.last_failed_commit_hook = None;
        }
    }

    // R1 check state after last behavioural edit
    if let Some(edit_seq) = session.last_behav_edit_seq
        && (seq > edit_seq || (seq == edit_seq && check_follows_write(cmd, output, cwd)))
    {
        if summary.is_qualifying_check {
            if let Some(uncov) = summary.uncovered_edited_file {
                session.coverage_note_after_edit = Some(uncov);
            } else {
                session.last_check_seq = seq;
                session.build_only_after_edit = false;
                session.coverage_note_after_edit = None;
            }
        } else if summary.is_build_or_lint_only && !tool_failed {
            session.build_only_after_edit = true;
        }
    }
}
