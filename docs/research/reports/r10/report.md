# r10: P3, where an agent-agnostic watcher can get the evidence (researched in-house, 2026-11-16)

Product research, phase 2. Gemini could not complete this prompt, so it was researched here by 2 parallel workers using the prompt in `README.md` ("Product research", P3) and the brief `checks/p/brief.md`. Failure codes A1–E4 are defined in `failure-catalogue.md`. Every quote was copied from a saved source copy and matched by `tools/check-quotes.mjs`. Summary across r8–r10: `checks/p/check.md`.

- Part HA: Claude Code, Cursor, OpenAI Codex, GitHub Copilot, Windsurf (Devin Desktop), Gemini CLI, Google Jules.
- Part HB: Devin, Aider, Cline, Roo Code, Amp, Factory; MCP, ACP, AGENTS.md, git hooks, file watchers, CI and PR checks, GitHub and GitLab APIs, VS Code API.

---

# r10 part HA: P3 (where an agent-agnostic watcher can get the evidence), seven agents

Worker HA. Scope: Claude Code, Cursor (editor agent and cloud agents, formerly "background agents"), OpenAI Codex (CLI and cloud), GitHub Copilot (agent mode in VS Code and the Copilot cloud agent, formerly "coding agent"), Windsurf (now Devin Desktop), Gemini CLI, Google Jules. Questions 1–7 and 9 of P3, matrix (a) for these agents and their columns of matrix (b). Sources are the vendors' own docs, fetched 2026-11-16 as raw Markdown (`.md` pages, `llms.txt`-listed pages, or the vendor's public GitHub docs repository) or server-rendered HTML. Most doc pages carry no date; I mark those "undated" and treat them as the state on 2026-11-16. Changelog dates are given where the changelog prints them.

Status labels used below: **stable** (documented with no preview or beta label), **preview/beta/experimental** (the vendor's own label), **announcement only** (only in a changelog or blog post).

## Findings

### Claude Code (Anthropic)

1. **Hooks or events (stable).** The hooks reference lists about 30 events: SessionStart, Setup, UserPromptSubmit, UserPromptExpansion, PreToolUse, PermissionRequest, PermissionDenied, PostToolUse, PostToolUseFailure, PostToolBatch, Notification, MessageDisplay, SubagentStart, SubagentStop, TaskCreated, TaskCompleted, Stop, StopFailure, TeammateIdle, InstructionsLoaded, ConfigChange, CwdChanged, DirectoryAdded, FileChanged, WorktreeCreate/Remove, PreCompact/PostCompact, Pre/PostModelSwitch, Elicitation/ElicitationResult, SessionEnd. The same events fire in the terminal, IDE extensions, Desktop and cloud sessions: "Claude Code fires the same hook events wherever it runs: sessions in the terminal, IDE extensions … cloud sessions" [Q-HA-1]. Data carried: every event gets `session_id`, `transcript_path`, `cwd`, `permission_mode`; the transcript path "may lag the in-memory conversation" [Q-HA-2]. Tool events carry the tool input and, after the call, `tool_response`; for the plan tool the approved plan itself: "`tool_response` is an object with `plan` and `filePath` fields holding the approved plan" [Q-HA-3]. Stop carries the final text: "The `last_assistant_message` field contains the text content of Claude's final response" [Q-HA-4]. The task (to-do) list has its own events: TaskCompleted "fires … when any agent explicitly marks a task as completed through the TaskUpdate tool … Use this to enforce completion criteria like passing tests or lint checks before a task can close" [Q-HA-5]. Hook types: command, HTTP endpoint, MCP tool, single-turn LLM prompt, or subagent.
2. **Block, continue, message the agent.** PreToolUse can block a tool call [Q-HA-6]; Stop can refuse to stop: "Prevents Claude from stopping, continues the conversation" [Q-HA-7]; TaskCompleted can refuse to mark a task done (same table). Messages reach the agent: "Plain stdout and the `additionalContext` value are each injected as a system reminder that starts with the hook's name; Claude reads both" [Q-HA-8]. Hooks are synchronous unless marked `async`; default timeouts: "Defaults: 600 for `command`, `http`, and `mcp_tool`; 30 for `prompt`; 60 for `agent`" [Q-HA-9]. A timed-out hook is cancelled and fails open unless the hook sets `onFailure: "block"` (added 8 Oct 2026 [Q-HA-10]).
3. **Instruction files.** CLAUDE.md and `.claude/rules/*.md`; it also reads AGENTS.md: "Claude Code can read … as your project instructions, so a repository already set up for other coding agents works without adding a `CLAUDE.md`, an import, or a setting" [Q-HA-11]. Note: if a CLAUDE.md exists, AGENTS.md is not read unless imported (same page, table).
4. **MCP.** Supports resources, prompts as commands, elicitation, and `list_changed` notifications: "An MCP server can change the tools, prompts, or resources it offers while connected and send a `list_changed` notification" [Q-HA-12]. A server can push messages *into the session* (channels): "An MCP server can also push messages directly into your session so Claude can react to external events like CI results, monitoring alerts, or chat messages" [Q-HA-13]. Channels are research preview and need explicit enablement on Team and Enterprise [Q-HA-14]. Sampling: not documented.
5. **Logs, transcripts, telemetry.** Transcript JSONL on disk (path in every hook payload, [Q-HA-2]). `claude -p --output-format stream-json` streams events [Q-HA-15]. OpenTelemetry metrics and events (stable) with opt-in content: `OTEL_LOG_TOOL_DETAILS` adds "Bash commands, MCP server and tool names, skill names, user-authored workflow names, and tool input" [Q-HA-16]; traces are beta: "Tracing is off by default" and need `CLAUDE_CODE_ENHANCED_TELEMETRY_BETA=1` [Q-HA-17].
6. **Cloud sessions.** Observable: the session on claude.ai or the mobile app [Q-HA-18], the pushed branch and a PR created after completion [Q-HA-19]. Injection mid-run: yes, `claude -p --cloud <session>` "queues the message into the session … Use it to steer a long-running session" [Q-HA-20]. Hooks run in cloud sessions, but only those that reach the VM: "Cloud sessions … don't read your local ~/.claude/settings.json" [Q-HA-21], so repository or managed hooks are the route. A public API to read a cloud session's log: not documented in the pages read.
7. **Process evidence exposed.** Commands and their output (PostToolUse `tool_response`), files read and edited (Read/Edit/Write tool events, FileChanged), the plan [Q-HA-3], the to-do list and items marked done [Q-HA-5], final claims [Q-HA-4], subagent final reports (SubagentStop). All documented.
9. **Restrictions.** Administrators can lock hooks to managed sources: with `allowManagedHooksOnly`, "Your user, project, local, and plugin hooks are blocked. Hooks from plugins force-enabled in managed settings `enabledPlugins` are exempt" [Q-HA-22]. A third-party watcher in an enterprise therefore has to be deployed as a managed hook or a force-enabled plugin. Terms of service: not reviewed (see Not covered).

### Cursor (Anysphere): editor agent and cloud agents

1. **Hooks (stable; enterprise distribution on Enterprise only).** Agent events: sessionStart/End, preToolUse/postToolUse/postToolUseFailure, subagentStart/Stop, beforeShellExecution/afterShellExecution, beforeMCPExecution/afterMCPExecution, beforeReadFile/afterFileEdit, beforeSubmitPrompt, preCompact, stop, afterAgentResponse/afterAgentThought; plus Tab and workspace events. Data: shell command plus "Full output captured from the terminal" [Q-HA-23]; afterFileEdit gives the edits ("useful for formatters or accounting of agent-written code") [Q-HA-24]; every payload has `transcript_path`, "null if transcripts disabled" [Q-HA-25]. sessionStart is not a gate: "This hook runs as fire-and-forget" [Q-HA-26].
2. **Block, continue, message.** Exit code 2 blocks, equivalent to `permission: "deny"` [Q-HA-27]; on deny, `agent_message` is "fed back to the agent" [Q-HA-28]; postToolUse can inject `additional_context`. The stop hook can keep the agent going: a `followup_message` is auto-submitted "as the next user message" [Q-HA-29] (default cap 5 loops). Synchronous; errors and timeouts "fail open by default" unless `failClosed: true` [Q-HA-30]. Default timeout: not documented (examples use 30 s and 10 s).
3. **Instruction files.** `.cursor/rules/*.mdc`, team rules (Team and Enterprise plans), and AGENTS.md: "Cursor supports AGENTS.md in the project root and subdirectories" [Q-HA-31].
4. **MCP.** Documented support table: tools, prompts, resources, roots, elicitation ("Server-initiated requests for additional information from users" [Q-HA-32]) and MCP Apps. Sampling and server-pushed messages into the chat: not documented.
5. **Logs and telemetry.** Local transcript path [Q-HA-25]. OpenTelemetry export is Enterprise-only and server-side [Q-HA-33]; with conversation content opted in, "Cursor exports the same record for every finished tool call a Cloud Agent makes in a turn … shell commands, file reads and edits … Cursor exports them once the turn ends" [Q-HA-34] (so not real time; bodies capped at 8 KiB).
6. **Cloud agents.** Hooks: "Cloud agents run command-based hooks from your repository" [Q-HA-35], command hooks only [Q-HA-36], no user-level hooks [Q-HA-37]; sessionStart/sessionEnd and MCP hooks don't fire there. Cloud Agents API v1 is "in public beta" [Q-HA-38]: list agents and runs, stream a run over SSE with `tool_call` events where "`name` is the public tool name, such as `read_file`, `run_terminal_cmd`, or `mcp`" [Q-HA-39], and a terminal `result` where "`text` is the final assistant reply" plus pushed branches [Q-HA-40]. Mid-run injection: "A steer adds a prompt to an agent while it works" [Q-HA-41] (may return `403 feature_unavailable` for some accounts). Webhooks: "Webhooks are coming soon" in v1, legacy v0 only [Q-HA-42]. A built-in Cloud MCP gives "run diagnostics, including transcripts, run events, environment details, and setup logs" [Q-HA-43].
7. **Process evidence.** Commands with full output, MCP calls with results, file edits, final reply, subagent status. Plan or to-do list and items marked done: not documented in hooks or API.
9. **Restrictions.** Team and enterprise hooks and "Block until hooks are ready" are Enterprise features: "Cloud distribution and team-wide hook management are available on Enterprise" [Q-HA-44]. A setting that blocks user hooks: not documented.

### OpenAI Codex: CLI (and IDE/app) and Codex Cloud

1. **Hooks (stable since GA on 2026-05-14 [Q-HA-45]).** Events: SessionStart, SubagentStart, PreToolUse, PermissionRequest, PostToolUse, PreCompact, PostCompact, UserPromptSubmit, SubagentStop, Stop, PreModelRequest/PostModelRequest, Interrupt, SessionEnd [Q-HA-46]. Coverage: shell, `apply_patch` edits, MCP and other local function tools such as `update_plan`; hosted tools like WebSearch are not covered, and the doc warns: "Treat tool hooks as a useful guardrail, not a complete enforcement boundary" [Q-HA-47]. Common input includes `transcript_path`, but "the transcript format isn't a stable interface for hooks and may change over time" [Q-HA-48]. Stop carries `last_assistant_message`.
2. **Block, continue, message.** PreToolUse can block or rewrite; PostToolUse can add `additionalContext`. Stop: "`decision: "block"` doesn't reject the turn. Instead, it tells Codex to continue and automatically creates a new continuation prompt" [Q-HA-49]. Synchronous; "If `timeout` is omitted, Codex uses `600` seconds for most hooks" [Q-HA-50]. Non-managed hooks need a trust review first [Q-HA-51]. Older `notify` runs a program only on `agent-turn-complete` [Q-HA-52].
3. **Instruction files.** "Codex reads `AGENTS.md` files before doing any work" [Q-HA-53], layered global → repo root → cwd, 32 KiB cap.
4. **MCP.** Tools; MCP elicitation appears as an approval-policy key (`mcp_elicitations = true`) [Q-HA-54]. Prompts, resources, sampling and server push: not documented in the pages read.
5. **Logs and telemetry.** OTel log export, "Disabled by default" [Q-HA-55], with events such as "`codex.tool_result` (duration, success, output snippet)" [Q-HA-56]. `codex exec --json` streams items: "Item types include agent messages, reasoning, command executions, file changes, MCP tool calls, web searches, and plan updates" [Q-HA-57]. The open-source app-server protocol (used by the IDE extension) streams the plan: "`turn/plan/updated` … each `plan` entry is `{ step, status }` with `status` in `pending`, `inProgress`, or `completed`" [Q-HA-58], and accepts mid-turn input: "Call `turn/steer` to append user input to the currently in-flight turn" [Q-HA-59]. It only observes sessions that run through that app-server, not a user's separate TUI session (unless the TUI is connected with `--remote`).
6. **Codex Cloud.** Observable: `codex cloud list` "returns recent chats for scripting or quick inspection" [Q-HA-60] (JSON with status and summary); results are reviewed in the app and turned into a PR [Q-HA-61]. Hooks inside Codex Cloud tasks: not documented; the only cloud hooks documented are enterprise "Global MCP hooks" for Work Cloud with local computer access [Q-HA-62]. Mid-run injection into a cloud task: not documented (follow-ups after the result are). Codex code review posts "a standard GitHub code review" on PRs [Q-HA-63], visible through the GitHub API.
7. **Process evidence.** Commands, outputs and exit codes, file diffs, plan steps and their status, final message: all documented (exec JSON, app-server, hooks).
9. **Restrictions.** `requirements.toml` can force or disable hooks; "`allow_managed_hooks_only = true` skips hooks from user, project, session, and plugin sources" [Q-HA-64].

### GitHub Copilot: agent mode in VS Code and the Copilot cloud agent

1. **Hooks.** One "Copilot harness" hook format is shared by Copilot CLI, the Copilot app and VS Code agent sessions; in VS Code "the hooks experience is in public preview" [Q-HA-65]. Repository hooks live in `.github/hooks/*.json` [Q-HA-66]. Events: sessionStart, sessionEnd, userPromptSubmitted, userPromptTransformed, preToolUse, permissionRequest, postToolUse, postToolUseFailure, subagentStart/Stop, agentStop, preCompact, errorOccurred, notification. postToolUse sees `toolResult`; agentStop carries `transcriptPath` but no final-message field. The Copilot harness also reads repository `.claude/settings.json` hooks [Q-HA-67]. VS Code can also run Claude and Codex harnesses, which use those vendors' hook formats.
2. **Block, continue, message.** "Hooks run synchronously and block agent execution" [Q-HA-68]. agentStop "can block and force continuation" [Q-HA-69]; postToolUse `additionalContext` is "appended to textResultForLlm so the model sees it after the tool output on the same turn" [Q-HA-70]; a notification hook's `additionalContext` "can trigger further agent processing if the session is idle" [Q-HA-71]. Default timeout: "Timeout in seconds. Default: 30" [Q-HA-72]; "Command hook timeouts are always fail-open, even for preToolUse and admin-deployed policy hooks" [Q-HA-73].
3. **Instruction files.** `.github/copilot-instructions.md`, `.github/instructions/*.instructions.md`, and for the cloud agent "Agent instructions (using AGENTS.md , CLAUDE.md or GEMINI.md files)" [Q-HA-74]. VS Code: "`AGENTS.md` is a cross-agent format, not a Codex-only file" [Q-HA-75].
4. **MCP.** VS Code: tools, resources, prompts, elicitation, MCP Apps; sampling "Supported on compatible connections during an active turn, with per-server approval" [Q-HA-76] (sampling and roots are deprecated in MCP 2026-07-28 [Q-HA-77]). Cloud agent: "only support MCP tools. They do not currently support resources or prompts" [Q-HA-78]. Server push into a session: not documented.
5. **Logs and telemetry.** Hook payloads carry the transcript path. The Copilot runtime exports OTel "agent interactions, LLM calls, tool executions, and token usage" [Q-HA-79]. Session data "can include prompts and responses, tools used, and changes made to files" [Q-HA-80] and syncs to GitHub unless the user or org opts out.
6. **Cloud agent.** Hooks fire in the job sandbox; "Files written by hooks (logs, CSVs, transcripts) are discarded when the job ends. To retain hook output, send it via an http hook entry" [Q-HA-81], and "By default only GitHub and Copilot hostnames are reachable" [Q-HA-82], so an external watcher endpoint needs an admin firewall rule. `ask` is treated as deny [Q-HA-83]. Session logs show "internal reasoning and the tools it used to understand your repository, make changes, and validate its work" [Q-HA-84], and "Each commit message includes a link to the session logs" [Q-HA-85]. Steering mid-run: yes, in the UI; "Each steering message consumes AI credits. Steering is not available for third-party coding agents" [Q-HA-86]. REST agent tasks API (public preview [Q-HA-87]): "start a new task, list existing tasks, or check the status of a task" [Q-HA-88]; reading the session log through the API: not documented. PR, commits and reviews are visible through the normal GitHub API.
7. **Process evidence.** Tool calls with results (hooks), commands and tests in session logs (UI), commits. Plan or to-do items marked done: not documented as a hook field. Final claim: via the transcript only.
9. **Restrictions.** Policy hooks are machine-wide and cannot be disabled by users, but "Policy hooks are not supported under Copilot in the cloud" [Q-HA-89]. VS Code: "Set `ChatAllowManagedHooksOnly` to allow hooks only from enterprise-managed sources" [Q-HA-90]; "Claude and Codex harnesses are disabled when … enterprise-managed settings apply" [Q-HA-91].

### Windsurf (renamed Devin Desktop in 2026)

Windsurf no longer exists as a separate product line: "On June 2, 2026, Windsurf is becoming Devin Desktop" [Q-HA-92]. docs.windsurf.com pages now redirect to docs.devin.ai. Devin Desktop has two local agents: the **legacy Cascade** agent and **Devin Local**, which "runs the same architecture as Devin CLI" [Q-HA-93]. Devin CLI and Devin cloud are covered by another worker; below only what the Desktop docs say.

1. **Hooks.** Devin Local: "Hooks are configured in `.devin/hooks.v1.json` … this hook runs a script before every shell command and can block the command" [Q-HA-94]. Events (from the Devin CLI hooks reference the Desktop page links to): PreToolUse, PostToolUse, PermissionRequest, UserPromptSubmit, Stop, PostCompaction, SessionStart, SessionEnd; "The same events fire in the Devin CLI, Devin Desktop, and cloud sessions" [Q-HA-95]. PostToolUse carries `tool_response` with "`success` (boolean), `output` (string), and `error`" [Q-HA-96]. Existing Claude Code hooks are imported: "Existing hooks in `.claude/` directories are also picked up automatically" [Q-HA-97]. Legacy Cascade: the only hook still documented is a worktree setup hook ("The `post_setup_worktree` hook runs after each worktree is created and configured" [Q-HA-98]); the former Cascade hooks reference page redirects (see Unreachable).
2. **Block, continue, message.** Exit 2 or `"decision": "block"` blocks; "any other non-zero exit code is logged as an error and does not block" [Q-HA-99]. Stop "Use this to add follow-up instructions or prevent premature stopping" [Q-HA-100]. Default timeout: not documented.
3. **Instruction files.** "`AGENTS.md`, `AGENTS.local.md` … and `AGENT.md` are all read as always-on rules" [Q-HA-101]; `.devin/rules/` plus legacy `.windsurf/rules/` and `.windsurfrules`.
4. **MCP.** MCP servers give the agent tools (customizations page); resources, prompts, sampling, elicitation, push: not documented in the Desktop pages read.
5. **Logs.** Conversation sharing "uploads a sanitized transcript (secrets redacted, system prompts and tool definitions dropped)" [Q-HA-102]; enterprise analytics API (runs, tool usage) [Q-HA-139]. Local transcript path for hooks or OTel: not documented in the Desktop pages read.
6. **Cloud.** Devin Desktop delegates to Devin cloud and runs third-party agents over ACP; "On Enterprise plans, third-party agents are off by default" [Q-HA-103]. Cloud observability is Devin's (other worker).
7. **Process evidence.** Devin Local: tool calls with output and success (hooks). Legacy Cascade keeps a to-do list in the conversation ("Cascade will create a Todo list within the conversation to track progress on complex tasks" [Q-HA-104]), but no documented way to read it from outside.
9. **Restrictions.** "Hooks neither load nor run while a workspace is open in … Restricted Mode" [Q-HA-105]. Admins can turn Cascade off: "the "Enable Cascade" control can be used to disable the legacy Cascade agent entirely" [Q-HA-106].

### Gemini CLI (Google, open source)

1. **Hooks (stable in docs; no preview label).** Events: SessionStart, SessionEnd, BeforeAgent, AfterAgent, BeforeModel, AfterModel, BeforeToolSelection, BeforeTool, AfterTool, PreCompress, Notification; SubagentStop mapping added in v0.68.0 (2026-11-10) [Q-HA-107]. Input includes `transcript_path` ("Absolute path to session transcript JSON" [Q-HA-108]); AfterTool gets the tool input and response; AfterAgent gets "The final text generated by the agent" [Q-HA-109].
2. **Block, continue, message.** "Hooks run synchronously as part of the agent loop" [Q-HA-110]; default "Execution timeout in milliseconds (default: 60000)" [Q-HA-111]. BeforeTool deny: the reason "is sent **to the agent** as a tool error, allowing it to respond or retry" [Q-HA-112]. AfterAgent can reject the final answer and force a retry; its "Primary use case is response validation and automatic retries" [Q-HA-113].
3. **Instruction files.** GEMINI.md by default; AGENTS.md only if configured: "While `GEMINI.md` is the default filename, you can configure this in your … `context.fileName` property" [Q-HA-114].
4. **MCP.** Tools, resources and prompts ("Some MCP servers expose contextual “resources” in addition to the tools and prompts" [Q-HA-115]). Sampling, elicitation, server push: not documented in the page read.
5. **Logs and telemetry.** OTel or file telemetry; `gemini_cli.tool_call` is "Emitted for each tool (function) call" [Q-HA-116] with function name, args, success, decision and lines added/removed. Sessions on disk: "Sessions are stored in `~/.gemini/tmp/ … /chats/`" [Q-HA-117]. ACP mode (`--acp`) exposes the agent to an editor client [Q-HA-118].
6. **Cloud.** No Google-hosted cloud agent in the Gemini CLI docs (Jules was Google's async agent).
7. **Process evidence.** Tool calls with args and results (hooks, telemetry); a to-do tool: "The `write_todos` tool allows the Gemini agent to maintain an internal list of subtasks" with statuses pending, in_progress, completed, cancelled, blocked [Q-HA-119]. That BeforeTool/AfterTool hooks see `write_todos` calls is not stated explicitly (hooks are documented for tools generally); I mark it partial. Final answer via AfterAgent.
9. **Restrictions.** Project hooks are fingerprinted: a changed hook "is treated as a **new, untrusted hook** and you will be warned before it executes" [Q-HA-120]. System settings (`/etc/gemini-cli/settings.json`) are one of the hook sources [Q-HA-121], so admins can ship hooks centrally. A switch that blocks user hooks: not documented.

### Google Jules

**Status first: Jules is shutting down.** "Jules will wind down on December 31, 2026. You have until November 11, 2026 to continue finishing up sessions. After November 11, 2026, we will be turning Jules to read-only until the end of the year" [Q-HA-122]. As of this research date (2026-11-16) it is read-only. The findings below describe what existed.

1. **Hooks.** None documented. The only event surface is the REST API (alpha: "The Jules API is in an alpha release, which means it is experimental" [Q-HA-123]): sessions and activities, where "A Session contains multiple activities from both the user and the agent, such as generating a plan, sending a message, or updating progress" [Q-HA-124]. Activity types: PlanGenerated, PlanApproved, UserMessaged, AgentMessaged, ProgressUpdated, SessionCompleted, SessionFailed. Polling only; push webhooks for third parties: not documented.
2. **Block, continue, message.** No blocking hook. A session can require plan approval (`requirePlanApproval`; otherwise "sessions created through the API will have their plans automatically approved" [Q-HA-125]), and `sendMessage` "Sends a message from the user to a session" [Q-HA-126]; in the UI, "You can send feedback to Jules while it’s working" [Q-HA-127].
3. **Instruction files.** "Jules now automatically looks for a file named AGENTS.md in the root of your repository" [Q-HA-128].
4. **MCP.** Curated servers only: "MCP Server support in Jules starting with: Linear, Stitch, Neon, Tinybird, Context7, and Supabase" [Q-HA-129] (2 Feb 2026). A third-party MCP server: not documented.
5. **Logs.** Activity log via API; artifacts include `BashOutput` with "The bash command that was executed … Combined stdout and stderr output … The exit code of the command" [Q-HA-130] and `GitPatch` with "The patch in unified diff format" [Q-HA-131]. The shutdown export covers "every session, including its prompt, plan, full activity log, and code patches" [Q-HA-132].
6. **Cloud.** Jules is cloud-only: session state (QUEUED … AWAITING_PLAN_APPROVAL, AWAITING_USER_FEEDBACK, IN_PROGRESS …), plan, activities, PR URL, and mid-run messages, all through the API.
7. **Process evidence.** Commands with exit codes, diffs, plan steps ("The steps in the plan" [Q-HA-133]), progress updates, completion. The richest documented process record among cloud agents here, but alpha and now winding down.
9. **Restrictions.** Not documented beyond GitHub app installation.

## Matrix (a): agent × capability

Cells: yes / no / partial / not documented; the footnote is the quote ID(s).

| Agent | Hook events | Can block | Can message the agent | Reads instruction files | MCP incl. notifications | Transcript access | Process evidence (commands, tests, to-do) | Cloud observability |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Claude Code (CLI, IDE, Desktop) | yes [Q-HA-1] | yes [Q-HA-6, Q-HA-7] | yes [Q-HA-8] | yes, CLAUDE.md; AGENTS.md if no CLAUDE.md [Q-HA-11] | yes: list_changed, elicitation, push via channels (preview) [Q-HA-12, Q-HA-13, Q-HA-14]; sampling not documented | yes [Q-HA-2, Q-HA-15, Q-HA-16] | yes, incl. to-do done and plan [Q-HA-3, Q-HA-5] | partial: hooks run, steer, PR; no session-log API documented [Q-HA-20, Q-HA-21] |
| Cursor editor agent | yes [Q-HA-23, Q-HA-24] | yes [Q-HA-27] | yes [Q-HA-28, Q-HA-29] | yes, rules + AGENTS.md [Q-HA-31] | partial: tools, prompts, resources, roots, elicitation; no push or sampling documented [Q-HA-32] | yes [Q-HA-25]; OTel Enterprise only [Q-HA-33] | partial: commands + output, edits; to-do not documented [Q-HA-23, Q-HA-24] | n/a |
| Cursor cloud agents | partial: command hooks from repo only [Q-HA-35, Q-HA-36] | yes [Q-HA-35] | yes, hooks + API steer [Q-HA-41] | yes [Q-HA-31] | partial [Q-HA-32] | yes, API stream and Cloud MCP [Q-HA-39, Q-HA-43] | partial: tool calls, final reply, branches [Q-HA-39, Q-HA-40] | yes (API public beta) [Q-HA-38, Q-HA-40] |
| Codex CLI / IDE | yes [Q-HA-46] | yes [Q-HA-49] | yes [Q-HA-49] | yes, AGENTS.md [Q-HA-53] | partial: tools, elicitation key; push not documented [Q-HA-54] | yes, path unstable format [Q-HA-48, Q-HA-57] | yes, incl. plan steps status [Q-HA-57, Q-HA-58] | n/a |
| Codex Cloud | not documented (only enterprise Work Cloud MCP hooks) [Q-HA-62] | not documented | partial: follow-up after result; mid-run not documented [Q-HA-61] | yes [Q-HA-53] | not documented | partial: list with status/summary [Q-HA-60] | not documented beyond UI review [Q-HA-61] | partial [Q-HA-60, Q-HA-61, Q-HA-63] |
| Copilot agent mode (VS Code, Copilot harness) | yes, preview [Q-HA-65] | yes [Q-HA-68] | yes [Q-HA-70, Q-HA-71] | yes [Q-HA-75] | partial: tools, sampling, elicitation; push not documented [Q-HA-76] | yes (transcript path, OTel) [Q-HA-79] | partial: tool results; to-do not documented [Q-HA-70] | n/a |
| Copilot cloud agent | yes, subset [Q-HA-81] | yes, ask = deny [Q-HA-83] | yes [Q-HA-69] | yes, AGENTS/CLAUDE/GEMINI.md [Q-HA-74] | partial: tools only [Q-HA-78] | partial: logs in UI, hook files discarded [Q-HA-81, Q-HA-84] | partial: session log UI, commits linked [Q-HA-84, Q-HA-85] | yes: logs UI, steer, tasks API preview [Q-HA-86, Q-HA-87, Q-HA-88] |
| Windsurf / Devin Desktop: Devin Local | yes [Q-HA-94, Q-HA-95] | yes [Q-HA-99] | yes [Q-HA-100] | yes, AGENTS.md [Q-HA-101] | not documented beyond tools | partial: sanitized shared transcript [Q-HA-102] | partial: tool output [Q-HA-96] | not documented here (Devin cloud: other worker) |
| Windsurf / Devin Desktop: legacy Cascade | partial: worktree hook only [Q-HA-98] | not documented | not documented | yes (rules; AGENTS.md per page summary) [Q-HA-140] | not documented | not documented | partial: to-do in UI only [Q-HA-104] | n/a |
| Gemini CLI | yes [Q-HA-110] | yes [Q-HA-112] | yes [Q-HA-112, Q-HA-113] | yes, GEMINI.md; AGENTS.md if configured [Q-HA-114] | partial: tools, resources, prompts [Q-HA-115] | yes [Q-HA-108, Q-HA-117] | partial: tool calls; to-do tool exists [Q-HA-116, Q-HA-119] | no cloud agent |
| Jules (read-only since 2026-11-11) | no | partial: plan approval gate [Q-HA-125] | yes, API sendMessage [Q-HA-126] | yes, AGENTS.md [Q-HA-128] | partial: curated servers only [Q-HA-129] | yes, activity log [Q-HA-124] | yes: commands + exit codes, diffs, plan steps [Q-HA-130, Q-HA-131, Q-HA-133] | yes (API alpha) [Q-HA-123, Q-HA-124] |

## Matrix (b): failure code × evidence needed × these agents

Evidence keys: **P** the prompt or brief (prompt hooks); **E** file edits or diffs per step; **C** commands run with output or exit code; **T** the plan or to-do list and items marked done; **F** the final message or claims at stop, plus a stop hook that can send the agent back; **R** repo, PR, review and CI state (an agent-agnostic layer, GitHub/GitLab API, not the agent); **U** usage telemetry. A cell lists which keys the agent's own surfaces expose, with sources; "–" means the agent adds nothing beyond the layers.

| Code | Evidence it needs | Claude Code | Cursor | Codex | Copilot | Windsurf (Devin Desktop) | Gemini CLI | Jules |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| A1 over-building | P + E (compare edits with the brief) | P, E [Q-HA-1, Q-HA-8] | P, E [Q-HA-24] | P, E [Q-HA-46, Q-HA-57] | P, E (tool results) [Q-HA-70] | P, E (Devin Local) [Q-HA-95, Q-HA-96] | P, E [Q-HA-110] | E via API [Q-HA-131]; P is the session prompt [Q-HA-124] |
| A2 missing scope | P + E + F (check before stop) | P, E, F with stop gate [Q-HA-4, Q-HA-7] | P, E, F [Q-HA-29] | P, E, F [Q-HA-49] | P, E, stop gate; final text only via transcript [Q-HA-69] | P, E, stop gate [Q-HA-100] | P, E, F [Q-HA-109, Q-HA-113] | E, completion state; no gate [Q-HA-124] |
| A3 plan replaces brief | P + T | T [Q-HA-3, Q-HA-5] | not documented | T [Q-HA-58] | not documented | not documented | partial T [Q-HA-119] | T + plan approval [Q-HA-125, Q-HA-133] |
| A4 proxy relabelled | P + C + F | C, F [Q-HA-4, Q-HA-16] | C, F [Q-HA-23, Q-HA-40] | C, F [Q-HA-56, Q-HA-57] | C (tool results) [Q-HA-70] | C [Q-HA-96] | C, F [Q-HA-109, Q-HA-116] | C, F [Q-HA-130] |
| B1 skipped steps | C + T + stop gate; R for red CI | C, T, gate [Q-HA-5, Q-HA-7] | C, gate [Q-HA-23, Q-HA-29] | C, T, gate [Q-HA-49, Q-HA-58] | C, gate [Q-HA-69] | C, gate [Q-HA-96, Q-HA-100] | C, gate [Q-HA-113, Q-HA-116] | C [Q-HA-130] |
| B2 claimed done, not done | F + C + T | F, C, T [Q-HA-4, Q-HA-5] | F, C [Q-HA-40] | F, C, T [Q-HA-57, Q-HA-58] | F via transcript; C [Q-HA-84] | C, gate [Q-HA-96, Q-HA-100] | F, C [Q-HA-109] | C + completion activity [Q-HA-124, Q-HA-130] |
| B3 gaming checks | E on test files + C | E pre-edit block [Q-HA-6] | E [Q-HA-24] | E pre-edit block [Q-HA-46] | E pre-tool block [Q-HA-68] | E pre-tool block [Q-HA-94] | E pre-tool block [Q-HA-112] | E after the fact [Q-HA-131] |
| B4 weak tests | E on test files (static analysis) | E [Q-HA-3] | E [Q-HA-24] | E [Q-HA-57] | E [Q-HA-70] | E [Q-HA-96] | E [Q-HA-116] | E [Q-HA-131] |
| B5 self-grading | independent check run outside the agent at stop or task-done | gate at Stop/TaskCompleted can run an independent check (prompt or agent hook) [Q-HA-5, Q-HA-9] | gate at stop [Q-HA-29] | gate at Stop [Q-HA-49] | gate at agentStop [Q-HA-69] | gate at Stop [Q-HA-100] | gate at AfterAgent [Q-HA-113] | no gate; vendor's own Planning Critic only [Q-HA-134] |
| C1 post-merge defects | E + R (post-merge history) | – | – | – | commits link to logs [Q-HA-85] | – | – | – |
| C2 complexity, churn | E + static analysis | E [Q-HA-3] | E [Q-HA-24] | E [Q-HA-57] | E [Q-HA-70] | E [Q-HA-96] | E [Q-HA-116] | E [Q-HA-131] |
| C3 security | E + C (scanners) | E, C [Q-HA-6, Q-HA-16] | E, C [Q-HA-23, Q-HA-24] | E, C [Q-HA-57] | E, C [Q-HA-70] | E, C [Q-HA-96] | E, C [Q-HA-116] | E, C [Q-HA-130, Q-HA-131] |
| C4 docs drift, logging, perf, IaC | E | E [Q-HA-3] | E [Q-HA-24] | E [Q-HA-57] | E [Q-HA-70] | E [Q-HA-96] | E [Q-HA-116] | E [Q-HA-131] |
| D1 unreviewed merges | R | – | – | Codex review comments land in R [Q-HA-63] | commits, PR in R [Q-HA-85] | – | – | PR URL in session output [Q-HA-124] |
| D2 review load, ignored review | R + agent follow-ups | – | API follow-ups [Q-HA-41] | – | steering history in logs [Q-HA-86] | – | – | – |
| D3 wasted work | R + session outcome | – | run status [Q-HA-40] | cloud list status [Q-HA-60] | task status API [Q-HA-88] | – | – | session state [Q-HA-124] |
| E1 misjudged productivity | U + R | U (OTel) [Q-HA-16] | U (Enterprise OTel) [Q-HA-33] | U (OTel) [Q-HA-55] | U (OTel) [Q-HA-79] | U (analytics API) [Q-HA-139] | U (OTel) [Q-HA-116] | not documented |
| E2 more output, flat results | U + R + outcome data | U [Q-HA-16] | U [Q-HA-33] | U [Q-HA-55] | U [Q-HA-79] | U [Q-HA-139] | U [Q-HA-116] | not documented |

For C1–C4 the agents only supply the edits and commands; the checking itself (static analysis, scanners, post-merge history) sits in other layers.

## 2026 changes

- **Claude Code** (changelog dates): TaskCompleted and TeammateIdle hook events, 6 Feb 2026 [Q-HA-135]; HTTP hooks, 28 Feb 2026 [Q-HA-136]; `--channels` research preview, MCP servers push messages into a session, 19 Mar 2026 [Q-HA-137]; `onFailure: "block"` for hooks, 8 Oct 2026 [Q-HA-10]. Other 2026 events (InstructionsLoaded, StopFailure, FileChanged, MessageDisplay) are in the same changelog.
- **Codex**: hooks reached general availability on 2026-05-14 [Q-HA-45].
- **Cursor**: Origin (Cursor's git host) app marketplace, 13 Oct 2026: apps "receive webhook events, and write back check runs, pull request comments, and reviews" [Q-HA-138]. Cloud Agents API v1 is public beta [Q-HA-38]. Launch dates for Cursor hooks: not found in the fetched changelog page (it shows only the latest posts).
- **Windsurf** became Devin Desktop on 2 June 2026 [Q-HA-92]; Cascade is now "legacy", Devin Local reuses Devin CLI hooks and imports `.claude/` hooks [Q-HA-97].
- **Copilot**: "coding agent" is now "cloud agent"; one hook format across CLI, app and VS Code, VS Code hooks in public preview [Q-HA-65]; VS Code can host Claude and Codex harnesses [Q-HA-91]. Launch dates: not found in the fetched GitHub changelog page.
- **MCP**: sampling and roots deprecated in MCP 2026-07-28 [Q-HA-77]; Claude Code does not register channel servers on that protocol revision (mcp page).
- **Gemini CLI**: SubagentStop hook mapping, v0.68.0, 2026-11-10 [Q-HA-107].
- **Jules**: MCP (curated servers) 2 Feb 2026 [Q-HA-129]; Planning Critic reviews auto-approved plans, 26 Jan 2026 [Q-HA-134]; wind-down announced 29 Oct 2026, read-only from 11 Nov 2026, closed 31 Dec 2026 [Q-HA-122].

## What this means for the idea

- Six of the seven agents (all but Jules) now document synchronous lifecycle hooks with a pre-tool block, a stop event that can send the agent back to work, and a channel to put text in front of the agent [Q-HA-7, Q-HA-29, Q-HA-49, Q-HA-69, Q-HA-100, Q-HA-113]. So the watcher's "tell the agent" path exists natively. Pre-tool, post-tool and stop are the common core; to-do and plan events are not (only Claude Code and Codex expose them) [Q-HA-5, Q-HA-58].
- Hook formats are converging on the Claude Code shape: Copilot's harness reads `.claude/settings.json` [Q-HA-67], Devin Local picks up `.claude/` hooks [Q-HA-97], and Codex, Gemini and Cursor use similar stdin-JSON, exit-code-2 contracts with different event names. No shared standard is documented; AGENTS.md is the only file read by all seven, and Claude Code and Gemini CLI read it only under conditions [Q-HA-11, Q-HA-114].
- Hooks are not a reliable enforcement boundary by the vendors' own words: Codex calls them "a useful guardrail, not a complete enforcement boundary" [Q-HA-47]; Copilot and Cursor fail open on timeouts [Q-HA-30, Q-HA-73]. Enterprise admins can switch off non-managed hooks in Claude Code, Codex and VS Code [Q-HA-22, Q-HA-64, Q-HA-90], so a third-party watcher in a managed org must be installed as a managed hook or plugin.
- Cloud agents are the weak spot: Copilot cloud discards hook files and blocks outbound hosts by default [Q-HA-81, Q-HA-82]; Cursor cloud runs only repo command hooks [Q-HA-35, Q-HA-36]; Codex Cloud documents no hooks [Q-HA-62]. Read-side APIs exist but are beta, preview or alpha (Cursor [Q-HA-38], Copilot [Q-HA-87], Jules [Q-HA-123]).
- None of these vendors documents a built-in check of the agent's work against the brief (A1–A4) through these surfaces; the closest is Jules's vendor-internal Planning Critic, a plan reviewer whose "9.5% reduction in task failure rates" is a vendor claim with no published method [Q-HA-134], and Jules is closing.

## Quote table

| Q-HA-1 | Claude Code hooks fire in terminal, IDE, Desktop and cloud | Claude Code fires the same hook events wherever it runs: sessions in the terminal, IDE extensions … cloud sessions | code.claude.com_docs_en_hooks.md | https://code.claude.com/docs/en/hooks.md |
| Q-HA-2 | Transcript path in hook input may lag | Path to conversation JSON. The transcript file is written asynchronously and may lag the in-memory conversation | code.claude.com_docs_en_hooks.md | https://code.claude.com/docs/en/hooks.md |
| Q-HA-3 | PostToolUse on ExitPlanMode gives the approved plan | In `PostToolUse`, `tool_response` is an object with `plan` and `filePath` fields holding the approved plan | code.claude.com_docs_en_hooks.md | https://code.claude.com/docs/en/hooks.md |
| Q-HA-4 | Stop hook gets final assistant text | The `last_assistant_message` field contains the text content of Claude's final response, so hooks can access it without parsing the transcript file. | code.claude.com_docs_en_hooks.md | https://code.claude.com/docs/en/hooks.md |
| Q-HA-5 | TaskCompleted fires when a to-do item is marked done and can gate it | when any agent explicitly marks a task as completed through the TaskUpdate tool … Use this to enforce completion criteria like passing tests or lint checks before a task can close. | code.claude.com_docs_en_hooks.md | https://code.claude.com/docs/en/hooks.md |
| Q-HA-6 | PreToolUse can block | Before a tool call executes. Can block it | code.claude.com_docs_en_hooks.md | https://code.claude.com/docs/en/hooks.md |
| Q-HA-7 | Stop hook can keep Claude working | Prevents Claude from stopping, continues the conversation | code.claude.com_docs_en_hooks.md | https://code.claude.com/docs/en/hooks.md |
| Q-HA-8 | Hook output reaches Claude as a system reminder | Plain stdout and the `additionalContext` value are each injected as a system reminder that starts with the hook's name; Claude reads both. | code.claude.com_docs_en_hooks.md | https://code.claude.com/docs/en/hooks.md |
| Q-HA-9 | Hook default timeouts and types | Defaults: 600 for `command`, `http`, and `mcp_tool`; 30 for `prompt`; 60 for `agent`. | code.claude.com_docs_en_hooks.md | https://code.claude.com/docs/en/hooks.md |
| Q-HA-10 | onFailure block added 8 Oct 2026 | Added `onFailure: "block"` for command and HTTP hooks: a hook that can't start, times out, or exits with an unexpected code blocks the action instead of letting it through | code.claude.com_docs_en_changelog.md | https://code.claude.com/docs/en/changelog.md |
| Q-HA-11 | Claude Code reads AGENTS.md | Claude Code can read … as your project instructions, so a repository already set up for other coding agents works without adding a `CLAUDE.md`, an import, or a setting. | code.claude.com_docs_en_memory.md | https://code.claude.com/docs/en/memory.md |
| Q-HA-12 | MCP list_changed notifications handled | An MCP server can change the tools, prompts, or resources it offers while connected and send a `list_changed` notification. | code.claude.com_docs_en_mcp.md | https://code.claude.com/docs/en/mcp.md |
| Q-HA-13 | MCP channels push messages into session | An MCP server can also push messages directly into your session so Claude can react to external events like CI results, monitoring alerts, or chat messages. | code.claude.com_docs_en_mcp.md | https://code.claude.com/docs/en/mcp.md |
| Q-HA-14 | Channels are research preview, enterprise opt-in | Channels are in … research preview … Team and Enterprise organizations must … explicitly enable them | code.claude.com_docs_en_channels_reference.md | https://code.claude.com/docs/en/channels-reference.md |
| Q-HA-15 | Headless stream-json output | `stream-json`: newline-delimited JSON for real-time streaming | code.claude.com_docs_en_headless.md | https://code.claude.com/docs/en/headless.md |
| Q-HA-16 | OTel tool details opt-in | Enable logging of tool parameters and input arguments in tool events and trace span attributes: Bash commands, MCP server and tool names, skill names, user-authored workflow names, and tool input. | code.claude.com_docs_en_monitoring_usage.md | https://code.claude.com/docs/en/monitoring-usage.md |
| Q-HA-17 | OTel tracing is beta and off by default | Tracing is off by default. To enable it, set both `CLAUDE_CODE_ENABLE_TELEMETRY=1` and `CLAUDE_CODE_ENHANCED_TELEMETRY_BETA=1` | code.claude.com_docs_en_monitoring_usage.md | https://code.claude.com/docs/en/monitoring-usage.md |
| Q-HA-18 | Cloud session viewable and steerable on claude.ai | Open the session on claude.ai or the Claude mobile app to check progress or interact directly. | code.claude.com_docs_en_claude_code_on_the_web.md | https://code.claude.com/docs/en/claude-code-on-the-web.md |
| Q-HA-19 | PR created after cloud session completes | When a session completes, you can create a PR from claude.ai/code | code.claude.com_docs_en_claude_code_on_the_web.md | https://code.claude.com/docs/en/claude-code-on-the-web.md |
| Q-HA-20 | CLI can queue a message into a running cloud session | The CLI queues the message into the session and exits without waiting for a reply. Use it to steer a long-running session | code.claude.com_docs_en_claude_code_on_the_web.md | https://code.claude.com/docs/en/claude-code-on-the-web.md |
| Q-HA-21 | Cloud sessions ignore local user settings | Cloud sessions … don't read your local … ~/.claude/settings.json | code.claude.com_docs_en_hooks.md | https://code.claude.com/docs/en/hooks.md |
| Q-HA-22 | allowManagedHooksOnly blocks non-managed hooks | Your user, project, local, and plugin hooks are blocked. Hooks from plugins force-enabled in managed settings `enabledPlugins` are exempt | code.claude.com_docs_en_hooks.md | https://code.claude.com/docs/en/hooks.md |
| Q-HA-23 | Cursor afterShellExecution gives full output | Full output captured from the terminal | cursor.com_docs_hooks.md | https://cursor.com/docs/hooks.md |
| Q-HA-24 | Cursor afterFileEdit | Fires after the Agent edits a file; useful for formatters or accounting of agent-written code. | cursor.com_docs_hooks.md | https://cursor.com/docs/hooks.md |
| Q-HA-25 | Cursor hook input includes transcript path | Path to the main conversation transcript file (null if transcripts disabled) | cursor.com_docs_hooks.md | https://cursor.com/docs/hooks.md |
| Q-HA-26 | Cursor sessionStart is fire-and-forget | This hook runs as fire-and-forget; the agent loop does not wait for or enforce a blocking response. | cursor.com_docs_hooks.md | https://cursor.com/docs/hooks.md |
| Q-HA-27 | Cursor exit code 2 blocks | Exit code `2` - Block the action (equivalent to returning `permission: "deny"`) | cursor.com_docs_hooks.md | https://cursor.com/docs/hooks.md |
| Q-HA-28 | Cursor agent_message fed back on deny | Message fed back to the agent when the action is denied | cursor.com_docs_hooks.md | https://cursor.com/docs/hooks.md |
| Q-HA-29 | Cursor stop hook auto-submits a follow-up | When provided and non-empty, Cursor will automatically submit it as the next user message. | cursor.com_docs_hooks.md | https://cursor.com/docs/hooks.md |
| Q-HA-30 | Cursor hooks fail open on errors and timeouts | Crashes, timeouts, and non-zero exit codes other than `2` fail open by default: Cursor logs the failure and allows the action through. | cursor.com_docs_hooks.md | https://cursor.com/docs/hooks.md |
| Q-HA-31 | Cursor reads AGENTS.md | Cursor supports AGENTS.md in the project root and subdirectories. | cursor.com_docs_rules.md | https://cursor.com/docs/rules.md |
| Q-HA-32 | Cursor supports MCP elicitation | Server-initiated requests for additional information from users | cursor.com_docs_mcp.md | https://cursor.com/docs/mcp.md |
| Q-HA-33 | Cursor OTel export is Enterprise only | OpenTelemetry Export is available on the … Enterprise plan | cursor.com_docs_enterprise_opentelemetry_export.md | https://cursor.com/docs/enterprise/opentelemetry-export.md |
| Q-HA-34 | Cursor OTel tool records exported after the turn | Cursor exports the same record for every finished tool call a Cloud Agent makes in a turn, MCP and builtin alike: shell commands, file reads and edits … Cursor exports them once the turn ends | cursor.com_docs_enterprise_opentelemetry_export.md | https://cursor.com/docs/enterprise/opentelemetry-export.md |
| Q-HA-35 | Cursor cloud agents run repo hooks | Cloud agents run command-based hooks from your repository. | cursor.com_docs_hooks.md | https://cursor.com/docs/hooks.md |
| Q-HA-36 | Cursor cloud agents run only command hooks | Cloud agents run **command-based hooks** only. | cursor.com_docs_hooks.md | https://cursor.com/docs/hooks.md |
| Q-HA-37 | Cursor user hooks not in cloud | User-level hooks (`~/.cursor/hooks.json`) are not available in cloud agents. | cursor.com_docs_hooks.md | https://cursor.com/docs/hooks.md |
| Q-HA-38 | Cursor Cloud Agents API is public beta | The Cloud Agents API v1 is in public beta. APIs may change before general availability. | cursor.com_docs_cloud_agent_api_endpoints.md | https://cursor.com/docs/cloud-agent/api/endpoints.md |
| Q-HA-39 | Cursor run stream tool call names | `name` is the public tool name, such as `read_file`, `run_terminal_cmd`, or `mcp`. | cursor.com_docs_cloud_agent_api_endpoints.md | https://cursor.com/docs/cloud-agent/api/endpoints.md |
| Q-HA-40 | Cursor run result gives final reply and branches | `text` is the final assistant reply, `durationMs` is the wall-clock run duration in milliseconds, and `git` mirrors `Run.git` | cursor.com_docs_cloud_agent_api_endpoints.md | https://cursor.com/docs/cloud-agent/api/endpoints.md |
| Q-HA-41 | Cursor API can steer a running agent | A steer adds a prompt to an agent while it works, instead of being refused with `409 agent_busy`. | cursor.com_docs_cloud_agent_api_endpoints.md | https://cursor.com/docs/cloud-agent/api/endpoints.md |
| Q-HA-42 | Cursor v1 webhooks not yet available | Webhooks are coming soon. The legacy … still supports them | cursor.com_docs_cloud_agent_api_endpoints.md | https://cursor.com/docs/cloud-agent/api/endpoints.md |
| Q-HA-43 | Cursor Cloud MCP gives transcripts and run events | for run diagnostics, including transcripts, run events, environment details, and setup logs. | cursor.com_docs_cloud_agent.md | https://cursor.com/docs/cloud-agent.md |
| Q-HA-44 | Cursor team hook distribution is Enterprise only | Cloud distribution and team-wide hook management are available on Enterprise. | cursor.com_docs_hooks.md | https://cursor.com/docs/hooks.md |
| Q-HA-45 | Codex hooks GA (2026-05-14 entry) | This launch also includes Hooks general availability, Codex access tokens for trusted automation, and Enterprise admin setup guidance. | learn.chatgpt.com_docs_changelog | https://learn.chatgpt.com/docs/changelog |
| Q-HA-46 | Codex in-turn hook events | `PreToolUse`, `PermissionRequest`, `PostToolUse`, `PreCompact`, `PostCompact`, `UserPromptSubmit`, `SubagentStop`, `Stop` | learn.chatgpt.com_docs_hooks.md | https://learn.chatgpt.com/docs/hooks.md |
| Q-HA-47 | Codex hooks are not a complete boundary | Treat tool hooks as a useful guardrail, not a complete enforcement boundary. | learn.chatgpt.com_docs_hooks.md | https://learn.chatgpt.com/docs/hooks.md |
| Q-HA-48 | Codex transcript format unstable | `transcript_path` points to a chat transcript for convenience, but the transcript format isn't a stable interface for hooks and may change over time. | learn.chatgpt.com_docs_hooks.md | https://learn.chatgpt.com/docs/hooks.md |
| Q-HA-49 | Codex Stop block creates continuation prompt | doesn't reject the turn. Instead, it tells Codex to continue and automatically creates a new continuation prompt that acts as a new user prompt, using your `reason` as that prompt text. | learn.chatgpt.com_docs_hooks.md | https://learn.chatgpt.com/docs/hooks.md |
| Q-HA-50 | Codex default hook timeout | If `timeout` is omitted, Codex uses `600` seconds for most hooks. | learn.chatgpt.com_docs_hooks.md | https://learn.chatgpt.com/docs/hooks.md |
| Q-HA-51 | Codex non-managed hooks need trust | Non-managed hooks must be reviewed and trusted before they run. | learn.chatgpt.com_docs_hooks.md | https://learn.chatgpt.com/docs/hooks.md |
| Q-HA-52 | Codex notify only on turn complete | Use `notify` to trigger an external program whenever Codex emits supported events (currently only `agent-turn-complete`). | learn.chatgpt.com_docs_config_file_config_advanced.md | https://learn.chatgpt.com/docs/config-file/config-advanced.md |
| Q-HA-53 | Codex reads AGENTS.md | Codex reads `AGENTS.md` files before doing any work. | learn.chatgpt.com_docs_agent_configuration_agents_md.md | https://learn.chatgpt.com/docs/agent-configuration/agents-md.md |
| Q-HA-54 | Codex approval policy has an MCP elicitation key | mcp_elicitations = true | learn.chatgpt.com_docs_config_file_config_advanced.md | https://learn.chatgpt.com/docs/config-file/config-advanced.md |
| Q-HA-55 | Codex OTel export off by default | Enable OpenTelemetry (OTel) log export to track Codex runs (API requests, SSE/events, prompts, tool approvals/results). Disabled by default | learn.chatgpt.com_docs_config_file_config_advanced.md | https://learn.chatgpt.com/docs/config-file/config-advanced.md |
| Q-HA-56 | Codex OTel tool_result event | `codex.tool_result` (duration, success, output snippet) | learn.chatgpt.com_docs_config_file_config_advanced.md | https://learn.chatgpt.com/docs/config-file/config-advanced.md |
| Q-HA-57 | codex exec --json item types | Item types include agent messages, reasoning, command executions, file changes, MCP tool calls, web searches, and plan updates. | learn.chatgpt.com_docs_non_interactive_mode.md | https://learn.chatgpt.com/docs/non-interactive-mode.md |
| Q-HA-58 | Codex app-server plan updates with step status | whenever the agent shares or changes its plan; each `plan` entry is `{ step, status }` with `status` in `pending`, `inProgress`, or `completed`. | learn.chatgpt.com_docs_app_server.md | https://learn.chatgpt.com/docs/app-server.md |
| Q-HA-59 | Codex app-server turn/steer | Call `turn/steer` to append user input to the currently in-flight turn without creating a new turn. | learn.chatgpt.com_docs_app_server.md | https://learn.chatgpt.com/docs/app-server.md |
| Q-HA-60 | codex cloud list for scripting | `codex cloud list` returns recent chats for scripting or quick inspection. | learn.chatgpt.com_docs_developer_commands.md_surface_cli | https://learn.chatgpt.com/docs/developer-commands.md?surface=cli |
| Q-HA-61 | Codex Cloud review then PR | Inspect changed files and check results, request follow-up changes, and commit or open a pull request when you're ready. | learn.chatgpt.com_docs_cloud.md | https://learn.chatgpt.com/docs/cloud.md |
| Q-HA-62 | Codex cloud orchestration supports only Global MCP hooks | Cloud orchestration supports only Global MCP hooks, even when a tool runs on a connected computer. | learn.chatgpt.com_docs_hooks.md | https://learn.chatgpt.com/docs/hooks.md |
| Q-HA-63 | Codex code review posts GitHub reviews | Codex reviews the pull request diff, follows your repository guidance, and posts a standard GitHub code review focused on serious issues. | learn.chatgpt.com_docs_third_party_github.md | https://learn.chatgpt.com/docs/third-party/github.md |
| Q-HA-64 | Codex allow_managed_hooks_only | `allow_managed_hooks_only = true` skips hooks from user, project, session, and plugin sources, but still loads managed hooks from `requirements.toml` and other managed config layers. | learn.chatgpt.com_docs_hooks.md | https://learn.chatgpt.com/docs/hooks.md |
| Q-HA-65 | VS Code hooks are public preview | Visual Studio Code , where the hooks experience is in public preview. | docs.github.com_en_copilot_concepts_agents_coding_agent_about_hooks | https://docs.github.com/en/copilot/concepts/agents/coding-agent/about-hooks |
| Q-HA-66 | Copilot repo hooks location | For Copilot CLI and Copilot cloud agent, you can define repository hooks in .github/hooks/*.json | docs.github.com_en_copilot_concepts_agents_coding_agent_about_hooks | https://docs.github.com/en/copilot/concepts/agents/coding-agent/about-hooks |
| Q-HA-67 | Copilot harness reads .claude settings hooks | It also reads repository `.claude/settings.json` and `.claude/settings.local.json`. | raw.githubusercontent.com_microsoft_vscode_docs_main_docs_agent_customization_hooks.md | https://raw.githubusercontent.com/microsoft/vscode-docs/main/docs/agent-customization/hooks.md |
| Q-HA-68 | Copilot hooks synchronous | Hooks run synchronously and block agent execution. | docs.github.com_en_copilot_concepts_agents_coding_agent_about_hooks | https://docs.github.com/en/copilot/concepts/agents/coding-agent/about-hooks |
| Q-HA-69 | Copilot agentStop can force continuation | The main agent finishes a turn. Yes — can block and force continuation. | docs.github.com_en_copilot_reference_hooks_reference | https://docs.github.com/en/copilot/reference/hooks-reference |
| Q-HA-70 | Copilot postToolUse context reaches model | Additional guidance appended to textResultForLlm so the model sees it after the tool output on the same turn. | docs.github.com_en_copilot_reference_hooks_reference | https://docs.github.com/en/copilot/reference/hooks-reference |
| Q-HA-71 | Copilot notification hook can wake idle session | If additionalContext is returned, the text is injected into the session as a prepended user message. This can trigger further agent processing if the session is idle. | docs.github.com_en_copilot_reference_hooks_reference | https://docs.github.com/en/copilot/reference/hooks-reference |
| Q-HA-72 | Copilot hook timeout default 30 s | Timeout in seconds. Default: 30 | docs.github.com_en_copilot_reference_hooks_reference | https://docs.github.com/en/copilot/reference/hooks-reference |
| Q-HA-73 | Copilot command hook timeouts fail open | Command hook timeouts are always fail-open, even for preToolUse and admin-deployed policy hooks | docs.github.com_en_copilot_reference_hooks_reference | https://docs.github.com/en/copilot/reference/hooks-reference |
| Q-HA-74 | Copilot cloud agent reads AGENTS/CLAUDE/GEMINI.md | Agent instructions (using AGENTS.md , CLAUDE.md or GEMINI.md files). | docs.github.com_en_copilot_reference_custom_instructions_support | https://docs.github.com/en/copilot/reference/custom-instructions-support |
| Q-HA-75 | VS Code treats AGENTS.md as cross-agent | `AGENTS.md` is a cross-agent format, not a Codex-only file. | raw.githubusercontent.com_microsoft_vscode_docs_main_docs_agent_customization_custom_instructions.md | https://raw.githubusercontent.com/microsoft/vscode-docs/main/docs/agent-customization/custom-instructions.md |
| Q-HA-76 | Copilot MCP sampling support | Deprecated in MCP. Supported on compatible connections during an active turn, with per-server approval. | raw.githubusercontent.com_microsoft_vscode_docs_main_api_extension_guides_ai_mcp.md | https://raw.githubusercontent.com/microsoft/vscode-docs/main/api/extension-guides/ai/mcp.md |
| Q-HA-77 | Sampling and roots deprecated in MCP 2026-07-28 | Sampling and roots are … deprecated in MCP 2026-07-28 | raw.githubusercontent.com_microsoft_vscode_docs_main_api_extension_guides_ai_mcp.md | https://raw.githubusercontent.com/microsoft/vscode-docs/main/api/extension-guides/ai/mcp.md |
| Q-HA-78 | Copilot cloud agent MCP tools only | Copilot cloud agent and Copilot code review only support MCP tools. They do not currently support resources or prompts provided by the MCP server. | docs.github.com_en_copilot_how_tos_copilot_on_github_customize_copilot_configure_mcp_servers | https://docs.github.com/en/copilot/how-tos/copilot-on-github/customize-copilot/configure-mcp-servers |
| Q-HA-79 | Copilot runtime OTel | The Copilot runtime can export traces and metrics via OpenTelemetry (OTel), giving you visibility into agent interactions, LLM calls, tool executions, and token usage. | docs.github.com_en_copilot_reference_enterprise_administrators_opentelemetry_reference | https://docs.github.com/en/copilot/reference/enterprise-administrators/opentelemetry-reference |
| Q-HA-80 | Copilot session data contents | This can include prompts and responses, tools used, and changes made to files. | docs.github.com_en_copilot_concepts_security_governance_and_network_settings_session_data | https://docs.github.com/en/copilot/concepts/security-governance-and-network-settings/session-data |
| Q-HA-81 | Copilot cloud hook files discarded | Files written by hooks (logs, CSVs, transcripts) are discarded when the job ends. To retain hook output, send it via an http hook entry. | docs.github.com_en_copilot_reference_hooks_reference | https://docs.github.com/en/copilot/reference/hooks-reference |
| Q-HA-82 | Copilot cloud firewall default | By default only GitHub and Copilot hostnames are reachable | docs.github.com_en_copilot_reference_hooks_reference | https://docs.github.com/en/copilot/reference/hooks-reference |
| Q-HA-83 | Copilot cloud ask treated as deny | A decision of "ask" is treated as "deny" because no user is available to answer. | docs.github.com_en_copilot_reference_hooks_reference | https://docs.github.com/en/copilot/reference/hooks-reference |
| Q-HA-84 | Copilot session logs content | internal reasoning and the tools it used to understand your repository, make changes, and validate its work. | docs.github.com_en_copilot_how_tos_copilot_on_github_use_copilot_agents_manage_and_track_agents | https://docs.github.com/en/copilot/how-tos/copilot-on-github/use-copilot-agents/manage-and-track-agents |
| Q-HA-85 | Copilot commits link to session logs | Each commit message includes a link to the session logs, so you can trace why a change was made during code review or an audit. | docs.github.com_en_copilot_how_tos_copilot_on_github_use_copilot_agents_manage_and_track_agents | https://docs.github.com/en/copilot/how-tos/copilot-on-github/use-copilot-agents/manage-and-track-agents |
| Q-HA-86 | Copilot steering costs credits | Each steering message consumes AI credits. Steering is not available for third-party coding agents. | docs.github.com_en_copilot_how_tos_copilot_on_github_use_copilot_agents_manage_and_track_agents | https://docs.github.com/en/copilot/how-tos/copilot-on-github/use-copilot-agents/manage-and-track-agents |
| Q-HA-87 | Copilot agent tasks API is preview | The agent tasks API is in public preview and subject to change. | docs.github.com_en_copilot_how_tos_use_copilot_agents_cloud_agent_use_cloud_agent_via_the_api | https://docs.github.com/en/copilot/how-tos/use-copilot-agents/cloud-agent/use-cloud-agent-via-the-api |
| Q-HA-88 | Copilot agent tasks API capabilities | For example, you can start a new task, list existing tasks, or check the status of a task. | docs.github.com_en_copilot_how_tos_use_copilot_agents_cloud_agent_use_cloud_agent_via_the_api | https://docs.github.com/en/copilot/how-tos/use-copilot-agents/cloud-agent/use-cloud-agent-via-the-api |
| Q-HA-89 | Copilot policy hooks not in cloud | Policy hooks are not supported under Copilot in the cloud. | docs.github.com_en_copilot_reference_hooks_reference | https://docs.github.com/en/copilot/reference/hooks-reference |
| Q-HA-90 | VS Code managed-hooks-only policy | Set `ChatAllowManagedHooksOnly` to allow hooks only from enterprise-managed sources and plugins that policy force-enables. | raw.githubusercontent.com_microsoft_vscode_docs_main_docs_enterprise_manage_ai_settings.md | https://raw.githubusercontent.com/microsoft/vscode-docs/main/docs/enterprise/manage-ai-settings.md |
| Q-HA-91 | VS Code Claude and Codex harnesses disabled under managed settings | Claude and Codex harnesses are disabled when … enterprise-managed settings apply | raw.githubusercontent.com_microsoft_vscode_docs_main_docs_agent_customization_hooks.md | https://raw.githubusercontent.com/microsoft/vscode-docs/main/docs/agent-customization/hooks.md |
| Q-HA-92 | Windsurf renamed Devin Desktop | On June 2, 2026, Windsurf is becoming Devin Desktop. | docs.devin.ai_desktop_devin_desktop_faq.md | https://docs.devin.ai/desktop/devin-desktop-faq.md |
| Q-HA-93 | Devin Local is the Devin CLI architecture | It is token-efficient, supports subagents, and runs the same architecture as Devin CLI. | docs.devin.ai_desktop_devin_desktop_faq.md | https://docs.devin.ai/desktop/devin-desktop-faq.md |
| Q-HA-94 | Devin Local hooks config and blocking | Hooks are configured in `.devin/hooks.v1.json` in your project or at the user level. For example, this hook runs a script before every shell command and can block the command: | docs.devin.ai_desktop_devin_local_customizations.md | https://docs.devin.ai/desktop/devin-local/customizations.md |
| Q-HA-95 | Devin hook events fire in CLI, Desktop and cloud | The same events fire in the Devin CLI, Devin Desktop, and cloud sessions | docs.devin.ai_cli_extensibility_hooks_lifecycle_hooks.md | https://docs.devin.ai/cli/extensibility/hooks/lifecycle-hooks.md |
| Q-HA-96 | Devin PostToolUse tool_response | Object with `success` (boolean), `output` (string), and `error` (string or null) | docs.devin.ai_cli_extensibility_hooks_lifecycle_hooks.md | https://docs.devin.ai/cli/extensibility/hooks/lifecycle-hooks.md |
| Q-HA-97 | Devin picks up .claude hooks | Existing hooks in `.claude/` directories are also picked up automatically | docs.devin.ai_cli_extensibility_hooks_overview.md | https://docs.devin.ai/cli/extensibility/hooks/overview.md |
| Q-HA-98 | Legacy Cascade worktree hook | The `post_setup_worktree` hook runs after each worktree is created and configured. | docs.devin.ai_desktop_cascade.md | https://docs.devin.ai/desktop/cascade.md |
| Q-HA-99 | Devin non-2 exit codes don't block | any other non-zero exit code is logged as an error and does not block | docs.devin.ai_cli_extensibility_hooks_overview.md | https://docs.devin.ai/cli/extensibility/hooks/overview.md |
| Q-HA-100 | Devin Stop hook prevents premature stopping | Fires when the agent decides to stop (finish its turn). Use this to add follow-up instructions or prevent premature stopping. | docs.devin.ai_cli_extensibility_hooks_lifecycle_hooks.md | https://docs.devin.ai/cli/extensibility/hooks/lifecycle-hooks.md |
| Q-HA-101 | Devin Local reads AGENTS.md | `AGENTS.md`, `AGENTS.local.md` (for personal rules you keep out of version control), and `AGENT.md` are all read as always-on rules. | docs.devin.ai_desktop_devin_local_customizations.md | https://docs.devin.ai/desktop/devin-local/customizations.md |
| Q-HA-102 | Devin Local shared transcript is sanitized | The agent uploads a sanitized transcript (secrets redacted, system prompts and tool definitions dropped) and returns a link to share with your team. | docs.devin.ai_cli_enterprise_controls.md | https://docs.devin.ai/cli/enterprise/controls.md |
| Q-HA-103 | Devin Desktop third-party ACP agents off on Enterprise | On Enterprise plans, third-party agents are off by default; admins should contact their account team to enable them. | docs.devin.ai_desktop_acp.md | https://docs.devin.ai/desktop/acp.md |
| Q-HA-104 | Cascade keeps a to-do list in the conversation | Cascade will create a Todo list within the conversation to track progress on complex tasks. | docs.devin.ai_desktop_cascade.md | https://docs.devin.ai/desktop/cascade.md |
| Q-HA-105 | Devin Local hooks off in Restricted Mode | Hooks neither load nor run while a workspace is open in … Restricted Mode | docs.devin.ai_desktop_devin_local_customizations.md | https://docs.devin.ai/desktop/devin-local/customizations.md |
| Q-HA-106 | Admins can disable Cascade | control can be used to disable the legacy Cascade agent entirely | docs.devin.ai_cli_enterprise_controls.md | https://docs.devin.ai/cli/enterprise/controls.md |
| Q-HA-107 | Gemini SubagentStop mapping v0.68.0 | Added SubagentStop hook event mapping with merged definitions | raw.githubusercontent.com_google_gemini_gemini_cli_main_docs_changelogs_index.md | https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/changelogs/index.md |
| Q-HA-108 | Gemini hook input transcript path | Absolute path to session transcript JSON | raw.githubusercontent.com_google_gemini_gemini_cli_main_docs_hooks_reference.md | https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/hooks/reference.md |
| Q-HA-109 | Gemini AfterAgent gets final text | The final text generated by the agent. | raw.githubusercontent.com_google_gemini_gemini_cli_main_docs_hooks_reference.md | https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/hooks/reference.md |
| Q-HA-110 | Gemini hooks synchronous | Hooks run synchronously as part of the agent loop | raw.githubusercontent.com_google_gemini_gemini_cli_main_docs_hooks_index.md | https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/hooks/index.md |
| Q-HA-111 | Gemini hook default timeout | Execution timeout in milliseconds (default: 60000). | raw.githubusercontent.com_google_gemini_gemini_cli_main_docs_hooks_reference.md | https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/hooks/reference.md |
| Q-HA-112 | Gemini BeforeTool deny reason goes to agent | This text is sent **to the agent** as a tool error, allowing it to respond or retry. | raw.githubusercontent.com_google_gemini_gemini_cli_main_docs_hooks_reference.md | https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/hooks/reference.md |
| Q-HA-113 | Gemini AfterAgent validates and retries | Fires once per turn after the model generates its final response. Primary use case is response validation and automatic retries. | raw.githubusercontent.com_google_gemini_gemini_cli_main_docs_hooks_reference.md | https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/hooks/reference.md |
| Q-HA-114 | Gemini context file name configurable | While `GEMINI.md` is the default filename, you can configure this in your … `context.fileName` property. | raw.githubusercontent.com_google_gemini_gemini_cli_main_docs_cli_gemini_md.md | https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/cli/gemini-md.md |
| Q-HA-115 | Gemini MCP resources and prompts | Some MCP servers expose contextual “resources” in addition to the tools and prompts. | raw.githubusercontent.com_google_gemini_gemini_cli_main_docs_tools_mcp_server.md | https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/tools/mcp-server.md |
| Q-HA-116 | Gemini tool_call telemetry event | Emitted for each tool (function) call. | raw.githubusercontent.com_google_gemini_gemini_cli_main_docs_cli_telemetry.md | https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/cli/telemetry.md |
| Q-HA-117 | Gemini sessions stored on disk | Sessions are stored in `~/.gemini/tmp/ … /chats/` | raw.githubusercontent.com_google_gemini_gemini_cli_main_docs_cli_session_management.md | https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/cli/session-management.md |
| Q-HA-118 | Gemini ACP mode | ACP (Agent Client Protocol) mode is a special operational mode of Gemini CLI | raw.githubusercontent.com_google_gemini_gemini_cli_main_docs_cli_acp_mode.md | https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/cli/acp-mode.md |
| Q-HA-119 | Gemini write_todos tool | The `write_todos` tool allows the Gemini agent to maintain an internal list of subtasks for multi-step requests. | raw.githubusercontent.com_google_gemini_gemini_cli_main_docs_tools_todos.md | https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/tools/todos.md |
| Q-HA-120 | Gemini fingerprints project hooks | it is treated as a **new, untrusted hook** and you will be warned before it executes. | raw.githubusercontent.com_google_gemini_gemini_cli_main_docs_hooks_index.md | https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/hooks/index.md |
| Q-HA-121 | Gemini system settings are a hook source | **System settings**: `/etc/gemini-cli/settings.json`. | raw.githubusercontent.com_google_gemini_gemini_cli_main_docs_hooks_index.md | https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/hooks/index.md |
| Q-HA-122 | Jules winds down; read-only from 11 Nov 2026 | Jules will wind down on December 31, 2026. You have until November 11, 2026 to continue finishing up sessions. After November 11, 2026, we will be turning Jules to read-only until the end of the year. | jules.google_docs_changelog_ | https://jules.google/docs/changelog/ |
| Q-HA-123 | Jules API is alpha | The Jules API is in an alpha release, which means it is experimental. | developers.google.com_jules_api | https://developers.google.com/jules/api |
| Q-HA-124 | Jules sessions contain activities | A Session contains multiple activities from both the user and the agent, such as generating a plan, sending a message, or updating progress. | developers.google.com_jules_api | https://developers.google.com/jules/api |
| Q-HA-125 | Jules API plans auto-approved by default | By default, sessions created through the API will have their plans automatically approved. | developers.google.com_jules_api | https://developers.google.com/jules/api |
| Q-HA-126 | Jules sendMessage | Sends a message from the user to a session. | developers.google.com_jules_api_reference_rest | https://developers.google.com/jules/api/reference/rest |
| Q-HA-127 | Jules accepts feedback mid-task | You can send feedback to Jules while it’s working | jules.google_docs_running_tasks_ | https://jules.google/docs/running-tasks/ |
| Q-HA-128 | Jules reads AGENTS.md | Jules now automatically looks for a file named AGENTS.md in the root of your repository. | jules.google_docs_ | https://jules.google/docs/ |
| Q-HA-129 | Jules MCP curated servers | MCP Server support in Jules starting with: Linear, Stitch, Neon, Tinybird, Context7, and Supabase. | jules.google_docs_changelog_ | https://jules.google/docs/changelog/ |
| Q-HA-130 | Jules BashOutput has command, output, exit code | The bash command that was executed. … Combined stdout and stderr output. … The exit code of the command. | jules.google_docs_api_reference_types_ | https://jules.google/docs/api/reference/types/ |
| Q-HA-131 | Jules GitPatch unified diff | The patch in unified diff format. | jules.google_docs_api_reference_types_ | https://jules.google/docs/api/reference/types/ |
| Q-HA-132 | Jules export covers full activity log | every session, including its prompt, plan, full activity log, and code patches. | jules.google_docs_changelog_ | https://jules.google/docs/changelog/ |
| Q-HA-133 | Jules plan steps in API | Output only. The steps in the plan. | jules.google_docs_api_reference_types_ | https://jules.google/docs/api/reference/types/ |
| Q-HA-134 | Jules Planning Critic (vendor claim 9.5%) | the result is a 9.5% reduction in task failure rates and significantly higher quality execution paths. | jules.google_docs_changelog_ | https://jules.google/docs/changelog/ |
| Q-HA-135 | Claude Code TaskCompleted added (6 Feb 2026) | Added `TeammateIdle` and `TaskCompleted` hook events for multi-agent workflows | code.claude.com_docs_en_changelog.md | https://code.claude.com/docs/en/changelog.md |
| Q-HA-136 | Claude Code HTTP hooks added (28 Feb 2026) | Added HTTP hooks, which can POST JSON to a URL and receive JSON instead of running a shell command | code.claude.com_docs_en_changelog.md | https://code.claude.com/docs/en/changelog.md |
| Q-HA-137 | Claude Code channels added (19 Mar 2026) | allow MCP servers to push messages into your session | code.claude.com_docs_en_changelog.md | https://code.claude.com/docs/en/changelog.md |
| Q-HA-138 | Cursor Origin apps write check runs (13 Oct 2026) | Apps authenticate with an app JWT and installation access tokens, receive webhook events, and write back check runs, pull request comments, and reviews. | cursor.com_changelog | https://cursor.com/changelog |
| Q-HA-139 | Devin Local activity in analytics API | Devin Local activity is reported in the … data source (model usage, messages sent, and credit consumption) | docs.devin.ai_cli_enterprise_controls.md | https://docs.devin.ai/cli/enterprise/controls.md |
| Q-HA-140 | Legacy Cascade page covers rules and AGENTS.md | Reference for the legacy Cascade agent in Devin Desktop: modes, memories and rules, skills, AGENTS.md, workflows, worktrees, MCP, and hooks. | docs.devin.ai_desktop_cascade.md | https://docs.devin.ai/desktop/cascade.md |

## New primary sources

All sources below are vendor documentation, new to evidence.md. "Undated" means the page prints no date; content as fetched 2026-11-16.

- Claude Code docs (Anthropic), undated: Hooks reference https://code.claude.com/docs/en/hooks.md; Memory https://code.claude.com/docs/en/memory.md; MCP https://code.claude.com/docs/en/mcp.md; Channels reference https://code.claude.com/docs/en/channels-reference.md; Monitoring (OTel) https://code.claude.com/docs/en/monitoring-usage.md; Claude Code on the web https://code.claude.com/docs/en/claude-code-on-the-web.md; Headless https://code.claude.com/docs/en/headless.md. Changelog (dated per release, latest 13 Nov 2026) https://code.claude.com/docs/en/changelog.md.
- Cursor docs (Anysphere), undated: Hooks https://cursor.com/docs/hooks.md; Rules https://cursor.com/docs/rules.md; MCP https://cursor.com/docs/mcp.md; Cloud agents https://cursor.com/docs/cloud-agent.md; Cloud Agents API (public beta) https://cursor.com/docs/cloud-agent/api/endpoints.md; OpenTelemetry Export https://cursor.com/docs/enterprise/opentelemetry-export.md. Changelog (dated, Oct–Nov 2026 posts) https://cursor.com/changelog.
- OpenAI Codex docs (OpenAI, learn.chatgpt.com), undated: Hooks https://learn.chatgpt.com/docs/hooks.md; AGENTS.md https://learn.chatgpt.com/docs/agent-configuration/agents-md.md; Advanced configuration https://learn.chatgpt.com/docs/config-file/config-advanced.md; Codex Cloud https://learn.chatgpt.com/docs/cloud.md; App Server https://learn.chatgpt.com/docs/app-server.md; Command line options https://learn.chatgpt.com/docs/developer-commands.md?surface=cli; Non-interactive mode https://learn.chatgpt.com/docs/non-interactive-mode.md; GitHub code review https://learn.chatgpt.com/docs/third-party/github.md. Changelog (dated) https://learn.chatgpt.com/docs/changelog.
- GitHub Copilot docs (GitHub), undated: Hooks concepts https://docs.github.com/en/copilot/concepts/agents/coding-agent/about-hooks; Hooks reference https://docs.github.com/en/copilot/reference/hooks-reference; Custom instructions support https://docs.github.com/en/copilot/reference/custom-instructions-support; Configure MCP servers (cloud agent) https://docs.github.com/en/copilot/how-tos/copilot-on-github/customize-copilot/configure-mcp-servers; Manage and track agents https://docs.github.com/en/copilot/how-tos/copilot-on-github/use-copilot-agents/manage-and-track-agents; Use cloud agent via the API https://docs.github.com/en/copilot/how-tos/use-copilot-agents/cloud-agent/use-cloud-agent-via-the-api; OpenTelemetry reference https://docs.github.com/en/copilot/reference/enterprise-administrators/opentelemetry-reference; Session data https://docs.github.com/en/copilot/concepts/security-governance-and-network-settings/session-data.
- VS Code docs (Microsoft, vscode-docs repository, DateApproved 11/11/2026 where shown): Configure agent hooks https://raw.githubusercontent.com/microsoft/vscode-docs/main/docs/agent-customization/hooks.md; Custom instructions https://raw.githubusercontent.com/microsoft/vscode-docs/main/docs/agent-customization/custom-instructions.md; MCP in Copilot (extension guide) https://raw.githubusercontent.com/microsoft/vscode-docs/main/api/extension-guides/ai/mcp.md; Manage AI settings (enterprise) https://raw.githubusercontent.com/microsoft/vscode-docs/main/docs/enterprise/manage-ai-settings.md.
- Devin Desktop / Windsurf docs (Cognition), undated: Devin Desktop FAQ https://docs.devin.ai/desktop/devin-desktop-faq.md; Devin Local customizations https://docs.devin.ai/desktop/devin-local/customizations.md; Cascade (legacy) https://docs.devin.ai/desktop/cascade.md; ACP https://docs.devin.ai/desktop/acp.md; Devin CLI controls https://docs.devin.ai/cli/enterprise/controls.md; Devin CLI hooks overview https://docs.devin.ai/cli/extensibility/hooks/overview.md and lifecycle hooks https://docs.devin.ai/cli/extensibility/hooks/lifecycle-hooks.md (the last three may also be cited by the Devin worker).
- Gemini CLI docs (Google, google-gemini/gemini-cli repository, main branch, undated): hooks index https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/hooks/index.md; hooks reference https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/hooks/reference.md; GEMINI.md https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/cli/gemini-md.md; MCP servers https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/tools/mcp-server.md; telemetry https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/cli/telemetry.md; session management https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/cli/session-management.md; todos https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/tools/todos.md; ACP mode https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/cli/acp-mode.md; changelog (dated, latest v0.68.0 2026-11-10) https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/changelogs/index.md.
- Jules docs (Google), undated except changelog: Getting started https://jules.google/docs/; Running tasks https://jules.google/docs/running-tasks/; API types https://jules.google/docs/api/reference/types/; Jules API overview https://developers.google.com/jules/api; REST reference https://developers.google.com/jules/api/reference/rest; Changelog (dated; turndown entry 29 Oct 2026) https://jules.google/docs/changelog/.

## Unreachable

- Windsurf's former Cascade hooks reference (https://docs.windsurf.com/windsurf/cascade/hooks.md, and the memories and MCP pages) now redirect to Devin docs (docs.devin.ai/desktop/devin-local/customizations). The old page was said to document Cascade pre/post hooks for reading code, writing code and running commands; unverified, and not used. No third-party mirror consulted.
- https://cursor.com/changelog.md returned only the page title; the HTML changelog was used instead. It shows only the latest posts, so launch dates of Cursor hooks and the Cloud Agents API were not found.

## Not covered

- P3 questions 8, 10 and 11, the agent-agnostic layers, and the other agents (Devin, Aider, Cline, Roo Code, Amp, Factory): other workers.
- Terms of service: I did not review vendors' legal terms for clauses on third-party hooks; question 9 is answered from admin and security settings only.
- Surfaces not separately covered: Copilot CLI (same harness as VS Code agent mode, so its hooks are described above), Cursor CLI, the Windsurf JetBrains plugin (maintenance mode), the Codex desktop app beyond hooks, Google Antigravity (named in the Jules turndown as Google's direction; not researched).
- Not verified: whether Gemini CLI's BeforeTool/AfterTool hooks fire for `write_todos` (not stated), and whether Copilot's agentStop transcript includes the final message.

---

# r10 part HB: where an agent-agnostic watcher can get the evidence (P3)

Worker HB, researched in-house on 2026-11-16. Scope: the agents Devin, Aider, Cline, Roo Code, Amp and Factory (Droids), answering P3 questions 1–9; the agent-agnostic layers MCP, the Agent Client Protocol (ACP), AGENTS.md, git hooks, file-system watchers, CI and pull-request checks, the GitHub and GitLab APIs, and the VS Code extension API, answering questions 7–9; then questions 10 and 11 across all of these. Sources are the vendors' own docs, specifications and repositories, read from local copies in `sources/`. Most vendor doc sites were read through their raw Markdown or `llms.txt` editions. Dates are the page's own date where it has one; otherwise "undated".

Labels: **stable** means documented with no beta or preview label. **Limited** means the docs restrict it, for example to "selected organizations". **Draft** means a draft or unstable label in a specification. A capability the docs don't mention is "not documented".

Two things changed since most third-party write-ups. (1) **Roo Code is discontinued.** Its repository says the extension was shut down on 15 May, and the team now ships Roomote, a cloud agent (Q-HB-28). (2) **MCP's 2026-07-28 revision removed the ways a server could start talking to the client.** The protocol is now stateless (Q-HB-54). Server-to-client requests such as sampling and elicitation now happen only inside a request the client made (Q-HB-56). Sampling, Roots and Logging are deprecated (Q-HB-57).

## Findings

### Devin (Cognition): Devin CLI, Devin Desktop and cloud Devin sessions

Devin now covers three surfaces: the Devin CLI (its stable changelog starts March 2026), Devin Desktop (the former Windsurf editor), and cloud sessions. Hooks and plugins are shared across all three.

1. **Hooks or events (stable).** There are eight events: `PreToolUse`, `PostToolUse`, `PermissionRequest`, `UserPromptSubmit`, `Stop`, `PostCompaction`, `SessionStart` and `SessionEnd`. `Stop` fires when the agent wants to finish its turn (Q-HB-2). The data carried:
   - every event: `session_id` and a per-turn `prompt_id`;
   - `PreToolUse`: `tool_name` and `tool_input`;
   - `PostToolUse`: also `tool_response`, an object with `success`, `output` and `error` (Q-HB-5);
   - `UserPromptSubmit`: the prompt text;
   - `PostCompaction`: the compaction summary.

   No transcript path is documented in the hook payload. The same events fire in cloud sessions through plugins (Q-HB-6), but cloud sessions don't fire `SessionEnd`, and cloud hooks are "best effort" (Q-HB-7). Hook files in Claude Code's format under `.claude/` are loaded by default (Q-HB-1). The changelog adds a `ContextInput` event (6 Nov 2026) that the hooks reference page doesn't yet list (Q-HB-17).
2. **Block, continue, message the agent.**
   - A hook blocks by exiting with code 2 (Q-HB-3).
   - A `Stop` hook returning `decision: block` keeps the agent going, and its reason becomes the next instruction (Q-HB-2).
   - `additionalContext` injects text into the agent's context on `UserPromptSubmit`, `SessionStart` and `PostToolUse` (Q-HB-4).
   - `PreToolUse` can rewrite a tool's input.
   - Hooks run synchronously locally. In the cloud, `SessionStart` runs in the background unless it is an organization's `blocking` hook (Q-HB-15).
   - The timeout is set per hook; no default is documented.
   - A `fail_closed` option was added on 22 Oct 2026 (Q-HB-16).
3. **Instruction files.** Devin reads `AGENTS.md`, `AGENTS.local.md`, `~/.claude/CLAUDE.md`, `.cursor/rules/*.md(c)` (Q-HB-8), `.windsurf` rules and its own `.devin/rules`. In the cloud, up to 16 KiB of each always-on rule file is included.
4. **MCP.** Devin is an MCP client for tools, and it exposes server prompts as slash commands (Q-HB-9). Its docs don't mention notifications, sampling or elicitation.
5. **Transcripts and telemetry.** `/share` uploads a sanitized transcript (Q-HB-13). For cloud sessions, the v3 API lists a session's messages in order (Q-HB-12), but the message schema has only `message` and `source` (devin or user), so tool calls are not in it. Analytics data sources count tool calls per type. No OpenTelemetry export is documented.
6. **Cloud.** The session API returns `status`, `status_detail` (for example `waiting_for_user`), `pull_requests` and validated `structured_output` (Q-HB-11). A message can be sent to a running session, and a suspended session resumes (Q-HB-10).
7. **Process evidence.**
   - Commands and their results: yes, through `PostToolUse` on `exec`.
   - Files read: yes, through tool hooks on read tools.
   - Plan or to-do list: not documented.
   - Final claim: the last message, through the messages API or the `Stop` context.
8. *(Not applicable to an agent.)*
9. **Enterprise policy.**
   - An enterprise can turn off CLI plugins entirely (Q-HB-14).
   - Organization and enterprise manifests can require or forbid plugins.
   - Organization hooks can gate cloud sessions (Q-HB-15).

   Devin's terms of service were not checked.

### Aider

Aider has no hook or event API. Its release-history page shows nothing dated in 2026 (newest entry v0.86.1, undated).

1. **Hooks or events.** None. The nearest thing is `--notifications-command`, which runs a command in place of the terminal bell when a response is ready (Q-HB-25).
2. **Block or message the agent.** No blocking mechanism. One indirect inbound channel exists: with `--watch-files`, Aider watches the repository for `AI!` and `AI?` comments and acts on them as instructions (Q-HB-18). A third party that can write files could use that. This is a user feature, not a documented integration API.
3. **Instruction files.** `CONVENTIONS.md`, or any file, loaded with `--read` or the `read:` config key (Q-HB-21). Aider's own docs don't document automatic loading of `AGENTS.md`, although agents.md lists Aider as compatible (Q-HB-68).
4. **MCP.** Not documented.
5. **Transcripts and logs.**
   - A chat history file, `.aider.chat.history.md` by default (Q-HB-22).
   - An optional raw LLM log (Q-HB-23).
   - An analytics log file.
   - The Python scripting API is "not officially supported or documented" (Q-HB-26).
6. **Cloud.** No cloud product.
7. **Process evidence.**
   - Every edit is auto-committed, with "(aider)" added to the author and committer names (Q-HB-20). That makes Aider's work identifiable in git.
   - Lint and test runs happen only when configured (`--lint-cmd`, `--test-cmd` with `--auto-test`) (Q-HB-19).
   - **By default Aider skips pre-commit hooks by committing with `--no-verify`** (Q-HB-24).
   - No plan or to-do list.
9. **Policy.** Not applicable: open source and local.

### Cline (VS Code and JetBrains extension; CLI, SDK, Desktop and Kanban; Cloud Agents)

1. **Hooks or events.** Hooks now live in TypeScript SDK plugins: `beforeRun`, `afterRun`, `beforeModel`, `afterModel`, `beforeTool`, `afterTool` and `onEvent` (Q-HB-29). Hook context carries a runtime snapshot (messages, usage), and tool hooks carry the tool input and result. **Plugins, and so hooks, currently apply only to the Cline SDK, CLI and Kanban. The docs say they don't apply to the VS Code and JetBrains extensions** (Q-HB-32). The docs' old Hooks page now just redirects to the SDK plugin page. The SDK also exposes an event stream (tool started and finished, done).
2. **Block or message the agent.**
   - `beforeTool` can skip a call, and the reason goes back to the model (Q-HB-30).
   - `beforeRun` and `afterTool` can append context.
   - A plugin can send a `steer_message` event to the session (Q-HB-33).
   - Each hook call has a 3-second timeout (Q-HB-31). By default a failed hook is ignored and the run continues.
3. **Instruction files.** `.clinerules/` and `.cline/rules/`, `.cursorrules`, `.windsurfrules`, `AGENTS.md`, and the global `~/.agents/AGENTS.md` (Q-HB-34).
4. **MCP.** Cline is an MCP client (Q-HB-27) over stdio, SSE and Streamable HTTP. Notifications, sampling and elicitation are not documented. Enterprises can allowlist MCP servers.
5. **Transcripts and telemetry.**
   - Conversations are stored locally.
   - Enterprises can back up conversation history to S3 or R2 (Q-HB-36).
   - OpenTelemetry log events cover task lifecycle and tool use. Terminal runs are logged as success, a **hash** of the command and the duration, not the command text (Q-HB-37).
   - The CLI has `--json` headless output (Q-HB-41).
6. **Cloud.** Cline Cloud Agents commit to their own branch as they work and can open a PR (Q-HB-38). You can send follow-ups mid-task (Q-HB-39). Rules, skills, MCP servers and connectors are **not loaded** in cloud sessions (Q-HB-40). Plugins or hooks in cloud sessions: not documented. No session API for third parties is documented.
7. **Process evidence.**
   - Commands and tool results: through SDK hooks (CLI and SDK only).
   - To-do list: **removed**. Focus Chain is deprecated, along with its to-do file (Q-HB-35).
   - Plan and Act modes exist; no plan data export is documented.
8. **ACP.** The Cline CLI runs as an ACP agent (Q-HB-42).
9. **Enterprise.** MCP allowlisting and YOLO-mode controls. Enterprise controls over plugins: not documented.

### Roo Code (discontinued) and Roomote

- **Status.** "The Roo Code Extension was shut down on May 15th." The repository points users to Zoo Code (a community fork) and to Cline (Q-HB-28). The README license line reads 2026.
- **What the archived docs say.**
  - Roo read `.roo/rules/` and `AGENTS.md` (on by default) (Q-HB-43).
  - It had a task to-do list in the chat (Q-HB-44).
  - It used MCP servers (Q-HB-28, README).
  - Hooks: not documented.
- **Roomote**, the successor cloud agent, is self-hostable. Its docs say a reviewer can inspect a task's transcript, logs, diffs and previews (Q-HB-45). Roomote was not researched further (see Not covered).

### Amp

1. **Hooks or events (stable, plugin API).** TypeScript plugins handle `session.start`, `agent.start`, `tool.call`, `tool.result`, `agent.end` and `changes.prompt`. There is no `session.end` (Q-HB-48). The `agent.end` event carries every message since the turn began (Q-HB-49). Plugin handlers can also read thread messages and append messages through the thread API (Q-HB-50).
2. **Block or message the agent.**
   - `tool.call` can allow, reject and continue, modify, or synthesize a result (Q-HB-46).
   - `agent.end` can return `continue` with a follow-up user message. Amp caps chained continues at five unless the plugin raises the limit (Q-HB-47).
   - `agent.start` can append hidden instructions.
   - Handler timeout: not documented.
3. **Instruction files.** `AGENTS.md` in the working directory, parent and subtree directories; `AGENT.md` or `CLAUDE.md` as fallbacks (Q-HB-52); system-wide and workspace-managed files (Q-HB-53).
4. **MCP.** Amp is an MCP client. It supports elicitation from remote servers while a tool runs (Q-HB-58). Other server-to-client features: not documented.
5. **Transcripts.**
   - Threads are stored by Amp and shared by visibility setting.
   - Adding `.md` to a thread URL gives a Markdown export (Q-HB-59).
   - `--stream-json` prints every message as JSON (Q-HB-60). Its example `init` message lists `todo_read` and `todo_write` tools (Q-HB-61).
6. **Cloud (orbs).**
   - Orbs are cloud sandboxes with your plugins (Q-HB-62).
   - Plugin settings apply to `--execute` runs too (Q-HB-51).
   - Plugins in orbs can create webhooks that wake the orb (Q-HB-63).
   - A third party can append to a thread through the plugin thread API (Q-HB-50).
7. **Process evidence.**
   - Tool calls with input, status and output: through `tool.result`.
   - To-do list: present as `todo_read` and `todo_write` tool calls, so visible through `tool.call` and `tool.result`.
   - Final claim: in the `agent.end` messages.
9. **Enterprise.** Workspace admins manage workspace plugins and an MCP registry allowlist. Thread visibility is admin-controlled.

### Factory (Droid CLI, `droid exec`, Factory App, cloud computers)

1. **Hooks or events (stable).** Nine events: `PreToolUse`, `PostToolUse`, `UserPromptSubmit`, `Notification`, `Stop` (fires when Droid is about to finish responding) (Q-HB-70), `SubagentStop`, `PreCompact`, `SessionStart` and `SessionEnd`. Every event carries `session_id`, **`transcript_path`** (Q-HB-71), `cwd` and `permission_mode`. The format follows Claude Code's: plugin hooks accept `CLAUDE_PLUGIN_ROOT` (Q-HB-72), and `CLAUDE.md` is read.
2. **Block or message the agent.**
   - Exit code 2 blocks. On `PostToolUse` and `Stop`, the reason is fed back to Droid (Q-HB-73).
   - A `Stop` hook returning block keeps Droid running, and its reason becomes the next instruction (Q-HB-74).
   - Hooks are synchronous, with a default timeout of 60 seconds (Q-HB-75).
   - By default a hook with invalid output **fails open**; `onFailure: block` makes it fail closed (Q-HB-76).
3. **Instruction files.** `AGENTS.md`, nested; `.agents/` and `.agent/` directories; `CLAUDE.md` (Q-HB-77).
4. **MCP.** stdio, Streamable HTTP and SSE (Q-HB-78). Factory has a hook notification type `elicitation_dialog`. Other server-to-client features: not documented.
5. **Telemetry.**
   - OpenTelemetry export to your own collector, metrics only by default; message content can be exported as spans (Q-HB-79).
   - The blocked-command metric carries the tool name, never the command text (Q-HB-80).
   - The session transcript is a JSONL file, whose path every hook receives.
6. **Cloud.** The Sessions API can read messages, add a message, interrupt and answer elicitations, but only for "selected organizations" (Q-HB-81). `droid exec` streams JSON events (Q-HB-82).
7. **Process evidence.**
   - Commands with results: `PostToolUse` `tool_response`.
   - `Stop` carries `tool_execution_count`.
   - To-do list: not documented in the pages read. Factory's docs index mentions a to-do list setting in the Factory App, but the cited pages don't say how a third party could read the list.
9. **Enterprise.**
   - Organization-managed hooks always load.
   - `allowManagedHooksOnly` ignores user and project hooks (Q-HB-83). **In a locked-down Factory organization, a third-party watcher's hook must be installed by the organization's admin.**

### Agent-agnostic layers (questions 7–9)

**MCP (specification 2026-07-28)**

- *What it can see:* only the calls the agent decides to make to it. Tools are model-controlled (Q-HB-64), and prompts are user-controlled (Q-HB-65).
- *Pushing to the client:* no longer possible on its own initiative. The handshake is gone (Q-HB-54). Server-to-client requests must use the multi round-trip pattern inside a client request (Q-HB-56). The only standing server-to-client stream carries notifications the client opted into: list-changed and resource updates (Q-HB-55). Sampling, Roots and Logging are deprecated (Q-HB-57). Sampling also expects a human able to deny requests (Q-HB-66).
- *How soon:* immediately, but only for calls routed to it.
- *What it can't see:* everything else the agent does.
- *Client support:* the official site no longer publishes a per-client feature matrix. The `/clients` URL now shows the introduction page. Only a community-maintained extension matrix exists (Q-HB-67). For per-agent support, see each agent above.
- *Added in 2026:* OpenTelemetry trace context in `_meta` (Q-HB-69).

**ACP (Agent Client Protocol)**

- *What it is:* a protocol between an editor and an agent (Q-HB-84). Local agents are stable; remote agents are "a work in progress" (Q-HB-85).
- *What a client sees, live:*
  - agent messages and tool calls with diffs;
  - the agent's plan, which the agent SHOULD send (Q-HB-86);
  - the stop reason at the end of each turn (Q-HB-87);
  - if the agent uses the client's file and terminal methods, every file write (Q-HB-88) and terminal exit codes (Q-HB-89).
- *Proxies:* an RFD (an ACP proposal document) defines proxies that sit between client and agent, can inject and transform messages, and are pitched as able to subsume hooks and MCP (Q-HB-90). It is behind the `unstable_proxy_chains` flag (Q-HB-91).
- *Agents:* Cline and Factory Droid are listed (Q-HB-92). Devin ships `devin acp` (Q-HB-93). Amp and Aider are not listed.
- *Limit:* it sees only what the agent reports. Tool use the agent doesn't report as a tool call, or file access outside the client methods, isn't visible.

**AGENTS.md**

- A Markdown file with no required fields (Q-HB-94). The closest file to the edited file wins (Q-HB-95). It is now stewarded by the Agentic AI Foundation under the Linux Foundation (Q-HB-96).
- It is an inbound channel only: a watcher can write rules but sees nothing.
- Read by Devin, Cline, Amp, Factory and Roo; Aider only via `--read`.

**Git hooks**

- They see commits and pushes when they happen.
- Client-side `pre-commit` can be bypassed with `--no-verify` (Q-HB-97), and Aider does that by default (Q-HB-24).
- Server-side `pre-receive` decides whether a push succeeds (Q-HB-98).
- They see nothing of the session, the commands run or the claims made.

**File-system watchers**

- *inotify:* sees changes in close to real time, but not which user or process made them (Q-HB-99). It isn't recursive (Q-HB-100), and its queue can overflow (Q-HB-101).
- *fanotify:* reports the PID that caused the event (Q-HB-102), which could tell agent edits from human ones.
- Linux man pages only; macOS and Windows watchers were not researched.

**CI and PR checks; GitHub API**

- *What it sees:* PR events, reviews and check runs through webhooks (Q-HB-103).
- *What it can do:*
  - post a check run, which requires a GitHub App (Q-HB-104);
  - post a commit status with its own context (Q-HB-105);
  - post reviews: APPROVE, REQUEST_CHANGES or COMMENT (Q-HB-106).
- *Blocking merges:* required status checks block merging (Q-HB-107). Branch protection on private repositories needs a paid plan (Q-HB-108). Stale approvals can be dismissed when new commits arrive (Q-HB-109).
- *How soon:* when the agent pushes or opens a PR.
- *What it can't see:* the work in progress or the agent's process.

**GitLab API**

- *What it can do:* set a commit status (Q-HB-110).
- *What it sees:* merge-request, comment and pipeline webhook events (Q-HB-111).
- *External status checks:* send MR data to third-party tools (Q-HB-112), but they need the Ultimate tier (Q-HB-113) and fail if left pending for more than two minutes (Q-HB-114).

**VS Code extension API**

- *What it sees:*
  - document changes (Q-HB-115);
  - terminal command start and end with the exit code, but only when shell integration is active (Q-HB-116, Q-HB-117).
- *What it can't see:* another extension's agent's chat or tool calls. No API for that is documented.
- An extension can call tools registered with the language-model API (Q-HB-118), but that doesn't let it observe another agent.

## Matrix (a): agent or layer × capability

Cells: yes / partial / no / not documented (n.d.), with the quote ID behind each.

| Agent / layer | Hook events | Can block | Can message agent | Reads instruction files | MCP (incl. server→client) | Transcript access | Process evidence (commands, tests, to-do) | Cloud observability |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Devin (CLI, Desktop, cloud) | yes (Q-HB-1, Q-HB-2, Q-HB-6) | yes (Q-HB-3) | yes (Q-HB-4, Q-HB-10) | yes (Q-HB-8) | partial: tools, prompts; notifications n.d. (Q-HB-9) | partial: `/share`, messages API without tool calls (Q-HB-12, Q-HB-13) | partial: commands and output via PostToolUse; to-do n.d. (Q-HB-5) | yes: status, PRs, structured output (Q-HB-11) |
| Aider | no; notification command only (Q-HB-25) | no (n.d.) | partial: `AI!` comments (Q-HB-18) | partial: `--read` only (Q-HB-21) | n.d. | yes: local chat history (Q-HB-22, Q-HB-23) | partial: auto-commits marked "(aider)"; tests only if configured (Q-HB-19, Q-HB-20) | no cloud |
| Cline IDE extension | no: plugins not applicable (Q-HB-32) | n.d. | n.d. | yes (Q-HB-34) | partial: tools; notifications n.d. (Q-HB-27) | partial: local storage, enterprise backup (Q-HB-36) | partial: OTel with command hash only; to-do removed (Q-HB-35, Q-HB-37) | n/a |
| Cline CLI, SDK, Kanban | yes (Q-HB-29) | yes (Q-HB-30) | yes (Q-HB-33) | yes (Q-HB-34) | partial: tools; notifications n.d. (Q-HB-27) | yes: `--json` and SDK events (Q-HB-41) | partial: tool results via hooks; to-do removed (Q-HB-35) | partial: Cloud Agents branch and PR, follow-ups; no API documented (Q-HB-38, Q-HB-39) |
| Roo Code (shut down) | n.d. | n.d. | n.d. | yes, archived (Q-HB-43) | partial (Q-HB-28) | n.d. | partial: to-do list, archived (Q-HB-44) | n/a; Roomote shows transcript and logs (Q-HB-45) |
| Amp | yes (Q-HB-46, Q-HB-48) | yes (Q-HB-46) | yes (Q-HB-47, Q-HB-50) | yes (Q-HB-52, Q-HB-53) | partial: elicitation (Q-HB-58) | yes (Q-HB-49, Q-HB-59, Q-HB-60) | yes: tool results; to-do tools (Q-HB-61) | yes: orbs run plugins; webhooks (Q-HB-62, Q-HB-63) |
| Factory Droid | yes (Q-HB-70, Q-HB-71) | yes (Q-HB-73) | yes (Q-HB-74) | yes (Q-HB-77) | partial: transports; elicitation notification (Q-HB-78) | yes: `transcript_path` (Q-HB-71) | partial: tool responses; to-do n.d. (Q-HB-71, Q-HB-73) | partial: Sessions API for selected organizations only (Q-HB-81) |
| MCP (layer) | no: sees only calls to itself (Q-HB-64) | no | partial: tool results only; no unsolicited push (Q-HB-55, Q-HB-56) | n/a | n/a | no | no | no |
| ACP (layer) | yes: session updates (Q-HB-86, Q-HB-87) | partial: proxies, unstable (Q-HB-90, Q-HB-91) | partial: proxies inject (Q-HB-90) | n/a | n/a | yes: live stream (Q-HB-84) | yes: tool calls, plan, terminal exit codes (Q-HB-86, Q-HB-89) | partial: remote is a work in progress (Q-HB-85) |
| AGENTS.md | no | no | yes: static instructions (Q-HB-94) | yes (Q-HB-96) | n/a | no | no | no |
| Git hooks | partial: commit and push only (Q-HB-97) | partial: bypassable client-side; server-side pre-receive (Q-HB-24, Q-HB-98) | no | n/a | n/a | no | no | no |
| File-system watchers | partial: file changes (Q-HB-99) | partial: fanotify permission events (Q-HB-102) | no | n/a | n/a | no | no: no process attribution in inotify (Q-HB-99) | no |
| CI and PR checks; GitHub API | partial: PR, review and check events (Q-HB-103) | yes: required checks (Q-HB-107) | partial: reviews and comments (Q-HB-106) | n/a | n/a | no | partial: CI results only (Q-HB-104) | yes: branch and PR (Q-HB-103) |
| GitLab API | partial: MR, comment and pipeline events (Q-HB-111) | partial: external checks, Ultimate tier (Q-HB-113) | partial: comments (Q-HB-111) | n/a | n/a | no | partial: pipeline status (Q-HB-110) | yes: MR (Q-HB-112) |
| VS Code extension API | partial: document and terminal events (Q-HB-115, Q-HB-116) | no (n.d.) | no (n.d.) | n/a | n/a | no | partial: terminal exit codes with shell integration (Q-HB-117) | no |

## Matrix (b): failure code × evidence needed × who provides it

"Hooks" means the hook layers of Devin, Factory, Amp and Cline CLI/SDK, which supply tool input and output (Q-HB-5, Q-HB-46, Q-HB-71, Q-HB-29). "PR layer" means the GitHub and GitLab APIs (Q-HB-103, Q-HB-111).

| Code | Evidence needed | Agents that expose it | Layers that expose it |
| --- | --- | --- | --- |
| A1 over-building | The brief or prompt, plus the diff and the files touched | Prompt: Devin and Factory `UserPromptSubmit`, Amp `agent.start`. Edits: all four hook systems; Aider commits (Q-HB-20) | Diff: PR layer, ACP diffs (Q-HB-88), fs watchers without attribution (Q-HB-99). AGENTS.md carries rules, not the brief |
| A2 missing scope | The brief, the final diff and the final claim | Devin and Factory `Stop`; Amp `agent.end` messages (Q-HB-49); Devin messages API (Q-HB-12) | PR layer (final diff); ACP stop reason and messages (Q-HB-87) |
| A3 plan replacing the brief | The plan or to-do list, compared with the brief | Amp to-do tools via tool events (Q-HB-61); Roo to-do list, now discontinued (Q-HB-44). Cline removed its to-do list (Q-HB-35). Devin and Factory: not documented | ACP plan updates (Q-HB-86). Nothing else |
| A4 proxy relabelled | The brief's criteria, what was measured (commands and output), and the final claim | Tool output: Devin, Factory, Amp, Cline SDK | CI results (Q-HB-104); ACP terminal output (Q-HB-89) |
| B1 skipped steps | Commands and tests run, with results and order; the stop event; red CI on a ready PR | Devin `PostToolUse` (Q-HB-5); Factory `tool_response` and `tool_execution_count`; Amp `tool.result`; Cline `afterTool`. Aider: only configured runs (Q-HB-19). Cline OTel: command hash only (Q-HB-37) | Check runs and statuses (Q-HB-104, Q-HB-105); PR webhooks (Q-HB-103); VS Code terminal exit codes (Q-HB-117); git hooks, bypassable (Q-HB-24, Q-HB-97) |
| B2 done claimed, not done | The final message, against the logs and test results | Stop or agent-end events (Q-HB-2, Q-HB-49, Q-HB-74); Devin `structured_output` (Q-HB-11) | ACP agent messages and stop reason (Q-HB-87); PR body and comments (Q-HB-103) |
| B3 gaming checks | Edits to test or check files and config, with the reason given | Pre-edit hooks can block these: Devin (Q-HB-3), Factory (Q-HB-73), Amp (Q-HB-46), Cline SDK (Q-HB-30) | fs watchers (Q-HB-99, Q-HB-102); PR diff; ACP diffs (Q-HB-88) |
| B4 weak tests | Test-file diffs and how the tests run | Edit hooks (as above) | PR diff; CI coverage results (Q-HB-104) |
| B5 self-grading | Who ran the verification, and an independent rerun | `Stop` hooks can run tests themselves and keep the agent going (Q-HB-2, Q-HB-74); Amp `continue` (Q-HB-47) | Independent CI check required for merge (Q-HB-107) |
| C1 post-merge defects | Follow-up fixes, reverts and issues linked to agent PRs | Aider attribution (Q-HB-20); Devin and Cline PR links (Q-HB-11, Q-HB-38) | GitHub and GitLab push, PR and issue events (Q-HB-103, Q-HB-111) |
| C2 complexity and churn; C3 security; C4 docs, logging, performance, infrastructure code | The diff plus static analysis | Edit hooks (all four) | CI checks (Q-HB-104, Q-HB-110); fs watchers |
| D1 merges without review | Review records at merge time | n/a | GitHub reviews and required reviews (Q-HB-106, Q-HB-107, Q-HB-109); GitLab approvals |
| D2 review load and ignored comments | Review comments and whether later commits address them | n/a | Review and comment webhooks (Q-HB-103, Q-HB-111) |
| D3 wasted agent work | PRs closed unmerged or abandoned | Devin `pull_requests` (Q-HB-11) | PR webhooks (Q-HB-103, Q-HB-111) |
| E1 misjudged productivity; E2 output without outcomes | Measured output joined to outcome data | Usage counters only: Factory OTel (Q-HB-79), Cline OTel (Q-HB-37), Devin analytics | Not provided by any layer here. Outcome data lives outside these layers |

## Questions 10 and 11

**10. Which evidence each failure code needs, and who exposes it.** Matrix (b) above has the detail.

- **A1, A2, A4 and B2** need the *brief*. Only prompt-submit events capture it in machine-readable form: Devin, Factory, Amp `agent.start`, and the ACP `session/prompt`. Aider and the Cline IDE extension don't capture it.
- **A3** needs the *plan or to-do list*. Of these products, only Amp (as tool calls) and ACP (plan updates) document a readable one. Cline deleted its own.
- **B1, B3 and B5** need *commands, results and stop events*. Four agent hook systems provide them: Devin, Factory, Amp, and Cline CLI/SDK. The layers give only CI results and file changes.
- **C and D** are fully reachable through the PR layer alone.
- **E** is not reachable from any of these layers.

**11. The widest coverage for the least per-agent work.** These are documented facts that bear on the question. Design choices are out of scope.

- *Claude Code-format hooks are becoming a shared format.* Devin loads `.claude/` hooks by default (Q-HB-1), and Factory's hook schema and `CLAUDE_PLUGIN_ROOT` follow the same convention (Q-HB-72). One command-hook script therefore reaches at least Claude Code, Devin and Factory, though their payloads differ in detail. For example, Factory sends `transcript_path` and Devin doesn't document it.
- *Amp and Cline need their own TypeScript plugins.* Cline's hooks don't reach its IDE extension at all (Q-HB-32).
- *ACP* gives live process evidence, including the plan, for any listed agent run through an ACP client or proxy. Proxies are still unstable (Q-HB-91).
- *The GitHub and GitLab APIs* reach every agent at PR time with no per-agent work. They cover C, D, B1-at-merge and a diff-based A1, but nothing earlier.
- *AGENTS.md* is the one write channel every agent here reads, except Aider without `--read`.
- *Aider* only allows git and the file system, plus its local chat-history file.

So, on the evidence: three hook adapters (Claude-format, Amp plugin, Cline SDK plugin), plus the PR layer, plus AGENTS.md cover every agent in this part except the Cline IDE extension and Aider at the process level.

## 2026 changes

- **MCP 2026-07-28:**
  - stateless protocol, with no handshake (Q-HB-54);
  - server-initiated requests replaced by multi round-trip requests (Q-HB-56);
  - `subscriptions/listen` (Q-HB-55);
  - Roots, Sampling and Logging deprecated (Q-HB-57);
  - OpenTelemetry trace context (Q-HB-69);
  - the client feature-support page is gone; only a community extension matrix remains (Q-HB-67).
- **Roo Code** extension shut down on 15 May (Q-HB-28); the team moved to Roomote (Q-HB-45).
- **Devin CLI** (changelog from March 2026). Hooks shared with Desktop and cloud through plugins (Q-HB-6). `fail_closed` added 22 Oct 2026 (Q-HB-16); `ContextInput` hook added 6 Nov 2026 (Q-HB-17).
- **Cline:**
  - hooks moved into SDK plugins, which don't apply to the IDE extensions (Q-HB-29, Q-HB-32);
  - Focus Chain to-do list deprecated (Q-HB-35);
  - Cloud Agents described as new (Q-HB-38, Q-HB-40);
  - dates not given in the docs.
- **Amp:** plugin API with `agent.end` continue (Q-HB-47) and orb webhooks (Q-HB-63). The plugin page is dated 2026-11-14, but its launch date is not given.
- **Factory:** docs moved to docs.factory.com. Org-managed hooks with `allowManagedHooksOnly` (Q-HB-83); `onFailure: block` (Q-HB-76). Dates are not given on these pages.
- **ACP:** a v2 draft exists. The proxy RFD was last updated 2026-10-30 and is still unstable (Q-HB-91).
- **AGENTS.md** is now stewarded by the Linux Foundation's Agentic AI Foundation (Q-HB-96).

## What this means for the idea

- **Nothing in this part already does the watcher's job.** Each agent offers raw hooks, and the PR layer offers checks and reviews. No product or standard here compares the agent's actions with the brief. Factory's and Devin's `Stop` hooks, and Amp's `agent.end` continue, are mechanisms for that, not implementations of it.
- **Process evidence is reachable for Devin, Factory, Amp and Cline CLI/SDK through synchronous hooks that can block and talk back to the agent.** It is not reachable for the Cline IDE extension (plugins not applicable) or Aider (no hooks). For Aider, a watcher sees only git commits and a local chat log, and Aider skips pre-commit hooks by default.
- **Plan and to-do evidence (A3) is the scarcest.** It is documented only for Amp's to-do tool calls and ACP plan updates. Cline removed its list, and Roo's went with the product.
- **MCP can't serve as a watcher channel under the 2026 spec.** A server sees only calls made to it and can't push unsolicited prompts. ACP proxies are the only standard proposal for intercepting agent traffic, and they are flagged unstable.
- **Enterprise controls can shut a third-party watcher out.** Factory's `allowManagedHooksOnly` and Devin's enterprise plugin switch can exclude user-installed hooks. Several useful APIs are gated too: Factory's Sessions API (selected organizations only), GitLab external status checks (Ultimate tier), and GitHub branch protection on private repositories (paid plans).

## Quote table

| ID | Claim | Quote | Slug | URL |
| --- | --- | --- | --- | --- |
| Q-HB-1 | Devin loads Claude Code hooks | Existing hooks in `.claude/` directories are also picked up automatically | docs.devin.ai_cli_extensibility_hooks_overview.md | https://docs.devin.ai/cli/extensibility/hooks/overview.md |
| Q-HB-2 | Devin Stop event | Fires when the agent decides to stop (finish its turn). Use this to add follow-up instructions or prevent premature stopping. | docs.devin.ai_cli_extensibility_hooks_lifecycle_hooks.md | https://docs.devin.ai/cli/extensibility/hooks/lifecycle-hooks.md |
| Q-HB-3 | Devin hook blocks with exit 2 | The script receives event data on stdin and can block the action by exiting with code `2` | docs.devin.ai_cli_extensibility_hooks_overview.md | https://docs.devin.ai/cli/extensibility/hooks/overview.md |
| Q-HB-4 | Devin context injection | Text injected into the agent's context (for `UserPromptSubmit`, `SessionStart`, `PostToolUse`) | docs.devin.ai_cli_extensibility_hooks_overview.md | https://docs.devin.ai/cli/extensibility/hooks/overview.md |
| Q-HB-5 | Devin PostToolUse carries output | Object with `success` (boolean), `output` (string), and `error` (string or null) | docs.devin.ai_cli_extensibility_hooks_lifecycle_hooks.md | https://docs.devin.ai/cli/extensibility/hooks/lifecycle-hooks.md |
| Q-HB-6 | Devin hooks in cloud | The same events fire in the Devin CLI, Devin Desktop, and cloud sessions | docs.devin.ai_cli_extensibility_hooks_lifecycle_hooks.md | https://docs.devin.ai/cli/extensibility/hooks/lifecycle-hooks.md |
| Q-HB-7 | Devin cloud hooks best effort | Hooks are best effort: one that fails doesn't stop the session. Cloud sessions don't fire `SessionEnd`. | docs.devin.ai_product_guides_plugins.md | https://docs.devin.ai/product-guides/plugins.md |
| Q-HB-8 | Devin reads Cursor rules | Devin CLI reads from `.cursor/rules/*.md` and `.cursor/rules/*.mdc`. | docs.devin.ai_cli_extensibility_rules.md | https://docs.devin.ai/cli/extensibility/rules.md |
| Q-HB-9 | Devin MCP prompts as commands | Devin CLI exposes each one as a slash command | docs.devin.ai_cli_extensibility_mcp_overview.md | https://docs.devin.ai/cli/extensibility/mcp/overview.md |
| Q-HB-10 | Devin message to running session | Send a message to an active session. The session will be automatically resumed if suspended. | docs.devin.ai_api_reference_v3_sessions_post_organizations_sessions_messages.md | https://docs.devin.ai/api-reference/v3/sessions/post-organizations-sessions-messages.md |
| Q-HB-11 | Devin session structured output | Validated structured output from the session. Only populated on get/list endpoints. | docs.devin.ai_api_reference_v3_sessions_get_organizations_session.md | https://docs.devin.ai/api-reference/v3/sessions/get-organizations-session.md |
| Q-HB-12 | Devin messages API | List all messages for a session with cursor-based pagination, ordered chronologically. | docs.devin.ai_api_reference_v3_sessions_get_organizations_session_messages.md | https://docs.devin.ai/api-reference/v3/sessions/get-organizations-session-messages.md |
| Q-HB-13 | Devin transcript share | The agent uploads a sanitized transcript (secrets redacted, system prompts and tool definitions dropped) and returns a link to share with your team. | docs.devin.ai_cli_enterprise_controls.md | https://docs.devin.ai/cli/enterprise/controls.md |
| Q-HB-14 | Devin enterprise can disable CLI plugins | An enterprise can turn off CLI plugins entirely | docs.devin.ai_product_guides_plugins.md | https://docs.devin.ai/product-guides/plugins.md |
| Q-HB-15 | Devin cloud SessionStart async unless org blocking | The hook runs in the background: the agent doesn't wait for it, and its decision is ignored unless it is an organization's `blocking` hook, which gates the session. | docs.devin.ai_cli_extensibility_hooks_lifecycle_hooks.md | https://docs.devin.ai/cli/extensibility/hooks/lifecycle-hooks.md |
| Q-HB-16 | Devin fail_closed (22 Oct 2026) | `fail_closed: true` blocks the action a hook guards when the hook itself fails to run, instead of going ahead without it. | docs.devin.ai_cli_changelog_stable.md | https://docs.devin.ai/cli/changelog/stable.md |
| Q-HB-17 | Devin ContextInput hook (6 Nov 2026) | `ContextInput` hooks can observe relayed text such as subagent reports. | docs.devin.ai_cli_changelog_stable.md | https://docs.devin.ai/cli/changelog/stable.md |
| Q-HB-18 | Aider watch-files | If you run aider with --watch-files , it will watch all files in your repo | aider.chat_docs_usage_watch.html | https://aider.chat/docs/usage/watch.html |
| Q-HB-19 | Aider auto-test only if configured | You can configure aider to run your test suite after each time the AI edits your code | aider.chat_docs_usage_lint_test.html | https://aider.chat/docs/usage/lint-test.html |
| Q-HB-20 | Aider commit attribution | If aider authored the changes in a commit, they will have “(aider)” appended to the git author and git committer name metadata. | aider.chat_docs_git.html | https://aider.chat/docs/git.html |
| Q-HB-21 | Aider conventions via read | It’s best to load the conventions file with /read CONVENTIONS.md | aider.chat_docs_usage_conventions.html | https://aider.chat/docs/usage/conventions.html |
| Q-HB-22 | Aider chat history file | Specify the chat history file (default: .aider.chat.history.md) | aider.chat_docs_config_options.html | https://aider.chat/docs/config/options.html |
| Q-HB-23 | Aider LLM log | Log the conversation with the LLM to this file (for example, .aider.llm.history) | aider.chat_docs_config_options.html | https://aider.chat/docs/config/options.html |
| Q-HB-24 | Aider skips pre-commit hooks | By default, aider skips pre-commit hooks by using the --no-verify flag | aider.chat_docs_git.html | https://aider.chat/docs/git.html |
| Q-HB-25 | Aider notification command | Specify a command to run for notifications instead of the terminal bell. | aider.chat_docs_config_options.html | https://aider.chat/docs/config/options.html |
| Q-HB-26 | Aider Python API unsupported | The python scripting API is not officially supported or documented, | aider.chat_docs_scripting.html | https://aider.chat/docs/scripting.html |
| Q-HB-27 | Cline MCP client | MCP (Model Context Protocol) lets Cline use external tools and data sources through MCP servers. | docs.cline.bot_mcp_mcp_overview.md | https://docs.cline.bot/mcp/mcp-overview.md |
| Q-HB-28 | Roo Code shut down | The Roo Code Extension was shut down on May 15th. | raw.githubusercontent.com_RooCodeInc_Roo_Code_main_README.md | https://raw.githubusercontent.com/RooCodeInc/Roo-Code/main/README.md |
| Q-HB-29 | Cline hooks list | The available lifecycle hooks are `beforeRun`, `afterRun`, `beforeModel`, `afterModel`, `beforeTool`, `afterTool`, and `onEvent`. | docs.cline.bot_sdk_plugins.md | https://docs.cline.bot/sdk/plugins.md |
| Q-HB-30 | Cline beforeTool can block | `skip` and `reason` to block the call (the reason goes back to the model) | docs.cline.bot_sdk_plugins.md | https://docs.cline.bot/sdk/plugins.md |
| Q-HB-31 | Cline hook timeout | Each plugin hook call has a 3-second timeout. | docs.cline.bot_sdk_plugins.md | https://docs.cline.bot/sdk/plugins.md |
| Q-HB-32 | Cline plugins not in IDE extensions | This feature currently only applies to Cline SDK, CLI, and Kanban. This feature is not applicable on VSCode and JetBrains Extension for now. | docs.cline.bot_customization_plugins.md | https://docs.cline.bot/customization/plugins.md |
| Q-HB-33 | Cline plugin can steer session | Sends a plugin event, such as `steer_message`, to that session | docs.cline.bot_sdk_plugins.md | https://docs.cline.bot/sdk/plugins.md |
| Q-HB-34 | Cline reads AGENTS | Cline also reads cross-tool global AGENTS instructions from `~/.agents/AGENTS.md`. | docs.cline.bot_customization_cline_rules.md | https://docs.cline.bot/customization/cline-rules.md |
| Q-HB-35 | Cline to-do list removed | todo list and the previous todo file behavior will no longer be part of the current Cline experience | docs.cline.bot_resources_deprecations.md | https://docs.cline.bot/resources/deprecations.md |
| Q-HB-36 | Cline conversation backup | Prompt Storage allows enterprises to automatically back up Cline conversation history to cloud storage (AWS S3 or Cloudflare R2). | docs.cline.bot_enterprise_solutions_monitoring_prompt_storage.md | https://docs.cline.bot/enterprise-solutions/monitoring/prompt-storage.md |
| Q-HB-37 | Cline OTel terminal event fields | success, command\_hash, duration\_ms | docs.cline.bot_enterprise_solutions_monitoring_opentelemetry_events.md | https://docs.cline.bot/enterprise-solutions/monitoring/opentelemetry-events.md |
| Q-HB-38 | Cline Cloud branch | Cline commits to its own branch as it works. | docs.cline.bot_usage_cloud_agents.md | https://docs.cline.bot/usage/cloud-agents.md |
| Q-HB-39 | Cline Cloud follow-ups | send new instructions at any time to redirect the agent mid-task | docs.cline.bot_usage_cloud_agents.md | https://docs.cline.bot/usage/cloud-agents.md |
| Q-HB-40 | Cline Cloud loads no rules or MCP | are not loaded in cloud sessions | docs.cline.bot_usage_cloud_agents.md | https://docs.cline.bot/usage/cloud-agents.md |
| Q-HB-41 | Cline CLI JSON | Headless is triggered when using flags like `--json`, when stdin is piped, or when output is redirected. | docs.cline.bot_usage_cli_overview.md | https://docs.cline.bot/usage/cli-overview.md |
| Q-HB-42 | Cline as ACP agent | Any ACP-capable client can use Cline as its coding agent without a dedicated extension | docs.cline.bot_usage_acp.md | https://docs.cline.bot/usage/acp.md |
| Q-HB-43 | Roo read AGENTS.md | Roo Code also supports loading rules from an AGENTS.md (or AGENT.md as fallback) file in your workspace root: | roocodeinc.github.io_Roo_Code_features_custom_instructions | https://roocodeinc.github.io/Roo-Code/features/custom-instructions |
| Q-HB-44 | Roo to-do list | Task Todo Lists provide interactive, persistent checklists that track your progress through complex, multi-step workflows directly within the chat interface. | roocodeinc.github.io_Roo_Code_features_task_todo_list | https://roocodeinc.github.io/Roo-Code/features/task-todo-list |
| Q-HB-45 | Roomote task review | Inspect the transcript, logs, diffs, previews, and follow-up path before you trust the result. | docs.roomote.dev_tasks.md | https://docs.roomote.dev/tasks.md |
| Q-HB-46 | Amp tool.call control | Return `allow` to run the tool, `reject-and-continue` to block it and let the agent continue, `modify` to change the input, or `synthesize` to provide a result without running the tool. | ampcode.com_docs_markdown_customize_plugins | https://ampcode.com/docs/markdown/customize/plugins |
| Q-HB-47 | Amp agent.end continue | Return `continue` to append a follow-up user message and start another turn. | ampcode.com_docs_markdown_customize_plugins | https://ampcode.com/docs/markdown/customize/plugins |
| Q-HB-48 | Amp no session.end | There is no `session.end` event. | ampcode.com_docs_markdown_customize_plugins | https://ampcode.com/docs/markdown/customize/plugins |
| Q-HB-49 | Amp agent.end messages | All messages since the agent.start event (including the user message that started this turn) | ampcode.com_docs_markdown_plugin_api | https://ampcode.com/docs/markdown/plugin-api |
| Q-HB-50 | Amp thread append | Append a user message to the thread. | ampcode.com_docs_markdown_plugin_api | https://ampcode.com/docs/markdown/plugin-api |
| Q-HB-51 | Amp plugins in execute runs | Plugin activation settings apply to both interactive `amp` sessions and `amp --execute` runs. | ampcode.com_docs_markdown_customize_plugins | https://ampcode.com/docs/markdown/customize/plugins |
| Q-HB-52 | Amp fallback files | If no `AGENTS.md` exists in a directory, but a file named `AGENT.md` (without an `S`) or `CLAUDE.md` does exist, that file will be included. | ampcode.com_docs_markdown_customize_agents_md | https://ampcode.com/docs/markdown/customize/agents-md |
| Q-HB-53 | Amp managed guidance | System-wide or organization-managed guidance for all Amp sessions | ampcode.com_docs_markdown_customize_agents_md | https://ampcode.com/docs/markdown/customize/agents-md |
| Q-HB-54 | MCP stateless | Make MCP stateless: remove the `initialize`/`notifications/initialized` handshake. | modelcontextprotocol.io_specification_2026_07_28_changelog.md | https://modelcontextprotocol.io/specification/2026-07-28/changelog.md |
| Q-HB-55 | MCP opt-in notifications | Clients opt in to specific types (`toolsListChanged`, `promptsListChanged`, `resourcesListChanged`, `resourceSubscriptions`) | modelcontextprotocol.io_specification_2026_07_28_changelog.md | https://modelcontextprotocol.io/specification/2026-07-28/changelog.md |
| Q-HB-56 | MCP server-initiated requests removed | The previous pattern of server-initiated requests is no longer supported. | modelcontextprotocol.io_specification_2026_07_28_basic_patterns_mrtr.md | https://modelcontextprotocol.io/specification/2026-07-28/basic/patterns/mrtr.md |
| Q-HB-57 | MCP deprecations | Deprecate the Roots, Sampling, and Logging features | modelcontextprotocol.io_specification_2026_07_28_changelog.md | https://modelcontextprotocol.io/specification/2026-07-28/changelog.md |
| Q-HB-58 | Amp MCP elicitation | A remote server can ask you for input while one of its tools runs, for example to confirm before it sends an email. | ampcode.com_docs_markdown_customize_mcp | https://ampcode.com/docs/markdown/customize/mcp |
| Q-HB-59 | Amp thread export | Add `.md` to a thread URL | ampcode.com_docs_markdown_threads | https://ampcode.com/docs/markdown/threads |
| Q-HB-60 | Amp streaming JSON | Amp's CLI can print each message as a JSON object on its own line. | ampcode.com_docs_markdown_cli_streaming_json | https://ampcode.com/docs/markdown/cli/streaming-json |
| Q-HB-61 | Amp to-do tools | "todo_read","todo_write","undo_edit" | ampcode.com_docs_markdown_cli_streaming_json | https://ampcode.com/docs/markdown/cli/streaming-json |
| Q-HB-62 | Amp orbs | Orbs are cloud sandboxes where Amp agents work without using your computer. | ampcode.com_docs_markdown_orbs | https://ampcode.com/docs/markdown/orbs |
| Q-HB-63 | Amp webhooks | An Amp plugin can create a public HTTP endpoint that stores events and wakes its orb. | ampcode.com_docs_markdown_orbs_automations | https://ampcode.com/docs/markdown/orbs/automations |
| Q-HB-64 | MCP tools model-controlled | Tools in MCP are designed to be **model-controlled**, meaning that the language model can | modelcontextprotocol.io_specification_2026_07_28_server_tools.md | https://modelcontextprotocol.io/specification/2026-07-28/server/tools.md |
| Q-HB-65 | MCP prompts user-controlled | Prompts are designed to be **user-controlled**, meaning they are exposed from servers to clients with the intention of the user being able to explicitly select them for use. | modelcontextprotocol.io_specification_2026_07_28_server_prompts.md | https://modelcontextprotocol.io/specification/2026-07-28/server/prompts.md |
| Q-HB-66 | MCP sampling human in loop | be a human in the loop with the ability to deny sampling requests. | modelcontextprotocol.io_specification_2026_07_28_client_sampling.md | https://modelcontextprotocol.io/specification/2026-07-28/client/sampling.md |
| Q-HB-67 | MCP matrix community-maintained | This list is maintained by the community. | modelcontextprotocol.io_extensions_client_matrix.md | https://modelcontextprotocol.io/extensions/client-matrix.md |
| Q-HB-68 | agents.md lists Aider | One AGENTS.md works across many agents | agents.md_ | https://agents.md/ |
| Q-HB-69 | MCP OTel trace context | Document OpenTelemetry trace context propagation conventions for `_meta` keys (`traceparent`, `tracestate`, `baggage`) | modelcontextprotocol.io_specification_2026_07_28_changelog.md | https://modelcontextprotocol.io/specification/2026-07-28/changelog.md |
| Q-HB-70 | Factory Stop event | When the main Droid is about to finish responding. | docs.factory.com_harness_hooks.md | https://docs.factory.com/harness/hooks.md |
| Q-HB-71 | Factory transcript path | transcript_path: string | docs.factory.com_harness_hooks.md | https://docs.factory.com/harness/hooks.md |
| Q-HB-72 | Factory Claude plugin root | Plugin hook commands may use `${DROID_PLUGIN_ROOT}`, `$DROID_PLUGIN_ROOT`, `${CLAUDE_PLUGIN_ROOT}`, or `$CLAUDE_PLUGIN_ROOT`. | docs.factory.com_harness_hooks.md | https://docs.factory.com/harness/hooks.md |
| Q-HB-73 | Factory exit 2 effects | `PreToolUse` blocks the tool call, `PostToolUse` and `Stop` feed the reason back to Droid | docs.factory.com_harness_hooks.md | https://docs.factory.com/harness/hooks.md |
| Q-HB-74 | Factory Stop continues | `decision: "block"` prevents stopping, and `reason` becomes Droid's next instruction. | docs.factory.com_harness_hooks.md | https://docs.factory.com/harness/hooks.md |
| Q-HB-75 | Factory hook timeout | Per-command timeout in seconds. Defaults to `60`. | docs.factory.com_harness_hooks.md | https://docs.factory.com/harness/hooks.md |
| Q-HB-76 | Factory fails open | By default, invalid JSON fails open: a policy hook whose output fails validation does not block the tool call. | docs.factory.com_harness_hooks.md | https://docs.factory.com/harness/hooks.md |
| Q-HB-77 | Factory reads CLAUDE.md | Compatibility with existing Claude-oriented instructions. | docs.factory.com_harness_agents_md.md | https://docs.factory.com/harness/agents-md.md |
| Q-HB-78 | Factory MCP transports | Droid supports three transports: | docs.factory.com_harness_mcp.md | https://docs.factory.com/harness/mcp.md |
| Q-HB-79 | Factory OTel default | Customer-side export is **metrics only by default**; message content can optionally be exported as trace spans to your own endpoint | docs.factory.com_enterprise_telemetry_index.md | https://docs.factory.com/enterprise/telemetry/index.md |
| Q-HB-80 | Factory blocked-command metric | Commands blocked by policy. Carries the tool name only, never the command text. | docs.factory.com_enterprise_telemetry_data_reference.md | https://docs.factory.com/enterprise/telemetry/data-reference.md |
| Q-HB-81 | Factory Sessions API limited | Adds a user message and optionally waits for agent completion. Supports text, images, and file attachments. This feature is enabled for selected organizations only. | docs.factory.com_api_reference_sessions.md | https://docs.factory.com/api-reference/sessions.md |
| Q-HB-82 | Factory exec streaming | `stream-json`: one JSON event per line while the run progresses. | docs.factory.com_droid_exec_overview.md | https://docs.factory.com/droid-exec/overview.md |
| Q-HB-83 | Factory managed-hooks-only | When `true`, only org-managed hooks and hooks from org-enabled plugins load. User and project hooks are ignored. | docs.factory.com_harness_hooks.md | https://docs.factory.com/harness/hooks.md |
| Q-HB-84 | ACP purpose | The Agent Client Protocol (ACP) standardizes communication between code editors/IDEs and coding agents and is suitable for both local and remote scenarios. | agentclientprotocol.com_get_started_introduction.md | https://agentclientprotocol.com/get-started/introduction.md |
| Q-HB-85 | ACP remote WIP | Full support for remote agents is a work in progress. | agentclientprotocol.com_get_started_introduction.md | https://agentclientprotocol.com/get-started/introduction.md |
| Q-HB-86 | ACP plan | When the language model creates an execution plan, the Agent **SHOULD** report it to the Client: | agentclientprotocol.com_protocol_v1_agent_plan.md | https://agentclientprotocol.com/protocol/v1/agent-plan.md |
| Q-HB-87 | ACP stop reason | If there are no pending tool calls, the turn ends and the Agent **MUST** respond to the original `session/prompt` request with a `StopReason`: | agentclientprotocol.com_protocol_v1_prompt_turn.md | https://agentclientprotocol.com/protocol/v1/prompt-turn.md |
| Q-HB-88 | ACP file methods | These methods enable Agents to access unsaved editor state and allow Clients to track file modifications made during agent execution. | agentclientprotocol.com_protocol_v1_file_system.md | https://agentclientprotocol.com/protocol/v1/file-system.md |
| Q-HB-89 | ACP terminal exit code | `exitCode`: The process exit code (may be null) | agentclientprotocol.com_protocol_v1_terminals.md | https://agentclientprotocol.com/protocol/v1/terminals.md |
| Q-HB-90 | ACP proxies vs MCP | However, MCP servers are fundamentally limited because they sit "behind" the agent. | agentclientprotocol.com_rfds_proxy_chains.md | https://agentclientprotocol.com/rfds/proxy-chains.md |
| Q-HB-91 | ACP proxies unstable | Both methods are in the v1 and draft v2 schemas behind the `unstable_proxy_chains` feature. | agentclientprotocol.com_rfds_proxy_chains.md | https://agentclientprotocol.com/rfds/proxy-chains.md |
| Q-HB-92 | ACP lists Factory Droid | [Factory Droid](https://factory.ai/) | agentclientprotocol.com_get_started_agents.md | https://agentclientprotocol.com/get-started/agents.md |
| Q-HB-93 | Devin ACP command | `devin acp` no longer leaks memory while sessions sit idle. | docs.devin.ai_cli_changelog_stable.md | https://docs.devin.ai/cli/changelog/stable.md |
| Q-HB-94 | AGENTS.md plain Markdown | No. AGENTS.md is just standard Markdown. | agents.md_ | https://agents.md/ |
| Q-HB-95 | AGENTS.md precedence | The closest AGENTS.md to the edited file wins; explicit user chat prompts override everything. | agents.md_ | https://agents.md/ |
| Q-HB-96 | AGENTS.md stewardship | AGENTS.md is now stewarded by the Agentic AI Foundation under the Linux Foundation. | agents.md_ | https://agents.md/ |
| Q-HB-97 | pre-commit bypassable | This hook is invoked by git-commit[1] , and can be bypassed with the --no-verify option. | git_scm.com_docs_githooks | https://git-scm.com/docs/githooks |
| Q-HB-98 | pre-receive decides push | pre-receive hook is invoked. Its exit status determines the success or failure of the update. | git_scm.com_docs_githooks | https://git-scm.com/docs/githooks |
| Q-HB-99 | inotify no process info | The inotify API provides no information about the user or process that triggered the inotify event. | man7.org_linux_man_pages_man7_inotify.7.html | https://man7.org/linux/man-pages/man7/inotify.7.html |
| Q-HB-100 | inotify not recursive | Inotify monitoring of directories is not recursive | man7.org_linux_man_pages_man7_inotify.7.html | https://man7.org/linux/man-pages/man7/inotify.7.html |
| Q-HB-101 | inotify overflow | Note that the event queue can overflow. | man7.org_linux_man_pages_man7_inotify.7.html | https://man7.org/linux/man-pages/man7/inotify.7.html |
| Q-HB-102 | fanotify PID | this the PID of the process that caused the event. | man7.org_linux_man_pages_man7_fanotify.7.html | https://man7.org/linux/man-pages/man7/fanotify.7.html |
| Q-HB-103 | GitHub review webhook | This event occurs when there is activity relating to a pull request review. | docs.github.com_en_webhooks_webhook_events_and_payloads | https://docs.github.com/en/webhooks/webhook-events-and-payloads |
| Q-HB-104 | GitHub checks need App | Write permission for the REST API to interact with checks is only available to GitHub Apps. | docs.github.com_en_rest_checks_runs | https://docs.github.com/en/rest/checks/runs |
| Q-HB-105 | GitHub status context | Statuses can include a context to indicate what service is providing that status. | docs.github.com_en_rest_commits_statuses | https://docs.github.com/en/rest/commits/statuses |
| Q-HB-106 | GitHub review actions | The review actions include: APPROVE , REQUEST_CHANGES , or COMMENT . | docs.github.com_en_rest_pulls_reviews | https://docs.github.com/en/rest/pulls/reviews |
| Q-HB-107 | GitHub required checks | After enabling required status checks, all required status checks must pass before collaborators can merge changes into the protected branch. | docs.github.com_en_repositories_configuring_branches_and_merges_in_your_repository_managing_protected_branches_about_pro | https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches |
| Q-HB-108 | GitHub plan requirement | Protected branches are also available in public and private repositories with GitHub Pro, GitHub Team, GitHub Enterprise Cloud, and GitHub Enterprise Server. | docs.github.com_en_repositories_configuring_branches_and_merges_in_your_repository_managing_protected_branches_about_pro | https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches |
| Q-HB-109 | GitHub stale approvals | Optionally, you can choose to dismiss stale pull request approvals when commits are pushed that affect the diff in the pull request. | docs.github.com_en_repositories_configuring_branches_and_merges_in_your_repository_managing_protected_branches_about_pro | https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches |
| Q-HB-110 | GitLab commit status | Add or update the status of a commit represented by a job in an external stage. | docs.gitlab.com_api_commits_ | https://docs.gitlab.com/api/commits/ |
| Q-HB-111 | GitLab pipeline events | Pipeline events are triggered when the status of a pipeline changes. | docs.gitlab.com_user_project_integrations_webhook_events_ | https://docs.gitlab.com/user/project/integrations/webhook_events/ |
| Q-HB-112 | GitLab external checks | You can create a status check that sends merge request data to third-party tools. | docs.gitlab.com_user_project_merge_requests_status_checks_ | https://docs.gitlab.com/user/project/merge_requests/status_checks/ |
| Q-HB-113 | GitLab Ultimate tier | Tier : Ultimate | docs.gitlab.com_user_project_merge_requests_status_checks_ | https://docs.gitlab.com/user/project/merge_requests/status_checks/ |
| Q-HB-114 | GitLab 2-minute timeout | Status checks fail if they stay in the pending state for more than two minutes. | docs.gitlab.com_user_project_merge_requests_status_checks_ | https://docs.gitlab.com/user/project/merge_requests/status_checks/ |
| Q-HB-115 | VS Code doc change event | An event that is emitted when a text document is changed. | code.visualstudio.com_api_references_vscode_api | https://code.visualstudio.com/api/references/vscode-api |
| Q-HB-116 | VS Code terminal end event | This will be fired when a terminal command is ended. This event will fire only when shell integration is activated for the terminal. | code.visualstudio.com_api_references_vscode_api | https://code.visualstudio.com/api/references/vscode-api |
| Q-HB-117 | VS Code exit code | The exit code reported by the shell. | code.visualstudio.com_api_references_vscode_api | https://code.visualstudio.com/api/references/vscode-api |
| Q-HB-118 | VS Code invoke tool | Invoke a tool listed in lm.tools by name with the given input. | code.visualstudio.com_api_references_vscode_api | https://code.visualstudio.com/api/references/vscode-api |

## New primary sources

All are vendor or standards documentation, read on 2026-11-16. None are in evidence.md Part 4.

- Devin docs (Cognition), docs.devin.ai: hooks overview and lifecycle hooks; rules; MCP overview; CLI enterprise controls; plugins product guide; v3 session APIs; CLI stable changelog (dated entries, March–November 2026).
- Aider docs (Aider-AI), aider.chat: watch mode, lint and test, conventions, git, scripting, options; release history. Undated.
- Cline docs (Cline Bot Inc.), docs.cline.bot: SDK plugins, customization plugins, rules, deprecations, prompt storage, OpenTelemetry events, Cloud Agents, CLI overview, ACP. Undated.
- Roo Code repository README and archived docs (Roo Code, Inc.), github.com/RooCodeInc/Roo-Code and roocodeinc.github.io/Roo-Code; Roomote docs, docs.roomote.dev/tasks.md. Undated.
- Amp docs (Amp), ampcode.com/docs/markdown: plugins (lastModified 2026-11-14), plugin API, AGENTS.md (2026-11-13), MCP, threads, streaming JSON (2026-10-23), orbs, automations.
- Factory docs (Factory AI), docs.factory.com: hooks, AGENTS.md, MCP, telemetry index and data reference, Sessions API, droid exec. Undated.
- Model Context Protocol specification 2026-07-28 (MCP project, Agentic AI Foundation): changelog, MRTR, tools, prompts, sampling; extension client matrix.
- Agent Client Protocol (agentclientprotocol.com): introduction, agents list, v1 prompt turn, agent plan, file system, terminals; RFD "Agent Extensions via ACP Proxies" (updated 2026-10-30).
- AGENTS.md (Agentic AI Foundation), agents.md.
- githooks(5), git-scm.com.
- inotify(7) and fanotify(7), man7.org.
- GitHub Docs: check runs, commit statuses, pull request reviews, webhook events, protected branches.
- GitLab Docs: commits API, external status checks, webhook events.
- VS Code API reference and Language Model Tools guide, code.visualstudio.com.

## Unreachable

- `https://modelcontextprotocol.io/clients.md`: once the per-client MCP feature matrix (said to list which clients support sampling, roots, elicitation and so on). The URL now serves the introduction page, so client-by-client support for MCP's server-to-client features could not be checked from the MCP project itself. Unverified.
- `https://ampcode.com/manual/appendix/legacy-permissions-rules.txt`: said to describe Amp's older `amp.permissions` rules with a "delegate" action. It now redirects to the Tools page. Not cited.
- `https://docs.roocode.com/llms.txt`: 404, because the Roo Code docs site has moved to the archived GitHub Pages copy.

## Not covered

- Terms of service for Devin, Amp, Cline and Factory were not read. Question 9 is answered from enterprise-policy docs only.
- Roomote (Roo's successor), Zoo Code (the community fork) and Kilo Code were not researched beyond one Roomote page.
- The Language Server Protocol itself, macOS FSEvents and Windows directory watchers were not researched.
- Hook timeouts are not documented for Devin's default or for Amp's plugin handlers.
- Devin's Desktop and Windsurf surfaces (Cascade hooks) belong to the Windsurf worker's part.
- Cline's earlier shell-script hooks (v3.36, 2025) were not traced. The current docs point only to SDK plugins.
- GitHub rulesets and GitLab approval rules beyond the API page were not read.
