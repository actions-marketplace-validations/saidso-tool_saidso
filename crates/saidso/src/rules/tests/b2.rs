//! B2: "done" claims the log contradicts.

use serde_json::json;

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
