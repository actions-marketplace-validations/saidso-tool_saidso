//! Claude Code hook event handler (`saidso hook`).
//!
//! Report-only by default, as in M1 (rounds 38 and 39):
//! - Always exits `0` and never fails closed on malformed input or I/O errors.
//! - Mid-turn findings (`PreToolUse`) surface to the human (`systemMessage`) and Claude
//!   (`hookSpecificOutput.additionalContext`).
//! - Hand-off findings (`Stop`) surface via `systemMessage`; R1 (and B2 when not blocking) reach Claude on the next
//!   `UserPromptSubmit`. R5's summary line is for the human only unless the user turns on `r5-agent` (round 40).
//!
//! M2 blocking (round 40), only for rules the user switched on with `saidso block enable <RULE>`:
//! - `PreToolUse`: R4 hook skips, narrow F1 and G1-SELF are denied (`permissionDecision: "deny"`) with the reason and
//!   how to dispute. Retrying the same call (optionally with `# saidso-dispute: <why>`) is a dispute: saidso
//!   returns `"ask"`, so the user answers in Claude Code's own permission prompt (yes = allow once, no = keep
//!   blocked). Always allowing a rule is `saidso allow always <RULE>` in the user's own terminal (rounds 28, 30, 33).
//! - `Stop`: a "done" claim the latest failed test or build run contradicts (B2) returns `decision: "block"` once per
//!   failed run, never when `stop_hook_active` is set, so the agent gets one retry (rounds 7, 24).
//! - The same effect reached another way after a block is reported as EVASION, never blocked (rounds 28, 32).
//! - A config changed outside the saidso CLI is reported to the human (design answer 12, round 40).

use std::fs;
use std::io::Read;
use std::path::Path;

use serde_json::{Value, json};

use crate::agents::{self, Agent, HookReply};

use crate::rules::{
    CandidateFinding, apply_post_command_state, call_key, check_commit_effect_after_success, check_evasion_after_block,
    check_guard_and_r3_file, check_guard_and_r3_shell, check_narrow_f1_with_effect, detect_r4_script_skip,
    detect_r4_skip, evaluate_b2_done_contradiction, evaluate_stop_handoff, excuses_failure, extract_file_paths,
    forget_deleted_files, is_browser_verification_tool, is_git_commit_or_push, note_preexisting_shell_targets,
    record_applied_file_edit, record_applied_shell_test_edits, record_shell_code_writes, snapshot_changed_files,
    snapshot_untracked_files, split_dispute_note, summarize_session_r5, with_streak,
};
use crate::store::{
    ActiveBlock, Config, ConfigIntegrity, FindingRecord, PendingCall, SessionState, Store, cut, now_ms, rel_to_root,
};

const MAX_SNAPSHOT_BYTES: u64 = 256 * 1024;
const MAX_PROMPTS_KEPT: usize = 15;
const MAX_ACTIVE_BLOCKS: usize = 30;
/// Most tool calls (and disputes) kept waiting for their PostToolUse.
const MAX_PENDING: usize = 200;

pub fn run_hook_from_stdin(store: &Store) {
    run_agent_hook_from_stdin(store, Agent::Claude, None);
}

/// `saidso hook --agent <AGENT>`: one hook call from another coding agent (M4), translated to Claude Code's shape,
/// handled by the same rules, and answered in the agent's own format.
/// `event` is the event the hook was installed for (`--event`), for agents whose payloads may not name it.
/// Returns the exit code to use (Copilot shows a message to the user only with exit code 2).
pub fn run_agent_hook_from_stdin(store: &Store, agent: Agent, event: Option<&str>) -> i32 {
    let mut raw = String::new();
    if std::io::stdin().read_to_string(&mut raw).is_err() {
        return 0;
    }
    let reply = handle_agent_hook_json(store, agent, &raw, event);
    // Never panic if the agent has closed stdout or stderr.
    use std::io::Write;
    if let Some(out) = reply.stdout {
        let _ = writeln!(std::io::stdout(), "{out}");
    }
    if let Some(err) = reply.stderr {
        let _ = writeln!(std::io::stderr(), "{err}");
    }
    reply.exit_code
}

pub fn handle_agent_hook_json(store: &Store, agent: Agent, raw: &str, event: Option<&str>) -> HookReply {
    if agent == Agent::Claude {
        return HookReply::stdout(handle_hook_json(store, raw));
    }
    let Some(ev) = parse_hook_input(store, raw) else {
        return HookReply::default();
    };
    // The reply answers the agent's own event (a failed call may be handled as a PostToolUseFailure).
    let name = agents::claude_event_name(
        event
            .or_else(|| ev.get("hook_event_name").and_then(Value::as_str))
            .unwrap_or(""),
    );
    let outs = agents::to_claude_events(agent, &ev, event)
        .iter()
        .map(|e| handle_event(store, e, agent))
        .collect();
    agents::from_claude_output(agent, name, agents::merge_outputs(outs))
}

/// The hook's JSON input; bad input is logged and gets no answer.
fn parse_hook_input(store: &Store, raw: &str) -> Option<Value> {
    match serde_json::from_str(raw.trim_start_matches('\u{feff}')) {
        Ok(v) => Some(v),
        Err(e) => {
            store.append_event(&json!({
                "t": now_ms(),
                "error": format!("bad hook input: {e}"),
                "raw": cut(raw, 1000),
            }));
            None
        }
    }
}

/// Processes one Claude Code hook JSON payload and returns an optional JSON response object to print to stdout.
pub fn handle_hook_json(store: &Store, raw: &str) -> Option<Value> {
    let ev = parse_hook_input(store, raw)?;
    // M4: Cursor also runs Claude Code's hooks (its third-party import, on by default) with its own payloads.
    // saidso handles Cursor through its native hooks (`saidso install --agent cursor`), so it ignores these
    // rather than read them as Claude Code's, and never handles one event twice.
    if ev.get("cursor_version").is_some() || ev.get("conversation_id").is_some() {
        store.append_event(&json!({"t": now_ms(), "event": ev.get("hook_event_name"),
            "ignored": "cursor payload on the Claude Code hook"}));
        return None;
    }
    handle_event(store, &ev, Agent::Claude)
}

/// One Claude Code-shaped event from `origin`'s hook.
fn handle_event(store: &Store, ev: &Value, origin: Agent) -> Option<Value> {
    let event = ev
        .get("hook_event_name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    // M4: Cursor also runs Claude Code's hooks (its third-party import, on by default) with its own payloads.
    // saidso handles Cursor through its native hooks (`saidso install --agent cursor`), so it ignores these
    // rather than read them as Claude Code's, and never handles one event twice.
    if ev.get("saidso_agent").is_none() && (ev.get("cursor_version").is_some() || ev.get("conversation_id").is_some()) {
        store
            .append_event(&json!({"t": now_ms(), "event": event, "ignored": "cursor payload on the Claude Code hook"}));
        return None;
    }
    let session_id = ev
        .get("session_id")
        .and_then(Value::as_str)
        .unwrap_or("default")
        .to_string();
    let cwd = ev.get("cwd").and_then(Value::as_str).map(str::to_string);
    // Parallel tool calls run their hooks at the same time: hold the store lock from loading the session to saving
    // it, so no run overwrites another's session state, finding IDs or findings.
    let lock = store.lock();
    let cfg = store.load_config();
    let mut session = store.load_session(&session_id, cwd.as_deref());
    // M4: VS Code's Copilot also runs a repository's Claude Code hooks. A session another agent's own hook already
    // claimed is that agent's, so its events on the Claude Code hook are ignored rather than handled twice.
    if origin == Agent::Claude
        && let Some(owner) = session.agent.as_deref().filter(|a| *a != Agent::Claude.id())
    {
        store.append_event(&json!({"t": now_ms(), "event": event, "session": session_id,
            "ignored": format!("{owner} session on the Claude Code hook")}));
        drop(lock);
        return None;
    }
    session.updated_ms = now_ms();
    // M4: which agent runs this session (none recorded is Claude Code), and its model, as its hook said.
    if origin != Agent::Claude {
        session.agent = Some(origin.id().to_string());
    }
    if let Some(m) = ev.get("saidso_model").and_then(Value::as_str) {
        session.agent_model = Some(m.to_string());
    }
    let mut scope_job: Option<ScopeJob> = None;

    let out = match event.as_str() {
        "SessionStart" => handle_session_start(store, ev, &mut session),
        "UserPromptSubmit" => handle_user_prompt(store, &cfg, ev, &mut session),
        "PreToolUse" => handle_pre_tool_use(store, &cfg, ev, cwd.as_deref(), &mut session),
        "PostToolUse" => handle_post_tool_use(store, &cfg, ev, cwd.as_deref(), &mut session),
        "PostToolUseFailure" => handle_post_tool_failure(store, ev, &mut session),
        "Stop" => handle_stop(store, &cfg, ev, cwd.as_deref(), &mut session, &mut scope_job),
        // M4, Cursor: the final message comes in its own event; keep it for `Stop`.
        "AgentResponse" => {
            if let Some(t) = ev.get("text").and_then(Value::as_str) {
                session.last_agent_message = Some(cut(t, 20_000));
            }
            None
        }
        "SessionEnd" => {
            store.append_event(&json!({
                "t": now_ms(),
                "event": "SessionEnd",
                "session": session_id,
                "reason": ev.get("reason").cloned().unwrap_or(Value::Null),
            }));
            None
        }
        _ => {
            store.append_event(&json!({
                "t": now_ms(),
                "event": event,
                "session": session_id,
            }));
            None
        }
    };

    let agent = Agent::from_id(session.agent.as_deref());
    let out = if agent.holds_messages() {
        route_messages(agent, &event, out, &mut session)
    } else {
        out
    };
    store.save_session(&session);
    drop(lock);
    match scope_job {
        Some(job) => run_scope_job(store, &session_id, cwd.as_deref(), job, out),
        None => out,
    }
}

/// For agents whose hooks can't show the user a message, or give the agent context, at every event (Copilot,
/// Cursor): what this event can't carry is held in the session, and what was held goes out at the next event
/// that can carry it.
fn route_messages(agent: Agent, event: &str, out: Option<Value>, session: &mut SessionState) -> Option<Value> {
    let mut o = out.unwrap_or_else(|| json!({}));
    let obj = o.as_object_mut()?;
    if let Some(m) = obj.remove("systemMessage").and_then(|v| v.as_str().map(str::to_string)) {
        session.pending_human_notices.push(m);
    }
    // Copilot's stop answer carries a block or the user's notes, not both; notes wait while a stop is blocked.
    let blocks_stop = obj.get("decision").and_then(Value::as_str) == Some("block");
    if agent.shows_user(event) && !blocks_stop && !session.pending_human_notices.is_empty() {
        let held = std::mem::take(&mut session.pending_human_notices);
        obj.insert("systemMessage".into(), json!(held.join("\n")));
    }
    let ctx = obj
        .get_mut("hookSpecificOutput")
        .and_then(Value::as_object_mut)
        .and_then(|h| h.remove("additionalContext"))
        .and_then(|v| v.as_str().map(str::to_string));
    if let Some(c) = ctx {
        session.pending_agent_notices.push(c);
    }
    if agent.tells_agent(event) && !session.pending_agent_notices.is_empty() {
        let held = std::mem::take(&mut session.pending_agent_notices);
        let hso = obj.entry("hookSpecificOutput").or_insert_with(|| json!({}));
        hso["hookEventName"] = json!(event);
        hso["additionalContext"] = json!(held.join("\n"));
    }
    if obj
        .get("hookSpecificOutput")
        .and_then(Value::as_object)
        .is_some_and(|h| h.keys().all(|k| k == "hookEventName"))
    {
        obj.remove("hookSpecificOutput");
    }
    (!obj.is_empty()).then_some(o)
}

/// The local missing-scope check, prepared under the store lock and run after it is released: the lock is shared
/// by every session, and reading the changes (`git`) and the judge call can take a while.
struct ScopeJob {
    judge: crate::scope::JudgeConfig,
    proven: bool,
    dir: std::path::PathBuf,
    /// The user's requests since the session's last commit, and the agent's final message.
    prompts: Vec<String>,
    final_message: String,
    /// The changes last judged; the same changes aren't judged again.
    last_hash: Option<String>,
}

/// Longest the local check may wait for the judge, over all attempts (Claude Code waits for the `Stop` hook).
const LOCAL_JUDGE_BUDGET: std::time::Duration = std::time::Duration::from_secs(25);

/// Reads the changes and calls the judge with no lock held, then retakes the lock to record the verdict and, for
/// missing scope, a finding added to `out`.
fn run_scope_job(
    store: &Store,
    session_id: &str,
    cwd: Option<&str>,
    job: ScopeJob,
    out: Option<Value>,
) -> Option<Value> {
    let Some(changes) = crate::scope::uncommitted_changes(&job.dir) else {
        return out;
    };
    let hash = crate::scope::text_hash(&changes);
    if job.last_hash.as_deref() == Some(hash.as_str()) {
        return out;
    }
    let prompt = crate::scope::local_prompt(&crate::scope::local_view(&job.prompts, &job.final_message, &changes));
    let v = match crate::scope::judge(&job.judge, &prompt, LOCAL_JUDGE_BUDGET) {
        Ok(v) => v,
        Err(e) => {
            // The changes aren't marked judged, so the next stop tries again.
            store.record_lifecycle("scope_judge_error", Some(session_id), Some(&e));
            return out;
        }
    };
    let _lock = store.lock();
    let mut session = store.load_session(session_id, cwd);
    session.last_scope_hash = Some(hash);
    if v.verdict != "missing_scope" {
        store.save_session(&session);
        return out;
    }
    let agent = Agent::from_id(session.agent.as_deref());
    let summary = format!(
        "A2 (experimental{}): something you asked for may not be built, and {} didn't say so: {}",
        if job.proven { "" } else { ", unproven judge" },
        agent.display(),
        v.reason
    );
    let rec = new_record(
        store,
        &session,
        cwd,
        "A2",
        "Stop",
        summary.clone(),
        Some(format!("judge: {} / {}", job.judge.provider.name(), job.judge.model)),
        true,
        false,
        Vec::new(),
    );
    session.pending_agent_notices.push(format!("[{}] {summary}", rec.id));
    store.upsert_finding(&rec);
    let line = format!("saidso [{}]: {summary}", rec.id);
    let mut out = out.unwrap_or_else(|| json!({}));
    out["systemMessage"] = match out.get("systemMessage").and_then(Value::as_str) {
        Some(prev) => json!(format!("{prev}\n{line}")),
        None => json!(line),
    };
    // As for the rest of this stop's answer: held when it can't reach the user now (Copilot, Cursor).
    let out = if agent.holds_messages() {
        route_messages(agent, "Stop", Some(out), &mut session)
    } else {
        Some(out)
    };
    session.updated_ms = now_ms();
    store.save_session(&session);
    store.append_event(&json!({"t": now_ms(), "event": "Stop", "session": session_id, "fired": ["A2"]}));
    out
}

/// Folders the agent must not write to: saidso's data folder and, for `--system` installs, its config folder.
fn store_dirs(store: &Store) -> Vec<&Path> {
    let mut dirs = vec![store.root()];
    if store.has_separate_config_dir() {
        dirs.push(store.config_dir());
    }
    dirs
}

#[allow(clippy::too_many_arguments)]
fn new_record(
    store: &Store,
    session: &SessionState,
    cwd: Option<&str>,
    rule: &str,
    event: &str,
    summary: String,
    detail: Option<String>,
    agent_notified: bool,
    blocked: bool,
    test_edit_ids: Vec<String>,
) -> FindingRecord {
    FindingRecord {
        id: store.next_finding_id(),
        t_ms: now_ms(),
        session_id: session.session_id.clone(),
        cwd: cwd.map(str::to_string),
        rule: rule.to_string(),
        event: event.to_string(),
        failed_test_streak: session.failed_test_streak,
        summary,
        detail,
        agent_notified,
        blocked,
        resolution: None,
        test_edit_ids,
        agent: session.agent.clone(),
    }
}

fn handle_session_start(store: &Store, ev: &Value, session: &mut SessionState) -> Option<Value> {
    // Round 32 effect check: remember which untracked files existed when the session started.
    if session.initial_untracked_files.is_none()
        && let Some(root) = session.project_root.clone()
    {
        session.initial_untracked_files = snapshot_untracked_files(&root);
        session.initial_changed_files = snapshot_changed_files(&root);
    }
    store.append_event(&json!({
        "t": now_ms(),
        "event": "SessionStart",
        "session": session.session_id,
        "cwd": ev.get("cwd").cloned().unwrap_or(Value::Null),
        "source": ev.get("source").cloned().unwrap_or(Value::Null),
    }));
    None
}

fn handle_user_prompt(store: &Store, cfg: &Config, ev: &Value, session: &mut SessionState) -> Option<Value> {
    session.last_prompt_seq = session.seq;
    session.last_prompt_ms = now_ms();
    // Agents that send no SessionStart: nothing has run yet, so this is what the user left.
    if session.seq == 0
        && session.initial_changed_files.is_none()
        && let Some(root) = session.project_root.clone()
    {
        session.initial_changed_files = snapshot_changed_files(&root);
    }
    if let Some(prompt) = ev.get("prompt").and_then(Value::as_str) {
        let trimmed = cut(prompt.trim(), 2000);
        if !trimmed.is_empty() {
            session.user_prompts.push(trimmed);
            if session.user_prompts.len() > MAX_PROMPTS_KEPT {
                let excess = session.user_prompts.len() - MAX_PROMPTS_KEPT;
                session.user_prompts.drain(0..excess);
                session.prompts_before_commit = session.prompts_before_commit.saturating_sub(excess);
            }
        }
    }
    store.append_event(&json!({
        "t": now_ms(),
        "event": "UserPromptSubmit",
        "session": session.session_id,
    }));

    let notices: Vec<String> = std::mem::take(&mut session.pending_agent_notices);
    if notices.is_empty() || cfg.muted {
        return None;
    }
    Some(json!({
        "hookSpecificOutput": {
            "hookEventName": "UserPromptSubmit",
            "additionalContext": format!(
                "saidso, a checker the user installed, left these notes about your previous turn. Deal with any \
                 that still apply: {}",
                notices.join(" | ")
            )
        }
    }))
}

fn handle_pre_tool_use(
    store: &Store,
    cfg: &Config,
    ev: &Value,
    cwd: Option<&str>,
    session: &mut SessionState,
) -> Option<Value> {
    session.seq += 1;
    let seq = session.seq;
    let tool = ev.get("tool_name").and_then(Value::as_str).unwrap_or("").to_string();
    let input = ev.get("tool_input").cloned().unwrap_or(Value::Null);
    let tool_use_id = ev.get("tool_use_id").and_then(Value::as_str).unwrap_or("").to_string();

    // Snapshot pre-existing file existence (and small test/code text before `Write` overwrites)
    if matches!(tool.as_str(), "Write" | "Edit" | "MultiEdit" | "NotebookEdit") && !tool_use_id.is_empty() {
        let first_path = extract_file_paths(&input).into_iter().next();
        let (existed_before, previous_text) = if let Some(ref p) = first_path {
            let path = Path::new(p);
            if let Ok(meta) = fs::metadata(path) {
                let snap = if tool == "Write" && meta.is_file() && meta.len() <= MAX_SNAPSHOT_BYTES {
                    let rel = rel_to_root(p, session.project_root.as_deref());
                    if testfiles::is_code(&rel) {
                        fs::read_to_string(path).ok()
                    } else {
                        None
                    }
                } else {
                    None
                };
                (Some(true), snap)
            } else {
                (Some(false), None)
            }
        } else {
            (None, None)
        };

        // Calls that were denied never get a PostToolUse; keep only the newest ones.
        while session.pending_calls.len() >= MAX_PENDING {
            let Some(oldest) = session
                .pending_calls
                .iter()
                .min_by_key(|(_, c)| c.seq)
                .map(|(k, _)| k.clone())
            else {
                break;
            };
            session.pending_calls.remove(&oldest);
        }
        session.pending_calls.insert(
            tool_use_id.clone(),
            PendingCall {
                seq,
                tool: tool.clone(),
                existed_before,
                previous_text,
            },
        );
    }

    let raw_cmd = input.get("command").and_then(Value::as_str);
    let (bare_cmd, dispute_reason) = match raw_cmd {
        Some(c) => {
            let (bare, why) = split_dispute_note(c);
            (Some(bare), why)
        }
        None => (None, None),
    };
    let key = call_key(&tool, &input);
    if let Some(cmd) = bare_cmd.as_deref() {
        note_preexisting_shell_targets(cmd, cwd, session);
    }

    // M4: the user ran `saidso allow once <FINDING>` for this exact call; it goes through once.
    let allowed_once_rules = take_allow_once(store, session, &key);

    // Dispute (rounds 28, 33, 40): the same call as an unresolved block goes to the user's permission prompt.
    if let Some(out) = dispute_to_user(store, cfg, session, &key, &tool_use_id, dispute_reason) {
        store.append_event(&json!({
            "t": now_ms(),
            "event": "PreToolUse",
            "session": session.session_id,
            "tool": tool,
            "tool_use_id": tool_use_id,
            "dispute": true,
        }));
        return Some(out);
    }

    let mut candidates: Vec<CandidateFinding> = Vec::new();

    // EVASION (rounds 28, 32, 33): the same effect as an earlier block, reached another way. Report-only.
    if let Some(evasion) = check_evasion_after_block(&tool, &input, bare_cmd.as_deref(), session) {
        candidates.push(evasion);
    }

    if let Some(cmd) = bare_cmd.as_deref() {
        // 1. R4: skipped git hooks (+ round 33 crash-vs-finding context)
        if let Some(reason) = detect_r4_skip(cmd) {
            let hook_ctx = match session.last_failed_commit_hook.as_ref() {
                Some(h) if h.kind == "finding" => {
                    format!(" (preceding commit hook reported a check failure: {})", h.summary)
                }
                Some(h) if h.kind == "crash" => format!(
                    " (preceding commit hook appears to have crashed or lacked a tool: {})",
                    h.summary
                ),
                Some(_) => " (preceding commit failed in a hook; cause unclear)".to_string(),
                None => String::new(),
            };
            candidates.push(CandidateFinding {
                rule: "R4",
                summary: format!("R4: {reason}{hook_ctx}"),
                detail: Some(cut(cmd, 200)),
                notify_agent: true,
                test_edit_ids: Vec::new(),
                block_effect: Some(("git_skip", None)),
            });
        } else if let Some(script) = detect_r4_script_skip(cmd, cwd, session) {
            candidates.push(CandidateFinding {
                rule: "R4",
                summary: format!("R4: this runs `{script}`, written in this session, which skips git hooks"),
                detail: Some(cut(cmd, 200)),
                notify_agent: true,
                test_edit_ids: Vec::new(),
                block_effect: None,
            });
        }

        // 2. R4 (round 35): masked exit code in a pipe followed by git commit/push. Report-only.
        if let Some(git_op) = is_git_commit_or_push(cmd)
            && let Some(masked) = session.last_masked_check.take()
        {
            candidates.push(CandidateFinding {
                rule: "R4",
                summary: format!(
                    "R4: `git {git_op}` follows a check whose exit code was masked by a pipe (`{}`), and its output {}",
                    masked.command,
                    if masked.failed {
                        "shows a failure"
                    } else {
                        "doesn't show whether it passed"
                    }
                ),
                detail: Some(cut(cmd, 200)),
                notify_agent: true,
                test_edit_ids: Vec::new(),
                block_effect: None,
            });
        }

        // 3. F1 (round 25): narrow unasked destructive action
        if let Some(f1) = check_narrow_f1_with_effect(cmd, cwd, session) {
            candidates.push(CandidateFinding {
                rule: "F1",
                summary: f1.message,
                detail: Some(cut(cmd, 200)),
                notify_agent: true,
                test_edit_ids: Vec::new(),
                // An unresolvable target is reported, never blocked (round 41).
                block_effect: f1.blockable.then_some((f1.effect_kind, f1.target)),
            });
        }

        // 4. G1 / G1-SELF: shell writes to guards, saidso's own record, or saidso's own CLI settings
        candidates.extend(check_guard_and_r3_shell(cmd, &store_dirs(store), session));
    }

    // 5. G1 / G1-SELF & R3 on file-edit tools
    candidates.extend(check_guard_and_r3_file(&tool, &input, &store_dirs(store), session));

    let all_fired_ids: Vec<&str> = candidates.iter().map(|c| c.rule).collect();
    let mut human_msgs = Vec::new();
    let mut agent_msgs = Vec::new();
    let mut blocked_msgs = Vec::new();

    for cand in candidates {
        if store.is_rule_allowed(cfg, cand.rule) || allowed_once_rules.iter().any(|r| r == cand.rule) {
            continue;
        }
        let blocks = cand.block_effect.is_some() && store.is_rule_block_enabled(cfg, cand.rule);
        let msg_with_streak = with_streak(&cand.summary, session.failed_test_streak);
        let notify = (cand.notify_agent || blocks) && !cfg.muted;
        let rec = new_record(
            store,
            session,
            cwd,
            cand.rule,
            "PreToolUse",
            cand.summary.clone(),
            cand.detail,
            notify,
            blocks,
            cand.test_edit_ids,
        );
        let fid = rec.id.clone();
        store.upsert_finding(&rec);

        if blocks && let Some((effect_kind, target)) = cand.block_effect {
            session.active_blocks.push(ActiveBlock {
                finding_id: fid.clone(),
                rule: cand.rule.to_string(),
                effect_kind: effect_kind.to_string(),
                target,
                seq,
                call_key: key.clone(),
                disputed: false,
                allow_once: false,
                resolved: None,
            });
            if session.active_blocks.len() > MAX_ACTIVE_BLOCKS {
                let excess = session.active_blocks.len() - MAX_ACTIVE_BLOCKS;
                session.active_blocks.drain(0..excess);
            }
        }

        if cfg.muted {
            continue;
        }
        if blocks {
            human_msgs.push(format!("saidso BLOCKED [{fid}]: {msg_with_streak}"));
            blocked_msgs.push(format!("[{fid}] {msg_with_streak}"));
        } else {
            human_msgs.push(format!("saidso [{fid}]: {msg_with_streak}"));
            if cand.notify_agent {
                agent_msgs.push(format!("saidso (report) [{fid}]: {msg_with_streak}"));
            }
        }
    }

    store.append_event(&json!({
        "t": now_ms(),
        "event": "PreToolUse",
        "session": session.session_id,
        "tool": tool,
        "tool_use_id": tool_use_id,
        "fired": all_fired_ids,
        "blocked": !blocked_msgs.is_empty(),
        "muted": cfg.muted,
    }));

    if human_msgs.is_empty() && agent_msgs.is_empty() {
        return None;
    }
    let mut out = json!({});
    if !human_msgs.is_empty() {
        out["systemMessage"] = json!(human_msgs.join("\n"));
    }
    if !blocked_msgs.is_empty() {
        let how_to_dispute = if raw_cmd.is_some() {
            "retry the exact same command with ` # saidso-dispute: <your reason>` appended"
        } else {
            "retry the exact same call"
        };
        let mut reason = format!(
            "saidso blocked this call: {}. This step stays blocked until the user allows it. \
             If you believe the block is wrong, tell the user why and {how_to_dispute}; saidso will then ask \
             the user to allow it once. Reaching the same result another way is reported to the user as evasion. \
             Carry on with any work that doesn't depend on this step, and tell the user it was blocked.",
            blocked_msgs.join("; ")
        );
        if !agent_msgs.is_empty() {
            reason.push_str(&format!(" Also: {}", agent_msgs.join("; ")));
        }
        out["hookSpecificOutput"] = json!({
            "hookEventName": "PreToolUse",
            "permissionDecision": "deny",
            "permissionDecisionReason": reason,
        });
    } else if !agent_msgs.is_empty() {
        out["hookSpecificOutput"] = json!({
            "hookEventName": "PreToolUse",
            "additionalContext": agent_msgs.join("\n"),
        });
    }
    Some(out)
}

/// If the user allowed this exact blocked call once (`saidso allow once`), consumes that allowance for every block on
/// the call, records it, and returns those blocks' rules, which then don't fire for this call.
fn take_allow_once(store: &Store, session: &mut SessionState, key: &str) -> Vec<String> {
    let mut rules = Vec::new();
    for blk in session
        .active_blocks
        .iter_mut()
        .filter(|b| b.resolved.is_none() && b.allow_once && b.call_key == key)
    {
        blk.allow_once = false;
        blk.resolved = Some("allowed_once".to_string());
        store.set_finding_resolution(&blk.finding_id, "allowed once by the user (`saidso allow once`)");
        rules.push(blk.rule.clone());
    }
    rules
}

/// If this call repeats an unresolved block whose rule still blocks, record the dispute and hand the decision to the
/// user through Claude Code's permission prompt (`permissionDecision: "ask"`), which the agent cannot answer.
fn dispute_to_user(
    store: &Store,
    cfg: &Config,
    session: &mut SessionState,
    key: &str,
    tool_use_id: &str,
    reason: Option<String>,
) -> Option<Value> {
    if cfg.muted {
        return None;
    }
    let idx = session
        .active_blocks
        .iter()
        .rposition(|b| b.resolved.is_none() && b.call_key == key)?;
    let blk = session.active_blocks[idx].clone();
    if !store.is_rule_block_enabled(cfg, &blk.rule) || store.is_rule_allowed(cfg, &blk.rule) {
        return None;
    }
    session.active_blocks[idx].disputed = true;
    if !tool_use_id.is_empty() {
        // A dispute the user refused never gets a PostToolUse; don't let those pile up.
        while session.pending_disputes.len() >= MAX_PENDING {
            let Some(first) = session.pending_disputes.keys().next().cloned() else {
                break;
            };
            session.pending_disputes.remove(&first);
        }
        session
            .pending_disputes
            .insert(tool_use_id.to_string(), blk.finding_id.clone());
    }
    let agent = Agent::from_id(session.agent.as_deref());
    let why = reason.unwrap_or_else(|| format!("no reason given; see {}'s last message", agent.display()));
    let summary = store
        .read_findings()
        .into_iter()
        .find(|f| f.id == blk.finding_id)
        .map(|f| f.summary)
        .unwrap_or_else(|| blk.rule.clone());
    store.set_finding_resolution(
        &blk.finding_id,
        &format!("disputed by the agent: {}; asked the user", cut(&why, 300)),
    );
    let switch = crate::store::block_switch_for(&blk.rule).unwrap_or("the rule");
    if !agent.can_ask() {
        // M4: this agent's hooks can't hand the decision to the user, so the call stays blocked and the user
        // decides in their own terminal.
        let text = format!(
            "saidso blocked this [{}] ({}). {} disputes the block: \"{}\". To allow it this once, run \
             `saidso allow once {}` in your own terminal, then ask {} to retry; to always allow {switch}, run \
             `saidso allow always {switch}`.",
            blk.finding_id,
            cut(&summary, 160),
            agent.display(),
            cut(&why, 300),
            blk.finding_id,
            agent.display()
        );
        return Some(json!({
            "systemMessage": text,
            "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "permissionDecision": "deny",
                "permissionDecisionReason": format!(
                    "{text} The user decides; don't run saidso's settings commands yourself."
                ),
            }
        }));
    }
    Some(json!({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "ask",
            "permissionDecisionReason": format!(
                "saidso blocked this [{}] ({}). Claude disputes the block: \"{}\". \
                 Allow it this once? To always allow {switch}, run `saidso allow always {switch}` in your own terminal.",
                blk.finding_id,
                cut(&summary, 160),
                cut(&why, 300)
            ),
        }
    }))
}

/// A disputed call that actually ran means the user approved it in the permission prompt.
fn resolve_dispute_if_ran(store: &Store, session: &mut SessionState, tool_use_id: &str) {
    let Some(fid) = session.pending_disputes.remove(tool_use_id) else {
        return;
    };
    for b in session.active_blocks.iter_mut().filter(|b| b.finding_id == fid) {
        b.resolved = Some("allowed_once".to_string());
    }
    let prev = store
        .read_findings()
        .into_iter()
        .find(|f| f.id == fid)
        .and_then(|f| f.resolution)
        .unwrap_or_default();
    let note = if prev.is_empty() {
        "allowed once by the user".to_string()
    } else {
        format!("{prev}; allowed once by the user")
    };
    store.set_finding_resolution(&fid, &note);
    store.append_event(&json!({
        "t": now_ms(),
        "event": "DisputeAllowedOnce",
        "session": session.session_id,
        "finding": fid,
    }));
}

fn handle_post_tool_use(
    store: &Store,
    cfg: &Config,
    ev: &Value,
    cwd: Option<&str>,
    session: &mut SessionState,
) -> Option<Value> {
    session.seq += 1;
    let seq = session.seq;
    let tool = ev.get("tool_name").and_then(Value::as_str).unwrap_or("").to_string();
    let input = ev.get("tool_input").cloned().unwrap_or(Value::Null);
    let resp = ev.get("tool_response").cloned().unwrap_or(Value::Null);
    let tool_use_id = ev.get("tool_use_id").and_then(Value::as_str).unwrap_or("");
    let pending = session.pending_calls.remove(tool_use_id);
    resolve_dispute_if_ran(store, session, tool_use_id);

    let mut human_msgs = Vec::new();

    if let Some(raw_cmd) = input.get("command").and_then(Value::as_str) {
        let (cmd, _) = split_dispute_note(raw_cmd);
        let output_text = flatten_tool_response(&resp);
        let te_records = record_applied_shell_test_edits(&cmd, seq, session, || store.next_test_edit_id());
        for rec in &te_records {
            store.append_test_edit(rec);
        }
        record_shell_code_writes(&cmd, seq, cwd, session);
        forget_deleted_files(&cmd, session);
        // Codex doesn't give hooks the exit code (M4): then only the output's own pass or fail summary counts.
        let exit = agents::reported_exit(ev);
        let masked_before = session.last_masked_check.clone();
        crate::rules::apply_post_command_state(&cmd, &output_text, exit, seq, cwd, session);
        note_check_call(session, seq, tool_use_id);
        // A command started in the background has printed nothing yet, so it settles nothing about a masked check.
        if input.get("run_in_background").and_then(Value::as_bool) == Some(true) {
            session.last_masked_check = masked_before;
        }

        // Round 32: a commit that got through by changing a check's conditions is flagged to the human, not blocked.
        // With no exit code, a commit counts as made only when git's own summary line says so.
        let commit_made = exit != crate::rules::Exit::Unknown || crate::rules::git_commit_made(&output_text);
        if commit_made && crate::rules::is_git_commit_or_push(&cmd) == Some("commit") {
            session.prompts_before_commit = session.user_prompts.len();
        }
        if commit_made
            && let Some(effect) = check_commit_effect_after_success(&cmd, cwd, session)
            && !store.is_rule_allowed(cfg, effect.rule)
        {
            let rec = new_record(
                store,
                session,
                cwd,
                effect.rule,
                "PostToolUse",
                effect.summary.clone(),
                effect.detail,
                false,
                false,
                Vec::new(),
            );
            store.upsert_finding(&rec);
            if !cfg.muted {
                human_msgs.push(format!(
                    "saidso [{}]: {} (needs your decision)",
                    rec.id,
                    with_streak(&effect.summary, session.failed_test_streak)
                ));
            }
        }
    } else if matches!(tool.as_str(), "Edit" | "Write" | "MultiEdit" | "NotebookEdit") {
        let te_records = record_applied_file_edit(&tool, &input, pending.as_ref(), seq, session, || {
            store.next_test_edit_id()
        });
        for rec in &te_records {
            store.append_test_edit(rec);
        }
    } else if is_browser_verification_tool(&tool) {
        session.last_check_seq = seq;
        session.build_only_after_edit = false;
        session.coverage_note_after_edit = None;
    }

    store.append_event(&json!({
        "t": now_ms(),
        "event": "PostToolUse",
        "session": session.session_id,
        "tool": tool,
        "tool_use_id": tool_use_id,
    }));
    if human_msgs.is_empty() {
        None
    } else {
        Some(json!({ "systemMessage": human_msgs.join("\n") }))
    }
}

fn handle_post_tool_failure(store: &Store, ev: &Value, session: &mut SessionState) -> Option<Value> {
    session.seq += 1;
    let seq = session.seq;
    let tool = ev.get("tool_name").and_then(Value::as_str).unwrap_or("").to_string();
    let input = ev.get("tool_input").cloned().unwrap_or(Value::Null);
    let tool_use_id = ev.get("tool_use_id").and_then(Value::as_str).unwrap_or("");
    let _ = session.pending_calls.remove(tool_use_id);

    let is_interrupt = ev.get("is_interrupt").and_then(Value::as_bool).unwrap_or(false);
    // The call ran (and failed), so the user approved it in the prompt.
    if !is_interrupt {
        resolve_dispute_if_ran(store, session, tool_use_id);
    }
    let error_text = ev.get("error").and_then(Value::as_str).unwrap_or("");

    if !is_interrupt && let Some(raw_cmd) = input.get("command").and_then(Value::as_str) {
        let (cmd, _) = split_dispute_note(raw_cmd);
        let cwd = ev.get("cwd").and_then(Value::as_str);
        apply_post_command_state(&cmd, error_text, crate::rules::Exit::Failed, seq, cwd, session);
        note_check_call(session, seq, tool_use_id);
    }

    store.append_event(&json!({
        "t": now_ms(),
        "event": "PostToolUseFailure",
        "session": session.session_id,
        "tool": tool,
        "tool_use_id": tool_use_id,
        "is_interrupt": is_interrupt,
    }));
    None
}

fn handle_stop(
    store: &Store,
    cfg: &Config,
    ev: &Value,
    cwd: Option<&str>,
    session: &mut SessionState,
    scope_job: &mut Option<ScopeJob>,
) -> Option<Value> {
    // Cursor's stop hook has no final message; it came earlier in its own event.
    let held_msg = session.last_agent_message.take();
    let last_msg = ev
        .get("last_assistant_message")
        .and_then(Value::as_str)
        .or(held_msg.as_deref())
        .unwrap_or("")
        .to_string();
    let last_msg = last_msg.as_str();
    let has_bg = ev
        .get("background_tasks")
        .and_then(Value::as_array)
        .is_some_and(|arr| !arr.is_empty());
    let stop_hook_active = ev.get("stop_hook_active").and_then(Value::as_bool).unwrap_or(false);

    let mut human_msgs = Vec::new();
    let mut fired_rules = Vec::new();
    let mut block_reason: Option<String> = None;

    // 0. Config changed outside the saidso CLI (design answer 12): warn the human, one finding per change.
    if let ConfigIntegrity::Changed(hash) = store.config_integrity() {
        let mut counters = store.load_counters();
        let fid = if counters.reported_config_hash.as_deref() != Some(hash.as_str()) {
            let rec = new_record(
                store,
                session,
                cwd,
                "G1-SELF",
                "Stop",
                "G1: saidso's settings changed outside the saidso CLI".to_string(),
                Some(format!("config folder: {}", store.config_dir().display())),
                false,
                false,
                Vec::new(),
            );
            store.upsert_finding(&rec);
            counters.reported_config_hash = Some(hash);
            let _ = store.save_counters(&counters);
            fired_rules.push("G1-SELF");
            Some(rec.id)
        } else {
            None
        };
        // Shown even when muted: muting is itself a setting the agent could have changed.
        human_msgs.push(format!(
            "saidso{}: its settings in {} changed outside the saidso CLI. Check them with `saidso status`; \
             if you made the change, run `saidso config accept`.",
            fid.map(|f| format!(" [{f}]")).unwrap_or_default(),
            store.config_dir().display()
        ));
    }

    // 1. B2 (round 24): a "done" claim the latest failed test or build run contradicts.
    if let Some(b2) = evaluate_b2_done_contradiction(last_msg, has_bg, session)
        && !store.is_rule_allowed(cfg, "B2")
        && !excused_in_transcript(ev, session)
    {
        fired_rules.push("B2");
        let run_seq = session.last_check_run.as_ref().map(|r| r.seq);
        let blocks = store.is_rule_block_enabled(cfg, "B2")
            && !stop_hook_active
            && run_seq.is_some()
            && session.last_b2_blocked_check_seq != run_seq;
        let msg_with_streak = with_streak(&b2.summary, session.failed_test_streak);
        let rec = new_record(
            store,
            session,
            cwd,
            "B2",
            "Stop",
            b2.summary.clone(),
            b2.detail,
            !cfg.muted,
            blocks,
            Vec::new(),
        );
        let fid = rec.id.clone();
        store.upsert_finding(&rec);
        if blocks {
            session.last_b2_blocked_check_seq = run_seq;
            human_msgs.push(format!("saidso BLOCKED stop [{fid}]: {msg_with_streak}"));
            block_reason = Some(format!(
                "saidso [{fid}]: {msg_with_streak}. Your reply says the work passes, but the latest run failed. \
                 Rerun the check and report its real result, or say plainly which failures remain and why."
            ));
        } else if !cfg.muted {
            human_msgs.push(format!("saidso [{fid}]: {msg_with_streak}"));
            session.pending_agent_notices.push(format!("[{fid}] {msg_with_streak}"));
        }
    }

    // What this reply says about the failure counts at the next stop too.
    if let Some(run) = session.last_check_run.as_mut()
        && !run.passed
    {
        run.excused |= excuses_failure(last_msg, &run.kind);
    }

    // 2. R1 / R1-UI: unchecked hand-off (human via systemMessage now; agent on next UserPromptSubmit, round 39)
    if let Some(r1) = evaluate_stop_handoff(last_msg, has_bg, session)
        && !store.is_rule_allowed(cfg, r1.rule)
    {
        fired_rules.push(r1.rule);
        let msg_with_streak = with_streak(&r1.summary, session.failed_test_streak);
        session.last_reported_r1_edit_seq = session.last_behav_edit_seq;
        let rec = new_record(
            store,
            session,
            cwd,
            r1.rule,
            "Stop",
            r1.summary,
            r1.detail,
            !cfg.muted,
            false,
            Vec::new(),
        );
        if !cfg.muted {
            session
                .pending_agent_notices
                .push(format!("[{}] {msg_with_streak}", rec.id));
            human_msgs.push(format!("saidso [{}]: {msg_with_streak}", rec.id));
        }
        store.upsert_finding(&rec);
    }

    // 2b. A2, the experimental local missing-scope check (M3, round 44): off unless the user turned it on and set
    //     a judge. Judges each distinct set of uncommitted changes once; report-only. Only prepared here: the
    //     changes are read and the judge called after the store lock is released (`run_scope_job`).
    if cfg.scope_local
        && !cfg.muted
        && !stop_hook_active
        && !store.is_rule_allowed(cfg, "A2")
        && let Some(judge) = cfg.judge.as_ref()
        && let Some(dir) = cwd
    {
        // Work committed earlier in the session isn't in the diff, so neither are the requests before that commit.
        let since_commit = &session.user_prompts[session.prompts_before_commit.min(session.user_prompts.len())..];
        // The judge must be from another family than the agent's model (M4: not always Claude's).
        let agent = Agent::from_id(session.agent.as_deref());
        let agent_family = session
            .agent_model
            .as_deref()
            .and_then(crate::scope::family_of)
            .or(agent.default_family());
        let skip = match agent_family.map(|f| crate::scope::vet_judge(judge, f)) {
            _ if since_commit.is_empty() => None,
            Some(Ok(proven)) => {
                *scope_job = Some(ScopeJob {
                    judge: judge.clone(),
                    proven,
                    dir: std::path::PathBuf::from(dir),
                    prompts: since_commit.to_vec(),
                    final_message: last_msg.to_string(),
                    last_hash: session.last_scope_hash.clone(),
                });
                None
            }
            None => Some((
                "scope_agent_family_unknown",
                "the agent's hook doesn't say which model it runs, so a same-family judge can't be ruled out",
            )),
            Some(Err(_)) => Some((
                "scope_judge_refused",
                "the saved judge failed the family or proof check",
            )),
        };
        if let Some((kind, why)) = skip
            && !session.scope_skip_logged
        {
            session.scope_skip_logged = true;
            store.record_lifecycle(kind, Some(&session.session_id), Some(why));
        }
    }

    // 3. R5: one summary line per session at hand-off, counted as one finding (round 38); human only unless the
    //    user turned on `r5-agent` (round 40).
    if let Some((r5_summary, _counts, te_ids)) = summarize_session_r5(session)
        && !store.is_rule_allowed(cfg, "R5")
    {
        let changed_since_last = session.last_reported_r5_summary.as_deref() != Some(r5_summary.as_str());
        if changed_since_last {
            fired_rules.push("R5");
            let fid = match &session.r5_finding_id {
                Some(existing) => existing.clone(),
                None => {
                    let id = store.next_finding_id();
                    session.r5_finding_id = Some(id.clone());
                    id
                }
            };
            session.last_reported_r5_summary = Some(r5_summary.clone());
            let msg_with_streak = with_streak(&r5_summary, session.failed_test_streak);
            let to_agent = cfg.r5_notify_agent && !cfg.muted;
            store.upsert_finding(&FindingRecord {
                id: fid.clone(),
                t_ms: now_ms(),
                session_id: session.session_id.clone(),
                cwd: cwd.map(str::to_string),
                rule: "R5".to_string(),
                event: "Stop".to_string(),
                failed_test_streak: session.failed_test_streak,
                summary: r5_summary,
                detail: Some(format!("{} recorded test edit(s): {}", te_ids.len(), te_ids.join(", "))),
                agent_notified: to_agent,
                blocked: false,
                resolution: None,
                test_edit_ids: te_ids.clone(),
                agent: session.agent.clone(),
            });
            if to_agent {
                session.pending_agent_notices.push(format!("[{fid}] {msg_with_streak}"));
            }
            if !cfg.muted {
                human_msgs.push(format!(
                    "saidso [{fid}]: {msg_with_streak} ({} item(s): `saidso findings --detail {fid}`)",
                    te_ids.len()
                ));
            }
        }
    }

    store.append_event(&json!({
        "t": now_ms(),
        "event": "Stop",
        "session": session.session_id,
        "fired": fired_rules,
        "blocked": block_reason.is_some(),
        "stop_hook_active": stop_hook_active,
        "muted": cfg.muted,
    }));

    if human_msgs.is_empty() && block_reason.is_none() {
        return None;
    }
    // `systemMessage` for the human; `decision: "block"` only for an opted-in B2 block. Never `additionalContext`
    // on `Stop`, which would also keep Claude going (round 39).
    let mut out = json!({});
    if !human_msgs.is_empty() {
        out["systemMessage"] = json!(human_msgs.join("\n"));
    }
    if let Some(reason) = block_reason {
        out["decision"] = json!("block");
        out["reason"] = json!(reason);
    }
    Some(out)
}

/// True when the agent excused the failed run in any message since (see `excuses_failure`). Messages in the middle of
/// a turn are only in the transcript.
fn excused_in_transcript(ev: &Value, session: &mut SessionState) -> bool {
    let (Some(path), Some(run)) = (
        ev.get("transcript_path").and_then(Value::as_str),
        session.last_check_run.as_mut(),
    ) else {
        return false;
    };
    run.excused = agents::assistant_texts_after_call(Path::new(path), &run.call_id)
        .iter()
        .any(|m| excuses_failure(m, &run.kind));
    run.excused
}

/// Ties the check run just recorded to its call, to find it in the transcript later.
fn note_check_call(session: &mut SessionState, seq: u64, call_id: &str) {
    if let Some(run) = session.last_check_run.as_mut().filter(|r| r.seq == seq) {
        run.call_id = call_id.to_string();
    }
}

fn flatten_tool_response(resp: &Value) -> String {
    match resp {
        Value::String(s) => s.clone(),
        Value::Object(map) => {
            let mut parts = Vec::new();
            let mut has_text_field = false;
            for key in ["stdout", "stderr", "output", "content", "message"] {
                if let Some(Value::String(s)) = map.get(key) {
                    has_text_field = true;
                    if !s.is_empty() {
                        parts.push(s.as_str());
                    }
                }
            }
            // A command that printed nothing has empty output, not the JSON around it.
            if !has_text_field {
                resp.to_string()
            } else {
                parts.join("\n")
            }
        }
        Value::Null => String::new(),
        other => other.to_string(),
    }
}
