//! Tests for the Claude Code plugin (`plugin/`, `install --no-hooks`) and `saidso report`.

use std::fs;
use std::path::PathBuf;

use serde_json::Value;

use crate::dispatch;
use crate::install::{HOOK_EVENTS, plugin_enabled};
use crate::store::{FindingRecord, Store};
use crate::{false_alarm_url, false_alarm_url_with_home, missed_report_url, redact_paths};

const PLUGIN_JSON: &str = include_str!("../../../plugin/.claude-plugin/plugin.json");
const PLUGIN_HOOKS: &str = include_str!("../../../plugin/hooks/hooks.json");
const MARKETPLACE_JSON: &str = include_str!("../../../.claude-plugin/marketplace.json");

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let p = std::env::temp_dir().join(format!("saidso-plugin-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        TempDir(p)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_string()).collect()
}

#[test]
fn plugin_hooks_cover_every_event_through_the_hook_script() {
    let hooks: Value = serde_json::from_str(PLUGIN_HOOKS).unwrap();
    let obj = hooks["hooks"].as_object().unwrap();
    let mut events: Vec<&str> = obj.keys().map(String::as_str).collect();
    let mut expected = HOOK_EVENTS.to_vec();
    events.sort_unstable();
    expected.sort_unstable();
    assert_eq!(events, expected);
    for (event, groups) in obj {
        let cmd = groups[0]["hooks"][0]["command"].as_str().unwrap();
        assert_eq!(
            cmd,
            format!("sh \"${{CLAUDE_PLUGIN_ROOT}}/scripts/saidso-hook\" {event}")
        );
    }
}

#[test]
fn plugin_and_marketplace_versions_match_the_crate() {
    let plugin: Value = serde_json::from_str(PLUGIN_JSON).unwrap();
    let market: Value = serde_json::from_str(MARKETPLACE_JSON).unwrap();
    let v = env!("CARGO_PKG_VERSION");
    assert_eq!(plugin["name"], "saidso");
    assert_eq!(plugin["version"], v);
    assert_eq!(market["name"], "saidso");
    assert_eq!(market["plugins"][0]["name"], "saidso");
    assert_eq!(market["plugins"][0]["source"], "./plugin");
    assert_eq!(market["plugins"][0]["version"], v);
}

#[test]
fn plugin_enabled_reads_enabled_plugins() {
    let tmp = TempDir::new("enabled");
    let f = tmp.0.join("settings.json");
    assert!(!plugin_enabled(&f));
    fs::write(&f, r#"{"enabledPlugins": {"other@x": true, "saidso@saidso": false}}"#).unwrap();
    assert!(!plugin_enabled(&f));
    fs::write(&f, r#"{"enabledPlugins": {"saidso@saidso": true}}"#).unwrap();
    assert!(plugin_enabled(&f));
    fs::write(&f, r#"{"enabledPlugins": {"saidso@my-fork": true}}"#).unwrap();
    assert!(plugin_enabled(&f));
}

#[test]
fn install_no_hooks_sets_up_settings_without_writing_hooks() {
    let tmp = TempDir::new("nohooks");
    let data = tmp.0.join("data").to_string_lossy().to_string();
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

fn finding(detail: Option<String>) -> FindingRecord {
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

#[test]
fn false_alarm_link_fills_the_form_and_leaves_out_path_and_session() {
    let url = false_alarm_url(&finding(Some("last run: cargo test (exit 101)".into())), "linux");
    assert!(url.starts_with("https://github.com/saidso-tool/saidso/issues/new?template=false-alarm.yml&"));
    assert!(url.contains("&rule=B2&"), "{url}");
    assert!(url.contains("&agent=Claude%20Code&"), "{url}");
    assert!(url.contains(&format!("version=saidso%20{}%20on%20linux", env!("CARGO_PKG_VERSION"))));
    assert!(url.contains("pass%20%26%20the"), "& must be encoded: {url}");
    assert!(url.contains("cargo%20test%20%28exit%20101%29"), "{url}");
    assert!(!url.contains("private-project") && !url.contains("secret-session-id"));
    assert!(!url.contains(' ') && !url.contains('\n'));
}

#[test]
fn false_alarm_link_cuts_long_detail() {
    let url = false_alarm_url(&finding(Some("x".repeat(5000))), "macos");
    assert!(url.contains("%5B%E2%80%A6cut%5D"), "cut marker");
    assert!(url.len() < 8000, "{}", url.len());
}

#[test]
fn missed_link_uses_its_template() {
    let url = missed_report_url("windows");
    assert!(url.contains("template=missed-check.yml"));
    assert!(url.contains("on%20windows"));
}

#[test]
fn report_needs_a_known_finding() {
    let tmp = TempDir::new("report");
    let data = tmp.0.join("data").to_string_lossy().to_string();
    assert!(dispatch(&args(&["report", "--data-dir", &data])).is_err());
    let err = dispatch(&args(&["report", "F-9999", "--data-dir", &data])).unwrap_err();
    assert!(err.contains("not found"), "{err}");
}

#[test]
fn redaction_replaces_home_in_every_spelling() {
    let home = Some(r"C:\Users\miska");
    for cmd in [
        r"cd C:\Users\miska\Desktop\x && ls",
        "cd C:/Users/miska/Desktop/x && ls",
        "cd /c/Users/miska/Desktop/x && ls",
        "cd /mnt/c/Users/miska/Desktop/x && ls",
        "cd /cygdrive/c/users/MISKA/Desktop/x && ls",
    ] {
        let out = redact_paths(cmd, None, home);
        assert!(!out.to_lowercase().contains("miska"), "{cmd} -> {out}");
        assert!(out.starts_with("cd ~") && out.ends_with("x && ls"), "{cmd} -> {out}");
    }
    // A Git Bash HOME is understood too.
    let out = redact_paths(r"type C:\Users\miska\notes.txt", None, Some("/c/Users/miska"));
    assert_eq!(out, r"type ~\notes.txt");
}

#[test]
fn redaction_replaces_the_project_folder_before_home() {
    let out = redact_paths(
        "cd /home/ann/work/secret-client && cat /home/ann/.bashrc",
        Some("/home/ann/work/secret-client"),
        Some("/home/ann"),
    );
    assert_eq!(out, "cd <project> && cat ~/.bashrc");
    // Outside home, the project folder is still replaced.
    let out = redact_paths(
        r"git -C D:\clients\acme status",
        Some(r"D:\clients\acme"),
        Some("/home/ann"),
    );
    assert_eq!(out, "git -C <project> status");
}

#[test]
fn redaction_respects_name_boundaries_and_keeps_urls() {
    // `/home/ann` is not a prefix of someone else's `/home/anna`, but the fallback still hides that home.
    let out = redact_paths("ls /home/anna/x", None, Some("/home/ann"));
    assert_eq!(out, "ls ~/x");
    let out = redact_paths("ls /Users/bob/code and C:\\Users\\eve\\a", None, None);
    assert_eq!(out, "ls ~/code and ~\\a");
    let url = "gh api https://api.github.com/users/octocat/repos";
    assert_eq!(redact_paths(url, None, Some("/home/ann")), url);
    assert_eq!(
        redact_paths("cargo test (exit 101)", Some("/"), Some("/")),
        "cargo test (exit 101)"
    );
}

#[test]
fn false_alarm_link_hides_paths_in_summary_and_detail() {
    let mut f = finding(Some(
        "R=saidso-tool/saidso; cd /c/Users/miska/Desktop/saidso-public && git grep -n x".into(),
    ));
    f.cwd = Some(r"C:\Users\miska\Desktop\saidso-public".into());
    f.summary = r"G1: shell command reads C:\Users\miska\.saidso".into();
    let url = false_alarm_url_with_home(&f, "windows", Some(r"C:\Users\miska"));
    assert!(!url.to_lowercase().contains("miska"), "{url}");
    assert!(url.contains("cd%20%3Cproject%3E%20%26%26%20git%20grep"), "{url}");
    assert!(url.contains("reads%20~%5C.saidso"), "title and summary redacted: {url}");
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
    let src = include_str!("main.rs");
    assert!(!src.contains(concat!("Blocking             : off", " by default")));
}
