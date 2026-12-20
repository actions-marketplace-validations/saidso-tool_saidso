//! `saidso doctor`: checks that saidso's hooks are installed, run the same version as this CLI, and answer.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::agents::Agent;
use crate::install::{self, InstallScope, system_paths};
use crate::store::{ConfigIntegrity, Store};

/// How long a hook may take to answer a test event before it counts as hung.
const DRY_RUN_TIMEOUT: Duration = Duration::from_secs(10);
/// Slower than this, every tool call the agent makes waits noticeably.
const SLOW_HOOK: Duration = Duration::from_secs(2);

#[derive(Default)]
struct Report {
    problems: usize,
    warnings: usize,
}

impl Report {
    fn ok(&self, msg: &str) {
        println!("  OK    {msg}");
    }
    fn warn(&mut self, msg: &str) {
        self.warnings += 1;
        println!("  WARN  {msg}");
    }
    fn fail(&mut self, msg: &str) {
        self.problems += 1;
        println!("  FAIL  {msg}");
    }
    fn note(&self, msg: &str) {
        println!("  NOTE  {msg}");
    }
}

/// One hooks file saidso may be installed in, and the command that (re)installs it there.
struct Location {
    agent: Agent,
    label: String,
    path: PathBuf,
    fix: String,
}

fn locations(cwd: &Path) -> Vec<Location> {
    let mut out: Vec<Location> = Vec::new();
    let mut push = |agent: Agent, scope: &str, path: PathBuf, fix: String| {
        if !out.iter().any(|l| l.path == path) {
            out.push(Location {
                agent,
                label: format!("{} hooks ({scope})", agent.display()),
                path,
                fix,
            });
        }
    };
    if let Ok(p) = install::resolve_settings_path(InstallScope::User, None, cwd) {
        push(Agent::Claude, "user", p, "saidso install".into());
    }
    push(
        Agent::Claude,
        "system",
        system_paths().managed_settings,
        "saidso install --system (as administrator)".into(),
    );
    if let Ok(p) = install::resolve_settings_path(InstallScope::Project, None, cwd) {
        push(Agent::Claude, "project", p, "saidso install --project".into());
    }
    for agent in [Agent::Codex, Agent::Copilot, Agent::Cursor] {
        for (scope, flag) in [(InstallScope::User, ""), (InstallScope::Project, " --project")] {
            if let Ok(p) = install::agent_hooks_path(agent, scope, None, cwd) {
                push(
                    agent,
                    scope.as_str(),
                    p,
                    format!("saidso install --agent {}{flag}", agent.id()),
                );
            }
        }
    }
    out
}

pub(crate) fn run(store: &Store) -> Result<(), String> {
    let cli_version = env!("CARGO_PKG_VERSION");
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let mut r = Report::default();
    println!("saidso doctor (this CLI is saidso {cli_version})");

    let cfg = store.load_config();
    if cfg.muted {
        r.warn("saidso is muted: hooks run but report nothing (`saidso unmute` to turn it back on)");
    }
    match store.config_integrity() {
        ConfigIntegrity::Ok => r.ok(&format!(
            "settings in {} are unchanged since the saidso CLI wrote them",
            store.config_dir().display()
        )),
        ConfigIntegrity::Legacy => r.warn(
            "settings use the older unkeyed checksum, which anyone can recompute; run `saidso install` to switch to \
             the keyed check",
        ),
        ConfigIntegrity::Unsigned => r.warn("settings have no tamper check yet (any `saidso block/allow/mute` adds one)"),
        ConfigIntegrity::Changed(_) => r.fail(
            "settings were CHANGED outside the saidso CLI; review them (`saidso config show`), then `saidso config accept`",
        ),
    }

    let mut checked: Vec<String> = Vec::new();
    let mut installed_any = false;
    let mut codex_installed = false;
    let mut claude_settings_hooks = false;
    for loc in locations(&cwd) {
        let n = install::check_agent_hooks_installed(loc.agent, &loc.path);
        if n == 0 {
            continue;
        }
        installed_any = true;
        codex_installed |= loc.agent == Agent::Codex;
        claude_settings_hooks |= loc.agent == Agent::Claude;
        let total = install::agent_hook_events(loc.agent).len();
        let where_ = format!("{}: {n}/{total} events in {}", loc.label, loc.path.display());
        if n < total {
            r.fail(&format!("{where_}; some events are missing, run `{}`", loc.fix));
        } else {
            r.ok(&where_);
        }
        for bin in install::hook_binaries(loc.agent, &loc.path) {
            if checked.contains(&bin) {
                continue;
            }
            checked.push(bin.clone());
            check_binary(&mut r, Path::new(&bin), cli_version, &loc.fix);
        }
    }

    // The Claude Code plugin: its hook script runs <data-dir>/bin/saidso, unless saidso's hooks are also in settings.
    if let Some(settings) = install::plugin_settings_paths(&cwd)
        .into_iter()
        .find(|p| install::plugin_enabled(p))
    {
        installed_any = true;
        if claude_settings_hooks {
            r.note(&format!(
                "the saidso Claude Code plugin is enabled in {}, but stays idle while saidso's hooks are in Claude \
                 Code settings (checked above), so nothing runs twice",
                settings.display()
            ));
        } else {
            r.ok(&format!("Claude Code plugin: enabled in {}", settings.display()));
            let bin = install::plugin_binary(store);
            if checked.contains(&bin.to_string_lossy().to_string()) {
                // Already checked through another agent's hooks.
            } else if bin.is_file() {
                check_binary(&mut r, &bin, cli_version, "the installer with --no-hooks");
            } else {
                r.fail(&format!(
                    "the plugin's hook script can't find the saidso binary at {}; run the installer with \
                     --no-hooks (see the README), or set SAIDSO_BIN",
                    bin.display()
                ));
            }
        }
    }

    if !installed_any {
        r.fail("saidso's hooks aren't installed for any agent; run `saidso install` (or `saidso install --agent all`)");
    }
    if codex_installed {
        r.note("Codex runs new or changed hooks only after you approve them in `/hooks`; saidso can't check that.");
    }

    println!();
    match (r.problems, r.warnings) {
        (0, 0) => {
            println!("No problems found.");
            Ok(())
        }
        (0, w) => {
            println!("No problems found ({w} warning(s)).");
            Ok(())
        }
        (p, _) => Err(format!("{p} problem(s) found")),
    }
}

fn check_binary(r: &mut Report, bin: &Path, cli_version: &str, fix: &str) {
    let name = bin.display();
    if !bin.is_file() {
        r.fail(&format!("hook binary {name} does not exist; run `{fix}`"));
        return;
    }
    match binary_version(bin) {
        Ok(v) if v == cli_version => {}
        Ok(v) => r.fail(&format!(
            "hook binary {name} is saidso {v}, but this CLI is {cli_version}; run `{fix}` with the version you want"
        )),
        Err(e) => {
            r.fail(&format!("hook binary {name} did not report its version: {e}"));
            return;
        }
    }
    match dry_run(bin) {
        Ok(t) if t > SLOW_HOOK => r.warn(&format!(
            "hook binary {name} answered a test event in {} ms; each tool call waits that long",
            t.as_millis()
        )),
        Ok(t) => r.ok(&format!(
            "hook binary {name} answered a test event in {} ms",
            t.as_millis()
        )),
        Err(e) => r.fail(&format!("hook binary {name} failed a test event: {e}")),
    }
}

/// The version a saidso binary prints for `--version` (`saidso 0.4.0` → `0.4.0`).
pub(crate) fn binary_version(bin: &Path) -> Result<String, String> {
    let out = Command::new(bin)
        .arg("--version")
        .stdin(Stdio::null())
        .output()
        .map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&out.stdout);
    text.split_whitespace()
        .last()
        .filter(|v| out.status.success() && v.chars().next().is_some_and(|c| c.is_ascii_digit()))
        .map(str::to_string)
        .ok_or_else(|| format!("unexpected output `{}`", text.trim()))
}

/// Feeds the hook a session-start event with a throwaway findings folder, so nothing real is touched, and times it.
pub(crate) fn dry_run(bin: &Path) -> Result<Duration, String> {
    let tmp = std::env::temp_dir().join(format!("saidso-doctor-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    let result = dry_run_in(bin, &tmp);
    let _ = std::fs::remove_dir_all(&tmp);
    result
}

fn dry_run_in(bin: &Path, tmp: &Path) -> Result<Duration, String> {
    let event = serde_json::json!({
        "hook_event_name": "SessionStart",
        "session_id": "saidso-doctor",
        "cwd": tmp,
        "source": "startup",
    });
    let start = Instant::now();
    let mut child = Command::new(bin)
        .args(["hook", "--data-dir"])
        .arg(tmp.join("data"))
        .current_dir(tmp)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(event.to_string().as_bytes())
            .map_err(|e| e.to_string())?;
    }
    loop {
        if let Some(status) = child.try_wait().map_err(|e| e.to_string())? {
            let elapsed = start.elapsed();
            if status.success() {
                return Ok(elapsed);
            }
            let out = child.wait_with_output().map_err(|e| e.to_string())?;
            let err = String::from_utf8_lossy(&out.stderr);
            return Err(format!("exit code {:?}: {}", status.code(), err.trim()));
        }
        if start.elapsed() > DRY_RUN_TIMEOUT {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("no answer within {} s", DRY_RUN_TIMEOUT.as_secs()));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}
