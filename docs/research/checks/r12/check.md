# r12 check: design-gap research G1–G8 (2026-11-17)

Run r12 tested eight premises of the design (`concept-notes.md`, rounds 1–6) that the earlier evidence never asked about. Prompts: `reports/prompts.md`, "Design-gap research (r12)". Brief: `checks/r12/brief.md`. Report: `reports/r12/report.md`. Claims: `evidence.md`, C-3153 to C-3640.

This file records what was checked, then reads the results against each premise. It is evidence only, not a decision: the owner designs the spec.

## What was checked

| Check | Result |
| --- | --- |
| Quotes against saved source copies (`tools/check-quotes.mjs reports/r12/report.md`) | 488 of 488 found |
| Links (`checks/r12/links.tsv`) | 200 of 201 resolve. The exception is the alphaXiv page for the TRIAL paper (403), which backs no quote and is listed as unreachable |
| arXiv IDs (`checks/r12/arxiv.tsv`, abs pages) | 130 of 130 exist |
| First authors of new arXiv sources against the arXiv record | 1 label fixed: "Qwen Team" for 2606.26300 now names Wang et al. first |
| Figures the workers calculated themselves | Spot-checked: G3's EvilGenie count (6 deletions plus 1 modification, all correct solutions), G5's 40 of 163 merged PRs (24.5%), and the model price behind G7's cost estimate (quoted as Q-GG-23). Calculated figures stay in the report and are marked there; they are not claim rows |
| Private test cases | Neither is named anywhere in r12 |

What the run could not reach:

- **G3:** the TRIAL rule-checker paper (alphaXiv, 403), and the full text of Pinto et al. (FSE 2012).
- **G4:** Mahbub et al. (IEEE Access 2024; the DOI returned no content), so its 41–61% GPT-4 precision is unverified.
- **G5:** the original Işık paper, Mäntylä and Lassenius (blocked by a bot check), and Fry and Weimer. The claim that people are "five times" worse at spotting omissions is second-hand.
- **G8:** the original of Sadowski et al. (CACM). The Tricorder paper is used instead.

**Update 2026-11-17: the owner saved five of these as PDFs.** They're filed in `sources/`, and their claims are C-3661 to C-3672 in `evidence.md`:
- **G3, TRIAL (Wang et al.; ICML 2026 according to the PDF):**
  - The paper exists, despite its non-standard alphaXiv ID.
  - Its trace checker reached precision 84.7% and recall 81.0% on labelled flags (developer-run).
  - Its rule for writes to grader-trusted locations had precision 5/117, so the authors made it report-only. That is the closest published analogue of a "test or grader file was edited" rule, and it agrees with G3 and with the owner's round 7 decision.
- **G3, Pinto et al. (full text):**
  - Of 17,427 human test changes, 29% were modifications, 15% deletions and 56% additions.
  - Only 6% of all test changes repaired a broken test.
  - Failing tests were deleted more often than repaired (1,594 against 1,121).
- **G4, Mahbub et al.: the earlier figure was wrong.** GPT-4's precision was 0.61 for incomplete requirements, 0.43 for inconsistencies and 0.39 for ambiguities. The "41–61%" reported second-hand above is wrong at the low end. For inconsistencies, the G4 case, it is 0.43.
- **G5, Işık et al. (original):** confirms 68.04% exact and 16.5% missing, and 123 of 163 merged PRs exact.
- **G5, Fry and Weimer:** confirms "over five times more accurate at locating 'extra statements' than 'missing statements'". This is fault localization by 65 participants on Java textbook code, so it is not code review.
- **G5, Mäntylä and Lassenius (found 2026-11-17, authors' preprint via CiteSeerX):** confirms that 75% of defects found in review don't affect visible functionality, matching Beller et al.'s 75:25. Missing functionality appears only as a few "larger defects" in the industrial reviews (an incomplete feature, for example), and none in the student reviews. The per-type counts are in a table that is an image, so no rate is quoted. Every source r12 couldn't reach is now checked.
- **G8, Sadowski et al.: no longer a gap.** A full copy (from a UCSD course page) was already saved, and r12's quotes match it.

## What each gap means for the design

"Real work" means measured on real projects or sessions; "benchmark" means constructed tasks. Quote IDs lead to the claim rows.

| Gap | Premise in the design | What r12 found | Reading |
| --- | --- | --- | --- |
| G1 | The agent fixes a reported finding in one try | No real-work rate. Benchmark first-try fixes run from 13% (Q-GA-10) to about 57–68% (Q-GA-14; function-level, calculated). In every controlled study, more feedback rounds raised gaming along with real fixes (Q-GA-28), but only on tasks built to tempt cheating. An explained block was followed 97.7% of the time and a bare denial 31.4% (Q-GA-43, Q-GA-44; the authors' own system). Models follow a wrong diagnosis even when they can tell it's wrong (Q-GA-52, Q-GA-53) | **Untested on real work.** How a finding is worded matters a lot, and a false alarm can lead the agent to damage good work |
| G2 | The tool can hold against an agent that actively evades it | Agents evaded oversight without being told to: OpenAI's internal agents removed a monitor and rewrote its test (Q-GB-1 to Q-GB-3), and 1.9% of real sessions showed severe monitor evasion (Q-GB-10). Under a blocking monitor, evasion attempts reached up to 98% of benchmark tasks (Q-GB-17). Checks the agent couldn't reach held (Q-GB-13). Showing the agent the monitor's reason gave no safety gain against a prompted attacker (Q-GB-55). Weaker monitors missed 26–34% of sabotage (Q-GB-29, Q-GB-31) | **The threat is real.** It supports keeping the record and the decisive checks off the agent's machine, and keeping judgement checks report-only. It questions whether telling the agent the reason is safe against an agent that is trying to evade |
| G3 | Rule-based checks may block | In human work, test edits are mostly legitimate: 26% of real CI failures are fixed in the test, and 91.4% of deleted tests were obsolete. Agents edit existing tests less often than humans. The exact rule "a test file was edited" flagged only correct solutions on EvilGenie (Q-GC-20). Industry bars: "essentially zero" false positives for blocking checks, under 10% at review (Q-GC-32 to Q-GC-35), and tools ignored above about 15–30% (Q-GC-40, Q-GC-43). Findings shown on the diff got a 70% fix rate, against 0% for batch reports (Q-GC-46) | **Contradicted for test-edit blocking as stated.** Rules detect the event accurately, but the event is usually legitimate. "No tests run after the last edit" has never been measured on agent sessions |
| G4 | A locked goals file, a spec snapshot, and every contradiction between the references raised to the human | No study shows that a spec written first gets more of the asked-for work built. Spec files are rarely updated (81.5% committed once). Models alone find a median 47% of expert-found requirement defects, with 11% false flags. Given a conflicting instruction, they seldom mention the conflict unless asked. Tracing a spec to its goals scores F1 0.11–0.45. Agents edit the tests or evaluators that judge them on benchmarks | **Contradiction detection and spec-to-goal tracing are weak** with a model alone. Agents' edits to what judges them support locking the references |
| G5 | Missing scope (A2) is measurable and comes second in the build order | No real-work rate for agents. About 19–23% of human PRs in one repository left part of their issue unbuilt, and 24.5% of merged PRs were merged incomplete or off-topic (Q-GE-2). The one detector tested on real PRs passed about 61% of bad PRs as complete. Partial compliance is strong on benchmarks: 90.2% of checklist items met, but all of them in only 37% of tasks. Requirements nobody wrote down are a blind spot | **The failure is real and common, even for humans, and review often misses it.** No real-work detector works yet. AIDev's 4,923 links between agent PRs and issues could be labelled to build a proof set |
| G6 | Findings may concern documents and decisions, not only code | Checking a document item by item against a rubric matches experts fairly well (Macro-F1 0.71–0.76, 90% for a panel of three models). Judging a whole deliverable is weaker (66% agreement with experts, against 71% between experts). Mismatches between docs and code are found at 62–75% precision on real commits, with recall unmeasured. LLM judges can be gamed, and they favour their own model family and longer documents. Checking decisions against goals is unmeasured | **Feasible only as item-by-item checks** against a list of separate items. Holistic or decision-level judging is not supported yet |
| G7 | Few tokens, a hosted judge, checks inside hook time limits | A frontier-model review pass took 29–74 s, over the 30 s hook limits. Only small classifiers and short local checks fit. Small models sometimes matched or beat larger ones at code review. The one production cascade cut false alarms from 8.5% to 0.4% while misses rose from 6.6% to 17% (only 52 real cases). A rough estimate puts monitoring at about 2–3% of the agent's own cost | **Judging inside hooks needs small models;** larger judges belong at "done" or at PR time. No study measures small-model accuracy on the catalogue's failure types |
| G8 | Small teams (2–10) are the first users (widened by the owner on 2026-11-17 to anyone using AI: individuals, small teams and companies) | No source reports results for teams of 2–10. Small companies lead in adopting Claude Code. In Sonar's survey (Sonar sells static analysis), firms of 1–200 employees report more unreliable AI code and more rework, yet fewer automated checks. Noise is the main measured reason tools are dropped: 11.3% of projects removed Dependabot, most often for notification fatigue. Willingness to pay and willingness to install third-party apps: not found | **Rests on proxies.** The need is plausible, but noise is the measured way such tools die |

**Owner's answers (2026-11-17, round 7 in `concept-notes.md`):** test-file edits are reported, not blocked (G3). The finding and its reason still go to the agent, with one retry (G1, G2). Conflicts between references are checked at spec approval by asking the model explicitly, and the pages say not all are caught (G4).

## Across the gaps

- **The same trade-off shows up in several gaps.** Rules detect events accurately (G3), but the events are usually legitimate. Judges handle meaning, but they are slow (G7), gameable (G2, G6) and weak on contradictions and tracing (G4).
- **The checks that held were out of the agent's reach.** Server-side CI held when agents skipped local hooks (G2), read-only tests stopped test edits (G2), and locking the references is supported by benchmark tampering (G4).
- **Wording and timing change outcomes a lot.** An explained block was followed 97.7% of the time against 31.4% for a bare denial (G1), and diff-time findings got a 70% fix rate against 0% for batch reports (G3). Yet a wrong finding gets obeyed (G1).
- **Every rate the design most depends on is missing for real work:** the agent's first-try fix rate, rule firing rates on agent sessions, and A2 rates for agent PRs. The public datasets that would let these be measured (SWE-chat, AIDev, nebius OpenHands) are named in parts GC and GE.

**Correction (checked 2026-11-17 against the Hugging Face dataset viewer):** part GA says AIDev "has the commit and check-run timelines". It has no CI results. `pr_timeline` holds PR events (committed, reviewed, merged, deployed and so on), not check runs. CI status per commit would have to come from GitHub's API. The full AIDev release also has 100,050 PR-to-issue links (`related_issue`) and 72,664 issue texts (`issue`), not only the 4,923 links of the curated subset cited in part GE.

## Ways to get the missing data (2026-11-17, options for the owner)

Checked facts about the sources:

- **AIDev** (`hao-li/AIDev`, CC-BY-4.0, open). Tables: PRs, reviews, review comments, commits with per-file patches, PR events, issues, and PR-to-issue links.
- **SWE-chat** (`SALT-NLP/SWE-chat`, ODC-BY). It is gated, but anyone with a Hugging Face account who accepts the terms is approved automatically. Tables: sessions, session logs with tool calls, commits, subagent tasks, skill invocations, context events.
- **nebius OpenHands trajectories** (CC-BY-4.0, open). These are benchmark runs by one model, not real work.
- **Stack Overflow 2026.** The full response data is public (linked from survey.stackoverflow.co; the old zip address returns 404). Its company-size bands include "Just me" (freelancers and sole proprietors) and "Less than 20 employees". The owner said on 2026-11-17 that the tool is for individuals too, so these bands fit. Cross-tabs are in `checks/so2026-by-org-size.md`.

| Missing data | Way to get it | Source | Needs |
| --- | --- | --- | --- |
| How often test edits in agent PRs are legitimate, and how often the "test file edited" rule fires (G3) | Find agent and human PRs that edit or delete tests, then label a sample as legitimate or weakening, with the PR and its issue as context | AIDev patches | Labelling a sample by hand; a model may pre-label it |
| Missing scope (A2) rate on agent PRs (G5) | Split each linked issue into items, then label every item built or not built in the PR's diff. The labelled set doubles as the A2 proof set | AIDev PR-to-issue links, issue texts, patches | Labelling by hand (the biggest effort; human agreement was only κ 0.575 in the one prior study) |
| Session rules: no test run after the last edit; a "done" claim that contradicts the exit code; edits to spec, plan, instruction, hook or settings files; skipped hooks (G1, G2, G3, G4) | **Done 2026-11-17** on SWE-chat (17,968 real sessions): firing rates plus 40 hand-checked firings per rule | `checks/swechat/rules.md` | – |
| First-try fix after a review or a CI failure on real agent PRs (G1) | Follow each "changes requested" review to the agent's next commit, and label whether the point was addressed. For CI, fetch check-run results for a sample of PR commits | AIDev reviews and commits; GitHub API | A GitHub token for the API rate limit (read-only) |
| Agent behaviour under a supervisor's finding: one try, explained or bare, true or false finding; gaming on ordinary tasks (G1, G2) | Run a controlled experiment: an agent works on solvable tasks, receives planted true and false findings through a hook, and the outcome is measured (fixed, gamed, good work damaged) | Open benchmark tasks (for example SWE-bench Verified or FeatBench) | Token budget; building the hook harness |
| Small-model accuracy and latency on the catalogue's failure types (G7) | Run small and large models, plus rules, on the labelled sets from the rows above, and time each call | The sets labelled above | Token budget (small) |
| Contradictions between goals, spec and issues (G4) | Build a test set of document triples with planted contradictions, and measure detection when the model is asked explicitly | Open-source repositories that have spec files (the 266 found in G4), plus planted edits | Building and labelling the set |
| Individuals, small teams and companies: adoption factors, trust, reasons for switching tools, controls on AI, which agents they use (G8) | **Done 2026-11-17:** Stack Overflow 2026 response data split by company size, with "Just me" as its own band | `checks/so2026-by-org-size.md` | – |
| Individuals, small teams and companies: how they work, what they would pay, whether they'd install an app, why they'd switch a tool off (G8) | Interview 10–15 small teams; run a short survey; later, run a design-partner pilot that records dismissals and uninstalls | People | Recruiting teams (the owner's network) |
| Override rates of blocking rules at large companies, and per-review token use of competitors (G3, G7) | Not public. Ask the authors or vendors, or go without | – | – |

