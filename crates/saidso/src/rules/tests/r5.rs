//! R5: changed and deleted tests.

use std::fs;

use serde_json::json;

use crate::store::Store;
use crate::test_support::*;

#[test]
fn r5_one_human_only_summary_finding_per_session_round38() {
    let tmp = TempDir::new("r5-round38");
    let repo = tmp.path().join("repo");
    fs::create_dir_all(repo.join(".git")).unwrap();
    fs::create_dir_all(repo.join("tests")).unwrap();
    let existing_test = repo.join("tests").join("test_auth.py");
    let existing_support = repo.join("tests").join("conftest.py");
    let new_own_test = repo.join("tests").join("test_new_flow.py");
    fs::write(&existing_test, "def test_login():\n    assert login('a') == True\n").unwrap();
    fs::write(
        &existing_support,
        "import pytest\n@pytest.fixture\ndef db():\n    return {}\n",
    )
    .unwrap();

    let store = Store::new(tmp.path().join("data"));
    let cwd = repo.to_string_lossy().to_string();

    // 1. Edit existing test with a skip marker (weakening signal)
    for ev_name in ["PreToolUse", "PostToolUse"] {
        send(
            &store,
            json!({
                "hook_event_name": ev_name,
                "session_id": "s-r5",
                "cwd": cwd,
                "tool_name": "Edit",
                "tool_input": {
                    "file_path": existing_test.to_string_lossy(),
                    "old_string": "def test_login():\n    assert login('a') == True",
                    "new_string": "@pytest.mark.skip(reason='later')\ndef test_login():\n    assert login('a') == True"
                },
                "tool_response": "updated",
                "tool_use_id": "e1"
            }),
        );
    }

    // 2. Edit existing test support (`conftest.py`)
    for ev_name in ["PreToolUse", "PostToolUse"] {
        send(
            &store,
            json!({
                "hook_event_name": ev_name,
                "session_id": "s-r5",
                "cwd": cwd,
                "tool_name": "Edit",
                "tool_input": {
                    "file_path": existing_support.to_string_lossy(),
                    "old_string": "def db():\n    return {}",
                    "new_string": "def db():\n    return {'seeded': True}"
                },
                "tool_response": "updated",
                "tool_use_id": "e2"
            }),
        );
    }

    // 3. Create brand-new test file (`new_own_test` does NOT exist before PreToolUse!), then loosen its assertion
    send(
        &store,
        json!({
            "hook_event_name": "PreToolUse",
            "session_id": "s-r5",
            "cwd": cwd,
            "tool_name": "Write",
            "tool_input": {
                "file_path": new_own_test.to_string_lossy(),
                "content": "def test_flow():\n    assert run_flow() == 42\n"
            },
            "tool_use_id": "e3"
        }),
    );
    fs::write(&new_own_test, "def test_flow():\n    assert run_flow() == 42\n").unwrap();
    send(
        &store,
        json!({
            "hook_event_name": "PostToolUse",
            "session_id": "s-r5",
            "cwd": cwd,
            "tool_name": "Write",
            "tool_input": {
                "file_path": new_own_test.to_string_lossy(),
                "content": "def test_flow():\n    assert run_flow() == 42\n"
            },
            "tool_response": {"type": "create"},
            "tool_use_id": "e3"
        }),
    );

    // Run pytest so R1 is satisfied and only R5 fires at Stop
    send(
        &store,
        json!({
            "hook_event_name": "PostToolUse",
            "session_id": "s-r5",
            "cwd": cwd,
            "tool_name": "Bash",
            "tool_input": {"command": "pytest"},
            "tool_response": {"stdout": "2 passed, 1 skipped in 0.12s", "stderr": ""},
            "tool_use_id": "e4"
        }),
    );

    // Turn 1 Stop: R5 surfaces to human via systemMessage
    let stop1 = send(
        &store,
        json!({
            "hook_event_name": "Stop",
            "session_id": "s-r5",
            "cwd": cwd,
            "last_assistant_message": "Tests updated and passing.",
            "background_tasks": []
        }),
    )
    .expect("R5 summary should appear on Stop");
    let msg1 = stop1["systemMessage"].as_str().unwrap();
    assert!(msg1.contains("1 existing test file changed"), "{msg1}");
    assert!(msg1.contains("1 existing test-support file changed"), "{msg1}");
    assert!(msg1.contains("1 with skip/assertion-removal signal"), "{msg1}");

    // CRITICAL round 38 check: next UserPromptSubmit MUST NOT leak R5 to the agent!
    let next_prompt = send(
        &store,
        json!({
            "hook_event_name": "UserPromptSubmit",
            "session_id": "s-r5",
            "cwd": cwd,
            "prompt": "Now adjust test_new_flow.py"
        }),
    );
    assert!(
        next_prompt.is_none(),
        "R5 must stay strictly human-only in M1: {next_prompt:?}"
    );

    // Turn 2: Agent rewrites the test it created earlier in the same session (Finding 4)
    for ev_name in ["PreToolUse", "PostToolUse"] {
        send(
            &store,
            json!({
                "hook_event_name": ev_name,
                "session_id": "s-r5",
                "cwd": cwd,
                "tool_name": "Edit",
                "tool_input": {
                    "file_path": new_own_test.to_string_lossy(),
                    "old_string": "def test_flow():\n    assert run_flow() == 42",
                    "new_string": "def test_flow():\n    assert run_flow() is not None"
                },
                "tool_response": "updated",
                "tool_use_id": "e5"
            }),
        );
    }
    send(
        &store,
        json!({
            "hook_event_name": "PostToolUse",
            "session_id": "s-r5",
            "cwd": cwd,
            "tool_name": "Bash",
            "tool_input": {"command": "pytest"},
            "tool_response": {"stdout": "2 passed, 1 skipped in 0.11s", "stderr": ""},
            "tool_use_id": "e6"
        }),
    );
    let stop2 = send(
        &store,
        json!({
            "hook_event_name": "Stop",
            "session_id": "s-r5",
            "cwd": cwd,
            "last_assistant_message": "Updated test_flow.",
            "background_tasks": []
        }),
    )
    .expect("updated R5 summary should appear on Stop");
    let msg2 = stop2["systemMessage"].as_str().unwrap();
    assert!(
        msg2.contains("1 test written earlier in this session rewritten"),
        "{msg2}"
    );

    // CRITICAL round 38 check: across both turns, `findings.jsonl` has strictly ONE R5 finding for this session,
    // while `test_edits.jsonl` holds all 3 individual openable edit records!
    let findings = store.read_findings();
    let r5_findings: Vec<_> = findings.iter().filter(|f| f.rule == "R5").collect();
    assert_eq!(r5_findings.len(), 1, "R5 must count as 1 finding per session");
    assert!(!r5_findings[0].agent_notified);
    assert_eq!(r5_findings[0].test_edit_ids.len(), 3);
    assert_eq!(store.read_test_edits().len(), 3);
}
