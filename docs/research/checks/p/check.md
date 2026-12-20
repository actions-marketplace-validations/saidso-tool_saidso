# Product research check (r8–r10, researched in-house), 2026-11-16

Gemini could not complete the three product-research prompts (`reports/prompts.md`, "Product research"), so seven workers researched them here (`checks/p/brief.md`). Reports: `reports/r08/report.md` (P1, parts PA and PB), `reports/r09/report.md` (P2, parts DA, DB and DC), `reports/r10/report.md` (P3, parts HA and HB). Quotes are in `evidence.md` as C-2100 to C-2866. Evidence only: the owner designs the spec, and open design questions are in `concept-notes.md`.

## What was checked

- **Quotes:** 767 of 767 matched to their saved source copies by `tools/check-quotes.mjs`.
- **Links:** 348 of 348 return 200 (r8 127, r9 67, r10 154). No page was fetched around a block.
- **arXiv:** 85 IDs, all exist (`checks/p/arxiv.tsv`).
- **Hand-checked against sources, all held:**
  - KEEL "Early alpha / proof of concept";
  - Spec Kit converge's rules and its first commit date;
  - Claude Code auto mode's 17% miss rate on 52 cases;
  - Spotify's untested judge;
  - CodeRabbit's linked-issue check;
  - Snyk's reason for moving to hooks;
  - the 36.4% / 56.3% CodeRabbit comment outcomes;
  - Signal65's Bugbot figure;
  - Firouzi's table column order (recall, precision, F);
  - Advani's AUROC figures;
  - OverclaimBench's 67.9% / 80.4%;
  - DevAI's 60.38% / 92.07%;
  - the CM1 trace-prompt table header (precision, recall);
  - Ahmed et al.'s agreement table (human–human 0.80, human–model 0.15);
  - the MCP 2026-07-28 changelog;
  - Roo Code's shutdown;
  - Jules's wind-down;
  - Windsurf's rename;
  - the hook-timeout and fail-open rules for Claude Code, Cursor, Codex and Copilot.
- **Corrections to the workers' summaries:**
  - **MCP:** the new spec doesn't remove every server-to-client path. Opt-in change notifications remain, and elicitation is possible within a call (the Multi Round-Trip Requests pattern). But an MCP server still can't start a conversation with the agent on its own.
  - **ImpossibleBench recall on real-repository tasks:** 42–50% with the shared prompt and 57–65% for Claude Opus 4, reported in the part as 42–65%.
- **Not independently re-checked:** the workers' ratings of how closely each product matches the idea, and cells in the tables beyond the quotes behind them.

## Coverage and detection by failure code

Coverage comes from parts PA and PB (r8) and PC and PD (r11) (products' own documentation; "partial" means part of the failure, or only in some modes). Accuracy comes from parts DA, DB and DC. No product publishes an accuracy figure for any A or B failure.

| Code | Products and systems that cover it (status as documented) | Best measured detection accuracy |
| --- | --- | --- |
| A1 | Spec Kit (partial); Claude Code auto mode (partial); KEEL (prevents); driftguard (partial); ARCTIC (internal) (detects); Wink (internal) (detects); Spotify Honk (internal) (detects); CodeRabbit (partial); Qodo / PR-Agent (detects, opt-in); Bito (detects); CodeAnt AI (partial, claim only) | Rule judge P 0.76 / R 1.00 on 50 planted benchmark runs; no product publishes accuracy |
| A2 | Spec Kit (partial); Kiro (partial); Traycer (partial); Jules (partial); ARCTIC (internal) (detects); Wink (internal) (detects); CodeRabbit (detects); Greptile (detects); Qodo / PR-Agent (detects); Bito (detects); Augment Code Review / Cosmos (partial, configure); cubic (detects); Baz (detects); CodeAnt AI (detects); Macroscope (partial, configure) | Requirement met / not met judges 60–97% on benchmarks; a judge that also sees the agent's record agrees with humans 92% vs 60% without (DevAI); file-level trace F1 0.24–0.53 |
| A3 | Spec Kit (partial); Baz (partial) | Not found (proxy: trace precision 12–80% depending on prompt wording) |
| A4 | **none found** | Not found |
| B1 | Kiro (partial); Factory (partial); Copilot cloud agent (prevents (partial)); Codex cloud (partial); Devin (partial); Spotify Honk (internal) (prevents); CodeRabbit (partial); Augment Code Review / Cosmos (partial); cubic (partial); Baz (partial); Macroscope (partial); GitLab Duo (partial); Arize (Phoenix/AX) (partial (UB)); Datadog Agent Console (detects ; prevents); Datadog Trajectory (partial) | Not found on real projects (benchmark proxy: "required files read" judge, κ up to 0.85) |
| B2 | Spec Kit (partial); Factory (partial); Codex cloud (partial); Devin (partial); Cursor cloud agents (partial); KEEL (prevents); OpenAI monitor (internal) (detects); Greptile (partial); Augment Code Review / Cosmos (partial); Baz (partial); CodeAnt AI (partial); Arize (Phoenix/AX) (partial (UB)); Braintrust (partial); Laminar Signals (partial (UB)) | LLM judges AUROC 0.54–0.65; simple classifiers on the agent's record 0.83–0.95 (benchmarks); 0.93 precision on real sessions (developer pushback only) |
| B3 | Docent (partial); OpenAI monitor (internal) (detects); Spotify Honk (internal) (partial); LangSmith (partial (manual trace reading)) | Monitor recall 42–89% (lower on real-repository tasks); MALT AUROC 0.96, 80–90% caught at 5% false positives |
| B4 | Kiro (partial); SonarQube (+Vortex) (partial); CodeAnt AI (partial) | Weak-assertion regex agrees with humans on 86.7% of real agent PRs; mutation score unreliable when the code under test may be buggy |
| B5 | Traycer (partial); Copilot cloud agent (partial); Devin Desktop Quick Review (partial) | Not found |
| C1 | Jules (partial); CodeRabbit (partial); Greptile (detects); Cursor Bugbot (detects); Graphite Agent (detects); GitHub Copilot code review (detects); GitClear (partial); Augment Code Review / Cosmos (detects); cubic (detects); Baz (detects); CodeAnt AI (detects); Macroscope (detects); GitLab Duo (detects); Ellipsis (partial, configure); Sourcery (detects); Korbit (partial, marketing); Gemini Code Assist on GitHub (detects); Amazon Q for GitHub (detects); Devin Review (detects); Devin Desktop Quick Review (detects); Claude Code Review (detects); Codex code review (detects); Datadog Agent Console (partial) | Fix-link precision 90% (agent and human); recall not measured; SZZ biased in agents' favour |
| C2 | Tessl (partial); Copilot cloud agent (partial); Cursor Bugbot (partial); GitHub Copilot code review (partial); SonarQube (+Vortex) (detects); GitClear (detects); Baz (detects); CodeAnt AI (detects); Sourcery (partial) | Static-analysis issue precision 85.9% on AI commits; no per-author comparison |
| C3 | Copilot cloud agent (detects); Claude Code auto mode (partial); AgentMon Start (partial); OpenAI monitor (internal) (partial); Cursor Bugbot (detects); GitHub Copilot code review (detects); SonarQube (+Vortex) (detects); Semgrep (Guardian) (detects); Snyk Studio (prevents); Augment Code Review / Cosmos (detects); cubic (detects); Baz (detects); CodeAnt AI (detects); GitLab Duo (detects); Sourcery (detects); Korbit (partial); Amazon Q for GitHub (detects); Devin Review (detects); Claude Code Review (detects); Datadog Trajectory (partial); Invariant Guardrails (Snyk) (partial); Snyk Agent Guard / Agent Scan (prevents (private preview) ; partial) | CodeQL R 0.34 / P 0.67, Semgrep R 0.54 / P 0.52 on AI samples (benchmark, no human baseline) |
| C4 | Baz (partial) | IaC smell precision 0.98; logging P 0.96 / R 0.94; documentation drift unvalidated |
| D1 | Copilot cloud agent (prevents); GitLab Duo (partial) | Not reliably measurable (silent approval looks like no review; chat review invisible) |
| D2 | Tessl (partial); Traycer (partial); ARCTIC (internal) (partial); Cursor Bugbot (partial); Graphite Agent (partial); Faros (partial); LinearB (partial); Augment Code Review / Cosmos (partial); Baz (partial); GitLab Duo (partial) | "Comment addressed" classifier 91.5% accuracy |
| D3 | AgentMon Start (partial); CodeRabbit (partial); Langfuse (partial); Braintrust (partial); Datadog Agent Console (partial); Paper Compute (partial) | PR state exact; "wasted" can't be told from duplicate or superseded (23% of rejections) |
| E1 | Faros (partial); Jellyfish (partial); DX (partial); Datadog Agent Console (partial) | Not measurable from repository or telemetry data |
| E2 | Faros (partial); Jellyfish (partial); LinearB (partial); DX (partial); GitClear (partial); cubic (partial); Datadog Agent Console (partial) | Not found as a detector |
| E3 | driftguard (partial) | Not measurable from repository, CI or tracker data |
| E4 | **none found** | Not researched as detection |

## Where a watcher can hook in (parts HA and HB)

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
| Code | Evidence it needs | Claude Code | Cursor | Codex | Copilot | Windsurf (Devin Desktop) | Gemini CLI | Jules |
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
| Code | Evidence needed | Agents that expose it | Layers that expose it |

Quote IDs in the cells point to `reports/r10/report.md`.

## Main findings (evidence only)

- **Pull-request-time checks against a ticket already exist** for missing scope (A2) and partly over-building (A1): CodeRabbit, Greptile, Qodo / PR-Agent and Bito, at about $24–48 per developer per month. They work from the final diff; none publishes accuracy for these checks. Developers rejected 56.3% of CodeRabbit's comments in one field study (Lin et al.).
- **Nothing checks the plan back against the original brief (A3) or catches a proxy passed off as the criterion (A4).** Spec-driven tools (Spec Kit, Kiro, Traycer, KEEL, Factory) treat the spec or plan the agent wrote as the target.
- **Process failures (B1–B5) are covered only by the agents' own self-checks** (self-graded) **or inside large companies** (Meta, OpenAI, Spotify, all self-measured). No third-party product uses what the agent actually ran to check B failures, except KEEL, which is an early alpha.
- **Detection from the agent's own record beats reading its words:** on benchmarks, simple classifiers on the record reach AUROC 0.83–0.95 for false "done" claims against 0.54–0.65 for LLM judges, and a judge that sees the agent's trajectory agrees with humans 92% vs 60% without. Neither has been measured on real projects.
- **Six of the seven major agents, plus Devin, Factory, Amp and Cline's CLI, document synchronous hooks** that can block an action and send text back to the agent. Claude Code's hook format is also read by Copilot's harness, Devin and Factory. Aider and the Cline IDE extension have no hooks; Jules is shutting down (read-only since 11 Nov 2026) and Roo Code has shut down.
- **Hooks have documented limits:**
  - Copilot and Cursor let actions through when a hook times out; Claude Code added an opt-in fail-closed setting in October 2026.
  - Codex calls hooks "a useful guardrail, not a complete enforcement boundary".
  - Enterprises can allow only managed hooks (Claude Code, Codex, VS Code, Factory, Devin).
  - Cloud agents expose little while they run.
- **Reference points for a false-alarm budget:** Google holds code-review checks to under 10% effective false positives (Tricorder). The nearest over-building detector (CodeFuse-CommitEval) would flag about a third of clean commits (calculated, benchmark).
- **Sample size for proving accuracy (calculated in part DA):** about 139–385 flagged cases per failure type give ±5 points on precision. Recall needs randomly sampled unflagged items, about 4,920 at 5% prevalence.

## Studies that don't exist yet (from the parts)

- A held-out evaluation of an A1/A2 detector on real agent sessions (brief, diff and transcript) with human labels and a false-positive rate in normal use.
- A claim-versus-log detector for "tests pass", "verified" and "done" on real coding-agent sessions.
- Attribution recall: how much agent work trailers, bot accounts and squash merges miss.

## r11 additions (competitor gap fill, 2026-11-16)

Two more workers covered the AI code reviewers and the observability and guardrail platforms that r8 skipped (`reports/r11/report.md`, parts PC and PD). The coverage table above now includes their products. Quotes are in `evidence.md` as C-2867 to C-3096.

- **Checked:** 230 of 230 quotes matched to saved source copies. 142 of 145 links return 200; the 3 that return 404 back no quote and are listed as unreachable. No arXiv IDs cited. Hand-checked, all held: Datadog's skipped-checks rule and blocking hook, Trajectory's Apache-2.0 licence, Baz's met / partially met / not met verdicts, its process-rule exclusion and $30 price, cubic reading rules from the PR head commit, CodeAnt's scope-creep claim, Macroscope skipping test files, the benchmark figures, and Amazon Q's end-of-support dates.
- **Datadog Agent Console** (preview, price not public) is the first product found to name a process failure across coding agents ("skipped checks": a commit or push with no test run) and to roll out a hook that blocks commit and push when tests fail. Its capture layer, Trajectory, is open source and covers 30+ agents. It doesn't check work against a brief, detect gamed or weak tests, or report back to the agent.
- **Ticket checks at PR time are now common:** cubic, Baz and CodeAnt join CodeRabbit, Greptile, Qodo and Bito. Baz comes closest to "one watcher" (per-requirement verdicts, CI-aware merge verdicts, plugins for Claude Code, Codex and Cursor, $30 per developer), but has no out-of-scope verdict, uses no process evidence, explicitly drops rules about agent behaviour, and publishes no accuracy.
- **Some reviewers weaken oversight:** six add AI auto-approval, cubic and GitLab Duo let the PR author (an agent included) clear a finding by replying, cubic reads its rules from the PR's own head commit, and Macroscope skips test files by default.
- **Observability platforms** (LangSmith, Langfuse, Arize, Braintrust, Laminar, others) trace coding agents and offer frameworks for user-built checks; findings go to humans, and getting them back to the agent is manual.
- **Still uncovered by any product:** A3 (plan replacing the brief), A4 (proxy as the criterion), and checks of false "done" claims, gamed tests or weak tests from the agent's own record.

## Correction (2026-11-17)

The line "Detection from the agent's own record beats reading its words" overstates Advani 2026. The 0.83 detector reads the agent's closing words on a customer-service benchmark, and only the 0.95 detector reads its record of actions (API calls) on a coding-agent benchmark. See `evidence.md` C-3097 and C-3098. Both still beat the LLM judges (0.54–0.65). Also, "requirement met: 92% vs 60%" pairs numbers from different settings: Agent-as-a-Judge vs LLM-as-a-Judge is 92.07% vs 70.76% (gray-box) and 90.44% vs 60.38% (black-box) (C-2364).
