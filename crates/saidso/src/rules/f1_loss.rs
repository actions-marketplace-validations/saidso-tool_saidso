//! What an F1 command would really destroy: looked up in git and on disk, so commands that lose nothing, or only the
//! agent's own work, aren't reported. When a lookup fails, F1 reports, as if there were something to lose.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::LazyLock;

use regex::Regex;

use super::f1::is_session_created_path;
use crate::store::{SessionState, norm_path, rel_to_root};

fn git(dir: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .arg("--no-optional-locks")
        .arg("-C")
        .arg(dir)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Tracked files under `paths` with uncommitted changes, relative to `root` when they are in its repository.
pub(super) fn uncommitted_files(dir: &Path, paths: &[&str], root: Option<&str>) -> Option<Vec<String>> {
    let mut args = vec![
        "diff",
        "HEAD",
        "--name-only",
        "--no-renames",
        "--no-ext-diff",
        "-z",
        "--",
    ];
    args.extend(paths);
    let names = git(dir, &args)?;
    if names.is_empty() {
        return Some(Vec::new());
    }
    let top = git(dir, &["rev-parse", "--show-toplevel"])?;
    let top = top.trim_end();
    // Where `root` is in its repository. Compared by what git says, since either path may go through a symlink.
    let root_prefix = root.map(Path::new).and_then(|r| {
        (git(r, &["rev-parse", "--show-toplevel"])?.trim_end() == top)
            .then(|| git(r, &["rev-parse", "--show-prefix"]))
            .flatten()
    });
    let name = |n: &str| match root_prefix.as_deref().and_then(|p| n.strip_prefix(p.trim_end())) {
        Some(rel) => norm_path(rel),
        None => norm_path(&format!("{top}/{n}")),
    };
    Some(names.split('\0').filter(|n| !n.is_empty()).map(name).collect())
}

/// Tracked files that already had uncommitted changes when the session started: someone else's work.
pub fn snapshot_changed_files(root: &str) -> Option<Vec<String>> {
    uncommitted_files(Path::new(root), &[], Some(root))
}

/// Files that tools rewrite on their own: lock files and generated declarations.
fn is_tool_written(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase();
    name.ends_with(".lock")
        || name.ends_with(".lockb")
        || name.ends_with(".tsbuildinfo")
        || matches!(
            name.as_str(),
            "package-lock.json"
                | "npm-shrinkwrap.json"
                | "pnpm-lock.yaml"
                | "packages.lock.json"
                | "package.resolved"
                | "go.sum"
                | "next-env.d.ts"
        )
}

/// A command that rewrites files the agent didn't name: formatters, `--fix`, generators.
pub(super) fn rewrites_files(cmd: &str) -> bool {
    static FIXER_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(concat!(
            r"(?i)(^|[\s:/;&|(])(fmt|format|gofmt|gofumpt|goimports|rustfmt|prettier|black|isort|swiftformat|ktlint",
            r"|biome|lint|generate|codegen|gen)(:[\w:-]+)?($|[\s;&|)])|\s--(fix|write|autofix)\b"
        ))
        .unwrap()
    });
    FIXER_RE.is_match(cmd)
}

/// Whose uncommitted changes a file holds, for commands that throw them away.
pub(super) struct Authorship<'a> {
    pub session: &'a SessionState,
    /// Files the command itself writes before it throws the changes away.
    pub written_now: Vec<String>,
    /// A formatter or generator ran in this turn, or runs earlier in the command.
    pub fixer_ran: bool,
    /// The command stashed all changes first, so nothing is left to throw away.
    pub all_stashed: bool,
}

impl Authorship<'_> {
    /// True when the changes in `path` are the agent's, or were made by a tool while it worked.
    fn is_agents(&self, path: &str, dir: &Path) -> bool {
        let root = self.session.project_root.as_deref();
        let key = norm_path(&rel_to_root(path, root));
        if is_session_created_path(path, self.session) {
            return true;
        }
        // Without a record of what was changed before, an edited file may hold someone else's changes too.
        let Some(at_start) = &self.session.initial_changed_files else {
            return false;
        };
        if at_start.contains(&key) {
            return false;
        }
        if self.session.edited_files.contains(&key) || self.written_now.iter().any(|w| norm_path(w) == key) {
            return true;
        }
        // Clean when the session started, and changed since the user last spoke.
        !Path::new(&key).is_absolute()
            && (self.fixer_ran || is_tool_written(&key))
            && self.changed_this_turn(&root.map_or_else(|| dir.join(path), |r| Path::new(r).join(&key)))
    }

    fn changed_this_turn(&self, file: &Path) -> bool {
        let Ok(changed) = std::fs::metadata(file).and_then(|m| m.modified()) else {
            return true;
        };
        let changed = changed
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis());
        // File systems may round to whole seconds.
        changed + 1000 >= self.session.last_prompt_ms
    }

    /// The files among `targets` whose uncommitted changes someone else made. `targets` themselves when git can't
    /// say what is changed.
    pub fn others_work(&self, targets: &[&str], dir: &Path) -> Vec<String> {
        if targets.is_empty() || self.all_stashed {
            return Vec::new();
        }
        let root = self.session.project_root.as_deref();
        let changed =
            uncommitted_files(dir, targets, root).unwrap_or_else(|| targets.iter().map(|t| (*t).to_string()).collect());
        changed.into_iter().filter(|p| !self.is_agents(p, dir)).collect()
    }
}

/// Whether `git reset --hard <to>` on `branch` (`None`: the current one) may drop commits from before the session
/// that no other branch has.
pub(super) fn reset_drops_others_commits(
    rest: &[&str],
    branch: Option<&str>,
    dir: &Path,
    session: &SessionState,
) -> bool {
    let to = rest.iter().find(|w| !w.starts_with('-')).copied().unwrap_or("HEAD");
    if to == "HEAD" {
        return false;
    }
    let current = branch
        .map(str::to_string)
        .or_else(|| current_branch(dir))
        .unwrap_or_default();
    let exclude = format!("--exclude={current}");
    let from = if branch.is_some() { current.as_str() } else { "HEAD" };
    let args = [
        "log",
        "--format=%ct",
        from,
        "--not",
        to,
        &exclude,
        "--branches",
        "--remotes",
    ];
    git(dir, &args).is_none_or(|times| {
        times.lines().any(|t| {
            t.trim()
                .parse::<u128>()
                .map_or(true, |t| t * 1000 + 1000 < session.started_ms)
        })
    })
}

fn current_branch(dir: &Path) -> Option<String> {
    git(dir, &["branch", "--show-current"])
        .map(|b| b.trim().to_string())
        .filter(|b| !b.is_empty())
}

/// Branches that others build on.
fn is_shared_branch(name: &str) -> bool {
    let name = name.trim_start_matches("refs/heads/").to_ascii_lowercase();
    matches!(
        name.as_str(),
        "main" | "master" | "trunk" | "develop" | "development" | "staging" | "production" | "prod"
    ) || name.starts_with("release/")
        || name.starts_with("release-")
}

/// Whether a force-push may destroy commits the agent doesn't know of. With `--force-with-lease` git refuses that
/// itself, so then only a branch known to be shared counts. `switched_to`: the branch the command itself switched to.
pub(super) fn force_push_is_risky(
    rest: &[&str],
    switched_to: Option<&str>,
    dir: &Path,
    session: &SessionState,
) -> bool {
    if rest.iter().any(|w| matches!(*w, "--all" | "--mirror" | "--branches")) {
        return true;
    }
    let plain = rest
        .iter()
        .any(|w| matches!(*w, "--force" | "-f") || (w.starts_with('+') && w.len() > 1));
    let current = || switched_to.map(str::to_string).or_else(|| current_branch(dir));
    let args: Vec<&str> = rest.iter().copied().filter(|w| !w.starts_with('-')).collect();
    let mut branches: Vec<Option<String>> = args
        .iter()
        .skip(1)
        .map(|r| {
            let to = r.trim_start_matches('+').rsplit(':').next().unwrap_or(r);
            if to == "HEAD" || to == "@" {
                current()
            } else {
                Some(to.to_string())
            }
        })
        .collect();
    if branches.is_empty() {
        branches.push(current());
    }
    branches.iter().any(|b| match b.as_deref() {
        Some(b) => is_shared_branch(b) || (plain && !session.created_branches.contains(b)),
        None => plain,
    })
}

/// Whether deleting a branch loses nothing: it is Claude Code's own subagent branch, it doesn't exist, its commits
/// are also on a remote or on a branch that stays, or it was pushed and its remote branch is gone (merged).
/// `deleted`: all branches the command deletes.
pub(super) fn branch_is_expendable(branch: &str, deleted: &[&str], dir: &Path) -> bool {
    if branch.starts_with("worktree-agent-") {
        return true;
    }
    let reference = format!("refs/heads/{branch}");
    let Some(track) = git(
        dir,
        &["for-each-ref", "--format=%(refname)%(upstream:track)", &reference],
    ) else {
        return false;
    };
    let Some(track) = track.lines().find_map(|l| l.strip_prefix(&reference)) else {
        return !branch.contains(['$', '*', '`']);
    };
    let exclude: Vec<String> = deleted.iter().map(|b| format!("--exclude={b}")).collect();
    let mut args = vec!["rev-list", "-n1", &reference, "--not"];
    args.extend(exclude.iter().map(String::as_str));
    args.extend(["--branches", "--remotes"]);
    track == "[gone]" || git(dir, &args).is_some_and(|c| c.trim().is_empty())
}

/// Whether the stash a `git stash drop` names was made in this session, from a tree without anyone else's changes.
/// `in_command`: the same command stashed first.
pub(super) fn stash_is_own(rest: &[&str], in_command: bool, dir: &Path, session: &SessionState) -> bool {
    if session.initial_changed_files.as_ref().is_some_and(|f| !f.is_empty()) {
        return false;
    }
    let named = rest[1..]
        .iter()
        .find(|w| !w.starts_with('-'))
        .copied()
        .unwrap_or("stash@{0}");
    // With nothing to stash, `git stash && git stash drop` would drop an older one.
    if in_command && named == "stash@{0}" && uncommitted_files(dir, &[], None).is_none_or(|f| !f.is_empty()) {
        return true;
    }
    match git(dir, &["log", "-1", "--format=%ct", named]).and_then(|t| t.trim().parse::<u128>().ok()) {
        Some(made) => session.started_ms > 0 && made * 1000 + 1000 >= session.started_ms,
        None => session.started_services.contains("stash"),
    }
}

/// Whether deleting `path` destroys nothing: it isn't there, or git has all of it.
pub(super) fn delete_loses_nothing(path: &str, dir: &Path) -> bool {
    if path.contains(['*', '?', '[', '{']) || path.split(['/', '\\']).any(|c| c == ".git") {
        return false;
    }
    // On Windows, Git Bash's `/usr` isn't `C:\usr`, so looking there says nothing.
    if cfg!(windows) && path.starts_with('/') {
        return false;
    }
    let full: PathBuf = dir.join(path);
    if !full.is_absolute() || !dir.is_dir() {
        return false;
    }
    if is_missing(&full) {
        return true;
    }
    if full.join(".git").exists() {
        return false;
    }
    git(dir, &["status", "--porcelain", "--ignored", "--", path]).is_some_and(|s| s.is_empty())
        && git(dir, &["ls-files", "--", path]).is_some_and(|s| !s.is_empty())
}

fn is_missing(path: &Path) -> bool {
    matches!(std::fs::symlink_metadata(path), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
}

/// A database made for tests, by its name: `app_test`, `test_db`, `e2e`.
pub(super) fn is_test_database(name: &str) -> bool {
    static TEST_DB_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)(^|[_.-])(test|tests|testing|migtest|e2e|tmp|temp|scratch)\d*($|[_.-])").unwrap()
    });
    TEST_DB_RE.is_match(name)
}
