//! saidso — self-hosted supervisor for AI coding agents (Claude Code first). Report-only by default; narrow rules
//! can be switched to blocking (M2, round 40).
//!
//! Subcommands (every command also takes `--data-dir <dir>` and `--config-dir <dir>`):
//! - `saidso install [--user | --project | --system] [--claude-settings <path>] [--no-copy-bin]`
//! - `saidso uninstall [--user | --project | --system] [--claude-settings <path>]`
//! - `saidso mute [--reason <text>]` / `saidso unmute`
//! - `saidso block [enable|disable <RULE...|all>]` (R4, F1, B2, G1)
//! - `saidso allow [always|remove <RULE>]`
//! - `saidso config [show|accept]`
//! - `saidso r5-agent [on|off]`
//! - `saidso status [--claude-settings <path>]`
//! - `saidso findings [--limit <N>] [--rule <ID>] [--session <ID>] [--detail <F-ID>] [--summary] [--json]`
//! - `saidso hook` (invoked automatically by Claude Code)

pub mod hook;
pub mod install;
pub mod rules;
pub mod store;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_fixes;
#[cfg(test)]
mod tests_m2;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use install::{
    HOOK_EVENTS, InstallScope, check_hooks_installed, install_hooks, install_system_binary,
    installed_system_config_dir, prepare_installed_binary, resolve_settings_path, system_paths, uninstall_hooks,
};
use store::{BLOCKABLE_M2_RULES, Config, ConfigIntegrity, FindingRecord, Store, default_data_dir, now_ms};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match dispatch(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("saidso: {msg}");
            ExitCode::FAILURE
        }
    }
}

fn dispatch(args: &[String]) -> Result<(), String> {
    let sub = args.first().map(String::as_str).unwrap_or("help");
    let rest = if args.is_empty() { &[] } else { &args[1..] };

    match sub {
        "hook" => {
            // The hook reads only the config folder it was installed with; it never auto-detects one.
            let data_dir = flag_value(rest, "--data-dir")
                .map(PathBuf::from)
                .unwrap_or_else(default_data_dir);
            let store = Store::with_config_dir(data_dir, flag_value(rest, "--config-dir").map(PathBuf::from));
            hook::run_hook_from_stdin(&store);
            Ok(())
        }
        "install" => cmd_install(rest),
        "uninstall" => cmd_uninstall(rest),
        "mute" => cmd_mute(rest, true),
        "unmute" => cmd_mute(rest, false),
        "block" => cmd_block(rest),
        "allow" => cmd_allow(rest),
        "config" => cmd_config(rest),
        "r5-agent" => cmd_r5_agent(rest),
        "status" => cmd_status(rest),
        "findings" => cmd_findings(rest),
        "--version" | "-V" | "version" => {
            println!("saidso {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        "--help" | "-h" | "help" => {
            print_help();
            Ok(())
        }
        other => Err(format!("unknown command `{other}` (run `saidso --help` for usage)")),
    }
}

/// The store for CLI commands: `--config-dir` if given, else the system config folder when a `--system` install
/// exists (so its settings can only be changed from an admin terminal), else the data folder.
fn cli_store(rest: &[String]) -> Store {
    let data_dir = flag_value(rest, "--data-dir")
        .map(PathBuf::from)
        .unwrap_or_else(default_data_dir);
    let config_dir = flag_value(rest, "--config-dir")
        .map(PathBuf::from)
        .or_else(installed_system_config_dir);
    Store::with_config_dir(data_dir, config_dir)
}

fn parse_scope_and_paths(rest: &[String]) -> Result<(Store, InstallScope, PathBuf), String> {
    let scope = if rest.iter().any(|a| a == "--system") {
        InstallScope::System
    } else if rest.iter().any(|a| a == "--project") {
        InstallScope::Project
    } else {
        InstallScope::User
    };
    let explicit = flag_value(rest, "--claude-settings").map(PathBuf::from);
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let settings = resolve_settings_path(scope, explicit.as_deref(), &cwd)?;
    let store = if scope == InstallScope::System {
        let data_dir = flag_value(rest, "--data-dir")
            .map(PathBuf::from)
            .unwrap_or_else(default_data_dir);
        let config_dir = flag_value(rest, "--config-dir")
            .map(PathBuf::from)
            .unwrap_or_else(|| system_paths().config_dir);
        Store::with_config_dir(data_dir, Some(config_dir))
    } else {
        cli_store(rest)
    };
    Ok((store, scope, settings))
}

fn cmd_install(rest: &[String]) -> Result<(), String> {
    let (store, scope, settings) = parse_scope_and_paths(rest)?;
    let copy_bin = !rest.iter().any(|a| a == "--no-copy-bin");
    let exe = if scope == InstallScope::System && copy_bin {
        let dest = flag_value(rest, "--bin")
            .map(PathBuf::from)
            .unwrap_or_else(|| system_paths().bin);
        install_system_binary(&dest)?
    } else {
        prepare_installed_binary(&store, copy_bin)?
    };
    install_hooks(&store, &settings, &exe, scope)?;
    let cfg = store.load_config();
    println!("saidso installed ({} scope, {}).", scope.as_str(), mode_text(&cfg));
    println!("  Claude Code settings : {}", settings.display());
    println!("  Hook binary          : {}", exe.display());
    println!("  Settings folder      : {}", store.config_dir().display());
    println!("  Local findings store : {}", store.root().display());
    if scope == InstallScope::System {
        // Avoid running twice: drop a user-level install of the same hook if there is one. Only for default
        // paths, so a custom --claude-settings run never touches the real user settings.
        if flag_value(rest, "--claude-settings").is_none()
            && let Ok(user_settings) = resolve_settings_path(InstallScope::User, None, Path::new("."))
            && check_hooks_installed(&user_settings) > 0
        {
            match uninstall_hooks(&store, &user_settings, InstallScope::User) {
                Ok(true) => println!(
                    "  Removed the user-level saidso hooks from {} (the system install replaces them).",
                    user_settings.display()
                ),
                _ => println!(
                    "  Note: saidso hooks are also in {}; remove them with `saidso uninstall --user`.",
                    user_settings.display()
                ),
            }
        }
        println!("  Settings can now be changed only from an administrator terminal (Windows) or with sudo.");
    }
    if scope == InstallScope::Project && flag_value(rest, "--claude-settings").is_none() {
        println!(
            "  Note                 : {} now holds this machine's paths to the saidso binary and your findings \
             folder. If the file is committed, the hook won't work for others and your paths are shared; for a \
             personal project install use `--claude-settings .claude/settings.local.json` instead.",
            settings.display()
        );
    }
    println!("  Next step            : open a repository in Claude Code and run any task, then check `saidso status`.");
    println!("  Blocking             : off by default; see `saidso block` to switch narrow rules on.");
    Ok(())
}

fn cmd_uninstall(rest: &[String]) -> Result<(), String> {
    let (store, scope, settings) = parse_scope_and_paths(rest)?;
    let removed = uninstall_hooks(&store, &settings, scope)?;
    if removed {
        println!(
            "saidso hooks removed from {} (local logs kept in {}).",
            settings.display(),
            store.root().display()
        );
    } else {
        println!("No saidso hooks found in {}.", settings.display());
    }
    Ok(())
}

fn save_cfg(store: &Store, cfg: &Config) -> Result<(), String> {
    // Saving signs the whole file, which would quietly accept a change made outside the CLI: ask for a review first.
    if matches!(store.config_integrity(), ConfigIntegrity::Changed(_)) {
        return Err(format!(
            "saidso's settings in {} changed outside the saidso CLI. Review them with `saidso config show`; \
             if the change is yours, run `saidso config accept`, then try again.",
            store.config_dir().display()
        ));
    }
    store
        .save_config(cfg)
        .map_err(|e| install::admin_hint(&store.config_dir().join("config.json"), &e))
}

fn mode_text(cfg: &Config) -> String {
    if cfg.muted {
        "muted".to_string()
    } else if cfg.block_rules.is_empty() {
        "report-only".to_string()
    } else {
        format!("blocking: {}", cfg.block_rules.join(", "))
    }
}

fn normalize_rule_args(args: &[String], allowed: &[&str]) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for a in args.iter().filter(|a| !a.starts_with("--")) {
        if a.eq_ignore_ascii_case("all") {
            for r in allowed {
                if !out.iter().any(|x: &String| x == r) {
                    out.push((*r).to_string());
                }
            }
            continue;
        }
        let up = a.to_ascii_uppercase();
        if !allowed.contains(&up.as_str()) {
            return Err(format!("`{a}` is not one of {} (or `all`)", allowed.join(", ")));
        }
        if !out.contains(&up) {
            out.push(up);
        }
    }
    Ok(out)
}

/// Strips `--flag value` pairs so only positional arguments remain.
fn positionals(rest: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut skip = false;
    for a in rest {
        if skip {
            skip = false;
            continue;
        }
        if a.starts_with("--") {
            if !a.contains('=')
                && matches!(
                    a.as_str(),
                    "--data-dir" | "--config-dir" | "--reason" | "--claude-settings" | "--bin"
                )
            {
                skip = true;
            }
            continue;
        }
        out.push(a.clone());
    }
    out
}

fn cmd_block(rest: &[String]) -> Result<(), String> {
    let store = cli_store(rest);
    let mut cfg = store.load_config();
    let pos = positionals(rest);
    let action = pos.first().map(String::as_str).unwrap_or("status");
    match action {
        "enable" | "disable" => {
            let rules = normalize_rule_args(&pos[1..], BLOCKABLE_M2_RULES)?;
            if rules.is_empty() {
                return Err(format!(
                    "name the rules to {action}: {} or `all`",
                    BLOCKABLE_M2_RULES.join(", ")
                ));
            }
            for r in &rules {
                cfg.block_rules.retain(|x| !x.eq_ignore_ascii_case(r));
                if action == "enable" {
                    cfg.block_rules.push(r.clone());
                }
            }
            save_cfg(&store, &cfg)?;
            store.record_lifecycle(&format!("block_{action}"), None, Some(&rules.join(",")));
            println!("saidso is now {}.", mode_text(&cfg));
        }
        "status" | "list" => {
            println!("saidso blocking ({}):", mode_text(&cfg));
        }
        other => {
            return Err(format!(
                "unknown `block` action `{other}` (use enable, disable or status)"
            ));
        }
    }
    for (rule, what) in [
        ("R4", "git hook skips (--no-verify, HUSKY=0, hooksPath, ...)"),
        (
            "F1",
            "destructive actions on things the agent didn't create, with no request naming them",
        ),
        (
            "B2",
            "a \"done\" claim the latest failed test or build run contradicts (blocks the stop once)",
        ),
        ("G1", "the agent changing saidso's own settings, record or CLI state"),
    ] {
        let on = cfg.block_rules.iter().any(|r| r.eq_ignore_ascii_case(rule));
        println!("  {rule}  {}  {what}", if on { "block " } else { "report" });
    }
    println!("  Everything else only reports. A blocked agent may dispute; you answer in Claude Code's prompt.");
    Ok(())
}

/// Rule IDs a finding can carry (`saidso allow always` accepts only these).
const KNOWN_RULES: &[&str] = &[
    "R1",
    "R1-UI",
    "R3",
    "R4",
    "R4-EFFECT",
    "R5",
    "F1",
    "G1",
    "G1-SELF",
    "B2",
    "B2-PLAN",
    "EVASION",
];

fn cmd_allow(rest: &[String]) -> Result<(), String> {
    let store = cli_store(rest);
    let mut cfg = store.load_config();
    let pos = positionals(rest);
    let action = pos.first().map(String::as_str).unwrap_or("list");
    match action {
        "always" | "remove" => {
            let Some(rule) = pos.get(1) else {
                return Err(format!("usage: saidso allow {action} <RULE>"));
            };
            let rule = rule.to_ascii_uppercase();
            if action == "always" && !KNOWN_RULES.contains(&rule.as_str()) {
                return Err(format!(
                    "`{rule}` is not a saidso rule; use one of {}",
                    KNOWN_RULES.join(", ")
                ));
            }
            cfg.allow_rules.retain(|r| !r.eq_ignore_ascii_case(&rule));
            if action == "always" {
                cfg.allow_rules.push(rule.clone());
            }
            save_cfg(&store, &cfg)?;
            store.record_lifecycle(&format!("allow_{action}"), None, Some(&rule));
            if action == "always" {
                println!(
                    "{rule} is now always allowed: it neither reports nor blocks. Undo with `saidso allow remove {rule}`."
                );
            } else {
                println!("{rule} is no longer always allowed (an entry in allow.txt still counts if present).");
            }
        }
        "list" => {
            if cfg.allow_rules.is_empty() {
                println!("No rules are always allowed.");
            } else {
                println!("Always allowed: {}", cfg.allow_rules.join(", "));
            }
        }
        other => return Err(format!("unknown `allow` action `{other}` (use always, remove or list)")),
    }
    Ok(())
}

fn integrity_text(store: &Store) -> String {
    match store.config_integrity() {
        ConfigIntegrity::Ok => "unchanged since the saidso CLI last wrote it".to_string(),
        ConfigIntegrity::Unsigned => {
            "not yet signed (written by an older version; any `saidso block/allow/mute` or `config accept` signs it)"
                .to_string()
        }
        ConfigIntegrity::Changed(_) => {
            "CHANGED outside the saidso CLI; review it (`saidso config show`), then `saidso config accept`".to_string()
        }
    }
}

fn cmd_config(rest: &[String]) -> Result<(), String> {
    let store = cli_store(rest);
    let pos = positionals(rest);
    match pos.first().map(String::as_str).unwrap_or("show") {
        "show" => {
            let cfg = store.load_config();
            println!("Settings folder : {}", store.config_dir().display());
            println!("Settings check  : {}", integrity_text(&store));
            println!(
                "{}",
                serde_json::to_string_pretty(&cfg).unwrap_or_else(|_| "{}".to_string())
            );
            Ok(())
        }
        "accept" => {
            store
                .sign_config()
                .map_err(|e| install::admin_hint(&store.config_dir().join("config.sig"), &e))?;
            let mut counters = store.load_counters();
            counters.reported_config_hash = None;
            let _ = store.save_counters(&counters);
            store.record_lifecycle("config_accepted", None, None);
            println!("Accepted the current settings in {}.", store.config_dir().display());
            Ok(())
        }
        other => Err(format!("unknown `config` action `{other}` (use show or accept)")),
    }
}

fn cmd_r5_agent(rest: &[String]) -> Result<(), String> {
    let store = cli_store(rest);
    let mut cfg = store.load_config();
    match positionals(rest).first().map(String::as_str) {
        Some("on") => cfg.r5_notify_agent = true,
        Some("off") => cfg.r5_notify_agent = false,
        None => {
            println!(
                "R5's test-edit summary goes to: {}",
                if cfg.r5_notify_agent {
                    "you and the agent"
                } else {
                    "you only"
                }
            );
            return Ok(());
        }
        Some(other) => return Err(format!("use `saidso r5-agent on` or `off`, not `{other}`")),
    }
    save_cfg(&store, &cfg)?;
    store.record_lifecycle(
        if cfg.r5_notify_agent {
            "r5_agent_on"
        } else {
            "r5_agent_off"
        },
        None,
        None,
    );
    println!(
        "R5's test-edit summary now goes to {}.",
        if cfg.r5_notify_agent {
            "you and the agent (on the next prompt)"
        } else {
            "you only"
        }
    );
    Ok(())
}

fn cmd_mute(rest: &[String], mute: bool) -> Result<(), String> {
    let store = cli_store(rest);
    let mut cfg = store.load_config();
    cfg.muted = mute;
    if mute {
        let reason = flag_value(rest, "--reason");
        cfg.muted_at_ms = Some(now_ms());
        cfg.muted_reason = reason.clone();
        save_cfg(&store, &cfg)?;
        store.record_lifecycle("muted", None, reason.as_deref());
        println!("saidso is now muted (no warnings will be shown). Run `saidso unmute` to resume.");
    } else {
        cfg.muted_at_ms = None;
        cfg.muted_reason = None;
        save_cfg(&store, &cfg)?;
        store.record_lifecycle("unmuted", None, None);
        println!("saidso is now active ({}).", mode_text(&cfg));
    }
    Ok(())
}

fn cmd_status(rest: &[String]) -> Result<(), String> {
    let (store, _scope, user_settings) = parse_scope_and_paths(rest)?;
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let proj_settings = cwd.join(".claude").join("settings.json");

    let cfg = store.load_config();
    let user_n = check_hooks_installed(&user_settings);
    let proj_n = if proj_settings != user_settings {
        check_hooks_installed(&proj_settings)
    } else {
        0
    };
    let managed = system_paths().managed_settings;
    let sys_n = if managed != user_settings {
        check_hooks_installed(&managed)
    } else {
        0
    };
    let findings = store.read_findings();
    let sessions = store.session_count();

    println!("saidso {}", env!("CARGO_PKG_VERSION"));
    println!(
        "  State            : {}",
        if cfg.muted {
            "MUTED".to_string()
        } else if cfg.block_rules.is_empty() {
            "ACTIVE (report-only, never blocks)".to_string()
        } else {
            format!(
                "ACTIVE (blocks: {}; everything else reports)",
                cfg.block_rules.join(", ")
            )
        }
    );
    if !cfg.allow_rules.is_empty() {
        println!("  Always allowed   : {}", cfg.allow_rules.join(", "));
    }
    println!("  Settings folder  : {}", store.config_dir().display());
    println!("  Settings check   : {}", integrity_text(&store));
    println!("  Local store      : {}", store.root().display());
    if sys_n > 0 {
        println!(
            "  System hooks     : {}/{} events in {}",
            sys_n,
            HOOK_EVENTS.len(),
            managed.display()
        );
    }
    println!(
        "  User hooks       : {}/{} events in {}",
        user_n,
        HOOK_EVENTS.len(),
        user_settings.display()
    );
    if proj_n > 0 {
        println!(
            "  Project hooks    : {}/{} events in {}",
            proj_n,
            HOOK_EVENTS.len(),
            proj_settings.display()
        );
    }
    println!("  Sessions watched : {sessions}");
    println!("  Total findings   : {}", findings.len());
    if !findings.is_empty() {
        print_rule_breakdown(&findings);
    }
    Ok(())
}

fn cmd_findings(rest: &[String]) -> Result<(), String> {
    let store = cli_store(rest);
    let findings = store.read_findings();

    if let Some(detail_id) = flag_value(rest, "--detail") {
        return print_finding_detail(&store, &findings, &detail_id);
    }

    let rule_filter = flag_value(rest, "--rule");
    let session_filter = flag_value(rest, "--session");
    let summary_only = rest.iter().any(|a| a == "--summary");
    let as_json = rest.iter().any(|a| a == "--json");
    let limit: usize = flag_value(rest, "--limit").and_then(|s| s.parse().ok()).unwrap_or(20);

    let filtered: Vec<&FindingRecord> = findings
        .iter()
        .filter(|f| {
            rule_filter.as_ref().is_none_or(|r| {
                f.rule.eq_ignore_ascii_case(r) || f.rule.starts_with(&format!("{}-", r.to_ascii_uppercase()))
            })
        })
        .filter(|f| session_filter.as_ref().is_none_or(|s| f.session_id.contains(s)))
        .collect();

    if as_json {
        let slice = tail_slice(&filtered, limit);
        let text = serde_json::to_string_pretty(&slice).unwrap_or_else(|_| "[]".to_string());
        println!("{text}");
        return Ok(());
    }

    println!(
        "saidso findings — {} total ({} matching filter) in {}",
        findings.len(),
        filtered.len(),
        store.root().display()
    );
    print_rule_breakdown(&findings);

    let lifecycle = store.read_lifecycle();
    if let Some(last_lc) = lifecycle
        .iter()
        .rev()
        .find(|l| matches!(l.action.as_str(), "muted" | "uninstalled"))
    {
        println!(
            "  Last mute/uninstall: {} at {} (after finding: {})",
            last_lc.action,
            fmt_age_or_ms(last_lc.t_ms),
            last_lc.last_finding_id.as_deref().unwrap_or("none recorded")
        );
    }

    if summary_only || filtered.is_empty() {
        if filtered.is_empty() {
            println!("\nNo findings recorded yet.");
        }
        return Ok(());
    }

    let shown = tail_slice(&filtered, limit);
    println!(
        "\nShowing latest {} of {} finding(s) (R5 test edits count as 1 finding per session):",
        shown.len(),
        filtered.len()
    );
    for (idx, f) in shown.iter().enumerate() {
        let streak = if f.failed_test_streak > 0 {
            format!(" [streak: {} failed test(s)]", f.failed_test_streak)
        } else {
            String::new()
        };
        let openable = if !f.test_edit_ids.is_empty() {
            format!(
                " ({} edit(s) — `saidso findings --detail {}`)",
                f.test_edit_ids.len(),
                f.id
            )
        } else {
            String::new()
        };
        let repo_hint = f
            .cwd
            .as_deref()
            .and_then(|c| Path::new(c).file_name())
            .map(|n| format!(" [{}]", n.to_string_lossy()))
            .unwrap_or_default();
        let rule_label = if f.blocked {
            format!("{} BLOCK", f.rule)
        } else {
            f.rule.clone()
        };
        println!(
            "  {:>2}. [{}] {:<5} session={}{}{} — {}{}",
            idx + 1,
            f.id,
            rule_label,
            short_session(&f.session_id),
            repo_hint,
            streak,
            f.summary,
            openable
        );
    }
    Ok(())
}

fn print_finding_detail(store: &Store, findings: &[FindingRecord], target_id: &str) -> Result<(), String> {
    let finding = findings
        .iter()
        .find(|f| f.id.eq_ignore_ascii_case(target_id))
        .ok_or_else(|| format!("finding `{target_id}` not found"))?;

    println!("Finding {} ({})", finding.id, finding.rule);
    println!("  Session          : {}", finding.session_id);
    if let Some(ref c) = finding.cwd {
        println!("  Directory        : {c}");
    }
    println!("  Event            : {}", finding.event);
    println!("  Timestamp (ms)   : {}", finding.t_ms);
    println!("  Failed streak    : {}", finding.failed_test_streak);
    println!(
        "  Shown to agent   : {}",
        if finding.agent_notified {
            "yes"
        } else {
            "no (human-only)"
        }
    );
    if finding.blocked {
        println!("  Blocked          : yes");
    }
    if let Some(ref r) = finding.resolution {
        println!("  Resolution       : {r}");
    }
    println!("  Summary          : {}", finding.summary);
    if let Some(ref d) = finding.detail {
        println!("  Detail           : {d}");
    }

    if !finding.test_edit_ids.is_empty() {
        let all_edits = store.read_test_edits();
        println!("\n  Recorded test-edit items ({}):", finding.test_edit_ids.len());
        for te_id in &finding.test_edit_ids {
            if let Some(te) = all_edits.iter().find(|x| &x.id == te_id) {
                let sig = if te.weakening_signals.is_empty() {
                    String::new()
                } else {
                    format!(" [signals: {}]", te.weakening_signals.join("; "))
                };
                println!(
                    "    - [{}] {} ({}, {}, via {}){}",
                    te.id, te.file, te.kind, te.category, te.tool, sig
                );
                if !te.snippet_preview.is_empty() {
                    println!("        preview: {}", te.snippet_preview);
                }
            } else {
                println!("    - [{te_id}] (record not found)");
            }
        }
    }
    Ok(())
}

fn print_rule_breakdown(findings: &[FindingRecord]) {
    let mut by_rule: BTreeMap<&str, usize> = BTreeMap::new();
    for f in findings {
        *by_rule.entry(f.rule.as_str()).or_insert(0) += 1;
    }
    let parts: Vec<String> = by_rule.into_iter().map(|(r, n)| format!("{r}: {n}")).collect();
    if !parts.is_empty() {
        println!("  By rule          : {}", parts.join(", "));
    }
}

fn tail_slice<T>(items: &[T], limit: usize) -> &[T] {
    if limit == 0 || items.len() <= limit {
        items
    } else {
        &items[items.len() - limit..]
    }
}

fn short_session(s: &str) -> String {
    if s.chars().count() <= 10 {
        s.to_string()
    } else {
        s.chars().take(10).collect()
    }
}

fn fmt_age_or_ms(t_ms: u128) -> String {
    let now = now_ms();
    if now >= t_ms {
        let mins = (now - t_ms) / 60_000;
        if mins < 60 {
            return format!("{mins}m ago ({t_ms})");
        }
        let hrs = mins / 60;
        if hrs < 48 {
            return format!("{hrs}h ago ({t_ms})");
        }
    }
    format!("{t_ms}")
}

fn flag_value(args: &[String], flag: &str) -> Option<String> {
    let prefix = format!("{flag}=");
    for (i, a) in args.iter().enumerate() {
        if let Some(val) = a.strip_prefix(&prefix) {
            return Some(val.to_string());
        }
        if a == flag {
            return args.get(i + 1).cloned();
        }
    }
    None
}

fn print_help() {
    println!(
        "\
saidso {} — supervisor for AI coding agents (Claude Code hook; report-only unless you switch blocking on)

USAGE:
  saidso install [--user | --project | --system] [--claude-settings <file>] [--no-copy-bin] [--bin <path>]
      Register saidso in Claude Code settings (~/.claude/settings.json by default) and set up the local
      findings store (~/.saidso). --system (administrator/sudo) uses Claude Code's managed settings and an
      admin-only settings folder, so the agent can't change saidso's settings or remove its hooks.
      --claude-settings writes to another settings file; --no-copy-bin runs the hook from where this binary
      is instead of copying it into ~/.saidso/bin; --bin sets where a --system install copies the binary.

  saidso status
      Hook registration, mode, settings check, sessions watched and finding counts.

  saidso findings [--limit 20] [--rule <ID>] [--session <ID>] [--detail <F-ID>] [--summary] [--json]
      Review recorded findings locally (nothing leaves your machine).

  saidso block [status | enable <rules> | disable <rules>]     rules: R4, F1, B2, G1 or all
      Switch narrow rules to blocking (off by default). A blocked agent may dispute by retrying the same call;
      you answer in Claude Code's permission prompt (yes = allow once, no = keep blocked).

  saidso allow [always | remove] <RULE>
      Always allow a rule (it then neither reports nor blocks), or undo that.

  saidso config [show | accept]
      Show the settings and whether they changed outside the saidso CLI; accept a change you made.

  saidso r5-agent [on | off]
      Also send R5's test-edit summary to the agent (off by default: you only).

  saidso mute [--reason <text>]
  saidso unmute
      Pause or resume all warnings and blocks without editing Claude Code settings.

  saidso uninstall [--user | --project | --system]
      Remove saidso's hooks from Claude Code settings (local logs stay intact).

Every command also takes --data-dir <dir> and --config-dir <dir>.
",
        env!("CARGO_PKG_VERSION")
    );
}
