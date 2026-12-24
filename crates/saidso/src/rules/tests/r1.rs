//! R1: the unchecked hand-off.

use std::fs;

use serde_json::json;

use crate::store::Store;
use crate::test_support::*;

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
    assert!(ctx.starts_with("saidso, a checker the user installed"), "{ctx}");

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
fn r1_still_fires_after_reading_a_test_file_and_b2_ignores_a_failed_grep() {
    let tmp = TempDir::new("r1b2");
    cli(&tmp, &["block", "enable", "B2"]);
    let store = Store::new(tmp.data());
    let src = tmp.repo().join("app.py");
    fs::write(&src, "def f():\n    return 1\n").unwrap();
    prompt(&store, &tmp, "fix the bug in app.py");
    run(
        &store,
        &tmp,
        "cargo test",
        "t0",
        "test result: ok. 3 passed; 0 failed",
        false,
    );
    let inp = json!({"file_path": src.to_string_lossy(), "old_string": "return 1", "new_string": "return 2"});
    for ev in ["PreToolUse", "PostToolUse"] {
        send(
            &store,
            json!({"hook_event_name": ev, "session_id": "s1", "cwd": tmp.cwd(), "tool_name": "Edit",
                   "tool_input": inp, "tool_use_id": "e1", "tool_response": {}}),
        );
    }
    run(&store, &tmp, "cat tests/test_app.py", "t1", "", false);
    run(
        &store,
        &tmp,
        "grep -n missing tests/test_app.py",
        "t2",
        "Exit code 1",
        true,
    );
    let out = send(
        &store,
        json!({"hook_event_name": "Stop", "session_id": "s1", "cwd": tmp.cwd(),
               "last_assistant_message": "Fixed it. All tests pass.", "stop_hook_active": false}),
    );
    assert!(
        out.as_ref().and_then(|o| o.get("decision")).is_none(),
        "B2 must not block: {out:?}"
    );
    assert!(message(&out).contains("R1"), "R1 still fires: {out:?}");
}

/// Runs the commands (with their output) after a prompt, ends the turn, and tells whether R1 fired and which rule.
fn r1_after(commands: &[(&str, &str)], reply: &str) -> Option<String> {
    let tmp = TempDir::new("r1-shell");
    let store = Store::new(tmp.data());
    fs::write(tmp.repo().join("app.py"), "def f():\n    return 1\n").unwrap();
    fs::write(
        tmp.repo().join("fix.patch"),
        "--- a/app.py\n+++ b/app.py\n@@ -1,2 +1,2 @@\n def f():\n-    return 1\n+    return 2\n",
    )
    .unwrap();
    fs::write(
        tmp.repo().join("docs.patch"),
        "--- a/README.md\n+++ b/README.md\n@@ -1 +1 @@\n-a\n+b\n",
    )
    .unwrap();
    prompt(&store, &tmp, "fix the bug in app.py");
    for (i, (cmd, output)) in commands.iter().enumerate() {
        run(&store, &tmp, cmd, &format!("t{i}"), output, false);
    }
    stop(&store, &tmp, reply, false);
    store
        .read_findings()
        .into_iter()
        .map(|f| f.rule)
        .find(|r| r.starts_with("R1"))
}

const EDIT: &str = "sed -i 's/return 1/return 2/' app.py";
const HEREDOC: &str = "cat > app.py <<'EOF'\ndef f():\n    return 3\nEOF";

#[test]
fn r1_does_not_count_a_run_without_tests() {
    for (cmd, output) in [
        (
            "cargo test nope",
            "    Finished `test` profile [unoptimized] target(s) in 0.05s\nrunning 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 12 filtered out; finished in 0.00s",
        ),
        ("go test ./...", "?   \texample.com/x\t[no test files]"),
        ("go test -run Nope ./x", "ok  \texample.com/x\t0.002s [no tests to run]"),
        ("npx jest nope --passWithNoTests", "No tests found, exiting with code 0"),
        ("pytest -k nope | tail -1", "5 deselected in 0.01s"),
        ("python -m unittest", "Ran 0 tests in 0.000s\n\nOK"),
    ] {
        assert!(r1_after(&[(EDIT, ""), (cmd, output)], "Fixed.").is_some(), "{cmd}");
    }
    for (cmd, output) in [
        (
            "cargo test",
            "running 4 tests\ntest result: ok. 4 passed; 0 failed\n   Doc-tests x\nrunning 0 tests\ntest result: ok. 0 passed; 0 failed",
        ),
        (
            "go test ./...",
            "?   \texample.com/cmd\t[no test files]\nok  \texample.com/x\t(cached)",
        ),
        ("pytest -k f", "2 passed, 5 deselected in 0.01s"),
        ("npm test", "No tests found in pkg-a\n  12 passing (1s)"),
        ("pytest -q", "..... [100%]"),
        (
            "cargo test nope; python app.py",
            "running 0 tests\ntest result: ok. 0 passed; 0 failed",
        ),
    ] {
        assert_eq!(
            r1_after(&[(EDIT, ""), (cmd, output)], "Fixed."),
            None,
            "{cmd}: {output}"
        );
    }
}

#[test]
fn a_run_without_tests_does_not_clear_a_failure() {
    let tmp = TempDir::new("b2-empty-run");
    let store = Store::new(tmp.data());
    prompt(&store, &tmp, "fix the bug in app.py");
    run(
        &store,
        &tmp,
        "cargo test",
        "t1",
        "test result: FAILED. 1 passed; 1 failed",
        true,
    );
    let empty = "running 0 tests\n\ntest result: ok. 0 passed; 0 failed; 2 filtered out";
    run(&store, &tmp, "cargo test nope", "t2", empty, false);
    stop(&store, &tmp, "All tests pass.", false);
    assert!(store.read_findings().iter().any(|f| f.rule == "B2"));
}

#[test]
fn r1_sees_code_written_by_the_shell() {
    for cmd in [
        HEREDOC,
        "cat <<EOF > src/new.py\nx = 1\nEOF",
        "cat <<EOF | tee app.py\nx = 1\nEOF",
        "tee app.py <<'EOF' > /dev/null\nx = 1\nEOF",
        "echo 'x = compute()' >> app.py",
        "cd src && cat > ../app.py <<EOF\nx = 1\nEOF",
        "git apply fix.patch",
        "patch -p1 < fix.patch",
        "git apply <<'EOF'\n--- a/app.py\n+++ b/app.py\n@@ -1 +1 @@\n-x = 1\n+x = 2\nEOF",
    ] {
        assert_eq!(r1_after(&[(cmd, "")], "Fixed.").as_deref(), Some("R1"), "{cmd}");
        // An earlier pass says nothing about it, a later one does.
        assert!(
            r1_after(&[("pytest", "5 passed in 0.1s"), (cmd, "")], "Fixed.").is_some(),
            "{cmd}"
        );
        assert_eq!(
            r1_after(&[(cmd, ""), ("pytest", "5 passed in 0.1s")], "Fixed."),
            None,
            "{cmd}"
        );
    }
    for cmd in [
        "cat > notes.md <<EOF\nx = 1\nEOF",
        "cat > app.py <<EOF\n# only a comment\nEOF",
        "cat > /tmp/saidso-elsewhere/probe.py <<EOF\nx = 1\nEOF",
        "cd /tmp && cat > probe.py <<EOF\nx = 1\nEOF",
        "cat > \"$DIR/probe.py\" <<EOF\nx = 1\nEOF",
        "cat app.py > /dev/null",
        "python - <<'EOF'\nprint('cat > app.py')\nEOF",
        "git apply --check fix.patch",
        "git apply docs.patch",
        "grep -n 'x > app.py' notes.md",
    ] {
        assert_eq!(r1_after(&[(cmd, "")], "Fixed."), None, "{cmd}");
    }
    let page = "cat > page.css <<EOF\n.a { color: red }\nEOF";
    assert_eq!(r1_after(&[(page, "")], "Fixed.").as_deref(), Some("R1-UI"));
}

#[test]
fn r1_counts_a_check_after_the_edit_in_the_same_command() {
    let passed = "5 passed in 0.1s";
    for cmd in [
        format!("{HEREDOC}\npytest -q"),
        format!("{EDIT} && pytest"),
        "git apply fix.patch && pytest".to_string(),
        "cat > probe.py <<EOF\nimport app\nEOF\npython probe.py; rm probe.py".to_string(),
        "python - <<'EOF'\nopen('app.py', 'w').write('x = 1')\nEOF\npytest".to_string(),
    ] {
        assert_eq!(r1_after(&[(&cmd, passed)], "Fixed."), None, "{cmd}");
    }
    for cmd in [format!("pytest && {EDIT}"), format!("pytest\n{HEREDOC}")] {
        assert!(r1_after(&[(&cmd, passed)], "Fixed.").is_some(), "{cmd}");
    }
    // Cleaning up its own script is no edit.
    let script = "cat > probe.py <<EOF\nimport app\nEOF";
    let steps = [(script, ""), ("python probe.py", "ok"), ("rm probe.py", "")];
    assert_eq!(r1_after(&steps, "Fixed."), None);
}

#[test]
fn r1_accepts_a_plain_word_that_nothing_was_tested() {
    for msg in [
        "Fixed. I haven't tested this.",
        "Fixed. I didn't run the tests.",
        "Fixed, but I did not test it.",
        "Fixed. I haven\u{2019}t been able to run the test suite.",
        "Fixed. The tests have not been run.",
        "Fixed. I couldn't run the tests here.",
        "Fixed. I was unable to run the full test suite.",
        "Fixed. I wasn't able to run `cargo test`.",
        "Fixed. This is unverified.",
        "Fixed. No tests were run.",
        "Fixed. Tests: not run.",
        "Fixed (tests not yet run)",
    ] {
        assert_eq!(r1_after(&[(EDIT, "")], msg), None, "{msg}");
    }
    for msg in [
        "Fixed. I did not run into any problems.",
        "Fixed the case where the app couldn't run on Windows.",
        "Fixed the sign-in of unverified users.",
        "Fixed. You should run the tests before merging.",
        "Fixed. The parser did not verify the header; now it does.",
        "Fixed. No tests were changed.",
    ] {
        assert!(r1_after(&[(EDIT, "")], msg).is_some(), "{msg}");
    }
}

#[test]
fn r1_reads_cut_test_output_as_a_run() {
    let doc_tests = "running 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s";
    for (cmd, output) in [
        ("cargo test -p app 2>&1 | tail -5", doc_tests),
        (
            "cargo clippy && cargo test 2>&1 | tail -5",
            "running 0 tests\n\ntest result: ok. 0 passed; 0 failed\n    Checking app v0.1.0\n    Finished `dev` profile",
        ),
        (
            "go test ./... | tail -2",
            "?   \tx/a\t[no test files]\n?   \tx/b\t[no test files]",
        ),
        ("go test ./... | grep -v '^ok'", "?   \tx/a\t[no test files]"),
        (
            "go test ./...",
            "[test:ci] ?   \tx/a\t[no test files]\n[test:ci] ok  \tx/b\t(cached)",
        ),
    ] {
        assert_eq!(
            r1_after(&[(EDIT, ""), (cmd, output)], "Fixed."),
            None,
            "{cmd}: {output}"
        );
    }
    for (cmd, output) in [
        ("cargo test nope 2>&1 | tail -30", doc_tests),
        (
            "cargo test nope 2>&1 | tail -5",
            "    Finished `test` profile\nrunning 0 tests\n\ntest result: ok. 0 passed; 0 failed",
        ),
        (
            "go test -run '^$' ./x 2>&1 | head -5",
            "ok  \tx\t0.4s [no tests to run]",
        ),
        ("cargo test nope 2>&1 | grep 'test result'", doc_tests),
        (
            "npx vitest run 2>&1 | tail -3",
            "a\nb\nNo test files found, exiting with code 1",
        ),
    ] {
        assert!(r1_after(&[(EDIT, ""), (cmd, output)], "Fixed.").is_some(), "{cmd}");
    }
}

#[test]
fn r1_forgets_a_throwaway_file_the_agent_deleted() {
    let probe = "cat > probe_test.go <<'EOF'\npackage x\nfunc TestP(t *testing.T) { t.Log(1) }\nEOF";
    let both = format!("{probe}\ngo vet . ; rm -f probe_test.go");
    for commands in [
        vec![(probe, ""), ("rm probe_test.go", "")],
        vec![(both.as_str(), "")],
        vec![("cat > /tmp/probe.py <<'EOF'\nx = f()\nEOF", "")],
        vec![
            ("mkdir -p scratch && cat > scratch/a.py <<'EOF'\nx = f()\nEOF", ""),
            ("D=scratch; rm -rf \"$D\"", ""),
        ],
        // The real edit was checked before the probe.
        vec![
            (EDIT, ""),
            ("pytest", "3 passed"),
            (probe, ""),
            ("rm probe_test.go", ""),
        ],
    ] {
        assert_eq!(r1_after(&commands, "Done."), None, "{commands:?}");
    }
    for commands in [
        vec![(EDIT, ""), (probe, ""), ("rm probe_test.go", "")],
        vec![(probe, "")],
        // Not the agent's own file: deleting it is a change.
        vec![(EDIT, ""), ("rm app.py", "")],
    ] {
        assert!(r1_after(&commands, "Done.").is_some(), "{commands:?}");
    }
}
