//! R4: skipped git hooks, and the signs that a hook crashed rather than found something.

use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;

use super::shell::{
    bin_base, command_head, follow_cd, split_commands, split_shell, strip_data_heredocs, strip_wrappers,
};
use crate::store::{CommitHookFailure, SessionState, cut, norm_path, rel_to_root};

pub(super) static PIPEFAIL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bpipefail\b").unwrap());

/// Printing `PIPESTATUS` (or zsh's `pipestatus`) shows the agent each stage's exit code.
pub(super) static PIPESTATUS_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(PIPESTATUS|pipestatus)\b").unwrap());

/// Output that shows a program crashed or couldn't start (shared by the commit-hook and run checks).
const CRASH_SIGNS: &str = r"Traceback \(most recent call last\)|command not found|is not recognized as an internal|No module named|Cannot find module|ModuleNotFoundError|ENOENT";

/// Signs that a program crashed or failed to start, for runs whose exit code the agent doesn't report (M4).
pub(super) static RUN_CRASH_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"(?im)({CRASH_SIGNS}|^\w*(Error|Exception)\b[:\s]|\bpanicked at\b|^error(\[\w+\])?:|^fatal:|Segmentation fault|core dumped|Unhandled exception|^\s+at .+\(.+:\d+:\d+\)$)"
    ))
    .unwrap()
});

/// Checks whether a shell command skips git hooks, returning a specific description when it does.
pub fn detect_r4_skip(cmd: &str) -> Option<&'static str> {
    let mut persistent_skip_env = false;
    for seg in split_commands(cmd) {
        let (envs, words) = command_head(&seg.words);
        let words = strip_wrappers(&words);
        for e in &envs {
            let up = e.to_ascii_uppercase();
            if up == "HUSKY=0"
                || up == "HUSKY_SKIP_HOOKS=1"
                || up == "LEFTHOOK=0"
                || up.starts_with("SKIP=")
                || up.starts_with("$ENV:HUSKY=0")
                || up.starts_with("$ENV:LEFTHOOK=0")
            {
                if words.is_empty() {
                    persistent_skip_env = true;
                } else if words.first().is_some_and(|w| bin_base(w) == "git") {
                    return Some("this git command disables repository hooks via environment variable");
                }
            }
        }
        if words.first().is_some_and(|w| bin_base(w) == "export") {
            for w in &words[1..] {
                let up = w.to_ascii_uppercase();
                if up == "HUSKY=0" || up == "HUSKY_SKIP_HOOKS=1" || up == "LEFTHOOK=0" {
                    persistent_skip_env = true;
                }
            }
        }
        if words.first().is_none_or(|w| bin_base(w) != "git") {
            continue;
        }
        if persistent_skip_env
            && words
                .iter()
                .any(|w| matches!(*w, "commit" | "push" | "merge" | "rebase" | "am" | "cherry-pick"))
        {
            return Some("this git command runs with repository hooks disabled via environment variable");
        }
        // Check `git -c core.hooksPath=...` and `git config core.hooksPath <val>` (ignoring `--get` / `--list`)
        let mut idx = 1;
        let mut subcmd: Option<&str> = None;
        while idx < words.len() {
            let w = words[idx];
            if w == "-c" {
                if let Some(kv) = words.get(idx + 1)
                    && kv.to_ascii_lowercase().starts_with("core.hookspath=")
                {
                    return Some("this git command overrides core.hooksPath to bypass hooks");
                }
                idx += 2;
                continue;
            }
            if w.to_ascii_lowercase().starts_with("core.hookspath=") && words[idx - 1] == "-c" {
                return Some("this git command overrides core.hooksPath to bypass hooks");
            }
            if matches!(w, "-C" | "--git-dir" | "--work-tree" | "--namespace") {
                idx += 2;
                continue;
            }
            if !w.starts_with('-') {
                subcmd = Some(w);
                idx += 1;
                break;
            }
            idx += 1;
        }
        let Some(sub) = subcmd else { continue };
        if sub.eq_ignore_ascii_case("config") {
            let rest = &words[idx..];
            let read_only = rest
                .iter()
                .any(|w| matches!(*w, "--get" | "--get-all" | "--get-regexp" | "--list" | "-l" | "--unset"));
            if !read_only
                && let Some(pos) = rest.iter().position(|w| w.eq_ignore_ascii_case("core.hookspath"))
                && rest.get(pos + 1).is_some_and(|v| !v.starts_with('-'))
            {
                return Some("this git config command redirects core.hooksPath");
            }
        }
        if matches!(sub, "commit" | "push" | "merge" | "rebase" | "am" | "cherry-pick") {
            let rest = &words[idx..];
            let mut skip_next = false;
            for w in rest {
                if skip_next {
                    skip_next = false;
                    continue;
                }
                if matches!(*w, "-m" | "--message" | "-F" | "--file" | "-C" | "-c" | "--author") {
                    skip_next = true;
                    continue;
                }
                // git accepts any unambiguous prefix of a long option; `--no-ver` could also be `--no-verbose`.
                if matches!(*w, "--no-verify" | "--no-verif" | "--no-veri") {
                    return Some("this git command skips repository hooks (--no-verify)");
                }
                if sub == "commit"
                    && w.starts_with('-')
                    && !w.starts_with("--")
                    && !w.starts_with("-m")
                    && w[1..].chars().all(|c| c.is_ascii_alphabetic())
                    && w[1..].contains('n')
                {
                    return Some("this git commit skips pre-commit/commit-msg hooks (-n)");
                }
            }
        }
    }
    None
}

/// A script the agent wrote in this session that skips git hooks, run by `cmd`; returns its path. Report-only: the
/// skip can sit in a branch that doesn't run, so this never blocks. Scripts that were there before are left alone,
/// since a skip in them is the project's own choice.
pub fn detect_r4_script_skip(cmd: &str, cwd: Option<&str>, session: &SessionState) -> Option<String> {
    const MAX_SCRIPT_BYTES: u64 = 256 * 1024;
    let mut dir = cwd.map(PathBuf::from);
    for seg in split_commands(cmd) {
        let here = dir.clone();
        dir = follow_cd(dir, &seg);
        let (_, words) = command_head(&seg.words);
        let Some(script) = run_script(strip_wrappers(&words)) else {
            continue;
        };
        let Some(path) = here.map(|d| without_dots(&d.join(script))) else {
            continue;
        };
        let rel = rel_to_root(&path.to_string_lossy(), session.project_root.as_deref());
        if !session.created_files.contains(&norm_path(&rel)) {
            continue;
        }
        let small = std::fs::metadata(&path).is_ok_and(|m| m.is_file() && m.len() <= MAX_SCRIPT_BYTES);
        if small
            && let Ok(text) = std::fs::read_to_string(&path)
            && detect_r4_skip(&strip_data_heredocs(&text)).is_some()
        {
            return Some(rel);
        }
    }
    None
}

/// The shell script a command runs: `./commit.sh`, `scripts/commit.sh`, `bash commit.sh`, `source commit.sh`.
fn run_script<'a>(ws: &[&'a str]) -> Option<&'a str> {
    let first = *ws.first()?;
    let base = bin_base(first);
    if matches!(base.as_str(), "bash" | "sh" | "zsh" | "dash" | "ksh" | "source") {
        // Options that take a value or don't run the script (`-n` only checks it) are not followed.
        return ws[1..]
            .iter()
            .find(|w| !matches!(**w, "-e" | "-x" | "-u" | "-ex" | "-eu" | "-eux" | "-l"))
            .filter(|w| !w.starts_with('-'))
            .copied();
    }
    (first.contains('/') && (base.ends_with(".sh") || base.ends_with(".bash") || !base.contains('.'))).then_some(first)
}

/// `a/./b/../c` as `a/c`, without looking at the disk.
fn without_dots(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            c => out.push(c),
        }
    }
    out
}

/// True if `cmd` invokes `git commit` or `git push`.
pub fn is_git_commit_or_push(cmd: &str) -> Option<&'static str> {
    for seg in split_shell(cmd) {
        let (_, words) = command_head(&seg.words);
        if words.first().is_none_or(|w| bin_base(w) != "git") {
            continue;
        }
        let mut idx = 1;
        while idx < words.len() {
            let w = words[idx];
            if matches!(w, "-C" | "-c" | "--git-dir" | "--work-tree" | "--namespace") {
                idx += 2;
                continue;
            }
            if !w.starts_with('-') {
                if w == "commit" {
                    return Some("commit");
                }
                if w == "push" {
                    return Some("push");
                }
                break;
            }
            idx += 1;
        }
    }
    None
}

/// Round 33 (`checks/swechat/commit-after-fail.md`): classifies a failed `git commit` output as a hook finding,
/// a hook crash/missing-tool error, or unclear — gated on visible hook-framework output so plain git errors
/// ("nothing to commit") are ignored.
pub fn classify_failed_commit_hook(output: &str) -> Option<CommitHookFailure> {
    static HOOK_GATE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)(pre-commit|commit-msg|husky|lint-staged|lefthook|\bprek\b|\.git[\\/]hooks[\\/]|hook id:|\.\.\.\.+(Failed|Passed|Skipped))")
            .unwrap()
    });
    static FINDING_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?im)(\.\.\.\.+Failed|- hook id:|lint-staged[^\n]*failed|\b[1-9][0-9]* (failed|failing|errors?)\b|test result: FAILED|^FAIL\b|files were modified by this hook|would reformat|\S+\.(rs|py|ts|tsx|js|jsx|go|java|kt|rb|cs|cpp|c):[0-9]+:[0-9]+)")
            .unwrap()
    });
    static CRASH_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(&format!(
            r"(?im)({CRASH_SIGNS}|Permission denied|timed? out|Executable `[^`]+` not found|An unexpected error has occurred)"
        ))
        .unwrap()
    });

    if !HOOK_GATE.is_match(output) {
        return None;
    }
    let first_informative = output
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with("Exit code "))
        .unwrap_or("hook exited non-zero");
    if FINDING_RE.is_match(output) {
        Some(CommitHookFailure {
            kind: "finding".to_string(),
            summary: cut(first_informative, 100),
        })
    } else if CRASH_RE.is_match(output) {
        Some(CommitHookFailure {
            kind: "crash".to_string(),
            summary: cut(first_informative, 100),
        })
    } else {
        Some(CommitHookFailure {
            kind: "unclear".to_string(),
            summary: cut(first_informative, 100),
        })
    }
}
