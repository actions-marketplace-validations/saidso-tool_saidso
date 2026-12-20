# r19 part NA: public datasets of real AI coding-agent sessions

Scope: N1 in `reports/prompts.md` ("Stop test and second dataset (r19)"). Only public dataset cards, READMEs, schema pages and papers were read; no dataset was downloaded. "Real use" here means sessions from people's own work, not runs an author set up on chosen tasks. Sizes are the Hugging Face "Total file size" or the paper's own figure on the date read (2026-11-20). "Calculated" marks a figure I derived.

## Findings

### 1. AgentLogs (Radboud University and NAIST, arXiv 2608.29204v2, Oct 2026): new, and the strongest second dataset

- **Record.** A record is one log entry of one cloud-agent session on GitHub. AgentLogs uses its own terms: a "task" is one assignment of the agent, and a "session" is one run of the agent in a fresh sandbox, which is what other datasets call a turn (Q-NA-4). In v2 there are 363,624 tasks, 635,886 sessions and 75,631,136 log entries in 40,565 popular public repositories (Q-NA-1).
- **Content.** Each session log holds "every tool call with its arguments and result" (Q-NA-3): 28,487,431 tool calls, 45.6 per non-empty session log (Q-NA-8), of which 37.4% are shell calls (Q-NA-9). The agent runs "shell commands such as tests and git" (Q-NA-12). The schema's tool telemetry has an optional `exit_code` field (Q-NA-13). Sessions are kept whatever their outcome, including errors and unmerged pull requests (Q-NA-11).
- **Commits.** Commits are not collected as a table (Q-NA-10). Each session links to its pull request, the pull request's timeline events (with commit SHAs) and the GitHub Actions run that executed it (Q-NA-1, Q-NA-10).
- **Agents and models.** Nearly all sessions are GitHub's Copilot cloud agent (Q-NA-5). Of 554,496 workflow runs, 98.8% are the Copilot agent, 0.8% Anthropic's and 0.2% OpenAI's (Q-NA-6). Claude models run 56.4% of sessions and GPT models 17.5% (Q-NA-7).
- **Users.** The number of distinct developers is not given in the v2 text. The users table holds 857,428 users, organisations and bots linked to the other tables (Q-NA-14).
- **Collection and consent.** Tasks and sessions come from an undocumented Copilot API endpoint (Q-NA-15). Collection did not require "any opt-in from developers" (Q-NA-2). The authors rely on GitHub's acceptable-use policy for public data (Q-NA-122). No user consent was sought.
- **Licence, download and size.** The licence is CC BY 4.0 (Q-NA-16). The data is on Hugging Face (`risenlab/agentlogs`) as Parquet tables (Q-NA-123): 64.9 GB in all, of which 63.0 GB is log entries (Q-NA-14).
- **R1–R5.** All five rules look feasible: edits with paths, shell commands with results, test runs in the shell, agent messages, and edits to `.github/workflows` or instruction files. Two caveats. The work is one agent in one setting (a cloud sandbox, prompted from an issue or pull request), not a local interactive session. And R4 (skipping hooks) means something different in a sandbox the agent's platform controls. Not verified against the data.

### 2. SWE-chat (SALT-NLP, arXiv 2604.20779v2 and the dataset card) (known)

- **Record.** Transcript rows of sessions captured by Entire.io's checkpoint logging. As of September 2026: 11.6 million logged events from 700+ repositories, 229,000+ user prompts and 2 million tool calls (Q-NA-17). The sessions come from "hundreds of real users" (Q-NA-20).
- **Agents.** Claude Code, Codex, OpenCode, Gemini CLI, Cursor, Copilot CLI, Pi and Factory Droid (Q-NA-19).
- **Content.** Tool inputs are kept in full and tool results are truncated to 10 KB (Q-NA-21). Commits are linked through checkpoints (Q-NA-18). Exit codes are not a separate field on the card. They appear in the result text, which is how the in-house R2 measurement reads them (known; `checks/swechat/rules.md`).
- **Consent, licence and size.** Developers opt in by installing Entire.io (Q-NA-18). The card counts 17,968 sessions (Q-NA-114). The dataset is gated (Q-NA-22) under ODC-BY (Q-NA-104), and its files total 47 GB (Q-NA-23).
- **R1–R5.** Already used for all five (known).

### 3. DataClaw exports (community, Hugging Face tag `dataclaw`)

- **Record.** One line per session in `conversations.jsonl`, with each user's own Claude Code, Codex and other histories. SWE-Together counted 32 such datasets with 2,228 raw sessions (Q-NA-24) (known).
- **Content depends on the exporter version.** The current README says tool calls are exported with "inputs, outputs" (Q-NA-25) (known). The best-known export (`peteromallet/dataclaw-peteromallet`: 549 sessions, 14 projects, last updated 2026-02-24; Q-NA-28) says "No tool outputs — only tool call inputs (summaries)" (Q-NA-29). Most of its sessions run Claude Opus 4.6 or 4.5 (Q-NA-120).
- **Consent.** The README's agent flow asks the user to confirm the scope and to review for PII before publishing (Q-NA-26). It warns that redaction "is NOT foolproof" (Q-NA-27). The card frames the export as "a performance art project" (Q-NA-30).
- **Licence and size.** That export is MIT (Q-NA-106), 82.6 MB (Q-NA-31). A curated index, `alexshengzhili/dataclaw-harbor-candidates`, lists 1.47k candidate sessions (Q-NA-32), MIT (Q-NA-107), 154 MB (Q-NA-108). It is the DataClaw source SWE-Together cites.
- **R1–R5.** Mixed. Exports without tool outputs cannot give test outcomes, so R2 fails on them. R1, R3, R4 and R5 depend on whether the inputs are full or summaries. You would have to check each donor dataset.

### 4. Pi agent sessions (pi-share-hf exports, and a compilation of 21 of them)

- **Record.** One `.jsonl` file per pi session. Entries include messages, "tool results", model changes and compaction summaries (Q-NA-34). SWE-Together counted 29 Pi-staging datasets with 2,397 raw sessions (Q-NA-33) (known).
- **Size.** The compilation `MaxDevv/real-pi-coding-agent-traces-sessions` has 1,291 sessions from 21 source datasets and 192,309 messages (Q-NA-36). They run from 2025-12-01 to 2026-06-18 (Q-NA-37), 778 MB in all (Q-NA-38). Its biggest source, `badlogicgames/pi-mono`, has 626 sessions (Q-NA-39) and is 225 MB (Q-NA-40).
- **Content.** Tool results include "Command output, file contents, compiler errors, test failures" (Q-NA-41). The models vary: kimi-k2.5, glm-5.1, qwen3-coder, gpt-5.x and others (Q-NA-42).
- **Users.** The count is not documented. "a small number of developers account for most sessions" (Q-NA-43).
- **Consent.** Uploaders publish their own sessions. pi-share-hf redacts secrets, scans with TruffleHog and runs an LLM review before upload (Q-NA-35). The pi-mono card says it is "best-effort redacted" (Q-NA-44).
- **Licence.** Each session keeps the licence of its source dataset (Q-NA-45). pi-mono's licence is "other" (Q-NA-109).
- **R1–R5.** Feasible: bash, edit and write calls with their outputs. The sample is small and dominated by a few developers working on pi itself.

### 5. Trace Commons (`trace-commons/agent-traces`, Hugging Face)

- **Record.** One raw, unmodified agent session file per donation, for Claude Code, Codex, Pi, Cursor or opencode. Content includes "tool calls, and command output" (Q-NA-46).
- **Consent.** Donors anonymise on their own machine (Q-NA-47) and confirm before a pull request is opened (Q-NA-48). A maintainer then reviews it (Q-NA-121). Folders exist for Cursor and opencode sessions among others (Q-NA-116).
- **Licence and size.** CC BY 4.0 for the compilation (Q-NA-49). Only 30 sessions, 127 MB (Q-NA-50).
- **R1–R5.** Feasible in format, too small to measure rates.

### 6. Agentic vibecoding traces (`saidutta69/agentic-vibecoding-traces`, one contributor)

- **Record.** A per-task segment of one person's sessions ("anonymized personal agentic coding traces"; Q-NA-51). There are 10,303 premium segments (Q-NA-52) covering 3.5 years and 50+ models (Q-NA-53), with about 194,000 tool calls "with inputs AND outputs" (Q-NA-54).
- **Agents.** opencode, Claude Code, Grok CLI and Manicode/Freebuff (Q-NA-55).
- **Terms.** Gated, with manual approval. Research and training use only, and no redistribution of the raw data (Q-NA-56). Licence tag MIT (Q-NA-111), 1.32 GB (Q-NA-57).
- **R1–R5.** Feasible in format. One person's habits, so rates would describe one user.

### 7. OpenHands feedback (All Hands AI, Hugging Face)

- **Record.** One OpenHands trajectory plus the user's thumbs-up or thumbs-down feedback: 275 examples, 60% positive and 40% negative (Q-NA-58). The steps include an "observation" field (Q-NA-61). The timestamps run from 2024-06-03 to 2024-12-01 (Q-NA-62), so the models are 2024 ones.
- **Consent.** Users chose to submit their feedback publicly (Q-NA-59) and could opt out before release (Q-NA-60).
- **Licence and size.** MIT (Q-NA-110), 114 MB (Q-NA-63).
- **R1–R5.** Feasible in format. Old and tiny, and selected by the feedback click.

### 8. FreeInference agentic trace (Harvard, Hugging Face)

- **Record.** One agent session per line, with its LLM requests and tool calls. 12,002 sessions from 267 accounts and 14 agent harnesses (Q-NA-64), collected through the FreeInference gateway from 2026-05-17 to 2026-09-05 (Q-NA-115).
- **Content.** "No message text is released" (Q-NA-65). Tool-call arguments keep their structure, with sensitive values replaced by typed placeholders (Q-NA-66). Each call records its outcome (Q-NA-67). Rare commands are replaced by placeholders (Q-NA-68).
- **Consent.** Not documented on the card.
- **Licence and size.** CC BY 4.0 (Q-NA-112), 8.93 GB (Q-NA-69).
- **R1–R5.** Partial at best. There are no file paths and no agent messages, so R2, R3 and R5 cannot run. R4 might run on command shapes with flags, but the placeholders may remove them. Not verified.

### 9. TraceLab (UW, arXiv 2606.30560v1) (known)

- **Record.** 4,265 Claude Code and Codex sessions from 43 developers over about eight months (Q-NA-70). The traces come from the authors' "own day-to-day use" (Q-NA-71).
- **Content.** Identifiers are pseudonymised, and user messages and tool inputs and outputs are dropped, keeping only their character counts (Q-NA-72).
- **Licence and download.** The dataset is CC BY 4.0 (Q-NA-73), released as a DuckDB file on GitHub (Q-NA-118).
- **R1–R5.** Not usable. Without tool inputs or outputs there are no paths, commands or results.

### 10. SpecStory exports committed to public repositories (no redistributed dataset)

- Tang et al. ("Programming by Chat", arXiv 2604.00436v1): 11,579 IDE sessions (Q-NA-124) from 1,300 repositories and 899 developers (Q-NA-74). They dropped 1,705 CLI-agent sessions (Q-NA-75). Raw session data are not released: "session data are excluded due to copyright and privacy" considerations (Q-NA-76).
- Tang et al. (misalignment, arXiv 2605.29442v1) (known): 14,789 sessions, 2,588 of them CLI (Q-NA-77). Raw traces are not redistributed. Episodes are released only from repositories with permissive licences (Q-NA-78).
- "From Conversation to Contribution" (arXiv 2607.05677v1): 13,360 sessions (Q-NA-79), linked to repository data that includes 120,489 CI and check records (Q-NA-80).
- **Collection and consent.** Developers committed the exports to public repositories themselves (Q-NA-119). No study releases the sessions, but the scraping scripts are in the replication packages.
- **R1–R5.** Unknown. SpecStory's Markdown format may or may not keep tool outputs; the papers don't document it.

### 11. Sets whose real-use status is doubtful

- **Hyperswitch traces (`archit11/claude_traces_hs`).** SWE-Together describes them as traces from a production payments codebase (Q-NA-81) (known). The card README is empty (Q-NA-82), and the rows start from a fixed task prompt, "You are working on the hyperswitch repository (Rust payment processing system)." (Q-NA-83). That looks like task-prompted runs, not a developer's own sessions, though this is my inference. 784 rows, 43.1 MB (Q-NA-84). Licence not documented.
- **Merged Claude traces (`nlile/misc-merged-claude-code-traces-v1`).** 32,133 deduplicated Claude API conversations (Q-NA-85), merged from 10 Hugging Face datasets that include the Hyperswitch traces. Deduplication was by prompt plus response (Q-NA-86). Some rows carry git diffs (Q-NA-117). 1.16 GB (Q-NA-113). Licence not documented.
- **Novita, 22 Claude Code sessions.** Collected to test speculative decoding (Q-NA-87), building demo apps such as snake (Q-NA-88). Staged by a vendor, not ordinary work.

### 12. Pull-request datasets with no sessions

- **AIDev (known).** v5 has 7.6M agent pull requests up to 2026-03-31 (Q-NA-89). Commit details and diffs are only in the popular-repository subset (Q-NA-90). CC BY 4.0 (Q-NA-105), 22.4 GB (Q-NA-91). There are no sessions. Its Copilot pull requests could in principle be matched to AgentLogs sessions by repository and pull-request number; I have not tested this.
- **Agents in the Wild (LogicStar and ETH, dashboard).** It tracks all agent pull requests since 2025-05-15 (Q-NA-92). Its last snapshot is on Zenodo (Q-NA-93). It warns against reading merge rates as agent quality (Q-NA-94). No sessions; licence not documented on the page.

### 13. Real-use telemetry that is not released

- **GitHub Copilot coding agent (Microsoft, arXiv 2608.00101v1) (known).** 3.2M users and 13M sessions (Q-NA-95). The authors "plan to release sanitized traces" (Q-NA-96). Not found released.
- **OpenAI Codex (arXiv 2606.26959v1).** Aggregated, classifier-derived insights only, without researchers reading the messages (Q-NA-97). No release.

### 14. Benchmarks derived from real sessions, and non-session data

- **SWE-Together (known).** Turns 109 of 11,260 real sessions into executable tasks (0.97%; Q-NA-98). SWE-WhatIf (known, C-4771) reuses 89 of them. These are tasks, not session logs.
- **cline-bench.** Tasks "derived from [actual Cline user sessions]" (Q-NA-99), shipped as containers with a broken initial state (Q-NA-100). No sessions are released.
- **GHAgentCI (arXiv 2611.15522v1).** CI workflow-file histories that invoke agents (Q-NA-101). No sessions.

### 15. Discovery

- Hugging Face renders Claude Code, Codex, Pi, Hermes and Factory Droid session files natively (Q-NA-102) and tags them as traces. That is how DataClaw, Pi and Trace Commons sets are found. The docs warn that such files can contain secrets and personal data (Q-NA-103). I did not count the tagged datasets; most are single-user exports.

## Closing table

| Dataset | Record | Sessions / users | Agents / models | Tool calls | Command outputs | Exit codes | Linked commits | Collection / consent | Licence / terms | Download / size | R1–R5 rerun | Quote IDs |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| AgentLogs v2 | Log entry of a cloud-agent run; "session" = turn | 635,886 sessions, 363,624 tasks; developers not documented (Q-NA-1, 4, 14) | Mostly Copilot cloud agent; Claude 56.4%, GPT 17.5% (Q-NA-5, 6, 7) | Yes, with arguments and results (Q-NA-3, 8) | Yes (Q-NA-3, 9) | Optional telemetry field (Q-NA-13) | No commit table; PR, timeline SHAs, workflow run (Q-NA-1, 10) | Scraped from an undocumented API, no opt-in (Q-NA-2, 15, 122) | CC BY 4.0 (Q-NA-16) | Hugging Face Parquet, 64.9 GB (Q-NA-14, 123) | Likely all five (assessment); one agent in a sandbox | Q-NA-1 to 16, 122, 123 |
| SWE-chat (known) | Transcript row, session | 17,968 sessions, 700+ repos, hundreds of users (Q-NA-114, 17, 20) | 8 agents (Q-NA-19) | Yes (Q-NA-21) | Yes, 10 KB cap (Q-NA-21) | In result text, not documented as a field | Yes, via checkpoints (Q-NA-18) | Opt-in via Entire.io (Q-NA-18) | ODC-BY, gated (Q-NA-104, 22) | Hugging Face, 47 GB (Q-NA-23) | Yes (done in-house) | Q-NA-17 to 23, 104, 114 |
| DataClaw exports | Session line in conversations.jsonl | 2,228 sessions in 32 sets (SWE-Together); one set 549 sessions, 14 projects (Q-NA-24, 28) | Claude Code, Codex (Q-NA-25, 28) | Yes (Q-NA-25) | Version-dependent: none in the best-known set (Q-NA-29) | not documented | not documented | Self-export with confirmation and review (Q-NA-26, 27) | MIT on the sets read (Q-NA-106, 107) | Per-user Hugging Face sets, e.g. 82.6 MB (Q-NA-31) | Only sets with outputs; R2 not on others | Q-NA-24 to 32, 106 to 108, 120 |
| Pi sessions (compilation) | One pi session file | 1,291 sessions in 21 sets; few developers (Q-NA-36, 43) | pi; kimi, glm, qwen, gpt (Q-NA-42) | Yes (Q-NA-34, 41) | Yes, incl. test failures (Q-NA-41) | not documented | not documented | Self-publish, redaction and LLM review (Q-NA-35, 44) | Per source dataset; pi-mono "other" (Q-NA-109, 45) | Hugging Face, 778 MB (Q-NA-38) | Yes in format; small, few users | Q-NA-33 to 45, 109 |
| Trace Commons | Raw session file | 30 sessions (Q-NA-50) | Claude Code, Codex, Pi, Cursor, opencode (Q-NA-116) | Yes (Q-NA-46) | Yes (Q-NA-46) | not documented | not documented | Donor anonymises and confirms; maintainer review (Q-NA-47, 48, 121) | CC BY 4.0 (Q-NA-49) | Hugging Face, 127 MB (Q-NA-50) | Format yes; too small | Q-NA-46 to 50, 116, 121 |
| Agentic vibecoding traces | Per-task segment | 10,303 segments; one person (Q-NA-51, 52) | 4 CLI agents, 50+ models (Q-NA-53, 55) | Yes (Q-NA-54) | Yes (Q-NA-54) | not documented | not documented | Personal export (Q-NA-51) | Gated; no redistribution; MIT tag (Q-NA-56, 111) | Hugging Face, 1.32 GB (Q-NA-57) | Format yes; one user | Q-NA-51 to 57, 111 |
| OpenHands feedback | Trajectory plus feedback | 275 (Q-NA-58) | OpenHands, 2024 models (Q-NA-62) | Yes (Q-NA-61) | Observations (Q-NA-61) | not documented | not documented | Public feedback, opt-out (Q-NA-59, 60) | MIT (Q-NA-110) | Hugging Face, 114 MB (Q-NA-63) | Format yes; old, tiny | Q-NA-58 to 63, 110 |
| FreeInference trace | Session of LLM requests | 12,002 sessions, 267 accounts (Q-NA-64) | 14 harnesses (Q-NA-64) | Shapes with placeholders (Q-NA-66) | No text; outcome only (Q-NA-65, 67) | Outcome field (Q-NA-67) | not documented | Gateway traffic (Q-NA-115); consent not documented | CC BY 4.0 (Q-NA-112) | Hugging Face, 8.93 GB (Q-NA-69) | Partial at most (R4 maybe) | Q-NA-64 to 69, 112, 115 |
| TraceLab (known) | LLM round | 4,265 sessions, 43 developers (Q-NA-70) | Claude Code, Codex (Q-NA-70) | Counts only (Q-NA-72) | No (Q-NA-72) | No | No | Authors' own use (Q-NA-71) | CC BY 4.0 (Q-NA-73) | GitHub release DuckDB (Q-NA-118) | No | Q-NA-70 to 73, 118 |
| SpecStory corpora | Markdown chat export | 11,579 IDE sessions, 899 developers; 14,789 sessions; 13,360 sessions (Q-NA-124, 74, 77, 79) |  | not documented | not documented | not documented | Repo data incl. CI records (Q-NA-80) | Developers committed exports publicly (Q-NA-119) | Not redistributed (Q-NA-76, 78) | Re-scrape only | Unknown | Q-NA-74 to 80, 119, 124 |
| Hyperswitch / merged Claude traces | Prompt-to-diff row / conversation | 784 rows; 32,133 conversations (Q-NA-81, 85) |  |  | not documented | not documented | Git diff column (Q-NA-117) | Not documented; looks task-prompted (Q-NA-82, 83) | not documented | 43.1 MB; 1.16 GB (Q-NA-84, 113) | Doubtful real use | Q-NA-81 to 86, 113, 117 |
| AIDev v5 (known) | Pull request | 7.6M PRs (Q-NA-89) |  | No | No | No | Yes, popular subset (Q-NA-90) |  | CC BY 4.0 (Q-NA-105) | Hugging Face, 22.4 GB (Q-NA-91) | No sessions | Q-NA-89 to 91, 105 |
| Agents in the Wild | Pull request | All agent PRs since 2025-05-15 (Q-NA-92) |  | No | No | No | not documented |  | not documented | Zenodo snapshot (Q-NA-93) | No sessions | Q-NA-92 to 94 |
| Copilot production / Codex usage | Telemetry | 13M sessions, 3.2M users (Q-NA-95); Codex not stated | Copilot; Codex | Not released | Not released | Not released | Not released | Vendor telemetry (Q-NA-95, 97) | Not released (Q-NA-96, 97) | not found | No | Q-NA-95 to 97 |
| SWE-Together, cline-bench, GHAgentCI | Task or workflow file | 109 tasks of 11,260 sessions (Q-NA-98) |  | Tasks only | No | No | No | Derived from sessions or mined (Q-NA-98, 99, 101) | not documented |  | No (benchmark or config data) | Q-NA-98 to 101 |

## What this means

- AgentLogs is the only public dataset at SWE-chat's scale or larger with full tool inputs and results from real work (Q-NA-1, Q-NA-3). It differs from SWE-chat in three ways: one agent (Copilot's cloud agent) in a cloud sandbox, unit "session" = one turn, and no opt-in by the developers (Q-NA-2, Q-NA-4, Q-NA-5).
- Every other real-use set with tool outputs is small or narrow: hundreds to about 1,300 sessions from a few developers (Pi, OpenHands feedback, Trace Commons), or one person (vibecoding traces) (Q-NA-36, Q-NA-43, Q-NA-50, Q-NA-51, Q-NA-58).
- The large telemetry sets drop exactly what the rules need. TraceLab, FreeInference and the Copilot and Codex studies keep counts, timings or placeholders, not paths, outputs or messages (Q-NA-65, Q-NA-72, Q-NA-96, Q-NA-97).
- "DataClaw" is not one dataset. The best-known export has no tool outputs while the current tool exports them, so each donor set has to be checked (Q-NA-25, Q-NA-29).
- Not found: a released dataset from Cursor, Aider or Cline sessions, or vendor-released Claude Code telemetry. SpecStory corpora exist only as scrape scripts (Q-NA-76, Q-NA-78).

## Quote table

| Q-NA-1 | AgentLogs v2 size | AgentLogs comprises 363,624 tasks and 635,886 sessions, each session an execution of the agent, in 40,565 popular public repositories, with 75,631,136 log entries | arxiv.org_html_2608.29204v2 | https://arxiv.org/html/2608.29204v2 |
| Q-NA-2 | No opt-in | which allowed us to collect them without requiring any opt-in from developers | arxiv.org_html_2608.29204v2 | https://arxiv.org/html/2608.29204v2 |
| Q-NA-3 | Log content | A session log contains the prompt, the agent’s reasoning text, every tool call with its arguments and result, and the token usage of each step. | arxiv.org_html_2608.29204v2 | https://arxiv.org/html/2608.29204v2 |
| Q-NA-4 | AgentLogs session is a turn | A turn or prompt in that conversation is what we refer to as a session. | arxiv.org_html_2608.29204v2 | https://arxiv.org/html/2608.29204v2 |
| Q-NA-5 | Mostly Copilot | although nearly all collected sessions are the Copilot cloud agent | arxiv.org_html_2608.29204v2 | https://arxiv.org/html/2608.29204v2 |
| Q-NA-6 | Agent shares | Of 554,496 workflow runs, 98.8% are copilot-swe-agent , 0.8% anthropic-code-agent , and 0.2% openai-code-agent | arxiv.org_html_2608.29204v2 | https://arxiv.org/html/2608.29204v2 |
| Q-NA-7 | Model shares | Claude accounts for 56.4% of sessions and GPT for 17.5% | arxiv.org_html_2608.29204v2 | https://arxiv.org/html/2608.29204v2 |
| Q-NA-8 | Tool-call count | AgentLogs contains 28,487,431 tool calls, for an average of 45.6 calls per session with a non-empty log. | arxiv.org_html_2608.29204v2 | https://arxiv.org/html/2608.29204v2 |
| Q-NA-9 | Shell share | together with shell interaction (e.g. bash and read_bash ; 37.4%) | arxiv.org_html_2608.29204v2 | https://arxiv.org/html/2608.29204v2 |
| Q-NA-10 | No commit table | Commits are not collected, and timeline events are not tied to sessions or log entries. | arxiv.org_html_2608.29204v2 | https://arxiv.org/html/2608.29204v2 |
| Q-NA-11 | All outcomes kept | Sessions are included regardless of outcome, including those that ended in an error or whose pull request was never merged. | arxiv.org_html_2608.29204v2 | https://arxiv.org/html/2608.29204v2 |
| Q-NA-12 | Tests run in shell | run shell commands such as tests and git | arxiv.org_html_2608.29204v2 | https://arxiv.org/html/2608.29204v2 |
| Q-NA-13 | Exit-code field | exit_code | raw.githubusercontent.com_risenlab_agentlogs_main_docs_schema_agent_session_log_entry.md | https://raw.githubusercontent.com/risenlab/agentlogs/main/docs/schema/agent_session_log_entry.md |
| Q-NA-14 | Users table and size | Users 857,428 211.5 MB users Users, organizations, and bots related to the other tables (incl. GitHub ID, login slug, creation date). Total 89,292,687 64.9 GB | arxiv.org_html_2608.29204v2 | https://arxiv.org/html/2608.29204v2 |
| Q-NA-15 | Undocumented API | tasks and sessions were fetched from an undocumented endpoint of the GitHub Copilot API | arxiv.org_html_2608.29204v2 | https://arxiv.org/html/2608.29204v2 |
| Q-NA-16 | AgentLogs licence | License: cc-by-4.0 | huggingface.co_datasets_risenlab_agentlogs | https://huggingface.co/datasets/risenlab/agentlogs |
| Q-NA-17 | SWE-chat size | As of September 2026, SWE-chat contains 11.6 million logged events from 700+ repositories, including 229,000+ user prompts and 2 million tool calls. | arxiv.org_pdf_2604.20779v2 | https://arxiv.org/pdf/2604.20779v2 |
| Q-NA-18 | SWE-chat opt-in and commits | Developers opt in via installing Entire.io, an open-source tool that automatically logs coding agent sessions and links them to code commits with line-level human vs. agent attribution. | arxiv.org_pdf_2604.20779v2 | https://arxiv.org/pdf/2604.20779v2 |
| Q-NA-19 | SWE-chat agents | for various coding agents (Claude Code, OpenAI Codex, OpenCode, Gemini CLI, Cursor, GitHub Copilot CLI, Pi, and Factory Droid) | arxiv.org_pdf_2604.20779v2 | https://arxiv.org/pdf/2604.20779v2 |
| Q-NA-20 | SWE-chat users | collected from hundreds of real users | arxiv.org_pdf_2604.20779v2 | https://arxiv.org/pdf/2604.20779v2 |
| Q-NA-21 | Tool results truncated | Prompt text, response text, thinking text, tool input JSON, or result text (truncated to 10KB for tool_result) | huggingface.co_datasets_SALT_NLP_SWE_chat | https://huggingface.co/datasets/SALT-NLP/SWE-chat |
| Q-NA-22 | SWE-chat gated | This repository is publicly accessible, but you have to accept the conditions to access its files and content | huggingface.co_datasets_SALT_NLP_SWE_chat | https://huggingface.co/datasets/SALT-NLP/SWE-chat |
| Q-NA-23 | SWE-chat size | Total file size: 47 GB | huggingface.co_datasets_SALT_NLP_SWE_chat | https://huggingface.co/datasets/SALT-NLP/SWE-chat |
| Q-NA-24 | DataClaw in SWE-Together | DataClaw (DataClaw Community, 2026) 32 community-contributed datasets 2,228 29 | arxiv.org_pdf_2606.29957v1 | https://arxiv.org/pdf/2606.29957v1 |
| Q-NA-25 | DataClaw exports outputs now | Tool calls - Tool name, inputs, outputs | raw.githubusercontent.com_peteromallet_dataclaw_main_README.md | https://raw.githubusercontent.com/peteromallet/dataclaw/main/README.md |
| Q-NA-26 | DataClaw confirmation | Do not export until source scope is explicitly confirmed. | raw.githubusercontent.com_peteromallet_dataclaw_main_README.md | https://raw.githubusercontent.com/peteromallet/dataclaw/main/README.md |
| Q-NA-27 | Redaction not foolproof | This is NOT foolproof. | raw.githubusercontent.com_peteromallet_dataclaw_main_README.md | https://raw.githubusercontent.com/peteromallet/dataclaw/main/README.md |
| Q-NA-28 | DataClaw export stats | Sessions 549 Projects 14 Input tokens 15.1B Output tokens 4.6M Last updated 2026-02-24 | huggingface.co_datasets_peteromallet_dataclaw_peteromallet | https://huggingface.co/datasets/peteromallet/dataclaw-peteromallet |
| Q-NA-29 | No tool outputs in that export | No tool outputs — only tool call inputs (summaries) | huggingface.co_datasets_peteromallet_dataclaw_peteromallet | https://huggingface.co/datasets/peteromallet/dataclaw-peteromallet |
| Q-NA-30 | Performance art framing | This is a performance art project. | huggingface.co_datasets_peteromallet_dataclaw_peteromallet | https://huggingface.co/datasets/peteromallet/dataclaw-peteromallet |
| Q-NA-31 | DataClaw export size | Total file size: 82.6 MB | huggingface.co_datasets_peteromallet_dataclaw_peteromallet | https://huggingface.co/datasets/peteromallet/dataclaw-peteromallet |
| Q-NA-32 | Harbor candidates rows | train · 1.47k rows | huggingface.co_datasets_alexshengzhili_dataclaw_harbor_candidates | https://huggingface.co/datasets/alexshengzhili/dataclaw-harbor-candidates |
| Q-NA-33 | Pi-staging in SWE-Together | Pi-staging (Zechner, 2026) 29 datasets from the Pi staging 2,397 23 | arxiv.org_pdf_2606.29957v1 | https://arxiv.org/pdf/2606.29957v1 |
| Q-NA-34 | Pi session content | Entries include session headers, user and assistant messages, tool results, model changes, thinking level changes, compaction summaries, branch summaries, and custom extension data. | huggingface.co_datasets_badlogicgames_pi_mono | https://huggingface.co/datasets/badlogicgames/pi-mono |
| Q-NA-35 | pi-share-hf review | running LLM review on the remaining sessions | raw.githubusercontent.com_badlogic_pi_share_hf_main_README.md | https://raw.githubusercontent.com/badlogic/pi-share-hf/main/README.md |
| Q-NA-36 | Pi compilation size | Total sessions 1,291 Source datasets 21 Total messages / turns 192,309 | huggingface.co_datasets_MaxDevv_real_pi_coding_agent_traces_sessions | https://huggingface.co/datasets/MaxDevv/real-pi-coding-agent-traces-sessions |
| Q-NA-37 | Pi date range | Date range of sessions 2025-12-01 → 2026-06-18 | huggingface.co_datasets_MaxDevv_real_pi_coding_agent_traces_sessions | https://huggingface.co/datasets/MaxDevv/real-pi-coding-agent-traces-sessions |
| Q-NA-38 | Pi compilation file size | Total file size: 778 MB | huggingface.co_datasets_MaxDevv_real_pi_coding_agent_traces_sessions | https://huggingface.co/datasets/MaxDevv/real-pi-coding-agent-traces-sessions |
| Q-NA-39 | pi-mono sessions | badlogicgames/pi-mono 626 | huggingface.co_datasets_MaxDevv_real_pi_coding_agent_traces_sessions | https://huggingface.co/datasets/MaxDevv/real-pi-coding-agent-traces-sessions |
| Q-NA-40 | pi-mono size | Total file size: 225 MB | huggingface.co_datasets_badlogicgames_pi_mono | https://huggingface.co/datasets/badlogicgames/pi-mono |
| Q-NA-41 | Pi tool results | Command output, file contents, compiler errors, test failures | huggingface.co_datasets_MaxDevv_real_pi_coding_agent_traces_sessions | https://huggingface.co/datasets/MaxDevv/real-pi-coding-agent-traces-sessions |
| Q-NA-42 | Pi models | kimi-k2.5, glm-5.1, qwen3-coder, gpt-5.x, and others | huggingface.co_datasets_MaxDevv_real_pi_coding_agent_traces_sessions | https://huggingface.co/datasets/MaxDevv/real-pi-coding-agent-traces-sessions |
| Q-NA-43 | Few developers | a small number of developers account for most sessions | huggingface.co_datasets_MaxDevv_real_pi_coding_agent_traces_sessions | https://huggingface.co/datasets/MaxDevv/real-pi-coding-agent-traces-sessions |
| Q-NA-44 | Best-effort redaction | This dataset is best-effort redacted. | huggingface.co_datasets_badlogicgames_pi_mono | https://huggingface.co/datasets/badlogicgames/pi-mono |
| Q-NA-45 | Per-source licence | This is a compilation; each session remains under the license of its source dataset. | huggingface.co_datasets_MaxDevv_real_pi_coding_agent_traces_sessions | https://huggingface.co/datasets/MaxDevv/real-pi-coding-agent-traces-sessions |
| Q-NA-46 | Trace Commons content | including prompts, model responses, tool calls, and command output | huggingface.co_datasets_trace_commons_agent_traces | https://huggingface.co/datasets/trace-commons/agent-traces |
| Q-NA-47 | Local anonymisation | anonymized on the contributor's own machine before upload | huggingface.co_datasets_trace_commons_agent_traces | https://huggingface.co/datasets/trace-commons/agent-traces |
| Q-NA-48 | Explicit confirmation | Only after explicit confirmation, opens a pull request | huggingface.co_datasets_trace_commons_agent_traces | https://huggingface.co/datasets/trace-commons/agent-traces |
| Q-NA-49 | Trace Commons licence | is released under CC-BY-4.0 | huggingface.co_datasets_trace_commons_agent_traces | https://huggingface.co/datasets/trace-commons/agent-traces |
| Q-NA-50 | Trace Commons size | Total file size: 127 MB | huggingface.co_datasets_trace_commons_agent_traces | https://huggingface.co/datasets/trace-commons/agent-traces |
| Q-NA-51 | One person's traces | This dataset contains anonymized personal agentic coding traces. | huggingface.co_datasets_saidutta69_agentic_vibecoding_traces | https://huggingface.co/datasets/saidutta69/agentic-vibecoding-traces |
| Q-NA-52 | Segment count | Premium Segments 10,303 | huggingface.co_datasets_saidutta69_agentic_vibecoding_traces | https://huggingface.co/datasets/saidutta69/agentic-vibecoding-traces |
| Q-NA-53 | Span and models | 3.5 years of real agentic coding sessions across 4 CLI agents and 50+ teacher models | huggingface.co_datasets_saidutta69_agentic_vibecoding_traces | https://huggingface.co/datasets/saidutta69/agentic-vibecoding-traces |
| Q-NA-54 | Tool calls with outputs | ~194,000 (with inputs AND outputs) | huggingface.co_datasets_saidutta69_agentic_vibecoding_traces | https://huggingface.co/datasets/saidutta69/agentic-vibecoding-traces |
| Q-NA-55 | Agents | 4 (opencode, Claude Code, Grok CLI, Manicode/Freebuff) | huggingface.co_datasets_saidutta69_agentic_vibecoding_traces | https://huggingface.co/datasets/saidutta69/agentic-vibecoding-traces |
| Q-NA-56 | Gated terms | By requesting access you agree to use it for research and model training only, not to attempt re-identification of the contributor, and not to redistribute the raw data. | huggingface.co_datasets_saidutta69_agentic_vibecoding_traces | https://huggingface.co/datasets/saidutta69/agentic-vibecoding-traces |
| Q-NA-57 | Size | Total file size: 1.32 GB | huggingface.co_datasets_saidutta69_agentic_vibecoding_traces | https://huggingface.co/datasets/saidutta69/agentic-vibecoding-traces |
| Q-NA-58 | OpenHands feedback size | The dataset currently contains 275 examples of user interactions (60% positive feedback and 40% negative), with a total size of approximately 310MB. | huggingface.co_datasets_OpenHands_openhands_feedback | https://huggingface.co/datasets/OpenHands/openhands-feedback |
| Q-NA-59 | Public or private choice | When users provide feedback through the OpenHands interface (via thumbs-up/thumbs-down buttons), they can choose to submit their feedback either publicly or privately. | huggingface.co_datasets_OpenHands_openhands_feedback | https://huggingface.co/datasets/OpenHands/openhands-feedback |
| Q-NA-60 | Opt-out | Users who contributed public feedback were given the opportunity to opt out before release | huggingface.co_datasets_OpenHands_openhands_feedback | https://huggingface.co/datasets/OpenHands/openhands-feedback |
| Q-NA-61 | Observations kept | observation : System observations | huggingface.co_datasets_OpenHands_openhands_feedback | https://huggingface.co/datasets/OpenHands/openhands-feedback |
| Q-NA-62 | Date range | 2024-06-03 23:50:08 2024-12-01 18:50:35 | huggingface.co_datasets_OpenHands_openhands_feedback | https://huggingface.co/datasets/OpenHands/openhands-feedback |
| Q-NA-63 | OpenHands file size | Total file size: 114 MB | huggingface.co_datasets_OpenHands_openhands_feedback | https://huggingface.co/datasets/OpenHands/openhands-feedback |
| Q-NA-64 | FreeInference size | 12,002 agent sessions from 267 accounts and 14 agent harnesses, with 1,186,582 LLM requests and 1,213,347 tool calls | huggingface.co_datasets_harvardMadsys_freeinference_agentic_trace | https://huggingface.co/datasets/harvardMadsys/freeinference_agentic_trace |
| Q-NA-65 | No message text | No message text is released. | huggingface.co_datasets_harvardMadsys_freeinference_agentic_trace | https://huggingface.co/datasets/harvardMadsys/freeinference_agentic_trace |
| Q-NA-66 | Argument placeholders | Arguments preserve their structure while sensitive | huggingface.co_datasets_harvardMadsys_freeinference_agentic_trace | https://huggingface.co/datasets/harvardMadsys/freeinference_agentic_trace |
| Q-NA-67 | Tool outcome | Tool outcome and the gap until the next LLM request. | huggingface.co_datasets_harvardMadsys_freeinference_agentic_trace | https://huggingface.co/datasets/harvardMadsys/freeinference_agentic_trace |
| Q-NA-68 | Rare commands replaced | Rare tool names and commands used by fewer than 3 accounts are replaced with other or typed placeholders. | huggingface.co_datasets_harvardMadsys_freeinference_agentic_trace | https://huggingface.co/datasets/harvardMadsys/freeinference_agentic_trace |
| Q-NA-69 | FreeInference size on disk | Total file size: 8.93 GB | huggingface.co_datasets_harvardMadsys_freeinference_agentic_trace | https://huggingface.co/datasets/harvardMadsys/freeinference_agentic_trace |
| Q-NA-70 | TraceLab scope | collected from 43 developers over roughly eight months and spanning both Claude Code and Codex across more than 20 model versions | arxiv.org_html_2606.30560v1 | https://arxiv.org/html/2606.30560v1 |
| Q-NA-71 | TraceLab own use | from our own day-to-day use of Claude Code and Codex | arxiv.org_html_2606.30560v1 | https://arxiv.org/html/2606.30560v1 |
| Q-NA-72 | TraceLab drops tool text | drop the raw user messages and tool input/output text, keeping only their character counts | arxiv.org_html_2606.30560v1 | https://arxiv.org/html/2606.30560v1 |
| Q-NA-73 | TraceLab licence | Dataset: CC BY 4.0 | raw.githubusercontent.com_uw_syfi_TraceLab_main_README.md | https://raw.githubusercontent.com/uw-syfi/TraceLab/main/README.md |
| Q-NA-74 | Programming by Chat scope | from 1,300 unique repositories, involving 899 developers | arxiv.org_pdf_2604.00436v1 | https://arxiv.org/pdf/2604.00436v1 |
| Q-NA-75 | CLI sessions dropped | Our initial collection included 1,705 sessions | arxiv.org_pdf_2604.00436v1 | https://arxiv.org/pdf/2604.00436v1 |
| Q-NA-76 | Raw sessions not released | session data are excluded due to copyright and privacy | arxiv.org_pdf_2604.00436v1 | https://arxiv.org/pdf/2604.00436v1 |
| Q-NA-77 | Misalignment study SpecStory count | This yielded 14,789 sessions (2,588 CLI) across 1,441 repositories. | arxiv.org_html_2605.29442v1 | https://arxiv.org/html/2605.29442v1 |
| Q-NA-78 | Not redistributed | Raw chat traces are not redistributed; only episodes from repositories whose licenses explicitly permit redistribution (e.g., MIT, Apache-2.0) are released | arxiv.org_html_2605.29442v1 | https://arxiv.org/html/2605.29442v1 |
| Q-NA-79 | Vibe-coding OSS sessions | we collected 13,360 AI conversation sessions | arxiv.org_pdf_2607.05677v1 | https://arxiv.org/pdf/2607.05677v1 |
| Q-NA-80 | CI records linked | 120,489 CI/check records | arxiv.org_pdf_2607.05677v1 | https://arxiv.org/pdf/2607.05677v1 |
| Q-NA-81 | Hyperswitch in SWE-Together | Hyperswitch (Archit11, 2026) Traces from a production payments 784 9 | arxiv.org_pdf_2606.29957v1 | https://arxiv.org/pdf/2606.29957v1 |
| Q-NA-82 | Empty card | README.md exists but content is empty. | huggingface.co_datasets_archit11_claude_traces_hs | https://huggingface.co/datasets/archit11/claude_traces_hs |
| Q-NA-83 | Fixed task prompt | You are working on the hyperswitch repository (Rust payment processing system). | huggingface.co_datasets_archit11_claude_traces_hs | https://huggingface.co/datasets/archit11/claude_traces_hs |
| Q-NA-84 | Hyperswitch size | Total file size: 43.1 MB | huggingface.co_datasets_archit11_claude_traces_hs | https://huggingface.co/datasets/archit11/claude_traces_hs |
| Q-NA-85 | Merged Claude traces | A unified dataset of 32,133 deduplicated Claude API conversation traces focused on software engineering and code generation tasks. | huggingface.co_datasets_nlile_misc_merged_claude_code_traces_v1 | https://huggingface.co/datasets/nlile/misc-merged-claude-code-traces-v1 |
| Q-NA-86 | Deduplication unit | After deduplication (by content hash of user prompt + assistant response), 32,133 unique conversations remain. | huggingface.co_datasets_nlile_misc_merged_claude_code_traces_v1 | https://huggingface.co/datasets/nlile/misc-merged-claude-code-traces-v1 |
| Q-NA-87 | Novita purpose | To validate Suffix Decoding's applicability in Agentic Coding scenarios, we collected 22 complete Claude Code session recordings. | huggingface.co_datasets_novita_agentic_code_dataset_22 | https://huggingface.co/datasets/novita/agentic_code_dataset_22 |
| Q-NA-88 | Demo app tasks | Game (snake) | huggingface.co_datasets_novita_agentic_code_dataset_22 | https://huggingface.co/datasets/novita/agentic_code_dataset_22 |
| Q-NA-89 | AIDev v5 | This is AIDev v5 (AIDev-7.6M, cutoff date of March 31, 2026). | huggingface.co_datasets_hao_li_AIDev | https://huggingface.co/datasets/hao-li/AIDev |
| Q-NA-90 | AIDev commit tables | pr_commits & pr_commit_details : Commit metadata, diffs, file-level changes, patch. | huggingface.co_datasets_hao_li_AIDev | https://huggingface.co/datasets/hao-li/AIDev |
| Q-NA-91 | AIDev size | Total file size: 22.4 GB | huggingface.co_datasets_hao_li_AIDev | https://huggingface.co/datasets/hao-li/AIDev |
| Q-NA-92 | Agents in the Wild coverage | We have been tracking all pull requests created since 2025-05-15 | insights.logicstar.ai_ | https://insights.logicstar.ai/ |
| Q-NA-93 | Zenodo snapshot | 2025-11-12 : 10.5281/zenodo.17594328 | insights.logicstar.ai_ | https://insights.logicstar.ai/ |
| Q-NA-94 | Merge-rate caution | one should be very cautious when using merge rates as an indicator of agent quality | insights.logicstar.ai_ | https://insights.logicstar.ai/ |
| Q-NA-95 | Copilot telemetry scale | 3.2M users, 13M sessions, 761M LLM calls, and 95T tokens. | arxiv.org_pdf_2608.00101v1 | https://arxiv.org/pdf/2608.00101v1 |
| Q-NA-96 | Release only planned | We plan to release sanitized traces | arxiv.org_pdf_2608.00101v1 | https://arxiv.org/pdf/2608.00101v1 |
| Q-NA-97 | Codex aggregates only | using automated classifiers to extract aggregated and anonymized insights about AI usage without researchers reading the underlying messages themselves | arxiv.org_pdf_2606.26959v1 | https://arxiv.org/pdf/2606.26959v1 |
| Q-NA-98 | SWE-Together conversion | 109/11,260 sessions pass the filters and are converted into executable tasks, a conversion rate of 0.97% | arxiv.org_pdf_2606.29957v1 | https://arxiv.org/pdf/2606.29957v1 |
| Q-NA-99 | cline-bench source | Real-world coding benchmarks derived from [actual Cline user sessions] | raw.githubusercontent.com_cline_cline_bench_main_README.md | https://raw.githubusercontent.com/cline/cline-bench/main/README.md |
| Q-NA-100 | cline-bench tasks | Container with broken initial state | raw.githubusercontent.com_cline_cline_bench_main_README.md | https://raw.githubusercontent.com/cline/cline-bench/main/README.md |
| Q-NA-101 | GHAgentCI scope | We present GHAgentCI, a dataset of 15K+ | arxiv.org_pdf_2611.15522v1 | https://arxiv.org/pdf/2611.15522v1 |
| Q-NA-102 | Hub renders traces | Agent traces from Claude Code, Codex, Pi, Hermes Agent, and Factory Droid are natively supported on the Hugging Face Hub. | huggingface.co_docs_hub_agent_traces | https://huggingface.co/docs/hub/agent-traces |
| Q-NA-103 | Traces carry secrets | Trace files can include prompts, tool inputs, command output, local paths, screenshots, secrets, private code, and personal data. | huggingface.co_docs_hub_agent_traces | https://huggingface.co/docs/hub/agent-traces |
| Q-NA-104 | SWE-chat licence | License: odc-by | huggingface.co_datasets_SALT_NLP_SWE_chat | https://huggingface.co/datasets/SALT-NLP/SWE-chat |
| Q-NA-105 | AIDev licence | License: cc-by-4.0 | huggingface.co_datasets_hao_li_AIDev | https://huggingface.co/datasets/hao-li/AIDev |
| Q-NA-106 | DataClaw export licence | License: mit | huggingface.co_datasets_peteromallet_dataclaw_peteromallet | https://huggingface.co/datasets/peteromallet/dataclaw-peteromallet |
| Q-NA-107 | Harbor candidates licence | License: mit | huggingface.co_datasets_alexshengzhili_dataclaw_harbor_candidates | https://huggingface.co/datasets/alexshengzhili/dataclaw-harbor-candidates |
| Q-NA-108 | Harbor candidates size | Total file size: 154 MB | huggingface.co_datasets_alexshengzhili_dataclaw_harbor_candidates | https://huggingface.co/datasets/alexshengzhili/dataclaw-harbor-candidates |
| Q-NA-109 | pi-mono licence | License: other | huggingface.co_datasets_badlogicgames_pi_mono | https://huggingface.co/datasets/badlogicgames/pi-mono |
| Q-NA-110 | OpenHands licence | License: mit | huggingface.co_datasets_OpenHands_openhands_feedback | https://huggingface.co/datasets/OpenHands/openhands-feedback |
| Q-NA-111 | Vibecoding licence tag | License: mit | huggingface.co_datasets_saidutta69_agentic_vibecoding_traces | https://huggingface.co/datasets/saidutta69/agentic-vibecoding-traces |
| Q-NA-112 | FreeInference licence | License: cc-by-4.0 | huggingface.co_datasets_harvardMadsys_freeinference_agentic_trace | https://huggingface.co/datasets/harvardMadsys/freeinference_agentic_trace |
| Q-NA-113 | Merged traces size | Total file size: 1.16 GB | huggingface.co_datasets_nlile_misc_merged_claude_code_traces_v1 | https://huggingface.co/datasets/nlile/misc-merged-claude-code-traces-v1 |
| Q-NA-114 | SWE-chat session count | sessions 17,968 | huggingface.co_datasets_SALT_NLP_SWE_chat | https://huggingface.co/datasets/SALT-NLP/SWE-chat |
| Q-NA-115 | FreeInference period | This dataset contains 16 weeks (2026-05-17 to 2026-09-05) of coding and assistant agents interacting with LLMs through the FreeInference gateway | huggingface.co_datasets_harvardMadsys_freeinference_agentic_trace | https://huggingface.co/datasets/harvardMadsys/freeinference_agentic_trace |
| Q-NA-116 | Trace Commons harness folders | sessions/cursor/<file>.jsonl | huggingface.co_datasets_trace_commons_agent_traces | https://huggingface.co/datasets/trace-commons/agent-traces |
| Q-NA-117 | Git diff column | Git diff context if available | huggingface.co_datasets_nlile_misc_merged_claude_code_traces_v1 | https://huggingface.co/datasets/nlile/misc-merged-claude-code-traces-v1 |
| Q-NA-118 | TraceLab download | https://github.com/uw-syfi/TraceLab/releases/latest/download/syfi_coding_trace.duckdb | raw.githubusercontent.com_uw_syfi_TraceLab_main_README.md | https://raw.githubusercontent.com/uw-syfi/TraceLab/main/README.md |
| Q-NA-119 | Committed to public repos | Developers committed their chat histories to public repositories as | arxiv.org_pdf_2604.00436v1 | https://arxiv.org/pdf/2604.00436v1 |
| Q-NA-120 | DataClaw export models | claude-opus-4-6 270 claude-opus-4-5-20251101 256 | huggingface.co_datasets_peteromallet_dataclaw_peteromallet | https://huggingface.co/datasets/peteromallet/dataclaw-peteromallet |
| Q-NA-121 | Maintainer review | a maintainer reviews every pull request before it becomes part of the dataset | huggingface.co_datasets_trace_commons_agent_traces | https://huggingface.co/datasets/trace-commons/agent-traces |
| Q-NA-122 | Acceptable-use basis | The GitHub Acceptable Use Policies explicitly allow any method of obtaining publicly available data. | arxiv.org_html_2608.29204v2 | https://arxiv.org/html/2608.29204v2 |
| Q-NA-123 | Parquet tables | AgentLogs is a set of Parquet tables | arxiv.org_html_2608.29204v2 | https://arxiv.org/html/2608.29204v2 |
| Q-NA-124 | IDE session count | 11,579 Real-World AI-Assisted IDE Sessions | arxiv.org_pdf_2604.00436v1 | https://arxiv.org/pdf/2604.00436v1 |

## New primary sources

Not in evidence.md Part 4, not in `sources/index.tsv` before this run, and not cited in an earlier part:

1. AgentLogs paper: Richards, Horikawa, Fan, Kashiwa & Wessel, "AgentLogs: A Dataset for Opening the Black Box of Cloud Agents on GitHub", v2 24 Oct 2026, https://arxiv.org/html/2608.29204v2 (v1 29 Aug 2026 also fetched).
2. AgentLogs schema page (risenlab), log entries, undated repository file read 2026-11-20, https://raw.githubusercontent.com/risenlab/agentlogs/main/docs/schema/agent_session_log_entry.md
3. AgentLogs dataset card, risenlab, Hugging Face, https://huggingface.co/datasets/risenlab/agentlogs
4. DataClaw export card, `peteromallet/dataclaw-peteromallet`, last updated 2026-02-24, https://huggingface.co/datasets/peteromallet/dataclaw-peteromallet
5. DataClaw harbor candidates card, `alexshengzhili/dataclaw-harbor-candidates`, https://huggingface.co/datasets/alexshengzhili/dataclaw-harbor-candidates
6. pi-share-hf README (badlogic), https://raw.githubusercontent.com/badlogic/pi-share-hf/main/README.md
7. pi-mono session dataset card, `badlogicgames/pi-mono`, https://huggingface.co/datasets/badlogicgames/pi-mono
8. Real Pi Coding Agent Traces compilation card, `MaxDevv/real-pi-coding-agent-traces-sessions`, sessions to 2026-06-18, https://huggingface.co/datasets/MaxDevv/real-pi-coding-agent-traces-sessions
9. Trace Commons agent traces card, https://huggingface.co/datasets/trace-commons/agent-traces
10. Agentic vibecoding traces card, `saidutta69/agentic-vibecoding-traces`, https://huggingface.co/datasets/saidutta69/agentic-vibecoding-traces
11. OpenHands feedback dataset card, All Hands AI, data 2024, https://huggingface.co/datasets/OpenHands/openhands-feedback
12. FreeInference agentic trace card, HarvardMadSys, data 2026-05-17 to 2026-09-05, https://huggingface.co/datasets/harvardMadsys/freeinference_agentic_trace
13. Hyperswitch traces card, `archit11/claude_traces_hs`, https://huggingface.co/datasets/archit11/claude_traces_hs
14. Merged Claude Code traces card, `nlile/misc-merged-claude-code-traces-v1`, https://huggingface.co/datasets/nlile/misc-merged-claude-code-traces-v1
15. Novita agentic code dataset card, December 2025 sessions, https://huggingface.co/datasets/novita/agentic_code_dataset_22
16. Tang et al., "Programming by Chat: A Large-Scale Behavioral Analysis of 11,579 Real-World AI-Assisted IDE Sessions", preprint March 2026, https://arxiv.org/pdf/2604.00436v1
17. "From Conversation to Contribution: Characterizing Vibe Coding in Open-Source Software", 2026, https://arxiv.org/pdf/2607.05677v1
18. Agents in the Wild dashboard, LogicStar AI and ETH Zürich SRI Lab, read 2026-11-20, https://insights.logicstar.ai/
19. Johnston et al. (OpenAI and others), "The Shift to Agentic AI: Evidence from Codex", 25 Jun 2026, https://arxiv.org/pdf/2606.26959v1
20. cline-bench README (Cline), https://raw.githubusercontent.com/cline/cline-bench/main/README.md
21. Ogenrwot et al., "GHAgentCI: A Dataset of Coding-Agent Invocations in CI Workflow Histories", 11 Nov 2026, https://arxiv.org/pdf/2611.15522v1
22. Hugging Face Hub docs, "Agent Traces", read 2026-11-20, https://huggingface.co/docs/hub/agent-traces
23. TraceLab README (UW), https://raw.githubusercontent.com/uw-syfi/TraceLab/main/README.md (the paper is known; the README is a new file)

New primary sources: 22

(Item 23 is the repository page of a known dataset, so I leave it out of the count. Items 4, 5, 6 and 13 are named in SWE-Together's references, a known paper, but no earlier part read them. Items 1–3 are one dataset in three documents; counted by dataset, the new sets are AgentLogs, Trace Commons, vibecoding traces, OpenHands feedback, FreeInference, the Pi compilation, plus the doubtful Hyperswitch, nlile and Novita sets.)

## Unreachable

- None refused. Not fetched: the Trace Commons web space (`trace-commons-web.hf.space`) saved only page chrome (3,967 bytes, no card text), so I used the dataset card instead.

## Not covered

- The AgentLogs v1 PDF (2608.29204v1) was fetched but not quoted. All figures are from v2, whose numbers differ (307,416 tasks and 549,239 sessions in v1).
- The `cfahlgren1/agent-sessions-list` (20 rows), `julien-c/opentraces` and `PotatoHD/agent-coding-traces-public` sets were seen in search only. They are tiny or single-user, so not read.
- The SWE-chat v1 card differences, Agents in the Wild's Zenodo record (licence) and AgentLogs' `CHANGELOG.md` were not read.
- I did not count the Hugging Face datasets tagged `dataclaw`, `pi-share-hf` or traces. The tag pages are listings, not dataset cards.
- The Pi compilation says it excludes synthetic sets, yet one of its 21 source names contains "synthetic". I did not check that source, and left it unquoted to avoid naming an individual's account.
- Whether AgentLogs or SWE-chat really support each rule (R1–R5) was not tested. No data was downloaded, as N1 asks.
