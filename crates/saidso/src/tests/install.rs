//! `saidso install` and `uninstall` for every agent.

use std::fs;
use std::path::PathBuf;

use serde_json::{Value, json};

use crate::agents::Agent;
use crate::dispatch;
use crate::install::{HOOK_EVENTS, InstallScope, check_hooks_installed, install_hooks, uninstall_hooks};
use crate::store::Store;
use crate::test_support::*;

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
fn system_install_writes_managed_settings_with_separate_config_dir() {
    let tmp = TempDir::new("system");
    let managed = tmp.path.join("ClaudeCode").join("managed-settings.json");
    fs::create_dir_all(managed.parent().unwrap()).unwrap();
    fs::write(&managed, r#"{"permissions": {"deny": ["Bash(curl:*)"]}}"#).unwrap();
    let cfg_dir = tmp.path.join("sys-saidso");
    let args: Vec<String> = [
        "install",
        "--system",
        "--no-copy-bin",
        "--claude-settings",
        managed.to_str().unwrap(),
        "--config-dir",
        cfg_dir.to_str().unwrap(),
        "--data-dir",
        tmp.data().to_str().unwrap(),
    ]
    .iter()
    .map(|s| (*s).to_string())
    .collect();
    dispatch(&args).expect("system install");

    let root: Value = serde_json::from_str(&fs::read_to_string(&managed).unwrap()).unwrap();
    assert_eq!(
        root["permissions"]["deny"][0], "Bash(curl:*)",
        "existing managed settings kept"
    );
    let handler = &root["hooks"]["PreToolUse"][0]["hooks"][0];
    let hook_args: Vec<&str> = handler["args"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(hook_args[0], "hook");
    assert_eq!(hook_args[1], "--config-dir");
    assert!(
        !hook_args.contains(&"--data-dir"),
        "each user keeps their own ~/.saidso"
    );
    assert!(cfg_dir.join("config.json").exists());
    assert!(cfg_dir.join("config.sig").exists());
    assert!(
        !tmp.data().join("config.json").exists(),
        "config lives only in the system folder"
    );

    // The hook reads the system folder's config and writes findings to the user's data folder.
    let mut cfg_args = vec!["block", "enable", "R4", "--config-dir", cfg_dir.to_str().unwrap()];
    let data = tmp.data().to_string_lossy().to_string();
    cfg_args.extend(["--data-dir", data.as_str()]);
    dispatch(&cfg_args.iter().map(|s| (*s).to_string()).collect::<Vec<_>>()).unwrap();
    let store = Store::with_config_dir(tmp.data(), Some(cfg_dir.clone()));
    let out = pre_bash(&store, &tmp, "git commit --no-verify -m x", "t1");
    assert_eq!(decision(&out).as_deref(), Some("deny"));
    assert!(tmp.data().join("findings.jsonl").exists());

    // Writes into the system config folder are G1-SELF too.
    let out = pre_bash(
        &store,
        &tmp,
        &format!("echo x > \"{}\"", cfg_dir.join("config.json").display()),
        "t2",
    );
    assert!(out.unwrap()["systemMessage"].as_str().unwrap().contains("G1"));
    assert!(store.read_findings().iter().any(|f| f.rule == "G1-SELF"));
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
fn install_help_prints_help_and_installs_nothing() {
    let tmp = std::env::temp_dir().join(format!("saidso-polish-help-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    let settings = tmp.join("settings.json");
    let args: Vec<String> = [
        "install",
        "--help",
        "--data-dir",
        &tmp.join("data").to_string_lossy(),
        "--claude-settings",
        &settings.to_string_lossy(),
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    dispatch(&args).expect("help succeeds");
    assert!(!settings.exists(), "install --help must not write hooks");
    assert!(
        !tmp.join("data").exists(),
        "install --help must not create the data folder"
    );
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn agent_all_is_removed_and_refuses_explicit_files() {
    let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(
        crate::without_agent_all(&args(&["--agent", "all", "--project"])).unwrap(),
        args(&["--project"])
    );
    assert!(crate::without_agent_all(&args(&["--agent", "all", "--hooks-file", "x.json"])).is_err());
}

#[test]
fn install_no_hooks_sets_up_settings_without_writing_hooks() {
    let tmp = TempDir::new("nohooks");
    let data = tmp.path.join("data").to_string_lossy().to_string();
    dispatch(&args(&["install", "--no-hooks", "--no-copy-bin", "--data-dir", &data])).unwrap();
    let store = Store::new(PathBuf::from(&data));
    assert!(store.config_dir().join("config.json").is_file());
    let lc = store.read_lifecycle();
    assert_eq!(lc.last().unwrap().action, "installed");
    assert_eq!(lc.last().unwrap().scope.as_deref(), Some("plugin"));
}

#[test]
fn install_no_hooks_refuses_other_targets() {
    for extra in [
        &["--system"][..],
        &["--project"],
        &["--agent", "codex"],
        &["--agent", "all"],
        &["--claude-settings", "x.json"],
    ] {
        let mut a = args(&["install", "--no-hooks"]);
        a.extend(args(extra));
        let err = dispatch(&a).expect_err("must refuse");
        assert!(err.contains("--no-hooks"), "{err}");
    }
}

#[test]
fn install_blocking_line_matches_the_settings() {
    use crate::blocking_text;
    use crate::store::Config;
    let mut cfg = Config::default();
    assert!(
        blocking_text(&cfg).starts_with("off (report-only)"),
        "{}",
        blocking_text(&cfg)
    );
    cfg.block_rules = vec!["R4".into(), "F1".into()];
    let on = blocking_text(&cfg);
    assert!(on.starts_with("on for R4, F1;") && !on.contains("off"), "{on}");
    cfg.muted = true;
    let muted = blocking_text(&cfg);
    assert!(
        muted.contains("R4, F1") && muted.contains("muted") && muted.contains("saidso unmute"),
        "{muted}"
    );
    cfg.block_rules.clear();
    let muted_off = blocking_text(&cfg);
    assert!(
        muted_off.starts_with("off;") && muted_off.contains("findings are recorded"),
        "{muted_off}"
    );
}

#[test]
fn installer_no_longer_prints_a_fixed_blocking_default() {
    let src = include_str!("../main.rs");
    assert!(!src.contains(concat!("Blocking             : off", " by default")));
}
