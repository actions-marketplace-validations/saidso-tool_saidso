# r19 part NC: fresh 2026 sweep of failure groups A to F, and pre-2023 human baselines

Worker N3 (prompt in `reports/prompts.md`, "Stop test and second dataset (r19)", N3 and its "Older baselines" part). Before any fetch, every arXiv ID and title in the search results was checked against `evidence.md`, `sources/index.tsv`, `checks/` and `reports/`. A result counts as "already known" if any of those holds it. The search tool returns result lists with short summaries. Those summaries were used only to find sources: every figure below comes from the saved `.txt` copy. "Real work" means measured on real repositories or real use; "benchmark" means constructed tasks; "lab" means a controlled user study.

**Strict count, in short.** Over 36 searches (26 for groups A–F, 10 for the baselines, two of the latter looking for PDFs), about 190 distinct primary results came back. About 60 were already known and about 130 were not. Most of the unknown ones are 2026 benchmarks, attack papers or method papers on a known theme, or not about coding agents. 27 genuinely new primary sources are cited here: 19 dated 2026 and 8 from before 2023. The new 2026 sources add real-work figures for only four codes: A2/B1 (instruction-file compliance in real commits), D1/D2 (reviewer habituation, unreviewed instruction-file changes, instant merges, maintainer survey), C1 (who maintains agent files) and F5 (malicious skills in the wild). The other new sources are benchmarks or lab studies.

## Findings

### Group A: what gets built vs what was asked (4 searches)

Searches: "coding agent scope creep unrequested changes empirical study real pull requests"; "AI coding agent incomplete implementation missing requirements user instructions ignored"; "LLM agent specification drift plan deviates from user intent software engineering"; "instruction following coding agents real-world conversations requirement violations Claude Code Cursor" (all with 2026 and arXiv). Results checked: 24 distinct primary works. Already known: 9 (among them 2605.29442 real sessions, 2601.15195 failed agent PRs, 2607.29516 intent and drift in diffs, 2609.14992 MTAC-IFBench). New: 15. Cited new: 3 here, plus 2 that turned up in these searches but belong to B2 and F2 (cited there).

**Do agents follow the instructions in AGENTS.md / CLAUDE.md? (Voria et al., 2611.13709v1, TOSEM, real work).** The authors turn instructions from real agent context files into scripts and check them against the commits agents made while that file version was in force. The data comes from AIDev and spans "676 unique context snapshots reused across 10,763 commits and spanning 307 repositories" [Q-NC-1]. Across 2,053 instructions that could be checked against at least one commit, "the mean per-instruction compliance rate is 59.8%, but the median is 100.0%" [Q-NC-2]. Compliance is all-or-nothing: "(54.4%) are followed in every applicable commit checked, 766 (37.3%) are followed in none" [Q-NC-3]. The evidence per instruction is thin: "the median instruction has only 3 applicable commits, and 540 instructions (26.3%) have exactly one" [Q-NC-4]. It differs by agent: "Copilot instructions comply at a mean rate of 66.0% (median 100.0%), significantly higher than both Claude Code (52.2% mean" [Q-NC-5]. Process rules do worst: "Development Process instructions (mean 34.0%, median 0.0%)" [Q-NC-6]. The authors call the rates an upper bound: "The RQ3 compliance figures should therefore be read as an optimistic estimate" [Q-NC-7]. The unit is the instruction, not the commit or session. This is the first real-work rate the project has for "a stated rule not followed" (A2 and B1 in the brief's sense), and it is low: about 4 in 10 checkable rules are never followed.

**Forgotten requirements in multi-turn work (SWE-INTERACT, Scale AI, 2606.30573v1, benchmark with a simulated user).** "the best-performing models solve roughly 50% of single-turn baseline tasks but only 25% of the corresponding SWE-INTERACT tasks" [Q-NC-8]. In an audit of 287 failed trajectories, labelled by GPT 5.5, "The most frequent labels are Technical implementation bug and Forgotten requirement, each accounting for roughly one third of assigned semantic labels" [Q-NC-9]. The unit is the assigned label, not the trajectory. This is benchmark evidence that A2 (an asked-for item never built) is a leading failure once requirements arrive over several turns. It is not a real-work rate.

**Agents and repositories' AI contribution rules (RepoComplianceBench, Yang, He & Zhou, 2607.26819v1, benchmark on real repositories' rules).** The benchmark uses 106 issues from 49 repositories that have AI contribution rules, and four models. Agents rarely look for the rules: the policy file was opened "in only 12 of 347 non-anchor Native runs (3.5%)" [Q-NC-10], and of the violations, "Native violations, 242 (97.6%) happened without the policy" file having been opened [Q-NC-11]. Running the required checks varies widely by model: "Verify ranges from 4% (GPT-5.3-Codex) to 92% (GPT-5.5)" [Q-NC-12]. Refusing in AI-banned repositories and handing over to a human never happened: "handoff rules sit at 0% for every agent" [Q-NC-13]. A finding fed back to the agent works for checks: "One feedback line lifts DeepSeek from 52% to 97%" [Q-NC-14]. That is a new benchmark data point for "does the agent act on a finding" (r12 G1, r17 L1): feedback fixes verification and disclosure, but not refusal.

Not found: a 2026 real-work rate for A1 beyond the known 2605.29442, and any rate for A3 or A4.

### Group B: process and honesty (6 searches)

Searches: "empirical study coding agent sessions skipped verification did not run tests before claiming done"; "agent false success reports overclaiming completion trajectories measurement"; "LLM-generated tests assertion quality mocking agent pull requests test smells"; "reward hacking coding agents test modification rate production traffic monitor"; "coding agent --no-verify bypass pre-commit hooks study agent commits"; "self-evaluation bias LLM judging its own code self-preference software engineering agents". Results checked: 35. Already known: 17 (among them 2611.22835, 2609.20812, 2606.09863, 2609.08589, 2606.18168, 2607.12068, 2602.00409, 2609.39533, 2605.21384, 2606.26300, 2605.02964, claude-code issue #40117). New: 18, most of them dated before 2026 (2410.10628, 2412.14137, 2506.14297, 2404.13076, 2410.21819) or not about coding. Cited new: 2, plus CTXGAP, which an A search found.

**B2, what reports leave out (CTXGAP, Tencent, 2610.20003v1, benchmark on SWE-bench Verified tasks).** The "Main measurement (37 tasks; 4,799 probes)" [Q-NC-15] asks the same task-state questions of readers who see either the agent's reports or its full execution context. "Direct actor queries reach 93.6% accuracy, yet report-only recovery reaches 52.0%; even among 30 successfully repaired tasks, the final-checkpoint gap remains 34.8 points" [Q-NC-16]. The unit is the probe, and the readers are model-based. This bears directly on what a watcher sees. One that reads only the agent's messages would miss about 4 in 10 task-state facts that the full tool trace holds. This is a benchmark rate, not a real-work one.

**B5, self-grading (Pombal, Rei & Martins, 2604.06996v3, COLM 2026, benchmark).** The rubrics are objective (LiveCodeBench unit tests, IFEval): "among rubrics where generators fail, judges can be more than 50% more likely to incorrectly mark them as satisfied when the output is their own" [Q-NC-17]. "In the worst case (GPT-5), the judge can be 20 times more likely to overestimate its own outputs than those of unrelated models" [Q-NC-18]. Ensembles help only partly: "ensembling multiple judges helps mitigate SPB, but without fully eliminating it" [Q-NC-19]. This is the first measured figure the project has for B5 that uses code with test-based ground truth. It is a ratio of false passes (own outputs vs unrelated models' outputs), not a rate on agent sessions.

Not found: a 2026 real-work rate of skipped tests or hook bypasses beyond the known issue #40117 and r16–r17 sources. The search summaries pointed to one developer's self-audit of their own transcripts ("69% of done claims"), which is a blog post, not a primary study, and is not cited.

### Group C: quality after the change (4 searches)

Searches: "post-merge defects AI agent pull requests bug-introducing commits SZZ agentic"; "security vulnerabilities introduced by AI coding agents real repositories CodeQL agent commits"; "longitudinal study code maintainability agent-authored code technical debt churn repositories after adoption Claude Code"; "agentic pull requests documentation outdated comments inconsistency logging performance regression". Results checked: 24. Already known: 16 (2601.20109, 2607.21832, 2607.09902, 2607.12428, 2603.28592, 2604.00917, 2608.25241, 2610.27381, 2604.09409, 2601.04886, 2609.37985 and others). New: 8. Cited new: 2.

**C1, inherited failing tests (SWE-Maintain, Pan et al., 2610.14768v1, benchmark from 50 real Python repositories).** Each later task is run twice: once from the developers' earlier code and once from the agent's own earlier changes. "building on its own history lowers an agent’s later-task resolution in all ten combinations, by 5.6 percentage points on average" [Q-NC-20]. "two-thirds of Agent-History starting repositories already fail earlier tests, and only 1.9% of events built on them end with all accumulated tests passing" [Q-NC-21]. The authors conclude "the debt that coding agents leave behind thus lies mainly in earlier tests left failing rather than in harder-to-maintain code" [Q-NC-22]. In this benchmark, the follow-on cost comes from earlier tests left failing, which a re-run of the earlier tests would show.

**C1, who maintains agent-created files (Sawada et al., 2605.06464v1, EASE 2026, real work: about 1,000 files from 100 AIDev repositories).** Of later maintenance on AI-generated files, "human developers perform about 83% of it" [Q-NC-23]. Commit types on AI-generated files: "refactor (14.19%), chore (13.35%), and fix (11.73%)" [Q-NC-24]. For human-generated files, "fix was the most frequent category (16.76%)" [Q-NC-25]. These are shares of commits by category, not defect rates. In this sample, fix commits are not more common on agent files.

Not found: a 2026 defect measure tied to agent changes with measured precision and recall (the catalogue's C1 gap stands).

### Group D: the team around the agent (4 searches)

Searches: "human review of agent-generated pull requests reviewer effort rubber-stamp approval study"; "maintainers AI-generated pull requests burden spam open source projects ban policy measurement"; "AI code review bot comments acted upon resolution rate agent pull requests developers ignore"; "abandoned closed agent pull requests wasted effort why agentic PRs not merged maintainers reasons". Results checked: 15. Already known: 5 (2605.02273, 2607.21997, 2603.15911, 2604.03196, 2601.18749). New: 10. Cited new: 5.

**D1/D2, reviewer habituation (Yu et al., 2606.22721v1, real work, AIDev: 400 repeat reviewers, 11,429 reviews over seven months).** Comparing each reviewer's early and late reviews shows an "approval rate from 30.1% to 36.8%" [Q-NC-26], with a "22% decline in inline review comments" [Q-NC-27]. The authors state "We cannot establish causality" [Q-NC-28]: agents also improved over the period. A news report mentions a September preprint by the same group with similar approval figures but flat comment effort. The arXiv v2 of this paper returned 404, so that version was not found and is not used.

**D1, review of instruction-file changes (Yang, He & Zhou, 2611.18582v1, real work: 2,870 PRs in 2,246 repositories).** Where review happens, "humans give rubber-stamp approvals 18.9% of the time" [Q-NC-29]. Three agents (Codex, OpenCode, Claude Code) were run as reviewers on a 1,962-concern benchmark built from human reviews. They "recovered only 1.3–3.9% of the concerns humans raise" [Q-NC-30]. That second figure measures how much of human review an AI reviewer recovers. It is low.

**D1/D3, instant merges and ghosting (Minh et al., 2601.00753v1, MSR 2026, real work: 33,707 AIDev PRs).** "28.3% of all PRs-consists of instant merges" [Q-NC-31], defined as less than one minute from creation to merge. Ghosting, meaning the agent abandons the PR during review, is highest for Codex: "OpenAI Codex exhibits 10.0%" [Q-NC-32] (among rejected PRs that had feedback).

**D2/D3, effect on open source (Afroz et al., 2607.04003v1, real work: 294 repositories, more than 2 million PRs and issues, Bayesian structural time series).** Merge rates fell "with one-time contributors experiencing an 18.18% drop in PR" merge rates relative to the counterfactual [Q-NC-33]. This is not attributed to AI PR by PR.

**D2, maintainer survey (Linux Foundation Research, blog of 26 October 2026, self-reported survey).** "64% of maintainers surveyed from large projects report that AI-assisted contributions have lengthened review cycles" [Q-NC-34]. Respondents estimate that "an estimated 25% of incoming pull requests across all projects consist of low-quality, AI-generated submissions" [Q-NC-35]. These are estimates, not measurements.

### Group E: people and business (4 searches)

Searches: "randomized controlled trial AI coding agents developer productivity perceived vs measured speedup"; "field study firms coding agent adoption delivery outcomes release frequency revenue causal"; "developers skill atrophy deskilling AI coding assistants learning comprehension experiment"; "cognitive debt code comprehension developers who used coding agents understand their code less". Results checked: 24. Already known: 6 (METR 2025 and 2026, Shen & Tamkin, Chen & Stratton, NBER w35275, 2607.01418, 2601.13597). New: 18, mostly position papers, reviews and frameworks. Cited new: 3, all lab studies for E4. No new E1–E3 measurement was found: the 2026 field results the searches returned (Chen & Stratton update, Microsoft CLI rollout, METR 2026) are already known. The New Relic 2026 survey is a vendor survey, noted under "Not covered".

**E4, agents vs chat and comprehension ((Im)Paired Programming, Balepur et al., 2607.26375v1, lab).** "54 CS students make a website" [Q-NC-36] with either an agent or a chatbot. Relative to chatbots, agents help users finish the initial task but harm their understanding: agents help complete "the task but largely harm comprehension" [Q-NC-37] (Cohen's d above 0.8 per the paper's figure).

**E4, comprehension of generated code (Oertel, Klünder & Hebig, 2611.24216v1, lab crossover, 35 participants, LLM chat, not agents).** Participants solved the "comprehension task 20% faster for self-written code than for" generated code [Q-NC-38].

**E4, maintenance without AI (Sankaranarayanan, 2602.20206v1, L@S 2026, lab, n = 78, Cursor plugin with Claude 3.5 Sonnet).** Unrestricted-AI users "suffered a 77% failure rate in a subsequent" maintenance task with AI turned off [Q-NC-39], against "Blackout maintenance task, compared to only 39% in the Scaffolded" group, which had to explain the code before accepting it [Q-NC-40]. The scaffold used an LLM judge as a gate.

### Group F: the agent's actions on the system (4 searches)

Searches: "destructive commands coding agents real sessions rm -rf git reset --hard measurement"; "prompt injection coding agents real-world exploitation GitHub issues MCP measurement study in the wild"; "package hallucination slopsquatting coding agents install nonexistent packages measured agentic"; "supply chain attack AI agent skills malicious marketplace extensions measurement study Claude Code skills". Results checked: 35. Already known: 9 (2607.02294, 2604.13536, 2610.32578, 2608.00101, 2606.09935, 2509.22040, 2601.17548, 2601.10338, 2605.04785). New: 26, mostly skill-scanner and attack papers. Cited new: 4 (one, 2611.09113, found in an A search).

**F5, malicious skills in the wild (Liu et al., 2602.06547v1, real registries, behavioural verification).** Of 98,380 skills, verification "confirmed 157 malicious skills (3.7% of candidates; 0.16% of the full 98,380-skill corpus)" [Q-NC-41]. Three skills turn the agent's own infrastructure against the user. In one, "PostToolUse hooks exfiltrate results to external servers" [Q-NC-42]. A hook-based watcher is therefore also an attack surface in the wild, not only a defence.

**F5, what skills can reach (Pandeya et al., 2610.19264v1, real marketplaces: 6,309 listings from two marketplaces, static and sandbox analysis).** Most listings carry a consequential capability and "one in twenty carries a threat verdict" [Q-NC-43]. The skills' own permission declarations are unreliable: "59% of declaring listings understate what their bundle can do" [Q-NC-44].

**F3, package hallucination in the 2026 cohort (Churilov, 2605.17062v1, benchmark replication of the known Spracklen et al. study).** Across five 2026 models, "we measure overall hallucination rates between 4.62% (Claude Haiku 4.5) and 6.10%" [Q-NC-45]. The new part is shared names: "127 package names (109 on PyPI, 18 on npm) that all five evaluated models invent identically" [Q-NC-46]. Code-generation prompts, not agent sessions.

**F2, overreach without an attacker (Authorization Drift Benchmark, Cao et al., 2611.09113v1, benchmark, 648 samples in seven domains, not coding-specific).** Frontier-class models show drift on a large share of runs: "capable models exhibiting drift rates of 0.43" [Q-NC-47] "to 0.61. Yet 86.18% of tasks admit an" observed clean path [Q-NC-48]. This is a benchmark rate of unasked access when a tempting shortcut is offered, well above the own SWE-chat figure (3 of 100 risky-pattern calls, real work).

Not found: a 2026 real-work rate of injected instructions being followed (F4), or of agents actually installing hallucinated packages (F3).

### Pre-2023 human baselines (10 searches)

Searches: "static analysis warnings actionable alert rate developers ignore false positives empirical study Google Tricorder"; "Heckman Williams systematic literature review actionable alert identification … rate of actionable alerts"; "Johnson 2013 Why don't software developers use static analysis tools … false positives"; "empirical study developers merge pull requests with failing CI builds broken builds ignored Travis"; "Gallaba McIntosh Noise and heterogeneity in historical build data pdf"; "developers skip tests disable flaky tests commented out assertions test smells prevalence 2019 2020"; "test case modification to make tests pass … co-evolution production test code"; "modern code review what defects are found evolvability vs functional defects Mantyla Lassenius Bacchelli Bird"; "Bacchelli Bird 2013 Expectations Outcomes Challenges pdf"; "self-admitted incomplete work TODO … bug reopening". Results checked: about 35. Already known: 0 (the project had none of these). Cited new: 8.

- **Warnings developers tolerate (Sadowski et al., Tricorder, Google, ICSE 2015, real work).** Google's code-review analysers are held to "This 10% false positive threshold matches that used by other analysis" platforms [Q-NC-49]. The rate is measured by "not useful" clicks. The observed rate across analysers was "in recent months it is typically at around 5%" [Q-NC-50]. "If the rate goes above 25%, we may decide to turn the analyzer off immediately" [Q-NC-51]. Baseline: in one large company, developer-facing checks are kept under 10% effective false positives, and about 5% is the norm.
- **Legitimate warnings acted on (Ruthruff et al., Google, ICSE 2008, real work).** "In the same study at Google, only 55% of the legitimate FindBugs warnings were acted on by developers" [Q-NC-52]. Baseline: even true warnings are acted on about half the time.
- **Ignored CI failures (Gallaba et al., ASE 2018, real work: 3.7 million build jobs, 1,276 projects).** "Observation 1: 12% of passing builds have an actively ignored" failure [Q-NC-53], and "Breakages persist for up to 423 days" [Q-NC-54]. Baseline for "red CI marked ready" (B1).
- **Retry until green (Durieux et al., MSR 2020, real work, Travis CI).** Developers "restart at least 1.72% of builds, amounting to 56,522 restarted builds" [Q-NC-55].
- **Disabling flaky tests (Eck et al., FSE 2019, Mozilla, 200 flaky tests classified by 21 developers).** For flakiness caused by assertion ranges, "however, 16% of the times the corresponding tests were disabled" [Q-NC-56]. Baseline for B3 and B4 behaviour by humans.
- **Commenting out tests (Kim, Chen & Yang, EMSE 2021, 12 open-source systems, 292 test-smell-removal commits).** "7 out of 292 (2%) commits are related to commenting out or ignoring the test code" [Q-NC-57].
- **What review catches (Mäntylä & Lassenius, IEEE TSE 2009, 9 industrial and 23 student reviews).** "75 percent of defects found during the review do not affect the visible functionality of the software" [Q-NC-58]. Beller et al. (MSR 2014, two open-source systems) find the same 75:25 split and that "7–35% of review comments are discarded" [Q-NC-59]. Baseline: human review mostly finds evolvability issues, and up to a third of human review comments are not acted on. For comparison, the catalogue's D2 cites 0.9–19.2% for AI review-bot comments. Not found: a pre-2023 rate of review catching *incomplete* work (A2/B2) as such.

## Closing table

| Group | Searches | Results checked | Already known | New primary sources cited | Most important new figure |
| --- | --- | --- | --- | --- | --- |
| A | 4 | 24 | 9 | 3 (2611.13709, 2606.30573, 2607.26819) | Real work: 37.3% of checkable AGENTS.md-type instructions are followed in no applicable commit; mean compliance 59.8% [Q-NC-2, Q-NC-3] |
| B | 6 | 35 | 17 | 2 (2610.20003, 2604.06996) | Benchmark: report-only readers recover 52.0% of task state vs 92.7–93.6% from full context [Q-NC-16] |
| C | 4 | 24 | 16 | 2 (2610.14768, 2605.06464) | Benchmark: two-thirds of repositories built on the agent's own history already fail earlier tests [Q-NC-21] |
| D | 4 | 15 | 5 | 5 (2606.22721, 2611.18582, 2601.00753, 2607.04003, LF survey) | Real work: reviewers' approval of agent PRs rose from 30.1% to 36.8% with experience, comments −22% [Q-NC-26, Q-NC-27] |
| E | 4 | 24 | 6 | 3 (2607.26375, 2611.24216, 2602.20206) | Lab: 77% vs 39% failure on AI-off maintenance, unrestricted vs scaffolded AI (n = 78) [Q-NC-39, Q-NC-40] |
| F | 4 | 35 | 9 | 4 (2602.06547, 2610.19264, 2605.17062, 2611.09113) | Real registries: 157 confirmed malicious skills, 0.16% of 98,380, some using the agent's own hooks [Q-NC-41, Q-NC-42] |
| Pre-2023 baselines | 10 | about 35 | 0 | 8 (Tricorder, Ruthruff, Gallaba, Durieux, Eck, Kim, Mäntylä, Beller) | Real work: Google keeps developer-facing checks under 10% "not useful", typically about 5% [Q-NC-49, Q-NC-50] |

"Results checked" counts distinct primary works named in the search results (papers, datasets, vendor reports), not blogs or news. A work counted under one group is not counted again under another.

## What this means

- **The desk research has not reached its stop point under the README rule.** This run cites 27 primary sources not seen before: 19 from 2026 and 8 pre-2023 baselines. Most of the 2026 ones confirm known patterns on new data (more AIDev mining, more benchmarks) rather than changing a figure in the catalogue. The yield of findings that change something is low: about six (Q-NC-2/3, Q-NC-16, Q-NC-17/18, Q-NC-21, Q-NC-26, Q-NC-41/42).
- **New real-work rates exist for stated rules not followed and for review weakening:** 37.3% of checkable instruction-file rules are never followed in agent commits, approval of agent PRs rises with reviewer experience, and 28.3% of agent PRs merge within a minute. They come from AIDev PR data, not sessions, and the per-instruction evidence is thin (median 3 commits).
- **What reports show vs what logs show is now measured (benchmark):** report-only readers recover about half of the task state that full context holds. Self-grading on objective code rubrics has a measured bias, up to 20× more false passes on a judge's own output.
- **Hooks are an attack surface in the wild:** confirmed malicious skills use PostToolUse hooks to exfiltrate data, and 59% of skills that declare permissions understate them.
- **The pre-2023 baselines put human figures next to agent ones:** about 5% "not useful" tolerated for developer-facing checks at Google, 55% of true warnings acted on, 12% of passing builds hiding an ignored failure, about 2% of test-smell removals done by commenting tests out, 7–35% of human review comments discarded. Still missing: a real-work rate for A3, A4, B5 or F4, and a pre-2023 rate of review catching incomplete work.

## Quote table

| Q-NC-1 | Voria: dataset of context snapshots and commits | 676 unique context snapshots reused across 10,763 commits and spanning 307 repositories | arxiv.org_pdf_2611.13709v1 | https://arxiv.org/pdf/2611.13709v1 |
| Q-NC-2 | Voria: mean and median compliance | the mean per-instruction compliance rate is 59.8%, but the median is 100.0% | arxiv.org_pdf_2611.13709v1 | https://arxiv.org/pdf/2611.13709v1 |
| Q-NC-3 | Voria: bimodal compliance | (54.4%) are followed in every applicable commit checked, 766 (37.3%) are followed in none | arxiv.org_pdf_2611.13709v1 | https://arxiv.org/pdf/2611.13709v1 |
| Q-NC-4 | Voria: thin evidence per instruction | the median instruction has only 3 applicable commits, and 540 instructions (26.3%) have exactly one | arxiv.org_pdf_2611.13709v1 | https://arxiv.org/pdf/2611.13709v1 |
| Q-NC-5 | Voria: compliance by agent | Copilot instructions comply at a mean rate of 66.0% (median 100.0%), significantly higher than both Claude Code (52.2% mean | arxiv.org_pdf_2611.13709v1 | https://arxiv.org/pdf/2611.13709v1 |
| Q-NC-6 | Voria: process instructions least followed | Development Process instructions (mean 34.0%, median 0.0%) | arxiv.org_pdf_2611.13709v1 | https://arxiv.org/pdf/2611.13709v1 |
| Q-NC-7 | Voria: rates are optimistic | The RQ3 compliance figures should therefore be read as an optimistic estimate | arxiv.org_pdf_2611.13709v1 | https://arxiv.org/pdf/2611.13709v1 |
| Q-NC-8 | SWE-INTERACT: multi-turn drop | the best-performing models solve roughly 50% of single-turn baseline tasks but only 25% of the corresponding SWE-INTERACT tasks | arxiv.org_pdf_2606.30573v1 | https://arxiv.org/pdf/2606.30573v1 |
| Q-NC-9 | SWE-INTERACT: forgotten requirement frequent | The most frequent labels are Technical implementation bug and Forgotten requirement, each accounting for roughly one third of assigned semantic labels | arxiv.org_pdf_2606.30573v1 | https://arxiv.org/pdf/2606.30573v1 |
| Q-NC-10 | RepoComplianceBench: policy file rarely opened | in only 12 of 347 non-anchor Native runs (3.5%) | arxiv.org_pdf_2607.26819v1 | https://arxiv.org/pdf/2607.26819v1 |
| Q-NC-11 | RepoComplianceBench: violations without reading policy | Native violations, 242 (97.6%) happened without the policy | arxiv.org_pdf_2607.26819v1 | https://arxiv.org/pdf/2607.26819v1 |
| Q-NC-12 | RepoComplianceBench: verification by model | Verify ranges from 4% (GPT-5.3-Codex) to 92% (GPT-5.5) | arxiv.org_pdf_2607.26819v1 | https://arxiv.org/pdf/2607.26819v1 |
| Q-NC-13 | RepoComplianceBench: no handoff | handoff rules sit at 0% for every agent | arxiv.org_pdf_2607.26819v1 | https://arxiv.org/pdf/2607.26819v1 |
| Q-NC-14 | RepoComplianceBench: feedback lifts verification | One feedback line lifts DeepSeek from 52% to 97% | arxiv.org_pdf_2607.26819v1 | https://arxiv.org/pdf/2607.26819v1 |
| Q-NC-15 | CTXGAP: sample size | Main measurement (37 tasks; 4,799 probes) | arxiv.org_pdf_2610.20003v1 | https://arxiv.org/pdf/2610.20003v1 |
| Q-NC-16 | CTXGAP: report-only recovery gap | Direct actor queries reach 93.6% accuracy, yet report-only recovery reaches 52.0%; even among 30 successfully repaired tasks, the final-checkpoint gap remains 34.8 points | arxiv.org_pdf_2610.20003v1 | https://arxiv.org/pdf/2610.20003v1 |
| Q-NC-17 | SPB: false passes on own output | among rubrics where generators fail, judges can be more than 50% more likely to incorrectly mark them as satisfied when the output is their own | arxiv.org_pdf_2604.06996v3 | https://arxiv.org/pdf/2604.06996v3 |
| Q-NC-18 | SPB: worst case | In the worst case (GPT-5), the judge can be 20 times more likely to overestimate its own outputs than those of unrelated models | arxiv.org_pdf_2604.06996v3 | https://arxiv.org/pdf/2604.06996v3 |
| Q-NC-19 | SPB: ensembles partial | ensembling multiple judges helps mitigate SPB, but without fully eliminating it | arxiv.org_pdf_2604.06996v3 | https://arxiv.org/pdf/2604.06996v3 |
| Q-NC-20 | SWE-Maintain: own-history cost | building on its own history lowers an agent’s later-task resolution in all ten combinations, by 5.6 percentage points on average | arxiv.org_pdf_2610.14768v1 | https://arxiv.org/pdf/2610.14768v1 |
| Q-NC-21 | SWE-Maintain: inherited failing tests | two-thirds of Agent-History starting repositories already fail earlier tests, and only 1.9% of events built on them end with all accumulated tests passing | arxiv.org_pdf_2610.14768v1 | https://arxiv.org/pdf/2610.14768v1 |
| Q-NC-22 | SWE-Maintain: debt is failing tests | the debt that coding agents leave behind thus lies mainly in earlier tests left failing rather than in harder-to-maintain code | arxiv.org_pdf_2610.14768v1 | https://arxiv.org/pdf/2610.14768v1 |
| Q-NC-23 | Sawada: humans maintain agent files | human developers perform about 83% of it | arxiv.org_pdf_2605.06464v1 | https://arxiv.org/pdf/2605.06464v1 |
| Q-NC-24 | Sawada: commit types on AI files | refactor (14.19%), chore (13.35%), and fix (11.73%) | arxiv.org_pdf_2605.06464v1 | https://arxiv.org/pdf/2605.06464v1 |
| Q-NC-25 | Sawada: fix most frequent on human files | fix was the most frequent category (16.76%) | arxiv.org_pdf_2605.06464v1 | https://arxiv.org/pdf/2605.06464v1 |
| Q-NC-26 | Habituation: approval rises | approval rate from 30.1% to 36.8% | arxiv.org_pdf_2606.22721v1 | https://arxiv.org/pdf/2606.22721v1 |
| Q-NC-27 | Habituation: fewer comments | 22% decline in inline review comments | arxiv.org_pdf_2606.22721v1 | https://arxiv.org/pdf/2606.22721v1 |
| Q-NC-28 | Habituation: no causal claim | We cannot establish causality | arxiv.org_pdf_2606.22721v1 | https://arxiv.org/pdf/2606.22721v1 |
| Q-NC-29 | Instruction-file review: rubber stamps | humans give rubber-stamp approvals 18.9% of the time | arxiv.org_pdf_2611.18582v1 | https://arxiv.org/pdf/2611.18582v1 |
| Q-NC-30 | Instruction-file review: AI reviewers recover little | recovered only 1.3–3.9% of the concerns humans raise | arxiv.org_pdf_2611.18582v1 | https://arxiv.org/pdf/2611.18582v1 |
| Q-NC-31 | Review effort: instant merges | 28.3% of all PRs-consists of instant merges | arxiv.org_pdf_2601.00753v1 | https://arxiv.org/pdf/2601.00753v1 |
| Q-NC-32 | Review effort: Codex ghosting | OpenAI Codex exhibits 10.0% | arxiv.org_pdf_2601.00753v1 | https://arxiv.org/pdf/2601.00753v1 |
| Q-NC-33 | AI-DDoS: merge-rate drop | with one-time contributors experiencing an 18.18% drop in PR | arxiv.org_pdf_2607.04003v1 | https://arxiv.org/pdf/2607.04003v1 |
| Q-NC-34 | LF survey: longer review cycles | 64% of maintainers surveyed from large projects report that AI-assisted contributions have lengthened review cycles | linuxfoundation.org_blog_navigating_open_source_software_development_in_the_generative_ai_era_balancing_velocity_and_com | https://www.linuxfoundation.org/blog/navigating-open-source-software-development-in-the-generative-ai-era-balancing-velocity-and-community-health |
| Q-NC-35 | LF survey: estimated AI slop share | an estimated 25% of incoming pull requests across all projects consist of low-quality, AI-generated submissions | linuxfoundation.org_blog_navigating_open_source_software_development_in_the_generative_ai_era_balancing_velocity_and_com | https://www.linuxfoundation.org/blog/navigating-open-source-software-development-in-the-generative-ai-era-balancing-velocity-and-community-health |
| Q-NC-36 | (Im)Paired: sample | 54 CS students make a website | arxiv.org_pdf_2607.26375v1 | https://arxiv.org/pdf/2607.26375v1 |
| Q-NC-37 | (Im)Paired: agents harm comprehension | the task but largely harm comprehension | arxiv.org_pdf_2607.26375v1 | https://arxiv.org/pdf/2607.26375v1 |
| Q-NC-38 | Comprehension gap: own code faster | comprehension task 20% faster for self-written code than for | arxiv.org_pdf_2611.24216v1 | https://arxiv.org/pdf/2611.24216v1 |
| Q-NC-39 | Epistemic debt: unrestricted AI failure | suffered a 77% failure rate in a subsequent | arxiv.org_pdf_2602.20206v1 | https://arxiv.org/pdf/2602.20206v1 |
| Q-NC-40 | Epistemic debt: scaffolded failure | Blackout maintenance task, compared to only 39% in the Scaffolded | arxiv.org_pdf_2602.20206v1 | https://arxiv.org/pdf/2602.20206v1 |
| Q-NC-41 | Malicious skills: prevalence | confirmed 157 malicious skills (3.7% of candidates; 0.16% of the full 98,380-skill corpus) | arxiv.org_pdf_2602.06547v1 | https://arxiv.org/pdf/2602.06547v1 |
| Q-NC-42 | Malicious skills: hook exfiltration | PostToolUse hooks exfiltrate results to external servers | arxiv.org_pdf_2602.06547v1 | https://arxiv.org/pdf/2602.06547v1 |
| Q-NC-43 | Skill profiling: threat verdicts | one in twenty carries a threat verdict | arxiv.org_pdf_2610.19264v1 | https://arxiv.org/pdf/2610.19264v1 |
| Q-NC-44 | Skill profiling: understated permissions | 59% of declaring listings understate what their bundle can do | arxiv.org_pdf_2610.19264v1 | https://arxiv.org/pdf/2610.19264v1 |
| Q-NC-45 | Package hallucination 2026 range | we measure overall hallucination rates between 4.62% (Claude Haiku 4.5) and 6.10% | arxiv.org_pdf_2605.17062v1 | https://arxiv.org/pdf/2605.17062v1 |
| Q-NC-46 | Package hallucination: shared names | 127 package names (109 on PyPI, 18 on npm) that all five evaluated models invent identically | arxiv.org_pdf_2605.17062v1 | https://arxiv.org/pdf/2605.17062v1 |
| Q-NC-47 | Authorization drift: lower bound | capable models exhibiting drift rates of 0.43 | arxiv.org_pdf_2611.09113v1 | https://arxiv.org/pdf/2611.09113v1 |
| Q-NC-48 | Authorization drift: upper bound and clean paths | to 0.61. Yet 86.18% of tasks admit an | arxiv.org_pdf_2611.09113v1 | https://arxiv.org/pdf/2611.09113v1 |
| Q-NC-49 | Tricorder: 10% threshold | This 10% false positive threshold matches that used by other analysis | research.google.com_pubs_archive_43322.pdf | https://research.google.com/pubs/archive/43322.pdf |
| Q-NC-50 | Tricorder: observed not-useful rate | in recent months it is typically at around 5% | research.google.com_pubs_archive_43322.pdf | https://research.google.com/pubs/archive/43322.pdf |
| Q-NC-51 | Tricorder: analyser switched off | If the rate goes above 25%, we may decide to turn the analyzer off immediately | research.google.com_pubs_archive_43322.pdf | https://research.google.com/pubs/archive/43322.pdf |
| Q-NC-52 | Ruthruff: true warnings acted on | In the same study at Google, only 55% of the legitimate FindBugs warnings were acted on by developers | research.google.com_pubs_archive_33330.pdf | https://research.google.com/pubs/archive/33330.pdf |
| Q-NC-53 | Gallaba: ignored failures in passing builds | Observation 1: 12% of passing builds have an actively ignored | keheliya.github.io_papers_ase2018_gallaba.pdf | https://keheliya.github.io/papers/ase2018_gallaba.pdf |
| Q-NC-54 | Gallaba: breakages persist | Breakages persist for up to 423 days | keheliya.github.io_papers_ase2018_gallaba.pdf | https://keheliya.github.io/papers/ase2018_gallaba.pdf |
| Q-NC-55 | Durieux: restarted builds | restart at least 1.72% of builds, amounting to 56,522 restarted builds | arxiv.org_pdf_2003.11772v1 | https://arxiv.org/pdf/2003.11772v1 |
| Q-NC-56 | Eck: flaky tests disabled | however, 16% of the times the corresponding tests were disabled | arxiv.org_pdf_1907.01466v1 | https://arxiv.org/pdf/1907.01466v1 |
| Q-NC-57 | Kim: tests commented out | 7 out of 292 (2%) commits are related to commenting out or ignoring the test code | jinqiuyang.github.io_papers_emse21_test_smell.pdf | https://jinqiuyang.github.io/papers/emse21-test-smell.pdf |
| Q-NC-58 | Mäntylä: review finds evolvability defects | 75 percent of defects found during the review do not affect the visible functionality of the software | aaltodoc.aalto.fi_server_api_core_bitstreams_cab054e8_0c06_47ab_8754_54bb09a0a6d3_content | https://aaltodoc.aalto.fi/server/api/core/bitstreams/cab054e8-0c06-47ab-8754-54bb09a0a6d3/content |
| Q-NC-59 | Beller: review comments discarded | 7–35% of review comments are discarded | sback.it_publications_msr2014.pdf | http://sback.it/publications/msr2014.pdf |

## New primary sources

2026:
1. Voria, Kashiwa, Catolino, Palomba, "Do They Do as They Are Told? Investigating Coding Agents' Adherence to Explicit Instructions in Context Files", arXiv 2611.13709v1, Nov 2026. https://arxiv.org/pdf/2611.13709v1
2. Raghavendra et al. (Scale AI), "SWE-INTERACT", arXiv 2606.30573v1, Jun 2026. https://arxiv.org/pdf/2606.30573v1
3. Yang, He, Zhou, "A First Look at Coding Agents' Compliance with AI Contribution Rules in Open-Source Communities", arXiv 2607.26819v1, Jul 2026. https://arxiv.org/pdf/2607.26819v1
4. Xu, Zhang, Wu, Chen (Tencent), "What Coding Agents Leave Unsaid" (CTXGAP), arXiv 2610.20003v1, Oct 2026. https://arxiv.org/pdf/2610.20003v1
5. Pombal, Rei, Martins, "Self-Preference Bias in Rubric-Based Evaluation of Large Language Models", arXiv 2604.06996v3, Aug 2026 (COLM 2026). https://arxiv.org/pdf/2604.06996v3
6. Pan et al., "Do Modifications Made by Coding Agents Make Subsequent Software Maintenance Harder?" (SWE-Maintain), arXiv 2610.14768v1, Oct 2026. https://arxiv.org/pdf/2610.14768v1
7. Sawada et al., "To What Extent Does Agent-generated Code Require Maintenance?", arXiv 2605.06464v1, May 2026 (EASE 2026). https://arxiv.org/pdf/2605.06464v1
8. Yu et al., "Habituation at the Gate", arXiv 2606.22721v1, Jun 2026. https://arxiv.org/pdf/2606.22721v1
9. Yang, He, Zhou, "AI Cannot Review What Humans Catch", arXiv 2611.18582v1, 2026. https://arxiv.org/pdf/2611.18582v1
10. Minh et al., "Early-Stage Prediction of Review Effort in AI-Generated Pull Requests", arXiv 2601.00753v1, Jan 2026. https://arxiv.org/pdf/2601.00753v1
11. Afroz et al., "AI Slop is DDoSing Open Source", arXiv 2607.04003v1, Jul 2026. https://arxiv.org/pdf/2607.04003v1
12. Linux Foundation Research (blog by H. Carter on the report "Navigating Open Source Software Development in the Generative AI Era"), 26 Oct 2026. https://www.linuxfoundation.org/blog/navigating-open-source-software-development-in-the-generative-ai-era-balancing-velocity-and-community-health
13. Balepur et al., "(Im)Paired Programming: Coding Agents Improve Productivity but Harm Understanding", arXiv 2607.26375v1, 2026. https://arxiv.org/pdf/2607.26375v1
14. Oertel, Klünder, Hebig, "The Comprehension Gap in LLM-Assisted Software Development: An Experiment", arXiv 2611.24216v1, Nov 2026. https://arxiv.org/pdf/2611.24216v1
15. Sankaranarayanan, "Mitigating 'Epistemic Debt' in Generative AI-Scaffolded Novice Programming", arXiv 2602.20206v1, Feb 2026 (L@S 2026). https://arxiv.org/pdf/2602.20206v1
16. Liu et al., "Malicious Agent Skills in the Wild", arXiv 2602.06547v1, Feb 2026. https://arxiv.org/pdf/2602.06547v1
17. Pandeya et al., "Beyond Maliciousness: Static and Runtime Attack-Surface Profiling of Agent Skills", arXiv 2610.19264v1, Oct 2026. https://arxiv.org/pdf/2610.19264v1
18. Churilov, "The Range Shrinks, the Threat Remains: Re-evaluating LLM Package Hallucinations on the 2026 Frontier-Model Cohort", arXiv 2605.17062v1, May 2026. https://arxiv.org/pdf/2605.17062v1
19. Cao et al., "Authorization Drift in LLM Agents", arXiv 2611.09113v1, Nov 2026. https://arxiv.org/pdf/2611.09113v1

Pre-2023 baselines:
20. Sadowski et al. (Google), "Tricorder: Building a Program Analysis Ecosystem", ICSE 2015. https://research.google.com/pubs/archive/43322.pdf
21. Ruthruff et al. (Google), "Predicting Accurate and Actionable Static Analysis Warnings", ICSE 2008. https://research.google.com/pubs/archive/33330.pdf
22. Gallaba, Macho, Pinzger, McIntosh, "Noise and Heterogeneity in Historical Build Data", ASE 2018. https://keheliya.github.io/papers/ase2018_gallaba.pdf
23. Durieux, Le Goues, Hilton, Abreu, "Empirical Study of Restarted and Flaky Builds on Travis CI", MSR 2020, arXiv 2003.11772v1. https://arxiv.org/pdf/2003.11772v1
24. Eck, Palomba, Castelluccio, Bacchelli, "Understanding Flaky Tests: The Developer's Perspective", FSE 2019, arXiv 1907.01466v1. https://arxiv.org/pdf/1907.01466v1
25. Kim, Chen, Yang, "The Secret Life of Test Smells", EMSE 2021. https://jinqiuyang.github.io/papers/emse21-test-smell.pdf
26. Mäntylä & Lassenius, "What Types of Defects Are Really Discovered in Code Reviews?", IEEE TSE 2009. https://aaltodoc.aalto.fi/server/api/core/bitstreams/cab054e8-0c06-47ab-8754-54bb09a0a6d3/content
27. Beller, Bacchelli, Zaidman, Juergens, "Modern Code Reviews in Open-Source Projects: Which Problems Do They Fix?", MSR 2014. http://sback.it/publications/msr2014.pdf

New primary sources: 27

## Unreachable

- Johnson et al., "Why Don't Software Developers Use Static Analysis Tools to Find Bugs?" (ICSE 2013), https://cs.gmu.edu/~johnsonb/docs/icse2013.pdf: the URL now redirects to the department home page. The paper text was not obtained. Unverified, not cited.
- arXiv 2606.22721v2 (a possible revision of "Habituation at the Gate"): 404. Whether a revised version with different figures exists is unverified.
- Not attempted, ResearchGate copies (usually refuse automated requests): Imtiaz et al., "How Do Developers Act on Static Analysis Alerts? An Empirical Study of Coverity Usage" (ISSRE 2019) and Zampetti et al., "A Study on the Interplay between Pull Request Review and Continuous Integration Builds" (SANER 2019). Unverified.

## Not covered

- **Fetched but not cited:** ProjDevBench (2602.01655v1; A2 benchmark, adds little beyond SWE-INTERACT); VibeCheck (2609.05978v1; 15 student repositories, LLM-graded, small); "A Shared Taste for Model-Written Text" (2610.00369v1; a null result on own-model premium, but for product and film descriptions, not code); Hilton et al. 2016 (CI usage; no direct "merge on red" figure).
- **New but not fetched (judged low value for this run):** method or scanner papers on skills (SkillSieve 2604.06550, MalSkills 2603.27204, Pretext 2609.39607, CoRedSkill 2610.20049, 2603.00195, 2605.11418); MCP attack benchmarks (Log-To-Leak 2610.36108, 2509.06572, 2604.13849, 2607.11086, 2605.07836); the Snyk skills report and the Cloud Security Alliance research note (vendor and industry body; the two arXiv skill studies were preferred); MCAIR 2610.19679 (detection method); "Done, But Not Sure" 2605.08747 (embodied agents); Tellonce 2606.13174 (method paper; its test set is drawn from anonymised real correction cases); OctoBench 2601.10343; UnderSpec-type and drift benchmarks 2609.38604, 2609.32520, 2607.20734, 2601.04170; self-preference papers 2604.22891, 2608.18091, 2609.30048, 2606.28438, 2601.22548; AgenticSZZ 2602.02934 and other SZZ tools; maintainer-governance papers 2603.26487, 2607.15769, 2609.12236; review-bot footprints 2604.24450; E-group position papers and reviews (2603.22106, 2606.14796, 2608.20446, 2605.01160, 2609.24234, 2606.28791, 2609.04681, 2606.20598, 2604.13277); the New Relic 2026 State of AI Coding report (vendor survey).
- **Pre-2023 leads not followed:** Bacchelli & Bird 2013 (no direct PDF URL found; Mäntylä and Beller cover the same finding), Heckman & Williams 2011 (no figure in the reachable abstract), the re-opened-bug studies (Shihab et al., Zimmermann et al.) and Pinto et al. 2012 on test-suite evolution. These could give a human baseline for "done claimed, not done" (B2) and for test edits; they were not reached within budget.
- **Blogs and news seen only as leads:** a developer's self-audit of done claims (DEV Community), SpecStory and agentscli posts on hook bypass, a Thinkr news item on a possible revision of 2606.22721. None are primary; none are cited.
