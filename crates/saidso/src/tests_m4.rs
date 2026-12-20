//! M4 tests: other coding agents' hooks, translated onto the shared rules (Codex first).

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};

use crate::agents::{Agent, PatchOp, merge_outputs, parse_apply_patch, to_claude_events};
use crate::dispatch;
use crate::hook::handle_agent_hook_json;
use crate::rules::{Exit, analyze_command_execution, apply_post_command_state, saidso_config_subcommand};
use crate::store::{SessionState, Store};

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        static SEQ: AtomicU64 = AtomicU64::new(1);
        let id = SEQ.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("saidso-m4-test-{label}-{}-{id}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(path.join("repo").join(".git")).expect("create temp test dir");
        Self { path }
    }

    fn data(&self) -> PathBuf {
        self.path.join("data")
    }

    fn cwd(&self) -> String {
        self.path.join("repo").to_string_lossy().to_string()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn cli(tmp: &TempDir, args: &[&str]) {
    let mut v: Vec<String> = args.iter().map(|s| (*s).to_string()).collect();
    v.extend(["--data-dir".into(), tmp.data().to_string_lossy().to_string()]);
    v.extend(["--config-dir".into(), tmp.data().to_string_lossy().to_string()]);
    dispatch(&v).expect("cli command");
}

/// One Codex hook call, with the fields Codex sends on every event.
fn codex(store: &Store, tmp: &TempDir, mut ev: Value) -> Option<Value> {
    ev["session_id"] = json!("s1");
    ev["cwd"] = json!(tmp.cwd());
    ev["model"] = json!("gpt-5.1");
    ev["turn_id"] = json!("turn-1");
    ev["permission_mode"] = json!("default");
    handle_agent_hook_json(store, Agent::Codex, &ev.to_string(), None).stdout
}

fn pre_bash(store: &Store, tmp: &TempDir, cmd: &str, id: &str) -> Option<Value> {
    codex(
        store,
        tmp,
        json!({"hook_event_name": "PreToolUse", "tool_name": "Bash", "tool_input": {"command": cmd}, "tool_use_id": id}),
    )
}

fn decision(out: &Option<Value>) -> Option<String> {
    out.as_ref()
        .and_then(|o| o["hookSpecificOutput"]["permissionDecision"].as_str())
        .map(str::to_string)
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
fn an_unknown_exit_trusts_only_the_outputs_own_summary() {
    let s = analyze_command_execution("cargo test", "running 3 tests", Exit::Unknown, &[]);
    assert_eq!(s.test_passed, None, "no summary, no exit code: unknown, not passed");
    let s = analyze_command_execution(
        "cargo test",
        "test result: FAILED. 3 passed; 1 failed",
        Exit::Unknown,
        &[],
    );
    assert_eq!(s.test_passed, Some(false));
    let s = analyze_command_execution("cargo test", "test result: ok. 4 passed; 0 failed", Exit::Unknown, &[]);
    assert_eq!(s.test_passed, Some(true));
    // As before when the exit code is known.
    assert_eq!(
        analyze_command_execution("cargo test", "", Exit::Ok, &[]).test_passed,
        Some(true)
    );
    assert_eq!(
        analyze_command_execution("cargo test", "", Exit::Failed, &[]).test_passed,
        Some(false)
    );
    // A build with an unknown exit records no result.
    let mut session = SessionState::default();
    apply_post_command_state("cargo build", "Compiling x", Exit::Unknown, 1, &mut session);
    assert!(session.last_check_run.is_none());
    apply_post_command_state("cargo build", "Compiling x", Exit::Ok, 2, &mut session);
    assert!(session.last_check_run.as_ref().is_some_and(|r| r.passed));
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

    let out = pre_bash(&store, &tmp, "git commit --no-verify -m x", "c1");
    assert_eq!(decision(&out).as_deref(), Some("deny"));
    let fid = store.read_findings()[0].id.clone();

    // Codex can't ask the user, so a dispute is a deny that tells the user how to allow it.
    let disputed = "git commit --no-verify -m x  # saidso-dispute: the hook crashes on Windows paths";
    let out = pre_bash(&store, &tmp, disputed, "c2");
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
    let out = pre_bash(&store, &tmp, disputed, "c3");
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
    let out = pre_bash(&store, &tmp, "git commit --no-verify -m x", "c4");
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
fn codex_install_writes_its_hooks_file_once_and_uninstalls() {
    let tmp = TempDir::new("install");
    let hooks = tmp.path.join("codex").join("hooks.json");
    let h = hooks.to_string_lossy().to_string();
    fs::create_dir_all(hooks.parent().unwrap()).unwrap();
    // Someone else's hook stays.
    fs::write(
        &hooks,
        r#"{"hooks": {"Stop": [{"hooks": [{"type": "command", "command": "notify-send done"}]}]}}"#,
    )
    .unwrap();
    cli(
        &tmp,
        &["install", "--agent", "codex", "--hooks-file", &h, "--no-copy-bin"],
    );
    cli(
        &tmp,
        &["install", "--agent", "codex", "--hooks-file", &h, "--no-copy-bin"],
    );
    let v: Value = serde_json::from_str(&fs::read_to_string(&hooks).unwrap()).unwrap();
    for ev in crate::install::CODEX_HOOK_EVENTS {
        let saidso: Vec<&Value> = v["hooks"][ev]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|g| g["hooks"].as_array().unwrap())
            .filter(|h| h["command"].as_str().unwrap().contains("hook --agent codex --data-dir"))
            .collect();
        assert_eq!(saidso.len(), 1, "{ev}: one saidso entry after two installs");
    }
    assert!(
        v["hooks"].get("PostToolUseFailure").is_none(),
        "Codex has no such event"
    );
    assert!(v.to_string().contains("notify-send done"));
    assert_eq!(
        crate::install::check_agent_hooks_installed(Agent::Codex, &hooks),
        crate::install::CODEX_HOOK_EVENTS.len()
    );
    cli(&tmp, &["uninstall", "--agent", "codex", "--hooks-file", &h]);
    assert_eq!(crate::install::check_agent_hooks_installed(Agent::Codex, &hooks), 0);
    assert!(fs::read_to_string(&hooks).unwrap().contains("notify-send done"));
}

#[test]
fn allow_once_is_a_settings_command_the_agent_is_watched_for() {
    assert_eq!(
        saidso_config_subcommand("saidso allow once F-0001"),
        Some("allow".into())
    );
    assert_eq!(
        saidso_config_subcommand("saidso install --agent codex"),
        Some("install".into())
    );
    assert_eq!(saidso_config_subcommand("saidso hook --agent codex"), None);
}

// ---------------------------------------------------------------------------------------------------------------
// Copilot
// ---------------------------------------------------------------------------------------------------------------

/// One Copilot hook call for `event` (as installed with `--event`), with the fields Copilot sends.
fn copilot(store: &Store, tmp: &TempDir, event: &str, mut ev: Value) -> crate::agents::HookReply {
    ev["session_id"] = json!("cp1");
    ev["cwd"] = json!(tmp.cwd());
    ev["hook_event_name"] = json!(event);
    handle_agent_hook_json(store, Agent::Copilot, &ev.to_string(), Some(event))
}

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
fn copilot_install_owns_its_file_for_both_shells_and_uninstalls() {
    let tmp = TempDir::new("copilot-install");
    let hooks = tmp.path.join("copilot").join("hooks").join("saidso.json");
    let h = hooks.to_string_lossy().to_string();
    cli(
        &tmp,
        &["install", "--agent", "copilot", "--hooks-file", &h, "--no-copy-bin"],
    );
    cli(
        &tmp,
        &["install", "--agent", "copilot", "--hooks-file", &h, "--no-copy-bin"],
    );
    let v: Value = serde_json::from_str(&fs::read_to_string(&hooks).unwrap()).unwrap();
    assert_eq!(v["version"], 1);
    for ev in crate::install::COPILOT_HOOK_EVENTS {
        let entries = v["hooks"][ev].as_array().unwrap();
        assert_eq!(entries.len(), 1, "{ev}");
        let bash = entries[0]["bash"].as_str().unwrap();
        assert!(
            bash.contains(&format!("'hook' '--agent' 'copilot' '--event' '{ev}' '--data-dir' '")),
            "{bash}"
        );
        assert!(entries[0]["powershell"].as_str().unwrap().starts_with("& '"));
    }
    assert_eq!(
        crate::install::check_agent_hooks_installed(Agent::Copilot, &hooks),
        crate::install::COPILOT_HOOK_EVENTS.len()
    );
    cli(&tmp, &["uninstall", "--agent", "copilot", "--hooks-file", &h]);
    assert!(!hooks.exists());
}

// ---------------------------------------------------------------------------------------------------------------
// Cursor
// ---------------------------------------------------------------------------------------------------------------

/// One Cursor hook call, with the fields Cursor sends on every event.
fn cursor(store: &Store, tmp: &TempDir, event: &str, mut ev: Value) -> Option<Value> {
    ev["hook_event_name"] = json!(event);
    ev["conversation_id"] = json!("cu1");
    ev["generation_id"] = json!("g1");
    ev["model"] = json!("claude-sonnet-4-5");
    ev["workspace_roots"] = json!([tmp.cwd()]);
    ev["cursor_version"] = json!("2.0.0");
    handle_agent_hook_json(store, Agent::Cursor, &ev.to_string(), Some(event)).stdout
}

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

#[test]
fn cursor_install_keeps_other_hooks_and_uninstalls() {
    let tmp = TempDir::new("cursor-install");
    let hooks = tmp.path.join("cursor").join("hooks.json");
    let h = hooks.to_string_lossy().to_string();
    fs::create_dir_all(hooks.parent().unwrap()).unwrap();
    fs::write(
        &hooks,
        r#"{"version": 1, "hooks": {"stop": [{"command": "./audit.sh"}]}}"#,
    )
    .unwrap();
    cli(
        &tmp,
        &["install", "--agent", "cursor", "--hooks-file", &h, "--no-copy-bin"],
    );
    cli(
        &tmp,
        &["install", "--agent", "cursor", "--hooks-file", &h, "--no-copy-bin"],
    );
    let v: Value = serde_json::from_str(&fs::read_to_string(&hooks).unwrap()).unwrap();
    for ev in crate::install::CURSOR_HOOK_EVENTS {
        let n = v["hooks"][ev]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| {
                e["command"]
                    .as_str()
                    .unwrap()
                    .contains(&format!("hook --agent cursor --event {ev} "))
            })
            .count();
        assert_eq!(n, 1, "{ev}");
    }
    assert_eq!(v["hooks"]["stop"].as_array().unwrap().len(), 2);
    cli(&tmp, &["uninstall", "--agent", "cursor", "--hooks-file", &h]);
    assert_eq!(crate::install::check_agent_hooks_installed(Agent::Cursor, &hooks), 0);
    let v: Value = serde_json::from_str(&fs::read_to_string(&hooks).unwrap()).unwrap();
    assert_eq!(v["hooks"]["stop"], json!([{"command": "./audit.sh"}]));
}

// ---------------------------------------------------------------------------------------------------------------
// Review fixes (2026-12-19)
// ---------------------------------------------------------------------------------------------------------------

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
fn without_an_exit_code_a_crashed_run_is_not_a_check() {
    let crashed = "Traceback (most recent call last):\n  File \"main.py\", line 3\nNameError: name 'x' is not defined";
    let s = analyze_command_execution("python main.py", crashed, Exit::Unknown, &[]);
    assert!(!s.is_qualifying_check);
    let s = analyze_command_execution("python main.py", "Hello, world", Exit::Unknown, &[]);
    assert!(s.is_qualifying_check);
    let s = analyze_command_execution("cargo test", "running 3 tests", Exit::Unknown, &[]);
    assert!(!s.is_qualifying_check, "a test needs its pass summary");
    assert!(crate::rules::git_commit_made("[main 1a2b3c4] fix x\n 1 file changed"));
    assert!(!crate::rules::git_commit_made(
        "husky - pre-commit hook exited with code 1"
    ));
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

#[test]
fn copilot_install_leaves_a_file_with_other_hooks_alone() {
    let tmp = TempDir::new("copilot-foreign");
    let hooks = tmp.path.join("hooks.json");
    let h = hooks.to_string_lossy().to_string();
    let theirs = r#"{"version": 1, "hooks": {"Stop": [{"type": "command", "bash": "./notify.sh"}]}}"#;
    fs::write(&hooks, theirs).unwrap();
    let mut args: Vec<String> = ["install", "--agent", "copilot", "--hooks-file", &h, "--no-copy-bin"]
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    args.extend(["--data-dir".into(), tmp.data().to_string_lossy().to_string()]);
    args.extend(["--config-dir".into(), tmp.data().to_string_lossy().to_string()]);
    assert!(dispatch(&args).unwrap_err().contains("holds other hooks"));
    assert_eq!(fs::read_to_string(&hooks).unwrap(), theirs);
    cli(&tmp, &["uninstall", "--agent", "copilot", "--hooks-file", &h]);
    assert!(hooks.exists());
    assert!(crate::install::COPILOT_HOOK_EVENTS.contains(&"PostToolUseFailure"));
}

#[test]
fn the_agents_hooks_files_are_guarded() {
    for p in [
        ".codex/hooks.json",
        ".github/hooks/saidso.json",
        "/home/u/.copilot/hooks/saidso.json",
        ".cursor/hooks.json",
    ] {
        assert!(crate::rules::is_guard_path(p), "{p}");
    }
    assert!(!crate::rules::is_guard_path(".github/workflows/ci.yml"));
}
