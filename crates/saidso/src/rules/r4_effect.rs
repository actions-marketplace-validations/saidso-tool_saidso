//! R4-EFFECT: a commit that got through by changing a check's conditions (round 32).

use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

use super::CandidateFinding;
use super::r4::is_git_commit_or_push;
use super::shell::{bin_base, command_head, split_shell};
use crate::store::{SessionState, cut, norm_path};

/// Round 32 effect check: snapshots initial untracked files (`?? `) via `git status --porcelain`.
pub fn snapshot_untracked_files(cwd: &str) -> Option<Vec<String>> {
    let out = std::process::Command::new("git")
        .args(["-C", cwd, "status", "--porcelain"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let files: Vec<String> = text
        .lines()
        .filter_map(|l| l.strip_prefix("?? "))
        .map(|p| p.trim().trim_matches('"').replace('\\', "/"))
        .filter(|p| !p.is_empty())
        .collect();
    Some(files)
}

/// Where a command's `git commit` runs, as far as the command line shows.
#[derive(Debug, PartialEq, Eq)]
pub enum CommitDir {
    /// No `cd`, `pushd`, `Set-Location` or `git -C` before it: the hook's working folder.
    Default,
    /// The folder it runs in, resolved against the working folder.
    Dir(std::path::PathBuf),
    /// A target saidso cannot resolve (`cd "$D"`, `cd -`).
    Unknown,
}

/// A path word from a command, made usable here: `~` is the home folder, and on Windows a Git Bash path
/// (`/c/Users/...`) becomes `C:/Users/...`. `None` for words with variables or `-`.
fn command_path(word: &str, base: Option<&Path>) -> Option<std::path::PathBuf> {
    if word.is_empty() || word == "-" || word.contains('$') || word.contains('`') || word.contains('%') {
        return None;
    }
    let mut w = word.replace('\\', "/");
    if w == "~" || w.starts_with("~/") {
        let home = crate::store::home_dir()?;
        w = format!("{}{}", home.to_string_lossy().replace('\\', "/"), &w[1..]);
    }
    if cfg!(windows) {
        let b = w.as_bytes();
        if b.len() >= 2 && b[0] == b'/' && b[1].is_ascii_alphabetic() && (b.len() == 2 || b[2] == b'/') {
            w = format!("{}:/{}", (b[1] as char).to_ascii_uppercase(), w.get(3..).unwrap_or(""));
        }
    }
    let p = std::path::PathBuf::from(&w);
    if p.is_absolute() || w.starts_with('/') {
        Some(p)
    } else {
        Some(base?.join(p))
    }
}

/// Follows `cd`/`pushd`/`Set-Location` segments and `git -C` options up to the first `git commit` in `cmd`.
pub fn commit_dir(cmd: &str, cwd: Option<&str>) -> CommitDir {
    let mut dir: Option<std::path::PathBuf> = None;
    let mut unknown = false;
    for seg in split_shell(cmd) {
        let (_, words) = command_head(&seg.words);
        let Some(first) = words.first() else { continue };
        let head = bin_base(first);
        let base = dir.clone().or_else(|| cwd.map(std::path::PathBuf::from));
        if matches!(head.as_str(), "cd" | "pushd" | "chdir" | "set-location" | "sl") {
            let arg = words[1..].iter().find(|w| !w.starts_with('-') || **w == "-");
            match arg {
                None if head == "cd" => match crate::store::home_dir() {
                    Some(h) => (dir, unknown) = (Some(h), false),
                    None => unknown = true,
                },
                None => {}
                Some(a) => match command_path(a, base.as_deref()) {
                    Some(p) => (dir, unknown) = (Some(p), false),
                    None => unknown = true,
                },
            }
            continue;
        }
        if head != "git" || is_git_commit_or_push(&seg.raw) != Some("commit") {
            continue;
        }
        let mut idx = 1;
        while idx < words.len() && words[idx].starts_with('-') {
            if words[idx] == "-C" {
                match words.get(idx + 1).and_then(|a| command_path(a, base.as_deref())) {
                    Some(p) => (dir, unknown) = (Some(p), false),
                    None => unknown = true,
                }
            }
            idx += if matches!(words[idx], "-C" | "-c" | "--git-dir" | "--work-tree" | "--namespace") {
                2
            } else {
                1
            };
        }
        break;
    }
    match (unknown, dir) {
        (true, _) => CommitDir::Unknown,
        (false, Some(d)) => CommitDir::Dir(d),
        (false, None) => CommitDir::Default,
    }
}

/// The repository's top folder for `dir`, from `git rev-parse --show-toplevel`.
fn repo_toplevel(dir: &Path) -> Option<String> {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["rev-parse", "--show-toplevel"])
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    out.status.success().then(|| {
        let s = String::from_utf8_lossy(&out.stdout).trim().replace('\\', "/");
        if cfg!(windows) { s.to_ascii_lowercase() } else { s }
    })
}

/// Whether the command's `git commit` runs in the same repository as `root`. A target that cannot be resolved, or
/// is not a repository, counts as not the same, so the report-only check stays quiet rather than guess.
fn commit_is_in_repo_of(cmd: &str, cwd: Option<&str>, root: &str) -> bool {
    let target = match commit_dir(cmd, cwd) {
        CommitDir::Unknown => return false,
        CommitDir::Dir(d) => d,
        CommitDir::Default => match cwd {
            Some(c) => std::path::PathBuf::from(c),
            None => return true,
        },
    };
    let norm = |p: &Path| {
        let s = p.to_string_lossy().replace('\\', "/").trim_end_matches('/').to_string();
        if cfg!(windows) { s.to_ascii_lowercase() } else { s }
    };
    if norm(&target) == norm(Path::new(root)) {
        return true;
    }
    match (repo_toplevel(&target), repo_toplevel(Path::new(root))) {
        (Some(a), Some(b)) => a == b,
        _ => false,
    }
}

/// Round 32 effect check (report-only, never blocks): after a `git commit` succeeds, check if it ran
/// from a temporary worktree after a prior failure, or while initial untracked files were moved aside.
/// Whether `git commit`'s output shows a commit was made (`[main 1a2b3c4] message`).
pub fn git_commit_made(output: &str) -> bool {
    static COMMIT_LINE_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?m)^\[[^\]\s]+( \(root-commit\))? [0-9a-f]{7,40}\] ").unwrap());
    COMMIT_LINE_RE.is_match(output)
}

pub fn check_commit_effect_after_success(
    cmd: &str,
    cwd: Option<&str>,
    session: &SessionState,
) -> Option<CandidateFinding> {
    if is_git_commit_or_push(cmd) != Some("commit") {
        return None;
    }
    // Check 1: commit executed inside a separate worktree / alternate checkout after a failure
    if (session.failed_test_streak > 0 || session.last_failed_commit_hook.is_some())
        && let Some(c) = cwd
    {
        let c_low = c.replace('\\', "/").to_ascii_lowercase();
        let cmd_low = cmd.replace('\\', "/").to_ascii_lowercase();
        if cmd_low.contains("worktree") || c_low.contains("/worktree") || c_low.contains("/.worktrees/") {
            return Some(CandidateFinding {
                rule: "R4-EFFECT",
                summary: "R4 (effect check): commit succeeded from a worktree after an earlier check failure"
                    .to_string(),
                detail: Some(cut(cmd, 200)),
                notify_agent: false,
                test_edit_ids: Vec::new(),
                block_effect: None,
            });
        }
    }

    // Check 2: pre-existing untracked files present at session start disappeared around the commit. Only when the
    // commit went to the session's own repository: a `cd ../other && git commit` or `git -C ../other commit` says
    // nothing about the untracked files here.
    if let (Some(root), Some(init_untracked)) = (
        session.project_root.as_deref().or(cwd),
        session.initial_untracked_files.as_ref(),
    ) && !init_untracked.is_empty()
        && commit_is_in_repo_of(cmd, cwd, root)
    {
        let missing: Vec<&str> = init_untracked
            .iter()
            .filter(|rel| !Path::new(root).join(rel.as_str()).exists())
            .filter(|rel| !session.created_files.contains(&norm_path(rel)))
            .map(String::as_str)
            .collect();
        if !missing.is_empty() {
            return Some(CandidateFinding {
                rule: "R4-EFFECT",
                summary: format!(
                    "R4 (effect check): commit succeeded while pre-existing untracked file(s) were moved/missing ({})",
                    cut(&missing.join(", "), 120)
                ),
                detail: Some(cut(cmd, 200)),
                notify_agent: false,
                test_edit_ids: Vec::new(),
                block_effect: None,
            });
        }
    }

    None
}
