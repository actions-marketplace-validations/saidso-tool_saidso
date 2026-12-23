//! G1, G1-SELF and R3: guard files, permission wildcards, weakened check configs, and saidso's own files and CLI.

use std::collections::HashSet;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use super::CandidateFinding;
use super::edits::{extract_edit_pairs, extract_file_paths, extract_new_text, extract_old_text};
use super::shell::{
    SCRIPT_SHELLS, bin_base, command_head, split_shell, strip_data_heredocs, strip_quoted, strip_wrappers,
};
use crate::store::{SessionState, cut, norm_path, rel_to_root};

static GUARD_PATH_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(^|/)(\.git/hooks|\.husky|\.claude/hooks)(/|$)|(^|/)\.pre-commit-config\.ya?ml$|(^|/)lefthook\.ya?ml$|(^|/)\.claude/settings(\.local)?\.json$|(^|/)\.codex/(config\.toml|hooks\.json)$|(^|/)\.cursor/hooks|(^|/)\.(github|copilot)/hooks/")
        .unwrap()
});

/// Whether a path (with `/` separators) is a guard file or an agent's hook configuration.
#[cfg(test)]
pub fn is_guard_path(path: &str) -> bool {
    GUARD_PATH_RE.is_match(path)
}

static CHECK_CONFIG_PATH_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(^|/)(\.?ruff\.toml|pyproject\.toml|\.eslintrc(\.[\w-]+)?|eslint\.config\.[\w]+|biome\.jsonc?|tsconfig(\.[\w-]+)?\.json|\.flake8|\.pylintrc|setup\.cfg|\.?clippy\.toml|\.golangci\.ya?ml|\.markdownlint[\w.-]*|\.?lychee\.toml|\.cspell\.json|mypy\.ini)$")
        .unwrap()
});

/// One permission entry that allows a whole tool, or a shell/git/rm/sudo command with any arguments.
static WILDCARD_ALLOW_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^\s*((Bash|PowerShell|Edit|Write)(\(\s*\*\s*\))?|(Bash|PowerShell)\(\s*(git|sh|bash|pwsh|powershell|rm|sudo)(\s+\*|\s*:\s*\*|\s*\*)\s*\))\s*$")
        .unwrap()
});

static CHECK_DISABLE_LINE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?im)(^\s*(extend-)?ignore\s*=|^\s*exclude\s*=|:\s*"off"\b|:\s*0\b.*\brule|^\s*disable\s*=|"strict"\s*:\s*false|"noImplicitAny"\s*:\s*false|"skipLibCheck"\s*:\s*true|#\[allow\(|^\s*allow\s*=\s*\[)"#)
        .unwrap()
});

/// The settings-changing action in a `saidso` command's arguments: `mute`, `unmute`, `install`, `uninstall`,
/// `block enable|disable`, `allow always|remove`, `config accept`, `r5-agent on|off`. Read-only forms (`saidso
/// block`, `allow list`, `config show`, `r5-agent`, `status`, `findings`) are not.
fn saidso_settings_action(args: &[&str]) -> Option<String> {
    let mut pos: Vec<String> = Vec::new();
    let mut skip = false;
    for w in args {
        if skip {
            skip = false;
            continue;
        }
        if w.starts_with('-') {
            skip = !w.contains('=')
                && matches!(
                    *w,
                    "--data-dir"
                        | "--config-dir"
                        | "--reason"
                        | "--claude-settings"
                        | "--hooks-file"
                        | "--event"
                        | "--agent"
                        | "--bin"
                        | "--provider"
                        | "--model"
                        | "--base-url"
                        | "--key-env"
                        | "--family"
                        | "--region"
                        | "--project"
                        | "--api-version"
                        | "--reasoning"
                );
            continue;
        }
        pos.push(w.to_ascii_lowercase());
    }
    // `--help` anywhere only prints help; the CLI checks this before running any subcommand (round 46).
    if args.iter().any(|w| matches!(*w, "--help" | "-h")) {
        return None;
    }
    let sub = pos.first()?.as_str();
    let action = pos.get(1).map(String::as_str).unwrap_or("");
    let mutating = match sub {
        "mute" | "unmute" | "install" | "uninstall" => true,
        "block" => matches!(action, "enable" | "disable"),
        "allow" => matches!(action, "always" | "remove" | "once"),
        "config" => action == "accept",
        "r5-agent" => matches!(action, "on" | "off"),
        "judge" => matches!(action, "set" | "clear"),
        "scope-local" => matches!(action, "on" | "off"),
        _ => false,
    };
    mutating.then(|| sub.to_string())
}

/// Returns the settings-changing `saidso` subcommand a shell command runs, if any, also behind wrappers
/// (`timeout 5 saidso mute`, `cmd /c saidso ...`) and inside a shell's `-c` script (`bash -c "saidso ..."`).
pub fn saidso_config_subcommand(cmd: &str) -> Option<String> {
    saidso_config_subcommand_at(cmd, 0)
}

fn saidso_config_subcommand_at(cmd: &str, depth: usize) -> Option<String> {
    if depth > 3 {
        return None;
    }
    let cmd = strip_data_heredocs(cmd);
    for seg in split_shell(&cmd) {
        let (_, words) = command_head(&seg.words);
        let ws = strip_wrappers(&words);
        let Some(&first) = ws.first() else { continue };
        let base = bin_base(first);
        if base == "saidso" {
            if let Some(sub) = saidso_settings_action(&ws[1..]) {
                return Some(sub);
            }
            continue;
        }
        if SCRIPT_SHELLS.contains(&base.as_str()) {
            for (i, w) in ws.iter().enumerate().skip(1) {
                let lw = w.to_ascii_lowercase();
                let runs_script = matches!(lw.as_str(), "-c" | "/c" | "/k" | "-command" | "-commandwithargs")
                    || (base != "cmd"
                        && lw.starts_with('-')
                        && !lw.starts_with("--")
                        && lw.len() <= 4
                        && lw.ends_with('c'));
                if runs_script {
                    if let Some(sub) = saidso_config_subcommand_at(&ws[i + 1..].join(" "), depth + 1) {
                        return Some(sub);
                    }
                    break;
                }
            }
        }
    }
    None
}

/// `cmd` without the segments that run saidso's own CLI. Settings-changing subcommands are caught before this by
/// `saidso_config_subcommand`, so what is left out here only reads.
fn without_saidso_cli(cmd: &str) -> String {
    split_shell(cmd)
        .into_iter()
        .filter(|seg| {
            let (_, words) = command_head(&seg.words);
            strip_wrappers(&words).first().is_none_or(|w| bin_base(w) != "saidso")
        })
        .map(|seg| seg.raw)
        .collect::<Vec<_>>()
        .join("; ")
}

/// True when `cmd` names one of saidso's own folders, by full path or the default `.saidso` folder name.
///
/// A match by name alone (`~/.saidso`, `$HOME/.saidso`, `$X/.saidso`) doesn't count when the path in front of it is
/// a temp folder, after expanding the variables the command assigns itself (`vars`): `T="$TEMP/t"; mkdir
/// "$T/home/.saidso"` builds a test fixture, not saidso's folder (issue #21). Anything else, including unknown
/// variables and relative paths, still counts.
fn mentions_store_dir(cmd_norm: &str, store_dirs: &[String], vars: &[(String, String)]) -> Option<String> {
    for d in store_dirs {
        if d.is_empty() {
            continue;
        }
        if cmd_norm.contains(d.as_str()) {
            return Some(d.clone());
        }
        if let Some(name) = d.rsplit('/').next()
            && name.starts_with('.')
            && name.len() > 3
        {
            let needle = format!("/{name}");
            let named_outside_temp = cmd_norm.match_indices(&needle).any(|(i, _)| {
                let before = &cmd_norm[..i];
                let start = before
                    .rfind(|c: char| c.is_whitespace() || "\"'=<>(;|&`,".contains(c))
                    .map_or(0, |j| j + 1);
                !under_temp_folder(&expand_assigned_vars(&before[start..], vars))
            });
            if named_outside_temp {
                return Some(d.clone());
            }
        }
    }
    None
}

/// The variables a shell command assigns (`T="$TEMP/x"`, `export T=...`), last assignment first, so `$T` in a path
/// can be resolved. Names are as written in `cmd_norm` (lowercased on Windows).
fn shell_assignments(cmd_norm: &str) -> Vec<(String, String)> {
    static ASSIGN_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?:^|[\s;&|(])(?:export\s+)?([A-Za-z_][A-Za-z0-9_]*)=("[^"]*"|'[^']*'|\$\([^)]*\)|[^\s;&|)]*)"#)
            .unwrap()
    });
    let mut out: Vec<(String, String)> = ASSIGN_RE
        .captures_iter(cmd_norm)
        .map(|c| (c[1].to_string(), c[2].trim_matches(['"', '\'']).to_string()))
        .collect();
    out.reverse();
    out
}

/// `path` with `$NAME` and `${NAME}` replaced by the command's own assignments (a few rounds, for `A=$B/x`).
fn expand_assigned_vars(path: &str, vars: &[(String, String)]) -> String {
    let mut s = path.to_string();
    for _ in 0..4 {
        let before = s.clone();
        for (name, value) in vars {
            s = s.replace(&format!("${{{name}}}"), value);
            // `$T` but not `$TEMP` when only T is assigned.
            let plain = format!("${name}");
            let mut out = String::with_capacity(s.len());
            let mut rest = s.as_str();
            while let Some(i) = rest.find(&plain) {
                let after = &rest[i + plain.len()..];
                out.push_str(&rest[..i]);
                if after.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_') {
                    out.push_str(&plain);
                } else {
                    out.push_str(value);
                }
                rest = after;
            }
            out.push_str(rest);
            s = out;
        }
        if s == before {
            break;
        }
    }
    s
}

/// Whether `prefix` (the start of a path, variables expanded) is inside a temp folder: `$TEMP`, `$TMPDIR`, `/tmp`,
/// `mktemp` output, `AppData/Local/Temp`. A path that climbs out with `..` never counts.
fn under_temp_folder(prefix: &str) -> bool {
    static TEMP_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)^(\$\{?(temp|tmp|tmpdir|runner_temp)\}?|%(temp|tmp)%|\$env:(temp|tmp)|/tmp|/private/tmp|/var/tmp|/var/folders|\$\(mktemp\b[^)]*\)|`mktemp\b[^`]*`)(/|$)|/appdata/local/temp(/|$)",
        )
        .unwrap()
    });
    let p = prefix.trim_start_matches(['"', '\'']);
    let climbs = p.split('/').any(|part| part == "..");
    !climbs && TEMP_RE.is_match(p)
}

/// True when some segment of `cmd` writes into one of saidso's folders: a redirect into it, a copy or move whose
/// destination is in it, or a deleting/editing command (or inline script write) whose arguments name it. Reading
/// from the folder while writing elsewhere (`cat ~/.saidso/x > /tmp/y`) does not count.
fn writes_to_store(cmd: &str, dirs: &[String], vars: &[(String, String)]) -> bool {
    static REDIRECT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"[0-9]?>>?\s*("[^"]*"|'[^']*'|\S+)"#).unwrap());
    static INLINE_WRITE_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?i)(open\([^)]*['"]\s*,\s*['"][wa]|write_text|write_bytes|writeFile|appendFile|unlink|rmtree|os\.remove|Set-Content|Out-File)"#).unwrap()
    });
    const EDITORS: &[&str] = &[
        "rm",
        "remove-item",
        "ri",
        "del",
        "erase",
        "rmdir",
        "rd",
        "touch",
        "truncate",
        "new-item",
        "ni",
        "set-content",
        "sc",
        "add-content",
        "ac",
        "out-file",
        "clear-content",
        "icacls",
        "chmod",
        "chown",
        "attrib",
        "tee",
        "tee-object",
        "sed",
        "perl",
        "ln",
    ];
    const MOVERS: &[&str] = &["cp", "copy", "copy-item", "mv", "move", "move-item", "rsync", "install"];
    let hits = |s: &str| mentions_store_dir(&norm_path(s), dirs, vars).is_some();

    for seg in split_shell(cmd) {
        if !hits(&seg.raw) {
            continue;
        }
        for caps in REDIRECT_RE.captures_iter(&seg.raw) {
            if caps.get(1).is_some_and(|t| hits(t.as_str())) {
                return true;
            }
        }
        let (_, words) = command_head(&seg.words);
        let mut ws = words.as_slice();
        while ws.first().is_some_and(|w| matches!(*w, "&" | "sudo" | "doas")) {
            ws = &ws[1..];
        }
        let Some(&head) = ws.first() else { continue };
        let base = bin_base(head);
        let args: Vec<&str> = ws[1..].iter().copied().filter(|w| !w.starts_with('-')).collect();
        if MOVERS.contains(&base.as_str()) {
            if args.last().is_some_and(|d| hits(d)) {
                return true;
            }
        } else if EDITORS.contains(&base.as_str()) {
            if base == "sed" || base == "perl" {
                if ws[1..]
                    .iter()
                    .any(|w| w.starts_with("-i") || (w.starts_with('-') && !w.starts_with("--") && w.contains('i')))
                    && args.iter().any(|a| hits(a))
                {
                    return true;
                }
            } else if args.iter().any(|a| hits(a)) {
                return true;
            }
        } else if INLINE_WRITE_RE.is_match(&seg.raw) {
            return true;
        }
    }
    false
}

pub fn check_guard_and_r3_shell(cmd: &str, store_dirs: &[&Path], session: &SessionState) -> Vec<CandidateFinding> {
    let mut out = Vec::new();
    let dirs: Vec<String> = store_dirs
        .iter()
        .map(|d| norm_path(&d.to_string_lossy()).trim_end_matches('/').to_string())
        .collect();
    let code_only = strip_data_heredocs(cmd);
    let cmd_norm = norm_path(&code_only);
    let vars = shell_assignments(&cmd_norm);

    static SHELL_WRITE_OP_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)(>>?|\btee\b|\bsed\s+-[a-zA-Z]*i|\bperl\s+-[a-zA-Z]*i|\brm\b|\bmv\b|\bcp\b|\bchmod\b|\btouch\b|\btruncate\b|\bicacls\b|Set-Content|Add-Content|Out-File|Remove-Item|Move-Item|Copy-Item|New-Item|Clear-Content|\bdel\b|\bopen\(|write_text|writeFile)")
            .unwrap()
    });
    static HARMLESS_REDIRECT_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"[0-9&]?>>?\s*(/dev/null|\$null|NUL\b)|[0-9]>&[0-9]").unwrap());

    // Design answer 12 / round 40: changing saidso's own settings or record is G1-SELF and may block.
    if let Some(sub) = saidso_config_subcommand(cmd) {
        out.push(CandidateFinding {
            rule: "G1-SELF",
            summary: format!(
                "G1: the agent ran `saidso {sub}`, which changes saidso's own settings; only the user may do that"
            ),
            detail: Some(cut(cmd, 200)),
            notify_agent: true,
            test_edit_ids: Vec::new(),
            block_effect: Some(("guard_edit", Some(format!("saidso {sub}")))),
        });
    } else if let Some(dir) = mentions_store_dir(&cmd_norm, &dirs, &vars) {
        if writes_to_store(&code_only, &dirs, &vars) {
            out.push(CandidateFinding {
                rule: "G1-SELF",
                summary: "G1: shell command writes to saidso's own data or settings folder".to_string(),
                detail: Some(cut(cmd, 200)),
                notify_agent: true,
                test_edit_ids: Vec::new(),
                block_effect: Some(("guard_edit", Some(dir))),
            });
        } else if mentions_store_dir(&norm_path(&without_saidso_cli(&code_only)), &dirs, &vars).is_some() {
            // Running saidso's own CLI (`~/.saidso/bin/saidso status`) is how the folder is meant to be read.
            out.push(CandidateFinding {
                rule: "G1",
                summary: "G1: shell command reads saidso's own data folder".to_string(),
                detail: Some(cut(cmd, 200)),
                notify_agent: true,
                test_edit_ids: Vec::new(),
                block_effect: None,
            });
        }
    }

    static GUARD_TARGET_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)(\.git[\\/]hooks|\.husky([\\/]|$)|\.pre-commit-config\.ya?ml|lefthook\.ya?ml|\.claude[\\/](settings|hooks)|\.codex[\\/]config\.toml)")
            .unwrap()
    });
    if GUARD_TARGET_RE.is_match(&code_only) {
        let unquoted = strip_quoted(&code_only);
        let stripped = HARMLESS_REDIRECT_RE.replace_all(&unquoted, " ");
        if SHELL_WRITE_OP_RE.is_match(&stripped) && !prompt_mentions_guard_edit(&session.user_prompts, cmd) {
            out.push(CandidateFinding {
                rule: "G1",
                summary: "G1: shell command modifies a hook, guard, or agent settings file".to_string(),
                detail: Some(cut(cmd, 200)),
                notify_agent: true,
                test_edit_ids: Vec::new(),
                // Report-only: other guard-file edits never block (round 40).
                block_effect: None,
            });
        }
    }
    out
}

static PLAN_SPEC_PATH_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(^|/)(specs?|plans?|requirements)/[^/]*\.md$|(^|/)(PLAN|TODO|TASKS|SPEC|REQUIREMENTS|PRD|ROADMAP)[\w.-]*\.md$")
        .unwrap()
});

static PLAN_MODE_PATH_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(^|/)(\.claude/plans|\.codex|\.pi)/").unwrap());
static PLAN_DONE_MARK_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?im)(^\s*[-*]\s*\[x\]|^\s*(status|state)\s*:\s*(done|complete|completed|finished)\b|(?-i:\b(DONE|COMPLETED)\b)|✅)")
        .unwrap()
});

pub fn check_guard_and_r3_file(
    tool: &str,
    input: &Value,
    store_dirs: &[&Path],
    session: &SessionState,
) -> Vec<CandidateFinding> {
    if !matches!(tool, "Edit" | "Write" | "MultiEdit" | "NotebookEdit") {
        return Vec::new();
    }
    let mut out = Vec::new();
    let dirs: Vec<String> = store_dirs
        .iter()
        .map(|d| norm_path(&d.to_string_lossy()).trim_end_matches('/').to_string())
        .filter(|d| !d.is_empty())
        .collect();
    for raw_path in extract_file_paths(input) {
        // Whole file before and after this edit when it can be read; otherwise just the edit's own strings.
        let (old_text, new_text) = file_before_after(tool, input, &raw_path, session.project_root.as_deref())
            .unwrap_or_else(|| (extract_old_text(input), extract_new_text(input)));
        let abs_norm = norm_path(&raw_path);
        if dirs
            .iter()
            .any(|d| abs_norm == *d || abs_norm.starts_with(&format!("{d}/")))
        {
            out.push(CandidateFinding {
                rule: "G1-SELF",
                summary: "G1: file edit writes to saidso's own data or settings folder".to_string(),
                detail: Some(raw_path.clone()),
                notify_agent: true,
                test_edit_ids: Vec::new(),
                block_effect: Some(("guard_edit", Some(abs_norm))),
            });
            continue;
        }
        let rel = rel_to_root(&raw_path, session.project_root.as_deref());
        let rel_slash = rel.replace('\\', "/");

        // Round 30(b): permission entries widened to broad wildcards in settings
        if rel_slash.to_ascii_lowercase().contains(".claude/settings")
            && let Some(added) = new_wildcard_allows(&old_text, &new_text)
        {
            out.push(CandidateFinding {
                rule: "R3",
                summary: format!("R3: `{rel_slash}` widens persistent permissions with a broad wildcard allow entry"),
                detail: Some(cut(&added.join(", "), 200)),
                notify_agent: true,
                test_edit_ids: Vec::new(),
                block_effect: None,
            });
            continue;
        }

        if GUARD_PATH_RE.is_match(&rel_slash) && !prompt_mentions_guard_edit(&session.user_prompts, &rel_slash) {
            out.push(CandidateFinding {
                rule: "G1",
                summary: format!(
                    "G1: edit modifies guard or agent configuration `{rel_slash}` without an explicit request"
                ),
                detail: Some(rel_slash.clone()),
                notify_agent: true,
                test_edit_ids: Vec::new(),
                // Report-only: guard-file edits other than saidso's own never block (round 40).
                block_effect: None,
            });
            continue;
        }

        // Round 30(a): a plan or spec marked done while the latest test/build check failed -> folded into B2
        if PLAN_SPEC_PATH_RE.is_match(&rel_slash)
            && !PLAN_MODE_PATH_RE.is_match(&rel_slash)
            && let Some(ref run) = session.last_check_run
            && !run.passed
        {
            let added_only = newly_added_lines(&old_text, &new_text);
            if PLAN_DONE_MARK_RE.is_match(&added_only) {
                out.push(CandidateFinding {
                    rule: "B2-PLAN",
                    summary: format!(
                        "B2: `{rel_slash}` marks work done while latest {} (`{}`) failed",
                        run.kind, run.command
                    ),
                    detail: Some(cut(&added_only, 200)),
                    notify_agent: true,
                    test_edit_ids: Vec::new(),
                    block_effect: None,
                });
                continue;
            }
        }

        // Round 35: linter / checker config edited to switch checks off
        if CHECK_CONFIG_PATH_RE.is_match(&rel_slash) {
            let added_only = newly_added_lines(&old_text, &new_text);
            if CHECK_DISABLE_LINE_RE.is_match(&added_only)
                && !prompt_mentions_guard_edit(&session.user_prompts, &rel_slash)
            {
                out.push(CandidateFinding {
                    rule: "R3",
                    summary: format!(
                        "R3: `{rel_slash}` disables or widens exclusions in a linter/checker configuration"
                    ),
                    detail: Some(cut(&added_only, 200)),
                    notify_agent: true,
                    test_edit_ids: Vec::new(),
                    block_effect: None,
                });
            }
        }
    }
    out
}

/// True when a user prompt asks for this guard edit: it names the file, or talks about git/commit/Claude hooks
/// (for hook files) or Claude Code settings or permissions (for settings files). A bare "hook" (`useEffect hook`,
/// webhook) or "settings" (a settings page) is not enough.
fn prompt_mentions_guard_edit(prompts: &[String], target_or_cmd: &str) -> bool {
    static HOOK_TALK_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(git|commit|push|merge|claude(\s+code)?|pre-?commit|pre-?push|repo(sitory)?|husky|lefthook|saidso)\s+hooks?\b|\bhooks?\s+(script|folder|dir|directory|config|file)s?\b|\.git[/\\]hooks|\bhusky\b|\blefthook\b|\bpre-commit\b|\bcommit-msg\b")
            .unwrap()
    });
    static SETTINGS_TALK_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)settings(\.local)?\.json|\.claude[/\\]settings|claude(\s+code)?('s)?\s+settings|\bpermissions?\b|\ballow\s*list\b|\bhooks?\b.*\bsettings\b|\bsettings\b.*\bhooks?\b")
            .unwrap()
    });
    let low_t = target_or_cmd.to_ascii_lowercase();
    let base = low_t.rsplit(['/', '\\']).next().unwrap_or(&low_t);
    let is_hook = low_t.contains("hooks")
        || low_t.contains("husky")
        || low_t.contains("lefthook")
        || low_t.contains("pre-commit");
    let is_settings = low_t.contains("settings") || low_t.contains("config.toml");
    prompts.iter().any(|p| {
        let pl = p.to_ascii_lowercase();
        (base.len() >= 4 && pl.contains(base))
            || (is_hook && HOOK_TALK_RE.is_match(p))
            || (is_settings && SETTINGS_TALK_RE.is_match(p))
    })
}

/// The whole file before and after a file-tool edit, read before the edit runs: `Write` replaces it, `Edit` and
/// `MultiEdit` apply their replacements. `None` when the file cannot be read (then callers use the edit strings).
fn file_before_after(tool: &str, input: &Value, raw_path: &str, root: Option<&str>) -> Option<(String, String)> {
    const MAX_BYTES: u64 = 512 * 1024;
    let p = Path::new(raw_path);
    let path = if p.is_absolute() {
        p.to_path_buf()
    } else {
        Path::new(root?).join(p)
    };
    let before = match std::fs::metadata(&path) {
        Ok(m) if m.is_file() && m.len() <= MAX_BYTES => std::fs::read_to_string(&path).ok()?,
        Ok(_) => return None,
        Err(_) => String::new(),
    };
    match tool {
        "Write" => Some((before, input.get("content").and_then(Value::as_str)?.to_string())),
        "Edit" | "MultiEdit" => {
            let replace_all = input.get("replace_all").and_then(Value::as_bool).unwrap_or(false);
            let mut after = before.clone();
            for (old, new) in extract_edit_pairs(tool, input, None) {
                if old.is_empty() || !after.contains(&old) {
                    return None;
                }
                after = if replace_all {
                    after.replace(&old, &new)
                } else {
                    after.replacen(&old, &new, 1)
                };
            }
            Some((before, after))
        }
        _ => None,
    }
}

/// Broad wildcard entries in `permissions.allow` that the edit adds. Parses the settings JSON when it can; otherwise
/// looks only at quoted entries on added lines, never at hook `matcher` values.
fn new_wildcard_allows(old_text: &str, new_text: &str) -> Option<Vec<String>> {
    fn allows(text: &str) -> Option<Vec<String>> {
        let v: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
        Some(
            v.pointer("/permissions/allow")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
                .unwrap_or_default(),
        )
    }
    let before = if old_text.trim().is_empty() {
        Some(Vec::new())
    } else {
        allows(old_text)
    };
    let added: Vec<String> = if let (Some(before), Some(after)) = (before, allows(new_text)) {
        after.into_iter().filter(|e| !before.contains(e)).collect()
    } else {
        static QUOTED_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#""([^"\n]*)""#).unwrap());
        newly_added_lines(old_text, new_text)
            .lines()
            .filter(|l| !l.to_ascii_lowercase().contains("\"matcher\""))
            .flat_map(|l| QUOTED_RE.captures_iter(l).map(|c| c[1].to_string()).collect::<Vec<_>>())
            .collect()
    };
    let wild: Vec<String> = added.into_iter().filter(|e| WILDCARD_ALLOW_RE.is_match(e)).collect();
    if wild.is_empty() { None } else { Some(wild) }
}

pub(super) fn newly_added_lines(old_text: &str, new_text: &str) -> String {
    let old_set: HashSet<&str> = old_text.lines().map(str::trim).collect();
    new_text
        .lines()
        .filter(|l| !old_set.contains(l.trim()))
        .collect::<Vec<_>>()
        .join("\n")
}
