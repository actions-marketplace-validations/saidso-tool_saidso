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
        assert_eq!(plugin_command(event), plugin_hook_command(event));
        // Shell form: no `args`, so Claude Code passes the string to sh, Git Bash or PowerShell.
        assert!(groups[0]["hooks"][0].get("args").is_none());
    }
}

// The plugin's hook command must not need `sh` on PATH: Claude Code runs hook commands in PowerShell on Windows
// without Git Bash, and there `sh "<script>"` fails on every event. `./saidso-hook` is the sh script in sh and
// Git Bash, and saidso-hook.cmd in PowerShell; `exit $LASTEXITCODE` keeps exit code 2 (block) in PowerShell.
fn plugin_hook_command(event: &str) -> String {
    format!("cd \"${{CLAUDE_PLUGIN_ROOT}}/scripts\"; ./saidso-hook {event}; exit $LASTEXITCODE")
}

fn plugin_command(event: &str) -> String {
    let hooks: Value = serde_json::from_str(PLUGIN_HOOKS).unwrap();
    hooks["hooks"][event][0]["hooks"][0]["command"]
        .as_str()
        .unwrap()
        .to_string()
}

const HOOK_SH: &str = include_str!("../../../plugin/scripts/saidso-hook");
const HOOK_CMD: &str = include_str!("../../../plugin/scripts/saidso-hook.cmd");

/// The `{"systemMessage": ...}` line a hook script prints at session start when no binary is installed: a
/// heredoc line in the sh script, an `echo` with `^|` for `|` in the batch file.
fn install_message(script: &str, prefix: &str) -> String {
    let start = format!("{prefix}{{\"systemMessage\"");
    let line = script.lines().map(str::trim).find(|l| l.starts_with(&start)).unwrap();
    line[prefix.len()..].replace("^|", "|")
}

#[test]
fn plugin_hook_scripts_print_the_same_install_message() {
    let sh = install_message(HOOK_SH, "");
    let cmd = install_message(HOOK_CMD, "echo ");
    assert_eq!(sh, cmd);
    let v: Value = serde_json::from_str(&cmd).unwrap();
    assert!(v["systemMessage"].as_str().unwrap().contains("--no-hooks"));
}

#[test]
fn plugin_hook_cmd_has_crlf_line_endings() {
    // cmd.exe misreads labels and `goto` in a batch file with LF-only lines.
    let bytes = HOOK_CMD.as_bytes();
    for (i, b) in bytes.iter().enumerate() {
        if *b == b'\n' {
            assert!(
                i > 0 && bytes[i - 1] == b'\r',
                "LF without CR at byte {i} of saidso-hook.cmd"
            );
        }
    }
}

/// A folder laid out for running the plugin's hook command: a home, a project and an optional fake binary.
struct HookRig {
    dir: TempDir,
}

impl HookRig {
    fn new(name: &str) -> Self {
        let dir = TempDir::new(name);
        fs::create_dir_all(dir.0.join("home").join(".claude")).unwrap();
        fs::create_dir_all(dir.0.join("proj")).unwrap();
        HookRig { dir }
    }

    /// A fake saidso that echoes its stdin and current folder and exits 2, as saidso does when it blocks.
    fn fake_bin(&self) -> PathBuf {
        #[cfg(windows)]
        {
            let p = self.dir.0.join("fake-saidso.cmd");
            fs::write(&p, "@echo off\r\nset /p L=\r\necho saw %L% in %CD%\r\nexit /b 2\r\n").unwrap();
            p
        }
        #[cfg(not(windows))]
        {
            use std::os::unix::fs::PermissionsExt;
            let p = self.dir.0.join("fake-saidso");
            fs::write(&p, "#!/bin/sh\nread -r l\necho \"saw $l in $(pwd)\"\nexit 2\n").unwrap();
            fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
            p
        }
    }

    /// Runs the plugin's hook command for `event` the way Claude Code does: in PowerShell on Windows (the case
    /// without Git Bash) and in sh elsewhere. Returns the exit code and stdout.
    fn run(&self, event: &str, bin: Option<&PathBuf>) -> (i32, String) {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("plugin");
        let cmd = plugin_command(event).replace("${CLAUDE_PLUGIN_ROOT}", &root.to_string_lossy());
        #[cfg(windows)]
        let (mut c, path) = {
            let sys = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
            let mut c = std::process::Command::new("powershell.exe");
            c.args(["-NoProfile", "-NonInteractive", "-Command", &cmd]);
            (c, format!(r"{sys}\System32;{sys}\System32\WindowsPowerShell\v1.0"))
        };
        #[cfg(not(windows))]
        let (mut c, path) = {
            let mut c = std::process::Command::new("sh");
            c.args(["-c", &cmd]);
            (c, "/usr/bin:/bin".to_string())
        };
        let home = self.dir.0.join("home");
        // A PATH without any real saidso, and settings only from this rig.
        c.env("PATH", path)
            .env("HOME", &home)
            .env("USERPROFILE", &home)
            .env("ProgramFiles", &self.dir.0)
            .env("CLAUDE_PROJECT_DIR", self.dir.0.join("proj"))
            .env_remove("SAIDSO_BIN");
        if let Some(b) = bin {
            c.env("SAIDSO_BIN", b);
        }
        c.stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped());
        let mut child = c.spawn().unwrap();
        {
            use std::io::Write;
            let mut stdin = child.stdin.take().unwrap();
            stdin.write_all(b"{\"hook_event_name\":\"PreToolUse\"}\n").unwrap();
        }
        let out = child.wait_with_output().unwrap();
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).trim().to_string(),
        )
    }
}

#[test]
fn plugin_hook_command_runs_saidso_and_keeps_its_exit_code() {
    let rig = HookRig::new("run");
    let bin = rig.fake_bin();
    let (code, out) = rig.run("PreToolUse", Some(&bin));
    assert_eq!(code, 2, "stdout: {out}");
    assert!(
        out.starts_with("saw {\"hook_event_name\":\"PreToolUse\"}"),
        "stdout: {out}"
    );
    // saidso runs from the project folder, not the plugin's scripts folder.
    assert!(out.ends_with("proj"), "stdout: {out}");
}

#[test]
fn plugin_hook_command_stays_idle_with_a_settings_install() {
    let rig = HookRig::new("idle");
    fs::write(
        rig.dir.0.join("home").join(".claude").join("settings.json"),
        r#"{"hooks":{"PreToolUse":[{"hooks":[{"type":"command","command":"C:\\Users\\a\\.saidso\\bin\\saidso.exe","args":["hook"]}]}]}}"#,
    )
    .unwrap();
    let bin = rig.fake_bin();
    assert_eq!(rig.run("PreToolUse", Some(&bin)), (0, String::new()));
}

#[test]
fn plugin_hook_command_ignores_the_plugins_own_settings_entry() {
    let rig = HookRig::new("own");
    fs::write(
        rig.dir.0.join("home").join(".claude").join("settings.json"),
        r#"{"enabledPlugins":{"saidso@saidso":true}}"#,
    )
    .unwrap();
    let bin = rig.fake_bin();
    assert_eq!(rig.run("PreToolUse", Some(&bin)).0, 2);
}

#[test]
fn plugin_hook_command_without_a_binary_explains_at_session_start_only() {
    let rig = HookRig::new("nobin");
    let (code, out) = rig.run("SessionStart", None);
    assert_eq!(code, 0);
    let v: Value = serde_json::from_str(&out).unwrap_or_else(|e| panic!("{e}: {out}"));
    assert!(v["systemMessage"].as_str().unwrap().contains("isn't installed"));
    assert_eq!(rig.run("PreToolUse", None), (0, String::new()));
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
