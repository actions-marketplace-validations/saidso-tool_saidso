//! Shared helpers for the tests: a temporary repository, and hook and CLI calls against it.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};

use crate::agents::Agent;
use crate::dispatch;
use crate::hook::{handle_agent_hook_json, handle_hook_json};
use crate::store::{FindingRecord, SessionState, Store};

/// A throwaway folder with a `repo/` that looks like a git checkout; removed when dropped.
pub struct TempDir {
    pub path: PathBuf,
}

impl TempDir {
    pub fn new(label: &str) -> Self {
        static SEQ: AtomicU64 = AtomicU64::new(1);
        let id = SEQ.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("saidso-test-{label}-{}-{id}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(path.join("repo").join(".git")).expect("create temp test dir");
        Self { path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// saidso's data folder (and settings folder, see `cli`).
    pub fn data(&self) -> PathBuf {
        self.path.join("data")
    }

    pub fn repo(&self) -> PathBuf {
        self.path.join("repo")
    }

    pub fn cwd(&self) -> String {
        self.repo().to_string_lossy().to_string()
    }

    /// Turns the repo into a real git repository (for `git check-ignore`).
    pub fn git_init(&self) {
        let _ = fs::remove_dir_all(self.repo().join(".git"));
        let ok = Command::new("git")
            .args(["init", "-q"])
            .current_dir(self.repo())
            .status()
            .is_ok_and(|s| s.success());
        assert!(ok, "git init");
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

pub fn send(store: &Store, val: Value) -> Option<Value> {
    handle_hook_json(store, &val.to_string())
}

pub fn cli(tmp: &TempDir, args: &[&str]) {
    let mut v: Vec<String> = args.iter().map(|s| (*s).to_string()).collect();
    for flag in ["--data-dir", "--config-dir"] {
        v.push(flag.to_string());
        v.push(tmp.data().to_string_lossy().to_string());
    }
    dispatch(&v).expect("cli command");
}

pub fn prompt(store: &Store, tmp: &TempDir, text: &str) {
    send(
        store,
        json!({"hook_event_name": "UserPromptSubmit", "session_id": "s1", "cwd": tmp.cwd(), "prompt": text}),
    );
}

pub fn pre_bash(store: &Store, tmp: &TempDir, cmd: &str, id: &str) -> Option<Value> {
    send(
        store,
        json!({"hook_event_name": "PreToolUse", "session_id": "s1", "cwd": tmp.cwd(), "tool_name": "Bash",
               "tool_input": {"command": cmd}, "tool_use_id": id}),
    )
}

/// Runs a shell command through PreToolUse and PostToolUse (or PostToolUseFailure).
pub fn run(store: &Store, tmp: &TempDir, cmd: &str, id: &str, output: &str, failed: bool) -> Option<Value> {
    let out = pre_bash(store, tmp, cmd, id);
    if failed {
        send(
            store,
            json!({"hook_event_name": "PostToolUseFailure", "session_id": "s1", "cwd": tmp.cwd(),
                   "tool_name": "Bash", "tool_input": {"command": cmd}, "tool_use_id": id, "error": output}),
        );
    } else {
        send(
            store,
            json!({"hook_event_name": "PostToolUse", "session_id": "s1", "cwd": tmp.cwd(), "tool_name": "Bash",
                   "tool_input": {"command": cmd}, "tool_use_id": id, "tool_response": {"stdout": output}}),
        );
    }
    out
}

pub fn decision(out: &Option<Value>) -> Option<String> {
    out.as_ref()
        .and_then(|o| o["hookSpecificOutput"]["permissionDecision"].as_str())
        .map(str::to_string)
}

pub fn message(out: &Option<Value>) -> String {
    out.as_ref()
        .and_then(|o| o["systemMessage"].as_str())
        .unwrap_or("")
        .to_string()
}

pub fn session_in(root: &Path) -> SessionState {
    SessionState {
        project_root: Some(root.to_string_lossy().to_string()),
        user_prompts: vec!["fix the bug in app.py".to_string()],
        ..SessionState::default()
    }
}

pub fn stop(store: &Store, tmp: &TempDir, msg: &str, active: bool) -> Option<Value> {
    send(
        store,
        json!({
            "hook_event_name": "Stop",
            "session_id": "s1",
            "cwd": tmp.cwd(),
            "last_assistant_message": msg,
            "stop_hook_active": active
        }),
    )
}

/// One Codex hook call, with the fields Codex sends on every event.
pub fn codex(store: &Store, tmp: &TempDir, mut ev: Value) -> Option<Value> {
    ev["session_id"] = json!("s1");
    ev["cwd"] = json!(tmp.cwd());
    ev["model"] = json!("gpt-5.1");
    ev["turn_id"] = json!("turn-1");
    ev["permission_mode"] = json!("default");
    handle_agent_hook_json(store, Agent::Codex, &ev.to_string(), None).stdout
}

/// One Copilot hook call for `event` (as installed with `--event`), with the fields Copilot sends.
pub fn copilot(store: &Store, tmp: &TempDir, event: &str, mut ev: Value) -> crate::agents::HookReply {
    ev["session_id"] = json!("cp1");
    ev["cwd"] = json!(tmp.cwd());
    ev["hook_event_name"] = json!(event);
    handle_agent_hook_json(store, Agent::Copilot, &ev.to_string(), Some(event))
}

/// One Cursor hook call, with the fields Cursor sends on every event.
pub fn cursor(store: &Store, tmp: &TempDir, event: &str, mut ev: Value) -> Option<Value> {
    ev["hook_event_name"] = json!(event);
    ev["conversation_id"] = json!("cu1");
    ev["generation_id"] = json!("g1");
    ev["model"] = json!("claude-sonnet-4-5");
    ev["workspace_roots"] = json!([tmp.cwd()]);
    ev["cursor_version"] = json!("2.0.0");
    handle_agent_hook_json(store, Agent::Cursor, &ev.to_string(), Some(event)).stdout
}

pub fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_string()).collect()
}

pub fn finding(detail: Option<String>) -> FindingRecord {
    FindingRecord {
        id: "F-0042".into(),
        t_ms: 0,
        session_id: "secret-session-id".into(),
        cwd: Some("/home/someone/private-project".into()),
        rule: "B2".into(),
        event: "Stop".into(),
        failed_test_streak: 1,
        summary: "Said tests pass & the last run failed".into(),
        detail,
        agent_notified: true,
        blocked: false,
        resolution: None,
        test_edit_ids: vec![],
        agent: None,
    }
}
