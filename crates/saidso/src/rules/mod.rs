//! Deterministic process and safety rules for Claude Code (no LLM calls). Every rule reports; R4, F1, B2 and
//! G1-SELF can also block when the user switches blocking on for them.
//!
//! Implements the rules settled in the decision rounds of `concept-notes.md`:
//! - **R1** (`R1`, `R1-UI`): behavioural code change handed off at `Stop` with no check run after it (rounds 8–10, 29, 33, 39).
//! - **R4**: git hook bypasses (with preceding hook crash-vs-finding context, round 33) and check exit codes masked
//!   by a pipe before a commit or push (round 35), when the visible output doesn't show that the check passed.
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
//!
//! One module per rule; `shell`, `checks`, `edits` and `dispute` hold what several rules share.

mod b2;
mod checks;
mod dispute;
mod edits;
mod evasion;
mod f1;
mod f1_data;
mod f1_loss;
mod g1;
mod masked;
mod r1;
mod r4;
mod r4_effect;
mod r5;
mod rerun;
mod shell;
mod targets;
#[cfg(test)]
mod tests;
mod writes;

pub use b2::{evaluate_b2_done_contradiction, excuses_failure};
pub use checks::{Exit, analyze_command_execution, apply_post_command_state, is_browser_verification_tool};
pub use dispute::{call_key, split_dispute_note};
pub use edits::extract_file_paths;
pub use evasion::check_evasion_after_block;
#[cfg(test)]
pub use f1::check_narrow_f1;
pub use f1::{check_narrow_f1_with_effect, note_preexisting_shell_targets};
pub use f1_loss::snapshot_changed_files;
#[cfg(test)]
pub use g1::is_guard_path;
pub use g1::{check_guard_and_r3_file, check_guard_and_r3_shell, saidso_config_subcommand};
pub use r1::{evaluate_stop_handoff, forget_deleted_files};
pub use r4::{detect_r4_script_skip, detect_r4_skip, is_git_commit_or_push};
pub use r4_effect::{
    CommitDir, check_commit_effect_after_success, commit_dir, git_commit_made, snapshot_untracked_files,
};
pub use r5::{record_applied_file_edit, record_applied_shell_test_edits, summarize_session_r5};
pub use shell::strip_data_heredocs;
pub use writes::record_shell_code_writes;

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
