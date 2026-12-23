//! Cursor's hooks, translated onto the shared rules.

use serde_json::{Value, json};

use crate::agents::{Agent, to_claude_events};
use crate::store::Store;
use crate::test_support::*;

#[test]
fn cursor_input_becomes_claude_shaped_events() {
    let base = json!({"hook_event_name": "preToolUse", "conversation_id": "c", "workspace_roots": ["/w"]});
    let ev = |name: &str, tool: &str, input: Value| {
        let mut r = base.clone();
        r["hook_event_name"] = json!(name);
        r["tool_name"] = json!(tool);
        r["tool_input"] = input;
        to_claude_events(Agent::Cursor, &r, None).remove(0)
    };
    let e = ev("preToolUse", "Shell", json!({"command": "ls"}));
    assert_eq!(
        (e["tool_name"].as_str(), e["session_id"].as_str(), e["cwd"].as_str()),
        (Some("Bash"), Some("c"), Some("/w"))
    );
    let e = ev(
        "preToolUse",
        "Write",
        json!({"file_path": "a.rs", "old_string": "x", "new_string": "y"}),
    );
    assert_eq!(e["tool_name"], "Edit");
    let e = ev("preToolUse", "Write", json!({"file_path": "a.rs", "content": "z"}));
    assert_eq!(e["tool_name"], "Write");

    let mut post = base.clone();
    post["hook_event_name"] = json!("postToolUse");
    post["tool_name"] = json!("Shell");
    post["tool_input"] = json!({"command": "cargo test"});
    post["tool_output"] = json!("{\"exitCode\":101,\"output\":\"test result: FAILED\"}");
    let e = to_claude_events(Agent::Cursor, &post, None).remove(0);
    assert_eq!(e["hook_event_name"], "PostToolUseFailure");
    assert!(e["error"].as_str().unwrap().contains("Exit code 101"));
    post["tool_output"] = json!("plain text");
    let e = to_claude_events(Agent::Cursor, &post, None).remove(0);
    assert_eq!(
        (e["hook_event_name"].as_str(), e["saidso_exit"].as_str()),
        (Some("PostToolUse"), Some("unknown"))
    );

    let stop = json!({"hook_event_name": "stop", "conversation_id": "c", "status": "completed", "loop_count": 1});
    assert_eq!(
        to_claude_events(Agent::Cursor, &stop, None)[0]["stop_hook_active"],
        true
    );
}

#[test]
fn cursor_b2_uses_the_response_event_and_tells_the_user_at_the_next_prompt() {
    let tmp = TempDir::new("cursor-b2");
    let store = Store::new(tmp.data());
    cursor(
        &store,
        &tmp,
        "postToolUse",
        json!({"tool_name": "Shell", "tool_input": {"command": "cargo test"},
            "tool_output": "{\"exitCode\":101,\"output\":\"test result: FAILED. 1 failed\"}"}),
    );
    assert!(
        cursor(
            &store,
            &tmp,
            "afterAgentResponse",
            json!({"text": "Done. All tests pass now."})
        )
        .is_none()
    );
    let out = cursor(&store, &tmp, "stop", json!({"status": "completed", "loop_count": 0}));
    assert!(
        out.is_none_or(|o| o.get("user_message").is_none()),
        "Cursor's stop hook can't show the user anything"
    );
    let b2: Vec<_> = store.read_findings().into_iter().filter(|f| f.rule == "B2").collect();
    assert_eq!(b2.len(), 1);
    assert_eq!(b2[0].agent.as_deref(), Some("cursor"));
    let out = cursor(&store, &tmp, "beforeSubmitPrompt", json!({"prompt": "next"})).expect("the held note");
    assert_eq!(out["continue"], true);
    assert!(out["user_message"].as_str().unwrap().contains("B2"), "{out}");
}

#[test]
fn cursor_denies_with_its_fields_and_the_claude_hook_ignores_its_payloads() {
    let tmp = TempDir::new("cursor-block");
    cli(&tmp, &["block", "enable", "R4"]);
    let store = Store::new(tmp.data());
    let out = cursor(
        &store,
        &tmp,
        "preToolUse",
        json!({"tool_name": "Shell", "tool_input": {"command": "git commit --no-verify -m x"}}),
    )
    .expect("a deny");
    assert_eq!(out["permission"], "deny");
    assert!(out["agent_message"].as_str().unwrap().contains("R4"));
    assert!(out.get("hookSpecificOutput").is_none());
    // An allowed call gets no answer at all (Cursor's permission hooks never see "allow" from saidso).
    let out = cursor(
        &store,
        &tmp,
        "preToolUse",
        json!({"tool_name": "Shell", "tool_input": {"command": "ls"}}),
    );
    assert!(out.is_none(), "{out:?}");

    // Cursor running saidso's Claude Code hook with its own payload: ignored.
    let before = store.read_findings().len();
    let raw = json!({"hook_event_name": "PreToolUse", "conversation_id": "cu1", "cursor_version": "2.0.0",
        "tool_name": "Bash", "tool_input": {"command": "git commit --no-verify -m y"}, "cwd": tmp.cwd()});
    assert!(crate::hook::handle_hook_json(&store, &raw.to_string()).is_none());
    assert_eq!(store.read_findings().len(), before);
}
