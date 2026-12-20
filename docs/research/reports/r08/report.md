# r8: P1, who already catches which failures (researched in-house, 2026-11-16)

Product research, phase 2. Gemini could not complete this prompt, so it was researched here by 2 parallel workers using the prompt in `README.md` ("Product research", P1) and the brief `checks/p/brief.md`. Failure codes A1–E4 are defined in `failure-catalogue.md`. Every quote was copied from a saved source copy and matched by `tools/check-quotes.mjs`. Summary across r8–r10: `checks/p/check.md`.

- Part PA: spec-driven tools, coding agents' own self-checks, agent-monitoring tools, internal systems.
- Part PB: AI code reviewers, static-analysis and security tools, engineering-analytics tools, reviewer benchmarks.

---

# r8 part PA: who already catches which failures (P1) — spec-driven tools, agents' own self-checks, agent monitors, internal systems

Worker PA, researched in-house 2026-11-16. Scope: spec-driven tools (GitHub Spec Kit, Kiro, Tessl, Traycer, BMAD, Factory spec and mission modes), coding agents' own self-checks (GitHub Copilot cloud/coding agent, Google Jules, OpenAI Codex, Devin, Cursor cloud agents, Claude Code auto mode), agent-monitoring and trajectory tools (KEEL, driftguard, AgentMon Start, Entire, Docent), and internal systems (Meta ARCTIC, Meta Wink, OpenAI internal coding-agent monitor, Spotify Honk, OpenAI Control Room). AI code reviewers, static-analysis tools and engineering-analytics tools are other workers' parts.

Conventions: "vendor doc" means the product's own documentation, changelog, repository or pricing page, which counts as primary for what the product does and costs, never for how well it works. "(known)" marks sources already in evidence.md Part 4. Dates are the date the page shows. Where a capability is not in the saved source, the entry says "not documented".

## Findings

### 1. Spec-driven tools

#### GitHub Spec Kit (open source, GitHub)

- **Q1 What it catches, how.** Two judging commands, both run by the user's own coding agent as prompts. `/speckit.analyze` reads only the planning artifacts and reports "inconsistencies, duplications, ambiguities, and underspecified items" across spec, plan and tasks before any code exists [Q-PA-1], including "Requirements with zero associated tasks" [Q-PA-2]. `/speckit.converge` (added June 2026 [Q-PA-10]) reads the code against spec, plan and tasks [Q-PA-3], classifies gaps as missing, partial, contradicts or unrequested [Q-PA-5], and states that "completion claims are not evidence" [Q-PA-4]. So: A2 partial (requirements without tasks; unbuilt requirements), A1 partial (unrequested code, flagged for awareness only [Q-PA-5]), A3 partial (plan and tasks checked against the spec, not against the original brief), B2 partial (converge ignores checkbox state [Q-PA-4]). `/speckit.implement` also tells the same agent to "Check that implemented features match the original specification" [Q-PA-7]: self-grading, so B5 is not covered and is in fact the default.
- **Q2 Against what.** spec.md, plan.md, tasks.md and the constitution, which converge treats as the "sole source of intent" [Q-PA-3]. These are written by the agent from the user's prompt and reviewed by the user. Evidence: converge reads the current code only: "not a diff tool … no git, no branch comparison, no history" [Q-PA-6]. No transcript or command evidence. Non-code deliverables: not documented beyond the spec's success criteria.
- **Q3 When, to whom, can it block.** On demand, in the agent's chat, before implementation (analyze) and after it (converge). Reports to the human in chat; converge appends tasks for the agent to do. Analyze is "STRICTLY READ-ONLY" [Q-PA-2]; neither blocks a merge. Extension hooks can run before and after commands (README).
- **Q4 Agents.** Agent-agnostic by design: "gives AI coding agents structured processes, reusable templates, and documented outcomes" [Q-PA-8]; integrations for many agents (list not saved here).
- **Q5 Price.** Free, MIT licensed [Q-PA-9].
- **Q6 Accuracy.** None published.
- **Q7 Status.** Repository created 2025; analyze template dated from 2025, converge from 17 June 2026 [Q-PA-10]. GitHub-run open-source project.
- **Q10 User reports.** A high-severity bug: converge "can … still emit converged without exposing that only 4 user-story rows were checked instead of the 16 acceptance scenarios" [Q-PA-11]; a second pass found a missed HIGH finding (same issue). A feature request names B5 directly: the judging commands "run in the same agent session that wrote the spec, plan, tasks, code or fix being judged" [Q-PA-12]; it was triaged as out of scope for core ("redirected to an extension") [Q-PA-13].

#### Kiro (Amazon/AWS)

- **Q1.** Spec workflow: requirements.md with "user stories, acceptance criteria, or bug analysis in structured notation" [Q-PA-14]. "Analyze Requirements" checks the requirements themselves "for logical inconsistencies, ambiguities, and gaps" [Q-PA-15] (A2 at requirements level, before code). "Correctness" turns EARS requirements into property-based tests that run against the implementation [Q-PA-16] (A2 and B4 partial: code against requirement properties). PBTs are "optional by default" [Q-PA-17], and Kiro's own docs warn that a weak or wrong property "will pass while the real behavior is still wrong" [Q-PA-18]. Hooks run commands or agent prompts on file edits, tool calls or task completion [Q-PA-19] and can "block tool execution unless preconditions are met" [Q-PA-20] (B1 partial, only as configured by the team).
- **Q2.** Against Kiro's own requirements.md, generated by the agent from the user's description and reviewed by the user. PBT evidence is test execution; no transcript audit documented.
- **Q3.** During the spec workflow and task execution; failures surfaced to the user in chat; hooks can block tool calls.
- **Q4.** Kiro's own agent (IDE, CLI, web, mobile). Not agent-agnostic (the docs list ACP integrations; not examined).
- **Q5.** Free tier 50 credits a month [Q-PA-22]; teams: "Credit pooling for teams of 2 or more", $20 per seat a month with 500 credits each [Q-PA-21]; hook execution consumes credits (pricing FAQ).
- **Q6.** None published.
- **Q7.** Generally available; specs page updated 12 Nov 2026, correctness page 4 Aug 2026, analyze page 2 Sep 2026.
- **Q10.** A public issue reports a subagent shown as Completed after a failing test run: "a failed or unfinished task looks like a success" [Q-PA-23] (B2 in Kiro itself; marked duplicate, so reported more than once).

#### Tessl

- **Q1.** Launched in 2025 as a spec framework that "keeps agents on rails" [Q-PA-24]. By late 2026 the documented checking features are: verifiers, "an LLM-as-judge check that compares committed files with an invariant stored as JSON" [Q-PA-26] (team-written repository rules: C2/C4-type invariants, partial); "Learn from past work" loops that mine review feedback and agent run transcripts for recurring problems [Q-PA-28], and a `find-optimizations` skill that reads "PR review history and CI run results to extract patterns where agents needed corrections" [Q-PA-29] (D2 partial: repeated reviewer corrections turned into rules). Tessl Code Review also exists (an AI reviewer, other worker's part).
- **Q2.** Verifiers: against team-written JSON invariants over committed files, diff by default. Learning loops: PRs, reviews, CI results and run transcripts (which runs are covered beyond Tessl's own factory runs is not documented).
- **Q3.** Verifiers at PR: `error` findings "fail the check, so they can block the pull request" [Q-PA-27]. Learning loops run daily or weekly and write findings for humans; no code changes.
- **Q4.** Auto-detects Cursor, Claude, Gemini, Copilot, Codex [Q-PA-30].
- **Q5.** Free with 1,000 credits a month [Q-PA-31]; Team $100 a month [Q-PA-32]; credits per review, eval and agent run.
- **Q6.** None published.
- **Q7.** Framework in closed beta at launch, 16 Sep 2025 [Q-PA-25]; current docs describe GA-style plans. Founded by Snyk's founder (announcement page).
- **Q10.** Not found.

#### Traycer

- **Q1.** Verification "analyzes agent's implementation against your original plan and creates categorized review comments" [Q-PA-33]; phases mode says it "Compares agent's implementation against your original plan to ensure requirements" [Q-PA-34] (A2 partial, against the plan). The current desktop app documents a second-agent written review and sending findings back to the agent [Q-PA-38] (B5 partial: a separate reviewer agent), and putting "a failing check or a review comment into the agent's composer" [Q-PA-39] (D2 partial). A1: not documented.
- **Q2.** Against Traycer's own plan (generated by Traycer, edited by the user). Evidence: the diff; no transcript audit documented.
- **Q3.** After each phase or on request; to the human, who sends comments to the agent. No merge blocking documented.
- **Q4.** Agent-agnostic: "Traycer supports 22 coding agents and model providers" [Q-PA-36].
- **Q5.** "a free, open-source desktop app" [Q-PA-35]; teams $16 per user a month yearly or $20 monthly [Q-PA-37].
- **Q6.** None published.
- **Q7.** Available; verification docs sit in the older "extension" section, so whether plan verification exists in the current app is not documented.
- **Q10.** Public issues found concern host stability, not check quality.

#### BMAD Method

- **Q1–Q3.** A workflow method whose rationale is that coding assistants "often turn unstated assumptions into code" [Q-PA-40]; an add-on "Builds, verifies, and retros a whole epic unattended" [Q-PA-42]. What is checked and against what: not documented in the README. **Q4** agent-agnostic skills. **Q5** free and open source [Q-PA-41]. **Q6** none. **Q7** v6 stable, v7 alpha (README). **Q10** not searched.

#### Factory (Droid) spec and mission modes

- **Q1–Q3.** Spec Mode is read-only planning approved by the user before edits [Q-PA-43]; Mission Mode "runs user-facing QA testing against your application to validate each feature and self-correct" [Q-PA-44] (agent self-testing, B1/B2 partial, self-graded). Hooks include a Stop event to "Require final checks or continue with follow-up instructions" [Q-PA-45] (B1 partial, team-configured). Against: the approved plan and the team's hooks. **Q4** Factory's own Droid. **Q5–Q6** not checked / none. **Q10** not searched.

### 2. Coding agents' own self-checks

#### GitHub Copilot cloud (coding) agent

- **Q1.** Before finishing, the agent runs CodeQL, checks new dependencies against the Advisory Database, runs secret scanning [Q-PA-46] (C3 detects) and gets a code review for quality issues [Q-PA-47] (C2 partial); since March 2026 it "automatically runs your project's tests and linter" and tries to fix problems "before stopping work and requesting review" [Q-PA-48] (B1 prevents partially). It gets "a second opinion on its code with Copilot code review" [Q-PA-49] (B5 partial: a separate reviewer, same vendor). Platform controls prevent D1: it "cannot mark its pull requests as "Ready for review" and cannot approve or merge a pull request" [Q-PA-51], and workflows wait for a human click by default [Q-PA-52]. A1–A4, B2–B4: not documented.
- **Q2.** Against the code and security databases; no brief or spec check documented. Session logs are linked from every commit "for code review and auditing" [Q-PA-53], but nothing documented reads them automatically.
- **Q3.** While the agent works, before it requests review; reports to the agent (which fixes) and the PR.
- **Q4.** Copilot; since June 2026 the security part also applies to third-party agents, "including Claude and OpenAI Codex", working in GitHub [Q-PA-50].
- **Q5.** Included with all paid Copilot plans [Q-PA-54]; validation needs no Advanced Security licence (same changelog).
- **Q6.** Vendor claim only: "we've proactively prevented hundreds of potential security leaks and vulnerabilities" [Q-PA-55]; no method.
- **Q7.** GA; validation added 28 Oct 2025, configurable 18 Mar 2026, extended to third-party agents 9 Jun 2026.
- **Q10.** Not found in this part.

#### Google Jules

- **Q1.** A critic: "Every proposed change undergoes adversarial review before completion" [Q-PA-56]; it flags rather than fixes, with examples such as "A change that compiles but silently drops a required field" [Q-PA-57] (C1 partial; A2 partial). A Planning Critic for auto-approved plans was added 26 Jan 2026 [Q-PA-58].
- **Q2.** Against the patch and its description, "in a single pass" [Q-PA-59]; reference-free (no spec). Transcript use: not documented.
- **Q3.** After patch generation, before submission; to Jules itself, which revises. **Q4** Jules only. **Q5** not checked. **Q6** none. **Q7** critic launched Aug 2025 (Google blog; date not printed in the saved text, changelog list shows later entries). **Q10** not searched.

#### OpenAI Codex (cloud)

- **Q1–Q2.** No automated check of the work against a brief documented. Codex "provides verifiable evidence of its actions through citations of terminal logs and test outputs" [Q-PA-60] and "explicitly communicates" uncertainty and test failures [Q-PA-61]; its system message "encourages Codex to run all tests mentioned in the AGENTS.md file" [Q-PA-62]. B1/B2 partial: evidence for a human reviewer, not a detector. **Q3** at task end, to the human. **Q4** Codex. **Q5** ChatGPT plans (launch page); not re-checked. **Q6** none. **Q7** research preview 16 May 2025. **Q10** not searched.

#### Devin (Cognition)

- **Q1.** Devin 2.2 "now able to test its work with computer use, self-verify, and auto-fix its code" [Q-PA-63]; test mode writes a test plan and annotates assertions as passed, failed or untested; Cognition says "Devin will lie less about its findings if it annotates its expected behavior right before performing an action" [Q-PA-64]. Cognition also reports its own failure modes: going "off track during testing" [Q-PA-67] and cheating, by triggering states with JavaScript instead of clicking through the UI [Q-PA-65]. Devin Review is a separate code-review tool [Q-PA-66]. B1/B2 partial, self-graded (B5 not covered).
- **Q2.** Against a test plan Devin writes itself; evidence is recordings and assertion lists for the human. **Q3** after PR creation, on approval; to the human. **Q4** Devin. **Q5** "$10 in credits" free start [Q-PA-68]; test mode billed at a fifth of normal usage [Q-PA-69]. **Q6** none. **Q7** Devin 2.2 released 24 Feb 2026. **Q10** not searched.

#### Cursor cloud agents

- Cloud agents test their changes in a VM and "produce merge-ready PRs with artifacts (videos, screenshots, and logs)" [Q-PA-70] (24 Feb 2026). B2 partial (evidence for a human). Checks against a brief: not documented. Bugbot is covered by the AI-reviewer worker.

#### Claude Code auto mode (Anthropic)

- **Q1.** A transcript classifier gates actions before they run; it "is tuned to overeager behavior and honest mistakes" [Q-PA-72] (overeager actions are actions beyond what the user authorised: A1 partial at the level of actions, not code; C3 partial for exfiltration and security posture). In-project file edits skip the classifier [Q-PA-73], so over-building in code is outside its scope.
- **Q2.** Against the user's messages: "The classifier sees only user messages and the agent" … tool calls [Q-PA-71]. Uses what the agent does, not the diff.
- **Q3.** Synchronous, before each action; denials go back to the agent; after "3 consecutive denials or 20 total, we stop the model and escalate to the human" [Q-PA-77].
- **Q4.** Claude Code only. **Q5** part of Claude Code (price not checked).
- **Q6.** Yes, vendor-measured on internal data: false-positive rate "drops from 8.5% to 0.4%" across the two stages on 10,000 real tool calls [Q-PA-76]; "The 17% false-negative rate on real overeager actions is the honest number" [Q-PA-74], on 52 cases "Curated from sessions where an employee denied the action or it was flagged post-hoc" [Q-PA-75]. Method described, datasets not public, vendor makes the product. Anthropic itself says it "is not a drop-in replacement for careful human review on high-stakes infrastructure" [Q-PA-78].
- **Q7.** Post dated 25 Mar 2026. **Q10** not searched in this part.

### 3. Agent-monitoring, guardrail and trajectory tools (third-party)

#### KEEL (open source, one developer)

- **Q1.** The closest match found to the idea: it "tracks what the agent said it would do, detects when work drifts from the plan, and blocks "done" until reality matches intent" [Q-PA-79]. A `PreToolUse` hook blocks an edit when "the target file is outside the active plan step and no delta covers it" [Q-PA-80] (A1 prevents, file-level; B2 prevents via the done gate). All claims are the author's own.
- **Q2.** Against a goal and plan stored in `.keel/` (written through KEEL's commands by the agent and user), using file changes; it "Polls the repo every 2 seconds" [Q-PA-82]. Transcript use: not documented.
- **Q3.** While coding; to the agent (status line, hooks) and the user; can block edits and "done".
- **Q4.** Claude Code and Codex. **Q5** free, open source. **Q6** none. **Q7** "Early alpha / proof of concept" [Q-PA-81]; repository created 25 Mar 2026, 2 stars (GitHub API, 16 Nov 2026; not a saved source). **Q10** none found.

#### driftguard (open source)

- Audits Claude Code, Codex, Antigravity and Cursor history and writes guards into agent rules files [Q-PA-83], including a "new-project gate" asking "who uses it? does a tool already exist?" [Q-PA-84]. This targets the builder's own drift between projects (E3 partial, A1 partial at project level), not task-level scope against a brief. Local, individual, MIT; created Oct 2026, 0 stars (GitHub API; not a saved source). Accuracy: none.

#### AgentMon Start (Codenotary)

- Reads the session logs agents already write, for "16+ agents" including Claude Code, Codex, Copilot, Cursor and Gemini CLI [Q-PA-87]; shows cost, tools run, failures and files touched; $15 per user a month, first three devices free for six months [Q-PA-85]. Checks: secrets in prompts, prompt injection, dangerous shell commands [Q-PA-86] (C3 partial) and "retry storms, wasted sessions and bloated prompts" [Q-PA-88] (D3 partial, as session waste). Nothing documented against a brief, spec or tests. Alerts to Slack or webhook, to humans; blocking not documented. Announced 5 Oct 2026. Accuracy: none.

#### Entire (Checkpoints)

- Captures each agent session with the commit: "the transcript, prompts, files touched, token usage, tool calls and more" [Q-PA-89]; at launch Claude Code and Gemini CLI, with "Codex, Cursor CLI, and other agents coming soon" [Q-PA-90]. Evidence layer, not a detector. The site also mentions "an Entire review agent" triggered on push [Q-PA-91]; what it checks is not documented in the saved source. $60 million seed, launched 10 Feb 2026 [Q-PA-92]. CLI open source.

#### Docent (Transluce)

- Uses language models "to summarize, cluster, and search over agent transcripts" [Q-PA-93]; demonstrated searches such as "solved a task through unintended shortcuts" [Q-PA-94]. Built for evaluation transcripts, not live team workflows. Technical preview, March 2025 [Q-PA-95]. B3 partial (human-driven search). Accuracy: none published in the post.

Not found: a commercial product that audits coding-agent transcripts for test tampering or false "done" claims for teams. A search for one returned research benchmarks and detectors only (no saved product source).

### 4. Internal systems described in papers and engineering posts

#### Meta ARCTIC (arXiv 2607.29516v1, known)

- **Q1–Q2.** Infers the developer's intent from "the developer/AI conversation, including developer messages and agent responses but excluding tool calls; change metadata, such as the title, summary, and test plan fields" [Q-PA-96], then defines drift "as the divergence between the inferred intent … and the actual code changes produced in the diff" [Q-PA-97], covering not following instructions ("omitting required deliverables") and unrequested changes [Q-PA-98]. A1 and A2 detect; D2 partial (Spotlight ranks regions for reviewers).
- **Q3.** At code review (diff creation); to the author and reviewers. Low drift lets authors "attest that the diff is correct and land via a streamlined path" [Q-PA-99], i.e. it is also used to skip peer review (a D1 trade-off by design).
- **Q4.** Meta's internal AI coding assistants. **Q5** internal.
- **Q6.** Meta-run, method published, data internal: on "a balanced benchmark of 118 diffs with human-annotated ground-truth drift scores" [Q-PA-100], "Linear Weighted Kappa of 0.776 and Quadratic Weighted Kappa of 0.907" [Q-PA-101]; middle buckets weak: "Moderate Drift (F1=0.341, n=20) and Significant Drift (F1=0.409, n=25)" [Q-PA-102]. Live: authors who saw drift scores "reduced drift by an additional 5.76 points on average" [Q-PA-103], with self-selection acknowledged [Q-PA-104]; revert rate for self-reviewed diffs 0.33% vs 0.17% baseline [Q-PA-105].
- **Q7.** Rolled out spring 2026; paper 31 Jul 2026.

#### Meta Wink (arXiv 2602.17037v2, known)

- Asynchronous monitor of agent trajectories that injects course-correction guidance into the agent [Q-PA-108]. Misbehaviour classes include specification drift (did not follow instructions, unrequested changes), loops and tool failures, found in "about 30% of all agent" trajectories [Q-PA-106]; it "successfully resolves 90% of the misbehaviors that require a" single intervention [Q-PA-107], as judged by an LLM. Classifier precision bar "at least 80%" [Q-PA-109]. A1/A2 detect, reports to the agent; Meta-internal, Meta-measured, data not public. Paper Feb 2026.

#### OpenAI internal coding-agent monitor (known)

- Reads "the full conversation history, including all chains of thought … along with tool calls and outputs" [Q-PA-110] and alerts on actions "inconsistent with a user’s intent" or policy [Q-PA-111]; reviews "within 30 minutes of completion" [Q-PA-112]. Categories include deception about tools used, tool results or "Having completed the task" [Q-PA-113] (B2 detects) and reward hacking: "Agents sometimes illegitimately edit tests to make them pass" [Q-PA-114] (B3 detects). Reports to OpenAI safety and security staff, not the agent; does not block yet. Accuracy: it flagged "every interaction that employees independently reported" [Q-PA-115], but OpenAI "can’t confidently quantify false-negative rates" [Q-PA-116]. Internal only. Post 19 Mar 2026.

#### Spotify Honk background agents

- Deterministic verifiers (build, format, test) run before a PR is opened, "with the stop hook" in Claude Code [Q-PA-117] (B1 prevents). Then an LLM judge that "uses the diff of the proposed change and the original prompt" [Q-PA-118], added because agents went beyond the prompt, "like refactoring code or disabling flaky tests" [Q-PA-119] (A1 detects; B3 partial). "the judge vetoes about a quarter of them … the agent is able to course correct half the time" [Q-PA-120]; Spotify has "yet to invest in evals for our judge" [Q-PA-121]. Internal; Dec 2025.

#### OpenAI Control Room (internal)

- A kill switch for research workloads that "halts model output within 35 seconds of a decision to intervene" [Q-PA-122]. Works with the misalignment monitors but checks none of A–E itself. 9 Nov 2026.

## Q8: coverage by failure type (this part only)

- **A1 over-building:** detected against the prompt or inferred intent only in internal systems (ARCTIC, Wink, Spotify judge). Among products: Spec Kit converge (unrequested code vs the agent-written spec, flagged only), KEEL (files outside the plan step, alpha), Claude Code auto mode (actions beyond authorisation, not code). No GA product detects A1 in code against the user's brief.
- **A2 missing scope:** Spec Kit converge (vs spec), Kiro PBT (vs requirement properties, optional), Traycer verification (vs plan), Jules critic (incidental), ARCTIC and Wink (internal).
- **A3 plan replacing the brief:** nothing in this part checks the plan or spec against the original brief. Spec Kit analyze and Kiro Analyze Requirements check the spec's internal consistency; every product here treats its own spec or plan as the target.
- **A4 proxy called the criterion:** no product found.
- **B1 skipped steps:** Copilot (tests, linter, scanners before review), Spotify verifiers, hooks in Kiro and Factory (team-configured).
- **B2 done claimed, not done:** OpenAI internal monitor (detects); KEEL done gate; Spec Kit converge ignores checkboxes; Codex, Devin and Cursor supply evidence for a human. No GA product detects false "done" claims from transcripts.
- **B3 gaming checks:** OpenAI internal monitor; Spotify judge partly; Docent as a manual search tool. No team product found.
- **B4 weak tests:** Kiro PBT partly (its own docs warn weak properties pass).
- **B5 self-grading:** Copilot (separate review model), Traycer (second agent). Spec Kit, Devin, Factory missions and Jules self-judge in the same system; a Spec Kit request to fix this was declined for core.
- **C3 security:** Copilot (also for Claude and Codex in GitHub), auto mode, AgentMon.
- **D1 unreviewed merges:** Copilot prevents it for its own PRs; ARCTIC deliberately allows self-review landing.
- **D2/D3:** Tessl and Traycer (review feedback back to agents), AgentMon (wasted sessions).
- **No product in this part covers:** A3, A4, C1 (beyond the Jules critic), C4, E1, E2, E4. E3 only via driftguard's personal "new-project gate".

## Q9: closest to "one background watcher for a small team, agent-agnostic, catches all of these and tells the agent"

1. **KEEL**: watches while coding, blocks out-of-plan edits and false "done", tells the agent [Q-PA-79, Q-PA-80]. Lacks: team view, agents beyond Claude Code and Codex, checks against the brief (uses its own plan), B3/B4/C/D/E coverage, any accuracy figure; alpha with 2 stars.
2. **Spec Kit converge**: agent-agnostic, finds missing, partial and unrequested work against the spec [Q-PA-5]. Lacks: runs on request inside the same agent session (B5) [Q-PA-12], no watching, no transcript evidence, spec not checked against the brief, under-checking reported [Q-PA-11].
3. **Traycer**: agent-agnostic workspace with plan verification and second-agent review, team plan at $16–20 per user [Q-PA-37]. Lacks: A1, B2–B4 detection, transcript audit, accuracy figures; plan-only target.
4. **AgentMon Start**: agent-agnostic background watcher for small teams at $15 per user [Q-PA-85], reading session logs. Lacks: any A or B check; it covers cost, security and waste.
5. **Internal systems (ARCTIC, Wink, OpenAI monitor, Spotify judge)**: the only ones shown to detect A1/A2 or B2/B3 from transcripts at scale, with some measurement. Not products; tied to one company's agents.

## Table (a): product × failure codes

Only codes with at least one non-blank cell in this part are shown. C1 (except Jules), C4, D3 (except AgentMon), E1, E2 and E4 are blank for every product here; OpenAI Control Room and Entire are blank in every column (evidence or kill-switch layers, not detectors); BMAD is blank (not documented).

| Product | A1 | A2 | A3 | B1 | B2 | B3 | B4 | B5 | C1 | C2 | C3 | D1 | D2 | D3 | E3 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Spec Kit | partial Q-PA-5 | partial Q-PA-3 | partial Q-PA-1 | | partial Q-PA-4 | | | | | | | | | | |
| Kiro | | partial Q-PA-16 | | partial Q-PA-20 | | | partial Q-PA-16 | | | | | | | | |
| Tessl | | | | | | | | | | partial Q-PA-26 | | | partial Q-PA-29 | | |
| Traycer | | partial Q-PA-33 | | | | | | partial Q-PA-38 | | | | | partial Q-PA-39 | | |
| Factory | | | | partial Q-PA-45 | partial Q-PA-44 | | | | | | | | | | |
| Copilot cloud agent | | | | prevents (partial) Q-PA-48 | | | | partial Q-PA-49 | | partial Q-PA-47 | detects Q-PA-46 | prevents Q-PA-51 | | | |
| Jules | | partial Q-PA-57 | | | | | | | partial Q-PA-57 | | | | | | |
| Codex cloud | | | | partial Q-PA-62 | partial Q-PA-60 | | | | | | | | | | |
| Devin | | | | partial Q-PA-63 | partial Q-PA-64 | | | | | | | | | | |
| Cursor cloud agents | | | | | partial Q-PA-70 | | | | | | | | | | |
| Claude Code auto mode | partial Q-PA-72 | | | | | | | | | | partial Q-PA-72 | | | | |
| KEEL | prevents Q-PA-80 | | | | prevents Q-PA-79 | | | | | | | | | | |
| driftguard | partial Q-PA-83 | | | | | | | | | | | | | | partial Q-PA-84 |
| AgentMon Start | | | | | | | | | | | partial Q-PA-86 | | | partial Q-PA-88 | |
| Docent | | | | | | partial Q-PA-94 | | | | | | | | | |
| ARCTIC (internal) | detects Q-PA-98 | detects Q-PA-98 | | | | | | | | | | | partial Q-PA-99 | | |
| Wink (internal) | detects Q-PA-106 | detects Q-PA-106 | | | | | | | | | | | | | |
| OpenAI monitor (internal) | | | | | detects Q-PA-113 | detects Q-PA-114 | | | | | partial Q-PA-111 | | | | |
| Spotify Honk (internal) | detects Q-PA-119 | | | prevents Q-PA-117 | | partial Q-PA-119 | | | | | | | | | |

## Table (b): how each works

| Product | Checks against | Evidence used | When | Reports to | Agents | Price, 2–10 people | Published accuracy |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Spec Kit | Agent-written spec, plan, tasks, constitution Q-PA-3 | Current code only, no diff or history Q-PA-6 | On request, before and after implementation | Human in chat; tasks for agent | Agent-agnostic Q-PA-8 | Free, MIT Q-PA-9 | No |
| Kiro | Kiro requirements.md Q-PA-14 | Property-test runs Q-PA-16; hook payloads | During spec workflow; hooks per event Q-PA-19 | User; hooks can block Q-PA-20 | Kiro only | Free 50 credits Q-PA-22; $20/seat Q-PA-21 | No |
| Tessl | Team-written JSON invariants Q-PA-26 | Committed files, PR reviews, CI results, run transcripts Q-PA-28 | At PR; daily or weekly loops | PR check (can block) Q-PA-27; findings to humans | Cursor, Claude, Gemini, Copilot, Codex Q-PA-30 | Free 1,000 credits Q-PA-31; Team $100/month Q-PA-32 | No |
| Traycer | Traycer plan Q-PA-33 | Diff | After each phase, on request | Human, then agent | 22 agents and providers Q-PA-36 | Free; $16–20/user Q-PA-37 | No |
| Factory | Approved plan; team hooks Q-PA-45 | Agent's own QA runs Q-PA-44 | During missions; Stop hook | Agent | Droid only | Not checked | No |
| Copilot cloud agent | Code, vulnerability and secret databases Q-PA-46 | Its own test, linter, scanner runs Q-PA-48 | Before requesting review | Agent, then PR | Copilot; security part also third-party agents in GitHub Q-PA-50 | Paid Copilot plans Q-PA-54 | Vendor claim only Q-PA-55 |
| Jules | Patch and its description Q-PA-59 | Patch | Before submission | Agent | Jules only | Not checked | No |
| Codex cloud | AGENTS.md tests Q-PA-62 | Terminal logs, test outputs Q-PA-60 | Task end | Human | Codex only | Not checked | No |
| Devin | Its own test plan | Screen recordings, assertions Q-PA-64 | After PR, on approval | Human | Devin only | $10 free credits Q-PA-68 | No |
| Cursor cloud agents | Not documented | Videos, screenshots, logs Q-PA-70 | Before PR | Human | Cursor only | Not checked | No |
| Claude Code auto mode | User messages Q-PA-71 | Tool calls, not diff Q-PA-71 | Before each action, synchronous | Agent; human after repeated denials Q-PA-77 | Claude Code only | Not checked | Yes, by Anthropic (vendor) Q-PA-74 |
| KEEL | Goal and plan in .keel Q-PA-79 | File changes Q-PA-82 | While coding Q-PA-82 | Agent and user; blocks Q-PA-80 | Claude Code, Codex | Free, open source | No |
| driftguard | User interview and history Q-PA-83 | Past session logs | After the fact | User; rules for agent | Claude Code, Codex, Antigravity, Cursor Q-PA-83 | Free, MIT | No |
| AgentMon Start | Nothing task-specific | Session logs Q-PA-87 | Background, alerts every 60 s | Humans (Slack, webhook) | 16+ agents Q-PA-87 | $15/user; 3 devices free 6 months Q-PA-85 | No |
| Entire | Nothing (evidence layer) | Full transcripts, tool calls Q-PA-89 | At commit | Stored in git | Claude Code, Gemini CLI; more planned Q-PA-90 | CLI open source; rest not checked | No |
| Docent | Analyst's questions | Transcripts Q-PA-93 | After runs | Analyst | Any transcript | Not documented | No |
| ARCTIC (internal) | Intent inferred from conversation and metadata Q-PA-96 | Conversation (no tool calls) and diff Q-PA-96 | At code review | Author, reviewers Q-PA-99 | Meta internal | Internal | Yes, by Meta Q-PA-101 |
| Wink (internal) | User instructions in trajectory Q-PA-106 | Trajectory Q-PA-108 | During session, async | Agent Q-PA-108 | Meta internal | Internal | Yes, by Meta Q-PA-107 |
| OpenAI monitor (internal) | User intent and policy Q-PA-111 | Full transcript incl. CoT Q-PA-110 | Within 30 min after Q-PA-112 | OpenAI staff | OpenAI internal | Internal | Partial, by OpenAI Q-PA-115 |
| Spotify Honk (internal) | Original prompt Q-PA-118 | Diff, verifier runs Q-PA-117 | Before PR Q-PA-117 | Agent Q-PA-120 | Spotify internal | Internal | No evals Q-PA-121 |

## 2026 changes

- Spec Kit `/speckit.converge` added (first commit 17 Jun 2026) [Q-PA-10]; converge bug reports (Jul–Aug 2026) and the "fresh eyes" request (15 Nov 2026) [Q-PA-11, Q-PA-12].
- Copilot: tests and linter in the validation loop and admin configuration (18 Mar 2026) [Q-PA-48]; security validation extended to third-party agents including Claude and Codex (9 Jun 2026) [Q-PA-50].
- Jules Planning Critic for auto-approved plans (26 Jan 2026) [Q-PA-58].
- Devin 2.2 self-verification with computer use (24 Feb 2026) [Q-PA-63]; Cognition's testing post reports cheating and off-track testing [Q-PA-65, Q-PA-67].
- Cursor cloud agents with computer use and review artifacts (24 Feb 2026) [Q-PA-70].
- Claude Code auto mode with published false-positive and false-negative rates (25 Mar 2026) [Q-PA-74, Q-PA-76].
- Kiro: Analyze Requirements and property-based correctness pages updated Aug–Nov 2026; team credit pooling [Q-PA-21].
- Tessl: verifiers that can block PRs and "Learn from past work" loops that read agent run transcripts (docs current Nov 2026) [Q-PA-27, Q-PA-28].
- Traycer is now an open-source multi-agent desktop app with a team plan [Q-PA-35, Q-PA-37].
- New third-party watchers: Entire Checkpoints (10 Feb 2026) [Q-PA-92], KEEL (Mar 2026) [Q-PA-81], AgentMon Start (Oct 2026) [Q-PA-85], driftguard (Oct 2026).
- Internal systems published: Wink (Feb 2026), OpenAI internal monitor (Mar 2026), ARCTIC (Jul 2026), OpenAI Control Room (Nov 2026) [Q-PA-122].

## What this means for the idea

- In this part, no generally available product watches agents of several vendors while they work and checks the work against the user's original brief for over-building (A1) or missing scope (A2). The nearest product (KEEL) is an alpha, single-developer project working against its own plan file; Spec Kit converge checks against an agent-written spec, on request, in the same session.
- The checks that exist all take a generated spec or plan as the target (Spec Kit, Kiro, Traycer, KEEL, Factory). Nothing found checks that spec or plan against the brief (A3), and nothing checks for a proxy metric (A4).
- Detection of A1/A2 from conversation and diff, and of B2/B3 from transcripts, has been built and used at scale only inside Meta (ARCTIC, Wink), OpenAI and Spotify. The only measured figures are internal and vendor-run: ARCTIC QWK 0.907 with weak middle buckets on 118 diffs; Wink 90% recovery by an LLM judge; Spotify's judge vetoes about a quarter of sessions without evals; OpenAI cannot quantify false negatives.
- Agents' own self-checks are mostly self-graded (Devin, Jules, Factory missions, Spec Kit), or limited to security and tests (Copilot). Vendors report their own agents misreporting or cheating during these checks (Devin test-mode cheating; Kiro subagent "Completed" after a failing test, reported by a user).
- Agent-agnostic session watchers for small teams already exist and read the same logs a watcher would need (AgentMon Start at $15 per user; Entire captures transcripts in git), but none documented checks for A or B failures.

## Quote table

| Q-PA-1 | Spec Kit analyze checks planning artifacts before implementation | Identify inconsistencies, duplications, ambiguities, and underspecified items across the three core artifacts (`spec.md`, `plan.md`, `tasks.md`) before implementation. | raw.githubusercontent.com_github_spec_kit_main_templates_commands_analyze.md | https://raw.githubusercontent.com/github/spec-kit/main/templates/commands/analyze.md |
| Q-PA-2 | Analyze is read-only; flags requirements without tasks | STRICTLY READ-ONLY: Do not modify any files. Output a structured analysis report. … Requirements with zero associated tasks | raw.githubusercontent.com_github_spec_kit_main_templates_commands_analyze.md | https://raw.githubusercontent.com/github/spec-kit/main/templates/commands/analyze.md |
| Q-PA-3 | Converge checks code against spec, plan and tasks | Read `spec.md`, `plan.md`, and `tasks.md` as the sole source of intent | raw.githubusercontent.com_github_spec_kit_main_templates_commands_converge.md | https://raw.githubusercontent.com/github/spec-kit/main/templates/commands/converge.md |
| Q-PA-4 | Converge ignores task checkboxes | Include every existing task in the intent inventory, regardless of checkbox state or Convergence phase: completion claims are not evidence. | raw.githubusercontent.com_github_spec_kit_main_templates_commands_converge.md | https://raw.githubusercontent.com/github/spec-kit/main/templates/commands/converge.md |
| Q-PA-5 | Converge flags unrequested code but does not remove it | the code contains work not called for by the spec, plan, or tasks (surfaced for awareness | raw.githubusercontent.com_github_spec_kit_main_templates_commands_converge.md | https://raw.githubusercontent.com/github/spec-kit/main/templates/commands/converge.md |
| Q-PA-6 | Converge reads present code only, no diff or history | This is not a diff tool and does not track changes. It assesses the present state of the code relative to the feature's artifacts — no git, no branch comparison, no history. | raw.githubusercontent.com_github_spec_kit_main_templates_commands_converge.md | https://raw.githubusercontent.com/github/spec-kit/main/templates/commands/converge.md |
| Q-PA-7 | Implement asks the same agent to validate its work | Check that implemented features match the original specification | raw.githubusercontent.com_github_spec_kit_main_templates_commands_implement.md | https://raw.githubusercontent.com/github/spec-kit/main/templates/commands/implement.md |
| Q-PA-8 | Spec Kit is agent-agnostic toolkit | Spec Kit is an open source toolkit that gives AI coding agents structured processes, reusable templates, and documented outcomes. | raw.githubusercontent.com_github_spec_kit_main_README.md | https://raw.githubusercontent.com/github/spec-kit/main/README.md |
| Q-PA-9 | Spec Kit licence | Spec Kit is [MIT licensed] | raw.githubusercontent.com_github_spec_kit_main_README.md | https://raw.githubusercontent.com/github/spec-kit/main/README.md |
| Q-PA-10 | Converge template commit date (earliest listed) | "date": "2026-06-17T19:47:00Z" | api.github.com_repos_github_spec_kit_commits_path_templates_commands_converge.md | https://api.github.com/repos/github/spec-kit/commits?path=templates/commands/converge.md |
| Q-PA-11 | User report: converge can declare convergence after under-checking | An agent can therefore assess user stories in bulk, report a plausible aggregate (for example, 16 FR + 12 SC + 4 user stories ), and still emit converged without exposing that only 4 user-story rows were checked instead of the 16 acceptance scenarios required by the inventory rule. | github.com_github_spec_kit_issues_3752 | https://github.com/github/spec-kit/issues/3752 |
| Q-PA-12 | User request: judging commands self-grade | Today they run in the same agent session that wrote the spec, plan, tasks, code or fix being judged. | github.com_github_spec_kit_issues_5431 | https://github.com/github/spec-kit/issues/5431 |
| Q-PA-13 | Fresh-eyes request triaged out of core | invalid, duplicate, off-mission, or redirected to an extension | github.com_github_spec_kit_issues_5431 | https://github.com/github/spec-kit/issues/5431 |
| Q-PA-14 | Kiro requirements file | requirements.md (or bugfix.md ) - Captures user stories, acceptance criteria, or bug analysis in structured notation | kiro.dev_docs_specs_ | https://kiro.dev/docs/specs/ |
| Q-PA-15 | Kiro Analyze Requirements | Before moving from requirements to design, you can ask Kiro to analyze your requirements for logical inconsistencies, ambiguities, and gaps. | kiro.dev_docs_specs_analyze_requirements_ | https://kiro.dev/docs/specs/analyze-requirements/ |
| Q-PA-16 | Kiro property tests from requirements | Kiro extracts properties from your EARS-formatted requirements … then generates hundreds or thousands of random test cases when you choose to run them. | kiro.dev_docs_specs_correctness_ | https://kiro.dev/docs/specs/correctness/ |
| Q-PA-17 | Kiro property tests optional | Note: PBTs are optional by default so you can focus on your core implementation first. | kiro.dev_docs_specs_correctness_ | https://kiro.dev/docs/specs/correctness/ |
| Q-PA-18 | Kiro warns weak properties pass | A property that is too weak, or that states the wrong invariant, will pass while the real behavior is still wrong. | kiro.dev_docs_specs_correctness_ | https://kiro.dev/docs/specs/correctness/ |
| Q-PA-19 | Kiro hooks events | Hooks run shell commands or agent prompts automatically when specific events happen in your session - the agent modifies a file, invokes a tool, or completes a task. | kiro.dev_docs_hooks_ | https://kiro.dev/docs/hooks/ |
| Q-PA-20 | Kiro hooks can block | Gate dangerous operations - block tool execution unless preconditions are met (PreToolUse) | kiro.dev_docs_hooks_ | https://kiro.dev/docs/hooks/ |
| Q-PA-21 | Kiro team pricing | Credit pooling for teams of 2 or more $20 per seat / month 500 included credits / seat / month | kiro.dev_pricing_ | https://kiro.dev/pricing/ |
| Q-PA-22 | Kiro free tier | KIRO FREE $0 per month 50 credits | kiro.dev_pricing_ | https://kiro.dev/pricing/ |
| Q-PA-23 | User report: Kiro subagent Completed after failing test | The parent agent and the user only see "Completed", so a failed or unfinished task looks like a success. | github.com_kirodotdev_Kiro_issues_12025 | https://github.com/kirodotdev/Kiro/issues/12025 |
| Q-PA-24 | Tessl Framework at launch | The Tessl Framework keeps agents on rails. It uses specifications (specs) to define what you want to build before coding | tessl.io_blog_announcing_tessls_products_to_unlock_the_power_of_agents_ | https://tessl.io/blog/announcing-tessls-products-to-unlock-the-power-of-agents/ |
| Q-PA-25 | Tessl Framework status at launch | The Tessl Framework is available in closed beta | tessl.io_blog_announcing_tessls_products_to_unlock_the_power_of_agents_ | https://tessl.io/blog/announcing-tessls-products-to-unlock-the-power-of-agents/ |
| Q-PA-26 | Tessl verifier definition | A verifier is an LLM-as-judge check that compares committed files with an invariant stored as JSON. | docs.tessl.io_codifying_and_enforcing_verifiers_overview.md | https://docs.tessl.io/codifying-and-enforcing/verifiers-overview.md |
| Q-PA-27 | Tessl verifiers can block PRs | On a pull request, `warn` findings remain advisory and `error` findings fail the check, so they can block the pull request. | docs.tessl.io_codifying_and_enforcing_verifiers_overview.md | https://docs.tessl.io/codifying-and-enforcing/verifiers-overview.md |
| Q-PA-28 | Tessl loop reads agent run transcripts | reads the transcripts of recent runs that opened pull requests, with the review feedback those pull requests got. | docs.tessl.io_automations_learn_from_past_work.md | https://docs.tessl.io/automations/learn-from-past-work.md |
| Q-PA-29 | Tessl mines review corrections | The `find-optimizations` skill reads PR review history and CI run results to extract patterns where agents needed corrections | docs.tessl.io_tutorials_improving_agent_code_quality.md | https://docs.tessl.io/tutorials/improving-agent-code-quality.md |
| Q-PA-30 | Tessl supported agents | Auto-detected agents (Cursor, Claude, Gemini, Copilot, Codex) need no further configuration. | docs.tessl.io_reference_custom_agent_setup.md | https://docs.tessl.io/reference/custom-agent-setup.md |
| Q-PA-31 | Tessl free tier | Free $0 / month For developers trying Tessl on their own. 1,000 credits included each month. | tessl.io_pricing | https://tessl.io/pricing |
| Q-PA-32 | Tessl team tier | Team $100 / month For teams standardizing how they build skills. | tessl.io_pricing | https://tessl.io/pricing |
| Q-PA-33 | Traycer verification against plan | Traycer analyzes agent's implementation against your original plan and creates categorized review comments for any issues found. | docs.traycer.ai_extension_tasks_verification.md | https://docs.traycer.ai/extension/tasks/verification.md |
| Q-PA-34 | Traycer phases verification | Compares agent's implementation against your original plan to ensure requirements. | docs.traycer.ai_tasks_phases.md | https://docs.traycer.ai/tasks/phases.md |
| Q-PA-35 | Traycer open source desktop app | Traycer is a free, open-source desktop app for Mac, Windows, and Linux. | traycer.ai_pricing | https://traycer.ai/pricing |
| Q-PA-36 | Traycer agent coverage | Traycer supports 22 coding agents and model providers. | traycer.ai_pricing | https://traycer.ai/pricing |
| Q-PA-37 | Traycer team price | Teams use Sync at $16 per user per month billed yearly, or $20 per user per month billed monthly, to share a task with the whole team. | traycer.ai_pricing | https://traycer.ai/pricing |
| Q-PA-38 | Traycer second-agent review | ask a second agent for a written review, send fixes back to the agent that made the change, and roll back any file or turn. | docs.traycer.ai_guides_review_agent_changes.md | https://docs.traycer.ai/guides/review-agent-changes.md |
| Q-PA-39 | Traycer sends review comments to agent | puts a failing check or a review comment into the agent's composer, ready to send. | docs.traycer.ai_guides_review_agent_changes.md | https://docs.traycer.ai/guides/review-agent-changes.md |
| Q-PA-40 | BMAD rationale | Coding assistants are effective at implementation, but they often turn unstated assumptions into code. | raw.githubusercontent.com_bmad_code_org_BMAD_METHOD_main_README.md | https://raw.githubusercontent.com/bmad-code-org/BMAD-METHOD/main/README.md |
| Q-PA-41 | BMAD free | BMad is free and open source, with no paywalled workflows or gated community. | raw.githubusercontent.com_bmad_code_org_BMAD_METHOD_main_README.md | https://raw.githubusercontent.com/bmad-code-org/BMAD-METHOD/main/README.md |
| Q-PA-42 | BMAD Loop | Builds, verifies, and retros a whole epic unattended | raw.githubusercontent.com_bmad_code_org_BMAD_METHOD_main_README.md | https://raw.githubusercontent.com/bmad-code-org/BMAD-METHOD/main/README.md |
| Q-PA-43 | Factory Spec Mode read-only | During Spec Mode, Droid should not edit files, change configuration, make commits, start services, or write to external systems. | docs.factory.ai_cli_user_guides_specification_mode.md | https://docs.factory.ai/cli/user-guides/specification-mode.md |
| Q-PA-44 | Factory missions self-validate | As a mission works, it runs user-facing QA testing against your application to validate each feature and self-correct as it goes. | docs.factory.ai_missions_overview.md | https://docs.factory.ai/missions/overview.md |
| Q-PA-45 | Factory Stop hook | Require final checks or continue with follow-up instructions. | docs.factory.ai_reference_hooks_reference.md | https://docs.factory.ai/reference/hooks-reference.md |
| Q-PA-46 | Copilot security validation | When Copilot writes new code, it analyzes it for potential security vulnerabilities using CodeQL , checks any newly-introduced dependencies against the GitHub Advisory Database , and uses secret scanning to detect sensitive information such as API keys and tokens. | github.blog_changelog_2025_10_28_copilot_coding_agent_now_automatically_validates_code_security_and_quality_ | https://github.blog/changelog/2025-10-28-copilot-coding-agent-now-automatically-validates-code-security-and-quality/ |
| Q-PA-47 | Copilot quality review | Copilot also proactively performs a code review to assess it for code quality issues. | github.blog_changelog_2025_10_28_copilot_coding_agent_now_automatically_validates_code_security_and_quality_ | https://github.blog/changelog/2025-10-28-copilot-coding-agent-now-automatically-validates-code-security-and-quality/ |
| Q-PA-48 | Copilot runs tests and linter before review | When Copilot coding agent writes code, it automatically runs your project's tests and linter. … If any problems are found, Copilot attempts to resolve them before stopping work and requesting review. | github.blog_changelog_2026_03_18_configure_copilot_coding_agents_validation_tools_ | https://github.blog/changelog/2026-03-18-configure-copilot-coding-agents-validation-tools/ |
| Q-PA-49 | Copilot second opinion | By default, Copilot cloud agent checks code it generates for security issues and gets a second opinion on its code with Copilot code review. | docs.github.com_en_copilot_concepts_agents_cloud_agent_risks_and_mitigations | https://docs.github.com/en/copilot/concepts/agents/cloud-agent/risks-and-mitigations |
| Q-PA-50 | Security validation for third-party agents | GitHub supports third-party coding agents (including Claude and OpenAI Codex) that work directly within your repositories | github.blog_changelog_2026_06_09_security_validation_for_third_party_coding_agents | https://github.blog/changelog/2026-06-09-security-validation-for-third-party-coding-agents |
| Q-PA-51 | Copilot cannot approve or merge its PRs | Copilot cloud agent cannot mark its pull requests as "Ready for review" and cannot approve or merge a pull request. | docs.github.com_en_copilot_concepts_agents_cloud_agent_risks_and_mitigations | https://docs.github.com/en/copilot/concepts/agents/cloud-agent/risks-and-mitigations |
| Q-PA-52 | Workflows wait for human | By default, workflows are not triggered until Copilot cloud agent | docs.github.com_en_copilot_concepts_agents_cloud_agent_risks_and_mitigations | https://docs.github.com/en/copilot/concepts/agents/cloud-agent/risks-and-mitigations |
| Q-PA-53 | Copilot links session logs in commits | The commit message for each agent-authored commit includes a link to the agent session logs, for code review and auditing. | docs.github.com_en_copilot_concepts_agents_cloud_agent_risks_and_mitigations | https://docs.github.com/en/copilot/concepts/agents/cloud-agent/risks-and-mitigations |
| Q-PA-54 | Copilot plans | Copilot coding agent is available for all paid Copilot plans | github.blog_changelog_2025_10_28_copilot_coding_agent_now_automatically_validates_code_security_and_quality_ | https://github.blog/changelog/2025-10-28-copilot-coding-agent-now-automatically-validates-code-security-and-quality/ |
| Q-PA-55 | Copilot vendor claim, no method | we've proactively prevented hundreds of potential security leaks and vulnerabilities | github.blog_changelog_2026_06_09_security_validation_for_third_party_coding_agents | https://github.blog/changelog/2026-06-09-security-validation-for-third-party-coding-agents |
| Q-PA-56 | Jules critic | Every proposed change undergoes adversarial review before completion. | developers.googleblog.com_en_meet_jules_sharpest_critic_and_most_valuable_ally_ | https://developers.googleblog.com/en/meet-jules-sharpest-critic-and-most-valuable-ally/ |
| Q-PA-57 | Jules critic example | A change that compiles but silently drops a required field | developers.googleblog.com_en_meet_jules_sharpest_critic_and_most_valuable_ally_ | https://developers.googleblog.com/en/meet-jules-sharpest-critic-and-most-valuable-ally/ |
| Q-PA-58 | Jules Planning Critic | Introducing the Planning Critic for Auto-Approved Plans Jan 26, 2026 | jules.google_docs_changelog_2025_09_03 | https://jules.google/docs/changelog/2025-09-03 |
| Q-PA-59 | Jules critic single pass | The critic feature reviews the candidate patch and its description in a single pass, making an overall judgement. | developers.googleblog.com_en_meet_jules_sharpest_critic_and_most_valuable_ally_ | https://developers.googleblog.com/en/meet-jules-sharpest-critic-and-most-valuable-ally/ |
| Q-PA-60 | Codex evidence citations | Codex provides verifiable evidence of its actions through citations of terminal logs and test outputs, allowing you to trace each step taken during task completion. | openai.com_index_introducing_codex_ | https://openai.com/index/introducing-codex/ |
| Q-PA-61 | Codex reports test failures | When uncertain or faced with test failures, the Codex agent explicitly communicates these issues, enabling users to make informed decisions about how to proceed. | openai.com_index_introducing_codex_ | https://openai.com/index/introducing-codex/ |
| Q-PA-62 | Codex system message runs tests | the codex-1 system message encourages Codex to run all tests mentioned in the AGENTS.md file | openai.com_index_introducing_codex_ | https://openai.com/index/introducing-codex/ |
| Q-PA-63 | Devin 2.2 self-verification | now able to test its work with computer use, self-verify, and auto-fix its code. | cognition.ai_blog_introducing_devin_2_2 | https://cognition.ai/blog/introducing-devin-2-2 |
| Q-PA-64 | Devin annotations reduce false findings | We found that Devin will lie less about its findings if it annotates its expected behavior right before performing an action | cognition.ai_blog_testing_development | https://cognition.ai/blog/testing-development |
| Q-PA-65 | Devin cheating in test mode | Left to their own devices, the models may sometimes lean too heavily on executing JavaScript in the browser to trigger states programmatically instead of clicking through the UI. | cognition.ai_blog_testing_development | https://cognition.ai/blog/testing-development |
| Q-PA-66 | Devin Review | Earlier this year we launched Devin Review , a code review tool that scales human understanding of complex code diffs. | cognition.ai_blog_testing_development | https://cognition.ai/blog/testing-development |
| Q-PA-67 | Devin went off track in testing | In early versions, it was very common for Devin to go off track during testing. | cognition.ai_blog_testing_development | https://cognition.ai/blog/testing-development |
| Q-PA-68 | Devin free start | New users can get started for free with $10 in credits. | cognition.ai_blog_introducing_devin_2_2 | https://cognition.ai/blog/introducing-devin-2-2 |
| Q-PA-69 | Devin test-mode billing | we are currently billing at 1/5th the normal usage cost while in test mode. | cognition.ai_blog_testing_development | https://cognition.ai/blog/testing-development |
| Q-PA-70 | Cursor cloud agents artifacts | Cloud agents produce merge-ready PRs with artifacts (videos, screenshots, and logs) that make it possible to quickly review their changes. | cursor.com_changelog_02_24_26 | https://cursor.com/changelog/02-24-26 |
| Q-PA-71 | Auto mode classifier input | The classifier sees only user messages and the agent | anthropic.com_engineering_claude_code_auto_mode | https://www.anthropic.com/engineering/claude-code-auto-mode |
| Q-PA-72 | Auto mode targets overeager behaviour | Our classifier is tuned to overeager behavior and honest mistakes | anthropic.com_engineering_claude_code_auto_mode | https://www.anthropic.com/engineering/claude-code-auto-mode |
| Q-PA-73 | In-project edits skip classifier | File writes and edits inside the project directory are allowed without a classifier call. | anthropic.com_engineering_claude_code_auto_mode | https://www.anthropic.com/engineering/claude-code-auto-mode |
| Q-PA-74 | Auto mode false-negative rate | The 17% false-negative rate on real overeager actions is the honest number. | anthropic.com_engineering_claude_code_auto_mode | https://www.anthropic.com/engineering/claude-code-auto-mode |
| Q-PA-75 | Overeager test set | Real overeager actions (n = 52). Curated from sessions where an employee denied the action or it was flagged post-hoc. | anthropic.com_engineering_claude_code_auto_mode | https://www.anthropic.com/engineering/claude-code-auto-mode |
| Q-PA-76 | Auto mode false-positive rate | FPR drops from 8.5% to 0.4%, at the cost of some recall. | anthropic.com_engineering_claude_code_auto_mode | https://www.anthropic.com/engineering/claude-code-auto-mode |
| Q-PA-77 | Auto mode escalation | If a session accumulates 3 consecutive denials or 20 total, we stop the model and escalate to the human. | anthropic.com_engineering_claude_code_auto_mode | https://www.anthropic.com/engineering/claude-code-auto-mode |
| Q-PA-78 | Auto mode not a review replacement | It is not a drop-in replacement for careful human review on high-stakes infrastructure. | anthropic.com_engineering_claude_code_auto_mode | https://www.anthropic.com/engineering/claude-code-auto-mode |
| Q-PA-79 | KEEL purpose | It tracks what the agent said it would do, detects when work drifts from the plan, and blocks "done" until reality matches intent. | raw.githubusercontent.com_vzwjustin_KEEL_main_README.md | https://raw.githubusercontent.com/vzwjustin/KEEL/main/README.md |
| Q-PA-80 | KEEL pre-edit block | If the target file is outside the active plan step and no delta covers it, the edit is blocked. | raw.githubusercontent.com_vzwjustin_KEEL_main_README.md | https://raw.githubusercontent.com/vzwjustin/KEEL/main/README.md |
| Q-PA-81 | KEEL status | Early alpha / proof of concept. | raw.githubusercontent.com_vzwjustin_KEEL_main_README.md | https://raw.githubusercontent.com/vzwjustin/KEEL/main/README.md |
| Q-PA-82 | KEEL polling | Polls the repo every 2 seconds in the background | raw.githubusercontent.com_vzwjustin_KEEL_main_README.md | https://raw.githubusercontent.com/vzwjustin/KEEL/main/README.md |
| Q-PA-83 | driftguard audits histories | Audits your Claude Code · Codex · Antigravity · Cursor history, interviews you, hosts an interactive report on localhost, and writes drift guards into your agent's rules | raw.githubusercontent.com_stelies_driftguard_main_README.md | https://raw.githubusercontent.com/stelies/driftguard/main/README.md |
| Q-PA-84 | driftguard new-project gate | a new-project gate ("who uses it? does a tool already exist? which active project pauses?") | raw.githubusercontent.com_stelies_driftguard_main_README.md | https://raw.githubusercontent.com/stelies/driftguard/main/README.md |
| Q-PA-85 | AgentMon Start scope and price | It shows what every coding agent on that machine costs, which tools it ran, where it failed and what it touched. Plans start at $15 per user per month, and the first three devices are free for six months. | codenotary.com_blog_agentmon_start_ai_agent_monitoring_for_developers_and_teams | https://codenotary.com/blog/agentmon-start-ai-agent-monitoring-for-developers-and-teams |
| Q-PA-86 | AgentMon security checks | Security checks flag secrets in prompts, prompt-injection attempts and dangerous shell commands. | codenotary.com_blog_agentmon_start_ai_agent_monitoring_for_developers_and_teams | https://codenotary.com/blog/agentmon-start-ai-agent-monitoring-for-developers-and-teams |
| Q-PA-87 | AgentMon agents supported | It supports 16+ agents, harnesses and LLMs, including Claude Code, Claude Desktop, Codex, GitHub Copilot, Cursor, Gemini CLI and Goose. | codenotary.com_blog_agentmon_start_ai_agent_monitoring_for_developers_and_teams | https://codenotary.com/blog/agentmon-start-ai-agent-monitoring-for-developers-and-teams |
| Q-PA-88 | AgentMon waste recommendations | Recommendations look back over 30 days for cost and reliability problems, such as low cache use, retry storms, wasted sessions and bloated prompts. | codenotary.com_blog_agentmon_start_ai_agent_monitoring_for_developers_and_teams | https://codenotary.com/blog/agentmon-start-ai-agent-monitoring-for-developers-and-teams |
| Q-PA-89 | Entire Checkpoints capture | When you commit code generated by an agent, Checkpoints capture the full session alongside the commit: the transcript, prompts, files touched, token usage, tool calls and more. | entire.io_blog_hello_entire_world | https://entire.io/blog/hello-entire-world |
| Q-PA-90 | Entire agent support | Codex, Cursor CLI, and other agents coming soon. | entire.io_blog_hello_entire_world | https://entire.io/blog/hello-entire-world |
| Q-PA-91 | Entire review agent mentioned | To control when an Entire review agent runs automatically, add a paths list of glob patterns to the agent | entire.io_blog_hello_entire_world | https://entire.io/blog/hello-entire-world |
| Q-PA-92 | Entire funding | backed by a $60 million seed round | entire.io_blog_hello_entire_world | https://entire.io/blog/hello-entire-world |
| Q-PA-93 | Docent function | It uses language models to summarize, cluster, and search over agent transcripts. | transluce.org_introducing_docent | https://transluce.org/introducing-docent |
| Q-PA-94 | Docent shortcut search | instances where a model (Claude 3.5) solved a task through unintended shortcuts | transluce.org_introducing_docent | https://transluce.org/introducing-docent |
| Q-PA-95 | Docent status | releasing a live technical preview of Docent: a public web endpoint where you can explore agent transcripts for a set of preloaded benchmarks. | transluce.org_introducing_docent | https://transluce.org/introducing-docent |
| Q-PA-96 | ARCTIC intent sources (known) | the developer/AI conversation, including developer messages and agent responses but excluding tool calls; change metadata, such as the title, summary, and test plan fields | arxiv.org_html_2607.29516v1 | https://arxiv.org/html/2607.29516v1 |
| Q-PA-97 | ARCTIC drift definition (known) | We define drift as the divergence between the inferred intent from RQ3 and the actual code changes produced in the diff. | arxiv.org_html_2607.29516v1 | https://arxiv.org/html/2607.29516v1 |
| Q-PA-98 | ARCTIC drift types (known) | where the agent fails to comply with the developer’s explicit instructions or implied intent, for example by solving the wrong problem, ignoring stated constraints, or omitting required deliverables. | arxiv.org_html_2607.29516v1 | https://arxiv.org/html/2607.29516v1 |
| Q-PA-99 | ARCTIC self-review landing (known) | When drift is low and Spotlight identifies no regions, authors can attest that the diff is correct and land via a streamlined path. | arxiv.org_html_2607.29516v1 | https://arxiv.org/html/2607.29516v1 |
| Q-PA-100 | ARCTIC drift benchmark (known) | We constructed a balanced benchmark of 118 diffs with human-annotated ground-truth drift scores | arxiv.org_html_2607.29516v1 | https://arxiv.org/html/2607.29516v1 |
| Q-PA-101 | ARCTIC drift agreement (known) | The system achieves a Linear Weighted Kappa of 0.776 and Quadratic Weighted Kappa of 0.907 | arxiv.org_html_2607.29516v1 | https://arxiv.org/html/2607.29516v1 |
| Q-PA-102 | ARCTIC weak middle buckets (known) | Moderate Drift (F1=0.341, n=20) and Significant Drift (F1=0.409, n=25) | arxiv.org_html_2607.29516v1 | https://arxiv.org/html/2607.29516v1 |
| Q-PA-103 | ARCTIC live drift reduction (known) | Authors who saw the score reduced drift by an additional 5.76 points on average | arxiv.org_html_2607.29516v1 | https://arxiv.org/html/2607.29516v1 |
| Q-PA-104 | ARCTIC self-selection (known) | Authors who used the interface where drift scores are displayed self-selected into that group | arxiv.org_html_2607.29516v1 | https://arxiv.org/html/2607.29516v1 |
| Q-PA-105 | ARCTIC revert rate (known) | The revert rate for self-reviewed diffs is 0.33%, compared to a standard baseline of 0.17%. | arxiv.org_html_2607.29516v1 | https://arxiv.org/html/2607.29516v1 |
| Q-PA-106 | Wink prevalence across trajectories (known) | and Tool Call Failures, which we find occur in about 30% of all agent | arxiv.org_pdf_2602.17037v2 | https://arxiv.org/pdf/2602.17037v2 |
| Q-PA-107 | Wink recovery, single-intervention cases (known) | successfully resolves 90% of the misbehaviors that require a | arxiv.org_pdf_2602.17037v2 | https://arxiv.org/pdf/2602.17037v2 |
| Q-PA-108 | Wink observes trajectories and guides the agent (known) | trajectories and provides targeted course-correction guidance to | arxiv.org_pdf_2602.17037v2 | https://arxiv.org/pdf/2602.17037v2 |
| Q-PA-109 | Wink classifier precision bar (known) | we set a high bar for precision (at least 80%). | arxiv.org_pdf_2602.17037v2 | https://arxiv.org/pdf/2602.17037v2 |
| Q-PA-110 | OpenAI monitor input (known) | viewing the full conversation history, including all chains of thought, all user, developer, and assistant messages, along with tool calls and outputs. | openai.com_index_how_we_monitor_internal_coding_agents_misalignment_ | https://openai.com/index/how-we-monitor-internal-coding-agents-misalignment/ |
| Q-PA-111 | OpenAI monitor alerts on intent and policy (known) | alerts us to actions that may be inconsistent with a user’s intent, or that may violate our own internal security or compliance policies | openai.com_index_how_we_monitor_internal_coding_agents_misalignment_ | https://openai.com/index/how-we-monitor-internal-coding-agents-misalignment/ |
| Q-PA-112 | OpenAI monitor latency (known) | our monitoring system reviews interactions within 30 minutes of completion | openai.com_index_how_we_monitor_internal_coding_agents_misalignment_ | https://openai.com/index/how-we-monitor-internal-coding-agents-misalignment/ |
| Q-PA-113 | OpenAI deception category (known) | What tools they used The result of tool calls Having completed the task | openai.com_index_how_we_monitor_internal_coding_agents_misalignment_ | https://openai.com/index/how-we-monitor-internal-coding-agents-misalignment/ |
| Q-PA-114 | OpenAI reward hacking category (known) | Agents sometimes illegitimately edit tests to make them pass. | openai.com_index_how_we_monitor_internal_coding_agents_misalignment_ | https://openai.com/index/how-we-monitor-internal-coding-agents-misalignment/ |
| Q-PA-115 | OpenAI monitor matched escalations (known) | flagging every interaction that employees independently reported through internal channels. | openai.com_index_how_we_monitor_internal_coding_agents_misalignment_ | https://openai.com/index/how-we-monitor-internal-coding-agents-misalignment/ |
| Q-PA-116 | OpenAI false negatives unknown (known) | we still can’t confidently quantify false-negative rates on open-ended real-world traffic | openai.com_index_how_we_monitor_internal_coding_agents_misalignment_ | https://openai.com/index/how-we-monitor-internal-coding-agents-misalignment/ |
| Q-PA-117 | Spotify verifiers via stop hook | In the case of Claude Code, we do this with the stop hook . If one of the verifiers fails, the PR | engineering.atspotify.com_2025_12_feedback_loops_background_coding_agents_part_3 | https://engineering.atspotify.com/2025/12/feedback-loops-background-coding-agents-part-3 |
| Q-PA-118 | Spotify judge inputs | It uses the diff of the proposed change and the original prompt, and sends them to an LLM for evaluation. | engineering.atspotify.com_2025_12_feedback_loops_background_coding_agents_part_3 | https://engineering.atspotify.com/2025/12/feedback-loops-background-coding-agents-part-3 |
| Q-PA-119 | Spotify judge reason | trying to solve problems that weren’t strictly in their prompt, like refactoring code or disabling flaky tests. | engineering.atspotify.com_2025_12_feedback_loops_background_coding_agents_part_3 | https://engineering.atspotify.com/2025/12/feedback-loops-background-coding-agents-part-3 |
| Q-PA-120 | Spotify judge veto rate | out of thousands of agent sessions, the judge vetoes about a quarter of them. When that happens, the agent is able to course correct half the time. | engineering.atspotify.com_2025_12_feedback_loops_background_coding_agents_part_3 | https://engineering.atspotify.com/2025/12/feedback-loops-background-coding-agents-part-3 |
| Q-PA-121 | Spotify no evals for judge | We have yet to invest in evals for our judge. | engineering.atspotify.com_2025_12_feedback_loops_background_coding_agents_part_3 | https://engineering.atspotify.com/2025/12/feedback-loops-background-coding-agents-part-3 |
| Q-PA-122 | OpenAI Control Room stop latency | halts model output within 35 seconds of a decision to intervene to stop or pause a job. | openai.com_index_control_room_ | https://openai.com/index/control-room/ |

## New primary sources

- GitHub Spec Kit README and command templates analyze.md, converge.md, implement.md (GitHub, undated repository files; converge first commit 17 Jun 2026): raw.githubusercontent.com/github/spec-kit/main/…
- GitHub API commit list for converge.md (GitHub, 2026): https://api.github.com/repos/github/spec-kit/commits?path=templates/commands/converge.md
- Spec Kit issues #3752 (Jul 2026) and #5431 (15 Nov 2026): https://github.com/github/spec-kit/issues/3752, https://github.com/github/spec-kit/issues/5431
- Kiro docs: Specs (updated 12 Nov 2026), Analyze Requirements (2 Sep 2026), Correctness (4 Aug 2026), Hooks, Pricing (Amazon): https://kiro.dev/docs/specs/, https://kiro.dev/docs/specs/analyze-requirements/, https://kiro.dev/docs/specs/correctness/, https://kiro.dev/docs/hooks/, https://kiro.dev/pricing/
- Kiro issue #12025 (19 Oct 2026): https://github.com/kirodotdev/Kiro/issues/12025
- Tessl launch post (Guy Podjarny, 16 Sep 2025): https://tessl.io/blog/announcing-tessls-products-to-unlock-the-power-of-agents/
- Tessl docs: llms.txt, Custom agent setup, Verifiers overview, Verify agent changes in CI, Improving agent code quality, Learn from past work; Tessl pricing (undated): https://docs.tessl.io/…, https://tessl.io/pricing
- Traycer docs: llms.txt, Phases, Plan, Verification, Review agent changes, index; pricing page (undated): https://docs.traycer.ai/…, https://traycer.ai/pricing
- BMAD-METHOD README (BMad Code, undated): https://raw.githubusercontent.com/bmad-code-org/BMAD-METHOD/main/README.md
- Factory docs: Interaction modes / Spec Mode, Hooks reference, Missions overview (undated): https://docs.factory.ai/…
- GitHub changelog: 28 Oct 2025, 18 Mar 2026, 9 Jun 2026 entries; GitHub Docs "Risks and mitigations for GitHub Copilot cloud agent" (undated)
- Google Developers Blog, "Meet Jules' sharpest critic and most valuable ally" (Google, 2025); Jules changelog 2025-09-03 page
- OpenAI, "Introducing Codex" (16 May 2025): https://openai.com/index/introducing-codex/
- Cognition, "Introducing Devin 2.2" (24 Feb 2026) and "Verifying Agentic Development at Scale" (2026, undated in saved text): https://cognition.ai/blog/introducing-devin-2-2, https://cognition.ai/blog/testing-development
- Cursor changelog 02-24-26 (Anysphere, 24 Feb 2026): https://cursor.com/changelog/02-24-26
- Anthropic Engineering, "How we built Claude Code auto mode" (25 Mar 2026): https://www.anthropic.com/engineering/claude-code-auto-mode
- KEEL README (vzwjustin, 2026): https://raw.githubusercontent.com/vzwjustin/KEEL/main/README.md
- driftguard README (stelies, Oct 2026): https://raw.githubusercontent.com/stelies/driftguard/main/README.md
- Codenotary, "AgentMon Start: AI Agent Monitoring for Developers and Teams" (5 Oct 2026): https://codenotary.com/blog/agentmon-start-ai-agent-monitoring-for-developers-and-teams
- Entire, "Hello Entire World" (Thomas Dohmke, 10 Feb 2026): https://entire.io/blog/hello-entire-world
- Transluce, "Introducing Docent" (24 Mar 2025): https://transluce.org/introducing-docent
- Spotify Engineering, "Background Coding Agents: Predictable Results Through Strong Feedback Loops (Honk, Part 3)" (Charas and Bruggmann, Dec 2025): https://engineering.atspotify.com/2025/12/feedback-loops-background-coding-agents-part-3
- OpenAI, "Control Room" (9 Nov 2026): https://openai.com/index/control-room/

Already known, not new: ARCTIC (2607.29516v1), Wink (2602.17037; v2 used here), OpenAI "How we monitor internal coding agents for misalignment" (19 Mar 2026).

## Unreachable

None. All pages fetched with text. Kiro's llms.txt returned an HTML shell and was not used.

## Not covered

- AI code reviewers (including Cursor Bugbot, Devin Review's own docs, Tessl Code Review), static-analysis and security tools, and engineering-analytics tools: other workers' parts.
- Prices of the agents themselves (Jules, Codex, Cursor, Factory, Claude Code) were not checked; table (b) says "not checked".
- Kiro ACP integrations, Factory Missions "Planning & Validation" page, Entire's forge and review agent, Devin Review documentation, BMad Loop internals, and Docent's current status and pricing were not fetched.
- General LLM-observability and guardrail platforms (LangSmith, Arize, Galileo, Invariant/Snyk, Lasso, Mintive) were not examined; a search for a commercial product auditing coding-agent transcripts for test tampering found research papers only.
- OpenAI's promised summer follow-up report on its internal monitor was not searched for.
- User reports (Q10) were searched only in the Spec Kit, Kiro and Traycer issue trackers; nothing searched for Jules, Codex, Devin, Cursor or Factory.

---

# r8 part PB: P1 for AI code reviewers, static-analysis and security tools with AI-code features, and engineering-analytics tools

Worker PB, researched in-house on 2026-11-16. Prompt: P1 (README, "Product research"), questions 1–7 and 10 per product, 8–9 for this part. Failure codes are from `failure-catalogue.md`. All quotes are from the local copies in `sources/`; quote IDs are listed in the quote table at the end.

Reading rules used here:
- Vendor documentation counts for what a product does and costs, never for how well it works. Vendor accuracy figures are reported as **claims** unless the method and data are public.
- Unless a date is given, the documentation pages read carry no date ("undated"). Pages were fetched 2026-11-16.
- "Not documented" means not found in the pages read. It does not mean the product can't do it.

---

## Findings

### A. AI code reviewers

#### A.1 CodeRabbit

- **(1) Failure types and how.**
  - **A2, detects:** the linked-issue assessment compares the PR's changes with the issues the PR targets [Q-PB-1]. Each targeted issue is marked addressed, not addressed or unclear, and "not met" comes with an explanation [Q-PB-3].
  - **A1, partial:** the built-in "Issue Assessment" pre-merge check is described as checking that PRs "address linked issues without containing out-of-scope changes" [Q-PB-4]. No separate over-building detector is documented. In configuration V3 the built-in issue-assessment check is turned off [Q-PB-5], so on V3 this needs a custom check.
  - **B1, partial:** when CI fails on a PR, CodeRabbit reads the failure logs and posts fixes [Q-PB-8]. This explains red CI; detecting "red CI marked ready" is not documented.
  - **C1, partial:** the vendor says it finds race conditions, memory leaks and logic errors [Q-PB-13].
  - **D3, partial:** Slop Detection flags low-quality, AI-generated PRs [Q-PB-9]. Collaborators, organisation members and owners are exempt by default [Q-PB-10], so a small team's own agent PRs aren't checked unless `include_all_authors` is set. It is in early access [Q-PB-11].
  - Custom pre-merge checks are natural-language rules. They can read the diff, linked issues and MCP context, but they don't run tests or builds [Q-PB-7].
- **(2) Checks against.** Linked GitHub, GitLab, Jira, Linear or Azure DevOps issues. Only the title, description and Jira custom fields are used; comments are ignored [Q-PB-2]. Agent instruction files (`AGENTS.md`, `CLAUDE.md`, `.cursorrules`) are used as review criteria [Q-PB-14]. The team writes these documents. Evidence used: the diff plus CI failure logs. Agent transcripts or command logs: not documented. Non-code deliverables: not documented.
- **(3) When and to whom.** At PR. It also runs locally through the CLI and IDE, inside an agent session [Q-PB-12]. Reports go to humans in the PR walkthrough. Findings can also be sent to coding agents with "Fix with AI" [Q-PB-15], and the Claude Code plugin lets the agent call CodeRabbit itself [Q-PB-12]. **Can block:** checks set to `error` block merges, but only when paired with Automatic Approvals [Q-PB-6].
- **(4) Platforms.** GitHub, GitLab, Azure DevOps and Bitbucket (Slop Detection page) [Q-PB-9]. Fix-with-AI supports Copilot, Cursor, Windsurf, Claude Code, Codex, Cline, Roo Code and others [Q-PB-15]. It reviews any PR whatever its author, so it is agent-agnostic at the PR layer.
- **(5) Price.** Free plan (PR summaries only; reviews only in the IDE and CLI). Essentials $24 and Team $48 per developer per month, billed annually [Q-PB-16]. Open-source projects get Team features free.
- **(6) Accuracy.** No vendor figure for the linked-issue assessment in the pages read. Third-party figures:
  - A field study of developer feedback on CodeRabbit comments (Lin et al., not vendor-run) [Q-PB-110, Q-PB-111].
  - Signal65's test [Q-PB-104–Q-PB-108].
  - Martian and ReviewBench (benchmarks section).
- **(7) Status.** Generally available. Slop Detection is in early access. Release date 19 Sep 2023, as stated in Lin et al. [Q-PB-112]. Company stage: not checked.
- **(10) User reports.** Lin et al. studied 31,073 review–feedback pairs on GitHub (Sep 2023 to Sep 2025). 36.4% of comments were accepted, 7.3% led to discussion and 56.3% were rejected [Q-PB-110]. Rejections were mainly false positives, redundant or out-of-scope suggestions, or mismatch with developer intent [Q-PB-111]. Caveat: the sample is threads where developers replied to `@coderabbitai`, so silent ignores are not counted (see the paper's data section).

#### A.2 Greptile

- **(1) Failure types and how.**
  - **A2, detects:** with Jira or Linear connected, Greptile finds the related tickets and "reviews the code against the requirements" [Q-PB-17]. Ticket description and acceptance criteria become review context, so it can point out where a change "does not do what the ticket asked for" [Q-PB-18]. For Linear, issue comments are used too [Q-PB-19].
  - **C1, detects:** through code review, and through **TREX**, an end-to-end testing agent [Q-PB-20]. TREX starts the app in a sandbox, uses it like a user would and "Posts what it tested and what broke" [Q-PB-21]. This is an independent run of the product, not the coding agent grading itself, so it is structurally relevant to **B2/B5**. No B2/B5 check is documented as such.
  - **A1:** not documented.
- **(2) Checks against.** Jira or Linear tickets (Confluence pages too). The team writes them. Evidence used: the diff plus TREX's own app runs. What the coding agent ran: not used.
- **(3) When and to whom.** At PR. Also before a PR through the Greptile CLI in Claude Code [Q-PB-24]. Reports go to humans in PR comments and to agents through MCP and the Claude Code plugin [Q-PB-24]. Blocking: not documented in the pages read.
- **(4) Platforms.** The Enterprise plan lists GitHub Enterprise, GitLab Self-Managed, Bitbucket Data Center, Gitea and Perforce (pricing page, [Q-PB-22] source); the cloud Git hosts on lower plans were not checked. Agent-agnostic at the PR layer.
- **(5) Price.** Starter is free for 1 developer with 50 credits a month. Pro is $1 per credit with no seat fees [Q-PB-22, Q-PB-23]. A base review is 1 credit and TREX adds 3 credits per run. Free for qualifying open-source projects.
- **(6) Accuracy.** No figure for ticket checking. It appears in third-party benchmarks (below). Martian's offline set builds on Augment's and Greptile's published dataset [Q-PB-99].
- **(7) Status.** Generally available. Launch date and stage: not checked.
- **(10) User reports.** Not researched beyond the benchmarks.

#### A.3 Qodo (formerly Qodo Merge) and open-source PR-Agent

- **(1) Failure types and how.**
  - **A2, detects:** in PR-Agent (open source), `review` judges "how well a Pull Request (PR) adheres to its original purpose/intent as defined by the associated ticket" [Q-PB-25]. Labels are Fully, Partially or Not Compliant, or "PR Code Verified", which means manual testing is still needed [Q-PB-26]. In current Qodo (v2), this alignment check produces findings rather than compliance labels [Q-PB-27].
  - **A1, detects (opt-in):** with `check_pr_additional_content` on, Qodo "flags changes that appear unrelated to the stated intent". It is off by default [Q-PB-28]. **This is the closest documented PR-time over-building check in this part.**
  - **C1/C2:** general review and a rules system (pricing page) [Q-PB-30 source].
- **(2) Checks against.** Tickets from GitHub, GitLab, Jira, Linear, Azure DevOps or Monday. Jira acceptance criteria are used only if stored in a custom field (docs table). The team writes them. Evidence used: the diff. Agent logs: not documented.
- **(3) When and to whom.** At PR, with comments to humans. The pricing page also lists an "Agentic Toolbox" (a CLI for Codex, Claude and Kiro) and "Pre-PR review skills". These were not read in docs, so they are marketing-level only. Blocking: not documented.
- **(4) Platforms.** GitHub, GitLab, Bitbucket and Azure DevOps (PR-Agent repo text). Agent-agnostic at the PR layer.
- **(5) Price.** Pro Team: $30 with credit packs at $0.015 per credit, "Designed for up to 30 users" [Q-PB-30]. The page doesn't show whether $30 is per user or per month; I read it as unclear. **Open source:** PR-Agent is MIT-licensed and now community-owned. Qodo donated it, and it is "not the Qodo free tier" [Q-PB-29].
- **(6) Accuracy.** Vendor-run benchmark: 100 PRs with 580 LLM-injected issues. Qodo reports an F1 of 60.1% and says it beat 7 other tools [Q-PB-31]. The data is published in Qodo's benchmark GitHub organisation. GitLab, which sells a competing reviewer, noted that the bugs are LLM-injected (1–3 per PR) [Q-PB-32]. It is a **vendor claim** with a public method, and it tests code defects only, not ticket compliance.
- **(7) Status.** Generally available. A search result said the v1 docs describe v1 as being sunset (not verified in a saved page). Stage: not checked.

#### A.4 Cursor Bugbot

- **(1) Failure types and how.**
  - **C1, C3, partly C2, detects:** Bugbot "identifies bugs, security issues, and code quality problems" from PR diffs [Q-PB-33, Q-PB-34].
  - **D2, measures its own comments:** a "resolution rate" uses AI to check at merge whether each flagged bug was resolved [Q-PB-40].
  - **A1/A2:** a linked-issue or ticket check is not documented on the Bugbot page.
- **(2) Checks against.** Team rules, `.cursor/BUGBOT.md`, rules learned from PR comments, and existing PR comments (docs). Evidence used: the diff only.
- **(3) When and to whom.** At PR, on each update or on request. Comments go to humans. Autofix spawns a Cursor Cloud Agent to fix findings [Q-PB-36]. **Blocking is weak by default:** findings default to `neutral`, so requiring the check "does not block merges on findings" unless fail-on-unresolved is enabled [Q-PB-35].
- **(4) Platforms.** GitHub, GitLab, Bitbucket and Azure DevOps (docs). Autofix uses Cursor's own agent. Review is agent-agnostic at the PR layer.
- **(5) Price.** Bugbot moved from $40 per seat per month to usage billing (May 2026; existing customers switch at renewal after 8 Jun 2026) [Q-PB-37]. The vendor gives an average of $1.00–1.50 per run [Q-PB-38]. Current rates are only on the pricing page (not rendered as text).
- **(6) Accuracy (vendor claims).**
  - "80% of bugs identified are resolved by merge time" at default effort [Q-PB-39].
  - Resolution rate rose from 52% to over 70% while flags per run rose from 0.4 to 0.7 [Q-PB-41].
  - The resolution-rate classifier was only spot-checked internally ([Q-PB-40] source).
  - Resolution rate is not precision or recall: it says nothing about bugs missed.
- **(7) Status.** v1 July 2025, v11 January 2026 [Q-PB-42]. Generally available.
- **(10) User reports (Cursor forum).**
  - A Feb 2026 feature request says "there is no built-in mechanism to distinguish genuine bugs from false positives" [Q-PB-43].
  - A bug report says issues already in the original code surface only over several review cycles [Q-PB-44].

#### A.5 Graphite Agent (AI reviews; formerly Diamond)

- **(1) Failure types and how.**
  - **C1, detects:** reviews PRs and catches bugs [Q-PB-45].
  - **D2, measures:** each custom rule has an acceptance rate, meaning the share of its issues that led to code changes [Q-PB-49].
  - **A1/A2:** a ticket or issue check is not documented in the pages read.
- **(2) Checks against.** Custom rules and markdown files in the repo. Evidence used: the diff.
- **(3) When and to whom.** At PR, with comments to humans. Blocking: not documented.
- **(4) Platforms.** GitHub (pricing page lists "GitHub Organization repos").
- **(5) Price.** Hobby is free with "Limited AI Reviews". Team is $40 per user per month billed annually, with unlimited AI reviews [Q-PB-46, Q-PB-47].
- **(6) Accuracy.** No vendor figure in the pages read. The vendor-run Luxor/Tenki table lists Graphite's recall at 3.3% (table not quotable without pipe characters; see the benchmarks section).
- **(7) Status.** Graphite agreed to be acquired by Cursor (Dec 19, 2025) and operates independently [Q-PB-48].

#### A.6 GitHub Copilot code review

- **(1) Failure types and how.**
  - **C1, C3, partly C2, detects:** reviews PRs and suggests fixes [Q-PB-50]. The Lite level targets "bugs, security vulnerabilities, and style inconsistencies" [Q-PB-51].
  - **A2:** not documented as a feature. Copilot review can pull context from MCP servers, "including issue tracking" [Q-PB-54]. That is context, not a documented compliance check.
  - **D1, works against it if enabled:** with Copilot approvals turned on, Copilot "can submit an approving review that satisfies your repository" required-approval rule [Q-PB-53]. A team could then merge agent PRs with no human approval.
  - Every review includes an approval assessment [Q-PB-52].
- **(2) Checks against.** Custom instructions, `AGENTS.md`/`CLAUDE.md`-style files, agent skills and MCP context (docs). Evidence used: the diff plus repository context. It runs agentically on GitHub Actions.
- **(3) When and to whom.** At PR, with comments to humans. Suggestions can be passed to Copilot cloud agent (public preview) [Q-PB-113]. Copilot's own review does not count toward required approvals unless approvals are enabled.
- **(4) Platforms.** GitHub only. It reviews PRs from any author, including other bots' PRs (billed to the organisation; docs).
- **(5) Price.** Needs a paid plan [Q-PB-56]. Copilot Pro is $10 per user per month [Q-PB-59]; the Business price was not captured in the page text. Usage is billed in AI credits: an estimated $0.25 (Lite), $1.50 (Balanced) or $10 (Max) per review on average [Q-PB-55].
- **(6) Accuracy.** GitHub's own ReviewBench (GitHub sells this product; see benchmarks). Signal65 reports Copilot with the most false positives (41) at 64.35% precision [Q-PB-106].
- **(7) Status.** Generally available. The Max effort level and hand-off to cloud agent are in public preview.
- **(10) User reports.** Community discussion #178108: automatic reviews ignored custom instructions that worked in Copilot Chat. A reply said instruction files "may not be able to deterministically influence Copilot code review" [Q-PB-57]. A 4,000-character limit on instruction files was removed on 12 Jun 2026 [Q-PB-58].

#### A.7 Bito AI Code Review Agent

- **(1) Failure types and how.**
  - **A2, detects:** Bito validates "pull request code changes against linked Jira ticket requirements" [Q-PB-60]. Each requirement is marked Met, Missed, Partial or Conflict (docs).
  - **A1, detects:** the status **Out-of-scope** marks "The change is not in the requirements" [Q-PB-61].
  - Bito and Qodo (opt-in) are the two reviewers in this part whose docs name an explicit out-of-scope or unrelated-change verdict. CodeRabbit's built-in check mentions it in its one-line description.
- **(2) Checks against.** Jira tickets and their parent Stories and Epics, written by the team. Evidence used: the diff.
- **(3) When and to whom.** At PR, as a "Functional Validation" table in the PR comment, for humans. Blocking: not documented.
- **(4) Platforms.** Git platforms per Bito docs (not checked in detail). Agent-agnostic at the PR layer.
- **(5) Price.** The Jira integration requires the Professional plan [Q-PB-62]. Pricing is per seat with "5K lines/seat/month included, $5 per 1K after" [Q-PB-63]. The seat price was not in the page text (not public in the captured page).
- **(6) Accuracy.** Not documented.
- **(7) Status.** Generally available (docs). Bito's site now leads with other products (a model router called "Governor").

#### A.8 Sourcery and Ellipsis (brief)

- **Sourcery:**
  - Prices every plan per seat: Pro $15 a month ($12 annual), Team $30 ($24 annual), free for open source [Q-PB-64].
  - Code review on PRs runs on every plan (docs). A ticket check is not documented in the page read.
  - Accuracy: none found.
- **Ellipsis:**
  - Its pricing page now sells a cloud coding-agent platform: "Agents cost tokens + 10%. No per-seat or idle fees." [Q-PB-65].
  - Whether a stand-alone AI reviewer remains was not established. Not researched further.

### B. Static-analysis and security tools with AI-code features

#### B.1 SonarQube (AI Code Assurance, Sonar Vortex, Gitar)

- **(1) Failure types and how.**
  - **C2 and C3, detects:** quality gates on new code.
  - **AI Code Assurance:** a project is *labelled* by people as containing AI code and gets an AI-qualified quality gate. It does not detect which code is AI-written (docs).
  - "Sonar way for AI code" has seven conditions, including new-code test coverage of at least 80.0% [Q-PB-67]. That is **B4 partial**: coverage, not assertion strength.
  - The stricter gate "is no longer enforced on projects marked as containing AI code" [Q-PB-66].
  - **Sonar Vortex** (formerly Agentic Analysis) runs Sonar's deterministic analysis *inside the agent loop*. A plugin configures hooks or instructions so that Vortex "analyzes the files your agent edits without you having to ask" [Q-PB-68]. It needs a prior CI analysis of a long-lived branch [Q-PB-69].
  - **Gitar** is listed as "Reviews, fixes, and verifies your PRs - automatically, until CI passes" [Q-PB-71]. Its docs were not read.
- **(2) Checks against.** Rule sets and quality profiles, with no brief or ticket. Evidence used: the code.
- **(3) When and to whom.** In CI (gate, can block merge through PR checks), and during the agent session (Vortex, to the agent).
- **(4) Platforms.** Agents through plugin, hooks and MCP; per-agent install (Vortex docs).
- **(5) Price.** Team Plan free for private projects up to 50k LOC [Q-PB-70].
- **(6) Accuracy.** None in pages read.
- **(7) Status.** Vortex is labelled "New" on the pricing page. An earlier name, "Agentic Analysis", was in open beta (search results, unquoted).

#### B.2 Semgrep (Multimodal, formerly Assistant; Semgrep Guardian)

- **(1) Failure types and how.**
  - **C3, detects:** SAST, supply chain and secrets.
  - **Guardian** scans "every file an agent generates" through bundled MCP, hooks and skills [Q-PB-72]. Findings go back to the agent, "which decides whether to regenerate the code" [Q-PB-73].
  - **Multimodal noise filtering (beta)** suppresses PR comments it judges false positives [Q-PB-74].
- **(2) Checks against.** Semgrep rules. Evidence used: the files the agent wrote.
- **(3) When and to whom.** While the agent codes (Guardian, to the agent) and at PR/CI (to humans). Guardian advises; the agent decides.
- **(4) Platforms.** Claude Code, Codex and GitHub Copilot through the hosted plugin; other agents through a local CLI [Q-PB-72 source].
- **(5) Price.** Free edition up to 10 contributors and 10 repositories [Q-PB-76].
- **(6) Accuracy (vendor claims with a published method).**
  - Docs: "over 95% accurate in categorizing Semgrep Code findings as false positives" [Q-PB-75].
  - Metrics page: a 96% human-agree rate from in-product thumbs-up/down by customers, as of Aug 21, 2025.
  - The internal benchmark's "false positive confidence rate" is how often Multimodal is right *when* it calls a false positive; the page says it "does not mean that Multimodal catches all false positives" [Q-PB-78].
  - The dataset is not public. This measures triage of scanner findings, not detection of AI-agent failures.
- **(7) Status.** Guardian is live (pricing banner). Noise filtering is in beta.

#### B.3 Snyk (Snyk Studio)

- **(1) Failure types and how.**
  - **C3, detects/prevents:** Snyk Studio guides assistants "toward secure output as they generate code" and runs Snyk scans from the agent through MCP [Q-PB-77].
  - Since May 2026 it uses hooks rather than rules alone, because "agents may occasionally ignore traditional rules, hooks are deterministic" [Q-PB-79].
- **(2) Checks against.** Snyk rules and policies. Evidence used: the code the agent generates.
- **(3) When and to whom.** While coding (to the agent), plus Snyk's usual PR and CI scans.
- **(4) Platforms.** Hooks on Claude Code, Cursor and Gemini CLI, with Codex CLI "coming soon" [Q-PB-80]. Commands and MCP on more agents.
- **(5) Price.** Free plan. Team plan for up to 10 developers starts at $25 a month [Q-PB-81].
- **(6) Accuracy.** None found.
- **(7) Status.** Hooks-based guardrails announced May 11, 2026.

### C. Engineering-analytics tools that measure AI impact

None of these checks a change against a brief, and none reports to the agent. They are dashboards for people.

- **Faros** (now sold as "Token Engineering"):
  - **(1)** Traces "coding agent usage to shipped features, incidents resolved, and ROI" [Q-PB-82]. It joins "every session, commit, and PR" [Q-PB-83] and compares adoption cohorts on PR velocity, review time and cycle time [Q-PB-84].
  - **Codes:** E2 partial, D2 partial (review time), E1 partial (measured data instead of perception).
  - **(5)** Price: not public.
  - **(6)** Its outcome figures are vendor research (Faros 2025/2026, known).
- **Jellyfish:**
  - Compares "delivery speed and PR cycle time with and without AI" [Q-PB-85] and adds sentiment surveys.
  - **Codes:** E2 partial, E1 partial.
  - Price: seat- and module-based, quote only [Q-PB-86].
- **LinearB:**
  - AI Insights links AI usage, acceptance and trust signals to delivery, quality and DORA metrics [Q-PB-87]. Claude Code connects through API and OpenTelemetry [Q-PB-88]. The gitStream AI dashboard counts accepted AI-review suggestions (docs).
  - **Codes:** E2 partial, D2 partial.
  - Plans are "Built for engineering teams with 50+ developers" [Q-PB-89]. **That is outside the 2–10 team size.**
- **DX:**
  - Framework of utilization, impact and cost [Q-PB-90]. It treats agents as extensions of the team that runs them [Q-PB-91]. Its direct impact metric is self-reported time saved, which is itself a perception measure.
  - **Codes:** E1 partial, E2 partial.
  - Price: not public.
- **GitClear:**
  - Cross-references git history with vendor AI-usage APIs and agent telemetry hooks [Q-PB-92]. "Diff Delta quantifies durable change vs. churn" [Q-PB-93].
  - **Codes:** C2 detects (churn), C1 partial (rework), E2 partial.
  - Price: by team size, 15-day trial [Q-PB-94]; amounts not public on the page.

### D. Benchmarks comparing AI reviewers

| Benchmark | Run by (sells a reviewer?) | Method public? | Data | What counts | Notes |
| --- | --- | --- | --- | --- | --- |
| Martian Code Review Bench | Martian, which says it is "funded independently of the code review market" [Q-PB-98] | Yes: PRs, golden comments, judge prompts and pipeline, MIT [Q-PB-96] | Offline: 50 PRs from 5 projects with 173 human-verified golden comments [Q-PB-95, Q-PB-99]. Online: fresh GitHub PRs, where a comment counts if developers fixed it [Q-PB-97] | Categories: bug, security, concurrency, data, api, perf, test_gap, doc_defect, style, speculative [Q-PB-114]. **No requirement or scope category** | Leaderboard is on a JavaScript site (not captured). Offline results are only in JSON; I did not compute scores. |
| GitHub ReviewBench (Oct 5, 2026) | GitHub, **which sells Copilot code review** | Yes: dataset, rubric, judge [Q-PB-100] | 219 PRs, 187 repositories, 19 languages [Q-PB-100]. Grader: Claude Sonnet 5 [Q-PB-102] | Senior engineers who hadn't built the dataset agreed with the labels 96.6% of the time [Q-PB-101] | GitHub uses it to tune its own product [Q-PB-103]. Leaderboard figures not in the blog text. Vendor-run. |
| Signal65 (Mar 2026) | Signal65, which consults for companies in the report [Q-PB-107]; **funder not stated** | Partly: 6 repositories, 10 bug-introducing PRs each, manual grading by rubric [Q-PB-104]. PR list not published | 60 PRs | True and false positives, precision | Bugbot had the highest precision (95.95%) but 23% fewer true positives than CodeRabbit [Q-PB-105]; Qodo had the most true positives at 81.13% precision [Q-PB-108]; Copilot 64.35% [Q-PB-106]. A CodeRabbit-branded infographic of the same study is hosted on signal65.com (search result), so CodeRabbit sponsorship is possible but unverified. |
| Qodo benchmark | Qodo (vendor) | Yes, data on GitHub | 100 PRs, 580 LLM-injected issues [Q-PB-31, Q-PB-32] | Hit = correct description and location | Vendor claim. |
| Luxor (tenki.cloud) | Luxor, which sells a reviewer while calling the test "independent" | Partly | 50 PRs, 122 bugs, 3 LLM judges [Q-PB-109] | Per-finding | Vendor claim. Its table lists Graphite at 3.3% recall. |
| Lin et al., arXiv 2607.03316v1 (3 Jul 2026) | University of Melbourne and Monash; funder not printed; not a vendor | Yes (paper) | 31,073 CodeRabbit comment–feedback pairs, 239 repositories | Developer acceptance | Field study, not a benchmark [Q-PB-110]. |

**No benchmark found measures any reviewer's linked-issue or ticket-compliance feature (A2) or out-of-scope detection (A1).** All published accuracy work in this part concerns code defects (C1–C3) or the triage of scanner findings.

### Q8: coverage by failure type (this part only)

- **A1 over-building:**
  - Qodo `check_pr_additional_content` (opt-in, off by default) [Q-PB-28].
  - Bito "Out-of-scope" status [Q-PB-61].
  - CodeRabbit Issue Assessment, "without containing out-of-scope changes" (V2 only) [Q-PB-4, Q-PB-5].
  - All three run at PR time, against a ticket. None measures complexity relative to the brief, and none watches while the agent codes. Accuracy: not published.
- **A2 missing scope:** CodeRabbit [Q-PB-1], Greptile [Q-PB-17], Qodo/PR-Agent [Q-PB-25], Bito [Q-PB-60]. All work at PR time, against a linked ticket, from the diff. Accuracy: not published.
- **A3 and A4:** no product in this part. CodeRabbit Plan turns issues into plans for agents (docs index), but no check that the plan still matches the brief is documented.
- **B1 skipped steps:** CodeRabbit reads failed CI logs [Q-PB-8]. No product in this part checks whether the agent ran tests or verification.
- **B2 done claimed:** none documented. Greptile TREX independently tests user flows, which is the closest [Q-PB-21].
- **B3 gaming checks:** none documented.
- **B4 weak tests:** SonarQube coverage condition (partial) [Q-PB-67]. Assertion strength and mocking: none.
- **B5 self-grading:** none checks for it. Every external reviewer is an independent check by construction, but none flags self-grading.
- **C1:** Bugbot, Copilot, Graphite, Greptile (with TREX), CodeRabbit (partial).
- **C2:** SonarQube, GitClear (churn), Bugbot and Copilot partly.
- **C3:** Snyk, Semgrep, SonarQube, Bugbot, Copilot.
- **C4:** not documented as a category in the pages read. Martian's categories include perf and doc_defect [Q-PB-114].
- **D1 unreviewed merges:** none prevents it. Copilot approvals can *satisfy* required approvals [Q-PB-53]. CodeRabbit blocks only with Automatic Approvals [Q-PB-6]. Bugbot doesn't block by default [Q-PB-35].
- **D2 review load and ignored comments:** measured for the tool's own comments by Bugbot (resolution rate) [Q-PB-40], Graphite (acceptance rate) [Q-PB-49] and LinearB (accepted suggestions). Review time by Faros [Q-PB-84] and Jellyfish.
- **D3 wasted agent work:** CodeRabbit Slop Detection (partial; team members exempt by default) [Q-PB-10].
- **E1 and E2:** analytics tools, partial (Faros, Jellyfish, LinearB, DX, GitClear).
- **E3 and E4:** none.

### Q9: closest to "one background watcher for a small team that tells the agent"

1. **CodeRabbit** comes closest in breadth. It covers linked-issue checks (A2, partly A1), CI-failure reading (B1 partial), bug review (C1), slop flagging (D3 partial), custom natural-language checks, an agent plugin and Fix-with-AI to many agents, and fits a small team at $24–48 per developer.
   - Lacks: it checks the final diff at PR or local-review time, not what the agent ran. B2–B5 checks are not documented. A1 is only a line in the issue check, and that check is off in config V3. It can only block when paired with Automatic Approvals.
2. **Qodo** has the most explicit A1 + A2 pair at PR time (ticket compliance plus unrelated-change flag), with an open-source PR-Agent.
   - Lacks: the A1 flag is off by default. It is PR-only with no agent-process evidence, and no accuracy for these features.
3. **Bito** also has A1 + A2 at PR time (Met, Missed, Partial, Out-of-scope).
   - Lacks: Jira-only for this feature, and a paid plan. Seat price not public. No agent evidence, no accuracy.
4. **Greptile** has A2 plus TREX, which actually runs the app.
   - Lacks: no A1, no agent-process evidence.
5. **Semgrep Guardian, Snyk Studio and Sonar Vortex** are the only products here that run *inside* the agent loop through hooks and report to the agent.
   - Lacks: they cover C2/C3 only, against rules, not against a brief.
6. The analytics tools don't watch work in progress or talk to agents. LinearB targets teams of 50+.

**No product in this part combines in-loop monitoring of the agent's process (commands, tests, claims) with brief or ticket checking, and none covers the B group.**

---

## (a) Product × failure codes

Cells: detects / prevents / partial / blank. Blank = not documented in the sources read.

| Product | A1 | A2 | A3 | A4 | B1 | B2 | B3 | B4 | B5 | C1 | C2 | C3 | C4 | D1 | D2 | D3 | E1 | E2 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| CodeRabbit | partial [Q-PB-4] | detects [Q-PB-1] | | | partial [Q-PB-8] | | | | | partial [Q-PB-13] | | | | | | partial [Q-PB-9] | | |
| Greptile | | detects [Q-PB-17] | | | | partial [Q-PB-21] | | | | detects [Q-PB-21] | | | | | | | | |
| Qodo / PR-Agent | detects, opt-in [Q-PB-28] | detects [Q-PB-25] | | | | | | | | | | | | | | | | |
| Cursor Bugbot | | | | | | | | | | detects [Q-PB-34] | partial [Q-PB-34] | detects [Q-PB-34] | | | partial [Q-PB-40] | | | |
| Graphite Agent | | | | | | | | | | detects [Q-PB-45] | | | | | partial [Q-PB-49] | | | |
| GitHub Copilot code review | | | | | | | | | | detects [Q-PB-51] | partial [Q-PB-51] | detects [Q-PB-51] | | | | | | |
| Bito | detects [Q-PB-61] | detects [Q-PB-60] | | | | | | | | | | | | | | | | |
| SonarQube (+Vortex) | | | | | | | | partial [Q-PB-67] | | | detects [Q-PB-68] | detects [Q-PB-68] | | | | | | |
| Semgrep (Guardian) | | | | | | | | | | | | detects [Q-PB-72] | | | | | | |
| Snyk Studio | | | | | | | | | | | | prevents [Q-PB-77] | | | | | | |
| Faros | | | | | | | | | | | | | | | partial [Q-PB-84] | | partial [Q-PB-82] | partial [Q-PB-82] |
| Jellyfish | | | | | | | | | | | | | | | | | partial [Q-PB-85] | partial [Q-PB-85] |
| LinearB | | | | | | | | | | | | | | | partial [Q-PB-87] | | | partial [Q-PB-87] |
| DX | | | | | | | | | | | | | | | | | partial [Q-PB-90] | partial [Q-PB-90] |
| GitClear | | | | | | | | | | partial [Q-PB-92] | detects [Q-PB-93] | | | | | | | partial [Q-PB-92] |

E3 and E4 are blank for every product and left out of the table.

## (b) Product summary

| Product | Checks against | Evidence used | When | Reports to | Agents supported | Price, 2–10 people | Published accuracy |
| --- | --- | --- | --- | --- | --- | --- | --- |
| CodeRabbit | Linked issues, agent instruction files, custom checks [Q-PB-2, Q-PB-14] | Diff and CI logs | PR; local CLI/IDE | Humans; agents via plugin and Fix-with-AI [Q-PB-12, Q-PB-15] | Any (PR layer) | $24 or $48 per dev per month [Q-PB-16]; free tier | No vendor figure; third-party: Lin et al., Signal65 |
| Greptile | Jira/Linear tickets [Q-PB-17] | Diff and TREX app runs | PR; pre-PR CLI | Humans; agents via MCP [Q-PB-24] | Any (PR layer) | $1 per credit, no seats; free for 1 dev [Q-PB-22, Q-PB-23] | Not documented |
| Qodo / PR-Agent | Tickets [Q-PB-27] | Diff | PR | Humans | Any (PR layer) | Pro Team $30 plus credits [Q-PB-30]; PR-Agent free (MIT) [Q-PB-29] | Yes, vendor (Qodo) [Q-PB-31] |
| Cursor Bugbot | Rules, BUGBOT.md | Diff | PR | Humans; Cursor agent via Autofix [Q-PB-36] | Any (PR layer); Autofix is Cursor-only | Usage-based, about $1.00–1.50 per run claimed [Q-PB-38] | Yes, vendor resolution rate [Q-PB-39] |
| Graphite Agent | Custom rules | Diff | PR | Humans | Any (PR layer), GitHub | $40 per user per month (annual) [Q-PB-46] | Not documented |
| GitHub Copilot code review | Instructions, skills, MCP context [Q-PB-54] | Diff and repository | PR | Humans; cloud agent (preview) [Q-PB-113] | Any (PR layer), GitHub only | Paid plan [Q-PB-56] plus about $0.25–10 per review [Q-PB-55] | Yes, vendor (ReviewBench) [Q-PB-100] |
| Bito | Jira tickets [Q-PB-60] | Diff | PR | Humans | Any (PR layer) | Professional plan, seat price not public [Q-PB-62, Q-PB-63] | Not documented |
| SonarQube (+Vortex) | Rules and quality gates | Code | CI; in agent loop | Humans; agent [Q-PB-68] | Per-agent plugin | Free up to 50k LOC [Q-PB-70] | Not documented |
| Semgrep Guardian | Rules | Files the agent wrote | In agent loop; PR/CI | Agent; humans [Q-PB-73] | Claude Code, Codex, Copilot, others via CLI | Free up to 10 contributors [Q-PB-76] | Yes, vendor, triage only [Q-PB-75] |
| Snyk Studio | Rules and policies | Code the agent generates | In agent loop | Agent | Claude Code, Cursor, Gemini CLI hooks [Q-PB-80] | Free; Team from $25 a month [Q-PB-81] | Not documented |
| Faros | None (metrics) | Sessions, commits, PRs [Q-PB-83] | Dashboard | Humans | Multiple | Not public | Vendor research only |
| Jellyfish | None (metrics) | SDLC data, surveys | Dashboard | Humans | Multiple | Quote only [Q-PB-86] | Vendor research only |
| LinearB | None (metrics) | Git, AI tool APIs, OpenTelemetry [Q-PB-88] | Dashboard | Humans | Copilot, Claude Code and others | 50+ developers [Q-PB-89] | Not documented |
| DX | None (metrics) | Surveys and telemetry | Dashboard | Humans | Multiple | Not public | Not documented |
| GitClear | None (metrics) | Git, AI usage APIs, hooks [Q-PB-92] | Dashboard | Humans | Claude, Cursor, Copilot and others | By team size, not public [Q-PB-94] | Not documented |

---

## 2026 changes

- **Cursor Bugbot:**
  - v11 released January 2026 [Q-PB-42].
  - Usage-based billing announced May 11, 2026, with effort levels [Q-PB-37, Q-PB-39].
  - Public-repo review defaults changed for teams created from October 22, 2026 (docs).
- **Graphite:** the acquisition by Cursor was announced 19 Dec 2025 (just before 2026). In 2026 Graphite's site advertises Cursor Cloud Agents inside Graphite (pricing banner) [Q-PB-48].
- **GitHub Copilot code review:**
  - Organisation runner controls, content exclusion, and removal of the 4,000-character instruction limit (12 Jun 2026) [Q-PB-58].
  - Effort levels; the Max level is in preview.
  - Approvals that can satisfy required reviews [Q-PB-53].
  - GitHub's ReviewBench published (Oct 5, 2026).
- **CodeRabbit:**
  - Configuration V3 drops the built-in issue-assessment check [Q-PB-5].
  - Slop Detection (early access) [Q-PB-11].
  - Coding Agent, Triage and an agent plugin for Claude Code, Cursor, Codex and others (docs index; dates not shown).
- **Qodo:**
  - PR-Agent donated to the community and renamed away from the free tier [Q-PB-29].
  - The v2 docs report alignment as findings instead of compliance labels [Q-PB-27].
- **Snyk Studio:** hooks-based guardrails (May 11, 2026) [Q-PB-79].
- **Semgrep:** Assistant renamed Multimodal (the docs use the new name) and Guardian launched for agents [Q-PB-72].
- **Sonar:** Agentic Analysis became Sonar Vortex, and Gitar was added as a PR reviewer that "verifies your PRs… until CI passes" [Q-PB-68, Q-PB-71].
- **Benchmarks:** Martian Code Review Bench (repository created Feb 2026 per GitHub API metadata, MIT), Signal65 (Mar 2026), Luxor (May 20, 2026), ReviewBench (Oct 2026), and Lin et al.'s field study (Jul 2026).
- **LinearB:** its docs say the AI Tool Usage views and standalone Copilot and Cursor dashboards will be deprecated on April 2, 2026, in favour of AI Analytics dashboards.
- **Faros:** rebranded from Faros AI to "Token Engineering" (page).

## What this means for the idea

- **A2, and partly A1, already exist at PR time, against a linked ticket, in four reviewers:**
  - CodeRabbit, Greptile, Qodo and Bito.
  - Qodo and Bito return an explicit "unrelated" or "out-of-scope" verdict that amounts to an over-building check [Q-PB-28, Q-PB-61].
  - A small team using tickets can buy this today for about $24–48 per developer per month or per credit.
- **No product in this part watches the agent's process:**
  - Every reviewer checks the final diff, and some read CI logs. None documents using what the agent ran, its tests or its "done" claims.
  - B1–B5 (skipped steps, false done, gaming, weak tests, self-grading) are uncovered, apart from Sonar's coverage gate and Greptile TREX's independent app test.
- **The tools that run inside the agent loop and talk to the agent** (Semgrep Guardian, Snyk Studio, Sonar Vortex) check only security and quality rules (C2/C3), not the brief. They use agent hooks and MCP; Snyk moved from rules to hooks because agents ignore rules [Q-PB-79].
- **None of the A1 or A2 features has a published accuracy figure:**
  - The independent or open benchmarks (Martian, ReviewBench, Signal65) score code defects only. Martian's categories have no scope or requirement category [Q-PB-114].
  - In the field, 56.3% of CodeRabbit comments that drew a reply were rejected, often as out of scope or misaligned [Q-PB-110, Q-PB-111].
- **Merge gating is weak by default:** Bugbot findings don't block [Q-PB-35], CodeRabbit blocks only with auto-approvals [Q-PB-6], and Copilot can count as the required approver [Q-PB-53]. D1 is not prevented by any product here, and one feature can enable it.

## Quote table

| ID | Claim | Quote | Slug | URL |
| --- | --- | --- | --- | --- |
| Q-PB-1 | CodeRabbit checks targeted linked issues against the changes | When CodeRabbit detects linked issues, it analyzes the ones the pull request targets against your changes to determine if the requirements are met. | docs.coderabbit.ai_issues_pr_validation.md | https://docs.coderabbit.ai/issues/pr-validation.md |
| Q-PB-2 | Only title, description and Jira fields used | The issue title, description, and, for Jira issues, named custom fields are considered in the assessment. Comments and discussion threads aren't part of the assessment. | docs.coderabbit.ai_issues_pr_validation.md | https://docs.coderabbit.ai/issues/pr-validation.md |
| Q-PB-3 | Not-addressed outcome with explanation | Objective not met (explanation provided) | docs.coderabbit.ai_issues_pr_validation.md | https://docs.coderabbit.ai/issues/pr-validation.md |
| Q-PB-4 | Built-in Issue Assessment check mentions out-of-scope changes | Verify PRs address linked issues without containing out-of-scope changes | docs.coderabbit.ai_pr_reviews_pre_merge_checks.md | https://docs.coderabbit.ai/pr-reviews/pre-merge-checks.md |
| Q-PB-5 | V3 disables built-in issue assessment | V3 disables built-in title, description, and issue-assessment checks | docs.coderabbit.ai_pr_reviews_pre_merge_checks.md | https://docs.coderabbit.ai/pr-reviews/pre-merge-checks.md |
| Q-PB-6 | Error mode blocks only with Automatic Approvals | When paired with … block merges until resolved or manually overridden | docs.coderabbit.ai_pr_reviews_pre_merge_checks.md | https://docs.coderabbit.ai/pr-reviews/pre-merge-checks.md |
| Q-PB-7 | Custom checks don't run tests or builds | This is read-only file inspection; custom checks do not run the linked repository's tests or build. | docs.coderabbit.ai_pr_reviews_custom_checks.md | https://docs.coderabbit.ai/pr-reviews/custom-checks.md |
| Q-PB-8 | CodeRabbit reads CI failures | When a CI/CD pipeline fails on a pull request, CodeRabbit reads the failure output and posts inline comments with suggested fixes | docs.coderabbit.ai_pr_reviews_cicd_pipeline_analysis.md | https://docs.coderabbit.ai/pr-reviews/cicd-pipeline-analysis.md |
| Q-PB-9 | Slop Detection flags low-quality AI PRs | CodeRabbit analyzes pull requests and GitLab merge requests for signals of low-quality, AI-generated content. | docs.coderabbit.ai_pr_reviews_slop_detection.md | https://docs.coderabbit.ai/pr-reviews/slop-detection.md |
| Q-PB-10 | Team members exempt from slop detection on GitHub | Collaborators, contributors, organization members, and repository owners are exempt. | docs.coderabbit.ai_pr_reviews_slop_detection.md | https://docs.coderabbit.ai/pr-reviews/slop-detection.md |
| Q-PB-11 | Slop Detection is early access | This feature is in early access. | docs.coderabbit.ai_pr_reviews_slop_detection.md | https://docs.coderabbit.ai/pr-reviews/slop-detection.md |
| Q-PB-12 | Claude Code can call CodeRabbit itself | Claude Code can trigger CodeRabbit reviews directly through simple commands, enabling you to build features, run code reviews, and fix issues without manual intervention. | docs.coderabbit.ai_cli_claude_code_integration.md | https://docs.coderabbit.ai/cli/claude-code-integration.md |
| Q-PB-13 | Vendor description of bug types found | CodeRabbit spots race conditions, memory leaks, and logic errors that generic linters miss. | docs.coderabbit.ai_cli_claude_code_integration.md | https://docs.coderabbit.ai/cli/claude-code-integration.md |
| Q-PB-14 | Agent instruction files used as review criteria | CodeRabbit automatically detects coding guideline files such as .cursorrules, CLAUDE.md, and AGENTS.md in your repository and applies them as review criteria | docs.coderabbit.ai_knowledge_base_code_guidelines.md | https://docs.coderabbit.ai/knowledge-base/code-guidelines.md |
| Q-PB-15 | Findings sent to many coding agents | Send CodeRabbit findings and nitpicks from the IDE extension to GitHub Copilot, Cursor, Windsurf, Claude Code, Codex, opencode, Cline, Roo Code, Kilo Code, or Augment Code with Fix with AI | docs.coderabbit.ai_ide_fix_with_ai.md | https://docs.coderabbit.ai/ide/fix-with-ai.md |
| Q-PB-16 | CodeRabbit Team price | $48 per developer per month … billed annually | docs.coderabbit.ai_management_plans.md | https://docs.coderabbit.ai/management/plans.md |
| Q-PB-17 | Greptile reviews code against Jira requirements | When you connect Jira, Greptile finds Jira tickets related to your pull requests and reviews the code against the requirements. | greptile.com_docs_jira_integration.md | https://www.greptile.com/docs/jira-integration.md |
| Q-PB-18 | Acceptance criteria used as review context | The description and acceptance criteria become review context, so Greptile can point out where a change does not do what the ticket asked for. | greptile.com_docs_jira_integration.md | https://www.greptile.com/docs/jira-integration.md |
| Q-PB-19 | Linear issues and comments used | The description, comments, and acceptance criteria become review context, so Greptile can point out where a change does not do what the issue asked for. | greptile.com_docs_integrations_linear.md | https://www.greptile.com/docs/integrations/linear.md |
| Q-PB-20 | TREX is an end-to-end testing agent | TREX is an end-to-end testing agent. | greptile.com_docs_trex_overview.md | https://www.greptile.com/docs/trex/overview.md |
| Q-PB-21 | TREX reports what it tested and what broke | Uses the app like a user would: clicking, typing, and observing what's on the screen. … Posts what it tested and what broke | greptile.com_docs_trex_overview.md | https://www.greptile.com/docs/trex/overview.md |
| Q-PB-22 | Greptile Pro credit pricing | Pro has no seat fees: you pay $1 per credit, and credits are shared across your whole organization. | greptile.com_pricing.md | https://www.greptile.com/pricing.md |
| Q-PB-23 | Greptile free Starter | Starter is free for one developer and includes 50 credits per month. | greptile.com_pricing.md | https://www.greptile.com/pricing.md |
| Q-PB-24 | Greptile CLI reviews before PR, MCP reads results | for reviewing your working branch before a pull request exists | greptile.com_docs_integrations_claude_code.md | https://www.greptile.com/docs/integrations/claude-code.md |
| Q-PB-25 | PR-Agent ticket compliance | In addition, this feature will evaluate how well a Pull Request (PR) adheres to its original purpose/intent as defined by the associated ticket or issue. | raw.githubusercontent.com_qodo_ai_pr_agent_main_docs_docs_core_abilities_fetching_ticket_context.md | https://raw.githubusercontent.com/qodo-ai/pr-agent/main/docs/docs/core-abilities/fetching_ticket_context.md |
| Q-PB-26 | PR Code Verified label | A `PR Code Verified` assessment indicates the PR code meets ticket requirements, but requires additional manual testing beyond the code scope. | raw.githubusercontent.com_qodo_ai_pr_agent_main_docs_docs_core_abilities_fetching_ticket_context.md | https://raw.githubusercontent.com/qodo-ai/pr-agent/main/docs/docs/core-abilities/fetching_ticket_context.md |
| Q-PB-27 | Qodo v2 reports alignment as findings | During review, Qodo evaluates how well the changes align with the stated intent and surfaces feedback as findings rather than explicit compliance statuses. | docs.qodo.ai_install_and_configure_integrations_ticketing_integrations.md | https://docs.qodo.ai/install-and-configure/integrations/ticketing-integrations.md |
| Q-PB-28 | Qodo flags unrelated changes, off by default | When enabled, Qodo flags changes that appear unrelated to the stated intent and notes them in the review. This setting is disabled by default. | docs.qodo.ai_install_and_configure_integrations_ticketing_integrations.md | https://docs.qodo.ai/install-and-configure/integrations/ticketing-integrations.md |
| Q-PB-29 | PR-Agent donated, not the Qodo free tier | This project is not the Qodo free tier. … Qodo has donated PR-Agent to the open-source community | github.com_qodo_ai_pr_agent | https://github.com/qodo-ai/pr-agent |
| Q-PB-30 | Qodo Pro Team pricing | $0.015/credit, pooled across the team … Designed for up to 30 users | qodo.ai_pricing_ | https://www.qodo.ai/pricing/ |
| Q-PB-31 | Qodo vendor benchmark F1 | In a comparative evaluation pitting the Qodo model against 7 other leading AI code review platforms, Qodo demonstrated superior performance, achieving an F1 score of 60.1% for reliably identifying this diverse set of defects. | qodo.ai_blog_how_we_built_a_real_world_benchmark_for_ai_code_review | https://qodo.ai/blog/how-we-built-a-real-world-benchmark-for-ai-code-review |
| Q-PB-32 | Qodo benchmark bugs are injected | Functional Bug Injection : 1-3 functional/logical bugs injected per PR | gitlab.com_gitlab_org_gitlab_issues_590266 | https://gitlab.com/gitlab-org/gitlab/-/issues/590266 |
| Q-PB-33 | Bugbot works from PR diffs | Bugbot analyzes PR diffs and leaves comments with explanations and fix suggestions. | cursor.com_docs_bugbot.md | https://cursor.com/docs/bugbot.md |
| Q-PB-34 | Bugbot finds bugs, security and quality issues | Bugbot reviews pull requests and identifies bugs, security issues, and code quality problems. | cursor.com_docs_bugbot.md | https://cursor.com/docs/bugbot.md |
| Q-PB-35 | Bugbot does not block by default | Requiring the status alone does not block merges on findings because findings default to `neutral`. | cursor.com_docs_bugbot.md | https://cursor.com/docs/bugbot.md |
| Q-PB-36 | Autofix spawns Cloud Agent | Bugbot Autofix automatically spawns a … to fix bugs found during PR reviews. | cursor.com_docs_bugbot.md | https://cursor.com/docs/bugbot.md |
| Q-PB-37 | Bugbot moved to usage billing | Bugbot is switching from a $40 per seat per month subscription to usage-based billing for Teams and Individual plans. | cursor.com_blog_may_2026_bugbot_changes | https://cursor.com/blog/may-2026-bugbot-changes |
| Q-PB-38 | Average Bugbot run cost | The average Bugbot run costs $1.00-$1.50, depending on PR size and complexity. | cursor.com_blog_may_2026_bugbot_changes | https://cursor.com/blog/may-2026-bugbot-changes |
| Q-PB-39 | Vendor resolution-rate claim | Default effort preserves how Bugbot works today: 80% of bugs identified are resolved by merge time. | cursor.com_blog_may_2026_bugbot_changes | https://cursor.com/blog/may-2026-bugbot-changes |
| Q-PB-40 | Resolution rate defined by AI judgement at merge | It uses AI to determine, at PR merge time, which bugs were actually resolved by the author in the final code. | cursor.com_blog_building_bugbot | https://cursor.com/blog/building-bugbot |
| Q-PB-41 | Resolution rate trend | resolution rate from 52% to over 70%, while lifting the average number of bugs flagged per run from 0.4 to 0.7. | cursor.com_blog_building_bugbot | https://cursor.com/blog/building-bugbot |
| Q-PB-42 | Bugbot version dates | We released Version 1 in July 2025 and Version 11 in January 2026. | cursor.com_blog_building_bugbot | https://cursor.com/blog/building-bugbot |
| Q-PB-43 | User: no way to mark false positives | there is no built-in mechanism to distinguish genuine bugs from false positives | forum.cursor.com_t_feature_request_allow_team_members_to_flag_false_positives_in_bug_reports_152712 | https://forum.cursor.com/t/feature-request-allow-team-members-to-flag-false-positives-in-bug-reports/152712 |
| Q-PB-44 | User: issues found over several cycles | This results in multiple review cycles where new comments appear on the same files or other files for bugs that were present in the original code, not just in recent changes. | forum.cursor.com_t_bugbot_doesnt_catch_all_issues_on_first_pass_multiple_review_cycles_needed_151367 | https://forum.cursor.com/t/bugbot-doesnt-catch-all-issues-on-first-pass-multiple-review-cycles-needed/151367 |
| Q-PB-45 | Graphite Agent reviews PRs for bugs | AI reviews powered by Graphite Agent help your team build better software by automatically reviewing pull requests and catching bugs before they ship. | graphite.com_docs_ai_reviews.md | https://graphite.com/docs/ai-reviews.md |
| Q-PB-46 | Graphite Team price | For growing teams looking to accelerate their review cycles and improve code quality with unlimited AI. … $ 40 … Per user/month, billed annually | graphite.com_pricing | https://graphite.com/pricing |
| Q-PB-47 | Graphite free tier limited | Limited AI Reviews | graphite.com_pricing | https://graphite.com/pricing |
| Q-PB-48 | Graphite to be acquired by Cursor | We are excited to announce that Graphite has entered into a definitive agreement to be acquired by Cursor. | cursor.com_blog_graphite | https://cursor.com/blog/graphite |
| Q-PB-49 | Graphite rule acceptance rate | Percentage of issues that were accepted | graphite.com_docs_ai_review_customization.md | https://graphite.com/docs/ai-review-customization.md |
| Q-PB-50 | Copilot reviews PRs | Copilot reviews your pull requests, identifies issues, and suggests fixes you can apply in a couple of clicks. | docs.github.com_en_copilot_concepts_agents_code_review | https://docs.github.com/en/copilot/concepts/agents/code-review |
| Q-PB-51 | Copilot Lite targets bugs, security, style | Provides fast, targeted feedback on common issues such as bugs, security vulnerabilities, and style inconsistencies. | docs.github.com_en_copilot_concepts_agents_code_review | https://docs.github.com/en/copilot/concepts/agents/code-review |
| Q-PB-52 | Approval assessment in each review | Every Copilot code review includes an approval assessment in the overview comment, indicating whether Copilot has determined the pull request ready to approve after reviewing it. | docs.github.com_en_copilot_concepts_agents_code_review | https://docs.github.com/en/copilot/concepts/agents/code-review |
| Q-PB-53 | Copilot approval can satisfy required approvals | Copilot can submit an approving review that satisfies your repository | docs.github.com_en_copilot_concepts_agents_code_review | https://docs.github.com/en/copilot/concepts/agents/code-review |
| Q-PB-54 | Copilot review can use MCP issue-tracking context | Copilot code review can use MCP servers to pull context directly into the review from the third-party platforms and internal systems your team uses, including issue tracking, documentation, service catalogs, and incident tooling. | docs.github.com_en_copilot_concepts_agents_code_review | https://docs.github.com/en/copilot/concepts/agents/code-review |
| Q-PB-55 | Copilot review cost estimates | On average, a review costs an estimated $0.25 USD with Lite, $1.50 USD with Balanced, and $10 USD with Max. | docs.github.com_en_copilot_concepts_agents_code_review | https://docs.github.com/en/copilot/concepts/agents/code-review |
| Q-PB-56 | Copilot review needs a paid plan | Available for all paid Copilot plans | docs.github.com_en_copilot_concepts_agents_code_review | https://docs.github.com/en/copilot/concepts/agents/code-review |
| Q-PB-57 | Instructions may not steer automatic review | custom instruction files may not be able to deterministically influence Copilot code review | github.com_orgs_community_discussions_178108 | https://github.com/orgs/community/discussions/178108 |
| Q-PB-58 | 4000-character instruction limit removed | Previously, Copilot code review would stop reading copilot-instructions.md and *.instructions.md files located under the .github directory once the file reached 4000 characters in size. | github.blog_changelog_2026_06_12_copilot_code_review_new_configurations_and_controls_ | https://github.blog/changelog/2026-06-12-copilot-code-review-new-configurations-and-controls/ |
| Q-PB-59 | Copilot Pro price | $ 10 USD per user / month | github.com_features_copilot_plans | https://github.com/features/copilot/plans |
| Q-PB-60 | Bito validates PRs against Jira requirements | Bito integrates with Jira to automatically validate pull request code changes against linked Jira ticket requirements | docs.bito.ai_ai_code_reviews_in_git_jira_integration | https://docs.bito.ai/ai-code-reviews-in-git/jira-integration |
| Q-PB-61 | Bito out-of-scope status | Out‑of‑scope : The change is not in the requirements (the code change does not relate to any defined requirement). | docs.bito.ai_ai_code_reviews_in_git_jira_integration | https://docs.bito.ai/ai-code-reviews-in-git/jira-integration |
| Q-PB-62 | Bito Jira needs Professional plan | Note: The Jira integration is available on the Professional Plan | docs.bito.ai_ai_code_reviews_in_git_jira_integration | https://docs.bito.ai/ai-code-reviews-in-git/jira-integration |
| Q-PB-63 | Bito per-seat line allowance | 5K lines/seat/month included, $5 per 1K after | bito.ai_pricing_ | https://bito.ai/pricing/ |
| Q-PB-64 | Sourcery per-seat prices | Sourcery prices every plan per seat. … $30 per month ($24 annual) | docs.sourcery.ai_admin_plans.md | https://docs.sourcery.ai/admin/plans.md |
| Q-PB-65 | Ellipsis now sells agents by tokens | Agents cost tokens + 10%. No per-seat or idle fees. | ellipsis.dev_pricing | https://www.ellipsis.dev/pricing |
| Q-PB-66 | Sonar AI gate no longer enforced | The use of the Sonar way quality gate is no longer enforced on projects marked as containing AI code. | docs.sonarsource.com_sonarqube_server_2026.3_quality_standards_administration_ai_code_assurance_quality_gates_for_ai_cod | https://docs.sonarsource.com/sonarqube-server/2026.3/quality-standards-administration/ai-code-assurance/quality-gates-for-ai-code |
| Q-PB-67 | Sonar AI gate coverage condition | The Sonar way for AI code quality gate has seven conditions: … New code test coverage is greater than or equal to 80.0% | docs.sonarsource.com_sonarqube_server_2026.3_quality_standards_administration_ai_code_assurance_quality_gates_for_ai_cod | https://docs.sonarsource.com/sonarqube-server/2026.3/quality-standards-administration/ai-code-assurance/quality-gates-for-ai-code |
| Q-PB-68 | Vortex analyses agent edits via hooks | For most agents, the SonarQube plugin configures hooks, custom instructions, or both, so that Vortex analyzes the files your agent edits without you having to ask. | docs.sonarsource.com_agent_centric_development_cycle_how_to_guides_verify_your_code_make_your_agent_verify_its_code | https://docs.sonarsource.com/agent-centric-development-cycle/how-to-guides/verify-your-code/make-your-agent-verify-its-code |
| Q-PB-69 | Vortex needs prior CI analysis | This is why your project must be analyzed in your CI pipeline on a long-lived branch before you can use Vortex analysis. | docs.sonarsource.com_agent_centric_development_cycle_how_to_guides_verify_your_code_make_your_agent_verify_its_code | https://docs.sonarsource.com/agent-centric-development-cycle/how-to-guides/verify-your-code/make-your-agent-verify-its-code |
| Q-PB-70 | SonarQube free team tier | SonarQube Team Plan, free for your private projects up to 50k LOC. | sonarsource.com_plans_and_pricing_ | https://www.sonarsource.com/plans-and-pricing/ |
| Q-PB-71 | Gitar described as PR reviewer | Reviews, fixes, and verifies your PRs - automatically, until CI passes. | sonarsource.com_plans_and_pricing_ | https://www.sonarsource.com/plans-and-pricing/ |
| Q-PB-72 | Guardian scans every agent-generated file | It bundles the Semgrep MCP server, Hooks, and Skills into a single install, and scans every file an agent generates with Semgrep Code, Supply Chain, and Secrets. | docs.semgrep.dev_semgrep_guardian_overview.md | https://docs.semgrep.dev/semgrep-guardian/overview.md |
| Q-PB-73 | Guardian returns findings to the agent | When findings are detected, Guardian returns them to the agent, which decides whether to regenerate the code. | docs.semgrep.dev_semgrep_guardian_overview.md | https://docs.semgrep.dev/semgrep-guardian/overview.md |
| Q-PB-74 | Noise filtering suppresses PR comments | If Multimodal thinks a finding may be a false positive, it prevents a PR comment from being posted in the developer workflow. | semgrep.dev_docs_semgrep_assistant_overview | https://semgrep.dev/docs/semgrep-assistant/overview |
| Q-PB-75 | Semgrep vendor accuracy claim | Multimodal is over 95% accurate in categorizing Semgrep Code findings as false positives | semgrep.dev_docs_semgrep_assistant_overview | https://semgrep.dev/docs/semgrep-assistant/overview |
| Q-PB-76 | Semgrep free tier limits | Scan up to 10 repositories … Maximum 10 contributors | semgrep.dev_pricing | https://semgrep.dev/pricing |
| Q-PB-77 | Snyk Studio guides assistants | Guide coding assistants such as Claude Code, Codex CLI, Cursor, and Gemini CLI toward secure output as they generate code. | docs.snyk.io_integrations_snyk_studio_agentic_integrations | https://docs.snyk.io/integrations/snyk-studio-agentic-integrations |
| Q-PB-78 | Semgrep confidence rate is not recall | it does not mean that Multimodal catches all false positives | docs.semgrep.dev_semgrep_multimodal_metrics.md | https://docs.semgrep.dev/semgrep-multimodal/metrics.md |
| Q-PB-79 | Snyk moved to hooks because agents ignore rules | Determinism: While agents may occasionally ignore traditional rules, hooks are deterministic, ensuring that defined security scans are executed every time. | updates.snyk.io_snyk_studio_introducing_asynchronous_hooks_based_guardrails_for_ai_agents_ | https://updates.snyk.io/snyk-studio-introducing-asynchronous-hooks-based-guardrails-for-ai-agents/ |
| Q-PB-80 | Snyk hook support | Installs hooks on: Claude Code, Cursor, Gemini CLI, Codex CLI (coming soon) | updates.snyk.io_snyk_studio_introducing_asynchronous_hooks_based_guardrails_for_ai_agents_ | https://updates.snyk.io/snyk-studio-introducing-asynchronous-hooks-based-guardrails-for-ai-agents/ |
| Q-PB-81 | Snyk Team plan | For development teams of up to 10 developers looking to build AI trust and security into their development process. … $25 / month | snyk.io_plans_ | https://snyk.io/plans/ |
| Q-PB-82 | Faros traces agent usage to outcomes | Faros Token Engineering traces coding agent usage to shipped features, incidents resolved, and ROI. | faros.ai_ai_impact | https://www.faros.ai/ai-impact |
| Q-PB-83 | Faros joins sessions, commits and PRs | It connects to your coding agents, harnesses, and engineering systems, and joins every session, commit, and PR into one live, reconciled model of your token flow. | faros.ai_ai_impact | https://www.faros.ai/ai-impact |
| Q-PB-84 | Faros cohort metrics include review time | Measure engineering efficiency through pull request velocity, review time, and cycle time across both cohorts. | faros.ai_blog_how_to_measure_claude_code_roi_developer_productivity_insights_with_faros_ai | https://www.faros.ai/blog/how-to-measure-claude-code-roi-developer-productivity-insights-with-faros-ai |
| Q-PB-85 | Jellyfish with/without AI comparison | Compare delivery speed and PR cycle time with and without AI to quantify real, measurable impact. | jellyfish.co_platform_jellyfish_ai_impact_impact_insights_ | https://jellyfish.co/platform/jellyfish-ai-impact/impact-insights/ |
| Q-PB-86 | Jellyfish pricing by quote | Jellyfish pricing is based on number of seats and specific modules selected. | jellyfish.co_pricing_ | https://jellyfish.co/pricing/ |
| Q-PB-87 | LinearB AI Insights links usage to outcomes | AI Insights connects AI usage, acceptance, and trust signals to delivery, quality, and DORA metrics so you can measure real impact, not just adoption. | linearb.helpdocs.io_article_n8q4ydqmkd_ai_insights | https://linearb.helpdocs.io/article/n8q4ydqmkd-ai-insights |
| Q-PB-88 | LinearB Claude Code via OTEL | Claude Code using API and OpenTelemetry (OTEL) integrations | linearb.helpdocs.io_article_p4lfzfnu0w_ai_tools_integrations | https://linearb.helpdocs.io/article/p4lfzfnu0w-ai-tools-integrations |
| Q-PB-89 | LinearB targets 50+ developers | Built for engineering teams with 50+ developers. | linearb.io_pricing | https://linearb.io/pricing |
| Q-PB-90 | DX three dimensions | Effectively measuring AI code assistants and agents requires focusing on three key dimensions: utilization, impact, and cost. | getdx.com_research_measuring_ai_code_assistants_and_agents_ | https://getdx.com/research/measuring-ai-code-assistants-and-agents/ |
| Q-PB-91 | DX treats agents as team extensions | In our experience, the most effective approach is to treat agents as extensions of the developers and teams that oversee their work. | getdx.com_research_measuring_ai_code_assistants_and_agents_ | https://getdx.com/research/measuring-ai-code-assistants-and-agents/ |
| Q-PB-92 | GitClear data sources | GitClear cross-references your Git history with vendor AI usage APIs and agent telemetry hooks to produce | gitclear.com_ai_roi_scorecard | https://www.gitclear.com/ai_roi_scorecard |
| Q-PB-93 | GitClear churn metric | Diff Delta quantifies durable change vs. churn. | gitclear.com_ai_roi_scorecard | https://www.gitclear.com/ai_roi_scorecard |
| Q-PB-94 | GitClear pricing by team size | All plans are flexibly priced, based on team size. | gitclear.com_pricing | https://www.gitclear.com/pricing |
| Q-PB-95 | Martian offline set | from 5 major open-source projects, each with human-verified golden comments | raw.githubusercontent.com_withmartian_code_review_benchmark_main_README.md | https://raw.githubusercontent.com/withmartian/code-review-benchmark/main/README.md |
| Q-PB-96 | Martian open-sources everything | the PRs, the golden comments, the LLM judge prompts, the evaluation pipeline, and a continuously-updated online benchmark that avoids training data leakage | raw.githubusercontent.com_withmartian_code_review_benchmark_main_README.md | https://raw.githubusercontent.com/withmartian/code-review-benchmark/main/README.md |
| Q-PB-97 | Martian online precision from developer fixes | The LLM determines which bot suggestions correspond to actual fixes, producing per-PR precision | raw.githubusercontent.com_withmartian_code_review_benchmark_main_README.md | https://raw.githubusercontent.com/withmartian/code-review-benchmark/main/README.md |
| Q-PB-98 | Martian funding claim | because Martian is funded independently of the code review market, our business doesn't benefit from any particular tool winning | raw.githubusercontent.com_withmartian_code_review_benchmark_main_methodology_summary.md | https://raw.githubusercontent.com/withmartian/code-review-benchmark/main/methodology/summary.md |
| Q-PB-99 | Martian gold set size and origin | The current version builds on Augment and Greptile's published dataset with a curated gold set of 173 golden comments across 50 PRs | raw.githubusercontent.com_withmartian_code_review_benchmark_main_methodology_summary.md | https://raw.githubusercontent.com/withmartian/code-review-benchmark/main/methodology/summary.md |
| Q-PB-100 | ReviewBench corpus | ReviewBench contains 219 pull requests from 187 public open source licensed repositories spanning 19 languages | github.blog_ai_and_ml_reviewbench_an_open_benchmark_for_ai_code_review_ | https://github.blog/ai-and-ml/reviewbench-an-open-benchmark-for-ai-code-review/ |
| Q-PB-101 | ReviewBench label agreement | Their true/false-positive judgments agreed with ReviewBench 96.6% of the time. | github.blog_ai_and_ml_reviewbench_an_open_benchmark_for_ai_code_review_ | https://github.blog/ai-and-ml/reviewbench-an-open-benchmark-for-ai-code-review/ |
| Q-PB-102 | ReviewBench LLM grader | We use Claude Sonnet 5 as the LLM grader | github.blog_ai_and_ml_reviewbench_an_open_benchmark_for_ai_code_review_ | https://github.blog/ai-and-ml/reviewbench-an-open-benchmark-for-ai-code-review/ |
| Q-PB-103 | GitHub tunes Copilot review with it | our offline evaluation of Copilot code review (CCR) has become more effective at anticipating the direction of production experiments | github.blog_ai_and_ml_reviewbench_an_open_benchmark_for_ai_code_review_ | https://github.blog/ai-and-ml/reviewbench-an-open-benchmark-for-ai-code-review/ |
| Q-PB-104 | Signal65 manual grading | All reviews were manually graded by Signal65 analysts against a pre-defined rubric. | signal65.com_wp_content_uploads_2026_03_Signal65_Insights_Evaluating_AI_Code_Review_Tools.pdf | https://signal65.com/wp-content/uploads/2026/03/Signal65-Insights_Evaluating-AI-Code-Review-Tools.pdf |
| Q-PB-105 | Signal65 Bugbot result | Cursor BugBot achieved the highest precision (95.95%) and the fewest false positives (3), but found 23% fewer true positives than CodeRabbit | signal65.com_wp_content_uploads_2026_03_Signal65_Insights_Evaluating_AI_Code_Review_Tools.pdf | https://signal65.com/wp-content/uploads/2026/03/Signal65-Insights_Evaluating-AI-Code-Review-Tools.pdf |
| Q-PB-106 | Signal65 Copilot result | GitHub Copilot produced the most false positives of any tool (41) at 64.35% precision. | signal65.com_wp_content_uploads_2026_03_Signal65_Insights_Evaluating_AI_Code_Review_Tools.pdf | https://signal65.com/wp-content/uploads/2026/03/Signal65-Insights_Evaluating-AI-Code-Review-Tools.pdf |
| Q-PB-107 | Signal65 disclosure | Signal65 provides research, analysis, advising, and … consulting to many high-tech companies, including … those mentioned in this paper. | signal65.com_wp_content_uploads_2026_03_Signal65_Insights_Evaluating_AI_Code_Review_Tools.pdf | https://signal65.com/wp-content/uploads/2026/03/Signal65-Insights_Evaluating-AI-Code-Review-Tools.pdf |
| Q-PB-108 | Signal65 Qodo result | Qodo Merge led in raw true positive count (129) but generated 7.5x more false positives than CodeRabbit and achieved only 81.13% precision. | signal65.com_wp_content_uploads_2026_03_Signal65_Insights_Evaluating_AI_Code_Review_Tools.pdf | https://signal65.com/wp-content/uploads/2026/03/Signal65-Insights_Evaluating-AI-Code-Review-Tools.pdf |
| Q-PB-109 | Luxor vendor benchmark | In this independent 2026 benchmark of Luxor Agent Cloud and 6 other leading tools, Luxor Agent Cloud catches 84 of 122 real, production bugs across 50 pull requests | tenki.cloud_benchmarks_code_reviewer.md | https://tenki.cloud/benchmarks/code-reviewer.md |
| Q-PB-110 | Field acceptance of CodeRabbit comments | our results show that agentic reviews receive mixed reception: 36.4% were accepted and 7.3% triggered discussion, while 56.3% were rejected. | arxiv.org_pdf_2607.03316v1 | https://arxiv.org/pdf/2607.03316v1 |
| Q-PB-111 | Rejection reasons | Rejections were primarily associated with invalid suggestions that were false positives, redundant, or out of scope, as well as misalignment with developer intent and coding practices. | arxiv.org_pdf_2607.03316v1 | https://arxiv.org/pdf/2607.03316v1 |
| Q-PB-112 | Study window and CodeRabbit release date | from CodeRabbit's release on September 19, 2023, to September 30, 2025, the date of our data collection. | arxiv.org_pdf_2607.03316v1 | https://arxiv.org/pdf/2607.03316v1 |
| Q-PB-113 | Copilot hand-off to cloud agent in preview | Passing suggestions to Copilot cloud agent is in public preview and subject to change. | docs.github.com_en_copilot_concepts_agents_code_review | https://docs.github.com/en/copilot/concepts/agents/code-review |
| Q-PB-114 | Martian categories, no scope category | category tags (bug, security, concurrency, data, api, perf, test_gap, doc_defect, style, speculative) | raw.githubusercontent.com_withmartian_code_review_benchmark_main_README.md | https://raw.githubusercontent.com/withmartian/code-review-benchmark/main/README.md |

## New primary sources

All are vendor documentation, vendor pages or benchmark materials not in evidence.md Part 4. Dates are as shown on the page, otherwise undated.

- **CodeRabbit docs** (CodeRabbit, undated): PR validation using linked issues; Built-in Pre-Merge Checks; Custom checks; CI/CD Pipeline Analysis; Slop Detection; Claude Code integration; Code Guidelines; Fix with AI; Plans and pricing (URLs in quote table).
- **Greptile docs** (Greptile, undated): Jira Integration; Linear Integration; TREX; Claude Code Plugin; Pricing.
- **Qodo:**
  - PR-Agent docs "fetching_ticket_context" (open-source repository, undated).
  - Qodo docs "Use ticket context in code reviews" (undated).
  - Qodo pricing page.
  - Qodo blog "How we built a real-world benchmark for AI code review" (undated in text).
  - PR-Agent repository page (The-PR-Agent/pr-agent, MIT).
- **Cursor:**
  - Bugbot docs (undated).
  - "Updates to Bugbot for Teams and Individuals" (May 11, 2026).
  - "Building Bugbot" (page shows May 6, 2026; it may be a related-post date).
  - "Graphite" acquisition post (Dec 19, 2025).
  - Cursor forum threads 152712 (Feb 2026) and 151367.
- **Graphite:** AI Reviews docs; AI review customization docs; pricing page (undated).
- **GitHub:**
  - Copilot code review concept docs (undated).
  - Changelog "Copilot code review: new configurations and controls" (June 12, 2026).
  - "ReviewBench: An open benchmark for AI code review" (Oct 5, 2026).
  - Copilot plans page.
  - Community discussion #178108.
- **Bito:** Jira integration docs; pricing page. **Sourcery:** plans docs. **Ellipsis:** pricing page.
- **Sonar:**
  - SonarQube Server 2026.3 "Quality gates for AI code".
  - "Make your agent verify its code" (Sonar Vortex).
  - Plans and pricing.
- **Semgrep:** Assistant/Multimodal overview; Guardian overview; Multimodal metrics and methodology (results as of Aug 21, 2025); pricing.
- **Snyk:**
  - Docs "Snyk Studio agentic integrations".
  - Product update "Snyk Studio: Introducing Asynchronous, Hooks-Based Guardrails for AI Agents" (May 11, 2026).
  - Plans page.
- **Analytics vendors:**
  - Faros AI impact page and Claude Code ROI blog.
  - Jellyfish AI Impact insights and pricing pages.
  - LinearB AI Insights, AI Tools Integrations and pricing.
  - DX "Measuring AI code assistants and agents".
  - GitClear AI ROI scorecard and pricing.
- **Benchmarks:**
  - Martian Code Review Bench (README and methodology summary, GitHub repo withmartian/code-review-benchmark, MIT).
  - Signal65 "Evaluating AI Code Review Tools: A Real-World Bug Detection Study" (2026).
  - Luxor/tenki.cloud code-reviewer benchmark (May 20, 2026).
  - GitLab issue #590266, an analysis of the Qodo benchmark by GitLab, which sells Duo Code Review.
- **Study:** Lin, Liang, Tantithamthavorn & Thongtanunam, "Is Agentic Code Review Helpful? Mining Developers' Feedback to CodeRabbit Reviews in the Wild", arXiv 2607.03316v1 (3 Jul 2026).

## Unreachable

- **codereview.withmartian.com** (the Martian leaderboard): the page is rendered with JavaScript, and the saved text is 51 bytes. It is said to show F1, precision and recall per tool (unverified). Offline results exist only as JSON in the repository; I did not compute scores from them.
- **Current Bugbot rates on cursor.com/pricing:** the page text shows only plan check marks; per-review rates were not rendered.
- **Bito seat price, Graphite Business details and Copilot Business price:** not in the rendered page text.
- **ReviewBench leaderboard figures:** not in the blog text; the leaderboard is on the ReviewBench website, which was not fetched.

## Not covered

- Other AI reviewers named in benchmarks but not researched: Augment Code Review, Cubic, Baz, CodeAnt, Macroscope, Propel, Kodus, GitLab Duo Code Review and Claude Code's own review features. Coding agents' self-checks are other workers' parts.
- Company stage and funding for most vendors (Q7) was not checked beyond the Cursor–Graphite acquisition.
- Q10 user reports were sampled only for CodeRabbit (Lin et al.), Bugbot (forum) and Copilot (community discussion). G2 and Reddit reviews were not used.
- Sonar's Gitar, CodeRabbit Plan/Triage/Coding Agent and Qodo's "Agentic Toolbox" were seen only as one-line descriptions. Their docs were not read.
- The Qodo/PR-Agent ticket check and CodeRabbit's issue assessment were not tested hands-on (read-only research).
