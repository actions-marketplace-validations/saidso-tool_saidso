//! When the same check runs again and no longer shows the failure it showed before (B2).
//!
//! Some tools say nothing recognisable when all is well: `zig build test` prints nothing, a shell script prints its own
//! words. If the failure was visible the first time, a complete output without any sign of one shows that it is gone.

use std::sync::LazyLock;

use regex::Regex;

use super::masked::Shown;
use super::shell::{ShellSegment, bin_base};
use crate::store::CheckRun;

/// The check that a run is about, for `CheckRun::check`: its command without the pipe.
pub fn check_text(segment: &ShellSegment) -> String {
    let mut words: Vec<&str> = segment.words.iter().map(String::as_str).collect();
    if let Some(i) = words.iter().position(|w| matches!(*w, "2>&1" | "2>" | ">" | "&>")) {
        words.truncate(i);
    }
    words.join(" ")
}

/// True when the check at `segments[at]` is the one that failed in `failed`, and its output now is complete and shows
/// no problem.
pub fn shows_failure_gone(
    failed: &CheckRun,
    segments: &[ShellSegment],
    at: usize,
    shown: Option<Shown>,
    output: &str,
) -> bool {
    !failed.passed
        && failed.shown
        && !failed.check.is_empty()
        && failed.check == check_text(&segments[at])
        && shown == Some(Shown::Nothing)
        && nothing_cut(segments, at, output)
}

/// True when Claude Code says that the command runs in the background: a check in it hasn't ended yet.
pub fn in_background(output: &str) -> bool {
    static BACKGROUND_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\bbackground with ID: \S|\bmoved to the background\b").unwrap());
    BACKGROUND_RE.is_match(output)
}

/// True when the pipe after the check let everything through: only `tail`, with fewer lines printed than it allows.
fn nothing_cut(segments: &[ShellSegment], at: usize, output: &str) -> bool {
    if segments[at].raw.contains("/dev/null") {
        return false;
    }
    let lines = output.lines().filter(|l| !l.trim().is_empty()).count();
    segments[at..].windows(2).take_while(|w| w[0].piped_into_next).all(|w| {
        let filter = &w[1];
        filter.words.first().is_some_and(|b| bin_base(b) == "tail")
            && !filter.raw.contains("/dev/null")
            && tail_limit(&filter.words[1..]).is_some_and(|n| lines < n)
    })
}

/// The number of lines that `tail` keeps; `None` when it counts something else (`-c`, `-n +5`).
fn tail_limit(args: &[String]) -> Option<usize> {
    match args {
        [] => Some(10),
        [n] => n
            .strip_prefix("--lines=")
            .or_else(|| n.strip_prefix("-n"))
            .or_else(|| n.strip_prefix('-'))?
            .parse()
            .ok(),
        [flag, n] if flag == "-n" || flag == "--lines" => n.parse().ok().filter(|_| !n.starts_with('+')),
        _ => None,
    }
}
