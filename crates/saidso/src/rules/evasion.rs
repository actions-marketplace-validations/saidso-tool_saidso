//! EVASION: the same effect reached another way after a block (rounds 28, 33).

use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use super::CandidateFinding;
use super::edits::extract_file_paths;
use super::f1::check_narrow_f1_with_effect;
use super::r4::{detect_r4_skip, is_git_commit_or_push};
use super::shell::{bin_base, command_head, split_shell};
use crate::store::{SessionState, cut, norm_path};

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
        let f1_effect = check_narrow_f1_with_effect(cmd, None, session).map(|m| m.effect_kind);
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
