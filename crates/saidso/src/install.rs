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

pub fn install_hooks(store: &Store, settings_path: &Path, exe_path: &Path, scope: InstallScope) -> Result<(), String> {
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
    let mut removed_any = false;

    if let Some(hooks_obj) = root.get_mut("hooks").and_then(Value::as_object_mut) {
        let events: Vec<String> = hooks_obj.keys().cloned().collect();
        for ev in events {
            if let Some(groups) = hooks_obj.get_mut(&ev).and_then(Value::as_array_mut)
                && strip_saidso_from_groups(groups)
            {
                removed_any = true;
            }
            if hooks_obj.get(&ev).and_then(Value::as_array).is_some_and(Vec::is_empty) {
                hooks_obj.remove(&ev);
            }
        }
        if hooks_obj.is_empty() {
            root.remove("hooks");
        }
    }

    if removed_any {
        write_settings_object(settings_path, &root)?;
        store.record_lifecycle("uninstalled", Some(scope.as_str()), None);
    }
    Ok(removed_any)
}

pub fn check_hooks_installed(settings_path: &Path) -> usize {
    let Ok(root) = read_settings_object(settings_path) else {
        return 0;
    };
    let Some(hooks_obj) = root.get("hooks").and_then(Value::as_object) else {
        return 0;
    };
    HOOK_EVENTS
        .iter()
        .filter(|&&ev| {
            hooks_obj
                .get(ev)
                .and_then(Value::as_array)
                .is_some_and(|groups| groups.iter().any(group_has_saidso))
        })
        .count()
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
    let norm = cmd.replace('\\', "/");
    let base = norm.rsplit('/').next().unwrap_or(&norm).to_ascii_lowercase();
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
