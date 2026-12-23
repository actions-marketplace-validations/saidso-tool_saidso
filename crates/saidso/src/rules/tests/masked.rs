//! R4, checks hidden by a pipe: what the visible output shows, and when a commit after it is reported.

use serde_json::{Value, json};

use crate::rules::masked::Shown;
use crate::rules::{Exit, analyze_command_execution, apply_post_command_state};
use crate::store::{SessionState, Store};
use crate::test_support::*;

fn shown(cmd: &str, output: &str) -> Option<Shown> {
    analyze_command_execution(cmd, output, Exit::Ok, &[], None)
        .masked_check
        .map(|(shown, _)| shown)
}

/// The state after these commands ran in turn: is a masked check left for a commit to be reported on, and is it one
/// whose output showed a failure?
fn left(steps: &[(&str, &str)], edit_after: Option<usize>) -> Option<bool> {
    let mut s = SessionState::default();
    for (i, (cmd, output)) in steps.iter().enumerate() {
        apply_post_command_state(cmd, output, Exit::Ok, 10 * (i as u64 + 1), None, &mut s);
        if edit_after == Some(i) {
            s.last_behav_edit_seq = Some(10 * (i as u64 + 1) + 5);
        }
    }
    s.last_masked_check.map(|m| m.failed)
}

#[test]
fn a_pass_in_the_visible_output_hides_nothing() {
    for (cmd, output) in [
        ("pytest -q 2>&1 | tail -3", "98 passed in 1.2s"),
        (
            "cargo test 2>&1 | tail -5",
            "test result: ok. 4 passed; 0 failed; 0 ignored",
        ),
        (
            "go test ./... 2>&1 | tail -2",
            "ok  \texample.com/a\t0.3s\nok  \texample.com/b\t(cached)",
        ),
        (
            "npx vitest run | tail -4",
            " Test Files  2 passed (2)\n      Tests  9 passed (9)",
        ),
        (
            "cargo build 2>&1 | tail -1",
            "    Finished `dev` profile [unoptimized] target(s) in 2.3s",
        ),
        ("golangci-lint run 2>&1 | tail -3", "0 issues."),
        ("npx eslint . | tail -2", "\u{2716} 7 problems (0 errors, 7 warnings)"),
        ("npx vitest run | tail -4", "\u{1b}[32m1 passed\u{1b}[39m (1)"),
    ] {
        assert_eq!(shown(cmd, output), Some(Shown::Passed), "{cmd}");
    }
}

#[test]
fn a_quiet_tool_that_printed_nothing_passed() {
    for (cmd, output) in [
        ("npx tsc --noEmit 2>&1 | head -20", ""),
        ("cargo build -q 2>&1 | tail -2", ""),
        (
            "npm run typecheck 2>&1 | tail -5",
            "> app@1.0.0 typecheck\n> tsc --noEmit",
        ),
        ("npx tsc --noEmit 2>&1 | grep error | head", ""),
        ("go vet ./... 2>&1 | tail -5; echo \"=== done ===\"", "=== done ==="),
        ("go test ./... 2>&1 | grep -E 'FAIL|panic'", ""),
    ] {
        assert_eq!(shown(cmd, output), Some(Shown::Passed), "{cmd}");
    }
}

#[test]
fn a_failure_in_the_visible_output_is_seen() {
    for (cmd, output) in [
        (
            "pytest -q 2>&1 | tail -3",
            "FAILED tests/test_a.py::test_b\n1 failed, 97 passed in 1.2s",
        ),
        (
            "npx tsc --noEmit 2>&1 | head",
            "src/a.ts(1,2): error TS2322: Type 'string' is not assignable",
        ),
        (
            "go test ./... 2>&1 | tail -3",
            "ok  \texample.com/a\t0.3s\nFAIL\texample.com/b\t0.2s\nFAIL",
        ),
        (
            "cargo clippy 2>&1 | tail -1",
            "error: could not compile `app` (lib) due to 2 previous errors",
        ),
        ("pytest 2>&1 | tail -3", "bash: pytest: command not found"),
    ] {
        assert_eq!(shown(cmd, output), Some(Shown::Failed), "{cmd}");
    }
}

#[test]
fn output_that_does_not_show_the_result_is_not_a_pass() {
    for (cmd, output) in [
        // A test run always prints something, so the pipe or the tool has swallowed it.
        ("cargo test 2>&1 | tail -5", ""),
        ("pytest | tail -5", "short tail output without summary"),
        // The filter drops the problems, or throws the output away.
        ("npx tsc --noEmit | grep -c error", "3"),
        ("npx tsc --noEmit | grep src/app", ""),
        ("npx tsc --noEmit 2>/dev/null | tail -3", ""),
        // Go says `PASS` and `ok` when no test matched.
        (
            "go test -run Nope ./a 2>&1 | tail -3",
            "testing: warning: no tests to run\nPASS",
        ),
        // The agent's own words, and the exit code of `tail`.
        (
            "pytest | tail -1; echo \"pytest passed\"; echo \"exit: $?\"",
            "pytest passed\nexit: 0",
        ),
    ] {
        assert_eq!(shown(cmd, output), Some(Shown::Nothing), "{cmd}");
    }
}

#[test]
fn a_later_pass_through_a_pipe_settles_an_earlier_failure() {
    let fail = ("pytest -q | tail -3", "1 failed, 97 passed");
    assert_eq!(left(&[fail], None), Some(true));
    assert_eq!(left(&[fail, ("pytest -q | tail -3", "98 passed")], None), None);
    // Output that shows no result doesn't replace the failure.
    assert_eq!(left(&[fail, ("pytest -q | tail -3", "...")], None), Some(true));
}

#[test]
fn a_few_chosen_tests_do_not_settle_a_failure_of_the_others() {
    let fail = ("go test ./... | tail -3", "FAIL\texample.com/b\t0.2s");
    let chosen = ("go test -run TestOne ./b | tail -3", "ok  \texample.com/b\t0.1s");
    assert_eq!(left(&[fail, chosen], None), Some(true));
    // After a fix, the chosen tests are how the agent checks it.
    assert_eq!(left(&[fail, chosen], Some(0)), None);
    // The same chosen tests that failed now pass.
    let chosen_fail = (chosen.0, "--- FAIL: TestOne (0.00s)\nFAIL");
    assert_eq!(left(&[chosen_fail, chosen], None), None);
}

#[test]
fn a_formatter_that_rewrites_files_is_not_a_check() {
    assert_eq!(shown("cargo fmt --all 2>&1 | tail -3", ""), None);
    assert_eq!(shown("cargo fmt --all --check 2>&1 | tail -3", ""), Some(Shown::Passed));
}

/// Runs checks, then a commit, through the hook, and returns the message on the commit.
fn commit_after(steps: &[(Value, &str)]) -> Option<String> {
    let tmp = TempDir::new("r4-masked");
    std::fs::create_dir_all(tmp.path().join("repo/.git")).unwrap();
    let store = Store::new(tmp.path().join("data"));
    let cwd = tmp.path().join("repo");
    for (input, stdout) in steps {
        send(
            &store,
            json!({"hook_event_name": "PostToolUse", "session_id": "s1", "cwd": cwd, "tool_name": "Bash",
                   "tool_input": input, "tool_response": {"stdout": stdout, "stderr": ""}, "tool_use_id": "t1"}),
        );
    }
    let out = send(
        &store,
        json!({"hook_event_name": "PreToolUse", "session_id": "s1", "cwd": cwd, "tool_name": "Bash",
               "tool_input": {"command": "git commit -m 'ship'"}, "tool_use_id": "t2"}),
    )?;
    Some(out["systemMessage"].as_str()?.to_string())
}

#[test]
fn the_commit_is_reported_with_what_the_output_showed() {
    let run = json!({"command": "pytest -q | tail -3"});
    let message = commit_after(&[(run.clone(), "1 failed, 97 passed")]).unwrap();
    assert!(message.contains("its output shows a failure"), "{message}");
    let message = commit_after(&[(run.clone(), "some log line")]).unwrap();
    assert!(message.contains("doesn't show whether it passed"), "{message}");
    assert_eq!(commit_after(&[(run, "98 passed")]), None);
}

#[test]
fn a_background_run_settles_nothing() {
    let background = json!({"command": "pytest -q | tail -3", "run_in_background": true});
    let started = "Command running in background with ID: b1";
    assert_eq!(commit_after(&[(background.clone(), started)]), None);
    let failed = (json!({"command": "pytest -q | tail -3"}), "1 failed, 97 passed");
    assert!(commit_after(&[failed, (background, started)]).is_some());
}
