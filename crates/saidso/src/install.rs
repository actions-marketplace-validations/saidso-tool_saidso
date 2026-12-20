//! Claude Code hook installer and uninstaller (`saidso install`, `saidso uninstall`).
//!
//! Writes exec-form command hooks (`"type": "command"`, `"command": "<exe>"`, `"args": [...]`) into
//! `~/.claude/settings.json` (`--user`, default), `.claude/settings.json` (`--project`), or Claude Code's
//! managed settings (`--system`, needs admin rights), preserving all existing settings and third-party hooks.
//!
//! `--system` (round 40) puts the binary and `config.json` in admin-only folders and the hooks in managed settings,
//! so an agent running as the user can neither change saidso's settings nor remove its hooks. Findings stay in
//! each user's own `~/.saidso`.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use crate::agents::{Agent, sh_quote};
use crate::store::{Store, home_dir};

const SAIDSO: &str = "saidso";
pub const HOOK_EVENTS: &[&str] = &[
    "SessionStart",
    "UserPromptSubmit",
    "PreToolUse",
    "PostToolUse",
    "PostToolUseFailure",
    "Stop",
    "SessionEnd",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallScope {
    User,
    Project,
    System,
}

impl InstallScope {
    pub fn as_str(self) -> &'static str {
        match self {
            InstallScope::User => "user",
            InstallScope::Project => "project",
            InstallScope::System => "system",
        }
    }
}

/// Admin-only locations for a `--system` install.
pub struct SystemPaths {
    /// Claude Code's managed settings file (users can't override or disable its hooks).
    pub managed_settings: PathBuf,
    /// Folder holding saidso's `config.json`, `config.sig` and `allow.txt`.
    pub config_dir: PathBuf,
    /// Where the saidso binary is copied.
    pub bin: PathBuf,
}

pub fn system_paths() -> SystemPaths {
    if cfg!(windows) {
        let pf = std::env::var_os("ProgramFiles")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(r"C:\Program Files"));
        SystemPaths {
            managed_settings: pf.join("ClaudeCode").join("managed-settings.json"),
            config_dir: pf.join("saidso"),
            bin: pf.join("saidso").join("saidso.exe"),
        }
    } else if cfg!(target_os = "macos") {
        SystemPaths {
            managed_settings: PathBuf::from("/Library/Application Support/ClaudeCode/managed-settings.json"),
            config_dir: PathBuf::from("/Library/Application Support/saidso"),
            bin: PathBuf::from("/usr/local/bin/saidso"),
        }
    } else {
        SystemPaths {
            managed_settings: PathBuf::from("/etc/claude-code/managed-settings.json"),
            config_dir: PathBuf::from("/etc/saidso"),
            bin: PathBuf::from("/usr/local/bin/saidso"),
        }
    }
}

/// The system config folder, if a `--system` install has written its config there.
pub fn installed_system_config_dir() -> Option<PathBuf> {
    let dir = system_paths().config_dir;
    dir.join("config.json").exists().then_some(dir)
}

/// Copies the running binary to the system location (needs admin rights).
pub fn install_system_binary(dest: &Path) -> Result<PathBuf, String> {
    let cur = std::env::current_exe().map_err(|e| format!("could not locate current saidso executable: {e}"))?;
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| admin_hint(parent, &e))?;
    }
    let same = fs::canonicalize(&cur)
        .ok()
        .zip(fs::canonicalize(dest).ok())
        .is_some_and(|(a, b)| a == b);
    if !same {
        fs::copy(&cur, dest).map_err(|e| admin_hint(dest, &e))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(dest, fs::Permissions::from_mode(0o755));
        }
    }
    Ok(dest.to_path_buf())
}

pub fn admin_hint(path: &Path, e: &std::io::Error) -> String {
    if e.kind() == std::io::ErrorKind::PermissionDenied {
        format!(
            "no permission to write {} — a --system install needs an administrator terminal (Windows) or sudo",
            path.display()
        )
    } else {
        format!("could not write {}: {e}", path.display())
    }
}

pub fn resolve_settings_path(scope: InstallScope, explicit: Option<&Path>, cwd: &Path) -> Result<PathBuf, String> {
    if let Some(p) = explicit {
        return Ok(p.to_path_buf());
    }
    match scope {
        InstallScope::User => {
            let home = home_dir()
                .ok_or_else(|| "could not determine home directory (HOME / USERPROFILE not set)".to_string())?;
            Ok(home.join(".claude").join("settings.json"))
        }
        InstallScope::Project => Ok(cwd.join(".claude").join("settings.json")),
        InstallScope::System => Ok(system_paths().managed_settings),
    }
}

/// Copies the running `saidso` binary into `<data-dir>/bin/saidso[.exe]` unless `copy_bin` is false
/// or the running binary is already at that destination.
pub fn prepare_installed_binary(store: &Store, copy_bin: bool) -> Result<PathBuf, String> {
    let cur = std::env::current_exe().map_err(|e| format!("could not locate current saidso executable: {e}"))?;
    if !copy_bin {
        return Ok(cur);
    }
    let bin_dir = store.root().join("bin");
    fs::create_dir_all(&bin_dir).map_err(|e| format!("could not create {}: {e}", bin_dir.display()))?;
    let exe_name = if cfg!(windows) { "saidso.exe" } else { "saidso" };
    let dest = bin_dir.join(exe_name);

    let same = fs::canonicalize(&cur)
        .ok()
        .zip(fs::canonicalize(&dest).ok())
        .is_some_and(|(a, b)| a == b);
    if !same {
        fs::copy(&cur, &dest).map_err(|e| format!("could not copy {} to {}: {e}", cur.display(), dest.display()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&dest, fs::Permissions::from_mode(0o755));
        }
    }
    Ok(dest)
}

/// Creates the data folder and writes (and signs) config.json, unless it changed outside the CLI.
pub fn ensure_signed_config(store: &Store) -> Result<(), String> {
    store
        .ensure_dirs()
        .map_err(|e| format!("could not initialize {}: {e}", store.root().display()))?;

    // Write (and sign) config.json, unless it changed outside the CLI: re-signing would accept that change unseen.
    if matches!(store.config_integrity(), crate::store::ConfigIntegrity::Changed(_)) {
        eprintln!(
            "saidso: warning: the settings in {} changed outside the saidso CLI and were left as they are; \
             review them with `saidso config show`, then run `saidso config accept`.",
            store.config_dir().display()
        );
    } else {
        let cfg = store.load_config();
        store
            .save_config(&cfg)
            .map_err(|e| admin_hint(&store.config_dir().join("config.json"), &e))?;
    }
    Ok(())
}

pub fn install_hooks(store: &Store, settings_path: &Path, exe_path: &Path, scope: InstallScope) -> Result<(), String> {
    ensure_signed_config(store)?;
    let mut root = read_settings_object(settings_path)?;
    let hooks_val = root
        .entry("hooks".to_string())
        .or_insert_with(|| Value::Object(Map::new()));
    let hooks_obj = hooks_val
        .as_object_mut()
        .ok_or_else(|| format!("{}: `hooks` field is not a JSON object", settings_path.display()))?;

    let exe_str = exe_path.to_string_lossy().to_string();
    let data_str = store.root().to_string_lossy().to_string();
    // A system install serves every user: each keeps findings in their own ~/.saidso, and the hook reads the
    // admin-only config folder.
    let handler = if scope == InstallScope::System {
        json!({
            "type": "command",
            "command": exe_str,
            "args": ["hook", "--config-dir", store.config_dir().to_string_lossy()],
        })
    } else {
        json!({
            "type": "command",
            "command": exe_str,
            "args": ["hook", "--data-dir", data_str],
        })
    };

    for &event in HOOK_EVENTS {
        let groups_val = hooks_obj
            .entry(event.to_string())
            .or_insert_with(|| Value::Array(Vec::new()));
        let groups = groups_val
            .as_array_mut()
            .ok_or_else(|| format!("{}: `hooks.{event}` is not a JSON array", settings_path.display()))?;
        strip_saidso_from_groups(groups);
        groups.push(json!({
            "hooks": [handler.clone()]
        }));
    }

    write_settings_object(settings_path, &root)?;
    store.record_lifecycle("installed", Some(scope.as_str()), None);
    Ok(())
}

pub fn uninstall_hooks(store: &Store, settings_path: &Path, scope: InstallScope) -> Result<bool, String> {
    if !settings_path.exists() {
        return Ok(false);
    }
    let mut root = read_settings_object(settings_path)?;
    let removed_any = strip_hook_entries(&mut root, strip_saidso_from_groups);
    if removed_any {
        write_settings_object(settings_path, &root)?;
        store.record_lifecycle("uninstalled", Some(scope.as_str()), None);
    }
    Ok(removed_any)
}

pub fn check_hooks_installed(settings_path: &Path) -> usize {
    count_hooks(settings_path, HOOK_EVENTS, group_has_saidso)
}

/// Whether a Claude Code settings file enables the saidso plugin (`"enabledPlugins": {"saidso@<marketplace>": true}`).
pub fn plugin_enabled(settings_path: &Path) -> bool {
    read_settings_object(settings_path).is_ok_and(|root| {
        root.get("enabledPlugins").and_then(Value::as_object).is_some_and(|p| {
            p.iter()
                .any(|(k, v)| k.starts_with("saidso@") && v.as_bool() == Some(true))
        })
    })
}

/// The Claude Code settings files that can enable the plugin: user, project and project-local.
pub fn plugin_settings_paths(cwd: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Ok(p) = resolve_settings_path(InstallScope::User, None, cwd) {
        out.push(p);
    }
    out.push(cwd.join(".claude").join("settings.json"));
    out.push(cwd.join(".claude").join("settings.local.json"));
    out.dedup();
    out
}

/// The binary the plugin's hook script runs: `$SAIDSO_BIN`, else `<data-dir>/bin/saidso[.exe]`. (The script also
/// tries `saidso` on PATH.)
pub fn plugin_binary(store: &Store) -> PathBuf {
    if let Some(p) = std::env::var_os("SAIDSO_BIN").filter(|p| !p.is_empty()) {
        return PathBuf::from(p);
    }
    let bin_dir = store.root().join("bin");
    let unix = bin_dir.join(SAIDSO);
    if unix.is_file() {
        unix
    } else {
        bin_dir.join(format!("{SAIDSO}.exe"))
    }
}

/// How many of `events` in a hooks file have an entry that `has_saidso` recognises.
fn count_hooks(hooks_path: &Path, events: &[&str], has_saidso: fn(&Value) -> bool) -> usize {
    let Ok(root) = read_settings_object(hooks_path) else {
        return 0;
    };
    let Some(hooks_obj) = root.get("hooks").and_then(Value::as_object) else {
        return 0;
    };
    events
        .iter()
        .filter(|&&ev| {
            hooks_obj
                .get(ev)
                .and_then(Value::as_array)
                .is_some_and(|a| a.iter().any(has_saidso))
        })
        .count()
}

/// Runs `strip` over each event's entries in a hooks file's root, dropping events (and `hooks`) left empty.
/// Returns whether anything was removed.
fn strip_hook_entries(root: &mut Map<String, Value>, strip: impl Fn(&mut Vec<Value>) -> bool) -> bool {
    let mut removed = false;
    if let Some(hooks_obj) = root.get_mut("hooks").and_then(Value::as_object_mut) {
        for entries in hooks_obj.values_mut().filter_map(Value::as_array_mut) {
            removed |= strip(entries);
        }
        hooks_obj.retain(|_, v| v.as_array().is_none_or(|a| !a.is_empty()));
        if hooks_obj.is_empty() {
            root.remove("hooks");
        }
    }
    removed
}

fn read_settings_object(path: &Path) -> Result<Map<String, Value>, String> {
    if !path.exists() {
        return Ok(Map::new());
    }
    let text = fs::read_to_string(path).map_err(|e| format!("could not read {}: {e}", path.display()))?;
    let text = text.trim_start_matches('\u{feff}');
    if text.trim().is_empty() {
        return Ok(Map::new());
    }
    let val: Value =
        serde_json::from_str(text).map_err(|e| format!("{} does not contain valid JSON: {e}", path.display()))?;
    match val {
        Value::Object(map) => Ok(map),
        _ => Err(format!("{}: top-level JSON value must be an object", path.display())),
    }
}

fn write_settings_object(path: &Path, root: &Map<String, Value>) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| admin_hint(parent, &e))?;
    }
    let pretty = serde_json::to_string_pretty(&Value::Object(root.clone()))
        .map_err(|e| format!("JSON serialization error: {e}"))?;
    // Atomic: a crash mid-write must never truncate the user's Claude Code settings.
    crate::store::atomic_write(path, &format!("{pretty}\n")).map_err(|e| admin_hint(path, &e))
}

fn strip_saidso_from_groups(groups: &mut Vec<Value>) -> bool {
    let mut removed = false;
    groups.retain_mut(|group| {
        let Some(obj) = group.as_object_mut() else {
            return true;
        };
        let Some(arr) = obj.get_mut("hooks").and_then(Value::as_array_mut) else {
            return true;
        };
        let before = arr.len();
        arr.retain(|h| !is_saidso_handler(h));
        if arr.len() < before {
            removed = true;
        }
        !arr.is_empty()
    });
    removed
}

fn group_has_saidso(group: &Value) -> bool {
    group
        .get("hooks")
        .and_then(Value::as_array)
        .is_some_and(|arr| arr.iter().any(is_saidso_handler))
}

fn is_saidso_handler(handler: &Value) -> bool {
    let Some(cmd) = handler.get("command").and_then(Value::as_str) else {
        return false;
    };
    // A whole command line (Codex): saidso's binary followed by `hook`.
    if let Some((first, rest)) = split_first_word(cmd)
        && rest.trim_start().starts_with("hook")
        && file_name_lower(first).contains(SAIDSO)
    {
        return true;
    }
    let base = file_name_lower(cmd);
    let names = [SAIDSO];
    if names.iter().any(|n| {
        base == *n || base == format!("{n}.exe") || base == format!("{n}-hook") || base == format!("{n}-hook.exe")
    }) {
        return true;
    }
    names.iter().any(|n| cmd.contains(n))
        && handler
            .get("args")
            .and_then(Value::as_array)
            .and_then(|a| a.first())
            .and_then(Value::as_str)
            == Some("hook")
}

/// The last part of a path (either separator), lowercased.
fn file_name_lower(path: &str) -> String {
    path.rsplit(['/', '\\']).next().unwrap_or(path).to_ascii_lowercase()
}

/// The first word of a command line (a double-quoted path counts as one word) and the rest.
fn split_first_word(cmd: &str) -> Option<(&str, &str)> {
    let cmd = cmd.trim_start();
    if let Some(q) = cmd.strip_prefix('"') {
        let end = q.find('"')?;
        return Some((&q[..end], &q[end + 1..]));
    }
    let end = cmd.find(char::is_whitespace)?;
    Some((&cmd[..end], &cmd[end..]))
}

// ---------------------------------------------------------------------------------------------------------------
// M4: Codex, Copilot and Cursor
// ---------------------------------------------------------------------------------------------------------------

/// The Codex hook events saidso uses (Codex has no PostToolUseFailure: failed commands also reach PostToolUse).
pub const CODEX_HOOK_EVENTS: &[&str] = &[
    "SessionStart",
    "UserPromptSubmit",
    "PreToolUse",
    "PostToolUse",
    "Stop",
    "SessionEnd",
];

/// The events saidso hooks in Copilot (VS Code-compatible names, which give snake_case fields). Failed tool calls
/// come in their own event (`postToolUseFailure`).
pub const COPILOT_HOOK_EVENTS: &[&str] = &[
    "SessionStart",
    "UserPromptSubmit",
    "PreToolUse",
    "PostToolUse",
    "PostToolUseFailure",
    "Stop",
    "SessionEnd",
];

/// The events saidso hooks in Cursor (its own hooks.json names).
pub const CURSOR_HOOK_EVENTS: &[&str] = &[
    "sessionStart",
    "beforeSubmitPrompt",
    "preToolUse",
    "postToolUse",
    "postToolUseFailure",
    "afterAgentResponse",
    "stop",
    "sessionEnd",
];

/// The hook events saidso installs for `agent`.
pub fn agent_hook_events(agent: Agent) -> &'static [&'static str] {
    match agent {
        Agent::Claude => HOOK_EVENTS,
        Agent::Codex => CODEX_HOOK_EVENTS,
        Agent::Copilot => COPILOT_HOOK_EVENTS,
        Agent::Cursor => CURSOR_HOOK_EVENTS,
    }
}

/// The hooks file for `agent` (`explicit` when given):
/// - Codex: `$CODEX_HOME/hooks.json` (default `~/.codex`) for `--user`, `.codex/hooks.json` for `--project`;
/// - Copilot: saidso's own `~/.copilot/hooks/saidso.json` (`$COPILOT_HOME/hooks`), `.github/hooks/saidso.json`;
///   Copilot loads every JSON file in those folders;
/// - Cursor: `~/.cursor/hooks.json`, `.cursor/hooks.json`;
/// - Claude Code: its settings file.
pub fn agent_hooks_path(
    agent: Agent,
    scope: InstallScope,
    explicit: Option<&Path>,
    cwd: &Path,
) -> Result<PathBuf, String> {
    if let Some(p) = explicit {
        return Ok(p.to_path_buf());
    }
    let (home_env, home_sub, user_file, project_file): (Option<&str>, &str, &[&str], &[&str]) = match agent {
        Agent::Claude => return resolve_settings_path(scope, None, cwd),
        Agent::Codex => (Some("CODEX_HOME"), ".codex", &["hooks.json"], &[".codex", "hooks.json"]),
        Agent::Copilot => (
            Some("COPILOT_HOME"),
            ".copilot",
            &["hooks", "saidso.json"],
            &[".github", "hooks", "saidso.json"],
        ),
        Agent::Cursor => (None, ".cursor", &["hooks.json"], &[".cursor", "hooks.json"]),
    };
    let base = match scope {
        InstallScope::User => home_env
            .and_then(std::env::var_os)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| home_dir().map(|h| h.join(home_sub)))
            .ok_or("could not find your home folder; pass --hooks-file <path>")?,
        InstallScope::Project => cwd.to_path_buf(),
        InstallScope::System => {
            return Err(format!(
                "a --system install isn't available for {} yet; use --user or --project",
                agent.display()
            ));
        }
    };
    let rel = if scope == InstallScope::User {
        user_file
    } else {
        project_file
    };
    Ok(rel.iter().fold(base, |p, part| p.join(part)))
}

/// Adds saidso's hooks to `agent`'s hooks file (Claude Code has its own install, with scopes).
pub fn install_agent_hooks(agent: Agent, store: &Store, hooks_path: &Path, exe_path: &Path) -> Result<(), String> {
    match agent {
        Agent::Claude => Err("Claude Code uses `saidso install` without --agent".into()),
        // Codex reads Claude Code's grouped format.
        Agent::Codex => upsert_hook_entries(
            store,
            agent,
            hooks_path,
            strip_saidso_from_groups,
            |_| json!({"hooks": [{"type": "command", "command": agent_command_line(store, exe_path, agent, None)}]}),
        ),
        Agent::Cursor => upsert_hook_entries(
            store,
            agent,
            hooks_path,
            |entries| strip_agent_entries(entries, Agent::Cursor),
            |event| json!({"command": agent_command_line(store, exe_path, agent, Some(event))}),
        ),
        Agent::Copilot => install_copilot_hooks(store, hooks_path, exe_path),
    }
}

/// Removes saidso's hooks from `agent`'s hooks file, keeping everything else; Copilot's file of saidso's own goes
/// when nothing else is left in it.
pub fn uninstall_agent_hooks(agent: Agent, store: &Store, hooks_path: &Path) -> Result<bool, String> {
    let strip: fn(&mut Vec<Value>) -> bool = match agent {
        Agent::Claude | Agent::Codex => strip_saidso_from_groups,
        Agent::Copilot => |entries| strip_agent_entries(entries, Agent::Copilot),
        Agent::Cursor => |entries| strip_agent_entries(entries, Agent::Cursor),
    };
    if !hooks_path.exists() {
        return Ok(false);
    }
    let mut root = read_settings_object(hooks_path)?;
    if !strip_hook_entries(&mut root, strip) {
        return Ok(false);
    }
    let only_version = root.keys().all(|k| k == "version");
    if agent == Agent::Copilot && only_version {
        fs::remove_file(hooks_path).map_err(|e| format!("could not remove {}: {e}", hooks_path.display()))?;
    } else {
        write_settings_object(hooks_path, &root)?;
    }
    store.record_lifecycle("uninstalled", Some(agent.id()), None);
    Ok(true)
}

/// The saidso binaries that `agent`'s hooks in `hooks_path` run, each once, in file order (`saidso doctor`).
pub fn hook_binaries(agent: Agent, hooks_path: &Path) -> Vec<String> {
    let Ok(root) = read_settings_object(hooks_path) else {
        return Vec::new();
    };
    let Some(hooks) = root.get("hooks").and_then(Value::as_object) else {
        return Vec::new();
    };
    let mut out: Vec<String> = Vec::new();
    for entry in hooks.values().filter_map(Value::as_array).flatten() {
        let handlers: Vec<&Value> = match agent {
            // Claude Code and Codex group handlers under `hooks`.
            Agent::Claude | Agent::Codex => entry
                .get("hooks")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter(|h| is_saidso_handler(h))
                .collect(),
            _ if agent_entry_is_saidso(entry, agent) => vec![entry],
            _ => Vec::new(),
        };
        for bin in handlers.into_iter().filter_map(handler_binary) {
            if !out.contains(&bin) {
                out.push(bin);
            }
        }
    }
    out
}

/// The program a hook handler runs: `command` when the arguments are separate (`args`), else the first word of its
/// command line (`'path'` as written for sh and PowerShell, `"path"`, or a bare word).
fn handler_binary(h: &Value) -> Option<String> {
    let cmd = ["command", "bash", "powershell"]
        .iter()
        .find_map(|k| h.get(*k).and_then(Value::as_str))?;
    if h.get("args").is_some() {
        return Some(cmd.to_string());
    }
    let cmd = cmd.trim_start();
    let cmd = cmd.strip_prefix("& ").unwrap_or(cmd).trim_start();
    if let Some(q) = cmd.strip_prefix('\'') {
        return q.split('\'').next().map(str::to_string);
    }
    split_first_word(cmd).map(|(first, _)| first.to_string())
}

/// How many of `agent`'s hook events in `hooks_path` run saidso.
pub fn check_agent_hooks_installed(agent: Agent, hooks_path: &Path) -> usize {
    let has_saidso: fn(&Value) -> bool = match agent {
        Agent::Claude | Agent::Codex => group_has_saidso,
        Agent::Copilot => |e| agent_entry_is_saidso(e, Agent::Copilot),
        Agent::Cursor => |e| agent_entry_is_saidso(e, Agent::Cursor),
    };
    count_hooks(hooks_path, agent_hook_events(agent), has_saidso)
}

/// Adds one saidso entry per event (from `entry`) to a hooks file, after `strip` removes earlier ones; everything
/// else in the file is kept.
fn upsert_hook_entries(
    store: &Store,
    agent: Agent,
    hooks_path: &Path,
    strip: impl Fn(&mut Vec<Value>) -> bool,
    entry: impl Fn(&str) -> Value,
) -> Result<(), String> {
    ensure_signed_config(store)?;
    let mut root = read_settings_object(hooks_path)?;
    if agent == Agent::Cursor {
        root.entry("version".to_string()).or_insert(json!(1));
    }
    let hooks_obj = root
        .entry("hooks".to_string())
        .or_insert_with(|| Value::Object(Map::new()))
        .as_object_mut()
        .ok_or_else(|| format!("{}: `hooks` field is not a JSON object", hooks_path.display()))?;
    for &event in agent_hook_events(agent) {
        let entries = hooks_obj
            .entry(event.to_string())
            .or_insert_with(|| Value::Array(Vec::new()))
            .as_array_mut()
            .ok_or_else(|| format!("{}: `hooks.{event}` is not a JSON array", hooks_path.display()))?;
        strip(entries);
        entries.push(entry(event));
    }
    write_settings_object(hooks_path, &root)?;
    store.record_lifecycle("installed", Some(agent.id()), None);
    Ok(())
}

/// Writes saidso's Copilot hooks file. saidso owns the file; one that holds other hooks is left alone.
fn install_copilot_hooks(store: &Store, hooks_path: &Path, exe_path: &Path) -> Result<(), String> {
    let foreign = read_settings_object(hooks_path)?
        .get("hooks")
        .and_then(Value::as_object)
        .is_some_and(|h| {
            h.values()
                .filter_map(Value::as_array)
                .flatten()
                .any(|e| !agent_entry_is_saidso(e, Agent::Copilot))
        });
    if foreign {
        return Err(format!(
            "{} holds other hooks; saidso writes a file of its own (Copilot loads every file in that folder), \
             so pass --hooks-file with a new file name such as saidso.json",
            hooks_path.display()
        ));
    }
    ensure_signed_config(store)?;
    let exe = exe_path.to_string_lossy().to_string();
    let mut hooks = Map::new();
    for &event in COPILOT_HOOK_EVENTS {
        let words: Vec<String> = std::iter::once(exe.clone())
            .chain(agent_hook_args(store, Agent::Copilot, Some(event)))
            .collect();
        let bash = words.iter().map(|w| sh_quote(w)).collect::<Vec<_>>().join(" ");
        let ps = format!("& {}", words.iter().map(|w| ps_word(w)).collect::<Vec<_>>().join(" "));
        // The stop hook may wait for the local missing-scope judge (25 s) after reading the diff.
        let timeout = if event == "Stop" { 60 } else { 30 };
        hooks.insert(
            event.to_string(),
            json!([{"type": "command", "bash": bash, "powershell": ps, "timeoutSec": timeout}]),
        );
    }
    let mut root = Map::new();
    root.insert("version".into(), json!(1));
    root.insert("hooks".into(), Value::Object(hooks));
    write_settings_object(hooks_path, &root)?;
    store.record_lifecycle("installed", Some(Agent::Copilot.id()), None);
    Ok(())
}

/// Whether a flat hook entry (Copilot's `bash`/`powershell`/`command`, Cursor's `command`) runs saidso for `agent`.
fn agent_entry_is_saidso(h: &Value, agent: Agent) -> bool {
    ["bash", "powershell", "command"]
        .iter()
        .filter_map(|k| h.get(*k).and_then(Value::as_str))
        .any(|c| c.contains("--agent") && c.contains(agent.id()) && c.contains(SAIDSO))
}

fn strip_agent_entries(entries: &mut Vec<Value>, agent: Agent) -> bool {
    let before = entries.len();
    entries.retain(|e| !agent_entry_is_saidso(e, agent));
    entries.len() < before
}

/// The arguments after saidso's binary in another agent's hook command. `--config-dir` is passed when the settings
/// live apart from the findings (a `--system` install), so the hook reads the settings the CLI signs.
fn agent_hook_args(store: &Store, agent: Agent, event: Option<&str>) -> Vec<String> {
    let mut args = vec!["hook".to_string(), "--agent".into(), agent.id().into()];
    if let Some(e) = event {
        args.extend(["--event".into(), e.into()]);
    }
    args.extend(["--data-dir".into(), store.root().to_string_lossy().to_string()]);
    if store.config_dir() != store.root() {
        args.extend(["--config-dir".into(), store.config_dir().to_string_lossy().to_string()]);
    }
    args
}

/// One command line for another agent's hook, for agents that run it through a shell they choose (Codex, Cursor).
fn agent_command_line(store: &Store, exe_path: &Path, agent: Agent, event: Option<&str>) -> String {
    std::iter::once(exe_path.to_string_lossy().to_string())
        .chain(agent_hook_args(store, agent, event))
        .map(|w| command_word(&w))
        .collect::<Vec<_>>()
        .join(" ")
}

/// A word for PowerShell: single-quoted, with `'` doubled.
fn ps_word(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

/// A path or argument as one word of a command line that `sh`, `cmd` and PowerShell all read the same way.
/// A word with a space can't be written so; on Windows its short (8.3) form is used when the volume has one.
fn command_word(word: &str) -> String {
    if !word.contains(char::is_whitespace) {
        return word.to_string();
    }
    if cfg!(windows)
        && let Some(short) = windows_short_path(word)
        && !short.contains(char::is_whitespace)
    {
        return short;
    }
    format!("\"{word}\"")
}

/// The 8.3 form of an existing Windows path (`C:\Users\JANEDO~1\...`), from `cmd`'s `%~s` expansion.
fn windows_short_path(path: &str) -> Option<String> {
    if !Path::new(path).exists() || path.contains('"') {
        return None;
    }
    let out = std::process::Command::new("cmd")
        .args(["/d", "/c", &format!("for %I in (\"{path}\") do @echo %~sI")])
        .output()
        .ok()?;
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (out.status.success() && !s.is_empty()).then_some(s)
}
