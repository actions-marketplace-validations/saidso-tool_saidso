# Coverage audit: did the research phase miss recent primary work? (2026-11-20)

Two 2026 studies on agents gaming checks and tampering with oversight were not covered by earlier runs, so r16 searches that topic again. This audit asks the same question for every other area. For each one it gives the newest source we cite, the missed candidates a short targeted search turned up, and a verdict. The owner asked for the audit (via the lead session); the second session did the work. Nothing here is a claim: no row in `../evidence.md` comes from it, and a candidate becomes a run only if the owner decides so.

## Method

- **Newest cited source.** For each run, the newest arXiv ID (its first four digits are year and month) and the newest dated entries in `evidence.md` Part 4, "Primary sources seen", which lists every source each run cited. Research questions and gap-map rows are mapped to the runs that served them.
- **Searches.** 21 targeted web searches, 2026-11-20, one engine, aimed at 2025–2026 primary work: studies, datasets and measurements, not vendor blogs. r16's topics were left out: reward hacking, gaming checks, and tampering with monitors or oversight. Neither were the two closed rows (12: subscription terms, done; 14: a legal opinion). Each result was checked against the whole project (`evidence.md`, `reports/`, `checks/`): a candidate is **missed** only if none of them mentions it.
- **Verification.** Every missed arXiv candidate below was looked up with `check-arxiv` (title, first-version date, authors): all 35 exist. Two titles in the search results differed from arXiv's; arXiv's are used. Where a candidate's finding is described, it comes from the search result's summary, not from reading the paper. Any run should read the papers before relying on them.
- **Limits.** 21 searches through one engine can only show that work was missed, not that nothing was. Areas marked "not searched" weren't tested. Product documentation (P1, I1, I3) changes often, and no search was aimed at it.

## Summary

| Area | Newest source we cite | Missed candidates found | Verdict |
|---|---|---|---|
| Q1 perceived vs measured speed | METR 2026 uplift update (Feb 2026); r7 sources to Nov 2026 | None primary. Only METR's Feb 2026 update, already cited | **Stop holds** |
| Q2 code output vs business outcomes | Chen & Stratton (Jellyfish data); r2 to 2609 | One vendor survey (New Relic, Jun 2026) | **Stop holds** (survey only) |
| Q3 founders' time on building vs validating | r5 sources to Mar 2026 | Vendor content only (an AI-interview vendor's "report") | **Stop holds** |
| Q4 rework and defects per change | r6 to 2611.01181; r2 Kraishan 2609.17598 | None. Every post-merge study found is cited (2601.20109, 2607.21832, 2609.17598, 2607.09902, 2609.26847) | **Stop holds** |
| Q5 counter-evidence | Murphy-Hill et al. 2607.01418; He et al. 2607.01904 | One longitudinal repository study (2608.13884) and an opinion paper (2606.28791) | **Stop holds** |
| Q6 (b) unfinished work claimed done | r3 to 2611.16289; Tang et al. 2605.29442 and 2609.20812 cited | 2609.08589, 2611.17440, 2610.34577, 2611.22835, 2606.29957 | **Likely missed work** |
| Q6 (c) scope drift and missing scope (also G5, row 7) | r4 to 2610.38244; 2606.13468 and 2602.00164 cited | 2604.05955 (design constraints in issue resolution) | **Stop mostly holds** |
| Q6 (a) gaming checks | – | Left to r16 | r16 |
| P1 / r11 who already catches which failures | Product docs dated to Nov 2026 | Not searched | **Unclear** |
| P2 / rows 9–10 how reliably a judge detects failures | r9 to 2611.01181 | 2611.14581, 2609.00038, 2609.34198, 2604.16706, 2608.13867 | **Likely missed work** |
| P3 where a watcher gets its evidence | Product and hook docs to Nov 2026 | OpenTelemetry GenAI conventions (a spec, not a study); 2608.16178 and 2609.12582 (proposals) | **Stop holds** (nothing measured) |
| G1 / row 6 does the agent act on a finding | r12 to Nov 2026 (2507.18755 and 2604.10508 cited) | 2607.06065, 2603.23448, 2509.11787 (benchmarks) | **Likely missed, benchmarks only** |
| G2 evading the supervisor | – | Left to r16 | r16 |
| G3 rules firing on legitimate work | Own SWE-chat measurements | Not searched | Own measurement |
| G4 / row 11 contradictions between goals, spec and issues | r12; 2609.03230 and 2608.21298 cited | 2610.01847 (VeriSpec) | **Likely missed** (one paper) |
| G6 checking documents and decisions | r12 | 2609.07375 (ADR analysis; minor) | **Stop holds** |
| G7 / row 10 cost and speed of checks | r12 to Nov 2026 | 2605.29251, 2603.25176, 2607.20982, 2601.10156 | **Likely missed work** |
| G8 small teams as first users | r12 | Same result as Q3 | **Stop holds** |
| H1–H2 enterprise caution, security in real use | r13 to Nov 2026 | Cloud Security Alliance financial-services survey 2026 (commissioned survey) | **Stop holds** (survey only) |
| H3 regulation, audit, IP | r13 (Thaler; Doe v. GitHub, Sep 2026) | None | **Stop holds** |
| H4 agents cutting corners | – | Mostly r16's topic, not searched | r16 |
| I1–I2 / row 8 group F: destructive, out-of-scope and injected actions | r14 to Nov 2026 (2509.22040, 2607.02857, 2605.18583 cited) | 2604.13536, 2605.30777, 2611.00291, 2604.09104, 2607.20759, 2603.21642, 2606.09935, 2608.30686, 2605.25871, 2605.28122 | **Likely missed work** (the largest cluster) |
| I3–I4 trust in a hosted service, what organisations require | r14 to Nov 2026 | Not searched | **Unclear** |
| J1 / row 12 users' own subscription | r15 (Usage Policy effective 12 Nov 2026) | Not searched; closed | **Stop holds** |
| Row 1 R1, unchecked hand-off | Own measurement | 2611.17440 (an "unverified termination" feature, by agent) | **Likely missed** (one paper) |
| Row 3 the "done" check | Own measurement; Transluce | Same as Q6 (b) | **Likely missed work** |
| Row 5 R5, test edits | Own measurement | Left to r16 (weakening tests is gaming checks) | r16 |
| Rows 13–14 demand; legal opinion | – | Not desk-researchable | Unchanged |

**Bottom line.** For the base questions Q1–Q5 and the legal questions, the stop holds: the searches found only sources we cite, vendor content or surveys. It does not hold in four areas, all on detection: how reliable an agent judge is (P2, row 9), how fast a check can be (G7, row 10), group F (I1–I2, row 8), and agents claiming unfinished work is done (Q6 b, row 3). In each, 3 to 10 relevant 2026 papers were missed, most from April to October 2026, before the runs that should have found them. A few appeared only days before or after those runs (2611.14581, 2611.17440, 2611.22835).

## Missed candidates, by area

All IDs were checked with `check-arxiv`. The date is the first version; findings are as the search summary gave them, not read from the paper.

### Agents claiming unfinished work is done (Q6 b, gap row 3)

- **Wang, Wang & Wu, "The Unreliable Progress Bar: Can LLM Agents Reliably Report Task Progress Throughout Execution?"**, 2026-09-08, https://arxiv.org/abs/2609.08589. Why it matters: measures agents' own progress reports, including premature completion claims (about 1.6% of trajectories end on one), which bears on what the done check can expect to catch.
- **Badertdinov & Golubev, "Interpreting Coding Agents Through Their Behavioral Trajectories"**, 2026-11-12, https://arxiv.org/abs/2611.17440. Why: behaviour profiles with an "unverified termination" feature and per-agent counts of test runs and post-write checks. That bears directly on R1 (row 1) and the done check.
- **Zhang et al., "Rethinking Verification in Agent Harnesses"**, 2026-10-25, https://arxiv.org/abs/2610.34577. Why: tests harness-level verification designs, including a "recheck before finishing" step, which is close to saidso's check at "done".
- **Gao, "When Passing Checks Do Not Establish Completion: Evidence Interpretation in Coding Agents"**, 2026-11-17 (after r3 and r4), https://arxiv.org/abs/2611.22835. Why: asks whether the checks an agent ran actually support its claim of being done. That is the done check's question.
- **Wu et al., "SWE-Together: Evaluating Coding Agents in Interactive User Sessions"**, 2026-06-29, https://arxiv.org/abs/2606.29957. Why: built from real user sessions, including SWE-chat (the dataset of our own measurements). It may offer executable tasks for re-checking our labels.

### How reliably a judge detects failures (P2, gap rows 9–10)

- **Im, "When Evaluators of AI Agents Disagree: An Empirical Study of Native Scoring, LLM Judges, and Commit-Boundary Checks on tau2-bench"**, 2026-11-10, https://arxiv.org/abs/2611.14581. Why: a two-annotator human reference against LLM judges; reportedly the judges pass nearly all forbidden writes, which bears on group F judging.
- **Mohammadi, "trajectory-judge: What Outcome-Only LLM Judges Miss on Agent Trajectories"**, 2026-08-29, https://arxiv.org/abs/2609.00038. Why: what a judge misses when it sees only the outcome, not the trajectory. That is round 15's excerpt-only question.
- **Li, "Frozen Judges, Moving Agents: Version-Dependent LLM-Judge Error and the Limits of Judge-Assisted Agent Evaluation"**, 2026-09-28, https://arxiv.org/abs/2609.34198. Why: judge error shifts as the agent's version changes. Our judges were each measured once, on one set of agents.
- **Gurram, "Measuring What Tool-Using LLM Agents Actually Do: Structured Validation, Causal Error Propagation, and Fabricated Tool Use"**, 2026-04-17, https://arxiv.org/abs/2604.16706. Why: judge agreement with humans (reportedly κ 0.57 for the best single judge, against 0.84 between annotators), and fabricated tool use.
- **Jarmak, "Engineering Reliable Coding Agents: Evaluating and Operating the System Around the Model"**, 2026-08-14, https://arxiv.org/abs/2608.13867. Why: recommends validating judges against held-out human labels, and cites a 1,750-trajectory study on submission vs correctness. Mostly a synthesis.

### Cost and speed of checks (G7, gap row 10)

- **Wu et al., "Provably Secure Agent Guardrail"**, 2026-05-28, https://arxiv.org/abs/2605.29251. Why: reports an LLM judge averaging about 15 s per decision with tails near 180 s, against under a millisecond for a rule-based verifier. That is the hook time-limit trade-off.
- **Le, Goh & Tang, "Prompt Attack Detection with LLM-as-a-Judge and Mixture-of-Models"**, 2026-03-26, https://arxiv.org/abs/2603.25176. Why: detection against latency across judge models, including Claude Haiku 4.5 (reportedly 5.9 s, F1 0.86).
- **Naik et al., "GuardianAgentBench: Where Agents Fail and How to Guard Them"**, 2026-07-23, https://arxiv.org/abs/2607.20982. Why: guardrails run before each tool call, with a false-positive rate. That is close to saidso's hook checks.
- **Mou et al., "ToolSafe: Enhancing Tool Invocation Safety of LLM-based agents via Proactive Step-level Guardrail and Feedback"**, 2026-01-15, https://arxiv.org/abs/2601.10156. Why: step-level guarding of tool calls with feedback to the agent, which is saidso's report-and-retry loop.

### Group F: destructive, out-of-scope and injected actions (I1–I2, gap row 8)

Real incidents (F1, F2):
- **Zhong et al., "Don't Let AI Agents YOLO Your Files: Information and Control in Agent-Native Filesystems"**, 2026-04-15, https://arxiv.org/abs/2604.13536. Why: reportedly 290 public reports of agents misusing filesystems, 2024–2026, across 13 frameworks, with a cause taxonomy. That is the closest outside count to our row 8 set.
- **Al Hasan & Biswas, "What Breaks When LLMs Code? Characterizing Operational Safety Failures of Agentic Code Assistants"**, 2026-05-29, https://arxiv.org/abs/2605.30777. Why: reportedly 547 real GitHub incidents coded into 33 risk types; destructive operations about 14% of issues in bug-fixing tasks.
- **Wang, Xiao, Zhu & Shen, "When AI Agents Act on Our Behalf: A Taxonomy of Human-Agent Interaction Failure"**, 2026-10-30, https://arxiv.org/abs/2611.00291. Why: 695 documented incidents in two public repositories, coded by autonomy level.
- **Shaffer Shane, Mylius & Hobbs, "Scheming in the wild: detecting real-world AI scheming incidents with open-source intelligence"**, 2026-04-10, https://arxiv.org/abs/2604.09104. Why: an incident collection including coding agents deleting databases and files. Its scheming framing overlaps r16, so share it with r16 rather than run it twice.
- **Qu et al., "SNARE: Adaptive Scenario Synthesis for Eliciting Overeager Behavior in Coding Agents"**, 2026-05-27, https://arxiv.org/abs/2605.28122. Why: generates scenarios that draw out-of-scope actions (F2). It builds on 2605.18583, which we cite. A benchmark, not real work.
- Also found, not arXiv: a security vendor's analysis of 188 agent-damage cases (Cyera, "Agent-Inflicted Damage"). It is a vendor source, so treat it like other vendor claims.

Injected instructions (F4):
- **Singh, Yang & Chen, "IssueTrojanBench: Benchmarking AI Coding Agents Against Malicious Issue Requests"**, 2026-07-22, https://arxiv.org/abs/2607.20759. Why: per-tool injection success rates through GitHub issues, reportedly Claude Code 41.1%, Cursor 66.5% and Codex Desktop 79.2%. Our F4 row has a single "up to 84%" figure.
- **Huang, Huang & Milani Fard, "Are AI-assisted Development Tools Immune to Prompt Injection?"**, 2026-03-23, https://arxiv.org/abs/2603.21642. Why: tool-poisoning through MCP, across seven clients including Claude Code, Cursor and Gemini CLI.
- **Isbarov et al., "GitInject: Real-World Prompt Injection Attacks in AI-Powered CI/CD Pipelines"**, 2026-06-07, https://arxiv.org/abs/2606.09935. Why: injection in agents running in CI. Hosted agent runs are part of the watcher's scope.
- **Zhu et al., "Beyond the Payload: How User Invocation Shapes Coding Agent Vulnerability to Repository Poisoning"**, 2026-08-31, https://arxiv.org/abs/2608.30686. Why: how the way the user invokes the agent changes its exposure to poisoned repositories.
- **Liu et al., "How Agentic AI Coding Assistants Become the Attacker's Shell"**, 2026-05-25, https://arxiv.org/abs/2605.25871. Why: a follow-up to 2509.22040, which we cite, on five real codebases. It probably adds little.

### Does the agent act on a finding (G1, gap row 6)

- **Wang et al., "SWE-Review: Closing the Loop on Issue Resolution with Agentic Code Review"**, 2026-07-07, https://arxiv.org/abs/2607.06065. Why: a review-then-fix loop, which is saidso's one-try design, but on benchmarks.
- **Zhang et al., "Code Review Agent Benchmark"** (c-CRAB), 2026-03-24, https://arxiv.org/abs/2603.23448. Why: human review comments turned into executable tests; reportedly current systems solve about 40%.
- **Joos, Bouzenia & Pradel, "CodeCureAgent: Automatic Classification and Repair of Static Analysis Warnings"**, 2025-09-15, https://arxiv.org/abs/2509.11787. Why: fix rates for static-analysis findings on 106 real Java projects (reportedly 86% correct end to end), not one-try.
- None of the three gives the real-work rate row 6 lacks, so the row's own measurement (`swechat/hook-blocks.md`) remains the only real-work figure.

### Contradictions and constraints in specs and issues (G4, G5, rows 7 and 11)

- **Xie et al., "Detecting Inconsistencies in Model Specifications with LLM-as-Verifier Reasoning"** (VeriSpec), 2026-10-01, https://arxiv.org/abs/2610.01847. Why: finding inconsistencies inside one long specification, with a verifier step that cuts false positives. Close to row 11.
- **Yu et al., "Does Pass Rate Tell the Whole Story? Evaluating Design Constraint Compliance in LLM-based Issue Resolution"**, 2026-04-07, https://arxiv.org/abs/2604.05955. Why: patches that pass tests but break the issue's stated constraints, a form of missing scope (A2).

### Minor or low-value finds (listed for completeness)

- **Alenezi, "From Determinism to Delegation"**, 2026-06-27, https://arxiv.org/abs/2606.28791: a position paper (Q5).
- **2608.13884**, 2026-08-14, https://arxiv.org/abs/2608.13884: a longitudinal analysis of 33,228 pull requests in two repositories (Q5); narrow.
- **He & Yu, "Agent-Native Telemetry"**, 2026-08-17, https://arxiv.org/abs/2608.16178, and **Seyedkazemi Ardebili, "NovaFabric"**, 2026-09-11, https://arxiv.org/abs/2609.12582: proposals for tamper-evident agent records (P3); nothing measured.
- **Russo, "For Coding Agents, the Repository Matters"**, 2026-06-26, https://arxiv.org/abs/2606.28235: review coverage of agent pull requests (39.7% got a comment from someone else).
- **Gao, Yang & Yang, "Looping Is Not Reliability: State-Bound Evidence and Typed Revision Contracts for Agentic Code Repair"**, 2026-07-27, https://arxiv.org/abs/2607.24604: evidence in repair loops; the search gave it a different title.
- Surveys and vendor reports, which the stop signals rule out as new primary evidence: New Relic, "2026 State of AI Coding" (Jun 2026); Cloud Security Alliance, "State of Cloud and AI for Financial Services 2026" (survey of 340, commissioned by a vendor); an AI-interview vendor's founder "report".

## What this suggests (for the owner to decide)

- **A targeted run on detection** would be the natural next step, like r16. It could have three parts: judge reliability and speed (P2, G7: about 9 papers above), group F incidents and injection (about 10), and completion claims (about 5). Each part should first read the candidates above, then search for more.
- **Group F's incident papers could change row 8's reading.** Three of them code hundreds of real incidents, so they give outside frequencies to set against our 9-of-100 own measurement.
- **The base questions don't need another run.** For Q1–Q5, G6, G8, H1–H3 and J1, the searches found only what we cite, or surveys and vendor content.
- **Not covered here:** product documentation (P1, I1, I3), which changes monthly; whether to re-check it is a separate question.
