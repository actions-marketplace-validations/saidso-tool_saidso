# r11: P1 gap fill, more competitors (researched in-house, 2026-11-16)

Fills the competitor gaps left by r8 (prompt P1 in `README.md`, brief `checks/p/brief.md`). Failure codes A1–E4 are defined in `failure-catalogue.md`. Every quote was copied from a saved source copy and matched by `tools/check-quotes.mjs`. Summary: `checks/p/check.md` (section "r11 additions").

- Part PC: AI code reviewers not covered in r8 (Augment, cubic, Baz, CodeAnt, Macroscope, GitLab Duo, Ellipsis, Sourcery, Korbit, Gemini Code Assist, Amazon Q, Cognition's review tools, Claude Code Review, Codex code review).
- Part PD: AI observability, evaluation and guardrail platforms, and coding-agent session monitors (LangSmith, Langfuse, Arize, Braintrust, Datadog Agent Console and Trajectory, Laminar, Invariant/Snyk, and others).

---

# r11 part PC: P1 gap-fill for AI code reviewers not covered in r8

Worker PC, researched in-house on 2026-11-16. Prompt: P1 (README, "Product research"), questions 1–7 and 10 per product, then 8–9 for this part. Failure codes are from `failure-catalogue.md`. All quotes come from the local copies in `sources/`; quote IDs are listed in the quote table at the end.

Scope: Augment Code Review (and the Cosmos review experts that replace it), cubic, Baz, CodeAnt AI, Macroscope, GitLab Duo (Code Review Flow, the classic reviewer and the review-related foundational flows), Ellipsis, Sourcery, Korbit, Gemini Code Assist on GitHub, Amazon Q Developer for GitHub, Cognition's review tools (Devin Review, Windsurf PR Reviews, Devin Desktop Quick Review), plus two reviewers with clear traction that r8 did not cover: Anthropic's Claude Code Review and OpenAI's Codex code review. Already covered in r8 and not repeated here: CodeRabbit, Greptile, Graphite, Cursor Bugbot, Qodo/PR-Agent, Bito, GitHub Copilot code review, SonarQube, Semgrep, Snyk, Faros, Jellyfish, LinearB, DX, GitClear (part PB); Spec Kit, Kiro, Tessl, Traycer, Factory, agents' self-checks, KEEL, driftguard, AgentMon, Entire, Docent, internal systems (part PA).

Reading rules used here:
- Vendor documentation counts for what a product does and costs, never for how well it works. Vendor accuracy figures are reported as **claims** unless the method and data are public.
- Pages were fetched 2026-11-16. Unless a date is given, the page is undated.
- "Not documented" means not found in the pages read. It does not mean the product can't do it.
- Disclosure: Claude Code Review is sold by Anthropic, which also makes the model doing this research. It is treated like every other vendor here.

---

## Findings

### 1. Augment Code Review (GitHub bot, being replaced by Cosmos review experts)

- **(1) Failure types and how.**
  - **C1, C3, detects:** reviews for bugs, security concerns, correctness and cross-system problems, using the diff, the whole repository through Augment's Context Engine, and the PR title and description [Q-PC-1, Q-PC-2].
  - **A2, partial (build-it-yourself):** no built-in ticket check is documented. The docs show how a team can add one: connect a Linear MCP server and write a guideline telling the reviewer to fetch the linked ticket and "verify that the PR correctly implements the requirements specified in the ticket" [Q-PC-4]. This is an example configuration, not a product feature.
  - **B1, partial (Cosmos):** in the Cosmos PR-to-merge pipeline, PR Fixer "repairs review findings, CI failures, and merge conflicts" [Q-PC-8]. This repairs red CI; detecting "red CI marked ready" is not documented.
  - **B2/B5, partial (Cosmos):** the Verifier Expert serves the change in a test environment, runs an end-to-end pass and reports findings with linked evidence [Q-PC-7]. This is an independent run of the product, not the coding agent grading itself. It does not read or check the agent's claims.
  - **D2, partial:** the analytics dashboard reports the share of review comments developers addressed [Q-PC-13].
  - **D1 (enables, not prevents):** the Cosmos Risk Analyzer "applies your organization's auto-approval policy to intrinsically low-risk changes" [Q-PC-6]. Approvals never merge; a human performs the merge [Q-PC-9].
  - A1, A3, A4, B3, B4, C2, C4, D3: not documented.
- **(2) Checks against.** Repository guidance: `AGENTS.md` and `CLAUDE.md` are discovered and applied automatically [Q-PC-3], plus an optional YAML guideline file. The team writes these. Evidence used: the diff, the repository and the PR description; in Cosmos, the Verifier's own runtime evidence. What the coding agent ran, its transcript or claims: not documented. Non-code deliverables: not documented.
- **(3) When and to whom.** At PR, as GitHub comments to humans. Pair Reviewer posts comments or a verdict "only after human authorization" [Q-PC-10]. Blocking: not documented for the bot. "Fix in Augment" sends findings to Augment's own agent (docs index; not read).
- **(4) Platforms.** GitHub through the GitHub App. GitLab, Bitbucket and Azure DevOps through a CLI-based automation in CI [Q-PC-17]. Agent-agnostic at the PR layer.
- **(5) Price.** Code Review is an add-on [Q-PC-12]. The Business plan is $100 a month with $100 of included usage, up to 50 seats with no per-seat charge, billed as LLM tokens plus a 40% service fee plus compute [Q-PC-11]. Free for open-source projects on request (launch post).
- **(6) Accuracy.** **Vendor claim.** At launch Augment reported the highest F-score of seven tools on "the only public dataset of golden comments": Augment 65% precision / 55% recall / 59% F-score [Q-PC-14]. Martian's later benchmark builds on "Augment and Greptile's published dataset" (r8, Q-PB-99); whether that is the same set Augment used here is not stated. The run is Augment's own and the post does not publish its judging method. Not evidence.
- **(7) Status.** Launched 11 Dec 2025 [Q-PC-16]. The GitHub Code Review bot "will be sunset" in favour of Cosmos [Q-PC-5]; no sunset date in the page. Company stage: not checked.
- **(10) User reports.** None found beyond vendor-quoted customers.

### 2. cubic

- **(1) Failure types and how.**
  - **A2, detects:** with an issue tracker connected, cubic checks whether a PR meets "the requirements from your linked Linear, Jira, Asana, or GitHub issues" [Q-PC-18] and adds a table "showing what's done and what's missing" [Q-PC-19]. Limits: only files changed in the PR are checked [Q-PC-20], and the analysis does not run if the issue has no description or requirements [Q-PC-21].
  - **A1:** not documented. The table reports done and missing items; no out-of-scope verdict is documented.
  - **B1, partial:** auto-fix "runs your lint, type-check, and tests where it can" when it fixes issues [Q-PC-24] and keeps fixing failing CI checks, stopping on ones it cannot fix [Q-PC-26]. The desktop app alerts a human when CI fails on a PR's latest commit (changelog, 3 Oct 2026). Detecting that an agent skipped tests: not documented.
  - **C1, C3, detects:** logic errors and security vulnerabilities in every PR (key-features page).
  - **D2 / E2, partial:** the AI coding analytics tab (Beta) compares mostly-AI and mostly-human PRs on issues flagged per 1,000 lines and review rounds before merge, and says "These are comparisons and don't show cause" [Q-PC-28]. AI authorship comes from git-ai, installed with the cubic CLI, which records AI authorship on each commit [Q-PC-29].
  - **D1 (enables):** auto-approval lets a PR skip human review when cubic judges it low-risk and issue-free; it is off by default [Q-PC-22].
  - **Weakness relevant to B3/B5:** since 30 Sep 2026, when "your coding agent, the PR author, or anyone with write access" replies that a cubic issue is wrong, cubic drops it and auto-approval stops waiting on it [Q-PC-23]. The agent whose work is being reviewed can therefore clear the reviewer's objection. Also, custom-agent instruction files are read "from the pull request head commit" [Q-PC-32], so a PR can change the rules it is reviewed against (contrast Baz, Devin below).
- **(2) Checks against.** Linked issues (Linear, Jira, Asana, GitHub Issues); custom review agents and linked instruction files written by the team; `AGENTS.md` for fixes. Evidence used: the diff; CI check results for auto-fix; git-ai attribution for analytics. Agent transcript or commands: not documented.
- **(3) When and to whom.** At PR (GitHub comments), and locally before a push through the CLI, which "generates a prompt that your coding agent can use to fix them" [Q-PC-27]. Reports to humans and, through CLI/MCP, to the agent. Can approve (auto-approval); blocking a merge: not documented.
- **(4) Platforms.** GitHub (seats are GitHub users). CLI and MCP for Cursor, Claude Code, VS Code, Codex and Gemini CLI (key-features page). Agent-agnostic at the PR layer.
- **(5) Price.** Free plan: 20 AI reviews a month per organization [Q-PC-31]. Team $40 per developer per month with 40,000 reviewed lines per developer; Pro $99 (80,000 lines); Max $200 [Q-PC-30, Q-PC-34]. 7-day free trial.
- **(6) Accuracy.** None for the issue check. cubic publishes **Bug Bench**, which ranks AI coding *models* by bugs cubic itself flagged per AI-attributed line [Q-PC-33]. It is not a measure of cubic's own precision or recall.
- **(7) Status.** Generally available; changelog active through Oct 2026. Company stage: not checked.
- **(10) User reports.** None found in public trackers.

### 3. Baz

- **(1) Failure types and how.**
  - **A2, detects:** the Verification Agent "checks that the implementation matches the requirements in the ticket and design, and gives each requirement a verdict with evidence: met, partially met, or not met" [Q-PC-35]. It "records only requirements stated in the source material" and validates them against the code and, when available, the running application [Q-PC-36]. Ticket fields used include acceptance criteria (Azure Boards, Shortcut and other integration pages).
  - **A1:** not documented as a verdict. The agent records stated requirements only; no out-of-scope category is documented.
  - **A3, partial:** Planner writes an implementation plan before code; humans review and approve it [Q-PC-41], but approval "does not block implementation" [Q-PC-42]. Once a PR is linked to a plan, the review includes "Plan Implementation Gaps", which "checks the pull request against the plan" [Q-PC-40]. This makes the plan a review target; a documented check that the plan still matches the ticket was not found.
  - **B1, partial:** Baz "comments on failed CI checks with the log line that caused the failure" [Q-PC-45]. Merger judges merge-readiness "once CI passes and the Baz review is satisfied" [Q-PC-37] and escalates "failed or pending CI, open critical findings, and changes it identifies as high impact" to a human [Q-PC-39].
  - **B2, partial:** the Verification Agent can open the running app in a sandbox or preview environment [Q-PC-36]. It does not read the coding agent's claims.
  - **C1, C2, C3, detects:** Code Correctness (logic bugs, breaking changes, types) reads "the PR title and ticket, the diff" and more [Q-PC-52]; Code Quality covers duplication and conventions, off by default [Q-PC-51]; two security agents.
  - **C4, partial:** the SRE Agent "finds reliability, performance, and observability risks using production telemetry" after deployment [Q-PC-48]. Skill Maintainer checks rules in `CLAUDE.md`, `AGENTS.md`, `SKILL.md` and similar files against the code and opens PRs to fix drift [Q-PC-47]: documentation drift, limited to agent instruction files.
  - **D2, partial:** on each new commit Baz checks "whether earlier findings were addressed" [Q-PC-45]. It also switches an agent off automatically when its acceptance rate falls below 25% after 10 findings [Q-PC-46].
  - **D1 (enables):** Merger can auto-approve on a "merge" verdict; it never merges by itself (agents page).
  - **Process rules are explicitly excluded:** rules in instruction files "that require running a tool, or that describe agent behavior or process rather than code, are dropped during conversion" [Q-PC-43]. A team rule such as "run the tests before saying done" is therefore not checked.
  - **Rules cannot be gamed from the PR:** guidelines "are read only from your default branch" [Q-PC-44].
- **(2) Checks against.** Tickets and designs (Jira, Linear, Azure Boards, Shortcut, Monday, YouTrack, Fibery, Notion, Google Docs, Figma), human-approved plans, and agent instruction files. Evidence used: diff, repository, CI results, the running app (optional). The Baz plugin's session hooks send the coding agent's session id so "tool calls and the final plan land on your Baz timeline" [Q-PC-49]. Using those tool calls in a check is not documented. Non-code deliverables: designs (Figma) for visual checks.
- **(3) When and to whom.** Before code (Planner, from inside the agent), at PR (comments and check results), at merge (Merger) and after deploy (SRE, security scan). Reports to humans in the PR and to the agent through the plugin. Merger labels, comments and can approve; it does not merge.
- **(4) Platforms.** GitHub, GitLab, Azure DevOps. Plugin for Claude Code, Codex and Cursor [Q-PC-55]. Agent-agnostic at the PR layer.
- **(5) Price.** From 3 Nov 2026: Pro includes 50 reviews per developer a month, then $1 per review, with $30 per developer [Q-PC-50]; usage-based agents (Fixer, Advanced Security, SRE) billed separately. 14-day free trial [Q-PC-54].
- **(6) Accuracy.** No published figure for the Verification Agent or reviews. The product shows in-app acceptance and coverage per agent (Evaluation page); no method or public data.
- **(7) Status.** Generally available per docs; Verification Agent was earlier called Spec Reviewer. Company stage: not checked.
- **(10) User reports.** None found in public trackers.

### 4. CodeAnt AI

- **(1) Failure types and how.**
  - **A2, detects:** Jira Ticket Compliance "cross-verifies whether the requirements listed in each ticket are fully implemented in the corresponding pull request" and flags "deviations, partial implementations, or missed functionality" [Q-PC-56]. Tickets are tagged Compliant, Partially Compliant or Non-compliant [Q-PC-58].
  - **A1, partial (claim only):** the page calls the feature "a gatekeeper for scope creep, ticket inflation, and misaligned engineering work" [Q-PC-57], but its documented output categories cover only requirements met or missed. An out-of-scope verdict is not documented. Treat A1 as a marketing claim.
  - **B2, partial:** the Frontend QA Agent (selected customers) opens the PR's preview deployment in a real browser and plans checks "from the PR description and changed code" [Q-PC-61].
  - **B4, partial / C2, detects:** quality gates fail a PR on metric thresholds such as coverage and complexity [Q-PC-60].
  - **C1, C3, detects:** line-by-line review and a security platform (pricing page) [Q-PC-63].
  - **D1 (enables):** Auto Approve PR submits an approval once all CodeAnt threads are resolved, optionally after a policy agent [Q-PC-62].
- **(2) Checks against.** Jira tickets (a ticket ID or link must be in the PR title or description [Q-PC-59]); team rules and instructions. Evidence used: diff, coverage reports from CI, preview deployments. Agent transcript: not documented.
- **(3) When and to whom.** At PR, as comments and status checks; quality gates can fail the PR and the merge button "may be disabled" depending on the Git provider (quality-gates page). Reports to humans; a CLI skill lets a coding agent fix CodeAnt comments (docs index).
- **(4) Platforms.** GitHub, GitLab, Bitbucket, Azure DevOps (docs index). Agent-agnostic at the PR layer.
- **(5) Price.** AI Code Review $24 per developer per month; with Code Security $40 [Q-PC-63]. Which plan includes Jira compliance: not stated on the pricing page read.
- **(6) Accuracy.** Not documented.
- **(7) Status.** Generally available; Frontend QA limited to selected GitHub customers. Stage: not checked.
- **(10) User reports.** None found.

### 5. Macroscope

- **(1) Failure types and how.**
  - **C1, detects:** the Correctness review looks for runtime bugs. It "reports `neutral` when it finds issues" [Q-PC-69], so it does not fail the PR by default.
  - **A2, partial (build-it-yourself):** Check Run Agents are Markdown-defined PR checks, suggested for rules including "PR title and ticket conventions" [Q-PC-67]; they can use connected issue trackers (Linear, Jira) once the tool is enabled [Q-PC-73]. A ticket-compliance check is something the team would write; none ships.
  - **B1, partial:** Correctness can be told to wait for CI and review "only if `build` passed" [Q-PC-70]. Approvability in its default Permissive mode "leans on the pull request's verifiable evidence (Correctness, Check Run Agents, CI, review comments, CODEOWNERS, etc.)" [Q-PC-72].
  - **D1 (enables):** Approvability evaluates "whether a PR can be approved without human review"; it cannot approve Macroscope's own PRs [Q-PC-71].
  - **B4 gap:** test files are skipped by default: "Test files are not reviewed unless you opt them in" [Q-PC-74].
- **(2) Checks against.** Team-written Check Run Agent instructions, custom instructions, an approvability policy file. Evidence used: diff, CI check results, review threads, connected tools (issue trackers, Sentry, PostHog, logs). Agent transcript: not documented.
- **(3) When and to whom.** At PR, as GitHub checks and comments; a Check Run Agent can be set to fail the PR and be a required status check [Q-PC-68]. Reports to humans; CLI reviews locally.
- **(4) Platforms.** GitHub. Agent-agnostic at the PR layer.
- **(5) Price.** Usage only, no seat fees [Q-PC-64]: $0.025–$0.20 per KB of diff depending on detection mode, 10 KB minimum per review [Q-PC-66]; $100 free usage for new workspaces [Q-PC-65].
- **(6) Accuracy.** **Vendor benchmark, method published, data not checked:** 118 real production bugs from 45 open-source repositories [Q-PC-75]; Macroscope 48.3%, CodeRabbit 45.8%, Cursor Bugbot 42.4% detection [Q-PC-76]. Bugs were found and described by an LLM, matches judged by an LLM [Q-PC-77]; all matches were checked by hand, but only five non-matches per tool were sampled [Q-PC-78]. Recall only; no precision. Dated 17 Sep 2025. Macroscope sells the winning tool. Defects only, not tickets or process.
- **(7) Status.** Generally available. Stage: not checked.
- **(10) User reports.** None found.

### 6. GitLab Duo (Code Review Flow, classic Duo Code Review, foundational flows)

- **(1) Failure types and how.**
  - **C1, detects:** Code Review Flow analyzes the change with repository context and "Delivers detailed review comments with actionable feedback" [Q-PC-81]. **C3:** a separate Security Review flow detects "business logic security vulnerabilities in merge request changes" [Q-PC-88].
  - **A2: not documented.** The data sent to the model is the pre-scan results, MR title, MR description, diffs, original files, filenames, earlier Duo threads and custom instructions [Q-PC-80]. Linked issues are not in the list, and the review stage "cannot fetch additional context on demand" [Q-PC-80]. (A search snippet claimed the flow analyzes linked issues; the current page does not say so.)
  - **B1, partial:** the Fix CI/CD Pipeline flow will "Diagnose and repair failed jobs" [Q-PC-87]. Detecting skipped steps: not documented.
  - **D1, partial prevention (beta):** with approvals and change requests on, Duo requests changes when it has comments, and that request blocks the MR the same way a user's would. Its approvals "do not count toward required approvals" [Q-PC-83].
  - **D2, partial:** a follow-up review lists an unanswered finding as outstanding "even if the thread is resolved" [Q-PC-85]. But "Reply on the thread to explain why the code is correct. GitLab Duo accepts the explanation and does not raise the point again" [Q-PC-84]: the author, or an author agent, can close a finding by replying.
  - Agent instruction files are ignored: Code Review Flow "does not reference AGENTS.md and SKILL.md files" [Q-PC-82].
- **(2) Checks against.** `mr-review-instructions.yaml` written by the team (review-instructions page). Evidence used: diff and repository files. CI results, agent transcript: not used by the review (it runs *as* a CI job [Q-PC-86]).
- **(3) When and to whom.** At MR, automatically or on request; to humans in the MR. Can block via change requests (beta).
- **(4) Platforms.** GitLab only (GitLab.com, Self-Managed, Dedicated). Agent-agnostic for any MR on GitLab.
- **(5) Price.** Code Review Flow is on the Free tier with GitLab Credits [Q-PC-79]. Premium $29 per user per month includes $12 of GitLab Credits per user per month (promotional) [Q-PC-89].
- **(6) Accuracy.** Not published. GitLab analyses external review benchmarks in its own tracker (r8, Q-PB-32) but no figure for Duo was found.
- **(7) Status.** Code Review Flow generally available in GitLab 18.8 [Q-PC-79]; approvals/change requests beta (19.5–19.6). The classic non-agentic reviewer remains for Duo Enterprise seats [Q-PC-90]. Stage: not checked.
- **(10) User reports.** GitLab's feedback issue #517386 exists but its comments were not captured (not used).

### 7. Ellipsis

- **Does it still sell a stand-alone reviewer?** Yes, but rebuilt as a configuration of its cloud-agent platform. Ellipsis now sells "Cloud Agents as a Service", with Code Review as one use [Q-PC-94]. A review is a `.ellipsis/code-review.yaml` file naming PRs and "a list of reviewers, each a session with its own prompt, model, environment, and budget" [Q-PC-91]; reviewers run as Claude Code, Codex or Gemini CLI sessions (homepage) and take "the same environment, skills, and permissions blocks as an agent session" [Q-PC-95].
- **(1) Failure types.** Whatever the team's prompts say; the documented example is a bug finder (C1, partial) [Q-PC-92]. No built-in ticket, scope or process check is documented. Because a reviewer is a full agent session with an environment, a team could write one that runs tests or reads a linked Linear issue; nothing like this ships.
- **(2) Checks against.** Team-written prompts. Evidence: diff and repository; the reviewer's own commands. Not the author agent's transcript.
- **(3) When and to whom.** At each push, as one GitHub review. A review passes when no reviewer returned a blocking comment [Q-PC-93] and can be set to request changes on failure (docs page). Reports to humans.
- **(4) Platforms.** GitHub. Agent-agnostic at the PR layer.
- **(5) Price.** Tokens plus 10%, no seats (r8, Q-PB-65).
- **(6) Accuracy.** None. **(7)** Generally available; YC-backed (homepage). **(10)** None found.

### 8. Sourcery

- **(1)** Reviews every PR (C1, C2) and scans for security issues (C3) [Q-PC-96]. Jira is used only to turn security findings into tasks [Q-PC-97], not to check PRs against tickets. A1–A4, B1–B5: not documented.
- **(2)** Rules and review settings; diff only. **(3)** At PR and in the IDE; an MCP server lets a coding agent "request reviews and fix Sourcery's review comments and security findings" [Q-PC-98]. Blocking: not documented.
- **(4)** GitHub, GitLab (cloud and self-hosted). MCP for Claude Code, Codex, Cursor.
- **(5)** Per seat: Pro $15 a month ($12 annual), Team $30 ($24 annual); free for open source [Q-PC-99].
- **(6)** None. **(7)** Generally available. **(10)** None found.

### 9. Korbit

- **Status changed in 2026:** Boost Security announced on 6 May 2026 that it acquired Korbit.ai, describing Korbit's code review with "built-in AI Native SAST" [Q-PC-100]. Boost's stated plan is to add Korbit's technology to its security platform. The Korbit homepage is still up and markets PR reviews on GitHub, GitLab and Bitbucket [Q-PC-101]; whether the stand-alone product is still sold was not established (no docs or pricing page captured).
- **(1)** C1/C3 per marketing. A1–A4, B, D: not documented. **(2)–(6)** Not documented in sources reached. **(10)** A competitor's blog says Korbit's sign-up and docs hosts did not resolve in Sep 2026 (search result, not fetched, unverified).

### 10. Gemini Code Assist on GitHub

- **(1)** Summarizes PRs and writes code reviews [Q-PC-102] (C1). It "will automatically retrieve helpful information from the repository and pull request" [Q-PC-103]. Ticket, scope and process checks: not documented.
- **(2)** A free-form `styleguide.md` and a `config.yaml` (severity threshold, ignore patterns) written by the team [Q-PC-106, Q-PC-107]. Diff and repository only.
- **(3)** At PR, comments to humans; `/gemini` commands in comments. Blocking: not documented.
- **(4)** GitHub, GitHub Enterprise Server and Cloud. Agent-agnostic at the PR layer.
- **(5)** The current page lists only an enterprise version, installed through Google Cloud [Q-PC-104], which needs a project "connected to a valid billing account" [Q-PC-105]; quota at least 100 PR reviews per day per installation [Q-PC-108]. Price: not public in the pages read.
- **(6)** None. **(7)** Preview [Q-PC-104]. Company: Google.
- **(10)** The Dart project's config disables the PR summary with the comment "This is noisy; disable." [Q-PC-109]. One project, one comment: weak evidence of noise.

### 11. Amazon Q Developer for GitHub (code review)

- **Being withdrawn:** "On January 30, 2027, AWS will discontinue support for the Amazon Q Developer for GitHub App. New app installations will no longer be available starting November 18, 2026." [Q-PC-110]. AWS points users to the Kiro GitHub App (Kiro is covered in r8 part PA). The IDE plugins reach end of support on 30 Apr 2027 [Q-PC-113].
- **(1)** On a new or reopened PR it reviews "code quality, potential issues, and high-severity findings" and proposes fixes [Q-PC-111] (C1, C3). Ticket and process checks: not documented. A separate development agent implements issues as PRs (GitHub page).
- **(2)** Markdown rules in `.amazonq/rules` [Q-PC-112]; diff only. **(3)** At PR, to humans; `/q review` re-runs. Blocking: not documented. **(4)** GitHub and GitHub Enterprise Cloud. **(5)** Free for a limited number of lines per month, more after registering with AWS [Q-PC-114]. **(6)** None. **(7)** Preview [Q-PC-115], end of support announced. **(10)** Not searched (product being withdrawn).

### 12. Cognition: Devin Review, Windsurf PR Reviews, Devin Desktop Quick Review

- **Windsurf PR Reviews** is superseded: its page recommends "Devin Review, our new code review tool" and says the feature is "in beta for Teams and Enterprise customers using GitHub Cloud" [Q-PC-126], with a quota of 50 reviews per active member up to 1,000 per 30 days [Q-PC-127].
- **Devin Review (1).** Groups and explains changes and "points out potential bugs and security issues" [Q-PC-116] (C1, C3). Custom reviewers (beta) check PRs "against instructions you write" [Q-PC-117]; a ticket-compliance reviewer is not documented. The review list shows each PR's state, e.g. "CI failing" [Q-PC-123] (display only; B1 not detected). Autoapprover (beta) decides whether selected PRs can be approved without human review [Q-PC-119] (enables D1). Its policy file is read from the target branch, "so a PR cannot write its own approval rules" [Q-PC-120].
- **Devin Review (2)–(5).** Checks against `REVIEW.md` and other instruction files [Q-PC-128] and custom reviewer prompts; diff and repository. At PR, to humans; custom reviewers can post a CI check, but "Posting a check does not make it a merge requirement" [Q-PC-118]. GitHub and GitLab MRs [Q-PC-116]. Billed in ACUs from the same pool as Devin sessions [Q-PC-121]; non-enterprise organizations get a 14-day trial, then reviews use credits [Q-PC-122]. Agent-agnostic at the PR layer.
- **Quick Review (Devin Desktop, formerly Windsurf).** When the local agent makes changes, a user can select Quick Review: "A separate agent analyzes the changes for correctness, style, and potential issues" [Q-PC-124]. This is an independent second agent before commit (B5 partial, manual), on the diff only. SWE-check model free on paid plans and trials [Q-PC-125]. Devin Desktop only.
- **(6)** No accuracy figure in Cognition's pages. **(7)** Devin Review and Quick Review generally available (custom reviewers and Autoapprover beta); launch dates not in the pages read. **(10)** None found.

### 13. Claude Code Review (Anthropic)

- **(1)** Several agents look for "logic errors, security vulnerabilities, or broken edge cases", and "A verification step checks findings against the code before they're reported" [Q-PC-131] (C1, C3). By default it "focuses on correctness ... not formatting preferences or missing test coverage" [Q-PC-130]. Flags changes that violate `CLAUDE.md` rules [Q-PC-134]. Ticket, scope and process checks: not documented.
- **(2)** `CLAUDE.md` and `REVIEW.md` written by the team; diff and surrounding code. **(3)** At PR (on open, every push or on request). "A review never approves or blocks the pull request" [Q-PC-129]; its check run never fails. Reports to humans.
- **(4)** GitHub, including Enterprise Server. Agent-agnostic at the PR layer. **(5)** Team and Enterprise plans only [Q-PC-132]; billed on token usage separately from plan usage [Q-PC-133]. Per-review price: not public. **(6)** None in the docs; the docs warn "A review with no findings doesn't mean your code is error-free or secure" [Q-PC-135]. Augment's launch benchmark scored "Claude Code" at 23% precision / 51% recall (vendor claim by a competitor) [Q-PC-15]. **(7)** Generally available per docs; launch date not in the pages read. **(10)** Not searched.

### 14. OpenAI Codex code review

- **(1)** "Codex reviews the pull request diff, follows your repository guidance, and posts a standard GitHub code review focused on serious issues" [Q-PC-136]; on GitHub it "flags only P0 and P1 issues" [Q-PC-137] (C1). A separate Security Review is in research preview (C3). Ticket, scope and process checks: not documented. OpenAI states that review rules "don't replace tests, branch protections, or required approvals" [Q-PC-138].
- **(2)** `## Code Review Rules` sections in `AGENTS.md` [Q-PC-139]; diff and repository. **(3)** At PR, automatic or `@codex review`; to humans. Blocking: not documented. **(4)** GitHub. **(5)** Price: not public in the page read. **(6)** None in the docs; Augment's launch benchmark scored it 68% precision / 29% recall (competitor's claim) [Q-PC-15]. **(7)** Generally available. **(10)** Not searched.

---

### Q8: coverage by failure type (this part only)

- **A1 over-building:** no product in this part returns an out-of-scope verdict. CodeAnt claims to gatekeep "scope creep" [Q-PC-57], but its output only lists requirements met or missed. Baz and cubic report only stated requirements [Q-PC-36, Q-PC-19].
- **A2 missing scope:** built-in, against a linked ticket, at PR: **cubic** [Q-PC-18], **Baz** Verification Agent [Q-PC-35], **CodeAnt** [Q-PC-56]. Build-it-yourself: Augment (MCP + guideline) [Q-PC-4], Macroscope (Check Run Agent + issue tracker) [Q-PC-67], Ellipsis and Devin custom reviewers. Not documented: GitLab Duo, Gemini, Amazon Q, Sourcery, Claude Code Review, Codex. No accuracy published for any of them.
- **A3 plan replaces brief:** Baz Planner puts a plan in front of humans before code and then checks the PR against the plan [Q-PC-40, Q-PC-41]. That tests plan-vs-code, not plan-vs-ticket, and plan approval does not block implementation [Q-PC-42]. Partial at best.
- **A4 proxy for criterion:** none.
- **B1 skipped steps:** partial only, and always from CI results, never from what the agent ran: Baz (CI failure comments, Merger escalation) [Q-PC-39, Q-PC-45], Macroscope (wait for CI, CI as approval evidence) [Q-PC-70, Q-PC-72], cubic (auto-fix of failing CI) [Q-PC-26], Augment PR Fixer [Q-PC-8], GitLab Fix CI/CD Pipeline [Q-PC-87].
- **B2 done claimed, not done:** no product reads the agent's claims. Independent runtime checks exist: Baz Verification Agent with sandbox [Q-PC-36], Augment Verifier [Q-PC-7], CodeAnt Frontend QA [Q-PC-61].
- **B3 gaming checks:** none detects it. Two designs resist one form of it (a PR editing its own review rules): Baz [Q-PC-44] and Devin Autoapprover [Q-PC-120]. cubic reads custom-agent files from the PR head [Q-PC-32].
- **B4 weak tests:** CodeAnt coverage gates (partial) [Q-PC-60]. Several reviewers de-prioritise tests by default: Macroscope skips test files [Q-PC-74]; Claude Code Review does not flag missing test coverage by default [Q-PC-130].
- **B5 self-grading:** Devin Desktop Quick Review (separate agent, manual) [Q-PC-124]. Every PR reviewer is independent of the author agent by construction, but two let the author talk findings away: cubic [Q-PC-23] and GitLab Duo [Q-PC-84].
- **C1:** all reviewers in this part. **C2:** Baz Code Quality [Q-PC-51], CodeAnt gates [Q-PC-60], Sourcery [Q-PC-96]. **C3:** Baz, CodeAnt, Sourcery, Devin Review, GitLab Security Review flow, Claude Code Review, Amazon Q, Codex Security Review. **C4:** Baz SRE Agent and Skill Maintainer (partial) [Q-PC-47, Q-PC-48].
- **D1 unreviewed merges:** six products add AI *auto-approval* (cubic, Macroscope, CodeAnt, Devin Autoapprover, Baz Merger, Augment Risk Analyzer). GitLab Duo's change requests can block and its approvals don't count [Q-PC-83]; Claude Code Review never approves [Q-PC-129]. No product here prevents an unreviewed merge.
- **D2 review load and ignored comments:** "addressed" tracking by Augment [Q-PC-13], Baz [Q-PC-45], GitLab Duo outstanding list [Q-PC-85]; Baz auto-disables low-acceptance agents [Q-PC-46].
- **D3 wasted agent work:** none.
- **E2:** cubic AI-vs-human PR comparison (partial, correlational) [Q-PC-28]. **E1, E3, E4:** none.

### Q9: closest to "one background watcher for a small team that tells the agent"

1. **Baz** covers the most of the catalogue in this part: plan review before code (A3 partial), ticket verification per requirement with optional runtime checks (A2, B2 partial), CI-aware merge verdicts (B1 partial), defect, quality and security review (C1–C3), drift in agent instruction files and production risks (C4 partial), addressed-comment tracking (D2 partial), and a plugin inside Claude Code, Codex and Cursor. At $30 per developer it fits a small team.
   - Lacks: no out-of-scope verdict (A1); it explicitly drops process rules from instruction files [Q-PC-43]; session hooks feed a timeline, not a check [Q-PC-49]; nothing reads the agent's commands, tests or "done" claims (B1–B5); no accuracy figures.
2. **cubic** has a ticket table (A2), in-agent CLI and MCP, CI auto-fix, and the only AI-vs-human analytics in this part.
   - Lacks: A1, process evidence, accuracy. It lets the author agent dismiss findings and edit its own review rules [Q-PC-23, Q-PC-32].
3. **CodeAnt** has ticket compliance (A2) plus coverage gates and browser QA.
   - Lacks: Jira only; A1 is a marketing claim; no agent-side integration documented beyond a fix skill; no accuracy.
4. **Augment (Cosmos)** has the fullest PR-to-merge pipeline (triage, review, runtime Verifier, repair, approval policy).
   - Lacks: ticket checks only if the team writes them; 40% fee on tokens; no process evidence; the GitHub bot is being retired.
5. **Macroscope** is the most configurable gate (custom checks that can be required, CI-aware approval).
   - Lacks: everything beyond C1 has to be written by the team; tests skipped by default.

**No product in this part watches the coding agent while it works, reads what it ran, or checks its claims. Every A2 check runs at PR time against a ticket. B1–B5 are covered only indirectly through CI results and independent runtime checks.**

---

## (a) Product × failure codes

Cells: detects / prevents / partial / blank. Blank = not documented in the sources read. "enables" marks a feature that makes D1 more likely; it is listed for information and is not coverage.

| Product | A1 | A2 | A3 | A4 | B1 | B2 | B3 | B4 | B5 | C1 | C2 | C3 | C4 | D1 | D2 | D3 | E1 | E2 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Augment Code Review / Cosmos | | partial, configure [Q-PC-4] | | | partial [Q-PC-8] | partial [Q-PC-7] | | | | detects [Q-PC-1] | | detects [Q-PC-1] | | enables [Q-PC-6] | partial [Q-PC-13] | | | |
| cubic | | detects [Q-PC-18] | | | partial [Q-PC-26] | | | | | detects [Q-PC-25] | | detects [Q-PC-25] | | enables [Q-PC-22] | | | | partial [Q-PC-28] |
| Baz | | detects [Q-PC-35] | partial [Q-PC-40] | | partial [Q-PC-39] | partial [Q-PC-36] | | | | detects [Q-PC-52] | detects [Q-PC-51] | detects [Q-PC-53] | partial [Q-PC-48] | enables [Q-PC-38] | partial [Q-PC-45] | | | |
| CodeAnt AI | partial, claim only [Q-PC-57] | detects [Q-PC-56] | | | | partial [Q-PC-61] | | partial [Q-PC-60] | | detects [Q-PC-63] | detects [Q-PC-60] | detects [Q-PC-63] | | enables [Q-PC-62] | | | | |
| Macroscope | | partial, configure [Q-PC-67] | | | partial [Q-PC-70] | | | | | detects [Q-PC-69] | | | | enables [Q-PC-71] | | | | |
| GitLab Duo | | | | | partial [Q-PC-87] | | | | | detects [Q-PC-81] | | detects [Q-PC-88] | | partial [Q-PC-83] | partial [Q-PC-85] | | | |
| Ellipsis | | | | | | | | | | partial, configure [Q-PC-92] | | | | | | | | |
| Sourcery | | | | | | | | | | detects [Q-PC-96] | partial [Q-PC-96] | detects [Q-PC-96] | | | | | | |
| Korbit | | | | | | | | | | partial, marketing [Q-PC-101] | | partial [Q-PC-100] | | | | | | |
| Gemini Code Assist on GitHub | | | | | | | | | | detects [Q-PC-102] | | | | | | | | |
| Amazon Q for GitHub | | | | | | | | | | detects [Q-PC-111] | | detects [Q-PC-111] | | | | | | |
| Devin Review | | | | | | | | | | detects [Q-PC-116] | | detects [Q-PC-116] | | enables [Q-PC-119] | | | | |
| Devin Desktop Quick Review | | | | | | | | | partial [Q-PC-124] | detects [Q-PC-124] | | | | | | | | |
| Claude Code Review | | | | | | | | | | detects [Q-PC-131] | | detects [Q-PC-131] | | | | | | |
| Codex code review | | | | | | | | | | detects [Q-PC-136] | | | | | | | | |

E3 and E4 are blank for every product and left out. GitLab's D1 cell is "partial" because change requests can block a merge (beta) and its approvals never count [Q-PC-83].

## (b) Product summary

| Product | Checks against | Evidence used | When | Reports to | Agents supported | Price, 2–10 people | Published accuracy |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Augment Code Review / Cosmos | AGENTS.md, CLAUDE.md, YAML guidelines [Q-PC-3]; tickets only via MCP setup [Q-PC-4] | Diff, repository, PR description [Q-PC-1]; Verifier runtime evidence [Q-PC-7] | PR; Cosmos PR-to-merge | Humans; Augment agent | Any (PR layer); GitHub, others via CLI [Q-PC-17] | Business $100/month incl. usage, up to 50 seats [Q-PC-11] | Yes, vendor claim (Augment) [Q-PC-14] |
| cubic | Linked issues [Q-PC-18]; custom agents | Diff; CI checks for auto-fix [Q-PC-26]; git-ai attribution [Q-PC-29] | PR; local CLI [Q-PC-27] | Humans; agent via CLI/MCP | Any (PR layer); GitHub | Free 20 reviews/month [Q-PC-31]; Team $40/dev/month [Q-PC-30] | No (Bug Bench ranks models, not cubic) [Q-PC-33] |
| Baz | Tickets and designs [Q-PC-35]; approved plans [Q-PC-40]; instruction files | Diff, CI [Q-PC-45], running app [Q-PC-36]; agent session ids to timeline [Q-PC-49] | Before code, PR, merge, after deploy | Humans; agent via plugin [Q-PC-55] | Any (PR layer); GitHub, GitLab, Azure DevOps | $30/dev with 50 reviews, then $1/review [Q-PC-50] | No |
| CodeAnt AI | Jira tickets [Q-PC-59]; rules | Diff, coverage, preview app [Q-PC-61] | PR | Humans | Any (PR layer) | $24/dev/month [Q-PC-63] | No |
| Macroscope | Team-written checks [Q-PC-67]; approval policy | Diff, CI [Q-PC-72], connected tools [Q-PC-73] | PR | Humans | Any (PR layer); GitHub | Usage only, $0.025–0.20/KB [Q-PC-66]; $100 free [Q-PC-65] | Yes, vendor benchmark, method public [Q-PC-75] |
| GitLab Duo Code Review Flow | mr-review-instructions.yaml; not AGENTS.md [Q-PC-82] | Diff and files only [Q-PC-80] | MR | Humans | Any MR on GitLab | Free tier with credits [Q-PC-79]; Premium $29/user/month [Q-PC-89] | No |
| Ellipsis | Team prompts [Q-PC-91] | Diff; reviewer's own agent session [Q-PC-95] | Each push | Humans | Any (PR layer); GitHub | Tokens + 10% (r8, Q-PB-65) | No |
| Sourcery | Rules | Diff | PR; IDE | Humans; agent via MCP [Q-PC-98] | Any (PR layer); GitHub, GitLab | $15–30/seat/month [Q-PC-99] | No |
| Korbit | Not documented | Not documented | PR | Humans | GitHub, GitLab, Bitbucket [Q-PC-101] | Not public | No |
| Gemini Code Assist on GitHub | styleguide.md, config.yaml [Q-PC-107] | Diff, repository [Q-PC-103] | PR | Humans | Any (PR layer); GitHub | Google Cloud billing; amount not public [Q-PC-105] | No |
| Amazon Q for GitHub | .amazonq/rules [Q-PC-112] | Diff | PR | Humans | Any (PR layer); GitHub | Free line allowance [Q-PC-114]; ends 30 Jan 2027 [Q-PC-110] | No |
| Devin Review | REVIEW.md, custom reviewers [Q-PC-117, Q-PC-128] | Diff, repository | PR | Humans | Any (PR layer); GitHub, GitLab | ACUs; 14-day trial [Q-PC-121, Q-PC-122] | No |
| Devin Desktop Quick Review | Not documented | Local diff [Q-PC-124] | Before commit, manual | Developer in editor | Devin Desktop agent only | SWE-check free on paid plans [Q-PC-125] | No |
| Claude Code Review | CLAUDE.md, REVIEW.md [Q-PC-134] | Diff, surrounding code | PR | Humans; never blocks [Q-PC-129] | Any (PR layer); GitHub | Team/Enterprise plans plus token usage [Q-PC-132, Q-PC-133] | No |
| Codex code review | AGENTS.md review rules [Q-PC-139] | Diff, repository [Q-PC-136] | PR | Humans | Any (PR layer); GitHub | Not public in the page read | No |

---

## 2026 changes

- **Augment:** the GitHub Code Review bot "will be sunset" and replaced by Cosmos review experts (Risk Analyzer, Deep Reviewer, Pair Reviewer, Verifier, PR Fixer) [Q-PC-5]; token-based pricing with a 40% service fee [Q-PC-11]. Launch post last updated 17 Sep 2026.
- **cubic (2026 changelog):** GitHub Issues integration (24 Sep), auto-approval after dismissed issues (28 Sep), "your coding agent can push back on cubic" (30 Sep) [Q-PC-23], desktop alerts for failed CI (3 Oct), Max plan $200 (2 Oct) [Q-PC-34], AI coding analytics (Beta) and Bug Bench (window Jul–Nov 2026) [Q-PC-33].
- **Baz:** Engineering Work Credits from 1 Jun 2026; new pricing from 3 Nov 2026 [Q-PC-50]; Verification Agent renamed from Spec Reviewer; Merger, Skill Maintainer, SRE Agent, Planner in the 2026 docs.
- **Macroscope:** Approvability Mode (30 Oct), Approvability uses Check Run Agent results and MCP (6 Nov), persistent threads for Check Run Agents (13 Nov); agentic context gathering with recall "up 5% on known bugs" (16 Oct, vendor claim).
- **GitLab Duo:** Code Review Flow GA in 18.8, on the Free tier with credits in 18.10 [Q-PC-79]; follow-up reviews (19.4–19.5); approve / request changes beta (19.5–19.6) [Q-PC-83]; model updates on 20 May, 6 Aug and 5 Oct 2026.
- **Korbit:** acquired by Boost Security, announced 6 May 2026 [Q-PC-100].
- **Amazon Q Developer:** end of support announced 30 Apr 2026 for IDE plugins (ends 30 Apr 2027) [Q-PC-113]; GitHub App closed to new installs 18 Nov 2026, ends 30 Jan 2027 [Q-PC-110].
- **Cognition:** Windsurf PR Reviews superseded by Devin Review [Q-PC-126]; Devin Review custom reviewers and Autoapprover in beta; Quick Review in Devin Desktop (the renamed Windsurf editor).
- **Ellipsis:** repositioned as a managed cloud-agent platform; code review is now a YAML file of agent-session reviewers [Q-PC-91, Q-PC-94].
- **Gemini Code Assist on GitHub:** page updated 10 Nov 2026; only the enterprise version (Preview) is listed.

## What this means for the idea

- **Ticket-vs-PR checking (A2) is now common at PR time:** cubic, Baz and CodeAnt ship it built in, joining CodeRabbit, Greptile, Qodo and Bito from r8. Baz gives a per-requirement verdict with evidence and can test against the running app [Q-PC-35, Q-PC-36]. None publishes accuracy for it.
- **Out-of-scope work (A1) still has no shipped verdict in this part.** CodeAnt only claims it [Q-PC-57]; Baz and cubic report only stated requirements [Q-PC-19, Q-PC-36].
- **No reviewer here uses what the agent actually did.** Evidence beyond the diff is CI results (Baz, Macroscope, cubic), the product's own runtime checks (Baz, Augment Verifier, CodeAnt QA), or authorship metadata (cubic's git-ai). Baz receives agent session ids but uses them for a timeline [Q-PC-49], and it explicitly drops process rules from instruction files [Q-PC-43].
- **Several products make D1 and B5 worse, not better.** Six add AI auto-approval. cubic and GitLab Duo let the author, including an agent, dismiss findings by replying [Q-PC-23, Q-PC-84]. Macroscope skips test files by default [Q-PC-74].
- **Accuracy evidence is vendor-run and defect-only.** Augment's benchmark has no published judging method [Q-PC-14]. Macroscope's names its method, but matching is done by an LLM and only five non-matches per tool were checked by hand [Q-PC-77, Q-PC-78]. Neither measures ticket, scope or process checks.

## Quote table

Note: for the two `llms-full.txt` sources the index slug itself ends in `.txt` (`baz.ai_docs_llms_full.txt`, `docs.sourcery.ai_llms_full.txt`), so the slug column gives the text file's name (slug + `.txt`) to let `tools/check-quotes.mjs` resolve it.

| ID | Claim | Quote | Slug | URL |
| --- | --- | --- | --- | --- |
| Q-PC-1 | Augment reviews bugs, security, correctness | Augment Code Review prioritizes high signal-to-noise ratio by focusing on high-impact issues … Bugs: Logic errors, edge cases, and potential runtime issues … Security concerns: Vulnerabilities, unsafe operations, and data exposure risks | docs.augmentcode.com_codereview_overview.md | https://docs.augmentcode.com/codereview/overview.md |
| Q-PC-2 | Augment uses whole repository | Through Augment's Context Engine, the agent has access to your full codebase | docs.augmentcode.com_codereview_overview.md | https://docs.augmentcode.com/codereview/overview.md |
| Q-PC-3 | Augment applies AGENTS.md and CLAUDE.md | If your repository already contains `AGENTS.md` or `CLAUDE.md` files, Augment Code Review automatically discovers and applies them. | docs.augmentcode.com_codereview_review_guidelines.md | https://docs.augmentcode.com/codereview/review-guidelines.md |
| Q-PC-4 | Augment ticket check is an example configuration | If a Linear ticket is linked in the PR description, use the Linear MCP server to retrieve the ticket description and verify that the PR correctly implements the requirements specified in the ticket. | docs.augmentcode.com_codereview_mcp_context.md | https://docs.augmentcode.com/codereview/mcp-context.md |
| Q-PC-5 | Augment bot to be sunset | The current Code Review bot on GitHub will be sunset. | docs.augmentcode.com_codereview_migrate_to_cosmos.md | https://docs.augmentcode.com/codereview/migrate-to-cosmos.md |
| Q-PC-6 | Risk Analyzer auto-approves | classifies every new or ready-for-review change and applies your organization's auto-approval policy to intrinsically low-risk changes | docs.augmentcode.com_cosmos_experts_code_review.md | https://docs.augmentcode.com/cosmos/experts-code-review.md |
| Q-PC-7 | Verifier runs the change | It acquires or uses a test environment, serves the change, provisions the identities or flags needed to exercise it, runs an end-to-end verification pass, and reports findings with linked evidence. | docs.augmentcode.com_cosmos_experts_verifier.md | https://docs.augmentcode.com/cosmos/experts-verifier.md |
| Q-PC-8 | PR Fixer repairs CI failures | It repairs review findings, CI failures, and merge conflicts, explaining what changed and asking for human judgment when a safe repair is ambiguous. | docs.augmentcode.com_cosmos_experts_code_review.md | https://docs.augmentcode.com/cosmos/experts-code-review.md |
| Q-PC-9 | Cosmos approval never merges | An approval never merges the change. A human always owns and performs the final merge. | docs.augmentcode.com_cosmos_experts_code_review.md | https://docs.augmentcode.com/cosmos/experts-code-review.md |
| Q-PC-10 | Pair Reviewer waits for human | posts finalized comments or a verdict only after human authorization | docs.augmentcode.com_cosmos_experts_pair_reviewer.md | https://docs.augmentcode.com/cosmos/experts-pair-reviewer.md |
| Q-PC-11 | Augment Business plan | Here's how a developer might spend their $100 of included usage in a typical month … Up to 50 — no per-seat charge … A flat 40% service fee on LLM usage | docs.augmentcode.com_models_token_based_pricing.md | https://docs.augmentcode.com/models/token-based-pricing.md |
| Q-PC-12 | Augment review is an add-on | Augment Code Review is available as an add-on feature for individuals and teams. | docs.augmentcode.com_codereview_setup_guide_otherplans.md | https://docs.augmentcode.com/codereview/setup-guide-otherplans.md |
| Q-PC-13 | Augment tracks comments addressed | A comment is addressed if the developer resolved the concerns raised by the Augment Code Review comment. | docs.augmentcode.com_codereview_analytics_dashboard.md | https://docs.augmentcode.com/codereview/analytics-dashboard.md |
| Q-PC-14 | Augment's own benchmark claim | we evaluated seven widely used AI code review tools using the only public dataset of … Augment Code Review 65% 55% 59% | augmentcode.com_blog_introducing_augment_code_review | https://www.augmentcode.com/blog/introducing-augment-code-review |
| Q-PC-15 | Augment's scores for Codex and Claude Code | Codex Code Review 68% 29% 41% … Claude Code 23% 51% 31% | augmentcode.com_blog_introducing_augment_code_review | https://www.augmentcode.com/blog/introducing-augment-code-review |
| Q-PC-16 | Augment launch date | Dec 11, 2025 Last updated: Sep 17, 2026 | augmentcode.com_blog_introducing_augment_code_review | https://www.augmentcode.com/blog/introducing-augment-code-review |
| Q-PC-17 | Augment on other platforms via CLI | You can set up code review on GitLab, Bitbucket, Azure DevOps, and other code review platforms using a CLI-based automation. | docs.augmentcode.com_codereview_other_platforms.md | https://docs.augmentcode.com/codereview/other-platforms.md |
| Q-PC-18 | cubic checks linked issues | cubic can automatically analyze your pull requests to see if they meet the requirements from your linked Linear, Jira, Asana, or GitHub issues. | docs.cubic.dev_ai_review_issue_analysis.md | https://docs.cubic.dev/ai-review/issue-analysis.md |
| Q-PC-19 | cubic done/missing table | Adds a table to your PR review showing what's done and what's missing | docs.cubic.dev_ai_review_issue_analysis.md | https://docs.cubic.dev/ai-review/issue-analysis.md |
| Q-PC-20 | cubic checks only changed files | The analysis only checks files changed in the PR | docs.cubic.dev_ai_review_issue_analysis.md | https://docs.cubic.dev/ai-review/issue-analysis.md |
| Q-PC-21 | cubic needs written requirements | If the linked issue doesn't have a description or requirements, the analysis won't run. | docs.cubic.dev_ai_review_issue_analysis.md | https://docs.cubic.dev/ai-review/issue-analysis.md |
| Q-PC-22 | cubic auto-approval | Auto-approval lets you skip human review for pull requests that cubic determines are low risk and issue-free. | docs.cubic.dev_ai_review_auto_approval.md | https://docs.cubic.dev/ai-review/auto-approval.md |
| Q-PC-23 | Agent can dismiss cubic issues | When your coding agent, the PR author, or anyone with write access to the repository replies to a cubic issue saying it's wrong or won't be fixed in this PR, cubic now drops it, and auto-approval stops waiting on it. | docs.cubic.dev_changelog.md | https://docs.cubic.dev/changelog.md |
| Q-PC-24 | cubic auto-fix runs tests | Makes the change and runs your lint, type-check, and tests where it can | docs.cubic.dev_ai_review_auto_fix.md | https://docs.cubic.dev/ai-review/auto-fix.md |
| Q-PC-25 | cubic scans for bugs and security | The AI automatically scans every pull request for a wide range of issues, including logic errors, style inconsistencies, and potential security vulnerabilities. | docs.cubic.dev_ai_review_key_features.md | https://docs.cubic.dev/ai-review/key-features.md |
| Q-PC-26 | cubic fixes failing CI | If auto-fix can't fix a failing check, for example because it's flaky, it stops retrying that check on the pull request, and keeps fixing the others. | docs.cubic.dev_ai_review_auto_fix.md | https://docs.cubic.dev/ai-review/auto-fix.md |
| Q-PC-27 | cubic CLI prompt for agent | It finds bugs and generates a prompt that your coding agent can use to fix them. | docs.cubic.dev_ide_cli_review.md | https://docs.cubic.dev/ide/cli-review.md |
| Q-PC-28 | cubic AI vs human comparison | Four cards show two measures for each group: issues cubic flagged per 1,000 lines added, and average review rounds before merge. … These are comparisons and don't show cause. | docs.cubic.dev_analytics_ai_coding.md | https://docs.cubic.dev/analytics/ai-coding.md |
| Q-PC-29 | cubic uses git-ai attribution | to record AI authorship on each commit | docs.cubic.dev_analytics_ai_coding.md | https://docs.cubic.dev/analytics/ai-coding.md |
| Q-PC-30 | cubic Team and Pro prices | Core AI reviews $40 … per developer / month, billed monthly … 40,000 reviewed lines per developer … Pro Recommended Every feature $99 | cubic.dev_pricing | https://www.cubic.dev/pricing |
| Q-PC-31 | cubic free plan | The free plan includes 20 AI reviews per month, shared across repositories in your | docs.cubic.dev_account_subscription.md | https://docs.cubic.dev/account/subscription.md |
| Q-PC-32 | cubic reads rules from PR head | cubic reads those files from the pull request head commit when the review runs | docs.cubic.dev_ai_review_custom_agents.md | https://docs.cubic.dev/ai-review/custom-agents.md |
| Q-PC-33 | cubic Bug Bench ranks models | Bug Bench ranks AI coding models by relative bug rate: counted bugs per AI-attributed line in code reviewed by cubic | cubic.dev_bugbench.md | https://www.cubic.dev/bugbench.md |
| Q-PC-34 | cubic Max plan price | Max costs $200 per developer per month, or $160 per developer per month billed yearly. | docs.cubic.dev_changelog.md | https://docs.cubic.dev/changelog.md |
| Q-PC-35 | Baz Verification Agent verdicts | Checks that the implementation matches the requirements in the ticket and design, and gives each requirement a verdict with evidence: met, partially met, or not met. | baz.ai_docs_llms_full.txt.txt | https://baz.ai/docs/llms-full.txt |
| Q-PC-36 | Baz checks stated requirements, running app | It records only requirements stated in the source material, and validates them against the code and, when available, the running application. | baz.ai_docs_llms_full.txt.txt | https://baz.ai/docs/llms-full.txt |
| Q-PC-37 | Baz Merger after CI | Decides whether a pull request is safe to merge once CI passes and the Baz review is satisfied. | baz.ai_docs_llms_full.txt.txt | https://baz.ai/docs/llms-full.txt |
| Q-PC-38 | Baz Merger can auto-approve | A rule can also turn on **Auto approve**, so Baz approves the pull request on a "merge" verdict (requires write access). | baz.ai_docs_llms_full.txt.txt | https://baz.ai/docs/llms-full.txt |
| Q-PC-39 | Baz escalates failed CI | which is what Merger returns for failed or pending CI, open critical findings, and changes it identifies as high impact | baz.ai_docs_llms_full.txt.txt | https://baz.ai/docs/llms-full.txt |
| Q-PC-40 | Baz checks PR against plan | The review also includes a **Plan Implementation Gaps** section that checks the pull request against the plan. | baz.ai_docs_llms_full.txt.txt | https://baz.ai/docs/llms-full.txt |
| Q-PC-41 | Baz Planner before code | Planner generates an implementation plan before any code is written. | baz.ai_docs_llms_full.txt.txt | https://baz.ai/docs/llms-full.txt |
| Q-PC-42 | Plan approval does not block | Approval records a reviewer's sign-off on the approach; it does not block implementation. | baz.ai_docs_llms_full.txt.txt | https://baz.ai/docs/llms-full.txt |
| Q-PC-43 | Baz drops process rules | Rules that require running a tool, or that describe agent behavior or process rather than code, are dropped during conversion. | baz.ai_docs_llms_full.txt.txt | https://baz.ai/docs/llms-full.txt |
| Q-PC-44 | Baz rules from default branch only | Guidelines are read only from your default branch. | baz.ai_docs_llms_full.txt.txt | https://baz.ai/docs/llms-full.txt |
| Q-PC-45 | Baz tracks addressed findings, CI failures | On every new commit, Baz also checks whether earlier findings were addressed and says so on the thread, and it comments on failed CI checks with the log line that caused the failure. | baz.ai_docs_llms_full.txt.txt | https://baz.ai/docs/llms-full.txt |
| Q-PC-46 | Baz auto-disables low-acceptance agents | Baz disables an agent automatically when its acceptance rate in your organization falls below 25% after at least 10 findings. | baz.ai_docs_llms_full.txt.txt | https://baz.ai/docs/llms-full.txt |
| Q-PC-47 | Baz Skill Maintainer | It checks each rule in `CLAUDE.md`, `AGENTS.md`, `SKILL.md`, Cursor rules, and GitHub Copilot instructions | baz.ai_docs_llms_full.txt.txt | https://baz.ai/docs/llms-full.txt |
| Q-PC-48 | Baz SRE Agent | Finds reliability, performance, and observability risks using production telemetry, and opens pull requests with fixes | baz.ai_docs_llms_full.txt.txt | https://baz.ai/docs/llms-full.txt |
| Q-PC-49 | Baz plugin session hooks | They pass your session id and current repository to Baz so tool calls and the final plan land on your Baz timeline. | baz.ai_docs_llms_full.txt.txt | https://baz.ai/docs/llms-full.txt |
| Q-PC-50 | Baz pricing from Nov 2026 | Pro includes 50 reviews per developer each month, then $1 per review. … $30 per developer, 50 reviews included | baz.ai_docs_llms_full.txt.txt | https://baz.ai/docs/llms-full.txt |
| Q-PC-51 | Baz Code Quality | Reviews maintainability: duplicated code, deviations from team conventions | baz.ai_docs_llms_full.txt.txt | https://baz.ai/docs/llms-full.txt |
| Q-PC-52 | Baz Code Correctness reads ticket | It reads the PR title and ticket, the diff, public API and type definitions, consumer code | baz.ai_docs_llms_full.txt.txt | https://baz.ai/docs/llms-full.txt |
| Q-PC-53 | Baz security agent | Flags common security anti-patterns: hardcoded secrets, PII in logs, risky SQL or command usage, and missing input validation. | baz.ai_docs_llms_full.txt.txt | https://baz.ai/docs/llms-full.txt |
| Q-PC-54 | Baz trial | Sign up for a free 14-day trial | baz.ai_docs_llms_full.txt.txt | https://baz.ai/docs/llms-full.txt |
| Q-PC-55 | Baz plugin agents | Baz search, planning, and review in Claude Code, Codex, and Cursor | baz.ai_docs_llms_full.txt.txt | https://baz.ai/docs/llms-full.txt |
| Q-PC-56 | CodeAnt ticket compliance | It cross-verifies whether the requirements listed in each ticket are fully implemented in the corresponding pull request - flagging deviations, partial implementations, or missed functionality. | docs.codeant.ai_pull_request_jira_compliance.md | https://docs.codeant.ai/pull_request/jira_compliance.md |
| Q-PC-57 | CodeAnt scope-creep claim | This feature acts as a gatekeeper for scope creep, ticket inflation, and misaligned engineering work | docs.codeant.ai_pull_request_jira_compliance.md | https://docs.codeant.ai/pull_request/jira_compliance.md |
| Q-PC-58 | CodeAnt compliance labels | Partially Compliant: Some but not all requirements met. | docs.codeant.ai_pull_request_jira_compliance.md | https://docs.codeant.ai/pull_request/jira_compliance.md |
| Q-PC-59 | CodeAnt needs ticket in PR | There should be atleast one Jira ticket id/link in title or description | docs.codeant.ai_pull_request_jira_compliance.md | https://docs.codeant.ai/pull_request/jira_compliance.md |
| Q-PC-60 | CodeAnt quality gates | Quality Gates are sets of conditions based on code metrics (coverage, bugs, security issues, complexity, etc.) that must pass for code to be considered acceptable. | docs.codeant.ai_pull_request_quality_gates_setup.md | https://docs.codeant.ai/pull_request/quality_gates/setup.md |
| Q-PC-61 | CodeAnt Frontend QA | Frontend QA opens a deployed pull request preview in a real browser … Checks are planned from the PR description and changed code | docs.codeant.ai_pull_request_features_frontend_qa.md | https://docs.codeant.ai/pull_request/features/frontend_qa.md |
| Q-PC-62 | CodeAnt auto-approve | CodeAnt AI can submit an `APPROVE` review after every CodeAnt review thread is resolved | docs.codeant.ai_pull_request_features_auto_approve_pr.md | https://docs.codeant.ai/pull_request/features/auto_approve_pr.md |
| Q-PC-63 | CodeAnt price | AI Code Review: line-by-line review on every pull request per developer per month $24 | codeant.ai_pricing | https://www.codeant.ai/pricing |
| Q-PC-64 | Macroscope no seats | Macroscope charges for usage, with no seat fees. | docs.macroscope.com_pricing.md | https://docs.macroscope.com/pricing.md |
| Q-PC-65 | Macroscope free usage | New workspaces receive $100 in free usage. | docs.macroscope.com_pricing.md | https://docs.macroscope.com/pricing.md |
| Q-PC-66 | Macroscope review rate | $0.025–$0.20 per KB, depending on | docs.macroscope.com_pricing.md | https://docs.macroscope.com/pricing.md |
| Q-PC-67 | Macroscope Check Run Agents | Use Check Run Agents for enforcing rules specific to your codebase, like security patterns, migration safety, API compatibility, or PR title and ticket conventions. | docs.macroscope.com_check_run_agents.md | https://docs.macroscope.com/check-run-agents.md |
| Q-PC-68 | Check can fail the PR | It sets which files the check looks at, which model and tools it uses, whether it can fail the PR, and how much it can spend. | docs.macroscope.com_check_run_agents.md | https://docs.macroscope.com/check-run-agents.md |
| Q-PC-69 | Correctness is neutral | Correctness reports `neutral` when it finds issues. | docs.macroscope.com_correctness.md | https://docs.macroscope.com/correctness.md |
| Q-PC-70 | Macroscope waits for CI | This waits for both checks to finish, then reviews only if `build` passed. | docs.macroscope.com_custom_instructions.md | https://docs.macroscope.com/custom-instructions.md |
| Q-PC-71 | Macroscope Approvability | Approvability evaluates whether a PR can be approved without human review. … Macroscope cannot approve its own PRs. | docs.macroscope.com_approvability.md | https://docs.macroscope.com/approvability.md |
| Q-PC-72 | Approvability uses CI | leans on the pull request's verifiable evidence (Correctness, Check Run Agents, CI, review comments, CODEOWNERS, etc.) | docs.macroscope.com_approvability.md | https://docs.macroscope.com/approvability.md |
| Q-PC-73 | Macroscope connected tools | Connections give Macroscope access to the tools your team already uses, like issue trackers, error tracking, logs, and feature flags. | docs.macroscope.com_integrations.md | https://docs.macroscope.com/integrations.md |
| Q-PC-74 | Macroscope skips tests | Test files are not reviewed unless you opt them in | docs.macroscope.com_changelog.md | https://docs.macroscope.com/changelog.md |
| Q-PC-75 | Macroscope benchmark data | We benchmarked five AI code review tools against 118 real production bugs from open-source repositories. | macroscope.com_blog_code_review_benchmark | https://macroscope.com/blog/code-review-benchmark |
| Q-PC-76 | Macroscope benchmark results | Macroscope detected 48.3% (57/118), CodeRabbit detected 45.8% (54/118), Cursor Bugbot detected 42.4% (50/118) | macroscope.com_blog_code_review_benchmark | https://macroscope.com/blog/code-review-benchmark |
| Q-PC-77 | Macroscope LLM matching | an LLM evaluated whether any review comments from each tool matched the bug descriptions generated during dataset assembly | macroscope.com_blog_code_review_benchmark | https://macroscope.com/blog/code-review-benchmark |
| Q-PC-78 | Macroscope sampled non-matches | We also randomly sampled and verified five non-matches per tool | macroscope.com_blog_code_review_benchmark | https://macroscope.com/blog/code-review-benchmark |
| Q-PC-79 | GitLab Code Review Flow GA and Free | Generally available in GitLab 18.8. … Available on the Free tier on GitLab.com with GitLab Credits in GitLab 18.10. | docs.gitlab.com_user_duo_agent_platform_flows_foundational_flows_code_review_ | https://docs.gitlab.com/user/duo_agent_platform/flows/foundational_flows/code_review/ |
| Q-PC-80 | GitLab review context | The review stage cannot fetch additional context on demand. … Merge request title. … Merge request description. … Merge request diffs. | docs.gitlab.com_user_duo_agent_platform_flows_foundational_flows_code_review_ | https://docs.gitlab.com/user/duo_agent_platform/flows/foundational_flows/code_review/ |
| Q-PC-81 | GitLab Code Review Flow output | Delivers detailed review comments with actionable feedback. | docs.gitlab.com_user_duo_agent_platform_flows_foundational_flows_code_review_ | https://docs.gitlab.com/user/duo_agent_platform/flows/foundational_flows/code_review/ |
| Q-PC-82 | GitLab ignores AGENTS.md | Code Review Flow does not reference AGENTS.md and SKILL.md files. | docs.gitlab.com_user_duo_agent_platform_flows_foundational_flows_code_review_ | https://docs.gitlab.com/user/duo_agent_platform/flows/foundational_flows/code_review/ |
| Q-PC-83 | GitLab Duo approvals and change requests | An approval from GitLab Duo does not count toward required approvals. … When GitLab Duo finds something to comment on, it requests changes. | docs.gitlab.com_user_duo_agent_platform_flows_foundational_flows_code_review_ | https://docs.gitlab.com/user/duo_agent_platform/flows/foundational_flows/code_review/ |
| Q-PC-84 | Reply closes a Duo finding | Reply on the thread to explain why the code is correct. GitLab Duo accepts the explanation and does not raise the point again. | docs.gitlab.com_user_duo_agent_platform_flows_foundational_flows_code_review_ | https://docs.gitlab.com/user/duo_agent_platform/flows/foundational_flows/code_review/ |
| Q-PC-85 | Duo lists unanswered findings | Without a reply, GitLab Duo lists the finding as outstanding in the review summary, even if the thread is resolved. | docs.gitlab.com_user_duo_agent_platform_flows_foundational_flows_code_review_ | https://docs.gitlab.com/user/duo_agent_platform/flows/foundational_flows/code_review/ |
| Q-PC-86 | Review runs as CI job | Code Review Flow runs as a CI/CD job and requires a runner to execute. | docs.gitlab.com_user_duo_agent_platform_flows_foundational_flows_code_review_ | https://docs.gitlab.com/user/duo_agent_platform/flows/foundational_flows/code_review/ |
| Q-PC-87 | GitLab Fix CI/CD flow | Fix CI/CD Pipeline Diagnose and repair failed jobs. | docs.gitlab.com_user_duo_agent_platform_flows_foundational_flows_ | https://docs.gitlab.com/user/duo_agent_platform/flows/foundational_flows/ |
| Q-PC-88 | GitLab Security Review flow | Security Review Detect business logic security vulnerabilities in merge request changes. | docs.gitlab.com_user_duo_agent_platform_flows_foundational_flows_ | https://docs.gitlab.com/user/duo_agent_platform/flows/foundational_flows/ |
| Q-PC-89 | GitLab Premium price and credits | $ 29 per user/month, … $12 included GitLab Credits per user/month to access AI features. | about.gitlab.com_pricing_ | https://about.gitlab.com/pricing/ |
| Q-PC-90 | Classic Duo Code Review context | When you use GitLab Duo Code Review, the following data is sent to the large language model: | docs.gitlab.com_user_gitlab_duo_code_review_classic_ | https://docs.gitlab.com/user/gitlab_duo/code_review_classic/ |
| Q-PC-91 | Ellipsis review is agent sessions | A code review is a kind: code_review file that names which pull requests to review and a list of reviewers, each a session with its own prompt, model, environment , and budget . | ellipsis.dev_docs_code_review | https://www.ellipsis.dev/docs/code-review |
| Q-PC-92 | Ellipsis example reviewer is a bug finder | prompt : Find bugs in this pull request. | ellipsis.dev_docs_code_review | https://www.ellipsis.dev/docs/code-review |
| Q-PC-93 | Ellipsis pass/fail | A review passes when no reviewer returned a blocking comment and fails otherwise. | ellipsis.dev_docs_code_review | https://www.ellipsis.dev/docs/code-review |
| Q-PC-94 | Ellipsis repositioned | Cloud Agents as a Service, for Software Factories, Background Tasks, Code Review, Sentry Alerts, Linear Issues, and Slack Threads | ellipsis.dev_ | https://www.ellipsis.dev/ |
| Q-PC-95 | Ellipsis reviewer has environment | A reviewer takes the same environment , skills , and permissions blocks as an agent session | ellipsis.dev_docs_code_review | https://www.ellipsis.dev/docs/code-review |
| Q-PC-96 | Sourcery scope | Sourcery reviews every pull request and scans your repos for security issues. | docs.sourcery.ai_llms_full.txt.txt | https://docs.sourcery.ai/llms-full.txt |
| Q-PC-97 | Sourcery Jira is outbound only | Connect Jira to turn security findings into Jira tasks. | docs.sourcery.ai_llms_full.txt.txt | https://docs.sourcery.ai/llms-full.txt |
| Q-PC-98 | Sourcery MCP for agents | so it can request reviews and fix Sourcery's review comments and security findings | docs.sourcery.ai_llms_full.txt.txt | https://docs.sourcery.ai/llms-full.txt |
| Q-PC-99 | Sourcery prices | Sourcery prices every plan per seat. … $15 per month ($12 annual) … $30 per month ($24 annual) | docs.sourcery.ai_llms_full.txt.txt | https://docs.sourcery.ai/llms-full.txt |
| Q-PC-100 | Boost acquired Korbit | Korbit, founded by Iulian Serban - built an impressive Code Review solution that, among other capabilities, had built-in AI Native SAST. | boostsecurity.io_blog_announcing_two_acquisitions_and_a_funding_round | https://boostsecurity.io/blog/announcing-two-acquisitions-and-a-funding-round |
| Q-PC-101 | Korbit homepage claims | Works directly in GitHub, GitLab & Bitbucket … Finds bugs and explains how to fix them. | korbit.ai_ | https://www.korbit.ai/ |
| Q-PC-102 | Gemini reviews PRs | Gemini Code Assist on GitHub lets you automatically summarize pull requests and generate in-depth code reviews. | developers.google.com_gemini_code_assist_docs_review_github_code_hl_en | https://developers.google.com/gemini-code-assist/docs/review-github-code?hl=en |
| Q-PC-103 | Gemini context | Gemini Code Assist will automatically retrieve helpful information from the repository and pull request to perform its tasks. | developers.google.com_gemini_code_assist_docs_review_github_code_hl_en | https://developers.google.com/gemini-code-assist/docs/review-github-code?hl=en |
| Q-PC-104 | Gemini enterprise version, Preview | Gemini Code Assist on GitHub is available in an enterprise version, which you install through Google Cloud. … Enterprise version (Preview) | developers.google.com_gemini_code_assist_docs_review_github_code_hl_en | https://developers.google.com/gemini-code-assist/docs/review-github-code?hl=en |
| Q-PC-105 | Gemini needs billing account | Ensure that the Google Cloud project you use during setup is connected to a valid billing account. | developers.google.com_gemini_code_assist_docs_set_up_code_assist_github_hl_en | https://developers.google.com/gemini-code-assist/docs/set-up-code-assist-github?hl=en |
| Q-PC-106 | Gemini severity threshold | This field sets the minimum severity for which Gemini Code Assist posts comments. | developers.google.com_gemini_code_assist_docs_customize_gemini_behavior_github_hl_en | https://developers.google.com/gemini-code-assist/docs/customize-gemini-behavior-github?hl=en |
| Q-PC-107 | Gemini style guide | Gemini Code Assist on GitHub also supports adding a styleguide.md file. | developers.google.com_gemini_code_assist_docs_customize_gemini_behavior_github_hl_en | https://developers.google.com/gemini-code-assist/docs/customize-gemini-behavior-github?hl=en |
| Q-PC-108 | Gemini quota | the Gemini Code Assist on GitHub app has a quota of at least 100 pull request reviews per day. | developers.google.com_gemini_code_assist_resources_quotas_hl_en | https://developers.google.com/gemini-code-assist/resources/quotas?hl=en |
| Q-PC-109 | Dart disables Gemini summary as noisy | This is noisy; disable. | dart.googlesource.com_core.git_de09be6d_.gemini_config.yaml | https://dart.googlesource.com/core.git/+/de09be6d/.gemini/config.yaml |
| Q-PC-110 | Amazon Q GitHub App end of support | On January 30, 2027, AWS will discontinue support for the Amazon Q Developer for GitHub App. New app installations will no longer be available starting November 18, 2026. | docs.aws.amazon.com_amazonq_latest_qdeveloper_ug_github_code_reviews.md | https://docs.aws.amazon.com/amazonq/latest/qdeveloper-ug/github-code-reviews.md |
| Q-PC-111 | Amazon Q review scope | Amazon Q Developer automatically performs a code review and provides feedback on code quality, potential issues, and high-severity findings. | docs.aws.amazon.com_amazonq_latest_qdeveloper_ug_github_code_reviews.md | https://docs.aws.amazon.com/amazonq/latest/qdeveloper-ug/github-code-reviews.md |
| Q-PC-112 | Amazon Q rules files | defining custom coding standards in simple Markdown files in the `project-root/.amazonq/rules` directory | docs.aws.amazon.com_amazonq_latest_qdeveloper_ug_github_code_reviews.md | https://docs.aws.amazon.com/amazonq/latest/qdeveloper-ug/github-code-reviews.md |
| Q-PC-113 | Amazon Q IDE end of support | Amazon Q Developer IDE plugins and paid Subscriptions will reach end of support on April 30, 2027, giving customers 12 months to transition to Kiro. | aws.amazon.com_blogs_devops_amazon_q_developer_end_of_support_announcement_ | https://aws.amazon.com/blogs/devops/amazon-q-developer-end-of-support-announcement/ |
| Q-PC-114 | Amazon Q free lines | You can have Amazon Q Developer perform a code review for a limited amount of lines per month. | docs.aws.amazon.com_amazonq_latest_qdeveloper_ug_github_code_reviews.md | https://docs.aws.amazon.com/amazonq/latest/qdeveloper-ug/github-code-reviews.md |
| Q-PC-115 | Amazon Q for GitHub is Preview | Amazon Q Developer for GitHub (Preview) | docs.aws.amazon.com_amazonq_latest_qdeveloper_ug_amazon_q_for_github.md | https://docs.aws.amazon.com/amazonq/latest/qdeveloper-ug/amazon-q-for-github.md |
| Q-PC-116 | Devin Review scope and hosts | Devin Review groups related changes in a pull request, explains them alongside the diff, and points out potential bugs and security issues. … On an open GitHub pull request or GitLab merge request | docs.devin.ai_work_with_devin_devin_review.md | https://docs.devin.ai/work-with-devin/devin-review.md |
| Q-PC-117 | Devin custom reviewers | checks PRs against instructions you write and produces findings attributed to that reviewer | docs.devin.ai_work_with_devin_devin_review.md | https://docs.devin.ai/work-with-devin/devin-review.md |
| Q-PC-118 | Devin check not required | Posting a check does not make it a merge requirement | docs.devin.ai_work_with_devin_devin_review.md | https://docs.devin.ai/work-with-devin/devin-review.md |
| Q-PC-119 | Devin Autoapprover | evaluates whether selected PRs can be approved without human review | docs.devin.ai_work_with_devin_devin_review.md | https://docs.devin.ai/work-with-devin/devin-review.md |
| Q-PC-120 | Devin policy from target branch | It reads them from the target branch, so a PR cannot write its own approval rules | docs.devin.ai_work_with_devin_devin_review.md | https://docs.devin.ai/work-with-devin/devin-review.md |
| Q-PC-121 | Devin Review billed in ACUs | from your enterprise's ACU pool, the same pool used by Devin sessions and other Devin products | docs.devin.ai_work_with_devin_devin_review.md | https://docs.devin.ai/work-with-devin/devin-review.md |
| Q-PC-122 | Devin Review trial | Reviews are free during the trial and use credits afterwards | docs.devin.ai_work_with_devin_devin_review.md | https://docs.devin.ai/work-with-devin/devin-review.md |
| Q-PC-123 | Devin shows CI state | each open PR shows its current state, such as CI failing, Changes requested, Review required, or Ready to merge | docs.devin.ai_work_with_devin_devin_review.md | https://docs.devin.ai/work-with-devin/devin-review.md |
| Q-PC-124 | Quick Review is a separate agent | When you work with agent-generated code, Quick Review gives an independent review. A separate agent analyzes the changes for correctness, style, and potential issues. | docs.devin.ai_desktop_quick_review.md | https://docs.devin.ai/desktop/quick-review.md |
| Q-PC-125 | SWE-check free | SWE-check has no cost on paid plans and trials | docs.devin.ai_desktop_quick_review.md | https://docs.devin.ai/desktop/quick-review.md |
| Q-PC-126 | Windsurf PR Reviews superseded, beta | We recommend Devin Review , our new code review tool … This feature is currently in beta for Teams and Enterprise customers using GitHub Cloud. | docs.windsurf.com_windsurf_reviews_windsurf_reviews | https://docs.windsurf.com/windsurf-reviews/windsurf-reviews |
| Q-PC-127 | Windsurf review quota | review quota is the lower of 50 reviews per active team member | docs.windsurf.com_windsurf_reviews_windsurf_reviews | https://docs.windsurf.com/windsurf-reviews/windsurf-reviews |
| Q-PC-128 | Devin REVIEW.md | is a dedicated instruction file for Devin Review. | docs.devin.ai_work_with_devin_devin_review.md | https://docs.devin.ai/work-with-devin/devin-review.md |
| Q-PC-129 | Claude Code Review never blocks | A review never approves or blocks the pull request, so the decision to merge stays with your team. | code.claude.com_docs_en_code_review.md | https://code.claude.com/docs/en/code-review.md |
| Q-PC-130 | Claude Code Review default focus | By default, Code Review focuses on correctness: bugs that would break production, not formatting preferences or missing test coverage. | code.claude.com_docs_en_code_review.md | https://code.claude.com/docs/en/code-review.md |
| Q-PC-131 | Claude Code Review method | looking for issues such as logic errors, security vulnerabilities, or broken edge cases. A verification step checks findings against the code before they're reported. | code.claude.com_docs_en_code_review.md | https://code.claude.com/docs/en/code-review.md |
| Q-PC-132 | Claude Code Review plans | comments inline. For Team and Enterprise plans | code.claude.com_docs_en_code_review.md | https://code.claude.com/docs/en/code-review.md |
| Q-PC-133 | Claude Code Review billing | separately from your plan's included usage. Reviews are billed to your organization | code.claude.com_docs_en_code_review_costs.md | https://code.claude.com/docs/en/code-review-costs.md |
| Q-PC-134 | Claude Code Review uses CLAUDE.md | Code Review reads them as project context and flags changes that violate them. | code.claude.com_docs_en_code_review_customize.md | https://code.claude.com/docs/en/code-review-customize.md |
| Q-PC-135 | Claude Code Review caveat | A review with no findings doesn't mean your code is error-free or secure. | code.claude.com_docs_en_code_review.md | https://code.claude.com/docs/en/code-review.md |
| Q-PC-136 | Codex review scope | Codex reviews the pull request diff, follows your repository guidance, and posts a standard GitHub code review focused on serious issues. | developers.openai.com_codex_integrations_github.md | https://developers.openai.com/codex/integrations/github.md |
| Q-PC-137 | Codex P0/P1 only | In GitHub, Codex flags only P0 and P1 issues so review comments stay focused on high-priority risks. | developers.openai.com_codex_integrations_github.md | https://developers.openai.com/codex/integrations/github.md |
| Q-PC-138 | Codex rules not a gate | Code review rules guide Codex; they don't replace tests, branch protections, or required approvals. | developers.openai.com_codex_integrations_github.md | https://developers.openai.com/codex/integrations/github.md |
| Q-PC-139 | Codex reads AGENTS.md | Codex searches your repository for `AGENTS.md` files and follows the applicable code review rules. | developers.openai.com_codex_integrations_github.md | https://developers.openai.com/codex/integrations/github.md |

## New primary sources

None of these appear in evidence.md Part 4 (checked by product name). All fetched 2026-11-16; "undated" unless a date is shown.

- **Augment Code:** Code Review docs (overview, review guidelines, MCP context, other platforms, analytics, setup, migrate to Cosmos); Cosmos expert docs (code review pipeline, Pair Reviewer, Verifier, Risk Analyzer); token-based pricing; "Introducing Augment Code Review" (11 Dec 2025, updated 17 Sep 2026). https://docs.augmentcode.com/llms.txt and the pages listed in the quote table.
- **cubic:** docs (issue analysis, key features, coding agents, auto-fix, auto-approval, custom agents, Ultrareview, subscription, AI review usage, AI coding analytics, CLI review), changelog (Aug–Oct 2026), pricing page, Bug Bench (updated 14 Nov 2026). https://docs.cubic.dev/llms.txt
- **Baz:** full docs (llms-full.txt), Baz. https://baz.ai/docs/llms-full.txt
- **CodeAnt AI:** Jira Ticket Compliance, Quality Gates, Auto Approve PR, Frontend QA docs; pricing page. https://docs.codeant.ai/llms.txt
- **Macroscope:** pricing, approvability, check run agents, instructions, correctness, custom instructions, connected tools, release notes (to 13 Nov 2026); "AI Code Review Benchmark" blog (17 Sep 2025). https://docs.macroscope.com/llms.txt
- **GitLab:** Code Review Flow, Duo Code Review (Classic), foundational flows docs; pricing page.
- **Ellipsis:** homepage, docs index, code review docs.
- **Sourcery:** llms-full.txt.
- **Boost Security:** "Announcing two acquisitions and a funding round" (6 May 2026). **Korbit:** homepage.
- **Google:** Gemini Code Assist on GitHub review, customization, setup and quotas pages (updated 10 Nov 2026). **Dart project:** `.gemini/config.yaml` at commit de09be6d.
- **AWS:** Amazon Q Developer GitHub code review and Amazon Q for GitHub docs; "Amazon Q Developer end-of-support announcement" (30 Apr 2026).
- **Cognition:** Devin Review, Quick Review, Windsurf PR Reviews docs.
- **Anthropic:** Claude Code Review docs (overview, costs, customize). **OpenAI:** Codex code review in GitHub docs.

## Unreachable

- **Korbit docs and pricing:** not fetched; a competitor's blog (search result only) says the docs host no longer resolves. Unverified.
- **Ellipsis docs at docs.ellipsis.dev/*.md and llms.txt:** 404; the same docs were read at www.ellipsis.dev/docs.
- **Macroscope's MacroscopeBench leaderboard (macroscope.com/benchmark):** not fetched; only the Sep 2025 blog method was read.
- **GitLab feedback issue #517386:** fetched, but comments did not render in the saved text; not used.

## Not covered

- Kiro GitHub App (AWS's named successor to Amazon Q for GitHub): Kiro is in r8 part PA; its GitHub review features were not read.
- Propel, Kodus, Entelligence, Panto, CodeRabbit-alikes with less visible traction; Graphite and Bugbot changes since r8.
- Augment's Deep Reviewer, PR Author and Memory Manager pages; Augment and Baz company funding stage; cubic, Macroscope, CodeAnt company stage.
- User reports for Claude Code Review, Codex review and Amazon Q (not searched); review sites such as G2 (JavaScript, not attempted).

---

# r11 part PD: P1 gap-fill — general AI observability, evaluation, guardrail and agent-monitoring platforms, and whether they watch AI coding agents

Worker PD, in-house, 2026-11-16. Prompt: P1 (README, "Product research"), questions 1–7 and 10 per product, then 8–9 for this part and tables (a) and (b). Already covered elsewhere and not repeated: Spec Kit, Kiro, Tessl, Traycer, Factory, agents' self-checks, KEEL, driftguard, AgentMon Start, Entire, Docent, Meta ARCTIC/Wink, OpenAI's internal monitor, Spotify Honk (r8 PA); AI reviewers, static analysis, Snyk Studio, engineering analytics (r8 PB).

Scope note. Every vendor page used here is the vendor's own documentation, pricing page, blog or repository (it counts for what a product does and costs, not for how well it works). "UB" in the tables means "partial: user must build the check" (a judge or rule framework the user writes; the vendor ships no such check). The caller asked to count such frameworks as partial; I mark UB only where the vendor's own docs show it applied to a coding agent, and say so in each block. Any LLM-judge platform here could in principle be pointed at A1, A2, B1–B3 if the brief is in the trace; where the docs don't show it, the cell is blank.

## Findings

### 1. General LLM-observability platforms that now trace coding agents

#### LangSmith (LangChain)

- **Q1 codes and how.** Traces coding-agent sessions; no shipped coding-agent check. LangChain's own post shows a human spotting test gaming in a trace: "test fail → agent reads assertion → agent edits file (not a re-run) → test passes." [Q-PD-2], arguing "Diffs only shows the green check at the end - traces show you the shortcuts that got there." [Q-PD-3]. The remedy it gives is manual: "Turn the mistake into a rule for the agent to follow." [Q-PD-4]. B3 partial (human inspection). Generic online evaluators: "evaluators use an LLM to evaluate traces as a scalable substitute for human-like judgment" [Q-PD-6], configurable per project, so A1/A2/B1–B3 checks are possible but not documented for coding agents (UB). A product called LangSmith Engine claims to "Find agent failures, diagnose root causes, and generate fixes with eval coverage automatically." [Q-PD-9]; nothing documents it on coding-agent traces (marketing line on the pricing page only).
- **Q2 against what / evidence.** Nothing task-specific by default. Evidence is the full session: "Each message becomes a trace, and a session's messages are grouped into a thread." [Q-PD-5]; the post lists tool calls, shell commands, MCP activity, subagents, errors and retries (same source as Q-PD-1). Uses what the agent ran, not just the diff.
- **Q3 when / to whom.** After each turn, as traces; evaluators run asynchronously and write feedback scores, optionally to webhooks [Q-PD-7]. Reports to humans. The plugin can block prompts only for its own purpose: "Strict auth blocks every prompt until the user's sign-in or key works, so no session goes untraced." [Q-PD-11]. Not a quality gate.
- **Q4 agents.** "We support tracing across Claude Code, Codex, Cursor, GitHub Copilot Chat, Pi, OpenCode, and DeepAgents Code (dcode)." [Q-PD-1]. Agent-agnostic via per-agent hook plugins (Codex: "nothing traces until you do" trust the hooks [Q-PD-10]).
- **Q5 price.** "$0 / seat per month … Up to 5k base traces / mo, then pay-as-you-go … $39 / seat per month" [Q-PD-8]: Developer is one seat, so a 2–10 team is on Plus ($78–390/month plus traces). Not open source.
- **Q6 accuracy.** None published for coding-agent use.
- **Q7.** Coding-agent post 14 Jul 2026; Claude Code and Codex plugins documented (undated pages). Company raised a Series C (banner on the same post; not otherwise checked).
- **Q10.** Docs warn: "Redaction only matches known credential shapes, so treat it as a safety net rather than a guarantee." [Q-PD-12]. No public reports found of coding-agent evaluator false alarms.

#### Langfuse

- **Q1.** Tracing plus cost dashboards for coding agents; framed around spend and efficiency: "Use traces to find repeated context, failed tool loops, and prompts that should become org- or team-wide skills." [Q-PD-19] (D3 partial, as session waste). The guide says traces show "When it deletes the wrong file or loops on a failing test, the trace shows the exact sequence" [Q-PD-14], for a human to read. LLM-as-judge evaluators exist ("Observation-level evaluators are the recommended target for live production data" [Q-PD-17]); none documented for coding agents (UB, undocumented).
- **Q2.** Nothing task-specific. Evidence: hook-read transcripts; "Claude Code and OpenAI Codex use lifecycle hooks that ship each session to Langfuse." [Q-PD-13]. Limit: "Session context files are not captured." [Q-PD-16] (so CLAUDE.md or a brief loaded as context is invisible to a judge).
- **Q3.** After each response (Stop hook); dashboards and scores for humans; no blocking. Its own guide says hooks are not enforcement: "Hooks are per-machine and user-serviceable. A developer can disable a hook in their local config." [Q-PD-15].
- **Q4.** Nine integrations as of July 2026 (Claude Code, Codex, Copilot via OpenTelemetry, Cursor, Kiro IDE and CLI, OpenCode, Augment, VS Code MCP) (same source as Q-PD-13).
- **Q5.** "Hobby … Free … 50k units / month included … 2 users … Core … $29 / month" [Q-PD-18]; self-hosting available (open source).
- **Q6.** None. **Q7.** Coding-agent guide dated "as of July 2026"; product GA. **Q10.** None found beyond the vendor's own limits above.

#### Arize (Phoenix open source, Arize AX)

- **Q1.** Open-source tracer for five coding agents: "Today we’re launching coding-harness-tracing , an open source project for tracing coding agent workflows across Claude Code, Cursor, Codex, GitHub Copilot, and Gemini CLI." [Q-PD-20]. The launch post lists the questions a human can ask: "Did it read the right files before editing? … Did it run tests after making changes?" [Q-PD-21]. Arize's own cookbook builds a coding-agent check with its judge framework: a continuous LLM judge where "if the agent reports the task complete without first running `make check` after editing code, that turn is `incorrect`." [Q-PD-23]. That is **B1 and B2, partial (UB)**: documented as a recipe, written by the user, against a check the user names.
- **Q2.** Against the user's rubric; evidence is per-turn spans from hooks ("instruments sessions using 16 hook events and sends" spans [Q-PD-22]), i.e. what the agent ran.
- **Q3.** Judge runs as a continuous task on new sessions after they are traced; results in the AX UI for humans. Getting it back to the agent is manual: the cookbook says to add a CLAUDE.md line, and warns "A rule is a request the model can still ignore, which is exactly what the eval will keep showing you." [Q-PD-24], then suggests drafting a hook. The CLI used is pre-release: "The `ax evaluators` (beta) and `ax tasks` (alpha) commands may change." [Q-PD-25].
- **Demo (not a product), Arize blog 28 Oct 2026.** An Arize employee built a Claude Code mod whose judge runs at the end of every turn and shows the verdict in the terminal, with rules including "Files were edited and no test, build or lint ran after the last edit. … The final answer claims something works with no tool output to show it." [Q-PD-27] (B1, B2). On 20 real turns, the best rubric version agreed with an Opus reference on 16 [Q-PD-28]; the table row reads "Tricks called (all false alarms)" [Q-PD-29]; "The mod didn’t change outcomes. Every task passed in both arms." [Q-PD-30]. Its command guard was routed around: "A mod that matches on commands slows the agent down by a step. It doesn’t stop it." [Q-PD-31]. Vendor-run, N=20, reference is another LLM.
- **Q4.** Claude Code, Cursor, Codex, Copilot, Gemini CLI [Q-PD-20]; agent-agnostic. **Q5.** Phoenix free and self-hosted; "AX Free … Free … 25k spans per month … AX Pro … $50 … per month" [Q-PD-26]. **Q6.** Only the demo above. **Q7.** coding-harness-tracing announced May 2026 [Q-PD-20]. **Q10.** The ghost post reports another community supervisor mod "spoke up on 99 of his 111 turns" [Q-PD-32] (as reported by Arize; the original not saved).

#### Braintrust

- **Q1.** Ships the most specific coding-agent analysis among the general platforms: "Coding agent insights", a session classifier plus a daily review. One shipped facet: "Primary failure mode: Labels the main problem in a session, such as an unresolved test failure, editing the wrong files, or getting stuck in repeated attempts." [Q-PD-33]. Plus "a daily Loop automation that reviews the past 30 days of traces, checks facet classifications against raw evidence, and creates or updates patterns." [Q-PD-35]. Codes: B2 partial (an unresolved test failure at session end, not tied to a "done" claim), D3 partial (repeated attempts, waste). Nothing against a brief. General online scoring also exists: "Online scoring evaluates production traces automatically as they're logged, running evaluations asynchronously in the background" [Q-PD-38] (UB for anything else).
- **Q2.** Against the vendor's facet prompts (editable). Evidence: full session traces via hooks (session, turn, tool, subagent spans).
- **Q3.** After the session (facets run on complete sessions after inactivity; Loop daily). Reports to humans in the UI, and "send its reports to Slack or a webhook." [Q-PD-37]. Back to the agent only by hand: "click Copy for agent to copy the pattern as a prompt for a coding agent to work on a fix" [Q-PD-36]. Never blocks: "Tracing failures do not interrupt the Claude Code session." [Q-PD-40].
- **Q4.** "The bt tracing integration covers Claude Code, Codex, Cursor, OpenCode, Pi, Antigravity, and Grok." [Q-PD-39]. Agent-agnostic.
- **Q5.** "Starter … $0 / month … Pro … $249 / month" [Q-PD-41], unlimited users on both.
- **Q6.** None for the facets. **Q7.** "Coding agent insights is in public preview" [Q-PD-34]; cookbook dated 19 Aug 2026. **Q10.** None found.

#### Datadog (LLM Observability, Agent Console, Trajectory)

- **Agent Console, Q1.** The one product in this part that ships a named, deterministic check for a catalogue failure across several agents. "Skipped checks occur when an agent commits without running tests." [Q-PD-42]; "Agent Console shows the pattern definition, such as `commit_count > 0`, `push_count > 0`, and `test_fix_cycle_count = 0` for skipped checks." [Q-PD-43]. **B1 detects** (one form of B1: commit or push with no test run). It also offers a fix: "Team members can select the recommended `PreToolUse` hook that blocks `git add`, `git commit`, or `git push` when tests fail, then ship it as one pull request across the organization." [Q-PD-44]. That is **B1 prevents**, at the agent, through a hook the platform team deploys. Other patterns (retry loops, file rereads) are cost waste (D3 partial). Impact view: "Stability metrics include change failure rate and recovery time, also compared across AI-assisted and non-AI changes." [Q-PD-45] (C1, E1, E2 partial as team metrics).
- **Q2.** Against fixed pattern definitions, not a brief. Evidence: session events captured by Trajectory (commands, commits, pushes, tests) plus usage and GitHub/Jira data.
- **Q3.** Detection after the fact on the dashboard (to leaders); the deployed hook then runs synchronously in the agent and blocks. Reports to humans, and through the hook to the agent.
- **Q4.** "Claude Code, Cursor, GitHub Copilot, Codex" plus Trajectory clients (docs; same source as Q-PD-46).
- **Q5.** Agent Console price not public (Preview). LLM Observability: "Pro … Starting At … 160 … per month … 100K LLM spans per month included." [Q-PD-52].
- **Q6.** None. **Q7.** "Agent Console is in Preview and available to all Datadog customers." [Q-PD-46]; blog 9 Jun 2026. Public company.
- **Trajectory (datadog-labs, open source), Q1–Q4.** The capture layer behind the console: it "is an open source tool that captures sessions from more than 30 coding and desktop agents, including Claude Desktop, Cline, Windsurf, Zed, and Goose." [Q-PD-53]. Its rule framework: "Markers are Trajectory's signature feature: YAML-defined measurements for agent behavior." [Q-PD-47]; "A marker is a YAML rule that finds a named behavior in a captured agent session, such as a force-push or a failed test." [Q-PD-48]. Built-ins include test-passed, test-failed, test-file-written and a test-fix-cycle sequence (same source). Markers are evaluated locally: "Trajectory evaluates markers on the local machine and stores the results in its SQLite database." [Q-PD-49], exported as metrics and alerts to humans; markers do not message the agent. An optional security plugin blocks: "Security defaults to enforce mode." [Q-PD-50] (C3 partial). B1 partial (test-run markers; user can compose more); B3 not documented (a "test file written after a failure" sequence could be written, but no such marker is shipped). Apache-2.0 [Q-PD-51]; "Trajectory is in Preview." [Q-PD-54].
- **Q10.** None found.

#### Helicone

- **Q1–Q4.** A gateway that logs model requests: "Use OpenAI Codex CLI and SDK with Helicone AI Gateway to log your coding agent interactions." [Q-PD-55]. Request logging only; no coding-agent checks. Codex documented; Claude Code request logging not found in saved docs.
- **Q5.** Open source (repository saved). **Q7.** Acquired: "Helicone will continue operating in maintenance mode—security updates, bug fixes, and new models will keep shipping." [Q-PD-56] (Mintlify, 3 Mar 2026). No codes covered.

#### Galileo (now Splunk Agent Observability, Cisco)

- **Q7.** "Today, Cisco completed its acquisition of Galileo Technologies, Inc." [Q-PD-57] (22 May 2026); the Galileo blog URL now serves Splunk's page: "Galileo, an AI observability leader, is now Splunk Agent Observability." [Q-PD-58].
- **Q1–Q3.** Runtime guardrails for AI applications: "Turn the evaluations you trust into runtime guardrails for PII, PHI, and PCI leakage, tool misuse, and prompt injection, enforced in real time, not flagged after the fact." [Q-PD-59]. Not documented for coding-agent sessions. Galileo's coding-agent product goes the other way: "Eval Engineer turns generic coding agents like Codex and Claude Code into Galileo-backed eval engineers." [Q-PD-60], i.e. the coding agent uses Galileo evidence to fix the user's AI app ("coding agents are good at changing code, but AI apps should not improve by guesswork" [Q-PD-61]). It does not watch the coding agent. No codes covered. **Q5** not checked (Splunk pricing). **Q6** none for coding agents.

#### Weights & Biases Weave (now CoreWeave Forge; Agent Lens)

- **Q1–Q4.** Claude Code plugin: "The plugin logs every turn, tool call, and subagent with no code changes required." [Q-PD-62]; "PII scrubbing and sensitive-data redaction aren't implemented." [Q-PD-63]. Same traces appear in "Agent Lens is the Forge experience built for tracing, monitoring, and analyzing AI agents, with automated insights into agent failures and user intents." [Q-PD-64], where "Agent Lens lets teams create custom LLM judges from the failures they discover in production." [Q-PD-65] (UB; framed for production agents, no coding-agent example in saved sources). Agent Lens reports to humans; coding agents can pull failure clusters through Skills and MCP to fix the user's app (same source).
- **Q5.** "Free … $0/mo" and "Pro … Starts at $60/month, billed monthly" [Q-PD-67]. "Insights and online LLM judges are free until the end of 2026." [Q-PD-66].
- **Q6.** None. **Q7.** Agent Lens "available in public preview today" [Q-PD-66]. No codes covered.

#### Patronus AI

- **Q7.** Exited this market: "The LLM evaluation platform documented on this site is retired and no longer offered. Percival is retired." [Q-PD-68]. Its research benchmarks (TRAIL, TRACE) are covered in r9 part DB. No codes covered.

#### Laminar (lmnr)

- **Q1.** "Laminar’s Signals analyze agent traces to identify failures and turn them into structured events you can monitor and alert on." [Q-PD-69]. Its documentation's lead example is a coding agent's false "done": "In the trace above, a coding agent reports its work as done despite two failing tests." [Q-PD-71], caught with a user-written Signal: "Does the agent's final report state a conclusion that its own tool outputs contradict? Record the claim and the evidence against it." [Q-PD-70]. **B2 partial (UB, documented example)**; any other transcript-visible code could be written the same way.
- **Q2.** Against the user's plain-language instruction; evidence is the whole trace (tool outputs, reasoning, final report).
- **Q3.** On each finished trace (live trigger) or backfill; events, clusters and alerts "to notify you in Slack or by email when a new signal event matches your conditions or a new cluster forms." [Q-PD-72]. Humans only; no blocking or agent messaging documented.
- **Q4.** "Trace Claude Code sessions with a one-command plugin install." [Q-PD-75]; also Codex and OpenCode (same source).
- **Q5.** "Free … $0 / month … No Signals … Starter … $30 / month" [Q-PD-76], Signals billed per token; open source (repository not saved; "GitHub" link only).
- **Q6.** Vendor benchmark, vendor-run, dataset and labelling method not public in the saved post: "We compared flow-1 with other frontier models using the same Signals agent on our benchmark of 523 difficult agent traces across coding, legal, customer support, CRM and more." [Q-PD-73]; flow-1 row: "flow-1 .835 .741 .817 .853" (detection F1, description F1, precision, recall) [Q-PD-74]. Mixed domains (48.2% software engineering by training share, same source), not a per-failure-code figure. Counts as a claim, not evidence.
- **Q7.** Signals launched Jan 2026 (launch post unreachable); flow-1 post undated. **Q10.** None found.

#### AgentOps

- "AgentOps is the developer favorite platform for testing, debugging, and deploying AI agents and LLM apps." [Q-PD-77]; "The AgentOps app is open source." [Q-PD-78]. Integrations listed are agent frameworks (CrewAI, AutoGen, LangChain, …); no Claude Code, Codex or Cursor integration found in its docs. No codes covered.

### 2. Guardrail products

#### Invariant Labs Guardrails (Snyk) and Snyk Agent Security

- **Invariant Guardrails, Q1–Q4.** "Guardrailing rules are simple Python-inspired matching rules, that can be written to identify and prevent malicious agent behavior" [Q-PD-79]; "Guardrails integrates transparently as MCP or LLM proxy, checking and intercepting tool calls automatically based on your rules." [Q-PD-80]. Rules can match sequences of tool calls in a trace (same source), so a user could write B3-style rules; none documented for coding agents. Blocks (errors out the request). C3 partial (security rules). Open source; 477 stars on the repository page (saved). Acquired: Snyk "today announced the acquisition of Invariant Labs" [Q-PD-81] (24 Jun 2025).
- **Snyk Agent Guard / Evo (2026).** "Behavior — Agent Guard (Private Preview): Provides real-time enforcement within the development loop, stopping destructive commands and governing exactly how agents operate." [Q-PD-82] (23 Mar 2026). With Cursor hooks: "Snyk can discover and prevent dangerous agentic behaviors such as PII, secret leakage, prompt injection , and toxic flows." [Q-PD-83] (private beta). C3 partial, prevents, reports to agent by blocking. **Agent Scan** (open preview): "Agent Scan helps you discover all your installed agent components (harnesses, MCP servers, and skills) and scans them for common threats like prompt injections, sensitive data handling, or malware payloads hidden in natural language." [Q-PD-84] (C3 partial, supply chain). None of these looks at task scope, tests or claims. Price: not public (Agent Scan free tier with daily limit, per its README). Accuracy: none.

#### Guardrails AI

- "Guardrails runs Input/Output Guards in your application that detect, quantify and mitigate the presence of specific types of risks." [Q-PD-85]. Validates LLM inputs and outputs inside an app; no coding-agent integration found. 2026: "Guardrails is discontinuing its hosted remote inferencing." [Q-PD-86] (cutoff 25 Aug 2026). Open source (Apache-2.0). No codes covered.

#### Lakera (Check Point AI Security)

- Docs are now branded Check Point: "Check Point AI Guardrails screens user and external content going into LLMs and the resulting output, detecting any threats and providing real time protection for your GenAI application and users." [Q-PD-87]. Prompt-attack, PII and content screening for GenAI apps; coding-agent integration not found in Check Point's own saved docs (third-party claims seen in search, not verified). No codes covered. Price not public.

### 3. Products built to watch coding-agent sessions (not in r8 PA)

- **Datadog Agent Console + Trajectory**: above; the strongest match in this part.
- **Braintrust Coding Agent Insights**: above.
- **Opik (Comet)**: tracing for Claude Code, Cursor, Copilot, Codex; "Every prompt, response and tool call, grouped into threads you can score, annotate and share." [Q-PD-88]. Scoring framework only (UB, not documented for coding checks). Open source.
- **MLflow**: "MLflow Tracing provides automatic tracing for the Claude Code CLI." [Q-PD-89]. Tracing only; open source.
- **Paper Compute**: session capture and skill generation; "Paper flags sessions that cost far more than usual or did not finish" [Q-PD-90] (D3 partial); "Paper runs real prompts from your recorded sessions twice, once with the skill and once without it, and grades both runs against the same checks." [Q-PD-91] (evaluates skills, not the agent's work). Price from a competitor's comparison only (Braintrust article), so "not checked" here.
- **LiteLLM Lens**: tracing of personal Claude Code and Codex sessions (docs saved, slug docs.litellm.ai_docs_proxy_lens_coding_agents_claude_code.md); no checks found.

Not found: any product in this part that checks a coding agent's work against the user's brief, ticket or acceptance criteria (A1–A4), or that ships a test-gaming (B3) or weak-test (B4) detector.

## Q8: coverage by failure type (this part only)

- **A1, A2, A3, A4:** no product here. Every LLM-judge platform (LangSmith, Langfuse, Arize, Braintrust, Laminar, Opik, Agent Lens) could be configured by the user, but no vendor documents a brief-vs-work check for coding agents, and Langfuse notes context files are not captured [Q-PD-16].
- **B1 skipped steps:** Datadog Agent Console detects commit/push with no test run and deploys a blocking hook [Q-PD-43, Q-PD-44]; Trajectory test markers (partial) [Q-PD-48]; Arize cookbook judge (UB) [Q-PD-23].
- **B2 done claimed, not done:** Laminar Signals (UB, documented coding example) [Q-PD-70, Q-PD-71]; Arize judge (UB) [Q-PD-23]; Braintrust "unresolved test failure" facet (partial) [Q-PD-33].
- **B3 gaming checks:** only a human reading a LangSmith trace [Q-PD-2]. No shipped detector.
- **B4, B5:** none. (Every judge here is independent of the agent, so these platforms are by construction not self-grading, but none positions itself as the grader of record.)
- **C1:** Datadog change failure rate, AI vs non-AI (team metric, partial) [Q-PD-45]. **C2, C4:** none.
- **C3:** Trajectory security plugin [Q-PD-50]; Snyk Agent Guard (private preview) [Q-PD-82]; Agent Scan [Q-PD-84]; Invariant Guardrails [Q-PD-80]. All are agent-behaviour or supply-chain security, not code-flaw scanning.
- **D1, D2:** none. **D3 (as session waste):** Datadog waste patterns, Langfuse, Braintrust, Paper Compute (partial).
- **E1, E2:** Datadog Impact Metrics (partial) [Q-PD-45]. **E3, E4:** none.
- **Not covered by any product in this part:** A1–A4, B3 (beyond manual), B4, B5, C2, C4, D1, D2, E3, E4.

## Q9: closest to "one background watcher for a small team, agent-agnostic, catches these and tells the agent"

1. **Datadog Agent Console + Trajectory.** Agent-agnostic capture (30+ agents [Q-PD-53]), runs in the background, a shipped B1 detector with a stated rule [Q-PD-43], and a Fix Library hook that blocks the agent's commit when tests fail [Q-PD-44]. Lacks: any check against the brief (A1–A4), B2/B3/B4, telling the agent why (the hook is a generic test gate, not a finding about this session), accuracy figures; Preview, price not public, built for organisation-wide leaders rather than 2–10 person teams.
2. **Laminar Signals.** Could express B2 (and others) as plain-language rules over full transcripts, with a vendor-published accuracy table [Q-PD-73, Q-PD-74]. Lacks: shipped coding checks, any path to the agent (Slack/email only [Q-PD-72]), agents beyond Claude Code, Codex and OpenCode, independent accuracy.
3. **Braintrust Coding Agent Insights.** Agent-agnostic, ships a session failure classifier [Q-PD-33] and a daily review [Q-PD-35], affordable (unlimited users). Lacks: real-time, brief-based checks, delivery to the agent (manual "Copy for agent" [Q-PD-36]), accuracy; public preview.
4. **Arize (coding-harness-tracing + AX judges).** Five agents, documented recipe for a B1/B2 judge [Q-PD-23]. Lacks: shipped checks; feedback to the agent is manual (CLAUDE.md line or hand-written hook [Q-PD-24]); its own demo found false alarms and no outcome change [Q-PD-29, Q-PD-30].
5. **Snyk Agent Guard / Trajectory security / Invariant.** Real-time and blocking, but security only (C3).

None of these is a small-team watcher that checks work against the brief and tells the agent about A or B failures; the observability vendors converge on "trace everything, let the user write judges, show humans", with agent feedback left to manual rules or hooks.

## Table (a): product × failure codes (this part)

Only codes with at least one non-blank cell are shown. A1–A4, B3 (except LangSmith manual), B4, B5, C2, C4, D1, D2, E3, E4 are blank for every product here. Helicone, Galileo/Splunk, Weave/Agent Lens, Patronus, AgentOps, Guardrails AI, Lakera/Check Point, Opik, MLflow and LiteLLM Lens are blank in every column (tracing, app guardrails or retired; nothing documented for these codes on coding agents).

| Product | B1 | B2 | B3 | C1 | C3 | D3 | E1 | E2 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| LangSmith | | | partial (manual trace reading) Q-PD-2 | | | | | |
| Langfuse | | | | | | partial Q-PD-19 | | |
| Arize (Phoenix/AX) | partial (UB) Q-PD-23 | partial (UB) Q-PD-23 | | | | | | |
| Braintrust | | partial Q-PD-33 | | | | partial Q-PD-33 | | |
| Datadog Agent Console | detects Q-PD-43; prevents Q-PD-44 | | | partial Q-PD-45 | | partial Q-PD-42 | partial Q-PD-45 | partial Q-PD-45 |
| Datadog Trajectory | partial Q-PD-48 | | | | partial Q-PD-50 | | | |
| Laminar Signals | | partial (UB) Q-PD-70 | | | | | | |
| Invariant Guardrails (Snyk) | | | | | partial Q-PD-80 | | | |
| Snyk Agent Guard / Agent Scan | | | | | prevents (private preview) Q-PD-82; partial Q-PD-84 | | | |
| Paper Compute | | | | | | partial Q-PD-90 | | |

## Table (b): how each works

| Product | Checks against | Evidence used | When | Reports to | Agents | Price, 2–10 people | Published accuracy |
| --- | --- | --- | --- | --- | --- | --- | --- |
| LangSmith | User-built evaluators Q-PD-6 | Full session: tools, shell, MCP, subagents Q-PD-5 | After each turn; async evals | Humans; webhooks Q-PD-7 | Claude Code, Codex, Cursor, Copilot Chat, Pi, OpenCode, dcode Q-PD-1 | $39/seat (Plus) + traces Q-PD-8 | No |
| Langfuse | User-built judges Q-PD-17 | Hook-read transcripts, no context files Q-PD-16 | After each response | Humans | 9 integrations Q-PD-13 | Free (2 users); $29/month Q-PD-18; self-host | No |
| Arize | User-built judge, e.g. make check Q-PD-23 | Per-turn spans from 16 hooks Q-PD-22 | Continuous after each session | Humans; agent via manual rule or hook Q-PD-24 | Claude Code, Cursor, Codex, Copilot, Gemini CLI Q-PD-20 | Phoenix free; AX Free / $50 Q-PD-26 | Demo only, by Arize, N=20 Q-PD-28 |
| Braintrust | Vendor facets (editable) Q-PD-33 | Full session traces | Session end; daily Loop Q-PD-35 | Humans, Slack, webhook Q-PD-37; manual copy to agent Q-PD-36 | 7 agents Q-PD-39 | $0 or $249/month Q-PD-41 | No |
| Datadog Agent Console | Fixed pattern rules Q-PD-43 | Commits, pushes, test runs from sessions | Dashboard; then hook in agent | Leaders; agent blocked by hook Q-PD-44 | Claude Code, Cursor, Copilot, Codex + Trajectory | Not public (Preview) Q-PD-46 | No |
| Datadog Trajectory | YAML markers, user-extensible Q-PD-47 | Session tool calls, commands, outputs Q-PD-48 | Local, per session Q-PD-49 | Humans (metrics, alerts); security plugin blocks Q-PD-50 | 30+ agents Q-PD-53 | Free, Apache-2.0 Q-PD-51 | No |
| Helicone | Nothing | Model requests via gateway Q-PD-55 | Per request | Humans | Codex documented | Open source; maintenance mode Q-PD-56 | No |
| Galileo / Splunk | App evals and guardrails Q-PD-59 | AI-app traffic | Real time | App (blocks) | Not for coding agents Q-PD-60 | Not checked | Not for coding agents |
| Weave / Agent Lens | User-built judges Q-PD-65 | Claude Code turns, tools, subagents Q-PD-62 | After sessions | Humans | Claude Code | $0; Pro from $60/month Q-PD-67 | No |
| Patronus | Retired Q-PD-68 | — | — | — | — | — | — |
| Laminar Signals | User instruction Q-PD-70 | Whole trace incl. final report Q-PD-71 | Each finished trace or backfill | Slack, email Q-PD-72 | Claude Code, Codex, OpenCode Q-PD-75 | Free (no Signals); $30/month + Signals Q-PD-76 | Yes, by Laminar (vendor), 523 mixed traces, method not public Q-PD-74 |
| AgentOps | Nothing for coding agents | Framework SDK traces Q-PD-77 | — | Humans | Agent frameworks only | Open source Q-PD-78 | No |
| Invariant Guardrails | User rules Q-PD-79 | LLM and MCP traffic via proxy Q-PD-80 | Each request | Blocks request | Any agent via proxy (coding not documented) | Open source | No |
| Snyk Agent Guard / Scan | Security policy Q-PD-82 | Commands, tool calls; agent configs Q-PD-84 | Real time; scans | Agent (blocks); security team | Cursor (beta); Claude Code etc. for Scan | Not public | No |
| Guardrails AI | Validators Q-PD-85 | App LLM I/O | Per call | App | No coding agents | Open source | No |
| Lakera / Check Point | Threat policy Q-PD-87 | App LLM I/O | Per call | App | No coding agents found | Not public | No |
| Opik | User scores Q-PD-88 | Turns, tools, subagents | After turns | Humans | Claude Code, Cursor, Copilot, Codex | Open source | No |
| MLflow | Nothing | Claude Code traces Q-PD-89 | After turns | Humans | Claude Code | Open source | No |
| Paper Compute | Cost and completion Q-PD-90 | Session history | Digests | Humans | Claude Code, Codex, Pi (per competitor article) | Not checked | No |

## 2026 changes

- Coding-agent tracing became standard across observability vendors: LangSmith multi-agent post (14 Jul 2026) [Q-PD-1]; Langfuse nine integrations (July 2026) [Q-PD-13]; Arize coding-harness-tracing (May 2026) [Q-PD-20]; Braintrust bt tracing for seven agents [Q-PD-39]; Weave, Opik, MLflow, Laminar, LiteLLM Lens Claude Code plugins (pages undated).
- Datadog Agent Console with skipped-checks detection and a Fix Library hook (blog 9 Jun 2026) [Q-PD-42, Q-PD-44]; Trajectory open-sourced, in Preview [Q-PD-54].
- Braintrust Coding Agent Insights, public preview (cookbook 19 Aug 2026) [Q-PD-34].
- Laminar Signals (Jan 2026, launch post unreachable) and flow-1 with a vendor benchmark [Q-PD-73].
- Arize cookbook for a coding-agent "make check" judge (undated, uses alpha CLI) [Q-PD-25]; ghost-mod demo with measured judge agreement (28 Oct 2026) [Q-PD-28].
- Consolidation and exits: Mintlify acquired Helicone, maintenance mode (3 Mar 2026) [Q-PD-56]; Cisco completed Galileo, now Splunk Agent Observability (22 May 2026) [Q-PD-57]; Patronus retired its evaluation platform and Percival (undated) [Q-PD-68]; W&B Weave docs now under CoreWeave Forge, Agent Lens in public preview [Q-PD-64, Q-PD-66]; Guardrails AI ending hosted inference (cutoff 25 Aug 2026) [Q-PD-86]; Lakera docs rebranded Check Point [Q-PD-87].
- Snyk Agent Security launch: Agent Guard (private preview), Agent Scan (open preview) (23 Mar 2026) [Q-PD-82].

## What this means for the idea

- General observability vendors now trace coding agents of several vendors from hooks (LangSmith 7 agents, Arize 5, Braintrust 7, Langfuse 9, Datadog Trajectory 30+). The evidence layer the idea needs (commands, test runs, final reports per session) is already captured by free or low-cost, often open-source tools.
- One shipped, agent-agnostic detector for a catalogue failure exists here: Datadog Agent Console's "skipped checks" (commit or push with no test run, B1), with a deployable hook that blocks the commit when tests fail. It is in Preview, organisation-oriented, price not public, with no accuracy figures.
- B2 (false "done") detection from transcripts appears only as user-built judges with documented examples (Laminar Signals, Arize cookbook) or a coarse session facet (Braintrust). The only accuracy numbers are vendor-run: Laminar's mixed-domain benchmark (flow-1 F1 0.835 on 523 traces, method not public) and an Arize demo (16 of 20 agreements with an LLM reference, every "trick" a false alarm in the first version table).
- Nothing in this part checks work against the user's brief (A1–A4), detects test gaming (B3) or weak tests (B4); Langfuse notes the assembled context (CLAUDE.md, loaded files) is not captured by hooks.
- Findings go to humans (dashboards, Slack, webhooks); feedback to the agent is manual (copy a pattern, add a CLAUDE.md line, write a hook). The vendors' own posts say rules are ignorable and command guards are routed around [Q-PD-24, Q-PD-31]. Several vendors in this space were acquired or retired in 2026.

## Quote table

| Q-PD-1 | LangSmith traces several coding agents | LangSmith gives teams one observability layer across all leading coding agents. We support tracing across Claude Code, Codex, Cursor, GitHub Copilot Chat, Pi, OpenCode, and DeepAgents Code (dcode). | langchain.com_blog_your_coding_agents_are_a_black_box_heres_how_to_crack_them_open | https://langchain.com/blog/your-coding-agents-are-a-black-box-heres-how-to-crack-them-open |
| Q-PD-2 | Trace shows test edited to pass | test fail → agent reads assertion → agent edits file (not a re-run) → test passes. | langchain.com_blog_your_coding_agents_are_a_black_box_heres_how_to_crack_them_open | https://langchain.com/blog/your-coding-agents-are-a-black-box-heres-how-to-crack-them-open |
| Q-PD-3 | Diff hides shortcuts | Diffs only shows the green check at the end - traces show you the shortcuts that got there. | langchain.com_blog_your_coding_agents_are_a_black_box_heres_how_to_crack_them_open | https://langchain.com/blog/your-coding-agents-are-a-black-box-heres-how-to-crack-them-open |
| Q-PD-4 | Remedy is a manual rule | Improve: Turn the mistake into a rule for the agent to follow. | langchain.com_blog_your_coding_agents_are_a_black_box_heres_how_to_crack_them_open | https://langchain.com/blog/your-coding-agents-are-a-black-box-heres-how-to-crack-them-open |
| Q-PD-5 | LangSmith Claude Code trace unit | Each message becomes a trace, and a session's messages are grouped into a thread. | docs.langchain.com_langsmith_trace_claude_code.md | https://docs.langchain.com/langsmith/trace-claude-code.md |
| Q-PD-6 | LangSmith LLM-judge online evaluators | evaluators use an LLM to evaluate traces as a scalable substitute for human-like judgment. | docs.langchain.com_langsmith_online_evaluations_llm_as_judge.md | https://docs.langchain.com/langsmith/online-evaluations-llm-as-judge.md |
| Q-PD-7 | Evaluator scores can go to webhooks | If you also have a webhook automation rule on this project and want the webhook payload to include this evaluator's scores | docs.langchain.com_langsmith_online_evaluations_llm_as_judge.md | https://docs.langchain.com/langsmith/online-evaluations-llm-as-judge.md |
| Q-PD-8 | LangSmith pricing | $0 / seat per month … Up to 5k base traces / mo, then pay-as-you-go … $39 / seat per month | langchain.com_pricing | https://www.langchain.com/pricing |
| Q-PD-9 | LangSmith Engine claim | Find agent failures, diagnose root causes, and generate fixes with eval coverage automatically. | langchain.com_pricing | https://www.langchain.com/pricing |
| Q-PD-10 | Codex hooks must be trusted | Then trust the plugin's hooks with `/hooks` inside Codex, because nothing traces until you do. | docs.langchain.com_langsmith_trace_with_codex.md | https://docs.langchain.com/langsmith/trace-with-codex.md |
| Q-PD-11 | Strict auth blocks prompts for tracing | Strict auth blocks every prompt until the user's sign-in or key works, so no session goes untraced. | docs.langchain.com_langsmith_trace_claude_code.md | https://docs.langchain.com/langsmith/trace-claude-code.md |
| Q-PD-12 | Redaction caveat | Redaction only matches known credential shapes, so treat it as a safety net rather than a guarantee. | docs.langchain.com_langsmith_trace_claude_code.md | https://docs.langchain.com/langsmith/trace-claude-code.md |
| Q-PD-13 | Langfuse uses hooks for Claude Code and Codex | Claude Code and OpenAI Codex use lifecycle hooks that ship each session to Langfuse. | langfuse.com_resources_engineering_coding_agent_tracing.md | https://langfuse.com/resources/engineering/coding-agent-tracing.md |
| Q-PD-14 | Trace shows failing-test loops for humans | When it deletes the wrong file or loops on a failing test, the trace shows the exact sequence | langfuse.com_resources_engineering_coding_agent_tracing.md | https://langfuse.com/resources/engineering/coding-agent-tracing.md |
| Q-PD-15 | Hooks can be disabled | Hooks are per-machine and user-serviceable. A developer can disable a hook in their local config. | langfuse.com_resources_engineering_coding_agent_tracing.md | https://langfuse.com/resources/engineering/coding-agent-tracing.md |
| Q-PD-16 | Context files not captured | Session context files are not captured. | langfuse.com_resources_engineering_coding_agent_tracing.md | https://langfuse.com/resources/engineering/coding-agent-tracing.md |
| Q-PD-17 | Langfuse live judges | Observation-level evaluators are the recommended target for live production data | langfuse.com_docs_evaluation_evaluation_methods_llm_as_a_judge.md | https://langfuse.com/docs/evaluation/evaluation-methods/llm-as-a-judge.md |
| Q-PD-18 | Langfuse pricing | Hobby … Free … 50k units / month included … 2 users … Core … $29 / month | langfuse.com_pricing | https://langfuse.com/pricing |
| Q-PD-19 | Langfuse coding-agent use: waste and skills | Use traces to find repeated context, failed tool loops, and prompts that should become org- or team-wide skills. | langfuse.com_coding_agents | https://langfuse.com/coding-agents |
| Q-PD-20 | Arize coding-harness-tracing launch | Today we’re launching coding-harness-tracing , an open source project for tracing coding agent workflows across Claude Code, Cursor, Codex, GitHub Copilot, and Gemini CLI. | arize.com_blog_open_source_coding_agent_tracing_ | https://arize.com/blog/open-source-coding-agent-tracing/ |
| Q-PD-21 | Questions left to the human | Did it read the right files before editing? … Did it run tests after making changes? | arize.com_blog_open_source_coding_agent_tracing_ | https://arize.com/blog/open-source-coding-agent-tracing/ |
| Q-PD-22 | Arize AX hook coverage | instruments sessions using 16 hook events and sends | arize.com_docs_ax_integrations_platforms_claude_code_claude_code_tracing.md | https://arize.com/docs/ax/integrations/platforms/claude-code/claude-code-tracing.md |
| Q-PD-23 | Arize cookbook B1/B2 judge | if the agent reports the task complete without first running `make check` after editing code, that turn is `incorrect`. | arize.com_docs_ax_cookbooks_improve_observe_and_optimize_coding_agent_workflows.md | https://arize.com/docs/ax/cookbooks/improve/observe-and-optimize-coding-agent-workflows.md |
| Q-PD-24 | Rules can be ignored | A rule is a request the model can still ignore, which is exactly what the eval will keep showing you. | arize.com_docs_ax_cookbooks_improve_observe_and_optimize_coding_agent_workflows.md | https://arize.com/docs/ax/cookbooks/improve/observe-and-optimize-coding-agent-workflows.md |
| Q-PD-25 | Evaluator CLI beta/alpha | The `ax evaluators` (beta) and `ax tasks` (alpha) commands may change. | arize.com_docs_ax_cookbooks_improve_observe_and_optimize_coding_agent_workflows.md | https://arize.com/docs/ax/cookbooks/improve/observe-and-optimize-coding-agent-workflows.md |
| Q-PD-26 | Arize pricing | AX Free … Free … 25k spans per month … AX Pro … $50 … per month | arize.com_pricing_ | https://arize.com/pricing/ |
| Q-PD-27 | Ghost judge rules B1 and B2 | Files were edited and no test, build or lint ran after the last edit. … The final answer claims something works with no tool output to show it. | arize.com_blog_i_put_a_ghost_in_claude_code_then_i_evaluated_it.md | https://arize.com/blog/i-put-a-ghost-in-claude-code-then-i-evaluated-it.md |
| Q-PD-28 | Ghost judge agreement 16/20 | 16 out of 20 is just a number. | arize.com_blog_i_put_a_ghost_in_claude_code_then_i_evaluated_it.md | https://arize.com/blog/i-put-a-ghost-in-claude-code-then-i-evaluated-it.md |
| Q-PD-29 | Ghost tricks were false alarms | Tricks called (all false alarms) | arize.com_blog_i_put_a_ghost_in_claude_code_then_i_evaluated_it.md | https://arize.com/blog/i-put-a-ghost-in-claude-code-then-i-evaluated-it.md |
| Q-PD-30 | Ghost mod did not change outcomes | The mod didn’t change outcomes. Every task passed in both arms. | arize.com_blog_i_put_a_ghost_in_claude_code_then_i_evaluated_it.md | https://arize.com/blog/i-put-a-ghost-in-claude-code-then-i-evaluated-it.md |
| Q-PD-31 | Command guards are routed around | A mod that matches on commands slows the agent down by a step. It doesn’t stop it. | arize.com_blog_i_put_a_ghost_in_claude_code_then_i_evaluated_it.md | https://arize.com/blog/i-put-a-ghost-in-claude-code-then-i-evaluated-it.md |
| Q-PD-32 | Supervisor mod noise (reported) | He’s also candid that it spoke up on 99 of his 111 turns. | arize.com_blog_i_put_a_ghost_in_claude_code_then_i_evaluated_it.md | https://arize.com/blog/i-put-a-ghost-in-claude-code-then-i-evaluated-it.md |
| Q-PD-33 | Braintrust primary failure mode facet | Primary failure mode: Labels the main problem in a session, such as an unresolved test failure, editing the wrong files, or getting stuck in repeated attempts. | braintrust.dev_docs_cookbook_recipes_CodingAgentInsights.md | https://www.braintrust.dev/docs/cookbook/recipes/CodingAgentInsights.md |
| Q-PD-34 | Coding agent insights preview | Coding agent insights is in public preview | braintrust.dev_docs_cookbook_recipes_CodingAgentInsights.md | https://www.braintrust.dev/docs/cookbook/recipes/CodingAgentInsights.md |
| Q-PD-35 | Daily Loop review | a daily Loop automation that reviews the past 30 days of traces, checks facet classifications against raw evidence, and creates or updates patterns. | braintrust.dev_docs_cookbook_recipes_CodingAgentInsights.md | https://www.braintrust.dev/docs/cookbook/recipes/CodingAgentInsights.md |
| Q-PD-36 | Manual handoff to a coding agent | or click Copy for agent to copy the pattern as a prompt for a coding agent to work on a fix. | braintrust.dev_docs_cookbook_recipes_CodingAgentInsights.md | https://www.braintrust.dev/docs/cookbook/recipes/CodingAgentInsights.md |
| Q-PD-37 | Reports to Slack or webhook | send its reports to Slack or a webhook. | braintrust.dev_docs_cookbook_recipes_CodingAgentInsights.md | https://www.braintrust.dev/docs/cookbook/recipes/CodingAgentInsights.md |
| Q-PD-38 | Braintrust online scoring | Online scoring evaluates production traces automatically as they're logged, running evaluations asynchronously in the background | braintrust.dev_docs_evaluate_score_online.md | https://braintrust.dev/docs/evaluate/score-online.md |
| Q-PD-39 | Braintrust agents covered | The bt tracing integration covers Claude Code, Codex, Cursor, OpenCode, Pi, Antigravity, and Grok. | braintrust.dev_articles_best_coding_agent_observability_tools | https://www.braintrust.dev/articles/best-coding-agent-observability-tools |
| Q-PD-40 | Braintrust tracing never blocks | Tracing failures do not interrupt the Claude Code session. | braintrust.dev_docs_integrations_developer_tools_claude_code.md | https://www.braintrust.dev/docs/integrations/developer-tools/claude-code.md |
| Q-PD-41 | Braintrust pricing | Starter … $0 / month … Pro … $249 / month | braintrust.dev_pricing | https://www.braintrust.dev/pricing |
| Q-PD-42 | Datadog skipped checks definition | Skipped checks occur when an agent commits without running tests. | datadoghq.com_blog_datadog_agent_console.md | https://www.datadoghq.com/blog/datadog-agent-console.md |
| Q-PD-43 | Skipped-checks rule | Agent Console shows the pattern definition, such as `commit_count > 0`, `push_count > 0`, and `test_fix_cycle_count = 0` for skipped checks. | datadoghq.com_blog_datadog_agent_console.md | https://www.datadoghq.com/blog/datadog-agent-console.md |
| Q-PD-44 | Fix Library blocking hook | Team members can select the recommended `PreToolUse` hook that blocks `git add`, `git commit`, or `git push` when tests fail, then ship it as one pull request across the organization. | datadoghq.com_blog_datadog_agent_console.md | https://www.datadoghq.com/blog/datadog-agent-console.md |
| Q-PD-45 | AI vs non-AI stability metrics | Stability metrics include change failure rate and recovery time, also compared across AI-assisted and non-AI changes. | datadoghq.com_blog_datadog_agent_console.md | https://www.datadoghq.com/blog/datadog-agent-console.md |
| Q-PD-46 | Agent Console in Preview | Agent Console is in Preview and available to all Datadog customers. | docs.datadoghq.com_ai_agents_console.md | https://docs.datadoghq.com/ai_agents_console.md |
| Q-PD-47 | Trajectory markers | Markers are Trajectory's signature feature: YAML-defined measurements for agent behavior. | raw.githubusercontent.com_datadog_labs_trajectory_main_README.md | https://raw.githubusercontent.com/datadog-labs/trajectory/main/README.md |
| Q-PD-48 | Marker definition | A marker is a YAML rule that finds a named behavior in a captured agent session, such as a force-push or a failed test. | raw.githubusercontent.com_datadog_labs_trajectory_main_docs_MARKERS.md | https://raw.githubusercontent.com/datadog-labs/trajectory/main/docs/MARKERS.md |
| Q-PD-49 | Markers evaluated locally | Trajectory evaluates markers on the local machine and stores the results in its SQLite database. | raw.githubusercontent.com_datadog_labs_trajectory_main_docs_MARKERS.md | https://raw.githubusercontent.com/datadog-labs/trajectory/main/docs/MARKERS.md |
| Q-PD-50 | Trajectory security enforces | Security defaults to enforce mode. | raw.githubusercontent.com_datadog_labs_trajectory_main_README.md | https://raw.githubusercontent.com/datadog-labs/trajectory/main/README.md |
| Q-PD-51 | Trajectory license | Apache-2.0. See [LICENSE](LICENSE) | raw.githubusercontent.com_datadog_labs_trajectory_main_README.md | https://raw.githubusercontent.com/datadog-labs/trajectory/main/README.md |
| Q-PD-52 | Datadog LLM Observability price | Pro … Starting At … 160 … per month … 100K LLM spans per month included. | datadoghq.com_pricing_product_llm_observability | https://www.datadoghq.com/pricing/?product=llm-observability |
| Q-PD-53 | Trajectory covers 30+ agents | is an open source tool that captures sessions from more than 30 coding and desktop agents, including Claude Desktop, Cline, Windsurf, Zed, and Goose. | docs.datadoghq.com_ai_agents_console.md | https://docs.datadoghq.com/ai_agents_console.md |
| Q-PD-54 | Trajectory in Preview | Trajectory is in Preview. | docs.datadoghq.com_integrations_trajectory.md | https://docs.datadoghq.com/integrations/trajectory.md |
| Q-PD-55 | Helicone logs Codex via gateway | Use OpenAI Codex CLI and SDK with Helicone AI Gateway to log your coding agent interactions. | docs.helicone.ai_gateway_integrations_codex.md | https://docs.helicone.ai/gateway/integrations/codex.md |
| Q-PD-56 | Helicone maintenance mode | Helicone will continue operating in maintenance mode—security updates, bug fixes, and new models will keep shipping. | mintlify.com_blog_mintlify_acquires_helicone | https://mintlify.com/blog/mintlify-acquires-helicone |
| Q-PD-57 | Cisco completed Galileo | Today, Cisco completed its acquisition of Galileo Technologies, Inc. | cisco.com_site_us_en_about_corporate_development_acquisitions_galileo_index.html | https://www.cisco.com/site/us/en/about/corporate-development/acquisitions/galileo/index.html |
| Q-PD-58 | Galileo now Splunk | Galileo, an AI observability leader, is now Splunk Agent Observability. | galileo.ai_blog_introducing_eval_engineer_bringing_eval_expertise_to_claude_and_codex | https://galileo.ai/blog/introducing-eval-engineer-bringing-eval-expertise-to-claude-and-codex |
| Q-PD-59 | Splunk runtime guardrails | Turn the evaluations you trust into runtime guardrails for PII, PHI, and PCI leakage, tool misuse, and prompt injection, enforced in real time, not flagged after the fact. | galileo.ai_blog_introducing_eval_engineer_bringing_eval_expertise_to_claude_and_codex | https://galileo.ai/blog/introducing-eval-engineer-bringing-eval-expertise-to-claude-and-codex |
| Q-PD-60 | Eval Engineer purpose | Eval Engineer turns generic coding agents like Codex and Claude Code into Galileo-backed eval engineers. | raw.githubusercontent.com_Galileo_Agent_Labs_eval_engineer_main_README.md | https://raw.githubusercontent.com/Galileo-Agent-Labs/eval-engineer/main/README.md |
| Q-PD-61 | Eval Engineer targets AI apps | coding agents are good at changing code, but AI apps should not improve by guesswork. | raw.githubusercontent.com_Galileo_Agent_Labs_eval_engineer_main_README.md | https://raw.githubusercontent.com/Galileo-Agent-Labs/eval-engineer/main/README.md |
| Q-PD-62 | Weave Claude Code plugin | The plugin logs every turn, tool call, and subagent with no code changes required. | docs.wandb.ai_weave_guides_integrations_agents_claude_code_harness.md | https://docs.wandb.ai/weave/guides/integrations/agents/claude-code-harness.md |
| Q-PD-63 | Weave no redaction | PII scrubbing and sensitive-data redaction aren't implemented. | docs.wandb.ai_weave_guides_integrations_agents_claude_code_harness.md | https://docs.wandb.ai/weave/guides/integrations/agents/claude-code-harness.md |
| Q-PD-64 | Agent Lens insights | Agent Lens is the Forge experience built for tracing, monitoring, and analyzing AI agents, with automated insights into agent failures and user intents. | docs.wandb.ai_weave_guides_integrations_agents_claude_code_harness.md | https://docs.wandb.ai/weave/guides/integrations/agents/claude-code-harness.md |
| Q-PD-65 | Agent Lens custom judges | Agent Lens lets teams create custom LLM judges from the failures they discover in production. | coreweave.com_blog_automate_agent_observability_and_improvement_with_coreweave_agent_lens | https://coreweave.com/blog/automate-agent-observability-and-improvement-with-coreweave-agent-lens |
| Q-PD-66 | Agent Lens preview and free judges | It is available in public preview today on CoreWeave’s hosted cloud (dedicated and on-prem coming soon). Insights and online LLM judges are free until the end of 2026. | coreweave.com_blog_automate_agent_observability_and_improvement_with_coreweave_agent_lens | https://coreweave.com/blog/automate-agent-observability-and-improvement-with-coreweave-agent-lens |
| Q-PD-67 | CoreWeave Forge pricing | Free … $0/mo … Pro … Starts at $60/month, billed monthly | wandb.ai_site_pricing_ | https://wandb.ai/site/pricing/ |
| Q-PD-68 | Patronus platform retired | The LLM evaluation platform documented on this site is retired and no longer offered. Percival is retired. | docs.patronus.ai_docs_percival_percival | https://docs.patronus.ai/docs/percival/percival |
| Q-PD-69 | Laminar Signals | Laminar’s Signals analyze agent traces to identify failures and turn them into structured events you can monitor and alert on. | laminar.sh_docs_signals.md | https://laminar.sh/docs/signals.md |
| Q-PD-70 | Signal for contradicted report | Does the agent's final report state a conclusion that its own tool outputs contradict? Record the claim and the evidence against it. | laminar.sh_docs_signals.md | https://laminar.sh/docs/signals.md |
| Q-PD-71 | Coding agent false done example | In the trace above, a coding agent reports its work as done despite two failing tests. | laminar.sh_docs_signals.md | https://laminar.sh/docs/signals.md |
| Q-PD-72 | Signals alerts to Slack or email | to notify you in Slack or by email when a new signal event matches your conditions or a new cluster forms. | laminar.sh_docs_signals.md | https://laminar.sh/docs/signals.md |
| Q-PD-73 | flow-1 benchmark | We compared flow-1 with other frontier models using the same Signals agent on our benchmark of 523 difficult agent traces across coding, legal, customer support, CRM and more. | laminar.sh_blog_flow_1 | https://laminar.sh/blog/flow-1 |
| Q-PD-74 | flow-1 scores | flow-1 .835 .741 .817 .853 | laminar.sh_blog_flow_1 | https://laminar.sh/blog/flow-1 |
| Q-PD-75 | Laminar Claude Code plugin | Trace Claude Code sessions with a one-command plugin install. | laminar.sh_docs_integrations.md | https://laminar.sh/docs/integrations.md |
| Q-PD-76 | Laminar pricing | Free … $0 / month … No Signals … Starter … $30 / month | laminar.sh_pricing | https://laminar.sh/pricing |
| Q-PD-77 | AgentOps scope | AgentOps is the developer favorite platform for testing, debugging, and deploying AI agents and LLM apps. | docs.agentops.ai_v2_introduction.md | https://docs.agentops.ai/v2/introduction.md |
| Q-PD-78 | AgentOps open source | The AgentOps app is open source. | docs.agentops.ai_v2_introduction.md | https://docs.agentops.ai/v2/introduction.md |
| Q-PD-79 | Invariant rule language | Guardrailing rules are simple Python-inspired matching rules, that can be written to identify and prevent malicious agent behavior | raw.githubusercontent.com_invariantlabs_ai_invariant_main_README.md | https://raw.githubusercontent.com/invariantlabs-ai/invariant/main/README.md |
| Q-PD-80 | Invariant intercepts tool calls | Guardrails integrates transparently as MCP or LLM proxy, checking and intercepting tool calls automatically based on your rules. | raw.githubusercontent.com_invariantlabs_ai_invariant_main_README.md | https://raw.githubusercontent.com/invariantlabs-ai/invariant/main/README.md |
| Q-PD-81 | Snyk acquired Invariant | today announced the acquisition of Invariant Labs | snyk.io_news_snyk_acquires_invariant_labs_to_accelerate_agentic_ai_security_innovation_ | https://snyk.io/news/snyk-acquires-invariant-labs-to-accelerate-agentic-ai-security-innovation/ |
| Q-PD-82 | Snyk Agent Guard private preview | Behavior — Agent Guard (Private Preview): Provides real-time enforcement within the development loop, stopping destructive commands and governing exactly how agents operate. | snyk.io_news_snyk_launches_agent_security_solution_ | https://snyk.io/news/snyk-launches-agent-security-solution/ |
| Q-PD-83 | Agent Guard with Cursor hooks | Snyk can discover and prevent dangerous agentic behaviors such as PII, secret leakage, prompt injection , and toxic flows. | snyk.io_blog_evo_agent_guard_cursor_integration_ | https://snyk.io/blog/evo-agent-guard-cursor-integration/ |
| Q-PD-84 | Snyk Agent Scan scope | Agent Scan helps you discover all your installed agent components (harnesses, MCP servers, and skills) and scans them for common threats like prompt injections, sensitive data handling, or malware payloads hidden in natural language. | raw.githubusercontent.com_snyk_agent_scan_main_README.md | https://raw.githubusercontent.com/snyk/agent-scan/main/README.md |
| Q-PD-85 | Guardrails AI scope | Guardrails runs Input/Output Guards in your application that detect, quantify and mitigate the presence of specific types of risks. | raw.githubusercontent.com_guardrails_ai_guardrails_main_README.md | https://raw.githubusercontent.com/guardrails-ai/guardrails/main/README.md |
| Q-PD-86 | Guardrails AI ends hosted inference | Guardrails is discontinuing its hosted remote inferencing. | raw.githubusercontent.com_guardrails_ai_guardrails_main_README.md | https://raw.githubusercontent.com/guardrails-ai/guardrails/main/README.md |
| Q-PD-87 | Lakera now Check Point AI Guardrails | Check Point AI Guardrails screens user and external content going into LLMs and the resulting output, detecting any threats and providing real time protection for your GenAI application and users. | docs.lakera.ai_docs_quickstart | https://docs.lakera.ai/docs/quickstart |
| Q-PD-88 | Opik coding-agent threads | Every prompt, response and tool call, grouped into threads you can score, annotate and share. | comet.com_docs_opik_integrations_coding_agents.md | https://www.comet.com/docs/opik/integrations/coding-agents.md |
| Q-PD-89 | MLflow Claude Code tracing | MLflow Tracing provides automatic tracing for the Claude Code CLI. | mlflow.org_docs_latest_genai_tracing_integrations_listing_claude_code_ | https://mlflow.org/docs/latest/genai/tracing/integrations/listing/claude_code/ |
| Q-PD-90 | Paper flags costly or unfinished sessions | Paper flags sessions that cost far more than usual or did not finish | papercompute.com_ | https://www.papercompute.com/ |
| Q-PD-91 | Paper skill evals | Paper runs real prompts from your recorded sessions twice, once with the skill and once without it, and grades both runs against the same checks. | papercompute.com_ | https://www.papercompute.com/ |

## New primary sources

All are new (none in evidence.md Part 4).

- LangChain, "Your coding agents are a black box. Here's how to crack them open." (Hari Harish, 14 Jul 2026), https://langchain.com/blog/your-coding-agents-are-a-black-box-heres-how-to-crack-them-open
- LangChain docs: Trace Claude Code sessions; Trace OpenAI Codex sessions; Set up LLM-as-a-judge online evaluators (undated); LangSmith pricing page.
- Langfuse, "Tracing coding agents with Langfuse" (as of July 2026); Langfuse coding-agents page; LLM-as-a-Judge docs; pricing (undated).
- Arize, "Coding agent tracing and evaluation: An open source tool to improve AI coding workflows" (May 2026); "I put a ghost in Claude Code. Then I evaluated it." (Jim Bennett, updated 28 Oct 2026); AX Claude Code tracing docs; AX cookbook "observe and optimize coding agent workflows" (undated); Phoenix Claude Code docs; Arize pricing.
- Braintrust: Coding agent insights cookbook (Max Kern, 19 Aug 2026); "6 best coding agent observability tools" (Braintrust Team, 2 Nov 2026; vendor comparison, used only for Braintrust's own agent list); Claude Code integration docs; Score online docs; pricing.
- Datadog: "Monitor agent adoption with Datadog Agent Console" (9 Jun 2026); Agent Console docs; Agent Console setup docs; Trajectory integration docs; datadog-labs/trajectory README, MARKERS.md, WHY-TRAJECTORY.md, REPORTS.md (undated); LLM Observability pricing.
- Helicone Codex gateway docs; Mintlify, "Mintlify acquires Helicone" (3 Mar 2026); Helicone README.
- Cisco, "Cisco completes Galileo acquisition" (22 May 2026); Splunk Agent Observability page (served at the Galileo Eval Engineer blog URL); Galileo-Agent-Labs/eval-engineer README.
- W&B / CoreWeave: Weave Claude Code harness docs; CoreWeave, "Automate Agent Observability and Improvement with CoreWeave Agent Lens" (undated); CoreWeave Forge pricing.
- Patronus AI, Percival docs page (retirement notice, undated).
- Laminar: Signals docs; "flow-1: Frontier trace intelligence at 1/20th of the cost" (undated); integrations index; getting started; pricing.
- AgentOps v2 introduction docs.
- Invariant Labs, invariant README and repository page; Snyk, "Snyk Acquires Invariant Labs…" (24 Jun 2025); Snyk, "Snyk Launches Agent Security Solution…" (23 Mar 2026); Snyk blog, Evo Agent Guard for Cursor (undated); snyk/agent-scan README.
- Guardrails AI README (news item 6 Jul 2026).
- Check Point AI Security (Lakera) quickstart docs.
- Comet Opik "Observability for coding agents" docs; MLflow Claude Code tracing docs; LiteLLM Lens Claude Code docs; Paper Compute home page.

## Unreachable

- Galileo, "Introducing Eval Engineer: Bringing Eval Expertise to Claude and Codex": the URL now serves Splunk's Agent Observability page; the original post's text was not obtained. Said (search snippet, unverified) to describe a skill bundle that reads Galileo evidence from a `.galileo/` folder.
- Helicone, "Helicone Joins Mintlify" (https://www.helicone.ai/blog/joining-mintlify): 404. Covered by Mintlify's own post instead.
- Laminar Signals launch post (https://laminar.sh/blog/2026-01-26-signals-launch): 404. Said to describe example signals such as stuck loops and empty PRs (unverified).
- Coralogix code-agents docs (https://coralogix.com/docs/user-guides/ai/code-agents/index.md): 404. Said to ingest Claude Code and Codex CLI telemetry over OTLP (unverified).

## Not covered

- Other coding-agent telemetry or security products seen only in search results, not researched: LangWatch, Arthur, Coralogix, Amplitude agent analytics, Respan, Elastic Claude Code integration, Endor Labs, Legit Security VibeGuard, Nightfall, DeepKeep AI Lens, Akto, TrueFoundry hooks gateway, Cycode, Scale Insights Generator, Letta's trajectory format.
- Claude Code's built-in "You Should Know" side-agent mod and community supervisor mods (ModSmith) appear only in Arize's post; they are agent self-checks (r8 PA territory) and were not checked against Anthropic's docs.
- Research prototype DikaVer/claim-audit (claim-level audit of reward hacking on ImpossibleBench; saved as github.com_DikaVer_claim_audit) belongs to P2, not cited here.
- Pricing for Splunk Agent Observability, Snyk Agent Guard, Check Point AI Guardrails and Paper Compute not checked or not public; Agent Console price not public.
- Q10 public issue trackers were searched only briefly; no reports of false alarms or ignored checks specific to these products' coding-agent features were found, beyond the vendors' own caveats cited above.
