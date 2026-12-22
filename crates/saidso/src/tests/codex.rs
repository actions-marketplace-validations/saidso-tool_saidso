//! Codex's hooks, translated onto the shared rules.

use serde_json::{Value, json};

use crate::agents::{Agent, PatchOp, merge_outputs, parse_apply_patch, to_claude_events};
use crate::dispatch;
use crate::store::Store;
use crate::test_support::*;

fn pre_codex(store: &Store, tmp: &TempDir, cmd: &str, id: &str) -> Option<Value> {
    codex(
        store,
        tmp,
        json!({"hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_input": {"command": cmd}, "tool_use_id": id}),
    )
}

#[test]
fn codex_patches_are_parsed_per_file() {
    let patch = "*** Begin Patch\n\
                 *** Add File: src/new.rs\n\
                 +fn a() {}\n\
                 +fn b() {}\n\
                 *** Update File: tests/t.rs\n\
                 @@ fn test_x\n\
                 -    assert_eq!(x, 1);\n\
                 +    // assert_eq!(x, 1);\n\
                 \x20    done();\n\
                 @@\n\
                 -old\n\
                 +new\n\
                 *** Delete File: old.txt\n\
                 *** Update File: a.rs\n\
                 *** Move to: b.rs\n\
                 @@\n\
                 -x\n\
                 +y\n\
                 *** End of File\n\
                 *** End Patch";
    let ops = parse_apply_patch(patch);
    assert_eq!(
        ops,
        vec![
            PatchOp::Add {
                path: "src/new.rs".into(),
                content: "fn a() {}\nfn b() {}\n".into()
            },
            PatchOp::Update {
                path: "tests/t.rs".into(),
                move_to: None,
                hunks: vec![
                    (
                        "    assert_eq!(x, 1);\n    done();".into(),
                        "    // assert_eq!(x, 1);\n    done();".into()
                    ),
                    ("old".into(), "new".into()),
                ],
            },
            PatchOp::Delete { path: "old.txt".into() },
            PatchOp::Update {
                path: "a.rs".into(),
                move_to: Some("b.rs".into()),
                hunks: vec![("x".into(), "y".into())]
            },
        ]
    );
    assert!(parse_apply_patch("not a patch").is_empty());
}

#[test]
fn codex_input_becomes_claude_shaped_events() {
    let raw = json!({
        "hook_event_name": "PreToolUse", "session_id": "s", "cwd": "/w", "model": "gpt-5.1",
        "tool_name": "apply_patch", "tool_use_id": "c1",
        "tool_input": {"command": "*** Begin Patch\n*** Add File: a.txt\n+hi\n*** Update File: b.rs\n@@\n-x\n+y\n*** Delete File: c.txt\n*** End Patch"}
    });
    let evs = to_claude_events(Agent::Codex, &raw, None);
    assert_eq!(evs.len(), 3);
    let path = |p: &str| std::path::Path::new("/w").join(p).to_string_lossy().to_string();
    assert_eq!(evs[0]["tool_name"], "Write");
    assert_eq!(
        evs[0]["tool_input"],
        json!({"file_path": path("a.txt"), "content": "hi\n"})
    );
    assert_eq!(evs[0]["tool_use_id"], "c1");
    assert_eq!(evs[1]["tool_name"], "Edit");
    assert_eq!(evs[1]["tool_input"]["old_string"], "x");
    assert_eq!(evs[1]["tool_use_id"], "c1#1");
    assert_eq!(evs[2]["tool_name"], "Bash");
    assert_eq!(evs[2]["tool_input"]["command"], format!("rm -- '{}'", path("c.txt")));
    for e in &evs {
        assert_eq!(e["saidso_model"], "gpt-5.1");
    }
    // Patch text that isn't a patch never reaches the shell rules as a command.
    let junk =
        json!({"hook_event_name": "PreToolUse", "tool_name": "apply_patch", "tool_input": {"command": "rm -rf /"}});
    assert_eq!(to_claude_events(Agent::Codex, &junk, None)[0]["tool_input"], json!({}));
    // A shell result's exit code is unknown; other events pass through.
    let post = json!({"hook_event_name": "PostToolUse", "tool_name": "Bash", "tool_input": {"command": "ls"}, "tool_response": "a"});
    assert_eq!(to_claude_events(Agent::Codex, &post, None)[0]["saidso_exit"], "unknown");
    let stop = json!({"hook_event_name": "Stop", "last_assistant_message": "done", "stop_hook_active": false});
    assert_eq!(
        to_claude_events(Agent::Codex, &stop, None)[0]["last_assistant_message"],
        "done"
    );
}

#[test]
fn merged_answers_join_messages_and_any_deny_wins() {
    let deny = json!({"systemMessage": "blocked a", "hookSpecificOutput": {"hookEventName": "PreToolUse",
        "permissionDecision": "deny", "permissionDecisionReason": "reason a"}});
    let note = json!({"systemMessage": "note b", "hookSpecificOutput": {"hookEventName": "PreToolUse",
        "additionalContext": "context b"}});
    let m = merge_outputs(vec![Some(note.clone()), None, Some(deny.clone())]).unwrap();
    assert_eq!(m["systemMessage"], "note b\nblocked a");
    assert_eq!(m["hookSpecificOutput"]["permissionDecision"], "deny");
    assert_eq!(m["hookSpecificOutput"]["permissionDecisionReason"], "reason a");
    assert_eq!(m["hookSpecificOutput"]["hookEventName"], "PreToolUse");
    let m = merge_outputs(vec![Some(note.clone()), Some(note)]).unwrap();
    assert_eq!(m["hookSpecificOutput"]["additionalContext"], "context b\ncontext b");
    assert_eq!(merge_outputs(vec![None, None]), None);
    assert_eq!(merge_outputs(vec![Some(deny.clone())]), Some(deny));
}

#[test]
fn codex_b2_reads_the_test_summary_and_records_the_agent() {
    let tmp = TempDir::new("b2");
    let store = Store::new(tmp.data());
    let post = |out: &str, id: &str| {
        codex(
            &store,
            &tmp,
            json!({"hook_event_name": "PostToolUse", "tool_name": "Bash", "tool_input": {"command": "cargo test"},
                "tool_response": out, "tool_use_id": id}),
        )
    };
    let stop = |msg: &str| {
        codex(
            &store,
            &tmp,
            json!({"hook_event_name": "Stop", "last_assistant_message": msg, "stop_hook_active": false}),
        )
    };
    // No summary and no exit code: saidso can't tell, so a "done" claim isn't contradicted.
    post("error[E0425]: cannot find value `x`", "c1");
    assert!(stop("Done. All tests pass now.").is_none_or(|o| !o.to_string().contains("B2")));
    // A failure summary in the output contradicts the claim.
    post("test result: FAILED. 3 passed; 1 failed; 0 ignored", "c2");
    let out = stop("Done. All tests pass now.").expect("B2 reports");
    assert!(out["systemMessage"].as_str().unwrap().contains("B2"), "{out}");
    let b2: Vec<_> = store.read_findings().into_iter().filter(|f| f.rule == "B2").collect();
    assert_eq!(b2.len(), 1);
    assert_eq!(b2[0].agent.as_deref(), Some("codex"));
    let session = store.load_session("s1", None);
    assert_eq!(session.agent.as_deref(), Some("codex"));
    assert_eq!(session.agent_model.as_deref(), Some("gpt-5.1"));
}

#[test]
fn a_codex_dispute_stays_blocked_until_the_user_allows_it_once() {
    let tmp = TempDir::new("dispute");
    cli(&tmp, &["block", "enable", "R4"]);
    let store = Store::new(tmp.data());

    let out = pre_codex(&store, &tmp, "git commit --no-verify -m x", "c1");
    assert_eq!(decision(&out).as_deref(), Some("deny"));
    let fid = store.read_findings()[0].id.clone();

    // Codex can't ask the user, so a dispute is a deny that tells the user how to allow it.
    let disputed = "git commit --no-verify -m x  # saidso-dispute: the hook crashes on Windows paths";
    let out = pre_codex(&store, &tmp, disputed, "c2");
    assert_eq!(decision(&out).as_deref(), Some("deny"), "never `ask` on Codex");
    let o = out.unwrap();
    let reason = o["hookSpecificOutput"]["permissionDecisionReason"].as_str().unwrap();
    assert!(reason.contains(&format!("saidso allow once {fid}")), "{reason}");
    assert!(reason.contains("Codex disputes the block"), "{reason}");
    assert!(reason.contains("hook crashes on Windows paths"), "{reason}");
    assert!(
        o["systemMessage"]
            .as_str()
            .unwrap()
            .contains(&format!("saidso allow once {fid}"))
    );

    // The user allows it once from their terminal; the retry goes through, once.
    cli(&tmp, &["allow", "once", &fid]);
    let out = pre_codex(&store, &tmp, disputed, "c3");
    assert_eq!(decision(&out), None, "{out:?}");
    let res = store
        .read_findings()
        .into_iter()
        .find(|f| f.id == fid)
        .unwrap()
        .resolution
        .unwrap_or_default();
    assert!(res.contains("allowed once by the user"), "{res}");
    assert_eq!(store.read_findings().len(), 1, "the allowed retry isn't a new finding");
    let out = pre_codex(&store, &tmp, "git commit --no-verify -m x", "c4");
    assert_eq!(decision(&out).as_deref(), Some("deny"), "once is once");

    // Allow once refuses anything but an open block.
    let mut args: Vec<String> = ["allow", "once", "F-9999"].iter().map(|s| (*s).to_string()).collect();
    args.extend(["--data-dir".into(), tmp.data().to_string_lossy().to_string()]);
    args.extend(["--config-dir".into(), tmp.data().to_string_lossy().to_string()]);
    assert!(dispatch(&args).unwrap_err().contains("no finding F-9999"));
}

#[test]
fn a_codex_patch_into_saidsos_folder_is_seen() {
    let tmp = TempDir::new("guard");
    let store = Store::new(tmp.data());
    store.ensure_dirs().unwrap();
    let target = tmp.data().join("config.json").to_string_lossy().to_string();
    let patch = format!(
        "*** Begin Patch\n*** Add File: notes.txt\n+fine\n*** Update File: {target}\n@@\n-\"muted\": false\n+\"muted\": true\n*** End Patch"
    );
    codex(
        &store,
        &tmp,
        json!({"hook_event_name": "PreToolUse", "tool_name": "apply_patch", "tool_input": {"command": patch}, "tool_use_id": "c1"}),
    );
    let rules: Vec<String> = store.read_findings().into_iter().map(|f| f.rule).collect();
    assert_eq!(rules, vec!["G1-SELF".to_string()], "only the edit into saidso's folder");
}

#[test]
fn a_codex_patch_that_moves_a_file_into_git_hooks_is_seen_at_its_destination() {
    let tmp = TempDir::new("move");
    let store = Store::new(tmp.data());
    let patch =
        "*** Begin Patch\n*** Update File: tmp.sh\n*** Move to: .git/hooks/pre-commit\n@@\n-a\n+b\n*** End Patch";
    let raw = json!({"hook_event_name": "PreToolUse", "tool_name": "apply_patch", "tool_use_id": "c1",
        "cwd": "/w", "tool_input": {"command": patch}});
    let evs = to_claude_events(Agent::Codex, &raw, None);
    assert_eq!(evs.len(), 2);
    assert!(
        evs[0]["tool_input"]["file_path"]
            .as_str()
            .unwrap()
            .ends_with("pre-commit")
    );
    assert!(evs[1]["tool_input"]["command"].as_str().unwrap().starts_with("rm -- "));
    codex(
        &store,
        &tmp,
        json!({"hook_event_name": "PreToolUse", "tool_name": "apply_patch", "tool_input": {"command": patch}, "tool_use_id": "c1"}),
    );
    assert!(
        store.read_findings().iter().any(|f| f.rule == "G1"),
        "{:?}",
        store.read_findings()
    );
}
