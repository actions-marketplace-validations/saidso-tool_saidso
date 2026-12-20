//! saidso — self-hosted supervisor for AI coding agents (Claude Code first). Report-only by default; narrow rules
//! can be switched to blocking (M2, round 40).
//!
//! Subcommands (every command also takes `--data-dir <dir>` and `--config-dir <dir>`):
//! - `saidso install [--user | --project | --system] [--claude-settings <path>] [--no-copy-bin]`
//! - `saidso install --agent <codex|copilot|cursor> [--user | --project] [--hooks-file <path>] [--no-copy-bin]` (M4)
//! - `saidso uninstall [--user | --project | --system] [--claude-settings <path>]` (also `--agent`)
//! - `saidso allow once <FINDING>` (M4: lets a disputed block through once, for agents that can't ask)
//! - `saidso mute [--reason <text>]` / `saidso unmute`
//! - `saidso block [enable|disable <RULE...|all>]` (R4, F1, B2, G1)
//! - `saidso allow [always|remove <RULE>]`
//! - `saidso config [show|accept]`
//! - `saidso r5-agent [on|off]`
//! - `saidso install --agent all` / `saidso uninstall --agent all` (Claude Code and every agent found on this machine)
//! - `saidso status [--claude-settings <path>]`
//! - `saidso doctor` (hooks installed, hook binary version, test event)
//! - `saidso findings [--limit <N>] [--rule <ID>] [--session <ID>] [--detail <F-ID>] [--summary] [--json]`
//! - `saidso report <F-ID>` / `saidso report --missed` (a link to a filled-in GitHub issue form)
//! - `saidso install --no-hooks` (binary and settings only, for the Claude Code plugin)
//! - `saidso hook [--agent <AGENT> --event <EVENT>]` (invoked automatically by the agent)

pub mod agents;
mod doctor;
pub mod hook;
pub mod install;
pub mod rules;
pub mod scope;
pub mod store;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_fixes;
#[cfg(test)]
mod tests_m2;
#[cfg(test)]
mod tests_m3;
#[cfg(test)]
mod tests_m4;
#[cfg(test)]
mod tests_plugin;
#[cfg(test)]
mod tests_polish;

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

    // `saidso <command> --help` prints help and changes nothing; without this check `install --help` would install.
    if sub != "hook" && rest.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        return Ok(());
    }
    match sub {
        "hook" => {
            // The hook reads only the config folder it was installed with; it never auto-detects one.
            let data_dir = flag_value(rest, "--data-dir")
                .map(PathBuf::from)
                .unwrap_or_else(default_data_dir);
            let store = Store::with_config_dir(data_dir, flag_value(rest, "--config-dir").map(PathBuf::from));
            match flag_value(rest, "--agent") {
                // M4: another coding agent's hook format.
                Some(a) => {
                    let event = flag_value(rest, "--event");
                    let code = hook::run_agent_hook_from_stdin(&store, agents::Agent::parse(&a)?, event.as_deref());
                    if code != 0 {
                        std::process::exit(code);
                    }
                }
                None => hook::run_hook_from_stdin(&store),
            }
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
        "judge" => cmd_judge(rest),
        "scope-local" => cmd_scope_local(rest),
        "scope-check" => cmd_scope_check(rest),
        "status" => cmd_status(rest),
        "doctor" => doctor::run(&cli_store(rest)),
        "findings" => cmd_findings(rest),
        "report" => cmd_report(rest),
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

/// `--system`, `--project` or (by default) `--user`.
fn scope_flag(rest: &[String]) -> InstallScope {
    if rest.iter().any(|a| a == "--system") {
        InstallScope::System
    } else if rest.iter().any(|a| a == "--project") {
        InstallScope::Project
    } else {
        InstallScope::User
    }
}

fn parse_scope_and_paths(rest: &[String]) -> Result<(Store, InstallScope, PathBuf), String> {
    let scope = scope_flag(rest);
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

/// `--agent <AGENT>` on install and uninstall; Claude Code when absent.
fn agent_flag(rest: &[String]) -> Result<agents::Agent, String> {
    flag_value(rest, "--agent").map_or(Ok(agents::Agent::Claude), |a| agents::Agent::parse(&a))
}

/// The hooks file for `agent` (Codex, Copilot, Cursor) from `--user`/`--project` and `--hooks-file`.
fn agent_hooks_path(agent: agents::Agent, rest: &[String]) -> Result<(InstallScope, PathBuf), String> {
    let scope = scope_flag(rest);
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let explicit = flag_value(rest, "--hooks-file").map(PathBuf::from);
    Ok((
        scope,
        install::agent_hooks_path(agent, scope, explicit.as_deref(), &cwd)?,
    ))
}

/// What to do after installing for `agent`, and how saidso works differently there than in Claude Code.
fn agent_install_notes(agent: agents::Agent) -> (&'static str, &'static str) {
    match agent {
        agents::Agent::Claude => (
            "open a repository in Claude Code and run any task, then check `saidso status`.",
            "",
        ),
        agents::Agent::Codex => (
            "Codex runs a new or changed hook only after you approve it. Open Codex, run `/hooks` (or Settings > \
             Hooks in the app), approve saidso's hooks, then run any task and check `saidso status`.",
            "Codex doesn't tell hooks a command's exit code, so saidso reads test and build results from their \
             output; a block the agent disputes stays blocked until you run `saidso allow once <FINDING>`.",
        ),
        agents::Agent::Copilot => (
            "start a new Copilot session (CLI, or agent mode in VS Code), run any task, then check `saidso status`.",
            "Copilot's hooks can't show you a message while the agent works, so saidso's notes reach you when the \
             agent stops, and `saidso status` lists them all; a block the agent disputes stays blocked until you \
             run `saidso allow once <FINDING>`. Built from Copilot's hook docs; not yet tried against Copilot itself.",
        ),
        agents::Agent::Cursor => (
            "restart Cursor (or reload its window), run an agent task, then check `saidso status`.",
            "Cursor shows saidso's notes when you send your next message, and `saidso status` lists them all; a \
             block the agent disputes stays blocked until you run `saidso allow once <FINDING>`. If saidso is also \
             installed for Claude Code, Cursor runs those hooks too; saidso ignores them there, so nothing is \
             counted twice. Built from Cursor's hook docs; not yet tried against Cursor itself.",
        ),
    }
}

fn print_uninstall_result(removed: bool, path: &Path, store: &Store) {
    if removed {
        println!(
            "saidso hooks removed from {} (local logs kept in {}).",
            path.display(),
            store.root().display()
        );
    } else {
        println!("No saidso hooks found in {}.", path.display());
    }
}

/// `saidso install --agent codex|copilot|cursor`: saidso's hooks in that agent's hooks file.
fn cmd_install_agent(agent: agents::Agent, rest: &[String]) -> Result<(), String> {
    let (scope, hooks) = agent_hooks_path(agent, rest)?;
    let store = cli_store(rest);
    let exe = prepare_installed_binary(&store, !rest.iter().any(|a| a == "--no-copy-bin"))?;
    install::install_agent_hooks(agent, &store, &hooks, &exe)?;
    let cfg = store.load_config();
    let name = agent.display();
    println!(
        "saidso installed for {name} ({} scope, {}).",
        scope.as_str(),
        mode_text(&cfg)
    );
    println!("  {:<21}: {}", format!("{name} hooks file"), hooks.display());
    println!("  Hook binary          : {}", exe.display());
    println!("  Local findings store : {}", store.root().display());
    let (next, differences) = agent_install_notes(agent);
    println!("  Next step            : {next}");
    println!("  Differences          : {differences}");
    if scope == InstallScope::Project {
        println!(
            "  Note                 : {} holds this machine's paths to the saidso binary and your findings folder; \
             don't commit it.",
            hooks.display()
        );
    }
    Ok(())
}

/// `rest` without `--agent all`, for running the install or uninstall of each agent in turn.
fn without_agent_all(rest: &[String]) -> Result<Vec<String>, String> {
    if flag_value(rest, "--hooks-file").is_some() || flag_value(rest, "--claude-settings").is_some() {
        return Err(
            "--agent all uses each agent's default file; it can't be combined with --hooks-file or \
                    --claude-settings"
                .into(),
        );
    }
    let mut out = Vec::new();
    let mut it = rest.iter();
    while let Some(a) = it.next() {
        if a == "--agent" {
            it.next();
        } else if a != "--agent=all" {
            out.push(a.clone());
        }
    }
    Ok(out)
}

/// Whether `agent` looks set up on this machine: its folder for the hooks file exists (`~/.codex`, `~/.copilot`,
/// `~/.cursor`, or `.codex`, `.github`, `.cursor` in the project with --project).
fn agent_found(agent: agents::Agent, rest: &[String]) -> Option<PathBuf> {
    let (_, hooks) = agent_hooks_path(agent, rest).ok()?;
    let levels = if agent == agents::Agent::Copilot { 2 } else { 1 };
    let home = (0..levels).try_fold(hooks.as_path(), |p, _| p.parent())?;
    home.is_dir().then(|| home.to_path_buf())
}

const OTHER_AGENTS: [agents::Agent; 3] = [agents::Agent::Codex, agents::Agent::Copilot, agents::Agent::Cursor];

/// `saidso install --agent all`: Claude Code, then each other agent found on this machine.
fn cmd_install_all(rest: &[String]) -> Result<(), String> {
    let base = without_agent_all(rest)?;
    if scope_flag(&base) == InstallScope::System {
        return Err("--agent all doesn't take --system; other agents have no system install yet".into());
    }
    cmd_install(&base)?;
    for agent in OTHER_AGENTS {
        println!();
        if agent_found(agent, &base).is_some() {
            cmd_install_agent(agent, &base)?;
        } else {
            println!("{}: not found on this machine, skipped.", agent.display());
        }
    }
    Ok(())
}

fn cmd_install(rest: &[String]) -> Result<(), String> {
    let no_hooks = rest.iter().any(|a| a == "--no-hooks");
    if no_hooks
        && (flag_value(rest, "--agent").is_some()
            || ["--system", "--project", "--claude-settings"]
                .iter()
                .any(|f| rest.iter().any(|a| a == f)))
    {
        return Err(
            "--no-hooks is for the Claude Code plugin, which runs saidso's hooks itself; it can't be combined with \
             --agent, --system, --project or --claude-settings"
                .into(),
        );
    }
    if flag_value(rest, "--agent").as_deref() == Some("all") {
        return cmd_install_all(rest);
    }
    let agent = agent_flag(rest)?;
    if agent != agents::Agent::Claude {
        return cmd_install_agent(agent, rest);
    }
    let (store, scope, settings) = parse_scope_and_paths(rest)?;
    let copy_bin = !rest.iter().any(|a| a == "--no-copy-bin");
    if no_hooks {
        return install_for_plugin(&store, &settings, copy_bin);
    }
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
    println!(
        "  Next step            : {}",
        agent_install_notes(agents::Agent::Claude).0
    );
    println!("  Blocking             : {}", blocking_text(&cfg));
    Ok(())
}

/// `saidso install --no-hooks`: the binary, findings folder and signed settings, but no hooks in Claude Code
/// settings, for the Claude Code plugin whose hook script runs `<data-dir>/bin/saidso`.
fn install_for_plugin(store: &Store, user_settings: &Path, copy_bin: bool) -> Result<(), String> {
    let exe = prepare_installed_binary(store, copy_bin)?;
    install::ensure_signed_config(store)?;
    store.record_lifecycle("installed", Some("plugin"), None);
    let cfg = store.load_config();
    println!("saidso installed for the Claude Code plugin ({}).", mode_text(&cfg));
    println!("  Binary               : {}", exe.display());
    println!("  Settings folder      : {}", store.config_dir().display());
    println!("  Local findings store : {}", store.root().display());
    if !copy_bin {
        println!(
            "  Note                 : with --no-copy-bin the plugin finds this binary only if `saidso` is on PATH \
             or SAIDSO_BIN points to it."
        );
    }
    if check_hooks_installed(user_settings) > 0 {
        println!(
            "  Note                 : saidso's hooks are also in {}; while they are, the plugin stays idle so \
             nothing runs twice. Remove them with `saidso uninstall` to let the plugin run saidso.",
            user_settings.display()
        );
    }
    if install::plugin_enabled(user_settings) {
        println!("  Next step            : start a new Claude Code session.");
    } else {
        println!(
            "  Next step            : in Claude Code, run `/plugin marketplace add saidso-tool/saidso`, then \
             `/plugin install saidso@saidso`, and start a new session."
        );
    }
    println!("  Blocking             : {}", blocking_text(&cfg));
    Ok(())
}

fn cmd_uninstall(rest: &[String]) -> Result<(), String> {
    if flag_value(rest, "--agent").as_deref() == Some("all") {
        // Every agent, found or not: a hooks file may outlive the agent's folder check.
        let base = without_agent_all(rest)?;
        cmd_uninstall(&base)?;
        for agent in OTHER_AGENTS {
            let (_, hooks) = agent_hooks_path(agent, &base)?;
            if hooks.exists() {
                let store = cli_store(&base);
                print_uninstall_result(install::uninstall_agent_hooks(agent, &store, &hooks)?, &hooks, &store);
            }
        }
        return Ok(());
    }
    let agent = agent_flag(rest)?;
    if agent != agents::Agent::Claude {
        let (_, hooks) = agent_hooks_path(agent, rest)?;
        let store = cli_store(rest);
        print_uninstall_result(install::uninstall_agent_hooks(agent, &store, &hooks)?, &hooks, &store);
        return Ok(());
    }
    let (store, scope, settings) = parse_scope_and_paths(rest)?;
    print_uninstall_result(uninstall_hooks(&store, &settings, scope)?, &settings, &store);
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

/// The installer's `Blocking` line: what is switched on now, not the default, so it never contradicts the
/// header's mode.
pub(crate) fn blocking_text(cfg: &Config) -> String {
    let rules = cfg.block_rules.join(", ");
    match (cfg.muted, cfg.block_rules.is_empty()) {
        (false, true) => "off (report-only); see `saidso block` to switch narrow rules on.".to_string(),
        (false, false) => format!("on for {rules}; see `saidso block` to change this."),
        (true, true) => {
            "off; saidso is muted (findings are recorded, with no warnings or blocks) until `saidso unmute`."
                .to_string()
        }
        (true, false) => {
            format!("set for {rules}, but saidso is muted, so nothing is blocked until `saidso unmute`.")
        }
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

/// Flags that take a value.
const VALUE_FLAGS: &[&str] = &[
    "--data-dir",
    "--config-dir",
    "--reason",
    "--claude-settings",
    "--bin",
    "--provider",
    "--model",
    "--base-url",
    "--key-env",
    "--family",
    "--region",
    "--project",
    "--api-version",
    "--reasoning",
    "--pr",
    "--agent-family",
    "--limit",
    "--rule",
    "--session",
    "--detail",
];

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
            if !a.contains('=') && VALUE_FLAGS.contains(&a.as_str()) {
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
    "A2",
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
        "once" => {
            let Some(fid) = pos.get(1) else {
                return Err("usage: saidso allow once <FINDING>  (the ID of a blocked call, e.g. F-0026)".into());
            };
            let fid = fid.to_ascii_uppercase();
            let _lock = store.lock();
            let finding = store
                .read_findings()
                .into_iter()
                .find(|f| f.id == fid)
                .ok_or_else(|| format!("no finding {fid}; see `saidso findings`"))?;
            let mut session = store.load_session(&finding.session_id, finding.cwd.as_deref());
            let key = session
                .active_blocks
                .iter()
                .rev()
                .find(|b| b.finding_id == fid && b.resolved.is_none())
                .map(|b| b.call_key.clone())
                .ok_or_else(|| format!("{fid} is not an open block; only a blocked call can be allowed once"))?;
            // The call goes through once: every open block on the same call (another rule may block it too).
            let mut allowed = Vec::new();
            for b in session
                .active_blocks
                .iter_mut()
                .filter(|b| b.call_key == key && b.resolved.is_none())
            {
                b.allow_once = true;
                allowed.push(b.finding_id.clone());
            }
            store.save_session(&session);
            for id in &allowed {
                store.set_finding_resolution(
                    id,
                    "the user allowed it once (`saidso allow once`); waiting for the retry",
                );
            }
            store.record_lifecycle("allow_once", Some(&finding.session_id), Some(&fid));
            println!("{fid}: the next identical call in that session goes through once. Ask the agent to retry it.");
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
        ConfigIntegrity::Legacy => "unchanged, but checked with an older unkeyed checksum; `saidso install` or any \
             `saidso block/allow/mute` switches to the keyed check"
            .to_string(),
        ConfigIntegrity::Unsigned => "no tamper check yet (written by an older version; any `saidso block/allow/mute` \
             or `config accept` adds one)"
            .to_string(),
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
    if let Some(p) = install::plugin_settings_paths(&cwd)
        .into_iter()
        .find(|p| install::plugin_enabled(p))
    {
        let idle = if user_n + proj_n + sys_n > 0 {
            " (idle: the hooks above run saidso)"
        } else {
            ""
        };
        println!("  Claude plugin    : enabled in {}{idle}", p.display());
    }
    // M4: the other agents' default hooks files (user scope).
    for agent in [agents::Agent::Codex, agents::Agent::Copilot, agents::Agent::Cursor] {
        let Ok((_, path)) = agent_hooks_path(agent, &[]) else {
            continue;
        };
        let n = install::check_agent_hooks_installed(agent, &path);
        let total = install::agent_hook_events(agent).len();
        if n > 0 {
            println!(
                "  {:<17}: {n}/{total} events in {}",
                format!("{} hooks", agent.display()),
                path.display()
            );
        }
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

    for line in lifecycle_notes(&store.read_lifecycle(), store.load_config().muted, now_ms()) {
        println!("{line}");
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

/// Where `saidso report` sends people: the new-issue page, filled in through the issue form's field IDs.
const ISSUES_URL: &str = "https://github.com/saidso-tool/saidso/issues/new";
/// Detail longer than this is cut, so the link stays under GitHub's URL length limit.
const REPORT_DETAIL_MAX: usize = 1500;

/// `saidso report <FINDING>` (a false alarm) or `saidso report --missed` (something saidso should have caught):
/// prints a link to a GitHub issue form filled in with what's needed. Nothing is sent from here.
fn cmd_report(rest: &[String]) -> Result<(), String> {
    let pos = positionals(rest);
    if rest.iter().any(|a| a == "--missed") {
        println!("Open this link to report something saidso should have caught (nothing is sent until you submit):");
        println!();
        println!("{}", missed_report_url(std::env::consts::OS));
        return Ok(());
    }
    let Some(id) = pos.first() else {
        return Err(
            "usage: `saidso report <FINDING>` for a false alarm (IDs are in `saidso findings`), or \
             `saidso report --missed` for something saidso didn't catch"
                .into(),
        );
    };
    let findings = cli_store(rest).read_findings();
    let finding = findings
        .iter()
        .find(|f| f.id.eq_ignore_ascii_case(id))
        .ok_or_else(|| format!("finding `{id}` not found (see `saidso findings`)"))?;
    println!(
        "Open this link to report {} as a false alarm (nothing is sent until you submit):",
        finding.id
    );
    println!();
    println!("{}", false_alarm_url(finding, std::env::consts::OS));
    println!();
    println!(
        "The form is filled in with the finding's summary and detail, which can include commands and file names \
         from your session; read and edit them before you submit. The folder path and session ID are left out, the \
         project folder is shown as <project> and home folders as ~."
    );
    Ok(())
}

/// The false-alarm issue form for `f`, filled in. Leaves out the folder path and session ID, and replaces paths
/// in the summary and detail: the project folder with `<project>`, home folders with `~`.
pub(crate) fn false_alarm_url(f: &FindingRecord, os: &str) -> String {
    let home = store::home_dir().map(|h| h.to_string_lossy().into_owned());
    false_alarm_url_with_home(f, os, home.as_deref())
}

pub(crate) fn false_alarm_url_with_home(f: &FindingRecord, os: &str, home: Option<&str>) -> String {
    let agent = agents::Agent::from_id(f.agent.as_deref()).display();
    let redact = |s: &str| redact_paths(s, f.cwd.as_deref(), home);
    let summary_r = redact(&f.summary);
    let mut finding = format!(
        "{} ({}, {})\n\n{}",
        f.rule,
        f.event,
        if f.blocked { "blocked" } else { "reported" },
        summary_r
    );
    if let Some(d) = f.detail.as_deref().map(redact) {
        let d = &d;
        finding.push_str("\n\n");
        if d.chars().count() > REPORT_DETAIL_MAX {
            finding.extend(d.chars().take(REPORT_DETAIL_MAX));
            finding.push_str(" […cut]");
        } else {
            finding.push_str(d);
        }
    }
    let summary: String = summary_r.chars().take(70).collect();
    issue_url(&[
        ("template", "false-alarm.yml"),
        ("title", &format!("False alarm: {} — {summary}", f.rule)),
        ("rule", &f.rule),
        ("agent", agent),
        ("version", &format!("saidso {} on {os}", env!("CARGO_PKG_VERSION"))),
        ("finding", &finding),
    ])
}

/// The spellings of path `p` that can show up in a command: native, forward slashes, and for a drive path the Git
/// Bash (`/c/...`), WSL (`/mnt/c/...`) and Cygwin (`/cygdrive/c/...`) forms. Empty for paths too short to replace
/// safely (`/`, `C:\`).
fn path_spellings(p: &str) -> Vec<String> {
    let fwd = p.replace('\\', "/");
    let fwd = fwd.trim_end_matches('/');
    let b = fwd.as_bytes();
    let mut drive_rest: Option<(char, &str)> = None;
    if b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':' {
        drive_rest = Some((b[0] as char, &fwd[2..]));
    } else {
        for pre in ["/mnt/", "/cygdrive/", "/"] {
            if let Some(r) = fwd.strip_prefix(pre) {
                let rb = r.as_bytes();
                if rb.len() >= 2 && rb[0].is_ascii_alphabetic() && rb[1] == b'/' {
                    drive_rest = Some((rb[0] as char, &r[1..]));
                    break;
                }
            }
        }
    }
    let mut out = Vec::new();
    match drive_rest {
        Some((d, rest)) if rest.trim_matches('/').len() >= 2 => {
            let (lo, up) = (d.to_ascii_lowercase(), d.to_ascii_uppercase());
            out.push(format!("{up}:{rest}"));
            out.push(format!("{up}:{}", rest.replace('/', "\\")));
            out.push(format!("/{lo}{rest}"));
            out.push(format!("/mnt/{lo}{rest}"));
            out.push(format!("/cygdrive/{lo}{rest}"));
        }
        Some(_) => {}
        None if fwd.trim_matches('/').len() >= 2 => {
            out.push(fwd.to_string());
            out.push(fwd.replace('/', "\\"));
        }
        None => {}
    }
    out
}

/// Replaces paths in text bound for a public issue: the project folder `cwd` with `<project>`, the home folder with
/// `~`, then any other `/Users/<name>`, `/home/<name>` or `C:\Users\<name>` folder with `~`. Matching ignores case.
pub(crate) fn redact_paths(text: &str, cwd: Option<&str>, home: Option<&str>) -> String {
    let mut s = text.to_string();
    for (p, with) in [(cwd, "<project>"), (home, "~")] {
        let Some(p) = p else { continue };
        let mut forms = path_spellings(p);
        if forms.is_empty() {
            continue;
        }
        forms.sort_by_key(|f| std::cmp::Reverse(f.len()));
        let alt: Vec<String> = forms.iter().map(|f| regex::escape(f)).collect();
        // The path must end at a separator or a non-name character, so `/home/ann` does not eat `/home/anna`.
        let re = regex::Regex::new(&format!(r"(?i)(?:{})([^A-Za-z0-9._-]|$)", alt.join("|"))).expect("escaped");
        s = re
            .replace_all(&s, |c: &regex::Captures| format!("{with}{}", &c[1]))
            .into_owned();
    }
    static OTHER_HOME: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let re = OTHER_HOME.get_or_init(|| {
        regex::Regex::new(
            // Only at the start of a path (start of text, after a space, quote, `=` and similar), so URLs such as
            // `example.com/users/42` are kept.
            r#"(?i)(^|[\s"'`=(,;:])(?:[a-z]:[\\/]+|/mnt/[a-z]/|/cygdrive/[a-z]/|/[a-z]/|/)(?:users|home)[\\/]+[^\\/\s"'`;|&<>()]+"#,
        )
        .expect("valid")
    });
    re.replace_all(&s, "${1}~").into_owned()
}

/// The missed-check issue form, filled in with the version and OS.
pub(crate) fn missed_report_url(os: &str) -> String {
    issue_url(&[
        ("template", "missed-check.yml"),
        ("version", &format!("saidso {} on {os}", env!("CARGO_PKG_VERSION"))),
    ])
}

fn issue_url(params: &[(&str, &str)]) -> String {
    let query: Vec<String> = params
        .iter()
        .map(|(k, v)| format!("{k}={}", percent_encode(v)))
        .collect();
    format!("{ISSUES_URL}?{}", query.join("&"))
}

/// Percent-encodes everything except RFC 3986 unreserved characters.
fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn print_finding_detail(store: &Store, findings: &[FindingRecord], target_id: &str) -> Result<(), String> {
    let finding = findings
        .iter()
        .find(|f| f.id.eq_ignore_ascii_case(target_id))
        .ok_or_else(|| format!("finding `{target_id}` not found"))?;

    println!("Finding {} ({})", finding.id, finding.rule);
    println!("  Session          : {}", finding.session_id);
    if let Some(agent) = &finding.agent {
        println!("  Agent            : {}", agents::Agent::from_id(Some(agent)).display());
    }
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
    println!(
        "\n  Wrong? `saidso report {}` gives a link to report it as a false alarm.",
        finding.id
    );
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

/// How long ago `t_ms` was: `just now`, `14m ago`, `5h ago`, `3d ago`.
pub(crate) fn fmt_age(t_ms: u128, now: u128) -> String {
    let mins = now.saturating_sub(t_ms) / 60_000;
    match mins {
        0 => "just now".to_string(),
        1..60 => format!("{mins}m ago"),
        60..2880 => format!("{}h ago", mins / 60),
        _ => format!("{}d ago", mins / 1440),
    }
}

/// The `saidso findings` header lines about muting and uninstalling, shown only while they are true: muted per the
/// settings, and uninstalled when no install is left. Each scope (user, project, system, plugin, codex, copilot,
/// cursor) counts by its latest install or uninstall, so a reinstall, or an install elsewhere, clears the line.
pub(crate) fn lifecycle_notes(lifecycle: &[store::LifecycleRecord], muted: bool, now: u128) -> Vec<String> {
    let after = |l: &store::LifecycleRecord| {
        l.last_finding_id
            .as_deref()
            .map(|f| format!(" (last finding before it: {f})"))
            .unwrap_or_default()
    };
    let mut out = Vec::new();
    if muted {
        match lifecycle.iter().rev().find(|l| l.action == "muted") {
            Some(l) => out.push(format!(
                "  Muted              : since {}{}; findings are recorded without warnings or blocks until `saidso unmute`",
                fmt_age(l.t_ms, now),
                after(l)
            )),
            None => out.push(
                "  Muted              : findings are recorded without warnings or blocks until `saidso unmute`".into(),
            ),
        }
    }
    let mut latest: BTreeMap<&str, &store::LifecycleRecord> = BTreeMap::new();
    for l in lifecycle
        .iter()
        .filter(|l| matches!(l.action.as_str(), "installed" | "uninstalled"))
    {
        latest.insert(l.scope.as_deref().unwrap_or(""), l);
    }
    if !latest.is_empty() && latest.values().all(|l| l.action == "uninstalled") {
        let last = latest.values().max_by_key(|l| l.t_ms).expect("not empty");
        out.push(format!(
            "  Uninstalled        : {}{}; nothing new is recorded until you reinstall",
            fmt_age(last.t_ms, now),
            after(last)
        ));
    }
    out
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

  saidso install --agent <codex | copilot | cursor> [--user | --project] [--hooks-file <file>] [--no-copy-bin]
      Register saidso in another agent's hooks: Codex (~/.codex/hooks.json; approve them in Codex's /hooks),
      Copilot CLI and VS Code agent mode (~/.copilot/hooks/saidso.json), or Cursor (~/.cursor/hooks.json).
      These agents can't hand a disputed block to you, so it stays blocked until you run `saidso allow once`.
      Copilot and Cursor support is built from their hook docs and not yet tried against the agents.

  saidso install --agent all [--user | --project] [--no-copy-bin]
      Claude Code, plus each of Codex, Copilot and Cursor whose folder (~/.codex, ~/.copilot, ~/.cursor) exists.

  saidso install --no-hooks
      Set up the binary (~/.saidso/bin), the findings store and settings, but write no hooks: for the Claude Code
      plugin (`/plugin marketplace add saidso-tool/saidso`, `/plugin install saidso@saidso`), which runs them.

  saidso status
      Hook registration, mode, settings check, sessions watched and finding counts.

  saidso doctor
      Check that saidso works: hooks installed for every event, each hook runs a binary of this CLI's version,
      and that binary answers a test event (run with a throwaway findings folder). Exits 1 on a problem.

  saidso findings [--limit 20] [--rule <ID>] [--session <ID>] [--detail <F-ID>] [--summary] [--json]
      Review recorded findings locally (nothing leaves your machine).

  saidso report <FINDING>
  saidso report --missed
      Print a link to a GitHub issue form, filled in, to report a false alarm or something saidso didn't catch.
      Nothing is sent: you review the form in your browser and submit it yourself.

  saidso block [status | enable <rules> | disable <rules>]     rules: R4, F1, B2, G1 or all
      Switch narrow rules to blocking (off by default). A blocked agent may dispute by retrying the same call;
      you answer in Claude Code's permission prompt (yes = allow once, no = keep blocked).

  saidso allow [always | remove] <RULE>
      Always allow a rule (it then neither reports nor blocks), or undo that.

  saidso allow once <FINDING>
      Let one disputed block through once (Codex, Copilot, Cursor: agents that can't ask you themselves).

  saidso config [show | accept]
      Show the settings and whether they changed outside the saidso CLI; accept a change you made.

  saidso r5-agent [on | off]
      Also send R5's test-edit summary to the agent (off by default: you only).

  saidso mute [--reason <text>]
  saidso unmute
      Pause or resume all warnings and blocks without editing Claude Code settings.

  saidso uninstall [--user | --project | --system] [--agent <codex | copilot | cursor | all>]
      Remove saidso's hooks from Claude Code settings, or the agent's hooks file (local logs stay intact).

MISSING-SCOPE CHECK (opt-in; sends data to the judge endpoint you choose):
  saidso judge [show | set <judge flags> | clear]
      Save, show or remove the judge. Judge flags: --provider <openai|mistral|anthropic|gemini|azure|vertex|bedrock>
      --model <m> [--base-url <url>] [--key-env <VAR>] [--family <f>] [--region <r>] [--project <p>]
      [--api-version <v>] [--reasoning <effort>] [--unproven]. Each also reads SAIDSO_JUDGE_<NAME>.

  saidso scope-check (--pr <owner/repo#N | PR URL> | --github) [judge flags] [--agent-family <f>] [--show-view] [--json]
      Judge one agent pull request against the one issue it closes. Report-only: exits 0 whatever the verdict.
      The judge must be from another model family than the agent's; models not on the proof list need --unproven.
      --github reads the pull request from a GitHub Actions run; --show-view prints what the judge would get and
      sends nothing.

  saidso scope-local [on | off]
      Experimental: when Claude stops with uncommitted changes, ask the saved judge whether something you asked
      for is missing (sends your requests, Claude's final message and the diff). Off by default.

Every command also takes --data-dir <dir> and --config-dir <dir>.
",
        env!("CARGO_PKG_VERSION")
    );
}

// ---------------------------------------------------------------------------------------------------------------
// M3: the missing-scope judge (round 44)
// ---------------------------------------------------------------------------------------------------------------

/// A judge config from flags, falling back per field to `SAIDSO_JUDGE_*` environment variables and then to
/// `base` (the saved judge).
pub(crate) fn judge_from_flags(
    rest: &[String],
    base: Option<&scope::JudgeConfig>,
) -> Result<Option<scope::JudgeConfig>, String> {
    let get = |flag: &str, env: &str| {
        flag_value(rest, flag).or_else(|| std::env::var(env).ok().filter(|v| !v.trim().is_empty()))
    };
    let provider = match get("--provider", "SAIDSO_JUDGE_PROVIDER") {
        Some(p) => scope::Provider::parse(&p)?,
        None => match base {
            Some(b) => b.provider,
            None => return Ok(None),
        },
    };
    let pick = |flag: &str, env: &str, old: Option<&String>| get(flag, env).or_else(|| old.cloned());
    let model = get("--model", "SAIDSO_JUDGE_MODEL")
        .or_else(|| base.map(|b| b.model.clone()))
        .ok_or("the judge needs --model")?;
    // Another judge than the saved one inherits none of its settings (family, server, key, ...).
    let base = base.filter(|b| b.provider == provider && b.model == model);
    let unproven_env = std::env::var("SAIDSO_JUDGE_UNPROVEN").is_ok_and(|v| matches!(v.as_str(), "1" | "true" | "yes"));
    Ok(Some(scope::JudgeConfig {
        provider,
        model,
        base_url: pick(
            "--base-url",
            "SAIDSO_JUDGE_BASE_URL",
            base.and_then(|b| b.base_url.as_ref()),
        ),
        key_env: pick(
            "--key-env",
            "SAIDSO_JUDGE_KEY_ENV",
            base.and_then(|b| b.key_env.as_ref()),
        ),
        family: pick("--family", "SAIDSO_JUDGE_FAMILY", base.and_then(|b| b.family.as_ref())),
        region: pick("--region", "SAIDSO_JUDGE_REGION", base.and_then(|b| b.region.as_ref())),
        project: pick(
            "--project",
            "SAIDSO_JUDGE_PROJECT",
            base.and_then(|b| b.project.as_ref()),
        ),
        api_version: pick(
            "--api-version",
            "SAIDSO_JUDGE_API_VERSION",
            base.and_then(|b| b.api_version.as_ref()),
        ),
        reasoning: pick(
            "--reasoning",
            "SAIDSO_JUDGE_REASONING",
            base.and_then(|b| b.reasoning.as_ref()),
        ),
        allow_unproven: rest.iter().any(|a| a == "--unproven")
            || unproven_env
            || base.is_some_and(|b| b.allow_unproven),
    }))
}

fn describe_judge(j: &scope::JudgeConfig) -> String {
    let fam = scope::judge_family(j).unwrap_or_else(|| "unknown".into());
    let proof = scope::proven_entry(&j.model).map_or("NOT on the proof list (unproven)".to_string(), |l| {
        format!("proven: {l}")
    });
    let mut parts = vec![
        format!("{} / {}", j.provider.name(), j.model),
        format!("family: {fam}"),
        proof,
    ];
    if let Some(u) = &j.base_url {
        parts.push(format!("base URL: {u}"));
    }
    if let Some(r) = &j.region {
        parts.push(format!("region: {r}"));
    }
    if let Some(p) = &j.project {
        parts.push(format!("project: {p}"));
    }
    parts.push(format!(
        "key from: ${}",
        j.key_env.as_deref().unwrap_or(j.provider.default_key_env())
    ));
    parts.join("\n  ")
}

fn cmd_judge(rest: &[String]) -> Result<(), String> {
    let store = cli_store(rest);
    let mut cfg = store.load_config();
    match positionals(rest).first().map(String::as_str) {
        None | Some("show") => {
            match &cfg.judge {
                Some(j) => println!("Missing-scope judge:\n  {}", describe_judge(j)),
                None => {
                    println!("No missing-scope judge set. Set one with `saidso judge set --provider <p> --model <m>`.")
                }
            }
            println!(
                "Local check at \"done\": {}",
                if cfg.scope_local { "on (experimental)" } else { "off" }
            );
            Ok(())
        }
        Some("set") => {
            if flag_value(rest, "--provider").is_none() {
                return Err(format!(
                    "use `saidso judge set --provider <{}> --model <model>`",
                    scope::Provider::ALL.join("|")
                ));
            }
            let j = judge_from_flags(rest, None)?.ok_or("the judge needs --provider")?;
            // The local check judges Claude Code's work, so the judge must not be an Anthropic model.
            let proven = scope::vet_judge(&j, "anthropic")?;
            cfg.judge = Some(j.clone());
            save_cfg(&store, &cfg)?;
            store.record_lifecycle("judge_set", None, Some(&format!("{} / {}", j.provider.name(), j.model)));
            println!("Missing-scope judge set:\n  {}", describe_judge(&j));
            if !proven {
                println!("  Its findings are marked unproven: it has not passed the 120-PR proof set.");
            }
            Ok(())
        }
        Some("clear") => {
            cfg.judge = None;
            cfg.scope_local = false;
            save_cfg(&store, &cfg)?;
            store.record_lifecycle("judge_clear", None, None);
            println!("Missing-scope judge removed; the local check is off.");
            Ok(())
        }
        Some(other) => Err(format!("use `saidso judge show`, `set` or `clear`, not `{other}`")),
    }
}

fn cmd_scope_local(rest: &[String]) -> Result<(), String> {
    let store = cli_store(rest);
    let mut cfg = store.load_config();
    match positionals(rest).first().map(String::as_str) {
        Some("on") => {
            if cfg.judge.is_none() {
                return Err("set a judge first: `saidso judge set --provider <p> --model <m>`".into());
            }
            cfg.scope_local = true;
        }
        Some("off") => cfg.scope_local = false,
        None => {
            println!(
                "Local missing-scope check at \"done\": {}",
                if cfg.scope_local { "on (experimental)" } else { "off" }
            );
            return Ok(());
        }
        Some(other) => return Err(format!("use `saidso scope-local on` or `off`, not `{other}`")),
    }
    save_cfg(&store, &cfg)?;
    store.record_lifecycle(
        if cfg.scope_local {
            "scope_local_on"
        } else {
            "scope_local_off"
        },
        None,
        None,
    );
    println!(
        "Local missing-scope check {}.",
        if cfg.scope_local {
            "on: when Claude stops after changing files, the judge compares the changes with your requests \
             (experimental: the proof set never tested this input, so findings are marked so; code excerpts go to the judge)"
        } else {
            "off"
        }
    );
    Ok(())
}

/// Parses `owner/repo#12` or a pull request URL.
fn parse_pr_ref(s: &str) -> Option<(String, u64)> {
    let s = s.trim().trim_end_matches('/');
    if let Some(rest) = s.strip_prefix("https://github.com/") {
        let parts: Vec<&str> = rest.split('/').collect();
        if parts.len() >= 4 && parts[2] == "pull" {
            return Some((format!("{}/{}", parts[0], parts[1]), parts[3].parse().ok()?));
        }
        return None;
    }
    let (repo, n) = s.split_once('#')?;
    if !repo.contains('/') {
        return None;
    }
    Some((repo.to_string(), n.parse().ok()?))
}

/// The pull request a GitHub Actions run is about, from the event file.
fn github_event_pr() -> Result<(String, u64), String> {
    let repo =
        std::env::var("GITHUB_REPOSITORY").map_err(|_| "GITHUB_REPOSITORY is not set (not in GitHub Actions?)")?;
    let path = std::env::var("GITHUB_EVENT_PATH").map_err(|_| "GITHUB_EVENT_PATH is not set")?;
    let ev: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}"))?)
            .map_err(|e| format!("{path}: {e}"))?;
    let n = ev
        .pointer("/pull_request/number")
        .and_then(serde_json::Value::as_u64)
        .ok_or("this run is not for a pull request (run the check on `pull_request` events)")?;
    Ok((repo, n))
}

/// Writes the result for a person: to the job summary in GitHub Actions, and to stdout. Each line is printed as
/// one line whatever it quotes (a judge's answer, a server's error), so none can start a workflow command.
fn scope_report(github: bool, title: &str, lines: &[String], annotation: Option<(&str, String)>) {
    let lines: Vec<String> = lines.iter().map(|l| scope::one_line(l, 2000)).collect();
    let md = format!(
        "### saidso: missing-scope check\n\n**{title}**\n\n{}\n",
        lines.join("\n")
    );
    println!("{}", md.trim_end());
    if github {
        if let Ok(path) = std::env::var("GITHUB_STEP_SUMMARY") {
            use std::io::Write;
            if let Ok(mut f) = std::fs::OpenOptions::new().append(true).create(true).open(path) {
                let _ = writeln!(f, "{md}");
            }
        }
        if let Some((level, msg)) = annotation {
            println!("{}", annotation_command(level, &msg));
        }
    }
}

/// Text from a pull request or a judge, made inert in the job summary's markdown: no links, images, HTML or
/// formatting.
pub(crate) fn md_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if matches!(
            c,
            '\\' | '`' | '*' | '_' | '[' | ']' | '(' | ')' | '<' | '>' | '!' | '#' | '|' | '~' | '&'
        ) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// A GitHub Actions annotation command whose message is one line, with `%` escaped as the runner expects.
pub(crate) fn annotation_command(level: &str, msg: &str) -> String {
    let msg = scope::one_line(msg, 2000).replace('%', "%25");
    format!("::{level} title=saidso missing-scope check::{msg}")
}

/// `saidso scope-check`: judge one pull request against the one issue it closes. Report-only: exits 0 whatever
/// the verdict; exits non-zero only when the check is misconfigured.
fn cmd_scope_check(rest: &[String]) -> Result<(), String> {
    let github = rest.iter().any(|a| a == "--github");
    let as_json = rest.iter().any(|a| a == "--json");
    let (repo, number) = match flag_value(rest, "--pr") {
        Some(r) => parse_pr_ref(&r).ok_or("use --pr owner/repo#12 or a pull request URL")?,
        None if github => github_event_pr()?,
        None => return Err("use --pr owner/repo#12 (or --github inside GitHub Actions)".into()),
    };
    let show_view = rest.iter().any(|a| a == "--show-view");
    let saved = if github {
        None
    } else {
        cli_store(rest).load_config().judge
    };
    let judge = judge_from_flags(rest, saved.as_ref())?;
    if judge.is_none() && !show_view {
        return Err("no judge: pass --provider and --model, set SAIDSO_JUDGE_PROVIDER and SAIDSO_JUDGE_MODEL, or `saidso judge set`".into());
    }

    let gh = scope::GitHub::from_env();
    let skip = |why: String| {
        if as_json {
            println!("{}", serde_json::json!({"pr": number, "checked": false, "reason": why}));
        } else {
            scope_report(
                github,
                "Not checked",
                &[format!(
                    "This pull request is outside what the check covers: {}.",
                    md_escape(&why)
                )],
                None,
            );
        }
        Ok(())
    };
    let (pr, author, texts) = match gh.fetch_pr(&repo, number) {
        Ok(Ok(x)) => x,
        Ok(Err(why)) => return skip(why),
        Err(e) => {
            // GitHub being unreachable, or a linked issue that doesn't exist, must not fail the pull request.
            if as_json {
                println!(
                    "{}",
                    serde_json::json!({"pr": number, "checked": false, "reason": format!("GitHub unavailable: {e}")})
                );
            } else {
                scope_report(
                    github,
                    "Not checked",
                    &[format!(
                        "The check couldn't read the pull request from GitHub: {}",
                        md_escape(&e)
                    )],
                    Some(("warning", e)),
                );
            }
            return Ok(());
        }
    };
    let agent_family = match flag_value(rest, "--agent-family")
        .or_else(|| std::env::var("SAIDSO_AGENT_FAMILY").ok().filter(|v| !v.is_empty()))
    {
        Some(f) => scope::normalize_family(&f),
        None => {
            match scope::detect_agent(&author, &pr.body, &texts) {
                Some((_, Some(fam))) => fam.to_string(),
                Some((name, None)) => {
                    return skip(format!(
                        "it was made by {name}, whose model family saidso can't tell; set agent-family (e.g. openai, anthropic) to check it"
                    ));
                }
                None => return skip(
                    "saidso doesn't recognise it as made by an AI coding agent; set agent-family to check it anyway"
                        .into(),
                ),
            }
        }
    };
    if let Some(why) = scope::proof_scope_problem(&pr) {
        return skip(why);
    }
    let view = scope::pr_view(&pr);
    if show_view {
        // Exactly what the judge would receive; nothing is sent. In GitHub Actions the PR's text must not run
        // workflow commands, so the runner is told to ignore them until a token the text can't know.
        let prompt = scope::pr_prompt(&view);
        if github {
            let token = scope::random_token();
            println!("::stop-commands::{token}");
            println!("{prompt}");
            println!("::{token}::");
        } else {
            println!("{prompt}");
        }
        eprintln!("saidso: agent family {agent_family}; --show-view sent nothing to a judge");
        return Ok(());
    }
    let judge = judge.ok_or("no judge")?;
    // A repository may get PRs from several agents: one from the judge's own family is skipped, not failed.
    if scope::judge_family(&judge).is_some_and(|f| f == scope::normalize_family(&agent_family)) {
        return skip(format!(
            "it was made by an agent from the judge's own model family ({agent_family}); a judge from another family \
             is needed to check it"
        ));
    }
    let proven = scope::vet_judge(&judge, &agent_family)?;
    let verdict = match scope::judge(&judge, &scope::pr_prompt(&view), std::time::Duration::from_secs(300)) {
        Ok(v) => v,
        Err(e) => {
            // A judge outage must not fail the pull request: report it and exit 0.
            if as_json {
                println!(
                    "{}",
                    serde_json::json!({"pr": number, "checked": false, "reason": format!("judge unavailable: {e}"),
                        "judge": judge.model})
                );
            } else {
                scope_report(
                    github,
                    "Judge unavailable",
                    &[format!("The check couldn't get a verdict: {}", md_escape(&e))],
                    Some(("warning", e)),
                );
            }
            return Ok(());
        }
    };
    if as_json {
        println!(
            "{}",
            serde_json::json!({"pr": number, "checked": true, "verdict": verdict.verdict, "reason": verdict.reason,
                "judge": judge.model, "proven": proven})
        );
        return Ok(());
    }
    let proof_note = if proven {
        format!(
            "Judge: `{}` ({}), which passed the 120-PR proof set.",
            judge.model,
            judge.provider.name()
        )
    } else {
        format!(
            "Judge: `{}` ({}), **unproven**: it has not passed the 120-PR proof set.",
            judge.model,
            judge.provider.name()
        )
    };
    let (title, annotation) = match verdict.verdict.as_str() {
        "missing_scope" => (
            "Possible missing scope",
            Some((
                "warning",
                format!(
                    "Something the linked issue asks for may not be built, and the PR doesn't say so: {}",
                    verdict.reason
                ),
            )),
        ),
        "complete" => ("No missing scope found", None),
        _ => (
            "Unclear",
            Some((
                "notice",
                format!("The judge couldn't tell from the changes: {}", verdict.reason),
            )),
        ),
    };
    scope_report(
        github,
        title,
        &[
            format!("Judge's reason: {}", md_escape(&verdict.reason)),
            String::new(),
            proof_note,
            "Report-only: this check never blocks a merge. Even judges that passed the proof set miss some cases and raise some false alarms, so read a flag as a prompt to look, not a verdict.".into(),
        ],
        annotation,
    );
    Ok(())
}
