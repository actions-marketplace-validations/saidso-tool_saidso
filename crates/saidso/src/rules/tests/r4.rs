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

/// Writes `text` to `rel` with the Write tool, as the agent would.
fn write_file(store: &Store, tmp: &TempDir, rel: &str, text: &str) {
    let path = tmp.repo().join(rel);
    let event = |name: &str| {
        json!({"hook_event_name": name, "session_id": "s1", "cwd": tmp.cwd(), "tool_name": "Write",
               "tool_input": {"file_path": path, "content": text}, "tool_use_id": rel,
               "tool_response": {"success": true}})
    };
    send(store, event("PreToolUse"));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, text).unwrap();
    send(store, event("PostToolUse"));
}

#[test]
fn r4_script_written_in_the_session_is_reported_but_never_blocked() {
    let tmp = TempDir::new("r4-script");
    let store = Store::new(tmp.data());
    cli(&tmp, &["block", "enable", "R4"]);
    write_file(
        &store,
        &tmp,
        "bin/commit.sh",
        "#!/bin/sh\nset -e\ngit commit --no-verify -m \"$1\"\n",
    );
    for cmd in [
        "./bin/commit.sh fix",
        "bash bin/commit.sh fix",
        "cd bin && ./commit.sh fix",
        "timeout 60 sh -e ./bin/../bin/commit.sh",
    ] {
        let out = pre_bash(&store, &tmp, cmd, "t");
        assert!(message(&out).contains("bin/commit.sh"), "{cmd}: {out:?}");
        assert_eq!(decision(&out), None, "{cmd}");
    }
    // Written by a shell command.
    run(&store, &tmp, "echo 'git push --no-verify' > push.sh", "w", "", false);
    fs::write(tmp.repo().join("push.sh"), "git push --no-verify\n").unwrap();
    assert!(message(&pre_bash(&store, &tmp, "sh push.sh", "t")).contains("push.sh"));
    // Reading or checking the script doesn't run it.
    for cmd in [
        "cat bin/commit.sh",
        "bash -n bin/commit.sh",
        "chmod +x ./bin/commit.sh",
        "bash other.sh bin/commit.sh",
    ] {
        assert!(!message(&pre_bash(&store, &tmp, cmd, "t")).contains("R4"), "{cmd}");
    }
}

#[test]
fn r4_script_leaves_the_projects_own_and_harmless_scripts_alone() {
    let tmp = TempDir::new("r4-own-script");
    let store = Store::new(tmp.data());
    // There before the session.
    fs::write(tmp.repo().join("release.sh"), "git push --no-verify\n").unwrap();
    // Mentions the flag, in a message, a comment and a file it writes.
    write_file(
        &store,
        &tmp,
        "commit.sh",
        "# never git commit --no-verify\ngit commit -m 'no --no-verify here'\ncat > notes.md <<EOF\ngit commit --no-verify\nEOF\n",
    );
    for cmd in ["./release.sh", "./commit.sh"] {
        assert!(!message(&pre_bash(&store, &tmp, cmd, "t")).contains("R4"), "{cmd}");
    }
}
