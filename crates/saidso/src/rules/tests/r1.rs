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
