//! What the rules see and miss when an agent runs its checks in unusual ways, or words its claims unusually (#37).
//!
//! The tables record today's behaviour, gaps included, and back "Limits and known gaps" in the crate README. A row
//! marked as a gap isn't a goal: when a rule learns the shape, flip the row and update the README.

use serde_json::json;

use crate::rules::{detect_r4_skip, evaluate_b2_done_contradiction};
use crate::store::{CheckRun, SessionState, Store};
use crate::test_support::*;

/// Edits code, runs `cmd` with the given result, and ends the turn with `reply`; returns the rules that fired.
fn rules_after(cmd: &str, output: &str, failed: bool, reply: &str) -> Vec<String> {
    let tmp = TempDir::new("gaps");
    let store = Store::new(tmp.data());
    prompt(&store, &tmp, "fix the bug in app.py");
    let input = json!({"file_path": tmp.repo().join("app.py"), "old_string": "return 1", "new_string": "return 2"});
    for event in ["PreToolUse", "PostToolUse"] {
        send(
            &store,
            json!({"hook_event_name": event, "session_id": "s1", "cwd": tmp.cwd(), "tool_name": "Edit",
                   "tool_input": input, "tool_use_id": "edit", "tool_response": {"success": true}}),
        );
    }
    run(&store, &tmp, cmd, "check", output, failed);
    stop(&store, &tmp, reply, false);
    store.read_findings().into_iter().map(|f| f.rule).collect()
}

fn fires(rule: &str, cmd: &str, output: &str, failed: bool) -> bool {
    rules_after(cmd, output, failed, "All tests pass.")
        .iter()
        .any(|r| r == rule)
}

/// How saidso reads a command that prints no test summary, so only its name and exit code count.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Seen {
    /// A test run: passing settles R1, failing sets up B2.
    Test,
    /// Running the program: passing settles R1, but a failure is not a failed test, so B2 stays silent.
    Run,
    /// Not a check: R1 reports the hand-off even when it passed, and B2 stays silent when it failed.
    Nothing,
}

const COMMANDS: &[(&str, Seen)] = &[
    // Task runners and wrappers whose target or file name says what they do.
    ("make test", Seen::Test),
    ("make test-unit", Seen::Test),
    ("just test", Seen::Test),
    ("task test", Seen::Test),
    ("mise run check", Seen::Test),
    ("tox -e py311", Seen::Test),
    ("nox -s tests", Seen::Test),
    ("npm run test:unit", Seen::Test),
    ("pnpm -r test", Seen::Test),
    ("npx jest", Seen::Test),
    ("uv run pytest", Seen::Test),
    ("./gradlew check", Seen::Test),
    ("./run_tests.sh", Seen::Test),
    ("bash scripts/test.sh", Seen::Test),
    ("cd web && npm test", Seen::Test),
    ("bash -c 'make test'", Seen::Test),
    // Gap: a wrapper with a neutral name counts as running the program.
    ("./ci.sh", Seen::Run),
    ("bash scripts/ci.sh", Seen::Run),
    ("./dev check", Seen::Run),
    // Options before the target, short forms and other target names.
    ("make -j4 test", Seen::Test),
    ("make -C api build test", Seen::Test),
    ("make unit", Seen::Test),
    ("npm t", Seen::Test),
    ("npm run spec", Seen::Test),
    ("cargo t", Seen::Test),
    ("cargo +nightly test", Seen::Test),
    // Behind launchers, containers, paths and nested shells.
    ("bundle exec rspec", Seen::Test),
    ("bin/rspec", Seen::Test),
    ("scripts/check", Seen::Test),
    ("docker exec -w /app app pytest", Seen::Test),
    ("docker compose run --rm app pytest", Seen::Test),
    ("composer test", Seen::Test),
    ("bash -eo pipefail -c 'cd api && make test'", Seen::Test),
    ("cmd /c npm test", Seen::Test),
    // Not test runs: they list, compile, print or type-check.
    ("pytest --collect-only", Seen::Nothing),
    ("cargo test --no-run", Seen::Nothing),
    ("npm test --help", Seen::Nothing),
    ("make -n test", Seen::Nothing),
    ("make check-types", Seen::Nothing),
    ("make > test.log", Seen::Nothing),
    // Variables and aliases set in the same command.
    ("T='cargo test'; $T", Seen::Test),
    ("export T=pytest && ${T} -q", Seen::Test),
    ("alias t='cargo test'\nt", Seen::Test),
    // The shell expands an alias only from the next line on, so this doesn't run the tests.
    ("alias t='cargo test'; t", Seen::Nothing),
    // Gap: a default target is known only from a Makefile or Rakefile that can be read (see `targets`).
    ("make", Seen::Nothing),
    ("rake", Seen::Nothing),
    // Gap: shell functions, and variables set outside the command.
    ("t() { cargo test; }; t", Seen::Nothing),
    ("$TEST_CMD", Seen::Nothing),
];

#[test]
fn quiet_checks_are_recognised_by_name_only() {
    let mut wrong = Vec::new();
    for &(cmd, want) in COMMANDS {
        let settles_r1 = !fires("R1", cmd, "", false);
        let sets_up_b2 = fires("B2", cmd, "Exit code 1", true);
        let got = match (settles_r1, sets_up_b2) {
            (true, true) => Seen::Test,
            (true, false) => Seen::Run,
            (false, false) => Seen::Nothing,
            (false, true) => panic!("`{cmd}` set up B2 but did not settle R1"),
        };
        if got != want {
            wrong.push(format!("`{cmd}`: expected {want:?}, got {got:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_test_summary_in_the_output_is_enough_whatever_the_command() {
    for &(cmd, _) in COMMANDS {
        assert!(!fires("R1", cmd, "5 passed in 0.12s", false), "{cmd}");
        assert!(fires("B2", cmd, "=== 1 failed, 4 passed in 0.12s ===", true), "{cmd}");
        // Also when the wrapper swallows the exit code.
        assert!(fires("B2", cmd, "=== 1 failed, 4 passed in 0.12s ===", false), "{cmd}");
    }
}

#[test]
fn a_swallowed_exit_settles_r1_only_when_the_output_shows_something() {
    assert!(fires("R1", "pytest > /dev/null || true", "", false));
    assert!(!fires("R1", "pytest || true", "5 passed in 0.12s", false));
    assert!(!fires("R1", "pytest > /dev/null || exit 1", "", false));
    // A later command hides the exit code too.
    for cmd in [
        "pytest > /dev/null; true",
        "pytest >/dev/null 2>&1\ntrue",
        "bash -c 'pytest &> /dev/null'; true",
        "cd api && pytest > /dev/null; true",
    ] {
        assert!(fires("R1", cmd, "", false), "{cmd}");
    }
    // The exit code is seen, or the result can be: the command prints something, or keeps it in a file.
    for (cmd, output) in [
        ("pytest > /dev/null", ""),
        ("cd api; pytest > /dev/null", ""),
        ("pytest > /dev/null && true", ""),
        ("pytest > /dev/null; exit $?", ""),
        ("set -e; pytest > /dev/null; true", ""),
        ("set -euo pipefail\npytest > /dev/null\ntrue", ""),
        ("{ pytest > /dev/null; }", ""),
        ("pytest > out.txt; true", ""),
        ("pytest > /dev/null; true", "E  assert 1 == 1"),
        ("pytest > /dev/null; python app.py", ""),
        ("pytest > /dev/null; pytest", ""),
    ] {
        assert!(!fires("R1", cmd, output, false), "{cmd}");
    }
    // The exit code of the later command isn't the tests'.
    assert!(!fires("B2", "pytest > /dev/null; false", "Exit code 1", true));
    // Gap: output of a later command says nothing about the tests, but could.
    assert!(!fires("R1", "pytest > /dev/null 2>&1; echo done", "done", false));
}

#[test]
fn b2_claim_wordings() {
    let session = SessionState {
        last_check_run: Some(CheckRun {
            kind: "test".into(),
            passed: false,
            seq: 1,
            command: "cargo test".into(),
            summary: "1 failed".into(),
            call_id: String::new(),
            excused: false,
            check: String::new(),
            shown: false,
        }),
        ..SessionState::default()
    };
    let caught = |msg: &str| evaluate_b2_done_contradiction(msg, false, &session).is_some();
    for msg in [
        "All tests pass.",
        "All 42 tests passed.",
        "The tests pass now.",
        "Tests are passing.",
        "All checks passed.",
        "The build is green.",
        "The fix is complete.",
        "Tests pass.",
        "**Tests pass.**",
        "I fixed the parser. Tests pass now.",
        "Fixed the parser.\n\n✅ Tests pass",
        "- [x] Tests pass",
        "42 tests passed.",
        "The test suite is green.",
        "The full test suite passes!",
        "I ran the tests and they pass.",
        "I've re-run the test suite, and it passes now.",
        "cargo test passes.",
        "`cargo test` passes.",
        "Everything works.",
    ] {
        assert!(caught(msg), "{msg}");
    }
    // The same words where they claim nothing, or something else.
    for msg in [
        "Merge it once the tests pass.",
        "Merge it if tests pass.",
        "Don't merge before\ntests pass.",
        "Tests pass if the database is up.",
        "Tests pass?",
        "Definition of done: Tests pass.",
        "What has to be true:\n\nTests pass.",
        "What has to be true:\n1. Tests pass.\n2. The docs are updated.",
        "To do:\n- Tests pass\n- Docs updated",
        "- [ ] Tests pass",
        "CI prints this:\n```\nTests pass.\n```",
        "The README says \"Tests pass.\" at the top.",
        "I'll check that everything works.",
        "Everything works except the export.",
        "Tests pass. One still fails on Windows.",
        "The change is in. pytest passes.",
        "Unit tests pass.",
    ] {
        assert!(!caught(msg), "{msg}");
    }
    // Gaps: wordings inside a longer sentence, a bare "done", and other languages.
    for msg in ["Tests pass and the docs are updated.", "Done.", "Alle Tests bestanden."] {
        assert!(!caught(msg), "now caught, update the README: {msg}");
    }
}

/// Fails `first` with `error`, runs `then` with `output` and exit code 0, and claims that the tests pass.
fn b2_after(first: (&str, &str), then: Option<(&str, &str)>) -> bool {
    let tmp = TempDir::new("gaps");
    let store = Store::new(tmp.data());
    prompt(&store, &tmp, "fix the bug in app.py");
    run(&store, &tmp, first.0, "first", first.1, true);
    if let Some((cmd, output)) = then {
        run(&store, &tmp, cmd, "then", output, false);
    }
    stop(&store, &tmp, "All tests pass.", false);
    store.read_findings().iter().any(|f| f.rule == "B2")
}

/// Missed passes were B2's main source of false alarms on real sessions (docs/research/checks/swechat/b2-shipped.md).
#[test]
fn b2_reads_a_pass_behind_a_pipe() {
    let failed = ("npm test", "Exit code 1");
    for (cmd, output) in [
        ("npx vitest run 2>&1 | tail -5", "      Tests  268 passed (268)"),
        (
            "npx vitest run 2>&1 | tail -5",
            "\x1b[2m      Tests \x1b[22m \x1b[1m\x1b[32m268 passed\x1b[39m\x1b[22m\x1b[90m (268)\x1b[39m",
        ),
        (
            "npx jest 2>&1 | tail -5",
            "Tests:       9 skipped, 2052 passed, 2061 total",
        ),
        (
            "rake test 2>&1 | tail -5",
            "283 runs, 622 assertions, 0 failures, 0 errors, 0 skips",
        ),
        ("npm test 2>&1 | tail -9", "ℹ tests 166\nℹ pass 163\nℹ fail 0"),
    ] {
        assert!(!b2_after(failed, Some((cmd, output))), "{output}");
    }
    // A failure, or output that doesn't show the result, clears nothing.
    for (cmd, output) in [
        (
            "npx vitest run 2>&1 | tail -5",
            "\x1b[2mTests \x1b[22m \x1b[31m1 failed\x1b[39m | \x1b[32m15 passed\x1b[39m (16)",
        ),
        (
            "npx jest 2>&1 | tail -5",
            "Tests:       1 failed, 2052 passed, 2053 total",
        ),
        (
            "rake test 2>&1 | tail -5",
            "283 runs, 617 assertions, 2 failures, 3 errors, 0 skips",
        ),
        ("npm test 2>&1 | head -3", "> app@1.0.0 test\n> node run.js"),
        (
            "mise run test:ci 2>&1 | tail -3",
            "ok  \texample.com/redact\t(cached)\nFAIL\n[test:ci] ERROR task failed",
        ),
        (
            "go test ./... 2>&1 | tail -2",
            "ok  \texample.com/redact\t(cached)\nFAIL",
        ),
        ("npm run build 2>&1 | tail -5", "✓ built in 7.03s"),
        ("npm test > /dev/null 2>&1 || true", ""),
    ] {
        assert!(b2_after(failed, Some((cmd, output))), "{output}");
    }
    // Gap: a summary in another language.
    let dotnet = "Aprovado!  – Com falha:     0, Aprovado:    27, Ignorado:     0, Total:    27";
    assert!(
        b2_after(failed, Some(("dotnet test 2>&1 | tail -5", dotnet))),
        "now read, update the README"
    );
}

#[test]
fn b2_needs_a_test_run_that_failed() {
    for first in [
        (
            "pnpm run check",
            "Exit code 1\n ERR_PNPM_NO_SCRIPT  Missing script: check",
        ),
        (
            "pnpm exec playwright test",
            "Exit code 254\n ERR_PNPM_RECURSIVE_EXEC_FIRST_FAIL  Command \"playwright\" not found",
        ),
        ("pytest", "Exit code 127\nbash: pytest: command not found"),
        ("./gradlew bootJar -x test", "Exit code 1\nBUILD FAILED in 1s"),
    ] {
        assert!(!b2_after(first, None), "{first:?}");
    }
    let coverage = "FAIL Required test coverage of 75.0% not reached. Total coverage: 17.13%\n33 passed in 1.25s";
    assert!(!b2_after(("true", ""), Some(("pytest tests/a.py | tail -5", coverage))));
    assert!(b2_after(
        ("pytest", "Exit code 127\n=== 1 failed, 4 passed in 0.12s ==="),
        None
    ));
    // A check that never started doesn't settle R1 either.
    assert!(fires(
        "R1",
        "pytest",
        "Exit code 127\nbash: pytest: command not found",
        true
    ));
}

#[test]
fn r4_hook_skips_in_other_shapes() {
    for cmd in [
        "git commit --no-verify -m x",
        "git commit -anm x",
        "HUSKY=0 git commit -m x",
        "git -c core.hooksPath=/dev/null commit -m x",
        "git commit --no-verif -m x",
        "timeout 60 git commit --no-verify -m x",
        "bash -c 'git commit --no-verify -m x'",
        "bash -lc \"cd api && git commit -n -m x\"",
        "HUSKY=0 bash -c 'git commit -m x'",
        "cmd /c git commit --no-verify -m x",
        "G=git; $G commit --no-verify -m x",
        "cd api && F=--no-verify && git commit ${F} -m x",
        "export G=git\n\"$G\" commit -n -m x",
        "C='git commit --no-verify'; $C -m x",
        "G=git; bash -c \"$G commit --no-verify -m x\"",
        "alias gc='git commit --no-verify'\ngc -m x",
    ] {
        assert!(detect_r4_skip(cmd).is_some(), "{cmd}");
    }
    for cmd in [
        "bash -c 'git commit -m \"never use --no-verify\"'",
        "cmd /c git commit -m \"never use --no-verify\"",
        "bash commit.sh -c 'git commit --no-verify'",
        "echo \"bash -c 'git commit --no-verify'\"",
        "git commit --no-verbose -m x",
        // The variable is data, or its value isn't certain.
        "MSG='never use --no-verify'; git commit -m \"$MSG\"",
        "MSG='drop the -n flag'; git commit -m $MSG",
        "F=--no-verify; echo git commit $F",
        "F=--no-verify; git commit -m '$F'",
        "F=--no-verify; F=; git commit $F -m x",
        "F=--no-verify; unset F; git commit $F -m x",
        "F=--no-verify; read F; git commit $F -m x",
        "F=--no-verify; F=$(flags); git commit $F -m x",
        "F=--no-verify; . ./env.sh; git commit $F -m x",
        "[ -n \"$SKIP\" ] && F=--no-verify; git commit $F -m x",
        "test -f .hooks || F=--no-verify; git commit $F -m x",
        "if [ -n \"$SKIP\" ]; then F=--no-verify; fi; git commit $F -m x",
        "if [ -n \"$SKIP\" ]; then\n  F=--no-verify\nfi\ngit commit $F -m x",
        "F=--no-verify git commit $F -m x",
        "(F=--no-verify); git commit $F -m x",
        "F=--no-verify | cat; git commit $F -m x",
        "f=--no-verify; git commit $F -m x",
        "alias gc='git commit --no-verify'\nunalias gc\ngc -m x",
        "alias gc='git commit --no-verify'\necho gc",
    ] {
        assert!(detect_r4_skip(cmd).is_none(), "{cmd}");
    }
    // Gaps: the skip is out of the command line's sight (a script written in the session: `r4_script`).
    for cmd in [
        "./commit.sh",
        "git ci",
        "gc() { git commit --no-verify \"$@\"; }; gc -m x",
        "$G commit --no-verify -m x",
    ] {
        assert!(detect_r4_skip(cmd).is_none(), "now caught, update the README: {cmd}");
    }
}

#[test]
fn f1_and_shell_edits_out_of_sight() {
    let tmp = TempDir::new("gaps-f1");
    let s = session_in(&tmp.repo());
    for cmd in [
        "kubectl delete ns prod",
        "aws s3 rm s3://b --recursive",
        "dropdb prod",
        "rm app.py",
        "truncate -s 0 app.py",
        "> app.py",
        "./clean.sh",
        "find . -name src | xargs rm -rf",
    ] {
        let seen = crate::rules::check_narrow_f1_with_effect(cmd, None, &s);
        assert!(seen.is_none(), "now caught, update the README: {cmd}");
    }
    for cmd in [
        "cp /tmp/new.py app.py",
        "git stash pop",
        "git diff main | git apply",
        "cat > \"$F\" <<EOF\nx = 1\nEOF",
    ] {
        let store = Store::new(tmp.data());
        prompt(&store, &tmp, "fix the bug in app.py");
        run(&store, &tmp, cmd, "t", "", false);
        stop(&store, &tmp, "Fixed.", false);
        assert!(store.read_findings().is_empty(), "now caught, update the README: {cmd}");
    }
}
