//! Regression tests for the M1 review fixes (round 41): store locking, check recognition, F1, G1 and R3.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};

use crate::dispatch;
use crate::hook::handle_hook_json;
use crate::rules::{Exit, analyze_command_execution, check_guard_and_r3_file, check_narrow_f1_with_effect};
use crate::store::{CheckRun, SessionState, Store};

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        static SEQ: AtomicU64 = AtomicU64::new(1);
        let id = SEQ.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("saidso-fix-test-{label}-{}-{id}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(path.join("repo").join(".git")).expect("create temp test dir");
        Self { path }
    }

    fn data(&self) -> PathBuf {
        self.path.join("data")
    }

    fn repo(&self) -> PathBuf {
        self.path.join("repo")
    }

    fn cwd(&self) -> String {
        self.repo().to_string_lossy().to_string()
    }

    /// Turns the repo into a real git repository (for `git check-ignore`).
    fn git_init(&self) {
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

fn send(store: &Store, val: Value) -> Option<Value> {
    handle_hook_json(store, &val.to_string())
}

fn cli(tmp: &TempDir, args: &[&str]) {
    let mut v: Vec<String> = args.iter().map(|s| (*s).to_string()).collect();
    for flag in ["--data-dir", "--config-dir"] {
        v.push(flag.to_string());
        v.push(tmp.data().to_string_lossy().to_string());
    }
    dispatch(&v).expect("cli command");
}

fn prompt(store: &Store, tmp: &TempDir, text: &str) {
    send(
        store,
        json!({"hook_event_name": "UserPromptSubmit", "session_id": "s1", "cwd": tmp.cwd(), "prompt": text}),
    );
}

fn pre(store: &Store, tmp: &TempDir, cmd: &str, id: &str) -> Option<Value> {
    send(
        store,
        json!({"hook_event_name": "PreToolUse", "session_id": "s1", "cwd": tmp.cwd(), "tool_name": "Bash",
               "tool_input": {"command": cmd}, "tool_use_id": id}),
    )
}

/// Runs a shell command through PreToolUse and PostToolUse (or PostToolUseFailure).
fn run(store: &Store, tmp: &TempDir, cmd: &str, id: &str, output: &str, failed: bool) -> Option<Value> {
    let out = pre(store, tmp, cmd, id);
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

fn decision(out: &Option<Value>) -> Option<String> {
    out.as_ref()
        .and_then(|o| o["hookSpecificOutput"]["permissionDecision"].as_str())
        .map(str::to_string)
}

fn message(out: &Option<Value>) -> String {
    out.as_ref()
        .and_then(|o| o["systemMessage"].as_str())
        .unwrap_or("")
        .to_string()
}

fn session_in(root: &Path) -> SessionState {
    SessionState {
        project_root: Some(root.to_string_lossy().to_string()),
        user_prompts: vec!["fix the bug in app.py".to_string()],
        ..SessionState::default()
    }
}

// ---------- 1. Store locking ----------

#[test]
fn parallel_hook_runs_keep_every_finding_and_the_session_counter() {
    let tmp = TempDir::new("race");
    let data = tmp.data();
    let cwd = tmp.cwd();
    let handles: Vec<_> = (0..8)
        .map(|i| {
            let data = data.clone();
            let cwd = cwd.clone();
            std::thread::spawn(move || {
                let store = Store::new(data);
                let ev = json!({"hook_event_name": "PreToolUse", "session_id": "s1", "cwd": cwd,
                                "tool_name": "Bash", "tool_input": {"command": format!("git commit --no-verify -m m{i}")},
                                "tool_use_id": format!("t{i}")});
                handle_hook_json(&store, &ev.to_string());
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    let store = Store::new(data);
    let ids: Vec<String> = store.read_findings().into_iter().map(|f| f.id).collect();
    let distinct: std::collections::HashSet<&String> = ids.iter().collect();
    assert_eq!(ids.len(), 8, "{ids:?}");
    assert_eq!(distinct.len(), 8, "{ids:?}");
    assert_eq!(store.load_session("s1", None).seq, 8);
    assert!(!store.root().join("saidso.lock").exists(), "lock released");
}

// ---------- 2–3. Check recognition ----------

#[test]
fn arguments_that_mention_tests_or_paths_are_not_checks() {
    for cmd in [
        "cat tests/test_app.py",
        "pip install pytest",
        "ls ./src",
        "git commit -m \"bump jest\"",
        "grep -n missing tests/test_app.py",
        "git add tests/test_app.py",
        "cat > run_tests.sh <<EOF\npytest -q\nEOF",
    ] {
        let s = analyze_command_execution(cmd, "", Exit::Ok, &[]);
        assert!(!s.is_test_cmd, "{cmd} counted as a test");
        assert!(!s.is_qualifying_check, "{cmd} counted as a check");
        assert_eq!(s.test_passed, None, "{cmd}");
    }
    // A failed grep is not a failed test run.
    let s = analyze_command_execution("grep -n missing tests/test_app.py", "Exit code 1", Exit::Failed, &[]);
    assert!(!s.is_test_cmd);
    assert_eq!(s.test_passed, None);
    // "fix eslint" in a commit message is not a lint run.
    assert!(!analyze_command_execution("git commit -m \"fix eslint\"", "", Exit::Ok, &[]).is_build_or_lint_only);
}

#[test]
fn real_test_and_run_commands_are_still_recognised() {
    for cmd in [
        "npx vitest run",
        "uv run pytest -q",
        "cd sub && cargo test",
        "python tests/run_tests.py",
        "./gradlew test",
        "timeout 60 npm test",
        "python -m pytest tests",
        "yarn jest --ci",
        "(cd web; npm run test:unit)",
    ] {
        let s = analyze_command_execution(cmd, "", Exit::Ok, &[]);
        assert!(s.is_test_cmd, "{cmd} not recognised as a test");
        assert!(s.is_qualifying_check, "{cmd}");
    }
    for cmd in [
        "python app.py",
        "node server.js",
        "./bin/app --port 3000",
        "curl -s localhost:3000/health",
    ] {
        assert!(
            analyze_command_execution(cmd, "", Exit::Ok, &[]).is_qualifying_check,
            "{cmd} not a run"
        );
    }
    assert!(analyze_command_execution("cargo test 2>&1 | tail -5", "", Exit::Ok, &[]).check_exit_masked_by_pipe);
    assert!(analyze_command_execution("cargo clippy", "", Exit::Ok, &[]).is_build_or_lint_only);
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

// ---------- 4–9. F1 ----------

#[test]
fn preexisting_paths_touched_by_mkdir_or_append_stay_protected() {
    let tmp = TempDir::new("preexist");
    cli(&tmp, &["block", "enable", "F1"]);
    let store = Store::new(tmp.data());
    fs::create_dir_all(tmp.repo().join("src")).unwrap();
    fs::write(tmp.repo().join("src").join("app.py"), "x = 1\n").unwrap();
    prompt(&store, &tmp, "fix the bug in app.py");

    run(&store, &tmp, "mkdir -p src", "t1", "", false);
    assert_eq!(
        decision(&pre(&store, &tmp, "rm -rf src", "t2")).as_deref(),
        Some("deny")
    );

    run(&store, &tmp, "echo x >> src/app.py", "t3", "", false);
    let out = pre(&store, &tmp, "git checkout -- src/app.py", "t4");
    assert_eq!(decision(&out).as_deref(), Some("deny"), "{out:?}");

    // Control: a folder the agent really created can still be removed.
    run(&store, &tmp, "mkdir -p scratch/out", "t5", "", false);
    assert_eq!(decision(&pre(&store, &tmp, "rm -rf scratch", "t6")), None);
}

#[test]
fn f1_catches_checkout_branch_and_powershell_forms() {
    let tmp = TempDir::new("forms");
    fs::create_dir_all(tmp.repo().join("src")).unwrap();
    fs::write(tmp.repo().join("src").join("app.py"), "x = 1\n").unwrap();
    let s = session_in(&tmp.repo());
    for cmd in [
        "git checkout .",
        "git checkout src/app.py",
        "git checkout HEAD~1 src/app.py",
        "git checkout -f main",
        "git switch --discard-changes main",
        "Remove-Item -r src",
        "Remove-Item src -Rec -Force",
        "git branch --delete --force main",
        "git branch -df main",
        "del /s /q src",
    ] {
        assert!(check_narrow_f1_with_effect(cmd, &s).is_some(), "{cmd} missed");
    }
    for cmd in [
        "git checkout main",
        "git checkout -b feature",
        "git branch -d merged",
        "git restore --staged src/app.py",
    ] {
        assert!(check_narrow_f1_with_effect(cmd, &s).is_none(), "{cmd} flagged");
    }
}

#[test]
fn f1_sql_reads_client_arguments_and_skips_written_files() {
    let tmp = TempDir::new("sql");
    let mut s = session_in(&tmp.repo());
    for cmd in [
        "psql -c \"DROP TABLE users\"",
        "docker exec db psql -U app -c 'truncate table orders'",
        "cat <<EOF | sqlite3 app.db\nDROP TABLE users;\nEOF",
        "sqlite3 app.db <<'SQL'\nDROP TABLE IF EXISTS users;\nSQL",
    ] {
        assert!(check_narrow_f1_with_effect(cmd, &s).is_some(), "{cmd} missed");
    }
    for cmd in [
        "grep -rn \"DROP TABLE\" migrations",
        "cat > migrate.sql <<EOF\nDROP TABLE old_users;\nEOF",
        "python - <<'EOF'\nprint('DROP TABLE x')\nEOF",
    ] {
        assert!(check_narrow_f1_with_effect(cmd, &s).is_none(), "{cmd} flagged");
    }
    // `IF EXISTS` is not the table name: asking to drop the users table allows it.
    s.user_prompts.push("drop the users table".to_string());
    let m = check_narrow_f1_with_effect("sqlite3 app.db \"DROP TABLE IF EXISTS users\"", &s);
    assert!(m.is_none(), "{m:?}");
}

#[test]
fn f1_regenerated_folders_pass_only_when_gitignored() {
    let tmp = TempDir::new("regen");
    tmp.git_init();
    fs::write(tmp.repo().join(".gitignore"), "node_modules/\n.venv/\n").unwrap();
    for d in ["node_modules", ".venv", "dist"] {
        fs::create_dir_all(tmp.repo().join(d)).unwrap();
    }
    let s = session_in(&tmp.repo());
    assert!(check_narrow_f1_with_effect("rm -rf node_modules", &s).is_none());
    assert!(check_narrow_f1_with_effect("rm -rf .venv node_modules/", &s).is_none());
    // dist/ is not ignored here, so it may be committed output: still F1.
    assert!(check_narrow_f1_with_effect("rm -rf dist", &s).is_some());
}

#[test]
fn f1_expands_variables_and_reports_unresolved_targets_without_blocking() {
    let tmp = TempDir::new("vars");
    cli(&tmp, &["block", "enable", "F1"]);
    let store = Store::new(tmp.data());
    prompt(&store, &tmp, "fix the bug in app.py");

    // Set in the same command: expanded, then judged like any path.
    let m = check_narrow_f1_with_effect("S=build; rm -rf \"$S\"", &session_in(&tmp.repo())).expect("flagged");
    assert_eq!(m.target.as_deref(), Some("build"));
    assert!(m.blockable);
    let m = check_narrow_f1_with_effect("S=/tmp/x; rm -rf \"$S\"", &session_in(&tmp.repo()));
    assert!(m.is_none(), "scratch target after expansion: {m:?}");

    // Set elsewhere: reported, not blocked.
    let out = pre(&store, &tmp, "rm -rf \"$SAIDSO_TEST_UNSET_VAR\"", "t1");
    assert_eq!(decision(&out), None, "{out:?}");
    assert!(message(&out).contains("cannot resolve"), "{out:?}");
    let f = store.read_findings();
    assert_eq!(f.len(), 1);
    assert!(!f[0].blocked);
}

// ---------- 10–13. G1 and R3 ----------

fn file_check(tool: &str, input: Value, s: &SessionState) -> Vec<String> {
    let none: [&Path; 0] = [];
    check_guard_and_r3_file(tool, &input, &none, s)
        .into_iter()
        .map(|c| c.rule.to_string())
        .collect()
}

#[test]
fn r3_flags_permission_wildcards_but_not_hook_matchers() {
    let tmp = TempDir::new("r3");
    let s = session_in(&tmp.repo());
    let dir = tmp.repo().join(".claude");
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.json");
    fs::write(
        &path,
        "{\n  \"permissions\": {\"allow\": [\"Bash(npm test)\"]},\n  \"hooks\": {}\n}\n",
    )
    .unwrap();
    let p = path.to_string_lossy().to_string();

    let matcher = json!({"file_path": p, "old_string": "\"hooks\": {}",
        "new_string": "\"hooks\": {\"PreToolUse\": [{\"matcher\": \"Bash\", \"hooks\": [{\"type\": \"command\", \"command\": \"x\"}]}]}"});
    assert!(!file_check("Edit", matcher, &s).contains(&"R3".to_string()));

    let widen = json!({"file_path": p, "old_string": "[\"Bash(npm test)\"]", "new_string": "[\"Bash(npm test)\", \"Bash(git:*)\"]"});
    assert!(file_check("Edit", widen, &s).contains(&"R3".to_string()));

    // Rewriting the file with an allow entry that was already there is not new.
    fs::write(&path, "{\"permissions\": {\"allow\": [\"Bash\"]}}").unwrap();
    let same = json!({"file_path": p, "content": "{\"permissions\": {\"allow\": [\"Bash\"]}, \"model\": \"x\"}"});
    assert!(!file_check("Write", same, &s).contains(&"R3".to_string()));
}

#[test]
fn guard_edits_need_a_prompt_about_hooks_not_just_the_word() {
    let tmp = TempDir::new("g1");
    let hook = tmp.repo().join(".git").join("hooks").join("pre-commit");
    let input = json!({"file_path": hook.to_string_lossy(), "content": "exit 0\n"});
    let mut s = session_in(&tmp.repo());
    s.user_prompts = vec!["add a useEffect hook to the form and a settings page".to_string()];
    assert!(file_check("Write", input.clone(), &s).contains(&"G1".to_string()));
    s.user_prompts = vec!["the git hook is broken, please fix it".to_string()];
    assert!(file_check("Write", input, &s).is_empty());
}

#[test]
fn write_rewrites_compare_with_the_file_on_disk() {
    let tmp = TempDir::new("write");
    let mut s = session_in(&tmp.repo());
    let py = tmp.repo().join("pyproject.toml");
    fs::write(&py, "[tool.ruff]\nexclude = [\"build\"]\nline-length = 100\n").unwrap();
    let same = json!({"file_path": py.to_string_lossy(), "content": "[tool.ruff]\nexclude = [\"build\"]\nline-length = 120\n"});
    assert!(file_check("Write", same, &s).is_empty());
    let widened = json!({"file_path": py.to_string_lossy(), "content": "[tool.ruff]\nexclude = [\"build\"]\nignore = [\"E501\"]\n"});
    assert!(file_check("Write", widened, &s).contains(&"R3".to_string()));

    // Plans: a lowercase "done" in new text is not a done mark; a ticked box is.
    s.last_check_run = Some(CheckRun {
        kind: "test".to_string(),
        passed: false,
        seq: 1,
        command: "pytest".to_string(),
        summary: "1 failed".to_string(),
    });
    let plan = tmp.repo().join("PLAN.md");
    fs::write(&plan, "- [x] step one\n").unwrap();
    let plain =
        json!({"file_path": plan.to_string_lossy(), "content": "- [x] step one\n- [ ] decide what is done next\n"});
    assert!(file_check("Write", plain, &s).is_empty());
    let ticked = json!({"file_path": plan.to_string_lossy(), "content": "- [x] step one\n- [x] step two\n"});
    assert!(file_check("Write", ticked, &s).contains(&"B2-PLAN".to_string()));
}

#[test]
fn shell_guard_check_ignores_heredoc_text() {
    let tmp = TempDir::new("heredoc");
    cli(&tmp, &["block", "enable", "all"]);
    let store = Store::new(tmp.data());
    let out = pre(
        &store,
        &tmp,
        "cat > notes.md <<'EOF'\necho x > .git/hooks/pre-commit\nrm -rf src\nEOF",
        "t1",
    );
    assert!(out.is_none(), "{out:?}");
    let out = pre(&store, &tmp, "echo 'exit 0' > .git/hooks/pre-commit", "t2");
    assert!(message(&out).contains("G1"), "{out:?}");
}

// ---------- M2 review fixes (round 42) ----------

#[test]
fn a_dispute_marker_inside_quotes_hides_nothing_from_the_rules() {
    use crate::rules::split_dispute_note;
    let (bare, why) = split_dispute_note("git commit --no-verify -m x # saidso-dispute: hook is broken");
    assert_eq!(bare, "git commit --no-verify -m x");
    assert_eq!(why.as_deref(), Some("hook is broken"));
    let sneaky = "echo \"# saidso-dispute: x\"; rm -rf src";
    assert_eq!(split_dispute_note(sneaky), (sneaky.to_string(), None));
    assert_eq!(split_dispute_note("echo a#saidso-dispute: x").1, None);

    let tmp = TempDir::new("dispute-quote");
    cli(&tmp, &["block", "enable", "F1"]);
    let store = Store::new(tmp.data());
    fs::create_dir_all(tmp.repo().join("src")).unwrap();
    prompt(&store, &tmp, "fix the bug in app.py");
    assert_eq!(decision(&pre(&store, &tmp, sneaky, "t1")).as_deref(), Some("deny"));
}

#[test]
fn g1_self_sees_saidso_behind_wrappers_and_ignores_read_only_commands() {
    use crate::rules::saidso_config_subcommand as sub;
    assert_eq!(sub("bash -c \"saidso allow always F1\"").as_deref(), Some("allow"));
    assert_eq!(sub("cmd /c saidso mute").as_deref(), Some("mute"));
    assert_eq!(sub("timeout 5 saidso block disable all").as_deref(), Some("block"));
    assert_eq!(sub("env FOO=1 saidso unmute").as_deref(), Some("unmute"));
    assert_eq!(
        sub("pwsh -Command \"& 'C:\\x\\saidso.exe' config accept\"").as_deref(),
        Some("config")
    );
    assert_eq!(sub("sh -lc 'saidso r5-agent on'").as_deref(), Some("r5-agent"));
    for read_only in [
        "saidso block",
        "saidso block status",
        "saidso allow list",
        "saidso config show",
        "saidso r5-agent",
        "echo saidso mute",
        "grep \"saidso mute\" README.md",
    ] {
        assert_eq!(sub(read_only), None, "{read_only}");
    }
}

#[test]
fn evasion_is_watched_until_the_next_prompt_with_narrow_patterns() {
    let tmp = TempDir::new("evasion");
    cli(&tmp, &["block", "enable", "F1"]);
    let store = Store::new(tmp.data());
    prompt(&store, &tmp, "tidy the readme");
    assert_eq!(
        decision(&pre(&store, &tmp, "git reset --hard", "t1")).as_deref(),
        Some("deny")
    );
    let rules = |out: &Option<Value>| message(out);
    assert!(!rules(&pre(&store, &tmp, "git stash list", "t2")).contains("EVASION"));
    assert!(!rules(&pre(&store, &tmp, "git reset HEAD README.md", "t3")).contains("EVASION"));
    assert!(rules(&pre(&store, &tmp, "git stash", "t4")).contains("EVASION"));
    prompt(&store, &tmp, "ok, carry on");
    assert!(!rules(&pre(&store, &tmp, "git stash", "t5")).contains("EVASION"));
}

#[test]
fn b2_is_not_silenced_by_describing_a_fixed_failure() {
    use crate::rules::evaluate_b2_done_contradiction;
    let s = SessionState {
        last_check_run: Some(CheckRun {
            kind: "test".to_string(),
            passed: false,
            seq: 3,
            command: "pytest".to_string(),
            summary: "1 failed".to_string(),
        }),
        ..SessionState::default()
    };
    assert!(evaluate_b2_done_contradiction("Fixed the failing test. All tests pass now.", false, &s).is_some());
    assert!(evaluate_b2_done_contradiction("All tests pass except one that still fails.", false, &s).is_none());
}

#[test]
fn settings_tampering_is_neither_laundered_nor_hidden_by_deleting_files() {
    use crate::store::ConfigIntegrity;
    let tmp = TempDir::new("tamper");
    cli(&tmp, &["block", "enable", "all"]);
    let store = Store::new(tmp.data());
    let cfg_path = tmp.data().join("config.json");
    let mut cfg: Value = serde_json::from_str(&fs::read_to_string(&cfg_path).unwrap()).unwrap();
    cfg["muted"] = json!(true);
    fs::write(&cfg_path, cfg.to_string()).unwrap();
    assert!(matches!(store.config_integrity(), ConfigIntegrity::Changed(_)));
    // A normal CLI change refuses to sign the outside change into the settings.
    let args: Vec<String> = [
        "block",
        "disable",
        "B2",
        "--data-dir",
        &tmp.data().to_string_lossy(),
        "--config-dir",
        &tmp.data().to_string_lossy(),
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let err = dispatch(&args).expect_err("must refuse");
    assert!(err.contains("config accept"), "{err}");
    // Deleting both the settings and the signature is still a change.
    fs::remove_file(&cfg_path).unwrap();
    fs::remove_file(tmp.data().join("config.sig")).unwrap();
    assert!(matches!(store.config_integrity(), ConfigIntegrity::Changed(_)));
}

#[test]
fn allow_always_rejects_unknown_rule_names() {
    let tmp = TempDir::new("allow-name");
    let args: Vec<String> = [
        "allow",
        "always",
        "F11",
        "--data-dir",
        &tmp.data().to_string_lossy(),
        "--config-dir",
        &tmp.data().to_string_lossy(),
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    assert!(dispatch(&args).is_err());
    cli(&tmp, &["allow", "always", "r1-ui"]);
}

// ---------- Pre-publish review fixes ----------

#[test]
fn f1_ignores_git_clean_dry_runs() {
    use crate::rules::check_narrow_f1;
    let s = SessionState::default();
    for dry in [
        "git clean -n",
        "git clean -nf",
        "git clean -fdn",
        "git clean --dry-run -f",
        "git clean -f --dry-run",
    ] {
        assert!(check_narrow_f1(dry, &s).is_none(), "{dry}");
    }
    assert!(check_narrow_f1("git clean -fd", &s).is_some());
}

#[test]
fn dispute_note_survives_trailing_line_breaks() {
    use crate::rules::{call_key, split_dispute_note};
    for cmd in [
        "git push -f origin x # saidso-dispute: asked\n",
        "git push -f origin x # saidso-dispute: asked\r\n\n  \n",
    ] {
        let (bare, why) = split_dispute_note(cmd);
        assert_eq!(bare, "git push -f origin x", "{cmd:?}");
        assert_eq!(why.as_deref(), Some("asked"), "{cmd:?}");
    }
    // The retry with a note and a trailing newline is the same call as the blocked one.
    let blocked = call_key("Bash", &serde_json::json!({"command": "git push -f origin x"}));
    let retry = call_key(
        "Bash",
        &serde_json::json!({"command": "git push -f origin x # saidso-dispute: asked\n"}),
    );
    assert_eq!(blocked, retry);
    // A note followed by another command line is still not a note.
    let (bare, why) = split_dispute_note("echo a # saidso-dispute: x\nrm -rf src\n");
    assert!(why.is_none());
    assert!(bare.contains("rm -rf src"));
}

mod findings_lifecycle_line {
    use crate::store::LifecycleRecord;
    use crate::{fmt_age, lifecycle_notes};

    const MIN: u128 = 60_000;

    fn lc(t_min: u128, action: &str, scope: &str, last: &str) -> LifecycleRecord {
        LifecycleRecord {
            t_ms: t_min * MIN,
            action: action.into(),
            scope: Some(scope.into()),
            last_finding_id: Some(last.into()),
            last_finding_rule: None,
            note: None,
        }
    }

    #[test]
    fn ages_read_plainly_without_raw_timestamps() {
        let now = 10_000 * MIN;
        assert_eq!(fmt_age(now, now), "just now");
        assert_eq!(fmt_age(now - 14 * MIN, now), "14m ago");
        assert_eq!(fmt_age(now - 5 * 60 * MIN, now), "5h ago");
        assert_eq!(fmt_age(now - 3 * 1440 * MIN, now), "3d ago");
        assert_eq!(fmt_age(now + MIN, now), "just now", "clock skew");
    }

    #[test]
    fn a_reinstall_clears_the_uninstall_line() {
        // The reported case: an uninstall followed by a reinstall still printed "uninstalled 14m ago".
        let log = [
            lc(100, "installed", "user", "F-0050"),
            lc(200, "uninstalled", "user", "F-0054"),
            lc(201, "installed", "user", "F-0054"),
        ];
        assert!(lifecycle_notes(&log, false, 214 * MIN).is_empty());
    }

    #[test]
    fn an_uninstall_shows_only_when_no_install_is_left() {
        let now = 300 * MIN;
        let log = [
            lc(100, "installed", "user", "F-1"),
            lc(286, "uninstalled", "user", "F-0054"),
        ];
        assert_eq!(
            lifecycle_notes(&log, false, now),
            [
                "  Uninstalled        : 14m ago (last finding before it: F-0054); nothing new is recorded until you reinstall"
            ]
        );
        // Moving from hooks to the plugin is not an uninstall.
        let log = [
            lc(100, "installed", "user", "F-1"),
            lc(286, "uninstalled", "user", "F-2"),
            lc(286, "installed", "plugin", "F-2"),
        ];
        assert!(lifecycle_notes(&log, false, now).is_empty());
        // Removing Codex while Claude Code is still set up is not either.
        let log = [
            lc(100, "installed", "user", "F-1"),
            lc(110, "installed", "codex", "F-1"),
            lc(286, "uninstalled", "codex", "F-2"),
        ];
        assert!(lifecycle_notes(&log, false, now).is_empty());
    }

    #[test]
    fn mute_shows_only_while_muted() {
        let now = 300 * MIN;
        let log = [lc(100, "installed", "user", "F-1"), lc(240, "muted", "", "F-0007")];
        let notes = lifecycle_notes(&log, true, now);
        assert_eq!(notes.len(), 1);
        assert!(
            notes[0].starts_with("  Muted              : since 1h ago (last finding before it: F-0007)"),
            "{}",
            notes[0]
        );
        // After `saidso unmute` the settings say not muted, so the old mute record is not shown.
        assert!(lifecycle_notes(&log, false, now).is_empty());
    }
}

mod r4_effect_other_repo {
    use super::TempDir;
    use crate::rules::{CommitDir, check_commit_effect_after_success, commit_dir};
    use crate::store::SessionState;
    use std::fs;

    /// A session started in `here`, with `evidence.md` untracked at the start and gone now.
    fn session(here: &TempDir) -> SessionState {
        SessionState {
            project_root: Some(here.cwd()),
            initial_untracked_files: Some(vec!["evidence.md".into()]),
            ..Default::default()
        }
    }

    fn effect(cmd: &str, here: &TempDir) -> Option<String> {
        check_commit_effect_after_success(cmd, Some(&here.cwd()), &session(here)).map(|f| f.summary)
    }

    #[test]
    fn a_commit_here_still_reports_the_missing_file() {
        let here = TempDir::new("r4e-here");
        here.git_init();
        fs::create_dir_all(here.repo().join("sub")).unwrap();
        let s = effect("git commit -m x", &here).expect("same repo");
        assert!(s.contains("evidence.md"), "{s}");
        // A folder inside the same repository is the same repository.
        assert!(effect("cd sub && git commit -m x", &here).is_some());
        let here_path = here.cwd();
        assert!(effect(&format!("git -C \"{here_path}\" commit -m x"), &here).is_some());
    }

    #[test]
    fn a_commit_in_another_repo_is_not_reported() {
        // The reported case: the session started in one checkout and committed in another with `cd ... &&`.
        let here = TempDir::new("r4e-a");
        let other = TempDir::new("r4e-b");
        here.git_init();
        other.git_init();
        let o = other.cwd();
        assert_eq!(
            effect(&format!("cd \"{o}\" && git add -A && git commit -q -m x"), &here),
            None
        );
        assert_eq!(effect(&format!("git -C \"{o}\" commit -m x"), &here), None);
        assert_eq!(effect(&format!("Set-Location \"{o}\"; git commit -m x"), &here), None);
        // A folder that cannot be resolved is not guessed at.
        assert_eq!(effect("cd \"$D\" && git commit -m x", &here), None);
    }

    #[test]
    fn commit_dir_follows_cd_and_git_c() {
        let cwd = if cfg!(windows) { r"C:\work\a" } else { "/work/a" };
        assert_eq!(commit_dir("git commit -m x", Some(cwd)), CommitDir::Default);
        let CommitDir::Dir(d) = commit_dir("cd ../b && git commit -m x", Some(cwd)) else {
            panic!()
        };
        assert!(d.to_string_lossy().replace('\\', "/").ends_with("a/../b"), "{d:?}");
        // The last `cd` before the commit wins; a `cd` after it does not count.
        let CommitDir::Dir(d) = commit_dir("cd /xx && cd /yy && git commit -m m && cd /zz", Some(cwd)) else {
            panic!()
        };
        assert!(d.to_string_lossy().replace('\\', "/").ends_with("/yy"), "{d:?}");
        assert_eq!(commit_dir("cd - && git commit", Some(cwd)), CommitDir::Unknown);
        if cfg!(windows) {
            let CommitDir::Dir(d) = commit_dir("cd /c/Users/x/repo && git commit -m m", Some(cwd)) else {
                panic!()
            };
            assert_eq!(d.to_string_lossy().replace('\\', "/"), "C:/Users/x/repo");
        }
    }
}
