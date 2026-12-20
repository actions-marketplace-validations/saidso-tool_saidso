# Design review of saidso's decisions (independent critic, 2026-11-16)

Covers `concept-notes.md` ("Answers so far" and rounds 1–5; later rounds win), checked against `failure-catalogue.md`, `checks/p/check.md`, `reports/r08/report.md`–`r10.md` and `evidence.md` §7. A critique only: the owner decides.

## 1. Decisions one by one

### 1.1 Scope: every failure type (A–D as findings, C through existing scanners, E as a later report)

- **For:** real failures come several types at once, so covering one type leaves the rest. No product covers A3, A4 or B from the agent's record (p-check). Handing C to scanners and E to a report follow the evidence (E1/E3 "not measurable", catalogue).
- **Against:** the types differ a lot in how well they can be detected. A4, B1 and B5 have no detector studies. D1 is "not reliably measurable", because silent approval looks like no review and review in chat is invisible. Real-work rates for A1 and B3 are low (catalogue A1: 1.1% and 3.3% of rejection reasons; B3: 0–2% per task), so most of their findings on ordinary work may be false alarms. Wrapping C scanners is still integration and triage work that competitors already sell (Q-PB-16, Q-PB-46).
- **Conflicts:** with 7/8: each type in scope has to be proven (1.7).
- **Verdict: reconsider.** Keep the catalogue as the long-term map, but scope the first version to the types that have a usable signal.
- **Alternatives:** for v1, take B1, B2, B3 and B4 from the agent's record (much of it can be checked by rules: did tests run after the last edit, were test files edited, does a claim match a logged exit code) plus A2 at "done" against acceptance criteria. Leave C out (teams already run scanners). Treat D1 as a merge-time rule ("a human approval exists"), not a detection.

### 1.2 What the tool checks against (2, 2a): locked goals file + spec snapshot + issue checklists + process checklist

- **For:** this answers two root causes: the brief demoted below a plan that nobody traces back to it, and no outcome metric to measure drift against. Checking the spec against the goals is the only design aimed at A3, which only Spec Kit partly covers (p-check). Acceptance-criteria checklists are what existing PR checkers use (Q-PB-1).
- **Against:** four references can contradict each other, and the design doesn't say which one wins. The goals file is a new chore for the human, and its quality caps the tool: in benchmarks, missing content in requirements hurts (evidence §7, after r4), and nothing can find a goal that was never written down. A3 tracing precision ranges from 12% to 80% depending on prompt wording (catalogue A3), and A4 has no detector at all.
- **Conflicts:** locking the goals file and gating spec changes behind approval both rely on the protections in 1.8, which are weak wherever the agent can write to the repo (cloud agents, 1.9).
- **Verdict: clarify.** Set a precedence order (goals > approved spec > issue criteria > process). Say where the locked files live: in the repo or in the service.
- **Alternatives:** make the goals file a short, structured list (deliverables, criteria, questions to answer), so A2 and "partial list compliance" can be checked item by item; draft it from the brief for the human to confirm; keep the spec-to-goals check advisory until measured.

### 1.3 When each type is checked (13a)

- **For:** the split follows the catalogue's own "where it could be caught" column. Checking at "done" uses the agent's full record, and a judge that sees the record agrees with humans 92% of the time against 60–71% without it (Q-DA-29).
- **Against:** over-building needs a judge, and a judge in a mid-task hook has to finish within hook timeouts: Copilot 30 s and always fail-open (Q-HA-72, Q-HA-73), Cursor fail-open (Q-HA-30), Cline 3 s (Q-HB-31). Mid-task code is incomplete, which raises false alarms, and a model call per tool call pulls against 19's "use as little as possible".
- **Verdict: keep with a caveat.** Only cheap checks should run while coding (test-file edits, skipped test runs). Move the over-building judgment to "done", or run it in the background without blocking.

### 1.4 What humans see and how findings live (1, 4, 13, 15; round 4 "every finding from the start")

- **For:** the origin story is that nobody raised a warning. A record the agent can't edit fixes the "pop-up the agent skips" problem (Skeleton), and closing only after a re-check is sound.
- **Against:** every finding becomes an issue at once (13). Developers rejected 56.3% of CodeRabbit's comments in the field (Q-PB-110), and AI review comments lead to code changes only 0.9–19.2% of the time (catalogue D2). Google's bar is under 10% effective false positives at review time (Q-DA-81). The nearest A1 detector would flag about one clean commit in three (r9, CommitEval calculation). Issue noise gets the tool ignored: the D2 failure it is meant to catch.
- **Conflicts:** with 7 ("decide after testing"): the delivery channel is fixed before the false-alarm rate is known. The round-2 fallback (grouping, ranking) still assumes everything is visible.
- **Verdict: reconsider (the channel, not the visibility).**
- **Alternatives:** keep every finding in the tool's own record and in the PR check summary; open an issue only when a finding survives the agent's one attempt or the PR merges with it open. Or one rolling issue per PR instead of one per finding.

### 1.5 The agent fixes what it caused, one try, including human-approved drift (3, 3a, 5)

- **For:** one try fits the view that the risk is ignoring, not failing; the re-check guards against B2.
- **Against:** 3a contradicts the owner's own reasoning for "tell the team": "the agent alone can't undo a direction a human set" (concept-notes). An agent told to "fix" a human-approved choice is overriding a human. Also, a false alarm about missing scope or over-building tells the agent to build or delete things nobody asked for, so saidso can cause A1 itself. And feedback through hooks tells the agent what the check looks for, so the check can become the target (the owner's Goodhart point; 19b's hidden checks only partly help).
- **Verdict: reconsider 3a; clarify 5.**
- **Alternatives:** for human-approved drift, the human chooses: update the goals or revert, and the agent acts only after that choice. For 5, say what happens after the failed try: does the block stay until a human dismisses the finding?

### 1.6 Block first (6, 14, 16)

- **For:** advice alone gets ignored (D2), and most major agents can block synchronously (p-check). 14 and 16 are pragmatic: protected branches on private repos need a paid plan (Q-HB-108).
- **Against:** Tricorder's standard for checks that block work is an effective false-positive rate of "essentially zero" (Q-DA-82). No A or B detector has a measured false-positive rate on real work (r9). And hooks are "a useful guardrail, not a complete enforcement boundary" (Q-HA-47).
- **Conflicts:** with 7 (blocking is decided before accuracy is known) and with 1.4 (block plus issue doubles the cost of every false alarm).
- **Verdict: reconsider (blocking as the default).**
- **Alternatives:** tie blocking to measured precision for each check: rule-based checks (a test file was edited, no test run after the last edit, a claim that contradicts the log) may block; judge-based checks report until a benchmark shows high precision. Let teams switch blocking on per type.

### 1.7 Accuracy and proof (7, 8): planted failures plus human-checked clean sessions

- **For:** right in principle; clean sessions measure false alarms, and it matches "trust has to be earned".
- **Against:** the cost. ±5 points of precision needs about 139–385 flagged cases per failure type, and recall at 5% prevalence needs about 4,920 labelled random items (r9, sample size). Across ~15 types, several agents and up to three judge setups, that is beyond a small team. Planted items fail too: 6 of 700 planted CommitEval cases weren't actually inconsistent, and 73.8% of one study's planted "non-implemented" requirements were in fact implemented (Q-DA-42). Benchmark recall falls on real repositories (86–89% to 42–50%, Q-DB-1).
- **Verdict: keep with a caveat.** Prove a few types to a stated standard rather than all types loosely.
- **Alternatives:** publish accuracy per type and mark unproven types "experimental". Use the two cases as a private held-out check that never ships, if the exclusion rule allows it; that is the owner's call.

### 1.8 Tamper resistance: install, protected settings, findings out of the agent's reach, telling closes apart (install row, 11, 11a, 12)

- **For:** otherwise the agent can switch the tool off. Hooks-else-re-check is a reasonable fallback, and several agents support admin-locked hooks (Q-HA-22, Q-HA-64, Q-HB-83).
- **Against:** locally the agent usually runs as the developer's OS user, and managed settings are an admin feature. One GitHub login often covers human and agent, so without hooks closes can't be told apart. "Keep the old settings in force" needs an off-machine copy, so it needs the service.
- **Verdict: clarify.** Write down the threat model: protection against an agent that ignores findings (realistic) or against one that actively evades them (much harder).
- **Alternatives:** keep settings and the locked goals in the hosted record and treat local copies as caches; recommend a separate bot or GitHub App identity for agents; use managed hooks where a team has them.

### 1.9 Agent-agnostic, including cloud agents (row "AI agents", 10, 10a, 10b)

- **For:** Claude Code's hook format is also read by Copilot's harness, Devin and Factory (p-check), so one integration covers four agents. 10b's "say what couldn't be checked" is excellent: it stops silence from being read as a pass.
- **Against:** cloud hooks are committed to the repo (Q-HA-21, Q-HA-35), and the agent can edit the repo, which conflicts with 1.8. Copilot cloud needs an admin firewall rule and discards hook files (Q-HA-81, Q-HA-82). The field churns: Jules went read-only and Roo Code shut down during the research (p-check).
- **Verdict: keep agent-agnostic as a goal; reconsider cloud agents for v1.**
- **Alternatives:** v1 covers the Claude Code hook family plus a PR-time fallback for everything else, marked as 10b says.

### 1.10 GitHub default, GitLab if set up (15, 15a)

GitHub first is right. GitLab doubles the integration and test surface, its external status checks need the Ultimate tier (Q-HB-113), and the evidence says nothing about demand. **Verdict: reconsider (defer GitLab)** until a user asks.

### 1.11 Business model, judge and hidden checks (19, 19a, 19b; round 4 open core; subscriptions allowed)

- **For:** a separate judge addresses B5 and hides the checks; own tokens lower the barrier; usage pricing matches the market (Q-PB-37, Q-PB-65).
- **Against:**
  - (a) A judge running on the user's own subscription is often the same model family as the coding agent. Self-preference bias gets stronger when the evaluator was wrong as the generator (Q-DB-85), which is B5 again, inside the tool. A judge from a different model family avoids this.
  - (b) Checks hidden from the agent clash with an open-source watcher and with self-hosting, because a self-hosted service's checks are readable by anyone with access to it.
  - (c) Round 1's "no extra charge" is superseded by paid hosting, but the positioning still says it.
  - (d) Three judge setups (hosted, own model, self-hosted) each need their own accuracy proof (1.7).
  - (e) Permission to use subscriptions rests on the owner's account; r10 didn't read any terms (r10 lines 327, 793).
- **Verdict: reconsider.**
- **Alternatives:** require (or warn on) a judge from a different model family than the agent; host the judge only at first; open-source the watcher and rule checks; self-hosting on demand; get the subscription permission in writing.

### 1.12 Order of work (17): B, then A3/A4, then A1/A2, then D

- **For:** B is the clearest gap, the agent's record beats its words (false "done" AUROC 0.83–0.95 vs 0.54–0.65, Q-DB-34, Q-DB-35), and much of B is rule-checkable.
- **Against:** A3 and A4 come second, though nothing in the research detects them (A4: no product, no study). A2 is the owner's original pain, a missed deliverable, and has the best accuracy evidence of the A group (60–97%; 92% with the record).
- **Verdict: keep B first; reconsider A3/A4 before A2.** A2 second gives an early, provable result tied to the origin story; A3/A4 become research.

### 1.13 Scan mode last (18) and E as a later report

Naive scan heuristics are likely to fail: matching a fix to an earlier change by the same files within a few days also matches most ordinary changes. **Verdict: keep both**; consider dropping scan mode if the watcher is enough, since it needs its own proof set.

## 2. Cross-cutting concerns

**Buildable and provable by a small team?** Not as specified. The list covers about 15 failure types that produce findings, 10+ agents, local and cloud, GitHub and GitLab, hosted plus self-hosted plus a judge on the user's model, a locked goals file with a spec-approval workflow, settings-tamper detection, an issue lifecycle, scanner integration and scan mode. The proof burden grows with types × agents × judge setups, and labelling is the bottleneck.

**Is the scope itself over-building?** Yes, by the tool's own definition. Concept-notes lists "Nothing cuts" as a failure type: building is nearly free, so the set keeps growing. The design rounds only added scope (cloud in round 5, GitLab in round 2, self-hosting in round 4); none removed any. The one cut was E. A large proof effort can still measure the wrong thing; here it risks being spread too thin to measure anything.

**Untested assumptions (none measured in the research):**
1. A/B judgments can get false alarms low enough to block and open issues on real work (no real-work figure exists, r9).
2. Small teams will write and maintain a goals file (evidence silent).
3. Agents fix hook-reported findings rather than gaming or ignoring them (not studied).
4. The user's own model is accurate enough as judge (self-preference argues against).
5. Cloud admins will allowlist the service (10a).
6. Consumer subscriptions may be used (owner's account only).
7. Teams will pay for hosting when PR-time A2 checks are already sold.

**Riskiest:** assumption 1. The design stacks three choices that multiply the cost of each false alarm: blocking by default, an issue for every finding, and the agent obliged to "fix" it. The nearest A1 proxy flags about a third of clean commits.

**What would make it fail:** teams switch it off after a week of noisy blocks and issues, before the benchmark exists to calibrate it; or the benchmark never finishes because it covers every type, agent and judge.

## 3. Decisions most worth revisiting (ranked)

1. **Block by default (6)**: blocking needs a false-alarm rate near zero (Q-DA-82), and none has been measured; block only on rule-based checks until benchmarked.
2. **Overall scope (all types, cloud, GitLab, self-host, scan; 1, 10, 15a, 18)**: it repeats "nothing cuts"; cut to a provable v1 slice (B1–B4 + A2, Claude Code hook family, GitHub).
3. **A GitHub issue for every finding (13, round 4)**: noise sinks the tool; keep everything in the record, and open issues only for findings that persist.
4. **Judge model and the open-core/hidden-checks mix (19a, 19b, round 4)**: a same-family judge repeats B5, and self-hosting contradicts hidden checks.
5. **The agent fixes human-approved drift (3a)**: contradicts the owner's own reasoning, and lets the agent override a human decision.
6. **Proof plan (8)**: the sample sizes per type are beyond a small team; prove a few types well and label the rest experimental.
7. **A3/A4 before A2 in the order (17)**: A3 and A4 have no detector anywhere, while A2 is the origin pain and the most measurable.
8. **Over-building checked while coding (13a)**: hook timeouts fail open, and mid-task code makes the false-alarm risk worse; move it to "done".
