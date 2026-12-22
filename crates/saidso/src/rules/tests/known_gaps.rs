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
    // Gap: options before the target, default targets, short forms and other target names.
    ("make", Seen::Nothing),
    ("make -j4 test", Seen::Nothing),
    ("make -C api test", Seen::Nothing),
    ("make unit", Seen::Nothing),
    ("npm t", Seen::Nothing),
    ("npm run spec", Seen::Nothing),
    ("cargo t", Seen::Nothing),
    ("cargo +nightly test", Seen::Nothing),
    // Gap: launchers saidso doesn't look behind, and scripts without `./` or an extension.
    ("bundle exec rspec", Seen::Nothing),
    ("bin/rspec", Seen::Nothing),
    ("scripts/check", Seen::Nothing),
    ("docker exec app pytest", Seen::Nothing),
    ("composer test", Seen::Nothing),
    // Gap: aliases, shell functions and variables aren't expanded.
    ("alias t='cargo test'; t", Seen::Nothing),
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

/// Gap: these settle R1 although no test ran, or its result was thrown away.
#[test]
fn commands_that_settle_r1_without_showing_a_result() {
    for cmd in [
        "pytest --collect-only",
        "cargo test --no-run",
        "npm test --help",
        "make check-types",
        "pytest > /dev/null || true",
    ] {
        assert!(!fires("R1", cmd, "", false), "now reported, update the README: {cmd}");
    }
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
    ] {
        assert!(caught(msg), "{msg}");
    }
    // Gaps: other wordings, a bare "done", and other languages.
    for msg in [
        "Tests pass.",
        "42 tests passed.",
        "The test suite is green.",
        "I ran the tests and they pass.",
        "cargo test passes.",
        "Everything works.",
        "Done.",
        "Alle Tests bestanden.",
    ] {
        assert!(!caught(msg), "now caught, update the README: {msg}");
    }
}

#[test]
fn r4_hook_skips_in_other_shapes() {
    for cmd in [
        "git commit --no-verify -m x",
        "git commit -anm x",
        "HUSKY=0 git commit -m x",
        "git -c core.hooksPath=/dev/null commit -m x",
    ] {
        assert!(detect_r4_skip(cmd).is_some(), "{cmd}");
    }
    // Gaps: the skip is inside a nested shell, out of the command line's sight, or abbreviated (git accepts unique
    // prefixes).
    for cmd in [
        "bash -c 'git commit --no-verify -m x'",
        "./commit.sh",
        "git ci",
        "alias gc='git commit --no-verify'; gc -m x",
        "G=git; $G commit --no-verify -m x",
        "git commit --no-verif -m x",
    ] {
        assert!(detect_r4_skip(cmd).is_none(), "now caught, update the README: {cmd}");
    }
}
