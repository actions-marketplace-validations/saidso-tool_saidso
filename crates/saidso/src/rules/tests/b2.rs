//! B2: "done" claims the log contradicts.

use serde_json::{Value, json};

use crate::rules::excuses_failure;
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
