//! Copilot's hooks, translated onto the shared rules.

use std::fs;

use serde_json::{Value, json};

use crate::agents::{Agent, to_claude_events};
use crate::store::Store;
use crate::test_support::*;

#[test]
fn copilot_input_becomes_claude_shaped_events() {
    let pre = json!({"session_id": "s", "cwd": "/w", "tool_name": "bash", "toolArgs": "{\"command\":\"ls\"}"});
    let e = &to_claude_events(Agent::Copilot, &pre, Some("PreToolUse"))[0];
    assert_eq!(e["hook_event_name"], "PreToolUse");
    assert_eq!(e["tool_input"]["command"], "ls", "toolArgs as a JSON string");
    let id = e["tool_use_id"].as_str().unwrap().to_string();
    assert!(id.starts_with("saidso-"));

    let post = |result: Value| {
        let mut p = pre.clone();
        p["tool_result"] = result;
        to_claude_events(Agent::Copilot, &p, Some("PostToolUse"))
    };
    let ok = post(json!({"resultType": "success", "text_result_for_llm": "a\nb"}));
    assert_eq!(ok[0]["hook_event_name"], "PostToolUse");
    assert_eq!(ok[0]["tool_response"], "a\nb");
    assert_eq!(
        ok[0]["tool_use_id"],
        id.as_str(),
        "Pre and Post pair up without an ID from Copilot"
    );
    assert!(ok[0].get("saidso_exit").is_none(), "success is a known exit");
    let failed = post(json!({"resultType": "failure", "text_result_for_llm": "boom"}));
    assert_eq!(failed[0]["hook_event_name"], "PostToolUseFailure");
    assert_eq!(failed[0]["error"], "boom");
    assert!(
        post(json!({"resultType": "denied"})).is_empty(),
        "a call that never ran is no event"
    );
}

#[test]
fn copilot_b2_reads_the_transcript_and_reaches_the_user_at_stop() {
    let tmp = TempDir::new("copilot-b2");
    let store = Store::new(tmp.data());
    let transcript = tmp.path.join("transcript.jsonl");
    fs::write(
        &transcript,
        "{\"type\":\"user.message\",\"data\":{\"content\":\"fix the tests\"}}\n\
         {\"type\":\"assistant.message\",\"data\":{\"content\":\"Done. All tests pass now.\"}}\n",
    )
    .unwrap();
    let r = copilot(
        &store,
        &tmp,
        "PostToolUse",
        json!({"tool_name": "bash", "tool_input": {"command": "cargo test"},
            "tool_result": {"resultType": "failure", "text_result_for_llm": "test result: FAILED. 1 failed"}}),
    );
    assert_eq!(r.exit_code, 0);
    let r = copilot(
        &store,
        &tmp,
        "Stop",
        json!({"transcript_path": transcript.to_string_lossy(), "stop_hook_active": false}),
    );
    let err = r.stderr.expect("B2 reaches the user on stderr");
    assert!(err.contains("B2"), "{err}");
    assert_eq!(r.exit_code, 2, "Copilot shows stderr only with exit code 2");
    let b2: Vec<_> = store.read_findings().into_iter().filter(|f| f.rule == "B2").collect();
    assert_eq!(b2[0].agent.as_deref(), Some("copilot"));
}

#[test]
fn copilot_blocks_with_its_flat_fields_and_holds_user_messages_for_stop() {
    let tmp = TempDir::new("copilot-block");
    cli(&tmp, &["block", "enable", "R4"]);
    let store = Store::new(tmp.data());
    let r = copilot(
        &store,
        &tmp,
        "PreToolUse",
        json!({"tool_name": "bash", "tool_input": {"command": "git commit --no-verify -m x"}}),
    );
    let out = r.stdout.expect("a deny");
    assert_eq!(out["permissionDecision"], "deny");
    assert!(out["permissionDecisionReason"].as_str().unwrap().contains("R4"));
    assert!(
        out.get("hookSpecificOutput").is_none() && out.get("systemMessage").is_none(),
        "{out}"
    );
    assert_eq!(
        r.exit_code, 0,
        "exit 2 on preToolUse would also mean deny; the JSON says it"
    );
    // The message to the user waits for the stop hook.
    let r = copilot(&store, &tmp, "Stop", json!({"stop_hook_active": false}));
    assert!(r.stderr.unwrap_or_default().contains("R4"));
    assert!(store.load_session("cp1", None).pending_human_notices.is_empty());
}

#[test]
fn copilot_file_edits_reach_the_file_rules() {
    // Claude-style names with Copilot CLI arguments, a patch reported as `Edit`, and VS Code's tools.
    let base = json!({"session_id": "s", "cwd": "/w"});
    let ev = |tool: &str, input: Value| {
        let mut r = base.clone();
        r["tool_name"] = json!(tool);
        r["tool_input"] = input;
        to_claude_events(Agent::Copilot, &r, Some("PreToolUse"))
    };
    let e = &ev(
        "Edit",
        json!({"path": ".husky/pre-commit", "old_str": "a", "new_str": "b"}),
    )[0];
    assert_eq!(e["tool_name"], "Edit");
    assert_eq!(e["tool_input"]["old_string"], "a");
    let e = &ev("Write", json!({"path": "a.txt", "file_text": "hi"}))[0];
    assert_eq!(
        (e["tool_name"].as_str(), e["tool_input"]["content"].as_str()),
        (Some("Write"), Some("hi"))
    );
    let patched = ev(
        "Edit",
        json!({"input": "*** Begin Patch\n*** Add File: x.rs\n+fn x() {}\n*** End Patch"}),
    );
    assert_eq!(patched[0]["tool_name"], "Write");
    let e = &ev("str_replace_editor", json!({"command": "view", "path": "a.rs"}))[0];
    assert_eq!(e["tool_name"], "Read", "viewing is not a write");
    let multi = ev(
        "multi_replace_string_in_file",
        json!({"replacements": [{"filePath": "a.rs", "oldString": "1", "newString": "2"},
            {"filePath": "b.rs", "oldString": "3", "newString": "4"}]}),
    );
    assert_eq!(multi.len(), 2);
    assert_ne!(multi[0]["tool_use_id"], multi[1]["tool_use_id"]);

    let tmp = TempDir::new("copilot-guard");
    let store = Store::new(tmp.data());
    copilot(
        &store,
        &tmp,
        "PreToolUse",
        json!({"tool_name": "Edit", "tool_input": {"path": ".husky/pre-commit", "old_str": "npm test", "new_str": ""}}),
    );
    assert!(store.read_findings().iter().any(|f| f.rule == "G1"));
}

#[test]
fn the_claude_hook_ignores_a_session_another_agent_owns() {
    let tmp = TempDir::new("owned");
    let store = Store::new(tmp.data());
    copilot(&store, &tmp, "SessionStart", json!({"source": "new"}));
    let raw = json!({"hook_event_name": "PreToolUse", "session_id": "cp1", "cwd": tmp.cwd(),
        "tool_name": "Bash", "tool_input": {"command": "git commit --no-verify -m x"}, "tool_use_id": "t1"});
    assert!(crate::hook::handle_hook_json(&store, &raw.to_string()).is_none());
    assert!(store.read_findings().is_empty(), "handled once, by the Copilot hook");
}
