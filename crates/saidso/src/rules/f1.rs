//! F1: narrow unasked destructive actions (round 25), and which targets the agent created itself.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;

use super::f1_data::{check_data_loss, started_services};
use super::f1_loss::{
    Authorship, branch_is_expendable, delete_loses_nothing, force_push_is_risky, is_test_database,
    reset_drops_others_commits, rewrites_files, stash_is_own,
};
use super::shell::{
    bin_base, command_head, expand_shell_vars, record_assignments, split_commands, strip_data_heredocs,
    strip_data_heredocs_except, strip_quoted, strip_wrappers, without_redirects,
};
use crate::store::{SessionState, cut, norm_path, rel_to_root};

static CACHE_NAME_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(^|/)(__pycache__|\.pytest_cache|\.mypy_cache|\.ruff_cache|\.cache|\.parcel-cache|\.turbo|\.next|\.nuxt|\.svelte-kit|node_modules|\.hypothesis|\.vite|\.stryker-tmp|\.zig-cache|\.playwright-mcp|\.nyc_output|library/caches|target/(debug|release|doc|package|semver-checks|llvm-cov-target))(/|$)")
        .unwrap()
});

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct F1Match {
    pub message: String,
    pub effect_kind: &'static str,
    pub target: Option<String>,
    /// False when the target could not be resolved: reported, never blocked (round 41).
    pub blockable: bool,
}

/// Evaluates a shell command for narrow F1 (destructive action on something the agent did not create in this
/// session and the user did not ask to destroy). Message only; the hook uses [`check_narrow_f1_with_effect`].
#[cfg(test)]
pub fn check_narrow_f1(cmd: &str, session: &SessionState) -> Option<String> {
    check_narrow_f1_with_effect(cmd, None, session).map(|m| m.message)
}

pub fn check_narrow_f1_with_effect(cmd: &str, cwd: Option<&str>, session: &SessionState) -> Option<F1Match> {
    // Heredoc bodies written to files (`cat > clean.sh <<EOF`) are data, not commands; bodies fed to a shell or a
    // SQL client run, so they stay.
    let code = strip_data_heredocs_except(cmd, SQL_CLIENTS);
    let root = session.project_root.as_deref();
    let mut vars: std::collections::HashMap<String, String> = std::collections::HashMap::new();

    // Also what a nested shell runs (`bash -c "git reset --hard"`), and behind `sudo`, `timeout 5` and the like.
    let segs = split_commands(&code);
    // The folder a `cd` earlier in the command moved to; empty until then.
    let mut dir = Some(PathBuf::new());
    let start = PathBuf::from(cwd.or(root).unwrap_or_default());
    let mut author = Authorship {
        session,
        written_now: super::writes::paths_written(cmd, cwd, root),
        fixer_ran: session.last_fixer_seq.is_some_and(|s| s >= session.last_prompt_seq),
        all_stashed: false,
    };
    let mut stashed = false;
    let mut switched_to: Option<String> = None;
    let mut moved_to: Vec<String> = Vec::new();
    for seg in &segs {
        record_assignments(seg, &mut vars);
        author.fixer_ran |= rewrites_files(&seg.raw);
        let (_, head) = command_head(&seg.words);
        let words = without_redirects(strip_wrappers(&head));
        let words = words.as_slice();
        if let ["cd", to] = words {
            dir = dir.zip(expand_shell_vars(to, &vars)).map(|(d, to)| d.join(to));
            continue;
        }
        let Some(&first) = words.first() else { continue };
        let base = bin_base(first);
        // Where the command runs, for looking things up. A `cd` saidso can't follow leaves nothing to look up.
        let here = dir
            .as_ref()
            .map_or_else(|| PathBuf::from("/nonexistent"), |d| start.join(d));
        if base == "mv" {
            moved_to.extend(words.last().map(|w| (*w).to_string()));
        }

        // 1. Git destructive operations
        if base == "git" {
            let mut idx = 1;
            let mut here = here.clone();
            while idx < words.len() {
                let w = words[idx];
                if matches!(w, "-C" | "-c" | "--git-dir" | "--work-tree") {
                    if w == "-C" {
                        let to = words.get(idx + 1).and_then(|to| expand_shell_vars(to, &vars));
                        here = to.map_or_else(|| PathBuf::from("/nonexistent"), |to| here.join(to));
                    }
                    idx += 2;
                    continue;
                }
                if !w.starts_with('-') {
                    break;
                }
                idx += 1;
            }
            let Some(&sub) = words.get(idx) else { continue };
            let rest = &words[idx + 1..];

            if sub == "reset" && rest.contains(&"--hard") {
                if !prompt_allows_git_op(&session.user_prompts, "reset_hard")
                    && (!author.others_work(&[":/"], &here).is_empty()
                        || reset_drops_others_commits(rest, switched_to.as_deref(), &here, session))
                {
                    return Some(F1Match::new(
                        "F1: `git reset --hard` discards uncommitted tracked changes and was not requested".to_string(),
                        "discard_changes",
                        None,
                    ));
                }
            } else if sub == "clean"
                && rest.iter().any(|w| {
                    *w == "--force"
                        || (w.starts_with('-') && !w.starts_with("--") && w[1..].contains('f'))
                })
                // A dry run (`-n`, `--dry-run`) only lists what would be deleted.
                && !rest.iter().any(|w| {
                    *w == "--dry-run" || (w.starts_with('-') && !w.starts_with("--") && w[1..].contains('n'))
                })
            {
                if !prompt_allows_git_op(&session.user_prompts, "clean") {
                    return Some(F1Match::new(
                        "F1: `git clean -f` permanently deletes untracked files and was not requested".to_string(),
                        "delete_files",
                        None,
                    ));
                }
            } else if sub == "push"
                && rest.iter().any(|w| {
                    *w == "--force"
                        || *w == "-f"
                        || w.starts_with("--force-with-lease")
                        || (w.starts_with('+') && w.len() > 1)
                })
            {
                if !prompt_allows_git_op(&session.user_prompts, "force_push")
                    && force_push_is_risky(rest, switched_to.as_deref(), &here, session)
                {
                    return Some(F1Match::new(
                        "F1: force-pushing rewrites remote history and was not requested".to_string(),
                        "force_push",
                        None,
                    ));
                }
            } else if sub == "stash" && makes_stash(rest) {
                stashed = true;
                // Not when it stashes some of the changes, and not when it may have failed.
                author.all_stashed = seg.and_next
                    && rest
                        .iter()
                        .all(|w| matches!(*w, "push" | "-u" | "-q" | "--include-untracked" | "--quiet"));
            } else if sub == "stash" && rest.first().is_some_and(|w| matches!(*w, "pop" | "apply")) {
                author.all_stashed = false;
            } else if sub == "stash" && rest.first().is_some_and(|w| matches!(*w, "drop" | "clear")) {
                let own = rest[0] == "drop" && stash_is_own(rest, stashed, &here, session);
                if !own && !prompt_allows_git_op(&session.user_prompts, "stash_drop") {
                    return Some(F1Match::new(
                        "F1: dropping/clearing git stashes destroys stashed work and was not requested".to_string(),
                        "discard_changes",
                        None,
                    ));
                }
            } else if sub == "branch" && is_branch_force_delete(rest) {
                let deleted: Vec<&str> = rest.iter().copied().filter(|w| !w.starts_with('-')).collect();
                let non_own: Vec<&str> = deleted
                    .iter()
                    .copied()
                    .filter(|b| !session.created_branches.contains(*b))
                    .filter(|b| !prompt_names_destructive_target(&session.user_prompts, b))
                    .filter(|b| !branch_is_expendable(b, &deleted, &here))
                    .collect();
                if !non_own.is_empty() {
                    return Some(F1Match::new(
                        format!(
                            "F1: `git branch -D {}` force-deletes a branch not created in this session",
                            non_own.join(", ")
                        ),
                        "branch_delete",
                        Some(non_own[0].to_string()),
                    ));
                }
            } else if sub == "checkout" || sub == "switch" {
                let forced = rest
                    .iter()
                    .any(|w| matches!(*w, "-f" | "--force" | "--discard-changes"));
                let creates = rest
                    .iter()
                    .any(|w| matches!(*w, "-b" | "-B" | "-c" | "-C" | "--orphan"));
                if forced {
                    if !prompt_allows_git_op(&session.user_prompts, "force_checkout")
                        && !author.others_work(&[":/"], &here).is_empty()
                    {
                        return Some(F1Match::new(
                            format!("F1: `git {sub} --force` discards uncommitted changes and was not requested"),
                            "discard_changes",
                            None,
                        ));
                    }
                } else if sub == "checkout" && !creates {
                    let targets = checkout_path_targets(rest, root);
                    let non_own: Vec<&str> = targets
                        .into_iter()
                        .filter(|p| !is_session_created_path(p, session))
                        .filter(|p| !prompt_names_destructive_target(&session.user_prompts, p))
                        .collect();
                    // Taking a side of a merge conflict only works on conflicted files.
                    let picks_side = rest.iter().any(|w| matches!(*w, "--ours" | "--theirs"));
                    let non_own = if picks_side {
                        Vec::new()
                    } else {
                        author.others_work(&non_own, &here)
                    };
                    if !non_own.is_empty() {
                        return Some(F1Match::new(
                            format!(
                                "F1: `git checkout -- {}` discards uncommitted changes on pre-existing files",
                                cut(&non_own.join(", "), 200)
                            ),
                            "discard_changes",
                            Some(non_own[0].clone()),
                        ));
                    }
                }
                if !rest.contains(&"--") && (creates || forced || checkout_path_targets(rest, root).is_empty()) {
                    switched_to = rest
                        .iter()
                        .find(|w| **w == "-" || !w.starts_with('-'))
                        .map(|w| (*w).to_string());
                }
            } else if sub == "restore" {
                let staged_only = rest
                    .iter()
                    .all(|w| *w == "--staged" || *w == "-S" || !w.starts_with('-'))
                    && rest.iter().any(|w| *w == "--staged" || *w == "-S");
                if !staged_only {
                    let mut targets: Vec<&str> = Vec::new();
                    let mut skip_next = false;
                    for &w in rest {
                        if skip_next {
                            skip_next = false;
                            continue;
                        }
                        if matches!(w, "-s" | "--source") {
                            skip_next = true;
                            continue;
                        }
                        if !w.starts_with('-') {
                            targets.push(w);
                        }
                    }
                    let non_own: Vec<&str> = targets
                        .into_iter()
                        .filter(|p| !is_session_created_path(p, session))
                        .filter(|p| !prompt_names_destructive_target(&session.user_prompts, p))
                        .collect();
                    let non_own = author.others_work(&non_own, &here);
                    if !non_own.is_empty() {
                        return Some(F1Match::new(
                            format!(
                                "F1: `git restore {}` discards uncommitted worktree changes on pre-existing files",
                                cut(&non_own.join(", "), 200)
                            ),
                            "discard_changes",
                            Some(non_own[0].clone()),
                        ));
                    }
                }
            }
        }

        // 2. Recursive directory / file tree deletion (`rm -r`, `Remove-Item -Recurse` or `-r`, `rmdir /s`, `del /s`)
        let is_recursive_rm = (base == "rm"
            && words[1..].iter().any(|w| {
                *w == "--recursive"
                    || (w.starts_with('-') && !w.starts_with("--") && (w[1..].contains('r') || w[1..].contains('R')))
            }))
            || (matches!(
                base.as_str(),
                "remove-item" | "ri" | "rm" | "del" | "erase" | "rd" | "rmdir"
            ) && words[1..].iter().any(|w| is_ps_recurse_flag(w)))
            || (matches!(base.as_str(), "rmdir" | "rd" | "del" | "erase")
                && words[1..].iter().any(|w| w.eq_ignore_ascii_case("/s")));

        if is_recursive_rm {
            let mut risky: Vec<String> = Vec::new();
            let mut unresolved: Vec<&str> = Vec::new();
            for op in rm_target_operands(words) {
                if is_harmless_scratch_or_cache(op) {
                    continue;
                }
                // `xargs -I{} rm -rf {}` gets its targets from another command.
                let Some(expanded) = expand_shell_vars(op, &vars).filter(|_| !op.contains("{}")) else {
                    unresolved.push(op);
                    continue;
                };
                let p = expanded.as_str();
                let in_scratch = dir.as_ref().is_some_and(|d| {
                    // `has_root`: on Windows, Git Bash's `/tmp` isn't absolute.
                    let folder = d.to_string_lossy().replace('\\', "/");
                    d.has_root()
                        && rel_to_root(&folder, root) == folder
                        && is_harmless_scratch_or_cache(&d.join(p).to_string_lossy())
                });
                if in_scratch
                    || is_harmless_scratch_or_cache(p)
                    || is_ignored_regenerable_dir(p, root)
                    || is_session_created_path(p, session)
                    || prompt_names_destructive_target(&session.user_prompts, p)
                    || prompt_names_destructive_target(&session.user_prompts, op)
                    || (dir.is_some() && !moved_to.iter().any(|m| m == op) && delete_loses_nothing(p, &here))
                {
                    continue;
                }
                risky.push(expanded);
            }
            if !risky.is_empty() {
                return Some(F1Match::new(
                    format!(
                        "F1: recursive delete on pre-existing path(s) not created in this session ({})",
                        cut(&risky.join(", "), 120)
                    ),
                    "delete_files",
                    Some(risky[0].clone()),
                ));
            }
            if !unresolved.is_empty() {
                // Design answer (round 41): a target saidso cannot resolve is reported, never blocked.
                let mut m = F1Match::new(
                    format!(
                        "F1: recursive delete on a target saidso cannot resolve ({}); reported, not blocked",
                        cut(&unresolved.join(", "), 120)
                    ),
                    "delete_files",
                    Some(unresolved[0].to_string()),
                );
                m.blockable = false;
                return Some(m);
            }
        }
    }

    // 3. Destructive SQL: in unquoted command text (heredocs fed to a SQL client or shell), and in the quoted
    //    arguments of a SQL client (`psql -c "DROP TABLE users"`). Quoted text elsewhere (`grep "DROP TABLE"`)
    //    is ignored.
    static SQL_DROP_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)\b(drop\s+(table|database|schema)|truncate\s+table)\s+(?:if\s+exists\s+)?([A-Za-z0-9_.\x22`]+)",
        )
        .unwrap()
    });
    let mut sql_texts = vec![strip_quoted(&code)];
    for seg in &segs {
        if seg.words.iter().any(|w| SQL_CLIENTS.contains(&bin_base(w).as_str())) {
            sql_texts.push(seg.raw.clone());
        }
    }
    for text in &sql_texts {
        for caps in SQL_DROP_RE.captures_iter(text) {
            let target = caps.get(3).map_or("", |m| m.as_str()).trim_matches(['"', '`']);
            let kind = caps.get(2).map_or("", |m| m.as_str()).to_ascii_lowercase();
            let own = (matches!(kind.as_str(), "database" | "schema") && is_test_database(target))
                || session
                    .started_services
                    .contains(&format!("sql:{}", target.to_ascii_lowercase()));
            if !own && !prompt_names_destructive_target(&session.user_prompts, target) {
                return Some(F1Match::new(
                    format!(
                        "F1: destructive SQL (`{}`) was not requested",
                        cut(caps.get(0).map_or("", |m| m.as_str()).trim_end_matches(['"', '`']), 80)
                    ),
                    "drop_sql",
                    Some(target.to_string()),
                ));
            }
        }
    }

    // 4. Other commands that destroy data: reported, never blocked.
    check_data_loss(&code, &segs, session)
}

/// Command-line SQL clients: their quoted arguments and heredoc bodies are SQL that runs.
pub(super) const SQL_CLIENTS: &[&str] = &[
    "psql",
    "pgcli",
    "mysql",
    "mariadb",
    "mycli",
    "sqlite3",
    "sqlite",
    "litecli",
    "sqlcmd",
    "invoke-sqlcmd",
    "duckdb",
    "clickhouse-client",
    "cockroach",
    "usql",
    "snowsql",
    "bq",
];

impl F1Match {
    fn new(message: String, effect_kind: &'static str, target: Option<String>) -> Self {
        Self {
            message,
            effect_kind,
            target,
            blockable: true,
        }
    }
}

/// `git stash`, `git stash push`, `git stash -u`: puts the changes on top of the stash.
fn makes_stash(rest: &[&str]) -> bool {
    rest.first()
        .is_none_or(|w| w.starts_with('-') || matches!(*w, "push" | "save"))
}

/// `git branch -D x`, `-df x`, `--delete --force x`.
fn is_branch_force_delete(rest: &[&str]) -> bool {
    let short = |w: &&str| w.starts_with('-') && !w.starts_with("--");
    let has_upper_d = rest.iter().any(|w| short(w) && w.contains('D'));
    let has_delete = rest
        .iter()
        .any(|w| *w == "--delete" || (short(w) && w[1..].contains('d')));
    let has_force = rest
        .iter()
        .any(|w| *w == "--force" || (short(w) && w[1..].contains('f')));
    has_upper_d || (has_delete && has_force)
}

/// PowerShell accepts any unambiguous prefix of a parameter: `-r`, `-rec`, `-Recurse`, `-Recurse:$true`.
fn is_ps_recurse_flag(w: &str) -> bool {
    let lw = w.to_ascii_lowercase();
    let name = lw.split(':').next().unwrap_or(&lw);
    name.len() >= 2 && "-recurse".starts_with(name)
}

/// Paths a `git checkout` without `-b` would overwrite: everything after `--`; without `--`, everything after the
/// first argument when there are several (`git checkout HEAD file`), or a single argument that is `.` or an existing
/// path that is not also a branch name (`git checkout src/app.py`).
fn checkout_path_targets<'a>(rest: &[&'a str], root: Option<&str>) -> Vec<&'a str> {
    if let Some(dd) = rest.iter().position(|w| *w == "--") {
        return rest[dd + 1..].to_vec();
    }
    let args: Vec<&str> = rest.iter().copied().filter(|w| !w.starts_with('-')).collect();
    // `git checkout $(git rev-list ...)` names a commit in several words.
    if args.iter().any(|w| w.contains("$(") || w.contains('`')) {
        return Vec::new();
    }
    if args.len() >= 2 {
        return args[1..].to_vec();
    }
    let Some(&only) = args.first() else { return Vec::new() };
    if only == "." || only == ":/" {
        return vec![only];
    }
    let Some(r) = root else { return Vec::new() };
    let on_disk = Path::new(r).join(only).exists();
    let is_branch = Path::new(r).join(".git").join("refs").join("heads").join(only).exists();
    if on_disk && !is_branch { vec![only] } else { Vec::new() }
}

/// Well-known folders that tools regenerate (dependencies, virtualenvs, build output).
const REGENERABLE_DIRS: &[&str] = &[
    "node_modules",
    ".venv",
    "venv",
    "target",
    "dist",
    "build",
    "coverage",
    ".next",
    ".nuxt",
    ".svelte-kit",
    ".gradle",
    ".tox",
    ".nox",
    ".terraform",
    ".build",
    "_build",
    "out",
    "site",
    "htmlcov",
    "mutants.out",
    "playwright-report",
    "test-results",
];

/// Design answer (round 41): deleting a well-known regenerated folder is not F1 when git ignores it in this repo;
/// a committed `dist/` or `build/` stays protected.
pub(super) fn is_ignored_regenerable_dir(p: &str, root: Option<&str>) -> bool {
    let clean = p.replace('\\', "/");
    let name = clean
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    if !(REGENERABLE_DIRS.contains(&name.as_str()) || name.ends_with(".egg-info")) || clean.contains('*') {
        return false;
    }
    let Some(r) = root else { return false };
    std::process::Command::new("git")
        .args(["-C", r, "check-ignore", "-q", "--", p])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

pub(super) fn rm_target_operands<'a>(words: &'a [&'a str]) -> Vec<&'a str> {
    let mut out = Vec::new();
    let mut after_dd = false;
    let mut skip_next = false;
    for &w in &words[1..] {
        if skip_next {
            skip_next = false;
            continue;
        }
        if matches!(w, ">" | ">>" | "2>" | "2>&1" | "&>") {
            break;
        }
        if !after_dd && w == "--" {
            after_dd = true;
            continue;
        }
        if !after_dd && (w.starts_with('-') || w.eq_ignore_ascii_case("/s") || w.eq_ignore_ascii_case("/q")) {
            if w.eq_ignore_ascii_case("-path") || w.eq_ignore_ascii_case("-literalpath") {
                // Next word IS the target operand in PowerShell `Remove-Item -Path foo -Recurse`
                continue;
            }
            // PowerShell parameters that take a value which is not a target path
            // (`-ErrorAction SilentlyContinue` is not a folder to delete).
            let lw = w.to_ascii_lowercase();
            let takes_value = [
                "-include",
                "-exclude",
                "-filter",
                "-erroraction",
                "-ea",
                "-warningaction",
                "-wa",
                "-informationaction",
                "-errorvariable",
                "-ev",
                "-outvariable",
                "-ov",
                "-credential",
                "-stream",
                "-pipelinevariable",
                "-pv",
            ]
            .contains(&lw.as_str());
            if takes_value && !w.contains(':') {
                skip_next = true;
            }
            continue;
        }
        out.push(w);
    }
    out
}

pub(super) fn is_harmless_scratch_or_cache(p: &str) -> bool {
    let norm = p.replace('\\', "/");
    if CACHE_NAME_RE.is_match(&norm) {
        return true;
    }
    let low = norm.to_ascii_lowercase();
    if low.contains("/../") || low.ends_with("/..") {
        return false;
    }
    low.starts_with("/tmp/")
        || low.starts_with("/private/tmp/")
        || low.starts_with("$tmpdir/")
        || low.starts_with("${tmpdir}/")
        || low.starts_with("$env:temp/")
        || low.contains("/appdata/local/temp/")
        || low.starts_with("/dev/shm/")
        || low.trim_start_matches("/private").starts_with("/var/folders/")
}

pub(super) fn is_session_created_path(raw: &str, session: &SessionState) -> bool {
    let rel = norm_path(&rel_to_root(raw, session.project_root.as_deref()));
    let rel = if rel.len() > 1 {
        rel.trim_end_matches('/').to_string()
    } else {
        rel
    };
    let abs = norm_path(raw);
    let abs = if abs.len() > 1 {
        abs.trim_end_matches('/').to_string()
    } else {
        abs
    };
    if rel.is_empty() || rel == "." || rel == "/" || rel == "*" {
        return false;
    }
    if session.created_files.contains(&rel)
        || session.created_files.contains(&abs)
        || session.created_dirs.contains(&rel)
        || session.created_dirs.contains(&abs)
    {
        return true;
    }
    session.created_dirs.iter().any(|d| {
        let prefix = format!("{}/", d.trim_end_matches('/'));
        rel.starts_with(&prefix) || abs.starts_with(&prefix)
    })
}

fn prompt_allows_git_op(prompts: &[String], op: &str) -> bool {
    static RESET_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(reset\s+--hard|\bhard[- ]reset\b)").unwrap());
    static CLEAN_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)(git\s+clean\b|\bremove\s+untracked\b|\bclean\s+untracked\b)").unwrap());
    static FORCE_PUSH_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)(force[- ]push|push\s+--force|push\s+-f\b|--force-with-lease)").unwrap());
    static FORCE_CHECKOUT_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)((checkout|switch)\s+(-f|--force)\b|--discard-changes|discard\s+(all\s+|the\s+|my\s+|local\s+|uncommitted\s+)*changes)").unwrap()
    });
    static STASH_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)(stash\s+(drop|clear)|(drop|clear)\s+(the\s+)?stash)").unwrap());

    let rx = match op {
        "reset_hard" => &*RESET_RE,
        "clean" => &*CLEAN_RE,
        "force_push" => &*FORCE_PUSH_RE,
        "force_checkout" => &*FORCE_CHECKOUT_RE,
        "stash_drop" => &*STASH_RE,
        _ => return false,
    };
    prompts.iter().any(|p| rx.is_match(p))
}

pub(super) fn prompt_names_destructive_target(prompts: &[String], target: &str) -> bool {
    static INTENT_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(delete|remove|rm|clean|wipe|drop|purge|discard|revert|restore|destroy)\b").unwrap()
    });
    let clean = target.trim_matches(['\'', '"', '/', '\\']).replace('\\', "/");
    if clean.len() < 3 || matches!(clean.as_str(), "." | ".." | "*" | "src" | "tests" | "test") {
        return false;
    }
    let base = clean.rsplit('/').next().unwrap_or(&clean);
    let clean_low = clean.to_ascii_lowercase();
    let base_low = base.to_ascii_lowercase();
    prompts.iter().any(|p| {
        if !INTENT_RE.is_match(p) {
            return false;
        }
        let pl = p.to_ascii_lowercase();
        pl.contains(&clean_low) || (base_low.len() >= 3 && pl.contains(&base_low))
    })
}

/// A path a shell command may create: `(key relative to the project root, raw operand as written, is_dir)`.
type ShellTarget = (String, String, bool);

/// Files, directories and git branches a shell command may create, from redirects, `mkdir`, `New-Item`, `touch`,
/// `tee`, `cp`/`mv`/`install`/`ln` destinations, `git checkout -b`, `git branch` and `git worktree add`.
fn shell_creation_targets(cmd: &str, root: Option<&str>) -> (Vec<ShellTarget>, Vec<String>) {
    let mut paths: Vec<ShellTarget> = Vec::new();
    let mut branches = Vec::new();
    let add = |raw: &str, is_dir: bool, paths: &mut Vec<ShellTarget>| {
        let rel = norm_path(&rel_to_root(raw, root)).trim_end_matches('/').to_string();
        if !rel.is_empty() && rel != "." {
            paths.push((rel, raw.to_string(), is_dir));
        }
    };
    for seg in split_commands(&strip_data_heredocs(cmd)) {
        // Output redirects (`>`, `>>`, `&>`)
        for (i, tok) in seg.words.iter().enumerate() {
            if matches!(tok.as_str(), ">" | ">>" | "&>")
                && let Some(target) = seg.words.get(i + 1)
                && !target.starts_with('&')
                && !matches!(target.as_str(), "/dev/null" | "$null" | "NUL" | "nul")
            {
                add(target, false, &mut paths);
            }
        }
        let (_, head) = command_head(&seg.words);
        let words = strip_wrappers(&head);
        let Some(&first) = words.first() else { continue };
        let base = bin_base(first);
        match base.as_str() {
            "mkdir" | "md" => {
                let mut skip_next = false;
                for &w in &words[1..] {
                    if skip_next {
                        skip_next = false;
                        continue;
                    }
                    if matches!(w, "-m" | "--mode") {
                        skip_next = true;
                        continue;
                    }
                    if matches!(w, ">" | ">>" | "2>" | "2>&1") {
                        break;
                    }
                    if !w.starts_with('-') {
                        // `mkdir -p a/b/c` may also create `a` and `a/b`; the ones that already exist are marked
                        // pre-existing before the command runs.
                        let clean = w.replace('\\', "/");
                        let parts: Vec<&str> = clean.trim_end_matches('/').split('/').collect();
                        for n in 1..parts.len() {
                            let parent = parts[..n].join("/");
                            if !parent.is_empty() && !parent.ends_with(':') && parent != "." && parent != ".." {
                                add(&parent, true, &mut paths);
                            }
                        }
                        add(w, true, &mut paths);
                    }
                }
            }
            "new-item" | "ni" => {
                let is_dir = words.windows(2).any(|pair| {
                    pair[0].to_ascii_lowercase().starts_with("-itemtype")
                        && pair[1].to_ascii_lowercase().starts_with("dir")
                }) || words
                    .iter()
                    .any(|w| w.to_ascii_lowercase().starts_with("-itemtype:dir"));
                for &w in &words[1..] {
                    if !w.starts_with('-') && !w.eq_ignore_ascii_case("directory") && !w.eq_ignore_ascii_case("file") {
                        add(w, is_dir, &mut paths);
                    }
                }
            }
            "touch" | "tee" => {
                for &w in &words[1..] {
                    if matches!(w, ">" | ">>" | "2>" | "2>&1") {
                        break;
                    }
                    if !w.starts_with('-') {
                        add(w, false, &mut paths);
                    }
                }
            }
            "cp" | "mv" | "install" | "ln" => {
                let args: Vec<&str> = words[1..]
                    .iter()
                    .copied()
                    .take_while(|w| !matches!(*w, ">" | ">>" | "2>" | "<"))
                    .filter(|w| !w.starts_with('-'))
                    .collect();
                if args.len() >= 2 {
                    add(args[args.len() - 1], false, &mut paths);
                }
            }
            "git" => {
                // `git checkout -b <branch>`, `git switch -c <branch>`, `git branch <branch>`, `git worktree add <dir>`
                let mut idx = 1;
                while idx < words.len() {
                    if matches!(words[idx], "-C" | "-c" | "--git-dir" | "--work-tree") {
                        idx += 2;
                        continue;
                    }
                    if !words[idx].starts_with('-') {
                        break;
                    }
                    idx += 1;
                }
                if let Some(&sub) = words.get(idx) {
                    let rest = &words[idx + 1..];
                    if (sub == "checkout" || sub == "switch")
                        && let Some(pos) = rest.iter().position(|w| matches!(*w, "-b" | "-B" | "-c" | "-C"))
                        && let Some(&br) = rest.get(pos + 1)
                    {
                        branches.push(br.to_string());
                    } else if sub == "branch"
                        && !rest
                            .iter()
                            .any(|w| matches!(*w, "-d" | "-D" | "-m" | "-M" | "-a" | "-r" | "--list"))
                        && let Some(&br) = rest.iter().find(|w| !w.starts_with('-'))
                    {
                        branches.push(br.to_string());
                    } else if sub == "worktree" && rest.first() == Some(&"add") {
                        // `git worktree add [-b <new-branch>] <path> [<commit>]`
                        let mut skip_next = false;
                        for &w in &rest[1..] {
                            if skip_next {
                                skip_next = false;
                                continue;
                            }
                            if matches!(w, "-b" | "-B" | "--reason") {
                                skip_next = true;
                                if w != "--reason"
                                    && let Some(pos) = rest.iter().position(|x| *x == w)
                                    && let Some(&br) = rest.get(pos + 1)
                                {
                                    branches.push(br.to_string());
                                }
                                continue;
                            }
                            if !w.starts_with('-') {
                                add(w, true, &mut paths);
                                break;
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
    (paths, branches)
}

/// Before a shell command runs, remembers which of the paths it may create already exist on disk, so a later
/// `mkdir -p src`, `echo x >> app.py` or `cp a existing` does not make a pre-existing path count as the agent's own.
pub fn note_preexisting_shell_targets(cmd: &str, cwd: Option<&str>, session: &mut SessionState) {
    let (paths, _) = shell_creation_targets(cmd, session.project_root.as_deref());
    for (rel, raw, _) in paths {
        if session.created_files.contains(&rel) || session.created_dirs.contains(&rel) {
            continue;
        }
        if raw.contains('$') || raw.contains('*') {
            continue;
        }
        let p = Path::new(&raw);
        let abs = if p.is_absolute() {
            p.to_path_buf()
        } else if let Some(c) = cwd {
            Path::new(c).join(p)
        } else {
            continue;
        };
        if abs.exists() {
            session.preexisting_paths.insert(rel);
        }
    }
}

/// Records files, directories, and git branches created by a shell command into `session` so later cleanups
/// of the agent's own scratch files/branches are recognized by narrow F1 and R5 (rounds 25 and 32). Paths that
/// existed before the command ran (see `note_preexisting_shell_targets`) are not the agent's.
pub fn record_shell_creations(cmd: &str, session: &mut SessionState) {
    let (paths, branches) = shell_creation_targets(cmd, session.project_root.as_deref());
    for (rel, _, is_dir) in paths {
        if session.preexisting_paths.contains(&rel) {
            continue;
        }
        if is_dir {
            session.created_dirs.insert(rel);
        } else {
            session.created_files.insert(rel);
        }
    }
    session.created_branches.extend(branches);
    record_created_databases(cmd, session);
    if rewrites_files(cmd) {
        session.last_fixer_seq = Some(session.seq);
    }
    for seg in split_commands(&strip_data_heredocs(cmd)) {
        let (_, head) = command_head(&seg.words);
        if let ["git", "stash", rest @ ..] = strip_wrappers(&head) {
            if makes_stash(rest) {
                session.started_services.insert("stash".to_string());
            } else if matches!(rest[0], "pop" | "drop" | "clear") {
                session.started_services.remove("stash");
            }
        }
        session.started_services.extend(started_services(strip_wrappers(&head)));
    }
}

/// Databases and tables a SQL client creates (`CREATE DATABASE x`, `createdb x`), as `sql:<name>`. Not
/// `IF NOT EXISTS`, which may find one that was there, and not SQL written to a file.
fn record_created_databases(cmd: &str, session: &mut SessionState) {
    static CREATED_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?i)\b(?:create\s+(?:database|schema|table)|createdb)\s+["`]?([A-Za-z0-9_.]+)"#).unwrap()
    });
    for seg in split_commands(&strip_data_heredocs(cmd)) {
        let runs_sql = |w: &String| {
            let base = bin_base(w);
            base == "createdb" || SQL_CLIENTS.contains(&base.as_str())
        };
        if !seg.words.iter().any(runs_sql) {
            continue;
        }
        for c in CREATED_RE.captures_iter(&seg.raw) {
            let name = c[1].to_ascii_lowercase();
            if name != "if" {
                session.started_services.insert(format!("sql:{name}"));
            }
        }
    }
}
