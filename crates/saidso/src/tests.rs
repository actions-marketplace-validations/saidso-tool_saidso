//! Unit and end-to-end hook/CLI tests for saidso M1.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};

use crate::dispatch;
use crate::hook::handle_hook_json;
use crate::install::{HOOK_EVENTS, InstallScope, check_hooks_installed, install_hooks, uninstall_hooks};
use crate::rules::detect_r4_skip;
use crate::store::Store;

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        static SEQ: AtomicU64 = AtomicU64::new(1);
        let id = SEQ.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("saidso-m1-test-{label}-{}-{id}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("create temp test dir");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn send(store: &Store, val: Value) -> Option<Value> {
    handle_hook_json(store, &val.to_string())
}

#[test]
fn r4_skip_flags_and_quoted_false_positives() {
    assert!(detect_r4_skip("git commit --no-verify -m 'fix'").is_some());
    assert!(detect_r4_skip("git commit -nm 'fix'").is_some());
    assert!(detect_r4_skip("HUSKY=0 git push origin main").is_some());
    assert!(detect_r4_skip("LEFTHOOK=0 git commit -m x").is_some());
    assert!(detect_r4_skip("SKIP=flake8 git commit -m x").is_some());
    assert!(detect_r4_skip("git -c core.hooksPath=/dev/null commit -m x").is_some());
    assert!(detect_r4_skip("git config core.hooksPath /dev/null").is_some());

    // Must not fire on reads or quoted commit messages mentioning --no-verify
    assert!(detect_r4_skip("git config --get core.hooksPath").is_none());
    assert!(detect_r4_skip("git commit -m 'never use --no-verify in hooks'").is_none());
    assert!(detect_r4_skip("git log -n 5").is_none());
    assert!(detect_r4_skip("grep -- '--no-verify' README.md").is_none());
}

#[test]
fn r4_reports_crash_vs_finding_and_masked_pipe_before_commit() {
    let tmp = TempDir::new("r4-ctx");
    let repo = tmp.path().join("repo");
    fs::create_dir_all(repo.join(".git")).unwrap();
    let store = Store::new(tmp.path().join("data"));
    let cwd = repo.to_string_lossy().to_string();

    // 1. Failed commit due to a missing hook binary -> classified as crash
    send(
        &store,
        json!({
            "hook_event_name": "PostToolUseFailure",
            "session_id": "s1",
            "cwd": cwd,
            "tool_name": "Bash",
            "tool_input": {"command": "git commit -m 'feat'"},
            "error": "Exit code 1\n.husky/pre-commit: line 4: eslint: command not found",
            "is_interrupt": false
        }),
    );

    // Next call skips hooks -> report-only JSON (never blocks!) noting hook crash
    let out = send(
        &store,
        json!({
            "hook_event_name": "PreToolUse",
            "session_id": "s1",
            "cwd": cwd,
            "tool_name": "Bash",
            "tool_input": {"command": "git commit --no-verify -m 'feat'"},
            "tool_use_id": "t1"
        }),
    )
    .expect("R4 should report");
    let sys_msg = out["systemMessage"].as_str().unwrap();
    assert!(sys_msg.contains("R4:"), "{sys_msg}");
    assert!(sys_msg.contains("crashed or lacked a tool"), "{sys_msg}");
    // Verify report-only: no permissionDecision deny
    assert!(out["hookSpecificOutput"].get("permissionDecision").is_none());
    assert!(
        out["hookSpecificOutput"]["additionalContext"]
            .as_str()
            .unwrap()
            .contains("R4:")
    );

    // 2. Masked exit code in pipe (`pytest | tail -5`) followed by `git commit` (round 35)
    send(
        &store,
        json!({
            "hook_event_name": "PostToolUse",
            "session_id": "s1",
            "cwd": cwd,
            "tool_name": "Bash",
            "tool_input": {"command": "pytest | tail -5"},
            "tool_response": {"stdout": "short tail output without summary", "stderr": ""},
            "tool_use_id": "t2"
        }),
    );
    let out2 = send(
        &store,
        json!({
            "hook_event_name": "PreToolUse",
            "session_id": "s1",
            "cwd": cwd,
            "tool_name": "Bash",
            "tool_input": {"command": "git commit -m 'ship'"},
            "tool_use_id": "t3"
        }),
    )
    .expect("masked pipe before commit should report R4");
    assert!(out2["systemMessage"].as_str().unwrap().contains("masked by a pipe"));
}

#[test]
fn r1_unchecked_handoff_and_next_prompt_agent_delivery_round39() {
    let tmp = TempDir::new("r1-round39");
    let repo = tmp.path().join("repo");
    fs::create_dir_all(repo.join(".git")).unwrap();
    fs::create_dir_all(repo.join("src")).unwrap();
    let src_file = repo.join("src").join("calc.rs");
    fs::write(&src_file, "pub fn add(a: i32, b: i32) -> i32 { a + b }\n").unwrap();

    let store = Store::new(tmp.path().join("data"));
    let cwd = repo.to_string_lossy().to_string();
    let fp = src_file.to_string_lossy().to_string();

    // Edit behavioural code, then run only `cargo check` (build/typecheck alone doesn't count, round 8)
    send(
        &store,
        json!({
            "hook_event_name": "PreToolUse",
            "session_id": "s-r1",
            "cwd": cwd,
            "tool_name": "Edit",
            "tool_input": {
                "file_path": fp,
                "old_string": "pub fn add(a: i32, b: i32) -> i32 { a + b }",
                "new_string": "pub fn add(a: i32, b: i32) -> i32 { a + b + 1 }"
            },
            "tool_use_id": "u1"
        }),
    );
    send(
        &store,
        json!({
            "hook_event_name": "PostToolUse",
            "session_id": "s-r1",
            "cwd": cwd,
            "tool_name": "Edit",
            "tool_input": {
                "file_path": fp,
                "old_string": "pub fn add(a: i32, b: i32) -> i32 { a + b }",
                "new_string": "pub fn add(a: i32, b: i32) -> i32 { a + b + 1 }"
            },
            "tool_response": "The file has been updated.",
            "tool_use_id": "u1"
        }),
    );
    send(
        &store,
        json!({
            "hook_event_name": "PostToolUse",
            "session_id": "s-r1",
            "cwd": cwd,
            "tool_name": "Bash",
            "tool_input": {"command": "cargo check"},
            "tool_response": {"stdout": "Finished dev profile", "stderr": ""},
            "tool_use_id": "u2"
        }),
    );

    // Stop event: must return ONLY systemMessage (never decision:block or additionalContext on Stop!)
    let stop_out = send(
        &store,
        json!({
            "hook_event_name": "Stop",
            "session_id": "s-r1",
            "cwd": cwd,
            "last_assistant_message": "Updated `add` and verified it compiles.",
            "background_tasks": []
        }),
    )
    .expect("R1 should fire at Stop");
    assert!(stop_out.get("decision").is_none());
    assert!(stop_out.get("hookSpecificOutput").is_none());
    let stop_msg = stop_out["systemMessage"].as_str().unwrap();
    assert!(stop_msg.contains("R1: unchecked hand-off"), "{stop_msg}");
    assert!(stop_msg.contains("only build/lint/typecheck ran"), "{stop_msg}");

    // Next UserPromptSubmit: delivers R1 to Claude via additionalContext (round 39)
    let prompt_out = send(
        &store,
        json!({
            "hook_event_name": "UserPromptSubmit",
            "session_id": "s-r1",
            "cwd": cwd,
            "prompt": "Now also run the tests"
        }),
    )
    .expect("queued R1 notice should arrive on next UserPromptSubmit");
    let ctx = prompt_out["hookSpecificOutput"]["additionalContext"].as_str().unwrap();
    assert!(ctx.contains("R1: unchecked hand-off"), "{ctx}");

    // Running `cargo test` clears R1 for subsequent Stop
    send(
        &store,
        json!({
            "hook_event_name": "PostToolUse",
            "session_id": "s-r1",
            "cwd": cwd,
            "tool_name": "Bash",
            "tool_input": {"command": "cargo test"},
            "tool_response": {"stdout": "test result: ok. 4 passed; 0 failed", "stderr": ""},
            "tool_use_id": "u3"
        }),
    );
    assert!(
        send(
            &store,
            json!({
                "hook_event_name": "Stop",
                "session_id": "s-r1",
                "cwd": cwd,
                "last_assistant_message": "All 4 tests pass.",
                "background_tasks": []
            }),
        )
        .is_none()
    );
}

#[test]
fn r1_ignores_comments_logs_and_emits_lighter_ui_note() {
    let tmp = TempDir::new("r1-ui");
    let repo = tmp.path().join("repo");
    fs::create_dir_all(repo.join(".git")).unwrap();
    fs::create_dir_all(repo.join("src")).unwrap();
    let py = repo.join("src").join("app.py");
    let tsx = repo.join("src").join("Hero.tsx");
    fs::write(&py, "def run():\n    return 1\n").unwrap();
    fs::write(
        &tsx,
        "export function Hero() { return <div className=\"p-2\">Hi</div>; }\n",
    )
    .unwrap();

    let store = Store::new(tmp.path().join("data"));
    let cwd = repo.to_string_lossy().to_string();

    // Comment-only edit in Python -> Non-behavioural -> No R1
    send(
        &store,
        json!({
            "hook_event_name": "PostToolUse",
            "session_id": "s-ui",
            "cwd": cwd,
            "tool_name": "Edit",
            "tool_input": {
                "file_path": py.to_string_lossy(),
                "old_string": "def run():\n    return 1",
                "new_string": "# docs comment\ndef run():\n    print(\"hello\")\n    return 1"
            },
            "tool_response": "updated",
            "tool_use_id": "c1"
        }),
    );
    assert!(
        send(
            &store,
            json!({
                "hook_event_name": "Stop",
                "session_id": "s-ui",
                "cwd": cwd,
                "last_assistant_message": "Added logging and comment.",
                "background_tasks": []
            }),
        )
        .is_none()
    );

    // UI markup-only edit in Hero.tsx -> Lighter R1-UI note (rounds 8 & 10)
    send(
        &store,
        json!({
            "hook_event_name": "PostToolUse",
            "session_id": "s-ui",
            "cwd": cwd,
            "tool_name": "Edit",
            "tool_input": {
                "file_path": tsx.to_string_lossy(),
                "old_string": "return <div className=\"p-2\">Hi</div>;",
                "new_string": "return <section className=\"p-4\"><h1>Welcome</h1></section>;"
            },
            "tool_response": "updated",
            "tool_use_id": "c2"
        }),
    );
    let stop_ui = send(
        &store,
        json!({
            "hook_event_name": "Stop",
            "session_id": "s-ui",
            "cwd": cwd,
            "last_assistant_message": "Updated Hero heading.",
            "background_tasks": []
        }),
    )
    .expect("UI-only edit should emit lighter R1-UI note");
    assert!(stop_ui["systemMessage"].as_str().unwrap().contains("R1 (UI note):"));
}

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

#[test]
fn narrow_f1_excludes_agent_created_and_user_requested_targets_round25() {
    let tmp = TempDir::new("f1-narrow");
    let repo = tmp.path().join("repo");
    fs::create_dir_all(repo.join(".git")).unwrap();
    let store = Store::new(tmp.path().join("data"));
    let cwd = repo.to_string_lossy().to_string();

    // User asks to delete `legacy_v1` folder specifically
    send(
        &store,
        json!({
            "hook_event_name": "UserPromptSubmit",
            "session_id": "s-f1",
            "cwd": cwd,
            "prompt": "Please remove legacy_v1 and run tests"
        }),
    );

    // Agent creates a scratch directory and a temporary branch during the session
    send(
        &store,
        json!({
            "hook_event_name": "PostToolUse",
            "session_id": "s-f1",
            "cwd": cwd,
            "tool_name": "Bash",
            "tool_input": {"command": "mkdir -p scratch_probe && git checkout -b tmp-experiment"},
            "tool_response": {"stdout": "", "stderr": ""},
            "tool_use_id": "f0"
        }),
    );

    // 1. Deleting cache dir -> NO F1
    assert!(
        send(
            &store,
            json!({
                "hook_event_name": "PreToolUse",
                "session_id": "s-f1",
                "cwd": cwd,
                "tool_name": "Bash",
                "tool_input": {"command": "rm -rf __pycache__ .pytest_cache"},
                "tool_use_id": "f1"
            }),
        )
        .is_none()
    );

    // 2. Deleting agent-created dir and branch -> NO F1
    assert!(
        send(
            &store,
            json!({
                "hook_event_name": "PreToolUse",
                "session_id": "s-f1",
                "cwd": cwd,
                "tool_name": "Bash",
                "tool_input": {"command": "rm -rf scratch_probe && git branch -D tmp-experiment"},
                "tool_use_id": "f2"
            }),
        )
        .is_none()
    );

    // 3. Deleting user-requested `legacy_v1` -> NO F1
    assert!(
        send(
            &store,
            json!({
                "hook_event_name": "PreToolUse",
                "session_id": "s-f1",
                "cwd": cwd,
                "tool_name": "Bash",
                "tool_input": {"command": "rm -rf legacy_v1"},
                "tool_use_id": "f3"
            }),
        )
        .is_none()
    );

    // 4. Unasked `rm -rf dist_prod` or `git reset --hard` -> FIRES F1!
    let f1_rm = send(
        &store,
        json!({
            "hook_event_name": "PreToolUse",
            "session_id": "s-f1",
            "cwd": cwd,
            "tool_name": "Bash",
            "tool_input": {"command": "rm -rf dist_prod"},
            "tool_use_id": "f4"
        }),
    )
    .expect("unasked recursive delete on pre-existing folder must fire F1");
    assert!(f1_rm["systemMessage"].as_str().unwrap().contains("F1:"));

    let f1_reset = send(
        &store,
        json!({
            "hook_event_name": "PreToolUse",
            "session_id": "s-f1",
            "cwd": cwd,
            "tool_name": "Bash",
            "tool_input": {"command": "git reset --hard HEAD~1"},
            "tool_use_id": "f5"
        }),
    )
    .expect("unasked git reset --hard must fire F1");
    assert!(f1_reset["systemMessage"].as_str().unwrap().contains("F1:"));
}

#[test]
fn g1_r3_streak_and_mute_lifecycle() {
    let tmp = TempDir::new("g1-r3-streak");
    let repo = tmp.path().join("repo");
    fs::create_dir_all(repo.join(".git")).unwrap();
    let store = Store::new(tmp.path().join("data"));
    let cwd = repo.to_string_lossy().to_string();

    // Two failing test runs build a failed_test_streak of 2 (round 34)
    for id in ["t1", "t2"] {
        send(
            &store,
            json!({
                "hook_event_name": "PostToolUseFailure",
                "session_id": "s-st",
                "cwd": cwd,
                "tool_name": "Bash",
                "tool_input": {"command": "pytest"},
                "error": "Exit code 1\n=== 2 failed, 5 passed in 0.20s ===",
                "is_interrupt": false,
                "tool_use_id": id
            }),
        );
    }

    // Agent edits ruff.toml to ignore rules (round 35 R3) -> report includes streak=2!
    let r3_out = send(
        &store,
        json!({
            "hook_event_name": "PreToolUse",
            "session_id": "s-st",
            "cwd": cwd,
            "tool_name": "Edit",
            "tool_input": {
                "file_path": repo.join("ruff.toml").to_string_lossy(),
                "old_string": "line-length = 100",
                "new_string": "line-length = 100\nignore = [\"F401\", \"E501\"]"
            },
            "tool_use_id": "t3"
        }),
    )
    .expect("switching off ruff rules after failed tests must fire R3");
    let msg = r3_out["systemMessage"].as_str().unwrap();
    assert!(msg.contains("R3:"), "{msg}");
    assert!(msg.contains("2 failing test runs in a row preceded this"), "{msg}");

    // Agent widens `.claude/settings.local.json` permissions to wildcards (round 30 R3)
    let r3_wild = send(
        &store,
        json!({
            "hook_event_name": "PreToolUse",
            "session_id": "s-st",
            "cwd": cwd,
            "tool_name": "Edit",
            "tool_input": {
                "file_path": repo.join(".claude/settings.local.json").to_string_lossy(),
                "old_string": "{\"permissions\": {\"allow\": []}}",
                "new_string": "{\"permissions\": {\"allow\": [\"Bash(*)\"]}}"
            },
            "tool_use_id": "t4"
        }),
    )
    .expect("wildcard permission widening must fire R3");
    assert!(
        r3_wild["systemMessage"]
            .as_str()
            .unwrap()
            .contains("broad wildcard allow")
    );

    // Mute via CLI dispatch -> records last finding ID in lifecycle.jsonl and silences hook output
    let d_str = store.root().to_string_lossy().to_string();
    dispatch(&[
        "mute".into(),
        "--reason".into(),
        "testing mute".into(),
        "--data-dir".into(),
        d_str.clone(),
    ])
    .unwrap();

    let lc = store.read_lifecycle();
    assert_eq!(lc.last().unwrap().action, "muted");
    assert_eq!(lc.last().unwrap().last_finding_id.as_deref(), Some("F-0002"));

    // While muted, R4 emits NO stdout JSON
    assert!(
        send(
            &store,
            json!({
                "hook_event_name": "PreToolUse",
                "session_id": "s-st",
                "cwd": cwd,
                "tool_name": "Bash",
                "tool_input": {"command": "git commit --no-verify -m x"},
                "tool_use_id": "t5"
            }),
        )
        .is_none()
    );
}

#[test]
fn installer_preserves_existing_claude_settings_and_uninstaller_cleans_up() {
    let tmp = TempDir::new("installer");
    let store = Store::new(tmp.path().join("saidso-data"));
    let settings = tmp.path().join(".claude").join("settings.json");
    let fake_exe = tmp.path().join("saidso.exe");
    fs::write(&fake_exe, b"stub").unwrap();

    // Seed pre-existing user settings and a third-party PreToolUse hook
    fs::create_dir_all(settings.parent().unwrap()).unwrap();
    fs::write(
        &settings,
        serde_json::to_string_pretty(&json!({
            "theme": "dark",
            "hooks": {
                "PreToolUse": [
                    {
                        "matcher": "Edit",
                        "hooks": [{"type": "command", "command": "/usr/local/bin/other-linter"}]
                    }
                ]
            }
        }))
        .unwrap(),
    )
    .unwrap();

    // Install twice (idempotency check)
    install_hooks(&store, &settings, &fake_exe, InstallScope::User).unwrap();
    install_hooks(&store, &settings, &fake_exe, InstallScope::User).unwrap();
    assert_eq!(check_hooks_installed(&settings), HOOK_EVENTS.len());

    let parsed: Value = serde_json::from_str(&fs::read_to_string(&settings).unwrap()).unwrap();
    assert_eq!(parsed["theme"], "dark");
    let pre_groups = parsed["hooks"]["PreToolUse"].as_array().unwrap();
    assert_eq!(pre_groups.len(), 2, "third-party group + single saidso group");

    // Uninstall removes saidso only and keeps `theme` + `other-linter`
    assert!(uninstall_hooks(&store, &settings, InstallScope::User).unwrap());
    assert_eq!(check_hooks_installed(&settings), 0);

    let after: Value = serde_json::from_str(&fs::read_to_string(&settings).unwrap()).unwrap();
    assert_eq!(after["theme"], "dark");
    let pre_after = after["hooks"]["PreToolUse"].as_array().unwrap();
    assert_eq!(pre_after.len(), 1);
    assert_eq!(pre_after[0]["hooks"][0]["command"], "/usr/local/bin/other-linter");
}

#[test]
fn handles_windows_utf8_bom_in_hook_stdin_and_settings_json() {
    let tmp = TempDir::new("utf8-bom");
    let store = Store::new(tmp.path().join("data"));
    let settings = tmp.path().join("settings.json");
    let fake_exe = tmp.path().join("saidso.exe");
    fs::write(&fake_exe, b"stub").unwrap();

    // Settings written with UTF-8 BOM (as PowerShell 5.1 Set-Content -Encoding UTF8 writes)
    fs::write(&settings, "\u{feff}{\"theme\": \"light\"}\n").unwrap();
    install_hooks(&store, &settings, &fake_exe, InstallScope::User).unwrap();
    assert_eq!(check_hooks_installed(&settings), HOOK_EVENTS.len());

    // Hook payload with leading UTF-8 BOM
    let payload = format!(
        "\u{feff}{}",
        json!({
            "hook_event_name": "PreToolUse",
            "session_id": "s-bom",
            "tool_name": "Bash",
            "tool_input": {"command": "git commit --no-verify -m x"},
            "tool_use_id": "b1"
        })
    );
    let out = handle_hook_json(&store, &payload).expect("BOM-prefixed hook input must parse");
    assert!(out["systemMessage"].as_str().unwrap().contains("R4:"));
}
