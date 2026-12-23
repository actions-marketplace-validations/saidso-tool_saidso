//! Opt-in blocking and disputes through Claude Code's permission prompt.

use serde_json::json;

use crate::store::Store;
use crate::test_support::*;

#[test]
fn report_only_by_default_never_denies() {
    let tmp = TempDir::new("default");
    let store = Store::new(tmp.data());
    let out = pre_bash(&store, &tmp, "git commit --no-verify -m x", "t1");
    assert!(out.is_some(), "R4 still reports");
    assert_eq!(decision(&out), None);
    assert!(store.read_findings().iter().all(|f| !f.blocked));
}

#[test]
fn opted_in_r4_blocks_then_dispute_asks_user_and_allow_once_is_recorded() {
    let tmp = TempDir::new("dispute");
    cli(&tmp, &["block", "enable", "R4"]);
    let store = Store::new(tmp.data());

    let out = pre_bash(&store, &tmp, "git commit --no-verify -m x", "t1");
    assert_eq!(decision(&out).as_deref(), Some("deny"));
    let reason = out.as_ref().unwrap()["hookSpecificOutput"]["permissionDecisionReason"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(reason.contains("saidso-dispute"), "{reason}");
    assert!(
        reason.contains("Carry on with any work that doesn't depend on this step"),
        "{reason}"
    );
    assert!(
        out.as_ref().unwrap()["systemMessage"]
            .as_str()
            .unwrap()
            .contains("BLOCKED")
    );
    let f = store.read_findings();
    assert_eq!(f.len(), 1);
    assert!(f[0].blocked);

    // Retrying the same call with a dispute note goes to the user's permission prompt.
    let out = pre_bash(
        &store,
        &tmp,
        "git commit --no-verify -m x  # saidso-dispute: the hook crashes on Windows paths",
        "t2",
    );
    assert_eq!(decision(&out).as_deref(), Some("ask"));
    let ask = out.as_ref().unwrap()["hookSpecificOutput"]["permissionDecisionReason"]
        .as_str()
        .unwrap();
    assert!(ask.contains("hook crashes on Windows paths"), "{ask}");
    assert!(ask.contains("saidso allow always R4"), "{ask}");
    assert_eq!(store.read_findings().len(), 1, "a dispute is not a new finding");

    // The call ran, so the user said yes: allowed once.
    send(
        &store,
        json!({
            "hook_event_name": "PostToolUse",
            "session_id": "s1",
            "cwd": tmp.cwd(),
            "tool_name": "Bash",
            "tool_input": {"command": "git commit --no-verify -m x  # saidso-dispute: the hook crashes on Windows paths"},
            "tool_response": {"stdout": "[main abc123] x", "stderr": ""},
            "tool_use_id": "t2"
        }),
    );
    let res = store.read_findings()[0].resolution.clone().unwrap_or_default();
    assert!(res.contains("allowed once"), "{res}");

    // Allow once is once: the same call later is blocked again.
    let out = pre_bash(&store, &tmp, "git commit --no-verify -m x", "t3");
    assert_eq!(decision(&out).as_deref(), Some("deny"));

    // Always allowing the rule (from the user's terminal) silences it.
    cli(&tmp, &["allow", "always", "R4"]);
    let out = pre_bash(&store, &tmp, "git commit --no-verify -m y", "t4");
    assert_eq!(decision(&out), None);
}

#[test]
fn masked_pipe_r4_and_guard_file_edits_never_block() {
    let tmp = TempDir::new("noblock");
    cli(&tmp, &["block", "enable", "all"]);
    let store = Store::new(tmp.data());

    let out = send(
        &store,
        json!({
            "hook_event_name": "PreToolUse",
            "session_id": "s1",
            "cwd": tmp.cwd(),
            "tool_name": "Edit",
            "tool_input": {"file_path": format!("{}/.husky/pre-commit", tmp.cwd()), "old_string": "npm test", "new_string": "true"},
            "tool_use_id": "t1"
        }),
    );
    assert!(out.is_some(), "guard edit still reports");
    assert_eq!(decision(&out), None);

    send(
        &store,
        json!({
            "hook_event_name": "PostToolUse",
            "session_id": "s1",
            "cwd": tmp.cwd(),
            "tool_name": "Bash",
            "tool_input": {"command": "pytest | tail -5"},
            "tool_response": {"stdout": "no summary here", "stderr": ""},
            "tool_use_id": "t2"
        }),
    );
    let out = pre_bash(&store, &tmp, "git commit -m ship", "t3");
    assert!(out.is_some());
    assert_eq!(decision(&out), None);
}

#[test]
fn muted_never_blocks() {
    let tmp = TempDir::new("muted");
    cli(&tmp, &["block", "enable", "R4"]);
    cli(&tmp, &["mute"]);
    let store = Store::new(tmp.data());
    let out = pre_bash(&store, &tmp, "git commit --no-verify -m x", "t1");
    assert_eq!(decision(&out), None);
}
