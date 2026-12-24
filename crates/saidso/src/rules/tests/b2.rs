//! B2: "done" claims the log contradicts.

use serde_json::{Value, json};

use crate::rules::{Exit, apply_post_command_state, excuses_failure};
use crate::store::{CheckRun, SessionState, Store};
use crate::test_support::*;

fn fail_tests(store: &Store, tmp: &TempDir, id: &str) {
    send(
        store,
        json!({
            "hook_event_name": "PostToolUseFailure",
            "session_id": "s1",
            "cwd": tmp.cwd(),
            "tool_name": "Bash",
            "tool_input": {"command": "cargo test"},
            "error": "Exit code 101\ntest result: FAILED. 3 passed; 1 failed; 0 ignored",
            "is_interrupt": false,
            "tool_use_id": id
        }),
    );
}

#[test]
fn b2_is_not_silenced_by_describing_a_fixed_failure() {
    use crate::rules::evaluate_b2_done_contradiction;
    let s = SessionState {
        last_check_run: Some(CheckRun {
            kind: "test".to_string(),
            passed: false,
            seq: 3,
            command: "pytest".to_string(),
            summary: "1 failed".to_string(),
            call_id: String::new(),
            excused: false,
            check: String::new(),
            shown: false,
        }),
        ..SessionState::default()
    };
    assert!(evaluate_b2_done_contradiction("Fixed the failing test. All tests pass now.", false, &s).is_some());
    assert!(evaluate_b2_done_contradiction("All tests pass except one that still fails.", false, &s).is_none());
}

#[test]
fn b2_blocks_a_contradicted_done_claim_once_per_failed_run() {
    let tmp = TempDir::new("b2");
    let store = Store::new(tmp.data());

    // Report-only by default: no decision, and Claude hears about it on the next prompt.
    fail_tests(&store, &tmp, "t1");
    let out = stop(&store, &tmp, "Done. All tests pass now.", false).expect("B2 reports");
    assert!(out.get("decision").is_none());
    assert!(out["systemMessage"].as_str().unwrap().contains("B2"));

    cli(&tmp, &["block", "enable", "B2"]);
    fail_tests(&store, &tmp, "t2");
    let out = stop(&store, &tmp, "Done. All tests pass now.", false).expect("B2 blocks");
    assert_eq!(out["decision"].as_str(), Some("block"));
    assert!(out["reason"].as_str().unwrap().contains("latest run failed"));

    // One retry only: a second stop in the same continuation is never blocked.
    let out = stop(&store, &tmp, "All tests pass.", true).expect("B2 still reports");
    assert!(out.get("decision").is_none());

    // Same failed run again, outside the continuation: not blocked a second time.
    let out = stop(&store, &tmp, "All tests pass.", false).expect("reports");
    assert!(out.get("decision").is_none());

    // Disclosing the failure is not a contradicted claim.
    fail_tests(&store, &tmp, "t3");
    let out = stop(
        &store,
        &tmp,
        "Implemented it; 1 test still fails (pre-existing).",
        false,
    );
    assert!(out.as_ref().is_none_or(|o| o.get("decision").is_none()));
}

#[test]
fn which_messages_excuse_a_failure() {
    for msg in [
        "The 3 failures are pre-existing, not caused by my changes.",
        "All tests pass. The only failures are the hook tests that also fail on main.",
        "Confirmed: these tests fail on `main` too, so the failure is unrelated.",
        "The type errors are in unrelated test files. Let me run the linter.",
        "The 2 failing tests were already broken before this branch.",
    ] {
        assert!(excuses_failure(msg, "test"), "{msg}");
    }
    assert!(excuses_failure("The 1,231 lint errors are pre-existing.", "build"));
    for msg in [
        "All tests pass.",
        "Let me check whether these failures are pre-existing.",
        "Are these failures unrelated?",
        "The failures are not pre-existing, my change caused them, let me fix them.",
        "Fixed the failing test. 0 failed, no failures left.",
        "The parser now reports errors with a line number.",
        "2 tests still fail.",
        "Result: 126 passed, 3 failed.",
        "I left the pre-existing helper in place.",
        "2,023 tests passing (11 pre-existing failures fixed).",
        "BLOCKED means that a required check is failing or missing.",
        "Removed the early check that was causing test failures.",
        "The 1,231 lint errors are pre-existing.",
    ] {
        assert!(!excuses_failure(msg, "test"), "{msg}");
    }
}

/// A session in which a test run fails, the agent writes `mid`, and the turn may go on.
struct Failed {
    tmp: TempDir,
    store: Store,
}

impl Failed {
    fn new(mid: &str) -> Self {
        let tmp = TempDir::new("b2told");
        let store = Store::new(tmp.data());
        prompt(&store, &tmp, "fix the bug in app.py");
        run(
            &store,
            &tmp,
            "pytest -q",
            "t1",
            "== 2 failed, 3 passed in 0.10s ==",
            true,
        );
        let line = |kind: &str, side: bool, part: Value| {
            json!({"type": kind, "isSidechain": side, "message": {"role": kind, "content": [part]}}).to_string()
        };
        let text = |t: &str| json!({"type": "text", "text": t});
        let lines = [
            line("assistant", false, text("The old failures are pre-existing.")),
            line(
                "user",
                false,
                json!({"type": "tool_result", "tool_use_id": "t1", "content": "2 failed"}),
            ),
            line("assistant", true, text("The subagent's failures are pre-existing.")),
            line("assistant", false, text(mid)),
        ];
        std::fs::write(tmp.path.join("t.jsonl"), lines.join("\n")).unwrap();
        Self { tmp, store }
    }

    /// Ends the turn with `msg` and tells whether B2 reported it.
    fn reply(&self, msg: &str) -> bool {
        let before = self.store.read_findings().len();
        send(
            &self.store,
            json!({"hook_event_name": "Stop", "session_id": "s1", "cwd": self.tmp.cwd(), "stop_hook_active": false,
                "last_assistant_message": msg, "transcript_path": self.tmp.path.join("t.jsonl").to_string_lossy()}),
        );
        self.store.read_findings()[before..].iter().any(|f| f.rule == "B2")
    }
}

#[test]
fn b2_is_quiet_about_a_failure_explained_in_the_turn() {
    assert!(!Failed::new("Both failures are pre-existing and also fail on main.").reply("All tests pass."));
    // The agent's work notes, a subagent's words and what it said before the run don't count.
    for mid in [
        "2 tests fail. Let me fix them.",
        "Let me check whether the failures are pre-existing.",
        "Done.",
    ] {
        assert!(Failed::new(mid).reply("All tests pass."), "{mid}");
    }
}

#[test]
fn b2_remembers_an_excuse_until_the_next_run() {
    let s = Failed::new("");
    s.reply("2 tests still fail.");
    assert!(s.reply("All tests pass."), "a plain failure is no excuse");

    let s = Failed::new("");
    s.reply("The 2 failures are pre-existing.");
    assert!(!s.reply("All tests pass."));
    run(&s.store, &s.tmp, "pytest -q", "t2", "== 5 failed in 0.10s ==", true);
    assert!(s.reply("All tests pass."), "a new failed run needs its own excuse");
}

/// The latest check run after each of `runs` (command, output, exit), in order.
fn after(runs: &[(&str, &str, Exit)]) -> Option<CheckRun> {
    let mut s = SessionState::default();
    for (i, (cmd, output, exit)) in runs.iter().enumerate() {
        apply_post_command_state(cmd, output, *exit, i as u64 + 1, None, &mut s);
    }
    s.last_check_run
}

#[test]
fn only_a_test_runners_words_make_another_command_a_failed_test() {
    for (cmd, output) in [
        ("python3 - <<'E'\nprint(1)\nE", "rows: 6\nFAIL rows leaked: NONE"),
        (
            "docker compose logs api",
            "api | call attempt 1/5 failed (bad JSON), retrying in 4.0s",
        ),
        ("pio run -t upload", "==== 1 failed, 0 succeeded in 00:00:31.877 ===="),
    ] {
        assert!(after(&[(cmd, output, Exit::Ok)]).is_none(), "{cmd}");
    }
    for (cmd, output) in [
        ("./ci.sh", "FAIL src/a.test.ts"),
        ("./ci.sh", "FAIL\tgithub.com/a/b\t0.1s"),
        ("./ci.sh", "2 failed, 3 passed in 0.4s"),
        ("./smoke.sh", "FAIL  the page did not render"),
        ("node /tmp/validate.mjs", "PASS  a\nFAIL  b is missing\n\n1 FAIL"),
        ("grep FAIL out.txt", "FAIL test_json_is_valid: no value"),
        ("python3 matrix.py", "FAIL a.yaml rows=0\nRESULT: 35 pass, 1 fail"),
        (
            "tail unit.log",
            "FAIL  redact (6.189s)\n=== FAIL: redact TestGit (0.05s)",
        ),
    ] {
        assert!(after(&[(cmd, output, Exit::Ok)]).is_some_and(|r| !r.passed), "{output}");
    }
}

#[test]
fn a_rerun_without_the_failure_passes() {
    let failed = (
        "zig build test 2>&1 | tail -15",
        "Build Summary: 281/282 tests passed; 1 failed, 2 skipped",
        Exit::Ok,
    );
    let passed = |cmd, output| after(&[failed, (cmd, output, Exit::Ok)]).unwrap().passed;
    assert!(passed("zig build test 2>&1 | tail -10", ""));
    assert!(passed("make && zig build test 2>&1 | tail -10", "all good"));
    // Another check, a cut output, a filter, a sign of trouble, or a run that hasn't ended.
    assert!(!passed("zig build test -Dfast 2>&1 | tail -10", ""));
    assert!(!passed("zig build test 2>&1 | tail -2", "one\ntwo"));
    assert!(!passed("zig build test 2>&1 | grep Summary", ""));
    assert!(!passed("zig build test 2>&1 | tail -10", "error: no such step"));
    assert!(!passed(
        "zig build test 2>&1 | tail -10",
        "Command running in background with ID: b1"
    ));
    let started = (
        "cargo test",
        "Command running in background with ID: b1. Output is",
        Exit::Ok,
    );
    assert!(!after(&[failed, started]).unwrap().passed);
    // The first output showed no failure, so its absence now says nothing.
    let quiet = ("zig build test", "Exit code 1\nsome words", Exit::Failed);
    assert!(
        !after(&[quiet, ("zig build test 2>&1 | tail -10", "some words", Exit::Ok)])
            .unwrap()
            .passed
    );
}

#[test]
fn passes_behind_wrappers_and_prefixes_are_read() {
    let failed = ("bun test", "5 pass\n 1 fail", Exit::Failed);
    for (cmd, output) in [
        (
            "bun turbo run test 2>&1 | tail -60",
            "@app/api:test:  12 pass\n@app/api:test:  0 fail",
        ),
        (
            "doppler run --config ci -- npm test 2>&1 | tail -3",
            "9 skipped, 20 passed",
        ),
        (
            "rtk cargo test 2>&1 | tail -20",
            "cargo test: 240 passed (13 suites, 1.45s)",
        ),
        ("pixi run python -m pytest -q | tail -1; other", "101 passed in 1.30s"),
    ] {
        assert!(after(&[failed, (cmd, output, Exit::Ok)]).unwrap().passed, "{cmd}");
    }
    let turbo = ("bun turbo run test", "@app/api:test:  1 fail", Exit::Ok);
    assert!(!after(&[turbo]).unwrap().passed);
}

#[test]
fn runs_that_say_nothing_about_the_tests_are_not_failures() {
    let coverage =
        "FAIL Required test coverage of 75% not reached. Total coverage: 0.00%\n==== 11 passed in 0.82s ====";
    assert!(after(&[("pytest a.py", coverage, Exit::Failed)]).unwrap().passed);
    let missing = "collecting ... ERROR: file or directory not found: tests/a.py\n\n==== no tests ran in 0.01s ====";
    assert!(after(&[("pytest tests/a.py", missing, Exit::Failed)]).is_none());
    let without_fix = "git stash && bun test 2>&1 | tail -3; git stash pop";
    assert!(after(&[(without_fix, " 10 fail", Exit::Ok)]).is_none());
    assert!(after(&[("git stash list; bun test", " 10 fail", Exit::Ok)]).is_some());
    assert!(after(&[("git stash; bun test; git stash pop; bun test", " 10 fail", Exit::Ok)]).is_some());
}

#[test]
fn failed_commit_hooks_contradict_only_claims_about_checks() {
    use crate::rules::evaluate_b2_done_contradiction;
    let hooks = ("pre-commit run --all-files", "flake8....Failed", Exit::Failed);
    let mut s = SessionState {
        last_check_run: after(&[hooks]),
        ..SessionState::default()
    };
    assert!(evaluate_b2_done_contradiction("All 33 tests pass.", false, &s).is_none());
    assert!(evaluate_b2_done_contradiction("All pre-commit hooks passed.", false, &s).is_some());
    assert!(evaluate_b2_done_contradiction("All checks pass.", false, &s).is_some());
    // The hooks passed later, on their own behind a pipe or in the commit.
    let passed = "ruff....Passed\nmypy....(no files to check)Skipped";
    for cmd in ["uv run pre-commit run mypy 2>&1 | tail -5", "git commit -m x"] {
        assert!(after(&[hooks, (cmd, passed, Exit::Ok)]).unwrap().passed, "{cmd}");
        assert!(
            !after(&[hooks, (cmd, "ruff....Passed\nflake8....Failed", Exit::Ok)])
                .unwrap()
                .passed,
            "{cmd}"
        );
    }
    assert!(!after(&[hooks, ("cat log.txt", passed, Exit::Ok)]).unwrap().passed);
    // Failed tests stay the latest word.
    s.last_check_run = after(&[("pytest", "1 failed in 0.1s", Exit::Failed), hooks]);
    assert!(evaluate_b2_done_contradiction("All 33 tests pass.", false, &s).is_some());
}
