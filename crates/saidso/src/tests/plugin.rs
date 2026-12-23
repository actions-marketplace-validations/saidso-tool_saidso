//! The Claude Code plugin (`plugin/`).

use std::fs;
use std::path::PathBuf;

use serde_json::Value;

use crate::install::{HOOK_EVENTS, plugin_enabled};
use crate::test_support::*;

const PLUGIN_JSON: &str = include_str!("../../../../plugin/.claude-plugin/plugin.json");

const PLUGIN_HOOKS: &str = include_str!("../../../../plugin/hooks/hooks.json");

const MARKETPLACE_JSON: &str = include_str!("../../../../.claude-plugin/marketplace.json");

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

const HOOK_SH: &str = include_str!("../../../../plugin/scripts/saidso-hook");

const HOOK_CMD: &str = include_str!("../../../../plugin/scripts/saidso-hook.cmd");

/// The `{"systemMessage": ...}` line a hook script prints at session start when no binary is installed: a
/// heredoc line in the sh script, an `echo` with `^|` for `|` in the batch file.
fn install_message(script: &str, prefix: &str) -> String {
    let start = format!("{prefix}{{\"systemMessage\"");
    let line = script.lines().map(str::trim).find(|l| l.starts_with(&start)).unwrap();
    line[prefix.len()..].replace("^|", "|")
}

/// A folder laid out for running the plugin's hook command: a home, a project and an optional fake binary.
struct HookRig {
    dir: TempDir,
}

impl HookRig {
    fn new(name: &str) -> Self {
        let dir = TempDir::new(name);
        fs::create_dir_all(dir.path.join("home").join(".claude")).unwrap();
        fs::create_dir_all(dir.path.join("proj")).unwrap();
        HookRig { dir }
    }

    /// A fake saidso that echoes its stdin and current folder and exits 2, as saidso does when it blocks.
    fn fake_bin(&self) -> PathBuf {
        #[cfg(windows)]
        {
            let p = self.dir.path.join("fake-saidso.cmd");
            fs::write(&p, "@echo off\r\nset /p L=\r\necho saw %L% in %CD%\r\nexit /b 2\r\n").unwrap();
            p
        }
        #[cfg(not(windows))]
        {
            use std::os::unix::fs::PermissionsExt;
            let p = self.dir.path.join("fake-saidso");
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
        let home = self.dir.path.join("home");
        // A PATH without any real saidso, and settings only from this rig.
        c.env("PATH", path)
            .env("HOME", &home)
            .env("USERPROFILE", &home)
            .env("ProgramFiles", &self.dir.path)
            .env("CLAUDE_PROJECT_DIR", self.dir.path.join("proj"))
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
        rig.dir.path.join("home").join(".claude").join("settings.json"),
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
        rig.dir.path.join("home").join(".claude").join("settings.json"),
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
    let f = tmp.path.join("settings.json");
    assert!(!plugin_enabled(&f));
    fs::write(&f, r#"{"enabledPlugins": {"other@x": true, "saidso@saidso": false}}"#).unwrap();
    assert!(!plugin_enabled(&f));
    fs::write(&f, r#"{"enabledPlugins": {"saidso@saidso": true}}"#).unwrap();
    assert!(plugin_enabled(&f));
    fs::write(&f, r#"{"enabledPlugins": {"saidso@my-fork": true}}"#).unwrap();
    assert!(plugin_enabled(&f));
}
