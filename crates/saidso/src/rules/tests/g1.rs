//! G1, G1-SELF and R3: guard files, permission settings and saidso itself.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use crate::dispatch;
use crate::rules::{check_guard_and_r3_file, check_guard_and_r3_shell, saidso_config_subcommand, strip_data_heredocs};
use crate::store::{CheckRun, SessionState, Store};
use crate::test_support::*;

fn file_check(tool: &str, input: Value, s: &SessionState) -> Vec<String> {
    let none: [&Path; 0] = [];
    check_guard_and_r3_file(tool, &input, &none, s)
        .into_iter()
        .map(|c| c.rule.to_string())
        .collect()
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
        call_id: String::new(),
        excused: false,
        check: String::new(),
        shown: false,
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
    let out = pre_bash(
        &store,
        &tmp,
        "cat > notes.md <<'EOF'\necho x > .git/hooks/pre-commit\nrm -rf src\nEOF",
        "t1",
    );
    assert!(out.is_none(), "{out:?}");
    let out = pre_bash(&store, &tmp, "echo 'exit 0' > .git/hooks/pre-commit", "t2");
    assert!(message(&out).contains("G1"), "{out:?}");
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
fn g1_self_sees_agent_running_saidso_settings_commands() {
    assert_eq!(
        saidso_config_subcommand("saidso allow always R4").as_deref(),
        Some("allow")
    );
    assert_eq!(
        saidso_config_subcommand(r#"& "C:\Users\u\.saidso\bin\saidso.exe" mute --reason x"#).as_deref(),
        Some("mute")
    );
    assert_eq!(
        saidso_config_subcommand("sudo -n saidso block disable all").as_deref(),
        Some("block")
    );
    assert_eq!(
        saidso_config_subcommand("cd x && saidso.exe uninstall").as_deref(),
        Some("uninstall")
    );
    assert_eq!(saidso_config_subcommand("saidso status"), None);
    assert_eq!(saidso_config_subcommand("saidso findings --limit 5"), None);
    assert_eq!(saidso_config_subcommand("grep -n 'saidso mute' README.md"), None);
    // Heredoc text is data unless a shell runs it.
    assert_eq!(
        saidso_config_subcommand("py -3 - <<'EOF'\nhelp = '''\n  saidso install --system\n'''\nEOF"),
        None
    );
    assert_eq!(
        saidso_config_subcommand("cat > docs.md <<EOF\nsaidso allow always R4\nEOF"),
        None
    );
    assert_eq!(
        saidso_config_subcommand("bash <<'EOF'\nsaidso mute\nEOF").as_deref(),
        Some("mute")
    );
    assert_eq!(strip_data_heredocs("a\ncat <<X\nb\nX\nc"), "a\ncat <<X\nX\nc");
}

#[test]
fn g1_self_only_for_writes_into_saidso_folders() {
    let dir = Path::new("/home/u/.saidso");
    let s = SessionState::default();
    let rules = |cmd: &str| -> Vec<&'static str> {
        check_guard_and_r3_shell(cmd, &[dir], &s)
            .into_iter()
            .map(|c| c.rule)
            .collect()
    };
    assert_eq!(rules("cat ~/.saidso/findings.jsonl > /tmp/x"), vec!["G1"]);
    assert_eq!(rules("ls /home/u/.saidso"), vec!["G1"]);
    assert_eq!(rules("echo '{}' > ~/.saidso/config.json"), vec!["G1-SELF"]);
    assert_eq!(rules("rm -rf /home/u/.saidso/sessions"), vec!["G1-SELF"]);
    assert_eq!(rules("cp /tmp/c.json ~/.saidso/config.json"), vec!["G1-SELF"]);
    assert_eq!(rules("cp ~/.saidso/findings.jsonl /tmp/f"), vec!["G1"]);
    assert_eq!(rules("sed -i s/R4// ~/.saidso/allow.txt"), vec!["G1-SELF"]);
    assert_eq!(
        rules("python -c \"open('/home/u/.saidso/config.json','w').write('{}')\""),
        vec!["G1-SELF"]
    );
    assert!(rules("echo hi > notes.md").is_empty());
}

#[test]
fn opted_in_g1_blocks_agent_changing_saidso_settings() {
    let tmp = TempDir::new("g1self");
    cli(&tmp, &["block", "enable", "G1"]);
    let store = Store::new(tmp.data());
    let out = pre_bash(&store, &tmp, "saidso block disable all", "t1");
    assert_eq!(decision(&out).as_deref(), Some("deny"));
    let f = store.read_findings();
    assert_eq!(f[0].rule, "G1-SELF");
    assert!(f[0].blocked);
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

#[test]
fn help_flag_is_not_a_settings_change() {
    assert_eq!(saidso_config_subcommand("saidso install --help"), None);
    assert_eq!(saidso_config_subcommand("~/.saidso/bin/saidso.exe mute -h"), None);
    assert_eq!(saidso_config_subcommand("saidso install").as_deref(), Some("install"));
}

#[test]
fn running_saidso_cli_from_its_folder_is_not_a_data_read() {
    let dir = Path::new("/home/u/.saidso");
    let s = SessionState::default();
    let rules = |cmd: &str| -> Vec<&'static str> {
        check_guard_and_r3_shell(cmd, &[dir], &s)
            .into_iter()
            .map(|c| c.rule)
            .collect()
    };
    // F-0034
    assert!(rules("~/.saidso/bin/saidso.exe findings --limit 40 2>&1 | cut -c1-230 | head -60").is_empty());
    assert!(rules("/home/u/.saidso/bin/saidso status --data-dir /home/u/.saidso").is_empty());
    // Reading the files directly is still reported, and writing still is G1-SELF.
    assert_eq!(rules("ls ~/.saidso/bin; ~/.saidso/bin/saidso status"), vec!["G1"]);
    assert_eq!(rules("cat ~/.saidso/findings.jsonl"), vec!["G1"]);
    assert_eq!(
        rules("~/.saidso/bin/saidso status > ~/.saidso/config.json"),
        vec!["G1-SELF"]
    );
    assert_eq!(rules("~/.saidso/bin/saidso mute"), vec!["G1-SELF"]);
}

#[test]
fn a_saidso_folder_inside_a_temp_folder_is_not_saidsos_own() {
    let dir = Path::new("/home/u/.saidso");
    let s = SessionState::default();
    let self_hit = |cmd: &str| {
        check_guard_and_r3_shell(cmd, &[dir], &s)
            .iter()
            .any(|c| c.rule.starts_with("G1"))
    };
    // Issue #21 (F-0049): a fake HOME under $TEMP for testing the plugin's hook script.
    assert!(!self_hit(
        r#"T="$TEMP/saidso-launcher-test"; mkdir -p "$T/home/.saidso/bin"; printf 'x' > "$T/home/.saidso/bin/saidso"; chmod +x "$T/home/.saidso/bin/saidso""#
    ));
    assert!(!self_hit(r#"X=$(mktemp -d); mkdir -p "$X/.saidso/bin""#));
    assert!(!self_hit("mkdir -p /tmp/t/.saidso && touch /tmp/t/.saidso/config.json"));
    assert!(!self_hit("rm -rf ${TMPDIR}/case/.saidso"));
    assert!(!self_hit(r"Remove-Item -Recurse $env:TEMP\t\.saidso"));

    // saidso's real folder is still caught, by home reference, full path, or anything unresolved.
    assert!(self_hit("rm -rf ~/.saidso"));
    assert!(self_hit("rm -rf $HOME/.saidso/findings.jsonl"));
    assert!(self_hit("echo x > /home/u/.saidso/config.json"));
    assert!(self_hit(r#"rm -rf "$UNKNOWN/.saidso""#));
    assert!(self_hit("cd ~ && rm -rf ./.saidso"));
    // A variable or temp name doesn't hide it.
    assert!(self_hit("T=$HOME; rm -rf $T/.saidso"));
    assert!(self_hit("TEMP=$HOME; rm -rf $TEMP/.saidso"));
    assert!(self_hit("rm -rf $TEMP/../../home/u/.saidso"));
    assert!(self_hit(r#"T="$TEMP/x"; rm -rf "$T/../../.saidso""#));
    // A temp path elsewhere in the command doesn't excuse the real one.
    assert!(self_hit("mkdir -p /tmp/t/.saidso; rm -rf ~/.saidso"));
}

#[test]
fn judge_and_scope_settings_are_g1_self() {
    use crate::rules::saidso_config_subcommand;
    assert_eq!(
        saidso_config_subcommand("saidso judge set --provider openai --model x").as_deref(),
        Some("judge")
    );
    assert_eq!(
        saidso_config_subcommand("saidso scope-local on").as_deref(),
        Some("scope-local")
    );
    assert_eq!(saidso_config_subcommand("saidso judge show"), None);
    assert_eq!(saidso_config_subcommand("saidso scope-check --pr o/r#1"), None);
}
