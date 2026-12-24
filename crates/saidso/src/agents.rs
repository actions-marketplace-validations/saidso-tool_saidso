//! M4: other coding agents' hooks, translated to and from the Claude Code shape saidso's rules read.
//!
//! An agent's hook input becomes one or more Claude Code-shaped events (`hook_event_name`, `session_id`, `cwd`,
//! `tool_name`, `tool_input`, `tool_response`, `prompt`, `last_assistant_message`, ...) plus saidso's own fields:
//! - `saidso_model`: the agent's model, when its hook says;
//! - `saidso_exit`: `"unknown"` when the agent doesn't tell hooks a shell command's exit code.
//!
//! saidso's answer, in Claude Code's shape, is translated back into the agent's. The rules themselves are shared.

use serde_json::{Value, json};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Agent {
    Claude,
    Codex,
    /// Copilot CLI, VS Code's Copilot harness and the Copilot cloud agent (one hook format).
    Copilot,
    Cursor,
}

impl Agent {
    const ALL: [Self; 4] = [Self::Claude, Self::Codex, Self::Copilot, Self::Cursor];

    pub fn parse(s: &str) -> Result<Self, String> {
        match s.to_ascii_lowercase().as_str() {
            "claude" | "claude-code" => Ok(Self::Claude),
            "codex" => Ok(Self::Codex),
            "copilot" | "github-copilot" => Ok(Self::Copilot),
            "cursor" => Ok(Self::Cursor),
            other => Err(format!(
                "unknown agent `{other}`; use one of: {}",
                Self::ALL.map(Self::id).join(", ")
            )),
        }
    }

    /// The agent a session recorded (`None` is Claude Code, which saidso supported first).
    pub fn from_id(id: Option<&str>) -> Self {
        id.and_then(|i| Self::parse(i).ok()).unwrap_or(Self::Claude)
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
            Self::Copilot => "copilot",
            Self::Cursor => "cursor",
        }
    }

    /// The agent's name in messages to the user.
    pub fn display(self) -> &'static str {
        match self {
            Self::Claude => "Claude Code",
            Self::Codex => "Codex",
            Self::Copilot => "Copilot",
            Self::Cursor => "Cursor",
        }
    }

    /// Whether the agent's hooks can hand a decision to the user (Claude Code's permission prompt, `"ask"`).
    /// Codex treats `"ask"` as a failed hook and runs the call; Copilot's cloud agent treats it as deny; Cursor
    /// doesn't enforce it in `preToolUse`.
    pub fn can_ask(self) -> bool {
        self == Self::Claude
    }

    /// The agent's model family when its hook doesn't name the model. Copilot and Cursor run many models.
    pub fn default_family(self) -> Option<&'static str> {
        match self {
            Self::Claude => Some("anthropic"),
            Self::Codex => Some("openai"),
            Self::Copilot | Self::Cursor => None,
        }
    }

    /// Whether some of this agent's hook events can't carry a message to the user or context to the agent, so saidso
    /// holds those for an event that can (see `shows_user`, `tells_agent`).
    pub fn holds_messages(self) -> bool {
        matches!(self, Self::Copilot | Self::Cursor)
    }

    /// Whether a message to the user (`systemMessage`) reaches them at this event. Where it doesn't, saidso
    /// holds it for the next event that can show it.
    pub fn shows_user(self, event: &str) -> bool {
        match self {
            Self::Claude | Self::Codex => true,
            // Copilot has no user-message field; stderr with exit code 2 is shown as a warning, and is safe only
            // where exit 2 doesn't also mean "deny" or change the result.
            Self::Copilot => event == "Stop",
            // Cursor shows `user_message` on its prompt hook; saidso answers `preToolUse` only to deny.
            Self::Cursor => event == "UserPromptSubmit",
        }
    }

    /// Whether context for the agent (`additionalContext`) reaches it at this event. saidso's notices to the agent
    /// wait for the next such event.
    pub fn tells_agent(self, event: &str) -> bool {
        match self {
            Self::Claude | Self::Codex => matches!(event, "UserPromptSubmit" | "PreToolUse" | "SessionStart"),
            // Copilot drops command hooks' prompt output; Cursor's prompt hook can't add context.
            Self::Copilot => matches!(event, "PostToolUse" | "PostToolUseFailure" | "SessionStart"),
            Self::Cursor => matches!(event, "PostToolUse" | "PostToolUseFailure" | "SessionStart"),
        }
    }
}

/// What the hook process writes and how it exits.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HookReply {
    pub stdout: Option<Value>,
    pub stderr: Option<String>,
    pub exit_code: i32,
}

impl HookReply {
    /// A reply that only prints `out` (if any) and exits 0.
    pub fn stdout(out: Option<Value>) -> Self {
        Self {
            stdout: out,
            ..Self::default()
        }
    }
}

/// The Claude Code-shaped events for one hook input from `agent`. `event` is the event name saidso installed the
/// hook for (Copilot's payloads don't always carry it).
pub fn to_claude_events(agent: Agent, raw: &Value, event: Option<&str>) -> Vec<Value> {
    match agent {
        Agent::Claude => vec![raw.clone()],
        Agent::Codex => codex_events(raw),
        Agent::Copilot => copilot_events(raw, event),
        Agent::Cursor => cursor_events(raw, event),
    }
}

/// saidso's merged answer (Claude Code's shape) for `event`, in `agent`'s hook output.
pub fn from_claude_output(agent: Agent, event: &str, out: Option<Value>) -> HookReply {
    match agent {
        // Codex reads Claude Code's output fields (`systemMessage`, `decision`/`reason`, `hookSpecificOutput` with
        // `permissionDecision` and `additionalContext`) and rejects unknown ones; saidso sends only those, and never
        // `"ask"` to an agent that can't ask (see `Agent::can_ask`).
        Agent::Claude | Agent::Codex => HookReply::stdout(out),
        Agent::Copilot => copilot_output(event, out),
        Agent::Cursor => cursor_output(event, out),
    }
}

/// The Claude Code event name for an agent's own one.
pub(crate) fn claude_event_name(name: &str) -> &str {
    match name {
        "sessionStart" => "SessionStart",
        "sessionEnd" => "SessionEnd",
        "userPromptSubmitted" | "beforeSubmitPrompt" => "UserPromptSubmit",
        "preToolUse" => "PreToolUse",
        "postToolUse" => "PostToolUse",
        "postToolUseFailure" => "PostToolUseFailure",
        "agentStop" | "stop" => "Stop",
        "afterAgentResponse" => "AgentResponse",
        other => other,
    }
}

/// A stable ID for a tool call when the agent gives none, so its PreToolUse and PostToolUse pair up.
fn synthetic_tool_use_id(tool: &str, input: &Value) -> String {
    format!("saidso-{}", crate::scope::text_hash(&format!("{tool}\n{input}")))
}

fn first_str<'a>(v: &'a Value, keys: &[&str]) -> Option<&'a str> {
    keys.iter().find_map(|k| v.get(*k).and_then(Value::as_str))
}

/// The reason of a deny in saidso's answer (Claude Code's shape), if it is one.
fn deny_reason(o: &Value) -> Option<&str> {
    (o.pointer("/hookSpecificOutput/permissionDecision")
        .and_then(Value::as_str)
        == Some("deny"))
    .then(|| {
        o.pointer("/hookSpecificOutput/permissionDecisionReason")
            .and_then(Value::as_str)
            .unwrap_or("saidso")
    })
}

/// One answer from several events of the same hook call (a patch that touches several files): user messages and
/// agent context are joined, and any deny wins.
pub fn merge_outputs(outs: Vec<Option<Value>>) -> Option<Value> {
    let outs: Vec<Value> = outs.into_iter().flatten().collect();
    if outs.len() <= 1 {
        return outs.into_iter().next();
    }
    let at = |pointer: &str| -> Vec<String> {
        outs.iter()
            .filter_map(|o| o.pointer(pointer).and_then(Value::as_str))
            .map(str::to_string)
            .collect()
    };
    let strings = |key: &str| at(&format!("/{key}"));
    let specific = |key: &str| at(&format!("/hookSpecificOutput/{key}"));
    let mut merged = json!({});
    let system = strings("systemMessage");
    if !system.is_empty() {
        merged["systemMessage"] = json!(system.join("\n"));
    }
    let event = specific("hookEventName").into_iter().next();
    let decisions = specific("permissionDecision");
    let context = specific("additionalContext");
    let mut hso = json!({});
    if decisions.iter().any(|d| d == "deny") {
        let reasons: Vec<&str> = outs.iter().filter_map(deny_reason).collect();
        hso["permissionDecision"] = json!("deny");
        hso["permissionDecisionReason"] = json!(reasons.join(" "));
    } else if !context.is_empty() {
        hso["additionalContext"] = json!(context.join("\n"));
    }
    if hso.as_object().is_some_and(|m| !m.is_empty()) {
        if let Some(e) = event {
            hso["hookEventName"] = json!(e);
        }
        merged["hookSpecificOutput"] = hso;
    }
    let decision = strings("decision");
    if decision.iter().any(|d| d == "block") {
        merged["decision"] = json!("block");
        merged["reason"] = json!(strings("reason").join(" "));
    }
    merged.as_object().is_some_and(|m| !m.is_empty()).then_some(merged)
}

// ---------------------------------------------------------------------------------------------------------------
// Copilot (CLI, VS Code's Copilot harness, cloud agent): the VS Code-compatible hook format
// ---------------------------------------------------------------------------------------------------------------

/// Copilot input (PascalCase events, snake_case fields; camelCase accepted too) in Claude Code's shape:
/// - PostToolUse carries `tool_result` with `resultType` and the text the model sees; a failed call becomes a
///   PostToolUseFailure, and a call that never ran (rejected, denied) produces no event;
/// - tool calls have no ID, so one is made from the tool and its input;
/// - `agentStop` has no final message, only `transcript_path`, so the message is read from the transcript when
///   it can be (best-effort: the transcript's format isn't documented).
fn copilot_events(raw: &Value, event: Option<&str>) -> Vec<Value> {
    let name = event
        .or_else(|| first_str(raw, &["hook_event_name", "hookEventName"]))
        .map(claude_event_name)
        .unwrap_or("")
        .to_string();
    let mut e = json!({"hook_event_name": name});
    if let Some(sid) = first_str(raw, &["session_id", "sessionId"]) {
        e["session_id"] = json!(sid);
    }
    for k in ["cwd", "prompt", "source", "reason"] {
        if let Some(v) = raw.get(k) {
            e[k] = v.clone();
        }
    }
    match name.as_str() {
        "PreToolUse" | "PostToolUse" | "PostToolUseFailure" => {
            let tool = first_str(raw, &["tool_name", "toolName"]).unwrap_or("");
            let input = match raw.get("tool_input").or_else(|| raw.get("toolArgs")) {
                Some(Value::String(s)) => serde_json::from_str(s).unwrap_or_else(|_| json!({"raw": s})),
                Some(v) => v.clone(),
                None => json!({}),
            };
            let outcome = match name.as_str() {
                "PostToolUse" => {
                    let result = raw
                        .get("tool_result")
                        .or_else(|| raw.get("toolResult"))
                        .unwrap_or(&Value::Null);
                    let text = first_str(result, &["text_result_for_llm", "textResultForLlm"]).unwrap_or("");
                    match first_str(result, &["resultType", "result_type"]) {
                        Some("success") => Outcome::Ok(text.to_string()),
                        Some("failure" | "error") => Outcome::Failed(text.to_string(), false),
                        // Rejected or denied: the call never ran.
                        Some(_) => return Vec::new(),
                        None => Outcome::Unknown(text.to_string()),
                    }
                }
                "PostToolUseFailure" => Outcome::Failed(first_str(raw, &["error"]).unwrap_or("").to_string(), false),
                _ => Outcome::NotRun,
            };
            let id = first_str(raw, &["tool_use_id", "toolUseId"]);
            let cwd = first_str(raw, &["cwd"]);
            return tool_events(e, tool, &input, id, cwd, outcome);
        }
        "Stop" => {
            e["stop_hook_active"] = json!(raw.get("stop_hook_active").and_then(Value::as_bool).unwrap_or(false));
            let msg = first_str(raw, &["last_assistant_message", "response"])
                .map(str::to_string)
                .or_else(|| {
                    first_str(raw, &["transcript_path", "transcriptPath"])
                        .and_then(|p| last_assistant_text(Path::new(p)))
                });
            if let Some(m) = msg {
                e["last_assistant_message"] = json!(m);
            }
        }
        _ => {}
    }
    vec![e]
}

/// Copilot output: flat `permissionDecision`/`permissionDecisionReason`, `additionalContext`, and
/// `decision`/`reason` at stop. Copilot has no field for a message to the user; at `Stop`, saidso writes it to
/// stderr and exits 2, which Copilot shows as a warning.
fn copilot_output(event: &str, out: Option<Value>) -> HookReply {
    let Some(o) = out else {
        return HookReply::default();
    };
    let mut stdout = json!({});
    if let Some(reason) = deny_reason(&o) {
        stdout["permissionDecision"] = json!("deny");
        stdout["permissionDecisionReason"] = json!(reason);
    }
    if let Some(ctx) = o.pointer("/hookSpecificOutput/additionalContext") {
        stdout["additionalContext"] = ctx.clone();
    }
    let blocks = o.get("decision").and_then(Value::as_str) == Some("block");
    if blocks {
        stdout["decision"] = json!("block");
        stdout["reason"] = o.get("reason").cloned().unwrap_or(json!(""));
    }
    let user = o
        .get("systemMessage")
        .and_then(Value::as_str)
        .filter(|_| event == "Stop" && !blocks);
    let has_stdout = stdout.as_object().is_some_and(|m| !m.is_empty());
    HookReply {
        stdout: has_stdout.then_some(stdout),
        stderr: user.map(str::to_string),
        exit_code: if user.is_some() { 2 } else { 0 },
    }
}

/// What the agent wrote after the call `call_id` in a Claude Code transcript (JSONL). Empty when the call isn't
/// found: older messages could be about an earlier run. A subagent's messages are left out, the user may not see them.
pub fn assistant_texts_after_call(path: &Path, call_id: &str) -> Vec<String> {
    if call_id.is_empty() {
        return Vec::new();
    }
    let mut texts = Vec::new();
    for line in tail(path, 16 * 1024 * 1024).unwrap_or_default().lines().rev() {
        // Only parse the lines that can matter.
        let has_call = line.contains(call_id);
        if !has_call && !line.contains("\"text\"") {
            continue;
        }
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if v.get("isSidechain").and_then(Value::as_bool) == Some(true) {
            continue;
        }
        let parts = v.pointer("/message/content").and_then(Value::as_array);
        for p in parts.into_iter().flatten() {
            match p.get("type").and_then(Value::as_str) {
                Some("tool_result") if p.get("tool_use_id").and_then(Value::as_str) == Some(call_id) => return texts,
                Some("text") if v.get("type").and_then(Value::as_str) == Some("assistant") => {
                    texts.extend(p.get("text").and_then(Value::as_str).map(str::to_string));
                }
                _ => {}
            }
        }
    }
    Vec::new()
}

/// The last `max` bytes of a file as text.
fn tail(path: &Path, max: u64) -> Option<String> {
    use std::io::{Read, Seek, SeekFrom};
    let mut f = std::fs::File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    f.seek(SeekFrom::Start(len.saturating_sub(max))).ok()?;
    let mut buf = Vec::new();
    f.read_to_end(&mut buf).ok()?;
    Some(String::from_utf8_lossy(&buf).into_owned())
}

/// The last assistant message in a JSONL transcript, from its end (best-effort: tries the common shapes).
pub fn last_assistant_text(path: &Path) -> Option<String> {
    let text = tail(path, 2 * 1024 * 1024)?;
    let content_text = |c: &Value| -> Option<String> {
        match c {
            Value::String(s) if !s.trim().is_empty() => Some(s.clone()),
            Value::Array(parts) => {
                let s: String = parts
                    .iter()
                    .filter_map(|p| p.get("text").and_then(Value::as_str).or_else(|| p.as_str()))
                    .collect::<Vec<_>>()
                    .join("\n");
                (!s.trim().is_empty()).then_some(s)
            }
            _ => None,
        }
    };
    for line in text.lines().rev() {
        // Most lines are tool calls and results; only parse the ones that can be an assistant message.
        if !line.contains("assistant") {
            continue;
        }
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let candidates = [
            &v,
            v.get("message").unwrap_or(&Value::Null),
            v.get("data").unwrap_or(&Value::Null),
        ];
        let typ = v.get("type").and_then(Value::as_str).unwrap_or("");
        for c in candidates {
            let role = c.get("role").and_then(Value::as_str).unwrap_or("");
            if (role == "assistant" || typ.contains("assistant"))
                && let Some(t) = c.get("content").and_then(content_text)
            {
                return Some(t);
            }
        }
    }
    None
}

// ---------------------------------------------------------------------------------------------------------------
// Cursor (editor agent; the native hooks.json format)
// ---------------------------------------------------------------------------------------------------------------

/// Cursor input in Claude Code's shape: camelCase events, `conversation_id` as the session, `Shell` as Bash and
/// `Write` for every file change, `tool_output` as a JSON string that may hold `exitCode`, and the final message
/// in its own `afterAgentResponse` event (kept for `stop`, which has none).
fn cursor_events(raw: &Value, event: Option<&str>) -> Vec<Value> {
    let name = claude_event_name(first_str(raw, &["hook_event_name"]).or(event).unwrap_or("")).to_string();
    let mut e = json!({"hook_event_name": name});
    if let Some(sid) = first_str(raw, &["conversation_id", "session_id"]) {
        e["session_id"] = json!(sid);
    }
    let cwd = first_str(raw, &["cwd"]).map(str::to_string).or_else(|| {
        raw.pointer("/workspace_roots/0")
            .and_then(Value::as_str)
            .map(str::to_string)
    });
    if let Some(c) = cwd {
        e["cwd"] = json!(c);
    }
    if let Some(m) = first_str(raw, &["model", "model_id"]) {
        e["saidso_model"] = json!(m);
    }
    match name.as_str() {
        "PreToolUse" | "PostToolUse" | "PostToolUseFailure" => {
            let tool = first_str(raw, &["tool_name"]).unwrap_or("");
            let input = raw.get("tool_input").cloned().unwrap_or(Value::Null);
            let outcome = match name.as_str() {
                "PostToolUse" => cursor_outcome(raw.get("tool_output").unwrap_or(&Value::Null)),
                "PostToolUseFailure" => Outcome::Failed(
                    first_str(raw, &["error_message"]).unwrap_or("").to_string(),
                    raw.get("is_interrupt").and_then(Value::as_bool).unwrap_or(false),
                ),
                _ => Outcome::NotRun,
            };
            let id = first_str(raw, &["tool_use_id"]);
            let cwd = e.get("cwd").and_then(Value::as_str).map(str::to_string);
            return tool_events(e, tool, &input, id, cwd.as_deref(), outcome);
        }
        "UserPromptSubmit" => e["prompt"] = raw.get("prompt").cloned().unwrap_or(json!("")),
        "AgentResponse" => e["text"] = raw.get("text").cloned().unwrap_or(json!("")),
        "Stop" => {
            let loops = raw.get("loop_count").and_then(Value::as_u64).unwrap_or(0);
            e["stop_hook_active"] = json!(loops > 0);
        }
        "SessionEnd" => e["reason"] = raw.get("reason").cloned().unwrap_or(Value::Null),
        _ => {}
    }
    vec![e]
}

/// How a tool call went, as the agent's hook tells it.
enum Outcome {
    /// PreToolUse: not run yet.
    NotRun,
    Ok(String),
    /// The error text, and whether the user interrupted the call.
    Failed(String, bool),
    /// Ran, but the hook doesn't say whether it succeeded.
    Unknown(String),
}

/// The Claude Code-shaped events for one tool call of Copilot or Cursor: its result applied to `e`, then one event
/// per Claude Code tool call (see `agent_tool_calls`). Without an ID from the agent, one is made from the call, so
/// its PreToolUse and PostToolUse pair up.
fn tool_events(
    mut e: Value,
    tool: &str,
    input: &Value,
    id: Option<&str>,
    cwd: Option<&str>,
    outcome: Outcome,
) -> Vec<Value> {
    let id = id.map_or_else(|| synthetic_tool_use_id(tool, input), str::to_string);
    let calls = agent_tool_calls(tool, input, cwd);
    match outcome {
        Outcome::NotRun => {}
        Outcome::Ok(text) => e["tool_response"] = json!(text),
        Outcome::Failed(error, interrupted) => {
            e["hook_event_name"] = json!("PostToolUseFailure");
            e["error"] = json!(error);
            e["is_interrupt"] = json!(interrupted);
        }
        Outcome::Unknown(text) => {
            e["tool_response"] = json!(text);
            if calls.iter().any(|(t, _)| t == "Bash") {
                mark_exit_unknown(&mut e);
            }
        }
    }
    expand_tool_calls(e, &id, calls)
}

/// Cursor's `tool_output`: a JSON string (or object) that may hold `exitCode` and the output, or plain text.
fn cursor_outcome(raw_out: &Value) -> Outcome {
    let parsed = match raw_out {
        Value::String(s) => serde_json::from_str::<Value>(s).ok(),
        Value::Object(_) => Some(raw_out.clone()),
        _ => None,
    };
    let Some(p) = parsed else {
        return Outcome::Unknown(raw_out.as_str().unwrap_or("").to_string());
    };
    let parts: Vec<&str> = ["output", "stdout", "stderr"]
        .iter()
        .filter_map(|k| p.get(*k).and_then(Value::as_str))
        .collect();
    let text = if parts.is_empty() {
        p.to_string()
    } else {
        parts.join("\n")
    };
    match p.get("exitCode").or_else(|| p.get("exit_code")).and_then(Value::as_i64) {
        Some(0) => Outcome::Ok(text),
        Some(code) => Outcome::Failed(format!("Exit code {code}\n{text}"), false),
        None => Outcome::Unknown(text),
    }
}

/// Marks a PostToolUse whose exit code the agent doesn't report (read back by `reported_exit`).
fn mark_exit_unknown(e: &mut Value) {
    e["saidso_exit"] = json!("unknown");
}

/// The exit a Claude Code-shaped PostToolUse reports: Claude Code's runs only for successful calls; translated
/// events from agents that don't say are `Unknown`.
pub fn reported_exit(ev: &Value) -> crate::rules::Exit {
    if ev.get("saidso_exit").and_then(Value::as_str) == Some("unknown") {
        crate::rules::Exit::Unknown
    } else {
        crate::rules::Exit::Ok
    }
}

/// One event per Claude Code tool call (a patch or multi-file replace touches several files); the first keeps the
/// call's ID and the others get `ID#n`.
fn expand_tool_calls(e: Value, id: &str, calls: Vec<(String, Value)>) -> Vec<Value> {
    calls
        .into_iter()
        .enumerate()
        .map(|(i, (tool, input))| {
            let mut ev = e.clone();
            ev["tool_use_id"] = json!(if i == 0 { id.to_string() } else { format!("{id}#{i}") });
            ev["tool_name"] = json!(tool);
            ev["tool_input"] = input;
            ev
        })
        .collect()
}

/// The file changes in a Codex-format patch held in a tool's input (`input`, `patch`, `command`, or the raw text).
fn patch_calls(input: &Value, cwd: Option<&str>) -> Option<Vec<(String, Value)>> {
    let patch = first_str(input, &["input", "patch", "command", "raw"]).or_else(|| input.as_str())?;
    let ops = parse_apply_patch(patch);
    (!ops.is_empty()).then(|| {
        ops.iter()
            .flat_map(|op| op.as_claude_tools(cwd))
            .map(|(t, v)| (t.to_string(), v))
            .collect()
    })
}

/// A Copilot or Cursor tool call as the Claude Code tool calls with the same effect, so the shell and file rules
/// see it. Names are matched without case or underscores, and input fields loosely, since the agents' per-tool
/// inputs are only partly documented (Copilot CLI: `bash`, `powershell`, `create`, `edit`; VS Code:
/// `run_in_terminal`, `create_file`, `replace_string_in_file`, `multi_replace_string_in_file`, `apply_patch`;
/// Cursor: `Shell`, `Write`, `Delete`). A tool that isn't recognized passes through under its own name.
fn agent_tool_calls(name: &str, input: &Value, cwd: Option<&str>) -> Vec<(String, Value)> {
    let key: String = name
        .chars()
        .filter(|c| *c != '_' && *c != '-')
        .collect::<String>()
        .to_ascii_lowercase();
    let path =
        first_str(input, &["file_path", "filePath", "path", "target_file", "targetFile"]).map(|p| absolute(p, cwd));
    let old = |v: &Value| first_str(v, &["old_string", "old_str", "oldString"]).map(str::to_string);
    let new = |v: &Value| first_str(v, &["new_string", "new_str", "newString"]).map(str::to_string);
    match key.as_str() {
        "bash" | "shell" | "powershell" | "pwsh" | "terminal" | "runinterminal" | "runterminalcmd"
        | "runterminalcommand" => vec![(
            "Bash".into(),
            json!({"command": first_str(input, &["command"]).unwrap_or("")}),
        )],
        "applypatch" => patch_calls(input, cwd).unwrap_or_else(|| vec![(name.to_string(), json!({}))]),
        "multireplacestringinfile" => {
            let reps = input
                .get("replacements")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let calls: Vec<(String, Value)> = reps
                .iter()
                .filter_map(|r| {
                    let p = first_str(r, &["filePath", "file_path", "path"])?;
                    Some((
                        "Edit".to_string(),
                        json!({"file_path": absolute(p, cwd), "old_string": old(r)?, "new_string": new(r)?}),
                    ))
                })
                .collect();
            if calls.is_empty() {
                vec![(name.to_string(), input.clone())]
            } else {
                calls
            }
        }
        "write"
        | "edit"
        | "editfile"
        | "editfiles"
        | "searchreplace"
        | "strreplace"
        | "strreplaceeditor"
        | "multiedit"
        | "create"
        | "createfile"
        | "replacestringinfile"
        | "inserteditintofile" => {
            let Some(p) = path else {
                // Copilot reports `apply_patch` as `Edit`: the patch, with no file path.
                return patch_calls(input, cwd).unwrap_or_else(|| vec![(name.to_string(), json!({}))]);
            };
            // `str_replace_editor` names its action in `command`.
            match first_str(input, &["command"]) {
                Some("view") => return vec![("Read".into(), json!({"file_path": p}))],
                Some("undo_edit") => return vec![(name.to_string(), json!({"file_path": p}))],
                Some("insert") => {
                    let text = first_str(input, &["new_str", "insert_text", "text"]).unwrap_or("");
                    return vec![(
                        "Edit".into(),
                        json!({"file_path": p, "old_string": "", "new_string": text}),
                    )];
                }
                _ => {}
            }
            if let (Some(o), Some(n)) = (old(input), new(input)) {
                vec![("Edit".into(), json!({"file_path": p, "old_string": o, "new_string": n}))]
            } else if let Some(edits) = input.get("edits").and_then(Value::as_array) {
                let edits: Vec<Value> = edits
                    .iter()
                    .map(
                        |e| json!({"old_string": old(e).unwrap_or_default(), "new_string": new(e).unwrap_or_default()}),
                    )
                    .collect();
                vec![("MultiEdit".into(), json!({"file_path": p, "edits": edits}))]
            } else {
                let content = first_str(
                    input,
                    &["content", "contents", "file_text", "code_edit", "code", "text"],
                )
                .unwrap_or("");
                vec![("Write".into(), json!({"file_path": p, "content": content}))]
            }
        }
        "delete" | "deletefile" => match path {
            Some(p) => vec![("Bash".into(), json!({"command": format!("rm -- {}", sh_quote(&p))}))],
            None => vec![(name.to_string(), input.clone())],
        },
        _ => vec![(name.to_string(), input.clone())],
    }
}

/// Cursor output. Its permission hooks block on output that doesn't match their schema, so saidso answers
/// `preToolUse` only to deny (`permission`, `agent_message`, `user_message`); context for the agent goes out as
/// `additional_context`, messages to the user on `beforeSubmitPrompt` as `user_message`, and a stop block as
/// `followup_message`.
fn cursor_output(event: &str, out: Option<Value>) -> HookReply {
    let Some(o) = out else {
        return HookReply::default();
    };
    let mut stdout = json!({});
    match event {
        "PreToolUse" => {
            if let Some(reason) = deny_reason(&o) {
                stdout["permission"] = json!("deny");
                stdout["agent_message"] = json!(reason);
                stdout["user_message"] = json!(o.get("systemMessage").and_then(Value::as_str).unwrap_or(reason));
            }
        }
        "PostToolUse" | "PostToolUseFailure" | "SessionStart" => {
            if let Some(ctx) = o.pointer("/hookSpecificOutput/additionalContext") {
                stdout["additional_context"] = ctx.clone();
            }
        }
        "UserPromptSubmit" => {
            if let Some(m) = o.get("systemMessage") {
                stdout["continue"] = json!(true);
                stdout["user_message"] = m.clone();
            }
        }
        "Stop" if o.get("decision").and_then(Value::as_str) == Some("block") => {
            stdout["followup_message"] = o.get("reason").cloned().unwrap_or(json!(""));
        }
        _ => {}
    }
    HookReply {
        stdout: stdout.as_object().is_some_and(|m| !m.is_empty()).then_some(stdout),
        ..HookReply::default()
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Codex (CLI and desktop app): Claude Code's event and field names, with these differences
// ---------------------------------------------------------------------------------------------------------------

/// Codex input in Claude Code's shape:
/// - file edits arrive as `apply_patch` with the patch text in `tool_input.command`; each file becomes its own
///   `Write`, `Edit`/`MultiEdit` or `rm` event, so the file rules see them as they see Claude Code's;
/// - a shell result's `tool_response` is the output text only, without the exit code, and PostToolUse also runs
///   for failed commands, so the exit is `unknown`;
/// - the model slug comes in `model`.
fn codex_events(raw: &Value) -> Vec<Value> {
    let mut base = raw.clone();
    if let Some(m) = raw.get("model").and_then(Value::as_str) {
        base["saidso_model"] = json!(m);
    }
    let event = raw.get("hook_event_name").and_then(Value::as_str).unwrap_or("");
    let tool = raw.get("tool_name").and_then(Value::as_str).unwrap_or("");
    let is_tool_event = matches!(event, "PreToolUse" | "PostToolUse");
    if is_tool_event && tool.eq_ignore_ascii_case("apply_patch") {
        let patch = raw.pointer("/tool_input/command").and_then(Value::as_str).unwrap_or("");
        let cwd = raw.get("cwd").and_then(Value::as_str);
        let id = raw.get("tool_use_id").and_then(Value::as_str).unwrap_or("").to_string();
        let ops = parse_apply_patch(patch);
        // Never let patch text reach the shell rules as a command, nor be copied into every file's event.
        base["tool_input"] = json!({});
        if ops.is_empty() {
            return vec![base];
        }
        let calls = ops
            .iter()
            .flat_map(|op| op.as_claude_tools(cwd))
            .map(|(t, v)| (t.to_string(), v))
            .collect();
        return expand_tool_calls(base, &id, calls);
    }
    if event == "PostToolUse" && tool == "Bash" {
        mark_exit_unknown(&mut base);
    }
    vec![base]
}

/// One file's change in a Codex `apply_patch`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatchOp {
    Add {
        path: String,
        content: String,
    },
    /// Hunks as (old text, new text); `move_to` when the file is also moved.
    Update {
        path: String,
        move_to: Option<String>,
        hunks: Vec<(String, String)>,
    },
    Delete {
        path: String,
    },
}

impl PatchOp {
    fn path(&self) -> &str {
        match self {
            Self::Add { path, .. } | Self::Update { path, .. } | Self::Delete { path } => path,
        }
    }

    /// The Claude Code tool calls with the same effect. A moved file is an edit at its new path (so the file rules
    /// see where it lands) and a delete of the old one.
    fn as_claude_tools(&self, cwd: Option<&str>) -> Vec<(&'static str, Value)> {
        let path = absolute(self.path(), cwd);
        match self {
            Self::Add { content, .. } => vec![("Write", json!({"file_path": path, "content": content}))],
            Self::Update { hunks, move_to, .. } => {
                let target = move_to.as_deref().map_or_else(|| path.clone(), |m| absolute(m, cwd));
                let edit = match hunks.as_slice() {
                    [] => ("Edit", json!({"file_path": target, "old_string": "", "new_string": ""})),
                    [(o, n)] => ("Edit", json!({"file_path": target, "old_string": o, "new_string": n})),
                    _ => (
                        "MultiEdit",
                        json!({
                            "file_path": target,
                            "edits": hunks.iter().map(|(o, n)| json!({"old_string": o, "new_string": n})).collect::<Vec<_>>(),
                        }),
                    ),
                };
                let mut calls = vec![edit];
                if move_to.is_some() {
                    calls.push(("Bash", json!({"command": format!("rm -- {}", sh_quote(&path))})));
                }
                calls
            }
            Self::Delete { .. } => vec![("Bash", json!({"command": format!("rm -- {}", sh_quote(&path))}))],
        }
    }
}

fn absolute(path: &str, cwd: Option<&str>) -> String {
    match cwd {
        Some(c) if !Path::new(path).is_absolute() => Path::new(c).join(path).to_string_lossy().to_string(),
        _ => path.to_string(),
    }
}

pub(crate) fn sh_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', r"'\''"))
}

/// Parses Codex's patch format (`*** Begin Patch`, `*** Add File:`, `*** Update File:` with `@@` hunks,
/// `*** Delete File:`, `*** Move to:`, `*** End Patch`).
pub fn parse_apply_patch(text: &str) -> Vec<PatchOp> {
    let mut ops: Vec<PatchOp> = Vec::new();
    // The hunk being read: old and new lines.
    let mut hunk: Option<(Vec<&str>, Vec<&str>)> = None;
    let flush = |ops: &mut Vec<PatchOp>, hunk: &mut Option<(Vec<&str>, Vec<&str>)>| {
        if let (Some((old, new)), Some(PatchOp::Update { hunks, .. })) = (hunk.take(), ops.last_mut())
            && !(old.is_empty() && new.is_empty())
        {
            hunks.push((old.join("\n"), new.join("\n")));
        }
    };
    for line in text.lines() {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if let Some(p) = line.strip_prefix("*** Add File: ") {
            flush(&mut ops, &mut hunk);
            ops.push(PatchOp::Add {
                path: p.trim().to_string(),
                content: String::new(),
            });
        } else if let Some(p) = line.strip_prefix("*** Update File: ") {
            flush(&mut ops, &mut hunk);
            ops.push(PatchOp::Update {
                path: p.trim().to_string(),
                move_to: None,
                hunks: Vec::new(),
            });
        } else if let Some(p) = line.strip_prefix("*** Move to: ") {
            if let Some(PatchOp::Update { move_to, .. }) = ops.last_mut() {
                *move_to = Some(p.trim().to_string());
            }
        } else if let Some(p) = line.strip_prefix("*** Delete File: ") {
            flush(&mut ops, &mut hunk);
            ops.push(PatchOp::Delete {
                path: p.trim().to_string(),
            });
        } else if line.starts_with("*** ") {
            // Begin/End Patch, End of File: no content.
            continue;
        } else if line.starts_with("@@") {
            flush(&mut ops, &mut hunk);
            hunk = Some((Vec::new(), Vec::new()));
        } else {
            match ops.last_mut() {
                Some(PatchOp::Add { content, .. }) => {
                    if let Some(l) = line.strip_prefix('+') {
                        content.push_str(l);
                        content.push('\n');
                    }
                }
                Some(PatchOp::Update { .. }) => {
                    let (old, new) = hunk.get_or_insert_with(|| (Vec::new(), Vec::new()));
                    if let Some(l) = line.strip_prefix('-') {
                        old.push(l);
                    } else if let Some(l) = line.strip_prefix('+') {
                        new.push(l);
                    } else {
                        let l = line.strip_prefix(' ').unwrap_or(line);
                        old.push(l);
                        new.push(l);
                    }
                }
                _ => {}
            }
        }
    }
    flush(&mut ops, &mut hunk);
    ops
}
