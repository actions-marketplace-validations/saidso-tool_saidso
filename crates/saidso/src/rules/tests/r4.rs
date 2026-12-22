//! R4: skipped git hooks and masked exit codes.

use std::fs;

use serde_json::json;

use crate::rules::detect_r4_skip;
use crate::store::Store;
use crate::test_support::*;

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
