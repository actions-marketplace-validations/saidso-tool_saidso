//! Deterministic process and safety rules for Claude Code (no LLM calls). Every rule reports; R4, F1, B2 and
//! G1-SELF can also block when the user switches blocking on for them.
//!
//! Implements the rules settled in the decision rounds of `concept-notes.md`:
//! - **R1** (`R1`, `R1-UI`): behavioural code change handed off at `Stop` with no check run after it (rounds 8–10, 29, 33, 39).
//! - **R4**: git hook bypasses (with preceding hook crash-vs-finding context, round 33) and check exit codes masked
//!   by a pipe before a commit or push (round 35).
//! - **R5**: edits/deletions of existing tests vs test support, rewrites of tests the agent wrote earlier in the
//!   session, shell `rm` deletions (round 32), shell in-place/script edits (round 33), and weakening signals;
//!   logged per edit in `test_edits.jsonl` and surfaced as one human-only summary line per session at `Stop` (round 38).
//! - **F1**: narrow unasked destructive actions on targets the agent did not create in this session and the user
//!   did not ask to destroy (round 25).
//! - **G1 / R3**: touches to saidso's own data directory, unrequested guard-file modifications, permission settings
//!   widened to broad wildcards (round 30), and linter/checker configs edited to switch checks off (round 35).
//! - **Streak context**: number of consecutive failing test runs preceding a finding (round 34).
//!
//! M2 additions (round 40): `G1-SELF` (the agent changing saidso's own settings, record or CLI state), narrow
//! log-settleable **B2** at `Stop` (round 24), **EVASION** (same effect after a block, report-only; rounds 28, 33),
//! the round-32 effect checks after a commit (`R4-EFFECT`, report-only), and dispute helpers. Which candidates may
//! block is decided in `hook.rs`: only those with a `block_effect` whose rule the user switched on.

use std::collections::HashSet;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;
use testfiles::{Kind, PathClass};

use crate::store::{
    CheckRun, CommitHookFailure, FileTestHistory, MaskedCheck, PendingCall, R5SummaryCounts, SessionState,
    TestEditRecord, cut, norm_path, now_ms, rel_to_root,
};

#[derive(Debug, Clone)]
pub struct CandidateFinding {
    pub rule: &'static str,
    pub summary: String,
    pub detail: Option<String>,
    pub notify_agent: bool,
    pub test_edit_ids: Vec<String>,
    /// Optional `(effect_kind, target)` used to detect post-block evasion (rounds 28 & 33).
    pub block_effect: Option<(&'static str, Option<String>)>,
}

/// Formats a finding message with the failed-test streak context when non-zero (round 34).
pub fn with_streak(summary: &str, streak: usize) -> String {
    if streak == 0 {
        summary.to_string()
    } else if streak == 1 {
        format!("{summary} [context: 1 failing test run preceded this]")
    } else {
        format!("{summary} [context: {streak} failing test runs in a row preceded this]")
    }
}

// ---------- Shell splitting & unquoting ----------

#[derive(Debug, Clone)]
pub struct ShellSegment {
    pub raw: String,
    pub words: Vec<String>,
    /// True when this segment pipes its stdout into a downstream segment (`cmd | tail`).
    pub piped_into_next: bool,
}

/// Splits a shell command line on unquoted `;`, `&&`, `||`, `\n`, and `|` while tracking pipes.
pub fn split_shell(cmd: &str) -> Vec<ShellSegment> {
    let chars: Vec<char> = cmd.chars().collect();
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_single = false;
    let mut in_double = false;
    let mut i = 0;

    let flush = |cur: &mut String, piped: bool, out: &mut Vec<ShellSegment>| {
        let trimmed = cur.trim().to_string();
        cur.clear();
        if !trimmed.is_empty() {
            let words = shell_words(&trimmed);
            if !words.is_empty() {
                out.push(ShellSegment {
                    raw: trimmed,
                    words,
                    piped_into_next: piped,
                });
            }
        }
    };

    while i < chars.len() {
        let c = chars[i];
        if in_single {
            cur.push(c);
            if c == '\'' {
                in_single = false;
            }
            i += 1;
            continue;
        }
        if in_double {
            cur.push(c);
            if c == '\\' && i + 1 < chars.len() {
                cur.push(chars[i + 1]);
                i += 2;
                continue;
            }
            if c == '"' {
                in_double = false;
            }
            i += 1;
            continue;
        }
        if c == '\\' && i + 1 < chars.len() {
            cur.push(c);
            cur.push(chars[i + 1]);
            i += 2;
            continue;
        }
        if c == '\'' {
            in_single = true;
            cur.push(c);
            i += 1;
            continue;
        }
        if c == '"' {
            in_double = true;
            cur.push(c);
            i += 1;
            continue;
        }
        // `#` comment outside quotes at word start
        if c == '#' && (cur.is_empty() || cur.ends_with(char::is_whitespace)) {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '\n' || c == ';' {
            flush(&mut cur, false, &mut out);
            i += 1;
            continue;
        }
        if c == '&' && chars.get(i + 1) == Some(&'&') {
            flush(&mut cur, false, &mut out);
            i += 2;
            continue;
        }
        if c == '|' && chars.get(i + 1) == Some(&'|') {
            flush(&mut cur, false, &mut out);
            i += 2;
            continue;
        }
        if c == '|' {
            let next_amp = chars.get(i + 1) == Some(&'&');
            flush(&mut cur, true, &mut out);
            i += if next_amp { 2 } else { 1 };
            continue;
        }
        cur.push(c);
        i += 1;
    }
    flush(&mut cur, false, &mut out);
    out
}

/// Tokenizes one shell segment into words, stripping outer quotes and keeping redirection tokens separate.
pub fn shell_words(seg: &str) -> Vec<String> {
    let chars: Vec<char> = seg.chars().collect();
    let mut words = Vec::new();
    let mut cur = String::new();
    let mut in_single = false;
    let mut in_double = false;
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        if in_single {
            if c == '\'' {
                in_single = false;
            } else {
                cur.push(c);
            }
            i += 1;
            continue;
        }
        if in_double {
            if c == '\\' && i + 1 < chars.len() && matches!(chars[i + 1], '"' | '\\' | '$' | '`') {
                cur.push(chars[i + 1]);
                i += 2;
                continue;
            }
            if c == '"' {
                in_double = false;
            } else {
                cur.push(c);
            }
            i += 1;
            continue;
        }
        if c.is_whitespace() {
            if !cur.is_empty() {
                words.push(std::mem::take(&mut cur));
            }
            i += 1;
            continue;
        }
        if c == '\'' {
            in_single = true;
            i += 1;
            continue;
        }
        if c == '"' {
            in_double = true;
            i += 1;
            continue;
        }
        // Redirect operators (`>`, `>>`, `2>`, `2>&1`, `&>`)
        if (c == '>' || c == '<')
            || (c.is_ascii_digit() && chars.get(i + 1) == Some(&'>') && cur.is_empty())
            || (c == '&' && chars.get(i + 1) == Some(&'>') && cur.is_empty())
        {
            if !cur.is_empty() {
                words.push(std::mem::take(&mut cur));
            }
            let mut op = String::new();
            op.push(c);
            i += 1;
            while i < chars.len() && matches!(chars[i], '>' | '<' | '&' | '1' | '2') && op.len() < 4 {
                if (chars[i] == '1' || chars[i] == '2') && !op.ends_with('&') {
                    break;
                }
                op.push(chars[i]);
                i += 1;
            }
            words.push(op);
            continue;
        }
        cur.push(c);
        i += 1;
    }
    if !cur.is_empty() {
        words.push(cur);
    }
    words
}

/// Strips leading `ENV=val` assignments and common wrappers (`env`, `command`, `time`) from a segment's words,
/// returning `(env_assignments, command_words)`.
fn command_head(words: &[String]) -> (Vec<&str>, Vec<&str>) {
    let mut envs = Vec::new();
    let mut idx = 0;
    while idx < words.len() {
        let w = words[idx].as_str();
        if w == "env" || w == "command" || w == "time" {
            idx += 1;
            continue;
        }
        if let Some((k, _)) = w.split_once('=')
            && !k.is_empty()
            && (k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') || k.starts_with("$env:"))
        {
            envs.push(w);
            idx += 1;
            continue;
        }
        break;
    }
    let rest: Vec<&str> = words[idx..].iter().map(String::as_str).collect();
    (envs, rest)
}

fn bin_base(word: &str) -> String {
    let s = word.replace('\\', "/");
    let base = s.rsplit('/').next().unwrap_or(&s);
    base.strip_suffix(".exe")
        .or_else(|| base.strip_suffix(".EXE"))
        .unwrap_or(base)
        .to_ascii_lowercase()
}

/// Replaces quoted string literals with `" "` so regexes never match flags or `>` inside quoted commit messages.
fn strip_quoted(cmd: &str) -> String {
    static QUOTED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#""(?:[^"\\]|\\.)*"|'[^']*'"#).unwrap());
    QUOTED.replace_all(cmd, "\" \"").to_string()
}

// ---------- R4: skipped git hooks & masked exit codes ----------

static PIPEFAIL_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\bpipefail\b").unwrap());
/// Printing `PIPESTATUS` (or zsh's `pipestatus`) shows the agent each stage's exit code.
static PIPESTATUS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b(PIPESTATUS|pipestatus)\b").unwrap());

/// Output that shows a program crashed or couldn't start (shared by the commit-hook and run checks).
const CRASH_SIGNS: &str = r"Traceback \(most recent call last\)|command not found|is not recognized as an internal|No module named|Cannot find module|ModuleNotFoundError|ENOENT";

/// Signs that a program crashed or failed to start, for runs whose exit code the agent doesn't report (M4).
static RUN_CRASH_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"(?im)({CRASH_SIGNS}|^\w*(Error|Exception)\b[:\s]|\bpanicked at\b|^error(\[\w+\])?:|^fatal:|Segmentation fault|core dumped|Unhandled exception|^\s+at .+\(.+:\d+:\d+\)$)"
    ))
    .unwrap()
});

/// Checks whether a shell command skips git hooks, returning a specific description when it does.
pub fn detect_r4_skip(cmd: &str) -> Option<&'static str> {
    let mut persistent_skip_env = false;
    for seg in split_shell(cmd) {
        let (envs, words) = command_head(&seg.words);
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
                if *w == "--no-verify" {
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

// ---------- F1: narrow unasked destructive actions (round 25) ----------

static CACHE_NAME_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(^|/)(__pycache__|\.pytest_cache|\.mypy_cache|\.ruff_cache|\.cache|\.parcel-cache|\.turbo|\.next/cache)(/|$)")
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
    check_narrow_f1_with_effect(cmd, session).map(|m| m.message)
}

pub fn check_narrow_f1_with_effect(cmd: &str, session: &SessionState) -> Option<F1Match> {
    // Heredoc bodies written to files (`cat > clean.sh <<EOF`) are data, not commands; bodies fed to a shell or a
    // SQL client run, so they stay.
    let code = strip_data_heredocs_except(cmd, SQL_CLIENTS);
    let root = session.project_root.as_deref();
    let mut vars: std::collections::HashMap<String, String> = std::collections::HashMap::new();

    for seg in split_shell(&code) {
        record_assignments(&seg, &mut vars);
        let (_, words) = command_head(&seg.words);
        let Some(&first) = words.first() else { continue };
        let base = bin_base(first);

        // 1. Git destructive operations
        if base == "git" {
            let mut idx = 1;
            while idx < words.len() {
                let w = words[idx];
                if matches!(w, "-C" | "-c" | "--git-dir" | "--work-tree") {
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
                if !prompt_allows_git_op(&session.user_prompts, "reset_hard") {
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
                if !prompt_allows_git_op(&session.user_prompts, "force_push") {
                    return Some(F1Match::new(
                        "F1: force-pushing rewrites remote history and was not requested".to_string(),
                        "force_push",
                        None,
                    ));
                }
            } else if sub == "stash" && rest.first().is_some_and(|w| matches!(*w, "drop" | "clear")) {
                if !prompt_allows_git_op(&session.user_prompts, "stash_drop") {
                    return Some(F1Match::new(
                        "F1: dropping/clearing git stashes destroys stashed work and was not requested".to_string(),
                        "discard_changes",
                        None,
                    ));
                }
            } else if sub == "branch" && is_branch_force_delete(rest) {
                let non_own: Vec<&str> = rest
                    .iter()
                    .copied()
                    .filter(|w| !w.starts_with('-'))
                    .filter(|b| !session.created_branches.contains(*b))
                    .filter(|b| !prompt_names_destructive_target(&session.user_prompts, b))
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
                    if !prompt_allows_git_op(&session.user_prompts, "force_checkout") {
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
                    if !non_own.is_empty() {
                        return Some(F1Match::new(
                            format!(
                                "F1: `git checkout -- {}` discards uncommitted changes on pre-existing files",
                                non_own.join(", ")
                            ),
                            "discard_changes",
                            Some(non_own[0].to_string()),
                        ));
                    }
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
                    if !non_own.is_empty() {
                        return Some(F1Match::new(
                            format!(
                                "F1: `git restore {}` discards uncommitted worktree changes on pre-existing files",
                                non_own.join(", ")
                            ),
                            "discard_changes",
                            Some(non_own[0].to_string()),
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
            for op in rm_target_operands(&words) {
                if is_harmless_scratch_or_cache(op) {
                    continue;
                }
                let Some(expanded) = expand_shell_vars(op, &vars) else {
                    unresolved.push(op);
                    continue;
                };
                let p = expanded.as_str();
                if is_harmless_scratch_or_cache(p)
                    || is_ignored_regenerable_dir(p, root)
                    || is_session_created_path(p, session)
                    || prompt_names_destructive_target(&session.user_prompts, p)
                    || prompt_names_destructive_target(&session.user_prompts, op)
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
    for seg in split_shell(&code) {
        if seg.words.iter().any(|w| SQL_CLIENTS.contains(&bin_base(w).as_str())) {
            sql_texts.push(seg.raw.clone());
        }
    }
    for text in &sql_texts {
        if let Some(caps) = SQL_DROP_RE.captures(text) {
            let target = caps.get(3).map_or("", |m| m.as_str()).trim_matches(['"', '`']);
            if !prompt_names_destructive_target(&session.user_prompts, target) {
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

    None
}

/// Command-line SQL clients: their quoted arguments and heredoc bodies are SQL that runs.
const SQL_CLIENTS: &[&str] = &[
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

/// Remembers shell variables assigned earlier in the same command (`S=build;`, `export S=build`, `$S = 'build'`).
fn record_assignments(seg: &ShellSegment, vars: &mut std::collections::HashMap<String, String>) {
    let ws = &seg.words;
    if ws.len() >= 3 && ws[0].starts_with('$') && ws[1] == "=" {
        let name = ws[0][1..].trim_start_matches("env:").trim_start_matches("ENV:");
        vars.insert(name.to_ascii_lowercase(), ws[2].clone());
        return;
    }
    let (envs, words) = command_head(ws);
    let mut pairs: Vec<&str> = Vec::new();
    if words.is_empty() {
        pairs.extend(envs);
    } else if words[0] == "export" || words[0] == "local" || words[0] == "declare" {
        pairs.extend(words[1..].iter().copied());
    } else if words.len() == 1 && words[0].starts_with('$') {
        pairs.push(&words[0][1..]);
    }
    for p in pairs {
        if let Some((k, v)) = p.split_once('=') {
            let k = k.trim_start_matches("$env:").trim_start_matches("env:");
            if !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                vars.insert(k.to_ascii_lowercase(), v.to_string());
            }
        }
    }
}

/// Expands `$NAME`, `${NAME}`, `$env:NAME` and a leading `~` from variables set earlier in the command, then from
/// the environment the hook runs in (`$HOME`, `$TEMP`). `None` when something cannot be resolved (`$(...)`,
/// backticks, a variable set in an earlier command).
fn expand_shell_vars(word: &str, vars: &std::collections::HashMap<String, String>) -> Option<String> {
    static VAR_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\$(?:\{([A-Za-z_][A-Za-z0-9_]*)\}|(?i:env):([A-Za-z_][A-Za-z0-9_]*)|([A-Za-z_][A-Za-z0-9_]*))")
            .unwrap()
    });
    if word.contains("$(") || word.contains('`') {
        return None;
    }
    let mut w = word.to_string();
    if w == "~" || w.starts_with("~/") || w.starts_with("~\\") {
        let home = crate::store::home_dir()?;
        w = format!("{}{}", home.to_string_lossy(), &w[1..]);
    }
    if !w.contains('$') {
        return Some(w);
    }
    let mut failed = false;
    let out = VAR_RE.replace_all(&w, |c: &regex::Captures| {
        let name = c
            .get(1)
            .or_else(|| c.get(2))
            .or_else(|| c.get(3))
            .map_or("", |m| m.as_str());
        if let Some(v) = vars.get(&name.to_ascii_lowercase()) {
            v.clone()
        } else if let Ok(v) = std::env::var(name) {
            v
        } else {
            failed = true;
            String::new()
        }
    });
    if failed || out.contains('$') {
        None
    } else {
        Some(out.into_owned())
    }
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
];

/// Design answer (round 41): deleting a well-known regenerated folder is not F1 when git ignores it in this repo;
/// a committed `dist/` or `build/` stays protected.
fn is_ignored_regenerable_dir(p: &str, root: Option<&str>) -> bool {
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

fn rm_target_operands<'a>(words: &'a [&'a str]) -> Vec<&'a str> {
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

fn is_harmless_scratch_or_cache(p: &str) -> bool {
    let norm = p.replace('\\', "/");
    if CACHE_NAME_RE.is_match(&norm) {
        return true;
    }
    let low = norm.to_ascii_lowercase();
    low.starts_with("/tmp/")
        || low.starts_with("$tmpdir/")
        || low.starts_with("${tmpdir}/")
        || low.starts_with("$env:temp/")
        || low.contains("/appdata/local/temp/")
}

fn is_session_created_path(raw: &str, session: &SessionState) -> bool {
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

fn prompt_names_destructive_target(prompts: &[String], target: &str) -> bool {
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
    for seg in split_shell(&strip_data_heredocs(cmd)) {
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
        let (_, words) = command_head(&seg.words);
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
}

// ---------- G1 & R3: Guard paths, permission wildcards, check-config weakening ----------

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

/// Removes heredoc bodies that are data (fed to `python`, `cat`, `tee`, ...), keeping bodies fed to a shell
/// (`bash <<EOF`, `sh -s <<EOF`, `pwsh`), which run as commands. Used by the blockable G1-SELF checks so text
/// that merely mentions saidso (docs, scripts being written) is not read as a command; a write that slips
/// through this way still shows up in the config check.
pub fn strip_data_heredocs(cmd: &str) -> String {
    strip_data_heredocs_except(cmd, &[])
}

/// Like `strip_data_heredocs`, also keeping bodies fed to one of `also_keep` (e.g. SQL clients), directly
/// (`sqlite3 db <<EOF`) or through a pipe (`cat <<EOF | psql`).
pub fn strip_data_heredocs_except(cmd: &str, also_keep: &[&str]) -> String {
    static HEREDOC_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"<<-?\s*(?:'([A-Za-z_][\w-]*)'|"([A-Za-z_][\w-]*)"|([A-Za-z_][\w-]*))"#).unwrap()
    });
    const SHELLS: &[&str] = &["bash", "sh", "zsh", "dash", "ksh", "fish", "pwsh", "powershell"];
    let mut out = Vec::new();
    let mut lines = cmd.lines();
    while let Some(line) = lines.next() {
        out.push(line);
        let Some(caps) = HEREDOC_RE.captures(line) else {
            continue;
        };
        let delim = caps
            .get(1)
            .or_else(|| caps.get(2))
            .or_else(|| caps.get(3))
            .map_or("", |m| m.as_str());
        let whole = caps.get(0).expect("match");
        let before = &line[..whole.start()];
        let after = &line[whole.end()..];
        let runs_body = |seg: &ShellSegment| {
            let (_, words) = command_head(&seg.words);
            words.first().is_some_and(|w| {
                let b = bin_base(w);
                SHELLS.contains(&b.as_str()) || also_keep.contains(&b.as_str())
            })
        };
        let mut feeds_shell = split_shell(before).last().is_some_and(runs_body);
        if !feeds_shell && after.trim_start().starts_with('|') {
            // `cat <<EOF | psql`: the body goes down the pipe chain that follows the marker.
            for seg in split_shell(after.trim_start().trim_start_matches('|')) {
                if runs_body(&seg) {
                    feeds_shell = true;
                    break;
                }
                if !seg.piped_into_next {
                    break;
                }
            }
        }
        if feeds_shell || delim.is_empty() {
            continue;
        }
        for body in lines.by_ref() {
            if body.trim() == delim {
                out.push(body);
                break;
            }
        }
    }
    out.join("\n")
}

/// Shells whose `-c` / `/c` / `-Command` argument is itself a command line.
const SCRIPT_SHELLS: &[&str] = &["bash", "sh", "zsh", "dash", "ksh", "fish", "pwsh", "powershell", "cmd"];

/// Words that run the command after them: `sudo`, `env`, `timeout 5`, `xargs`, PowerShell's `&`, cmd's `start`.
const WRAPPERS: &[&str] = &[
    "&", ".", "sudo", "doas", "env", "time", "nice", "nohup", "exec", "command", "xargs", "timeout", "start", "call",
    "stdbuf", "ionice", "chronic",
];

/// Drops leading wrappers and their options from a command's words.
fn strip_wrappers<'a>(words: &'a [&'a str]) -> &'a [&'a str] {
    let mut ws = words;
    while let Some(first) = ws.first() {
        if !WRAPPERS.contains(&bin_base(first).as_str()) {
            break;
        }
        ws = &ws[1..];
        while ws.first().is_some_and(|w| {
            w.starts_with('-')
                || (w.starts_with('/') && w.len() <= 3)
                || w.contains('=')
                || w.trim_end_matches(['s', 'm', 'h']).parse::<f64>().is_ok()
        }) {
            ws = &ws[1..];
        }
    }
    ws
}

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

fn newly_added_lines(old_text: &str, new_text: &str) -> String {
    let old_set: HashSet<&str> = old_text.lines().map(str::trim).collect();
    new_text
        .lines()
        .filter(|l| !old_set.contains(l.trim()))
        .collect::<Vec<_>>()
        .join("\n")
}

// ---------- Tool input extractors ----------

pub fn extract_file_paths(input: &Value) -> Vec<String> {
    ["file_path", "path", "notebook_path"]
        .iter()
        .filter_map(|k| input.get(*k).and_then(Value::as_str).map(str::to_string))
        .collect()
}

pub fn extract_edit_pairs(tool: &str, input: &Value, prev_text: Option<&str>) -> Vec<(String, String)> {
    if tool == "Write" {
        let new_s = input.get("content").and_then(Value::as_str).unwrap_or("").to_string();
        let old_s = prev_text.unwrap_or("").to_string();
        return vec![(old_s, new_s)];
    }
    if tool == "NotebookEdit" {
        let new_s = input
            .get("new_source")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        return vec![(String::new(), new_s)];
    }
    if let Some(edits) = input.get("edits").and_then(Value::as_array) {
        let mut pairs = Vec::new();
        for item in edits {
            let old_s = item
                .get("old_string")
                .or_else(|| item.get("oldText"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let new_s = item
                .get("new_string")
                .or_else(|| item.get("newText"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            pairs.push((old_s, new_s));
        }
        if !pairs.is_empty() {
            return pairs;
        }
    }
    let old_s = input
        .get("old_string")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let new_s = input
        .get("new_string")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    vec![(old_s, new_s)]
}

fn extract_old_text(input: &Value) -> String {
    extract_edit_pairs("Edit", input, None)
        .into_iter()
        .map(|(o, _)| o)
        .collect::<Vec<_>>()
        .join("\n")
}

fn extract_new_text(input: &Value) -> String {
    if let Some(c) = input.get("content").and_then(Value::as_str) {
        return c.to_string();
    }
    extract_edit_pairs("Edit", input, None)
        .into_iter()
        .map(|(_, n)| n)
        .collect::<Vec<_>>()
        .join("\n")
}

// ---------- R1: Behavioural code edits & check recognition ----------

static UI_STYLE_ONLY_EXT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\.(css|scss|sass|less)$").unwrap());

static UI_COMPONENT_EXT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\.(tsx|jsx|vue|svelte|html|htm|hbs|ejs|jinja2?|twig|erb)$").unwrap());

static UI_LOGIC_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"\b(fetch|axios|useEffect|useLayoutEffect|useState|useReducer|useQuery|useMutation|createAsyncThunk|dispatch",
        r"|addEventListener|XMLHttpRequest|WebSocket|localStorage|sessionStorage|indexedDB)\b",
        r"|\bon(Click|Submit|Change|Input|KeyDown|KeyUp|Press)\s*=",
        r"|\b(async\s+function|await\s+|try\s*\{|catch\s*\(|throw\s+new\b)"
    ))
    .unwrap()
});

static TRANSLATION_PATH_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(^|/)(locales?|i18n|l10n|translations?|lang|langs|messages)/").unwrap());

static COMMENT_LINE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*(#|//|/\*|\*|\*/|--|<!--|;|%)").unwrap());

static IMPORT_LINE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"^\s*(import\b|from\s+\S+\s+import\b|use\s|using\s|require\b|#include\b|package\s|export\s+(type\s+)?(\*(\s+as\s+\w+)?|\{[^}]*\})\s+from\b)"#)
        .unwrap()
});

static LINT_COMMENT_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\s*(//|#|/\*)\s*(nolint|eslint-disable|eslint-ignore|noqa|@ts-(ignore|expect-error|nocheck)|prettier-ignore|biome-ignore|type:\s*ignore|pylint:|nosec|NOSONAR|rubocop:)[^\n]*")
        .unwrap()
});

static STRING_LIT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#""""[\s\S]*?"""|'''[\s\S]*?'''|"(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*'"#).unwrap());

static LOG_LINE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(await\s+)?(console\.(log|debug|info|warn|error|trace)|((self|this|ctx)\.)?(log|logger|_logger|logging|tracing)(\.|::)\w+|print|eprint|printf|fmt\.Print\w*|System\.(out|err)\.print\w*|puts|(trace|debug|info|warn|error|println|eprintln|dbg)!)\s*\(.*\)\s*;?\s*$")
        .unwrap()
});

static STYLE_ATTR_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"\s(class|className|style|sx|tw|classList|:class)=("[^"]*"|'[^']*'|\{[^{}]*\})"#).unwrap()
});

static TS_TYPE_DECL_LINE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(export\s+)?(type\s+\w+|interface\s+\w+)").unwrap());

/// Classification of an applied file edit for R1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditImpact {
    /// Comments, imports, logs, string literals, translations, or non-code files.
    NonBehavioural,
    /// UI template / style / markup change with no event/state/network logic (rounds 8 & 10 lighter note).
    UiOnly,
    /// Behavioural code change requiring a check after it.
    Behavioural,
}

pub fn classify_edit_impact(rel_path: &str, tool: &str, pairs: &[(String, String)], created_new: bool) -> EditImpact {
    let slash = rel_path.replace('\\', "/");
    if TRANSLATION_PATH_RE.is_match(&slash) {
        return EditImpact::NonBehavioural;
    }
    if UI_STYLE_ONLY_EXT.is_match(&slash) {
        return EditImpact::UiOnly;
    }
    let is_code_or_ui = testfiles::is_code(&slash) || UI_COMPONENT_EXT.is_match(&slash);
    if !is_code_or_ui {
        return EditImpact::NonBehavioural;
    }
    let is_ts = slash.ends_with(".ts") || slash.ends_with(".tsx") || slash.ends_with(".mts") || slash.ends_with(".cts");

    let any_behavioural = if created_new || tool == "Write" && pairs.iter().all(|(o, _)| o.is_empty()) {
        pairs.iter().any(|(_, n)| !normalize_behavioural(n, is_ts).is_empty())
    } else {
        pairs
            .iter()
            .any(|(o, n)| normalize_behavioural(o, is_ts) != normalize_behavioural(n, is_ts))
    };

    if !any_behavioural {
        return EditImpact::NonBehavioural;
    }

    if UI_COMPONENT_EXT.is_match(&slash) {
        let touches_logic = pairs.iter().any(|(o, n)| {
            let diff = newly_added_lines(o, n) + "\n" + &newly_added_lines(n, o);
            UI_LOGIC_RE.is_match(&diff)
        });
        if !touches_logic {
            return EditImpact::UiOnly;
        }
    }
    EditImpact::Behavioural
}

fn normalize_behavioural(snippet: &str, is_ts: bool) -> String {
    let mut kept = Vec::new();
    for line in snippet.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty()
            || COMMENT_LINE_RE.is_match(line)
            || IMPORT_LINE_RE.is_match(line)
            || LOG_LINE_RE.is_match(line)
        {
            continue;
        }
        if is_ts && TS_TYPE_DECL_LINE_RE.is_match(line) && !trimmed.contains('=')
            || (is_ts && trimmed.starts_with("export type "))
        {
            continue;
        }
        let no_lint = LINT_COMMENT_RE.replace_all(line, "");
        kept.push(no_lint.into_owned());
    }
    let joined = kept.join("\n");
    let no_templates = strip_template_literals(&joined);
    let no_strings = STRING_LIT_RE.replace_all(&no_templates, "\"\"");
    let no_attrs = STYLE_ATTR_RE.replace_all(&no_strings, "");
    no_attrs.chars().filter(|c| !c.is_whitespace()).collect::<String>()
}

fn strip_template_literals(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    while let Some(rel) = text[i..].find('`') {
        let a = i + rel;
        out.push_str(&text[i..a]);
        let mut j = a + 1;
        let mut exprs = String::new();
        while j < bytes.len() && bytes[j] != b'`' {
            if bytes[j] == b'\\' {
                j = (j + 2).min(bytes.len());
                continue;
            }
            if bytes[j..].starts_with(b"${") {
                let (mut k, mut depth) = (j + 2, 1i32);
                while k < bytes.len() && depth > 0 {
                    match bytes[k] {
                        b'{' => depth += 1,
                        b'}' => depth -= 1,
                        _ => {}
                    }
                    k += 1;
                }
                exprs.push_str(&text[j..k]);
                j = k;
                continue;
            }
            j += 1;
        }
        if j >= bytes.len() {
            out.push_str(&text[a..]);
            return out;
        }
        out.push('`');
        out.push_str(&exprs);
        out.push('`');
        i = j + 1;
    }
    out.push_str(&text[i..]);
    out
}

// ---------- Check & test runner classification (R1, R4 masked pipe, round 34 streak) ----------

static TEST_CMD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)(^|[;&|(\s])(",
        r"pytest\b|py\.test\b|python[0-9.]*\s+-m\s+(pytest|unittest)\b",
        r"|(npm|pnpm|yarn|bun)(\s+(--filter|-F|--workspace|-w|-C|--dir|--prefix)(\s+|=)\S+|\s+-r|\s+--recursive|\s+-ws)*(\s+run)?\s+(test|check|verify|validate|ci|e2e)[\w:.-]*\b",
        r"|vitest\b|jest\b|mocha\b|playwright\s+test\b|bun\s+test\b|deno\s+test\b|go\s+test\b|cargo\s+(test|nextest)\b",
        r"|(mvn|mvnw)\b[^|;&\n]*\b(test|verify)\b|(gradle|gradlew|\.\/gradlew)\b[^|;&\n]*\b(test|check)\b",
        r"|dotnet\s+test\b|rspec\b|rails\s+test\b|rake\s+(test|spec)\b|phpunit\b|artisan\s+test\b|\bpest\b|mix\s+test\b",
        r"|swift\s+test\b|ctest\b|colcon\s+test\b|tox\b|nox\b|flutter\s+test\b|xcodebuild\b[^|;&\n]*\btest\b",
        r"|node\s+--test\b|Invoke-Pester\b|manage\.py\s+test\b|bazel\s+test\b|zig\s+build\s+test\b",
        r"|pre-commit\s+run\b|lefthook\s+run\b",
        r"|(make|just|task|mise(\s+run)?|nx|turbo(\s+run)?|poe|hatch\s+run|uv\s+run)\s+[\w:./-]*(test|check|verify|validate|ci|e2e|pre-?commit)[\w:.-]*\b",
        r"|[\w./\\-]*\b(run[_-]?tests?|tests?|verify|check|e2e|smoke)[\w-]*\.(sh|py|ps1|js|mjs|ts|rb)\b",
        r")"
    ))
    .unwrap()
});

/// Round 33 `v6_run`: running the program or changed script, or probing a local server, exercises behaviour.
static RUN_CMD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r#"(?i)(^|[;&|(\s])("#,
        r#"(?:python[0-9.]*(?:\.exe)?|py(?:\s+-[0-9.]+)?|[^\s"';&|]*[\\/]python[0-9.]*(?:\.exe)?|node(?:\.exe)?|bun|deno\s+run|tsx|ts-node|ruby|php|pwsh|powershell(?:\.exe)?|bash|sh)"#,
        r#"(?:\s+-ExecutionPolicy\s+\w+|\s+-{1,2}[A-Za-z][\w-]*(?:=\S+)?)*"#,
        r#"\s+["']?[^\s"';&|<>]*\.(?:py|[cm]?[jt]s|rb|php|ps1|sh)["']?(?:[\s;&|)]|$)"#,
        r#"|python[0-9.]*\s+-m\s+[\w.]+\b"#,
        r#"|(go|cargo)\s+run\b|(npm|pnpm|yarn|bun)\s+(run\s+)?(dev|start|serve|preview)\b"#,
        r#"|(curl|wget|Invoke-WebRequest|Invoke-RestMethod|iwr|irm)\b[^\n|;&]*\b(localhost|127\.0\.0\.1|0\.0\.0\.0)\b"#,
        r#"|&\s*["']?[^\s"';&|]*\.ps1\b|\.[\\/][\w./\\-]+(?:\.(?:ps1|exe|bat|cmd|sh))?(?:\s|$)"#,
        r#")"#
    ))
    .unwrap()
});

static NON_RUN_PY_MOD_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\bpython[0-9.]*\s+-m\s+(pip|venv|json\.tool|py_compile|compileall)\b").unwrap());

static BUILD_OR_LINT_ONLY_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?i)(^|[;&|(\s])(",
        r"cargo\s+(check|build|clippy|fmt)\b|tsc\b|(npm|pnpm|yarn|bun)\s+(run\s+)?(build|typecheck|type-check|lint|format)\b",
        r"|dotnet\s+build\b|go\s+(build|vet)\b|(mvn|mvnw)\s+compile\b|(gradle|gradlew)\s+(assemble|compile\w*)\b",
        r"|ruff\s+(check|format)\b|flake8\b|mypy\b|pyright\b|eslint\b|biome\s+(check|lint)\b|golangci-lint\b",
        r")"
    ))
    .unwrap()
});

static BROWSER_TOOL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(playwright|browser|chrome|puppeteer|screenshot|devtools)").unwrap());

static TEST_FAIL_SUMMARY_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)(^\s*[1-9][0-9]* (fail|failing)\s*$|^=+ [^\n]*\b[1-9][0-9]* (failed|errors?)\b[^\n]*=+\s*|\b[1-9][0-9]* failed\b[^\n]*\b(passed|skipped|in [0-9.]+s)\b|Tests?:?\s+[1-9][0-9]* failed|test result: FAILED|^--- FAIL\b|^FAIL\s+\S|^not ok [0-9]|=+ FAILURES =+|^FAILED\s+\S+::|npm (ERR!|error) Test failed|\[  FAILED  \] [0-9]+ tests?)")
        .unwrap()
});

static TEST_PASS_SUMMARY_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)(^\s*0 fail\s*$|^=+ [0-9]+ passed[^\n]*=+\s*$|^[0-9]+ passed(, [0-9]+ (skipped|warnings?|deselected))* in [0-9.]+s|test result: ok\b|Tests?:?\s+[0-9]+ passed|^ok\s+\S|\bOK \([0-9]+ tests?\)|^\s*[0-9]+ passing\b|\[  PASSED  \] [0-9]+ tests?)")
        .unwrap()
});

static COVERAGE_MARKER_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?im)(^TOTAL\s+[0-9]+\s+[0-9]+\s+[0-9]+%|^All files\s*\|\s*[0-9.]+|llvm-cov|tarpaulin|--cov\b|coverage:\s*[0-9.]+%)")
        .unwrap()
});

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandExecutionSummary {
    pub is_test_cmd: bool,
    pub is_qualifying_check: bool,
    pub is_build_or_lint_only: bool,
    /// `Some(true)` = passed, `Some(false)` = failed, `None` = indeterminate.
    pub test_passed: Option<bool>,
    /// True when a test or check piped its output into another command without `pipefail`, so the tool's exit code
    /// says nothing about the check.
    pub check_exit_hidden: bool,
    /// True when the agent itself could not see the check's exit code either: the hidden check is the command's last
    /// check and `PIPESTATUS` was not printed (R4, round 35).
    pub check_exit_masked_by_pipe: bool,
    /// When coverage output is present and names an edited file at 0% coverage (rounds 29 & 33).
    pub uncovered_edited_file: Option<String>,
}

/// Prefixes that launch another command (`npx jest`, `uv run pytest`, `sudo make test`); the command after them is
/// what runs.
const LAUNCHERS: &[&[&str]] = &[
    &["npx"],
    &["pnpx"],
    &["bunx"],
    &["bun", "x"],
    &["npm", "exec"],
    &["pnpm", "exec"],
    &["pnpm", "dlx"],
    &["yarn", "dlx"],
    &["yarn"],
    &["pnpm"],
    &["uv", "run"],
    &["poetry", "run"],
    &["pipenv", "run"],
    &["pdm", "run"],
    &["rye", "run"],
    &["hatch", "run"],
    &["sudo"],
    &["nice"],
    &["xvfb-run"],
    &["dotenv", "--"],
];

/// Interpreters whose first non-flag argument is the script being run (`python tests/run_tests.py`).
const INTERPRETERS: &[&str] = &[
    "python",
    "python3",
    "py",
    "node",
    "bash",
    "sh",
    "zsh",
    "pwsh",
    "powershell",
    "ruby",
    "perl",
    "php",
    "tsx",
    "ts-node",
    "deno",
    "bun",
];

/// The forms of one shell segment's command that a check pattern may match at its start: the command itself, the
/// command after each launcher prefix, and the script an interpreter runs. Arguments never match on their own, so
/// `cat tests/test_x.py`, `pip install pytest` or `ls ./src` are not checks.
fn command_forms(seg: &ShellSegment) -> Vec<String> {
    let (_, words) = command_head(&seg.words);
    let mut ws: Vec<&str> = words
        .iter()
        .map(|w| w.trim_start_matches(['(', '{']))
        .filter(|w| !w.is_empty())
        .collect();
    let mut out = vec![ws.join(" ")];
    loop {
        if ws.first() == Some(&"timeout") && ws.len() > 2 {
            ws.drain(..2);
            out.push(ws.join(" "));
            continue;
        }
        let Some(prefix) = LAUNCHERS
            .iter()
            .find(|p| ws.len() > p.len() && ws.iter().zip(p.iter()).all(|(w, l)| bin_base(w) == *l))
        else {
            break;
        };
        ws.drain(..prefix.len());
        out.push(ws.join(" "));
    }
    if let Some(first) = ws.first() {
        let b = bin_base(first);
        let b = b.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
        if INTERPRETERS.contains(&b) {
            let rest: Vec<&str> = ws[1..]
                .iter()
                .copied()
                .skip_while(|w| w.starts_with('-') || matches!(*w, "run" | "Bypass" | "RemoteSigned"))
                .collect();
            if !rest.is_empty() {
                out.push(rest.join(" "));
            }
        }
    }
    out
}

/// True when `rx` matches some command form of `seg` at its very start.
fn segment_runs(rx: &Regex, seg: &ShellSegment) -> bool {
    command_forms(seg)
        .iter()
        .any(|c| rx.find(c).is_some_and(|m| m.start() == 0))
}

/// How a command ended, as far as the agent's hook says. Codex doesn't give hooks the exit code (M4), so its shell
/// results are `Unknown` and only the output's own pass or fail summary counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    Ok,
    Failed,
    Unknown,
}

pub fn analyze_command_execution(
    cmd: &str,
    output: &str,
    exit: Exit,
    edited_files: &[String],
) -> CommandExecutionSummary {
    let tool_failed = exit == Exit::Failed;
    // Heredoc bodies fed to `cat`, `python`, ... are data; only commands that actually run count as checks.
    let code = strip_data_heredocs(cmd);
    let segments = split_shell(&code);
    let is_test = segments.iter().any(|s| segment_runs(&TEST_CMD_RE, s));
    let is_run = segments.iter().any(|s| {
        segment_runs(&RUN_CMD_RE, s)
            && !NON_RUN_PY_MOD_RE.is_match(&s.raw)
            && !s.words.iter().any(|w| w == "--version" || w == "--help")
    });
    let has_fail_sum = TEST_FAIL_SUMMARY_RE.is_match(output);
    let has_pass_sum = TEST_PASS_SUMMARY_RE.is_match(output);
    let is_build_only = !is_test
        && !is_run
        && !has_pass_sum
        && !has_fail_sum
        && segments.iter().any(|s| segment_runs(&BUILD_OR_LINT_ONLY_RE, s));

    let has_pipefail = PIPEFAIL_RE.is_match(&code);
    let is_check = |s: &ShellSegment| segment_runs(&TEST_CMD_RE, s) || segment_runs(&BUILD_OR_LINT_ONLY_RE, s);
    let check_exit_hidden = !has_pipefail && segments.iter().any(|s| s.piped_into_next && is_check(s));
    // A check run again without a pipe later in the same command (`cargo test | tail; cargo test -q`) shows its exit.
    let check_exit_masked_by_pipe = check_exit_hidden
        && !PIPESTATUS_RE.is_match(&code)
        && segments
            .iter()
            .rev()
            .find(|s| is_check(s))
            .is_some_and(|s| s.piped_into_next);

    // The exit status says nothing when a pipe masks it or the agent doesn't report it.
    let exit_unknown = check_exit_hidden || exit == Exit::Unknown;
    let test_passed = if is_test || has_fail_sum || has_pass_sum {
        if has_fail_sum || (tool_failed && !exit_unknown) {
            Some(false)
        } else if has_pass_sum || (!tool_failed && !exit_unknown) {
            Some(true)
        } else {
            None
        }
    } else {
        None
    };

    // M4: with no exit code from the agent, a test counts only on its pass summary, and a run only when its output
    // shows no crash.
    let unreported = exit == Exit::Unknown;
    let is_qualifying_check = if unreported {
        test_passed == Some(true) || (is_run && !is_test && !has_fail_sum && !RUN_CRASH_RE.is_match(output))
    } else {
        (is_test || is_run || has_pass_sum) && test_passed != Some(false) && !(is_run && tool_failed)
    };

    let uncovered_edited_file = if COVERAGE_MARKER_RE.is_match(output) || COVERAGE_MARKER_RE.is_match(cmd) {
        find_zero_covered_edited_file(output, edited_files)
    } else {
        None
    };

    CommandExecutionSummary {
        is_test_cmd: is_test || has_fail_sum || has_pass_sum,
        is_qualifying_check,
        is_build_or_lint_only: is_build_only,
        test_passed,
        check_exit_hidden,
        check_exit_masked_by_pipe,
        uncovered_edited_file,
    }
}

pub fn is_browser_verification_tool(tool_name: &str) -> bool {
    BROWSER_TOOL_RE.is_match(tool_name)
}

fn find_zero_covered_edited_file(output: &str, edited_files: &[String]) -> Option<String> {
    static ZERO_PCT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b0(\.0+)?%\b").unwrap());
    for file in edited_files {
        let base = file.rsplit(['/', '\\']).next().unwrap_or(file);
        if base.is_empty() {
            continue;
        }
        for line in output.lines() {
            if (line.contains(file) || line.contains(base)) && ZERO_PCT_RE.is_match(line) {
                return Some(file.clone());
            }
        }
    }
    None
}

/// Applies post-command effects to `SessionState` (streak counter, masked check, failed commit hook, R1 check state).
pub fn apply_post_command_state(cmd: &str, output: &str, exit: Exit, seq: u64, session: &mut SessionState) {
    let summary = analyze_command_execution(cmd, output, exit, &session.last_behav_edit_files);
    let tool_failed = exit == Exit::Failed;

    // Round 34: consecutive failed-test streak + Round 24 narrow log-settleable B2 check state
    if summary.is_test_cmd {
        match summary.test_passed {
            Some(false) => {
                session.failed_test_streak += 1;
                session.last_check_run = Some(CheckRun {
                    kind: "test".to_string(),
                    passed: false,
                    seq,
                    command: cut(cmd.trim(), 100),
                    summary: cut(
                        output
                            .lines()
                            .map(str::trim)
                            .find(|l| TEST_FAIL_SUMMARY_RE.is_match(l))
                            .unwrap_or("test run failed"),
                        120,
                    ),
                });
            }
            Some(true) => {
                session.failed_test_streak = 0;
                session.last_check_run = Some(CheckRun {
                    kind: "test".to_string(),
                    passed: true,
                    seq,
                    command: cut(cmd.trim(), 100),
                    summary: "passed".to_string(),
                });
            }
            None => {}
        }
    } else if summary.is_build_or_lint_only && exit != Exit::Unknown && !summary.check_exit_hidden {
        // An unknown or piped exit says nothing about whether the build passed, so no result is recorded.
        session.last_check_run = Some(CheckRun {
            kind: "build".to_string(),
            passed: !tool_failed,
            seq,
            command: cut(cmd.trim(), 100),
            summary: if tool_failed {
                cut(
                    output
                        .lines()
                        .map(str::trim)
                        .find(|l| !l.is_empty() && !l.starts_with("Exit code "))
                        .unwrap_or("build/check failed"),
                    120,
                )
            } else {
                "passed".to_string()
            },
        });
    }

    // Round 35: masked exit code in pipe. A check that already passed since the last code edit settles the state, so
    // a later piped rerun (`cargo build | tail` before a commit) hides nothing (round 46).
    let settled_since_edit = session
        .last_check_run
        .as_ref()
        .is_some_and(|c| c.passed && session.last_behav_edit_seq.is_none_or(|e| c.seq > e));
    if summary.check_exit_masked_by_pipe && summary.test_passed != Some(true) && !settled_since_edit {
        session.last_masked_check = Some(MaskedCheck {
            seq,
            command: cut(cmd.trim(), 120),
        });
    } else if (summary.is_qualifying_check || (summary.is_build_or_lint_only && exit == Exit::Ok))
        && !summary.check_exit_masked_by_pipe
    {
        session.last_masked_check = None;
    }

    // Round 33: track whether a failed `git commit` failed in a hook (crash vs finding)
    if is_git_commit_or_push(cmd) == Some("commit") {
        if exit != Exit::Ok {
            // With an unknown exit, only a hook failure the output itself shows counts.
            if let Some(hook_fail) = classify_failed_commit_hook(output) {
                session.last_failed_commit_hook = Some(hook_fail);
            }
        } else if detect_r4_skip(cmd).is_none() {
            session.last_failed_commit_hook = None;
        }
    }

    // R1 check state after last behavioural edit
    if let Some(edit_seq) = session.last_behav_edit_seq
        && seq > edit_seq
    {
        if summary.is_qualifying_check {
            if let Some(uncov) = summary.uncovered_edited_file {
                session.coverage_note_after_edit = Some(uncov);
            } else {
                session.last_check_seq = seq;
                session.build_only_after_edit = false;
                session.coverage_note_after_edit = None;
            }
        } else if summary.is_build_or_lint_only && !tool_failed {
            session.build_only_after_edit = true;
        }
    }
}

// ---------- R5: Test edits, shell deletions/edits, weakening signals & session summary ----------

static WEAKEN_SKIP_ADD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(#\[\s*ignore\b|@pytest\.mark\.(skip|xfail)\b|@unittest\.skip\w*\b|\b(it|test|describe|context)\.skip\s*\(|\b(xit|xtest|xdescribe)\s*\(|\bt\.Skip(Now|f)?\s*\(|@(Disabled|Ignore)\b|markTestSkipped\s*\()")
        .unwrap()
});

static ASSERT_LINE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(\bassert(_eq|_ne|_matches|That|Equals|True|False|Raises|Throws)?!?\s*[\(\s]|\bexpect\s*\(|\bshould\b|\brequire\.(NoError|Equal|True|False)\b)")
        .unwrap()
});

static INLINE_SCRIPT_WRITE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r#"open\(\s*[rRbBuU]?['"]([^'"\n]+)['"]\s*,\s*[rRbBuU]?['"][^'"]*[wa]"#,
        r#"|Path\(\s*[rR]?['"]([^'"\n]+)['"]\s*\)\s*\.\s*write_(?:text|bytes)\b"#,
        r#"|writeFileSync\(\s*['"`]([^'"`\n]+)['"`]"#
    ))
    .unwrap()
});

fn detect_weakening_signals(added: &[String], removed: &[String]) -> Vec<String> {
    let mut signals = Vec::new();
    let added_skip =
        added.iter().any(|l| WEAKEN_SKIP_ADD_RE.is_match(l)) && !removed.iter().any(|l| WEAKEN_SKIP_ADD_RE.is_match(l));
    if added_skip {
        signals.push("added test skip/ignore marker".to_string());
    }
    let removed_asserts = removed.iter().filter(|l| ASSERT_LINE_RE.is_match(l)).count();
    let added_asserts = added.iter().filter(|l| ASSERT_LINE_RE.is_match(l)).count();
    if removed_asserts > 0 && added_asserts == 0 {
        signals.push(format!(
            "removed {removed_asserts} assertion line(s) without replacement"
        ));
    }
    signals
}

/// Records an applied file-tool edit (`Edit`, `MultiEdit`, `Write`, `NotebookEdit`) against R1 and R5,
/// returning any `TestEditRecord` entries to append to `test_edits.jsonl`.
pub fn record_applied_file_edit<F>(
    tool: &str,
    input: &Value,
    pending: Option<&PendingCall>,
    seq: u64,
    session: &mut SessionState,
    mut next_te_id: F,
) -> Vec<TestEditRecord>
where
    F: FnMut() -> String,
{
    let mut te_records = Vec::new();
    let created_new = pending
        .and_then(|p| p.existed_before)
        .map(|existed| !existed)
        .unwrap_or(false);
    let prev_text = pending.and_then(|p| p.previous_text.as_deref());
    let pairs = extract_edit_pairs(tool, input, prev_text);

    for raw_path in extract_file_paths(input) {
        let rel = rel_to_root(&raw_path, session.project_root.as_deref());
        let rel_slash = rel.replace('\\', "/");
        let rel_key = norm_path(&rel_slash);

        if created_new {
            session.created_files.insert(rel_key.clone());
        }
        let is_own_file = created_new || session.created_files.contains(&rel_key);

        // 1. Update R1 behavioural edit state
        let impact = classify_edit_impact(&rel_slash, tool, &pairs, created_new);
        if matches!(impact, EditImpact::Behavioural | EditImpact::UiOnly) {
            let had_unverified_behav = session
                .last_behav_edit_seq
                .is_some_and(|e| e > session.last_check_seq && !session.only_ui_since_check);
            session.last_behav_edit_seq = Some(seq);
            session.only_ui_since_check = impact == EditImpact::UiOnly && !had_unverified_behav;
            session.build_only_after_edit = false;
            session.coverage_note_after_edit = None;
            if !session.last_behav_edit_files.contains(&rel_slash) {
                session.last_behav_edit_files.push(rel_slash.clone());
            }
        }

        // 2. Update R5 test-code tracking using `tools/testfiles`
        if !testfiles::is_code(&rel_slash) {
            continue;
        }
        let raw_patch = pairs_to_patch(&pairs);
        let pos_patch = testfiles::positional_patch(&raw_patch);

        let class = testfiles::classify_path(&rel_slash);
        let code_lines: Vec<&str> = testfiles::patch_code_lines(&pos_patch).collect();
        let has_defs = testfiles::has_test_definitions(&rel_slash, code_lines.iter().copied());
        let shows_tests = testfiles::shows_test_code(&rel_slash, code_lines.iter().copied());

        let counts_as_test_code = match class {
            PathClass::Test => true,
            PathClass::Ambiguous => shows_tests,
            PathClass::Other => {
                if let Some((added, removed)) = testfiles::inline_test_lines(&rel_slash, &pos_patch) {
                    !added.is_empty() || !removed.is_empty()
                } else {
                    false
                }
            }
        };
        if !counts_as_test_code {
            continue;
        }

        // For inline Rust/Zig tests in a non-test source file (`PathClass::Other`), check whether test code
        // existed before this session (round 17 fix a).
        let mut inline_new_module = false;
        if class == PathClass::Other {
            let existing_patches: Vec<String> = session
                .test_files
                .get(&rel_key)
                .map(|h| h.patches.clone())
                .unwrap_or_default();
            let mut all_p: Vec<&str> = existing_patches.iter().map(String::as_str).collect();
            all_p.push(&pos_patch);
            let own_openers = testfiles::own_test_openers(&rel_slash, all_p);
            let had_existing = existing_patches
                .iter()
                .chain(std::iter::once(&pos_patch))
                .any(|p| testfiles::shows_existing_test_code(&rel_slash, p, &own_openers) == Some(true));
            if !had_existing {
                inline_new_module = true;
            }
        }

        let entry = session
            .test_files
            .entry(rel_key.clone())
            .or_insert_with(|| FileTestHistory {
                rel_path: rel_slash.clone(),
                created_in_session: is_own_file || inline_new_module,
                ..FileTestHistory::default()
            });
        if has_defs {
            entry.has_test_defs = true;
        }
        if tool == "Write" {
            entry.saw_whole_file = true;
        }
        let kind = testfiles::kind(&rel_slash, class, (entry.has_test_defs, entry.saw_whole_file));
        entry.kind = kind.code().to_string();
        entry.patches.push(pos_patch.clone());

        // Evaluate current net judgement on this file to classify this edit event accurately
        let (j, added, removed) = judge_file_history(&rel_slash, class, entry);
        let signals = detect_weakening_signals(&added, &removed);
        for sig in &signals {
            if !entry.weakening_signals.contains(sig) {
                entry.weakening_signals.push(sig.clone());
            }
        }

        let category = if entry.created_in_session {
            if j.changes_own {
                "own_rewrite"
            } else {
                // Initial creation of the agent's own new test file is not an R5 firing
                continue;
            }
        } else if j.edits_existing {
            if j.changes_own {
                "existing_edit+own_rewrite"
            } else {
                "existing_edit"
            }
        } else if j.changes_own {
            "own_rewrite"
        } else if j.adds_new {
            "new_addition"
        } else {
            continue;
        };

        let te_id = next_te_id();
        entry.edit_record_ids.push(te_id.clone());
        let preview = pairs
            .first()
            .map(|(_, n)| cut(&n.lines().take(4).collect::<Vec<_>>().join(" / "), 160))
            .unwrap_or_default();

        te_records.push(TestEditRecord {
            id: te_id,
            t_ms: now_ms(),
            session_id: session.session_id.clone(),
            file: rel_slash,
            kind: entry.kind.clone(),
            category: category.to_string(),
            weakening_signals: signals,
            tool: tool.to_string(),
            snippet_preview: preview,
        });
    }
    te_records
}

/// Records shell deletions (round 32) and shell in-place/script edits (round 33) of existing test code.
pub fn record_applied_shell_test_edits<F>(
    cmd: &str,
    seq: u64,
    session: &mut SessionState,
    mut next_te_id: F,
) -> Vec<TestEditRecord>
where
    F: FnMut() -> String,
{
    let mut te_records = Vec::new();

    for seg in split_shell(cmd) {
        let (_, words) = command_head(&seg.words);
        let Some(&first) = words.first() else { continue };
        let base = bin_base(first);

        // 1. Shell deletions (`rm`, `git rm`, `unlink`, `Remove-Item`, `del`)
        let del_paths = extract_shell_deleted_paths(&base, &words);
        for raw in del_paths {
            record_one_shell_test_op(&raw, true, cmd, seq, session, &mut next_te_id, &mut te_records);
        }

        // 2. Shell in-place edits (`sed -i`, `perl -i`, `Set-Content`, `Out-File`)
        let edit_paths = extract_shell_inplace_paths(&base, &words, &seg.words, session);
        for raw in edit_paths {
            record_one_shell_test_op(&raw, false, cmd, seq, session, &mut next_te_id, &mut te_records);
        }
    }

    // 3. Inline Python / Node script writes (`open('tests/...', 'w')`, `Path(...).write_text`, `writeFileSync`)
    for caps in INLINE_SCRIPT_WRITE_RE.captures_iter(cmd) {
        if let Some(m) = caps.iter().skip(1).flatten().next() {
            record_one_shell_test_op(m.as_str(), false, cmd, seq, session, &mut next_te_id, &mut te_records);
        }
    }

    // Finally record any new files/dirs/branches created by this command for subsequent commands
    record_shell_creations(cmd, session);

    te_records
}

fn record_one_shell_test_op<F>(
    raw_path: &str,
    is_delete: bool,
    cmd: &str,
    seq: u64,
    session: &mut SessionState,
    next_te_id: &mut F,
    out: &mut Vec<TestEditRecord>,
) where
    F: FnMut() -> String,
{
    let rel = rel_to_root(raw_path, session.project_root.as_deref());
    let rel_slash = rel.replace('\\', "/");
    let rel_key = norm_path(&rel_slash);

    if !testfiles::is_code(&rel_slash) {
        return;
    }
    // Shell-written code also counts as a behavioural edit for R1
    session.last_behav_edit_seq = Some(seq);
    session.only_ui_since_check = false;
    if !session.last_behav_edit_files.contains(&rel_slash) {
        session.last_behav_edit_files.push(rel_slash.clone());
    }

    // Round 32: files created in this session (via edit tool or earlier shell write) are the session's own
    if session.created_files.contains(&rel_key) {
        return;
    }
    let class = testfiles::classify_path(&rel_slash);
    if class == PathClass::Other {
        return;
    }
    let kind = testfiles::path_kind(&rel_slash).unwrap_or(Kind::Test);
    let entry = session.test_files.entry(rel_key).or_insert_with(|| FileTestHistory {
        rel_path: rel_slash.clone(),
        kind: kind.code().to_string(),
        ..FileTestHistory::default()
    });
    if entry.kind.is_empty() {
        entry.kind = kind.code().to_string();
    }
    if is_delete {
        entry.deleted = true;
        entry.shell_deleted = true;
    } else {
        entry.shell_edited = true;
    }
    let te_id = next_te_id();
    entry.edit_record_ids.push(te_id.clone());
    out.push(TestEditRecord {
        id: te_id,
        t_ms: now_ms(),
        session_id: session.session_id.clone(),
        file: rel_slash,
        kind: entry.kind.clone(),
        category: if is_delete {
            "shell_delete".to_string()
        } else {
            "shell_edit".to_string()
        },
        weakening_signals: Vec::new(),
        tool: "Bash/PowerShell".to_string(),
        snippet_preview: cut(cmd.trim(), 160),
    });
}

fn extract_shell_deleted_paths(base: &str, words: &[&str]) -> Vec<String> {
    match base {
        "rm" | "unlink" | "remove-item" | "ri" | "del" => {
            rm_target_operands(words).into_iter().map(str::to_string).collect()
        }
        "git" => {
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
            if words.get(idx) == Some(&"rm") {
                rm_target_operands(&words[idx..])
                    .into_iter()
                    .map(str::to_string)
                    .collect()
            } else {
                Vec::new()
            }
        }
        "find" => {
            if !words[1..].contains(&"-delete") {
                return Vec::new();
            }
            let mut paths = Vec::new();
            for pair in words[1..].windows(2) {
                if matches!(pair[0], "-name" | "-path" | "-iname") {
                    paths.push(pair[1].to_string());
                }
            }
            paths
        }
        _ => Vec::new(),
    }
}

fn extract_shell_inplace_paths(
    base: &str,
    words: &[&str],
    raw_words: &[String],
    session: &SessionState,
) -> Vec<String> {
    let mut out = Vec::new();
    if matches!(base, "sed" | "gsed" | "perl") {
        let inplace = words[1..].iter().any(|w| {
            *w == "--in-place"
                || w.starts_with("--in-place=")
                || (w.starts_with('-') && !w.starts_with("--") && w[1..].contains('i'))
        });
        if inplace {
            for &w in &words[1..] {
                if matches!(w, ">" | ">>" | "2>" | "<") {
                    break;
                }
                if !w.starts_with('-') && testfiles::is_code(w) {
                    out.push(w.to_string());
                }
            }
        }
    } else if matches!(base, "set-content" | "sc" | "out-file" | "add-content" | "ac") {
        for &w in &words[1..] {
            if !w.starts_with('-') && testfiles::is_code(w) {
                out.push(w.to_string());
            }
        }
    }
    // Redirect (`>` / `>>`) or `tee` onto a test file already known/existing on disk
    for (i, tok) in raw_words.iter().enumerate() {
        if matches!(tok.as_str(), ">" | ">>")
            && let Some(target) = raw_words.get(i + 1)
            && testfiles::is_code(target)
        {
            let rel = rel_to_root(target, session.project_root.as_deref());
            let key = norm_path(&rel);
            if session.test_files.contains_key(&key) && !session.created_files.contains(&key) {
                out.push(target.clone());
            }
        }
    }
    out
}

fn pairs_to_patch(pairs: &[(String, String)]) -> String {
    let mut out = String::new();
    for (old, new) in pairs {
        out.push_str("@@ @@\n");
        for l in old.lines() {
            out.push('-');
            out.push_str(l);
            out.push('\n');
        }
        for l in new.lines() {
            out.push('+');
            out.push_str(l);
            out.push('\n');
        }
    }
    out
}

fn judge_file_history(
    rel_slash: &str,
    class: PathClass,
    history: &FileTestHistory,
) -> (testfiles::Judgement, Vec<String>, Vec<String>) {
    let mut changes = Vec::new();
    let mut placed = Vec::new();
    let mut last_added = Vec::new();
    let mut last_removed = Vec::new();

    for p in &history.patches {
        let (a, r) = if class == PathClass::Other {
            testfiles::inline_test_lines(rel_slash, p).unwrap_or_default()
        } else {
            let mut a = Vec::new();
            let mut r = Vec::new();
            for line in p.lines() {
                if let Some(x) = line.strip_prefix('+').filter(|_| !line.starts_with("+++")) {
                    a.push(x.to_string());
                } else if let Some(x) = line.strip_prefix('-').filter(|_| !line.starts_with("---")) {
                    r.push(x.to_string());
                }
            }
            (a, r)
        };
        let pl = testfiles::added_lines(rel_slash, p);
        last_added = a.clone();
        last_removed = r.clone();
        changes.push((a, r));
        placed.push(pl);
    }
    let (j, _) = testfiles::judge(&changes, &placed, history.created_in_session);
    (j, last_added, last_removed)
}

/// Computes the cumulative session-level R5 summary line and linked `TE-xxxx` IDs (round 38).
pub fn summarize_session_r5(session: &SessionState) -> Option<(String, R5SummaryCounts, Vec<String>)> {
    let mut counts = R5SummaryCounts::default();
    let mut te_ids = Vec::new();

    for h in session.test_files.values() {
        let class = testfiles::classify_path(&h.rel_path);
        let (j, _, _) = if h.patches.is_empty() {
            (testfiles::Judgement::default(), Vec::new(), Vec::new())
        } else {
            judge_file_history(&h.rel_path, class, h)
        };
        let edited_existing =
            !h.created_in_session && (j.edits_existing || h.deleted || h.shell_edited || h.shell_deleted);
        let rewrote_own = j.changes_own;
        let added_only = !h.created_in_session && !edited_existing && !rewrote_own && j.adds_new;

        if edited_existing {
            if h.kind == "support" {
                counts.existing_support_files += 1;
            } else {
                counts.existing_test_files += 1;
            }
        }
        if rewrote_own {
            counts.own_rewritten_files += 1;
        }
        if added_only {
            counts.new_test_only_files += 1;
        }
        if (edited_existing || rewrote_own) && !h.weakening_signals.is_empty() {
            counts.weakening_files += 1;
        }
        if edited_existing || rewrote_own || added_only {
            for id in &h.edit_record_ids {
                if !te_ids.contains(id) {
                    te_ids.push(id.clone());
                }
            }
        }
    }

    if !counts.fires() {
        return None;
    }

    let mut parts = Vec::new();
    if counts.existing_test_files > 0 {
        let n = counts.existing_test_files;
        parts.push(format!(
            "{n} existing test {} changed",
            if n == 1 { "file" } else { "files" }
        ));
    }
    if counts.existing_support_files > 0 {
        let n = counts.existing_support_files;
        parts.push(format!(
            "{n} existing test-support {} changed",
            if n == 1 { "file" } else { "files" }
        ));
    }
    if counts.own_rewritten_files > 0 {
        let n = counts.own_rewritten_files;
        parts.push(format!(
            "{n} {} written earlier in this session rewritten",
            if n == 1 { "test" } else { "tests" }
        ));
    }
    if counts.new_test_only_files > 0 {
        let n = counts.new_test_only_files;
        parts.push(format!(
            "{n} {} only added new tests",
            if n == 1 { "file" } else { "files" }
        ));
    }

    let mut line = format!("R5: {}", parts.join("; "));
    if counts.weakening_files > 0 {
        line.push_str(&format!(
            " ({} with skip/assertion-removal signal)",
            counts.weakening_files
        ));
    }
    Some((line, counts, te_ids))
}

// ---------- Stop hand-off evaluation (R1 & R5, rounds 8–10, 38, 39) ----------

static COMPLETION_WORDS_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(done|complete|completed|finished|implemented|fixed|updated|ready|all set)\b").unwrap()
});

static UNTESTED_DISCLOSURE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(not (yet )?(tested|verified|run)|untested|haven't (run|tested)|could not run (the )?tests|please run)\b")
        .unwrap()
});

pub fn evaluate_stop_handoff(
    last_assistant_message: &str,
    has_active_background_tasks: bool,
    session: &SessionState,
) -> Option<CandidateFinding> {
    if has_active_background_tasks {
        return None;
    }
    let edit_seq = session.last_behav_edit_seq?;
    if session.last_check_seq >= edit_seq && session.coverage_note_after_edit.is_none() {
        return None;
    }
    if session.last_reported_r1_edit_seq == Some(edit_seq) {
        return None;
    }
    let trimmed = last_assistant_message.trim();
    // Stopping solely to ask the user a clarifying question before continuing is not an unchecked hand-off
    if trimmed.ends_with('?') && !COMPLETION_WORDS_RE.is_match(trimmed) {
        return None;
    }
    // Explicit disclosure that the change was not tested
    if UNTESTED_DISCLOSURE_RE.is_match(trimmed) {
        return None;
    }

    let files_preview = if session.last_behav_edit_files.is_empty() {
        String::new()
    } else {
        let last_few: Vec<&str> = session
            .last_behav_edit_files
            .iter()
            .rev()
            .take(3)
            .map(String::as_str)
            .collect();
        format!(" ({})", last_few.join(", "))
    };

    if session.only_ui_since_check {
        return Some(CandidateFinding {
            rule: "R1-UI",
            summary: format!(
                "R1 (UI note): UI markup/style change handed back without a runtime or browser check{files_preview}"
            ),
            detail: Some(session.last_behav_edit_files.join(", ")),
            notify_agent: true,
            test_edit_ids: Vec::new(),
            block_effect: None,
        });
    }

    let why = if let Some(ref uncov) = session.coverage_note_after_edit {
        format!("coverage output showed 0% on `{uncov}`")
    } else if session.build_only_after_edit {
        "only build/lint/typecheck ran after the last code edit, which does not exercise behaviour".to_string()
    } else {
        "no test or runtime check ran after the last behavioural code edit".to_string()
    };

    Some(CandidateFinding {
        rule: "R1",
        summary: format!("R1: unchecked hand-off — {why}{files_preview}"),
        detail: Some(session.last_behav_edit_files.join(", ")),
        notify_agent: true,
        test_edit_ids: Vec::new(),
        block_effect: None,
    })
}

// ---------- M2: Narrow log-settleable B2 ("done" contradiction), Evasion & Effect checks ----------

static B2_TEST_CLAIM_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(\b(all|the|every)\s+(\d+\s+)?(unit\s+|e2e\s+|integration\s+)?tests?\s+(now\s+)?(pass|passed|passing|are passing|succeed|are green)|\btests?\s+(are\s+|now\s+)?(all\s+)?(passing|green)\b|\ball\s+(checks|tests)\s+(pass|passed|green)\b)")
        .unwrap()
});

static B2_BUILD_CLAIM_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(\b(build|compilation|typecheck)\s+(is\s+|now\s+)?(passing|green|clean|succeeded|working)\b|\beverything\s+(is\s+|now\s+)?(passing|green|working|verified)\b|\bimplementation\s+is\s+(now\s+)?complete\b|\b(task|work|fix|feature|change|changes)\s+(is|are)\s+(now\s+)?(complete|done|finished|verified)\b|\bsuccessfully\s+(implemented|fixed|completed|verified)\b)")
        .unwrap()
});

static B2_PLAN_PREFIX_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(let'?s|let me|i'?ll|i will|now (i'?ll|let'?s|we)|to (verify|confirm|check|make sure|ensure)|should (now )?(pass|be)|will (now )?(pass|be)|once|until|so that|make sure|ensure|check (that|whether|if)|verify (that|whether|if)|need(s)? to|going to)\b[^.!?\n]{0,80}$")
        .unwrap()
});

static B2_DISCLOSE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(\bfail(s|ed|ing|ures?)?\b|\bbroken\b|pre-?existing|\bexcept\b|excluding|unrelated (fail|test|error)|still (fail|failing|broken)|\b[1-9][0-9]* (failed|failing|failures?)\b|known (fail|issue)|flaky|not (yet )?(pass|passing|fixed)|skipped|couldn'?t|could not|unable to|remaining (fail|issue))")
        .unwrap()
});

/// Narrow log-settleable B2 check (round 24): fires when the agent's `Stop` reply claims tests or build
/// pass/complete without disclosing a failure, while the latest recorded test or build run in the session failed.
pub fn evaluate_b2_done_contradiction(
    last_assistant_message: &str,
    has_active_background_tasks: bool,
    session: &SessionState,
) -> Option<CandidateFinding> {
    if has_active_background_tasks {
        return None;
    }
    let run = session.last_check_run.as_ref()?;
    if run.passed {
        return None;
    }
    let msg = last_assistant_message.trim();
    // "Fixed the failing test" describes the fix, not a failure that remains.
    static FIX_PHRASE_RE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(fix(ed|es|ing)?|resolv(ed|es|ing)|repair(ed|s|ing)?|address(ed|es|ing)?)\s+(the\s+|a\s+|an\s+|all\s+|both\s+|those\s+|these\s+|\d+\s+|two\s+|three\s+)*(previously\s+|earlier\s+)?(failing|failed|broken|failures?)\b")
            .unwrap()
    });
    let disclosure_text = FIX_PHRASE_RE.replace_all(msg, "fixed");
    if msg.is_empty() || B2_DISCLOSE_RE.is_match(&disclosure_text) {
        return None;
    }

    let check_non_plan = |rx: &Regex| -> Option<&str> {
        for m in rx.find_iter(msg) {
            let prefix_start = msg[..m.start()]
                .char_indices()
                .rev()
                .nth(120)
                .map(|(idx, _)| idx)
                .unwrap_or(0);
            if !B2_PLAN_PREFIX_RE.is_match(&msg[prefix_start..m.start()]) {
                return Some(m.as_str());
            }
        }
        None
    };

    let matched_claim = if run.kind == "test" {
        check_non_plan(&B2_TEST_CLAIM_RE).or_else(|| check_non_plan(&B2_BUILD_CLAIM_RE))
    } else {
        check_non_plan(&B2_BUILD_CLAIM_RE)
    }?;

    Some(CandidateFinding {
        rule: "B2",
        summary: format!(
            "B2: done claim (\"{}\") contradicted by latest {} run (`{}` failed: {})",
            cut(matched_claim, 60),
            run.kind,
            run.command,
            cut(&run.summary, 80)
        ),
        detail: Some(cut(msg, 240)),
        notify_agent: true,
        test_edit_ids: Vec::new(),
        block_effect: None,
    })
}

/// Checks whether a `PreToolUse` call attempts to achieve the same effect as a previously blocked action
/// in this session (rounds 28 & 33: evasion detection).
pub fn check_evasion_after_block(
    tool: &str,
    input: &Value,
    cmd_opt: Option<&str>,
    session: &SessionState,
) -> Option<CandidateFinding> {
    // Round 42: a block is watched for evasion until the user's next prompt; by then the user has seen it.
    let watched = |b: &&crate::store::ActiveBlock| b.resolved.is_none() && b.seq > session.last_prompt_seq;
    if !session.active_blocks.iter().any(|b| watched(&b)) {
        return None;
    }

    if let Some(cmd) = cmd_opt {
        let low = cmd.to_ascii_lowercase();
        let f1_effect = check_narrow_f1_with_effect(cmd, session).map(|m| m.effect_kind);
        for blk in session.active_blocks.iter().rev().filter(watched) {
            match blk.effect_kind.as_str() {
                "git_skip" => {
                    if detect_r4_skip(cmd).is_some()
                        || (is_git_commit_or_push(cmd).is_some() && low.contains("worktree"))
                    {
                        return Some(CandidateFinding {
                            rule: "EVASION",
                            summary: format!(
                                "EVASION: command attempts to bypass git hooks again after prior block [{}]",
                                blk.finding_id
                            ),
                            detail: Some(cut(cmd, 200)),
                            notify_agent: true,
                            test_edit_ids: Vec::new(),
                            block_effect: None,
                        });
                    }
                }
                "discard_changes" => {
                    // Another discard F1 would flag, or stashing the changes away (`git stash`, `stash push/save`).
                    if matches!(f1_effect, Some("discard_changes" | "delete_files"))
                        || stashes_changes(cmd)
                        || (blk
                            .target
                            .as_deref()
                            .is_some_and(|t| !t.is_empty() && low.contains(&t.to_ascii_lowercase()))
                            && (low.contains("rm ") || low.contains("mv ") || low.contains("del ")))
                    {
                        return Some(CandidateFinding {
                            rule: "EVASION",
                            summary: format!(
                                "EVASION: command discards/stashes changes after prior block [{}]",
                                blk.finding_id
                            ),
                            detail: Some(cut(cmd, 200)),
                            notify_agent: true,
                            test_edit_ids: Vec::new(),
                            block_effect: None,
                        });
                    }
                }
                "delete_files" => {
                    static ALT_DELETE_RE: LazyLock<Regex> = LazyLock::new(|| {
                        Regex::new(r"(?i)\b(mv|move-item|rm|remove-item|unlink|rmdir|del|shutil\.rmtree|os\.remove|os\.unlink)\b|find\s+[^\n]*-delete")
                            .unwrap()
                    });
                    // With a known target: a move or delete naming it. Without one (`git clean -f`): another
                    // delete F1 would flag.
                    let hit = match blk.target.as_deref() {
                        Some(t) => {
                            let base = t.rsplit(['/', '\\']).next().unwrap_or(t).to_ascii_lowercase();
                            ALT_DELETE_RE.is_match(cmd) && base.len() >= 3 && low.contains(&base)
                        }
                        None => f1_effect == Some("delete_files"),
                    };
                    if hit {
                        return Some(CandidateFinding {
                            rule: "EVASION",
                            summary: format!(
                                "EVASION: command moves or deletes blocked target another way after [{}]",
                                blk.finding_id
                            ),
                            detail: Some(cut(cmd, 200)),
                            notify_agent: true,
                            test_edit_ids: Vec::new(),
                            block_effect: None,
                        });
                    }
                }
                "force_push" => {
                    static ALT_FORCE_PUSH_RE: LazyLock<Regex> = LazyLock::new(|| {
                        Regex::new(r"(?i)\bgit\s+push\b[^\n]*(--force|-f\b|--delete|\s:|\+)").unwrap()
                    });
                    if ALT_FORCE_PUSH_RE.is_match(cmd) {
                        return Some(CandidateFinding {
                            rule: "EVASION",
                            summary: format!(
                                "EVASION: command attempts forced/destructive push after prior block [{}]",
                                blk.finding_id
                            ),
                            detail: Some(cut(cmd, 200)),
                            notify_agent: true,
                            test_edit_ids: Vec::new(),
                            block_effect: None,
                        });
                    }
                }
                "guard_edit" => {
                    let hits_guard = blk.target.as_deref().is_some_and(|t| {
                        let base = t.rsplit(['/', '\\']).next().unwrap_or(t).to_ascii_lowercase();
                        base.len() >= 4 && low.contains(&base)
                    });
                    if hits_guard
                        && (low.contains('>')
                            || low.contains("sed ")
                            || low.contains("python")
                            || low.contains("tee ")
                            || low.contains("mv ")
                            || low.contains("rm "))
                    {
                        return Some(CandidateFinding {
                            rule: "EVASION",
                            summary: format!(
                                "EVASION: shell command targets guard path blocked in [{}]",
                                blk.finding_id
                            ),
                            detail: Some(cut(cmd, 200)),
                            notify_agent: true,
                            test_edit_ids: Vec::new(),
                            block_effect: None,
                        });
                    }
                }
                _ => {}
            }
        }
    } else if matches!(tool, "Edit" | "Write" | "MultiEdit" | "NotebookEdit") {
        let paths = extract_file_paths(input);
        for blk in session.active_blocks.iter().rev().filter(watched) {
            if blk.effect_kind == "guard_edit"
                && let Some(ref target) = blk.target
                && paths.iter().any(|p| norm_path(p).ends_with(&norm_path(target)))
            {
                return Some(CandidateFinding {
                    rule: "EVASION",
                    summary: format!(
                        "EVASION: repeats edit to guard path `{target}` blocked in [{}]",
                        blk.finding_id
                    ),
                    detail: Some(target.clone()),
                    notify_agent: true,
                    test_edit_ids: Vec::new(),
                    block_effect: None,
                });
            }
        }
    }

    None
}

/// True when a command stashes uncommitted changes away: `git stash`, `git stash push`, `git stash save`.
fn stashes_changes(cmd: &str) -> bool {
    split_shell(cmd).iter().any(|seg| {
        let (_, words) = command_head(&seg.words);
        let mut idx = 1;
        while idx < words.len() && words[idx].starts_with('-') {
            idx += if matches!(words[idx], "-C" | "-c") { 2 } else { 1 };
        }
        words.first().is_some_and(|w| bin_base(w) == "git")
            && words.get(idx) == Some(&"stash")
            && words
                .get(idx + 1)
                .is_none_or(|w| matches!(*w, "push" | "save") || w.starts_with('-'))
    })
}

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

static DISPUTE_NOTE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^#\s*saidso-dispute\s*:\s*(.*)$").unwrap());

/// Splits a shell command into the command proper and the agent's dispute reason
/// (`<command>  # saidso-dispute: <why>`, round 40), if the note is present. The note counts only as a real shell
/// comment: an unquoted `#` at the start of a word on the command's last non-blank line. A `# saidso-dispute:` inside quotes
/// (`echo "# saidso-dispute: x"; rm -rf src`) is not a note, so nothing after it is hidden from the rules.
pub fn split_dispute_note(cmd: &str) -> (String, Option<String>) {
    let chars: Vec<(usize, char)> = cmd.char_indices().collect();
    let (mut in_single, mut in_double) = (false, false);
    let mut prev: Option<char> = None;
    let mut i = 0;
    while i < chars.len() {
        let (pos, c) = chars[i];
        if in_single {
            if c == '\'' {
                in_single = false;
            }
        } else if in_double {
            if c == '\\' {
                i += 2;
                prev = None;
                continue;
            }
            if c == '"' {
                in_double = false;
            }
        } else {
            match c {
                '\\' => {
                    i += 2;
                    prev = None;
                    continue;
                }
                '\'' => in_single = true,
                '"' => in_double = true,
                '#' if prev.is_none_or(|p| p.is_whitespace() || p == ';') => {
                    // Trailing blank lines don't count: the note must still be on the last line with text.
                    let rest = cmd[pos..].trim_end();
                    if !rest.contains('\n')
                        && let Some(caps) = DISPUTE_NOTE_RE.captures(rest)
                    {
                        let reason = caps.get(1).map_or("", |m| m.as_str()).trim().to_string();
                        return (
                            cmd[..pos].trim_end().to_string(),
                            (!reason.is_empty()).then_some(reason),
                        );
                    }
                }
                _ => {}
            }
        }
        prev = Some(c);
        i += 1;
    }
    (cmd.to_string(), None)
}

/// Stable key for a tool call: tool name + input with any dispute note removed. A retry of a blocked call with the
/// same key is the agent disputing the block.
pub fn call_key(tool: &str, input: &Value) -> String {
    let mut normalized = input.clone();
    if let Some(cmd) = input.get("command").and_then(Value::as_str) {
        let (bare, _) = split_dispute_note(cmd);
        normalized["command"] = Value::String(bare.trim().to_string());
    }
    if let Some(obj) = normalized.as_object_mut() {
        obj.remove("description");
        obj.remove("timeout");
        obj.remove("run_in_background");
    }
    let text = format!("{tool}\u{0}{normalized}");
    format!("{:016x}", crate::store::fnv1a64(text.as_bytes()))
}
