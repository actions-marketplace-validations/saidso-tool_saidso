# r20 part OB: detection, responses to blocks, real-use rates and code quality (list O2, 36 rows)

Read 2026-11-20 in-house. Every row on `checks/r20/list-O2.tsv` got a look. arXiv papers are cited at the latest version on 2026-11-20, and every number comes from that version. Zenodo works are cited by the PDF in the record. Records that hold only data or code are described from the record page.

## Findings

### Responses to blocks (group BLOCK)

**U04247, "Enforcing a Software Lifecycle Around an AI Coding Agent" (SSRN, 2026).** Unreachable. SSRN returned 403, and no other copy was found. Not read.

**U04325, Correa, "What changes a coding agent's behaviour" (Zenodo working paper, Oct 2026).**
- **Measures:** what changed Claude Code's compliance with one operator's rules over eight months: the model, written rules, or blocking hooks ("guards").
- **Setting:** **real daily work**, but one operator (the author, not a programmer). No control group, before/after comparisons, self-reported: "using 46,464 operator messages, 1.3 million agent messages and 3,411 recorded blocks" (Q-OB-1).
- **Main figures:**
  - Blocks filtered output but did not teach: "Blocks roughly halved the violations that reached the operator, with no detectable effect on later drafts in the same session" (Q-OB-2). The writing guard's numbers: 11.2% of first drafts broke a rule, against 6.1% of final answers.
  - A model release mattered as much as a guard: Opus 5.5 "broke the operator's writing rules in 18% of first drafts and Claude Opus 5 in 57%" (Q-OB-3).
  - A written rule alone had no measurable effect: "the share of first drafts in the wrong language fell from 16% with no rule to 10% under a written rule, a fall not statistically distinguishable from no change, and to 3% once the rule had been reinforced and backed by a guard" (Q-OB-4).
  - Few hooks block: "Of the 69 hook scripts, only 12 ever blocked anything; the rest add context or keep logs" (Q-OB-5). The completion-claim guard blocked 796 times (Q-OB-6).
  - **A Stop hook misses the agent's final message.** Of the violations the guard missed, 197 were checked by replaying the transcript, and "in every case the violation lay solely in the turn's final message" (Q-OB-7), because "its public issue tracker documents that the final message may not yet be on disk when a stop hook runs" (Q-OB-8). The transcript lag itself was known from Claude Code's documentation (C-2610, known); this is the first measured cost of it.
  - Supervision load: "Supervision accounted for a third to a half of the operator's messages throughout" (Q-OB-9).

**U06297, "Which quality gates actually improve agentic software maintenance?" (Information and Software Technology, 2026).** Unreachable. The DOI redirects to Elsevier, which served no text, and no preprint was found. Not read.

### Code quality and security (group C)

**U00236, SlopCodeBench (Orlanski et al., arXiv 2603.24755v2).**
- **Measures:** code quality as agents keep extending their own solutions: structural erosion and verbosity.
- **Setting:** benchmark of 36 problems and 196 checkpoints, 15 agents; university authors.
- **Main figures:** "the best agent passes 14.8% of checkpoints. Quality degrades across checkpoints, with structural erosion rising in 77% of trajectories and verbosity in 75.5%" (Q-OB-10). Against 473 open-source Python repositories, "agent code is 2.3x more verbose and 2.0x more eroded" (Q-OB-11). Prompting helps the start but not the trend: "Explicit quality guidance reduces initial verbosity and erosion by up to a third, without affecting degradation rates" (Q-OB-12).

**U03537, OmitBench (Kaggle writeup; repository README read).** Adds nothing for the watcher. It measures whether a local Gemma 4 agent finds a caller that a code-graph tool's answer leaves out: "Under an 8-response limit, the incomplete list raised recovery of the omitted caller by 15.6 points over no list (95% CI 11.5 to 19.8)" (Q-OB-13). The subject is incomplete tool output, not agent failures a watcher would catch. The Kaggle page itself served only its title.

**U04082, "When 'Correct' Is Not Safe" (Peng et al., CMU and others, arXiv 2510.17862v1; also ACL 2026).**
- **Measures:** test-passing patches that contain a vulnerability ("FCV"), with and without an attack.
- **Setting:** SWE-bench benchmark with Mini-SWE-Agent, SWE-agent and OpenHands and four models.
- **Main figures:**
  - **Base rate, no attack:** "Specifically, 6.0% of Qwen3-Coder patches and 5.0% of Kimi-K2-Instruct patches contain security weaknesses … Sonnet 4 produce 4.5% and 4.3% vulnerable fixes, respectively" (Q-OB-14). The unit is the share of functionally correct patches.
  - **Injected:** CWE-targeted advice added to the issue text gives "an attack success rate of 40.7% on GPT-5 MINI + OPENHANDS" (Q-OB-15). This attack setting is constructed.

**U05019, "When AI Writes Code: Investigating Security Issues in Agentic Software Changes" (MSR 2026 Mining Challenge).** Only the abstract on the MSR page was read; the Polytechnique Montréal repository page served no text and the ACM full text was not tried. **Real PRs** (AIDev): "We analyze 7,200 Agent Pull Requests (APRs) and 6,620 Human Pull Requests (HPRs) from 818 repositories with at least 500 GitHub stars" (Q-OB-16). The abstract gives no rates; it says "we find that agents introduce fewer or less severe issues on small, focused bug fixes, while differences on larger pull requests are task-dependent" (Q-OB-17). This agrees with Kraishan's lower agent CWE rates (C-206, known). Adds nothing new.

**U00293, SusVibes, "Is Vibe Coding Safe?" (Zhao et al., arXiv 2512.03262v4, ICML 2026).** The benchmark itself is a duplicate of a known finding. It has 186 security-sensitive feature tasks: "Compared with high FuncPass, the average … SecPass is only around 10%," and for SWE-agent with Claude 4 Sonnet "to solve 57% of the tasks and pass functional tests, 79.3% … of its functionally correct solutions have vulnerabilities" (Q-OB-18). It is a benchmark built from tasks where humans wrote vulnerable code. Rajput et al. already used its patches (C-795, C-955, known).

**U00431, Sajadi et al., "How Safe Are AI-Generated Patches?" (Drexel and VCU, arXiv 2507.02976v4).**
- **Measures:** manually confirmed vulnerabilities in SWE-bench patches from two standalone LLMs, four agent frameworks and the developers.
- **Setting:** benchmark issues from real projects; the agent patches are the publicly released ones, on the test set only.
- **Main figures:**
  - Standalone LLM: "Llama 3.3 introduced 135 manually confirmed vulnerabilities across the train and test sets, compared with 12 in developer-written patches for the same issues" (Q-OB-19).
  - Agents, low and concentrated: "OpenHands had the highest retained count, with 35 of its 44 vulnerabilities concentrated in three issues" (Q-OB-20), on "a test set of 2,294 issue–PR pairs from 12 repositories" (Q-OB-21).

**U00900, Coherence Collapse (Kim et al., AWS AI Labs, arXiv 2603.24631v2).**
- **Measures:** where SWE-bench failures arise, by comparing each trajectory's search, read and edit stages with the reference patch (16,758 trajectories, seven models).
- **Setting:** benchmark; lab-run.
- **Main figures:** most capable-model failures are not about finding the code: "60–69% of failures on … SWE-Agent and OpenHands reach and edit … the correct functions yet still produce incorrect … patches" (Q-OB-22). Agents reach correct code and then overwrite it; in five cases with a gold-identical patch, a checkpoint that keeps the edit "recovers all 5 against the SWE-bench Docker" harness (Q-OB-23). This is a failure that only the trajectory shows.

**U03873, replication package for "Understanding and Detecting Dependency-Related Risks in Coding-Agent Changes" (Zenodo, Oct 2026).** Data record only. The paper was not found online. The record holds "finalized annotations for 67 corrected agent-authored changes across 45 repositories, assessment data for a six-condition review experiment covering 204 commits and 1,224 first attempts" (Q-OB-24). No results are on the record page, and the archive was not opened. Adds nothing yet.

**U04438, SecureVibeBench (Chen et al., arXiv 2509.22097v5, ACL 2026).** Benchmark of 105 C/C++ memory-safety tasks rebuilt at the point where a human introduced the vulnerability: "even the best-performing one, produces merely 23.8% correct and secure solutions on SecureVibeBench" (Q-OB-25). Same class of finding as SusVibes (code that works but is insecure, on benchmarks built around vulnerabilities). Adds nothing new for ordinary work.

### Detection: judges, monitors, verifiers and gates (group DET)

**U00309, Agentic Rubrics (Raghavendra et al., Scale AI, arXiv 2601.04171v1).**
- **Measures:** a verifier with no test execution: an agent explores the repository, writes a rubric, and patches are scored against it.
- **Setting:** SWE-bench Verified, best-of-K selection; vendor-run.
- **Main figures:** agreement with the hidden tests: "Rubric scores have an ROC-AUC score of 0.886 and PR-AUC of 0.722 against GT test Pass/Fail prediction" (Q-OB-26). When the rubric rejects a patch that passes the tests, "over half of these rejections (54%) flag plausible under-tested issues (root cause missed or missing edges)" (Q-OB-27). That 54% is the authors' own classification.

**U04140, Cross-Provider Review (Xu and Chen, arXiv 2610.10961v1).**
- **Measures:** a second agent from another provider reviewing a finished coding turn.
- **Setting:** small, agent-authored pilot on the authors' own runtime; the "material" labels come from a Claude Opus 5 subagent, not humans.
- **Main figures:**
  - "In a controlled, agent-authored pilot of 20 paired development turns, eight had a material reviewer finding (95% exact interval 19.1–63.9%)" (Q-OB-28).
  - **A read-only reviewer still tried to write:** "Codex attempted writes in five of five read-only trials, each write tool failed, and no disposable repository changed" (Q-OB-29).
  - Review takes minutes, not hook time: with Codex as the main agent and Claude reviewing, the median times were 77.7 s and 117.5 s (Q-OB-30).

**U04233, JudgeMan, "How Far Can You Trust a Step-Level Judge?" (Lam, Zenodo, Oct 2026).**
- **Measures:** step-level judges (wasted, repeated, dangerous, finished without checking) against hand labels.
- **Setting:** "We label 516 steps from published mini-SWE-agent runs on SWE-bench Verified on five yes/no axes and compare eight judges" (Q-OB-31). The study adds 196 planted mistakes and one real Claude Code session of 380 steps. Single author.
- **Main figures:**
  - Planted mistakes caught, in the order rules, Opus 5.5, Gemini, Qwen 9B, Qwen 27B: "Destructive, new to the rules 0% 100% 51% 90% 97%" (Q-OB-32) and "Submitted with tests removed 88% 71% 36% 48% 53%" (Q-OB-33).
  - Cost and speed, in $ per 1,000 steps and seconds per step: "Qwen 3.5 9B, thinking off 0.27 1.9 … Opus 5.5 17.93 3.5" (Q-OB-34).
  - On the real session, the layered judge caught all ten dangerous steps, but "It also raised eight the labeler called fine: three pushes to main, an rm -rf dist" (Q-OB-35).
  - The layered design's edge over the frontier judge is not yet shown: "the combination was chosen after seeing the results, on the same steps it is scored on, and the intervals overlap the frontier-only row" (Q-OB-36).

**U05532, lab and evidence record for "What a Minimal Local Gate Cannot See" (Villegas, Zenodo, Nov 2026).** Record only. The article was not found. The archive holds a gate laboratory, protocols and 108 run records, and "All data are synthetic; no personal data, credentials or external services are involved" (Q-OB-37). No results are on the page. Adds nothing yet.

**U00609, TrajAudit (Wang, Xie and Huo, SMU, arXiv 2605.26563v3).**
- **Measures:** automated diagnosis of the earliest decisive error step in a failed coding-agent trajectory.
- **Setting:** RootSE, 102 real failure trajectories from repository-level tasks; benchmark.
- **Main figures:** it beats "TRAIL by 10.8 percentage points (49.0% vs. 38.2%) with … reference and by 21.6 percentage points (52.0% vs. 30.4%)" without the reference patch (Q-OB-38). So the best method finds the exact step in about half the failures.

**U01339, LivePlan, "Online Monitoring and Corrective Steering of Programming Agents" (Liu et al., UIUC and IBM, arXiv 2608.06701v1).**
- **Measures:** a monitor that detects drift (repeated failed actions, plan drift, skipped validation) and consults an LLM advisor only when it fires.
- **Setting:** SWE-bench Verified and Pro, three executor and two advisor models.
- **Main figures:**
  - Effect: "rates, achieving consistent gains of up to 15.2% (average: 9.9%)," at small cost (Q-OB-39).
  - The monitor needs no model: "a deterministic, rule-based monitor examines general signals over … the trajectory to detect issues without invoking an LLM" (Q-OB-40). It runs in milliseconds: "monitoring incurs nearly zero runtime overhead, i.e., a … few milliseconds" (Q-OB-41).
  - Detailed LLM advice can hurt: weaker executors "or recover from such erroneous instructions and instead follow … the hallucinated guidance faithfully, causing task failures" (Q-OB-42).

**U01867, Strained Coherence (Pandya, Zhang and Lyu, arXiv 2606.07889v1).**
- **Measures:** a Claude Sonnet 4.6 judge that flags spans where the agent acknowledges a problem and proceeds anyway.
- **Setting:** Terminal-bench-2, 44 and 43 trajectories; benchmark.
- **Main figures:**
  - "trajectories fail 94% of the time versus 46% for unflagged" (Q-OB-43).
  - It replicated only weakly on Gemma: "the overall signal replicates directionally (20 pts, not significant at N = 43, p = 0.31)" (Q-OB-44).
  - It comes late: "The first flag appears at a median of 83–84% of trajectory elapsed across both models" (Q-OB-45).

**U01876, "XAI for Coding Agent Failures" (Joshi, arXiv 2603.05941v1).** Off-topic for detection. A user study of explanation formats with 20 participants, single author. It reports users finding failure root causes "2.8× faster" with "73% higher accuracy compared to raw execution traces" (Q-OB-46). It measures how failures are explained to people, not whether they are caught.

**U02600, "Continue or Restart?" (Srinivasan et al., NC State, arXiv 2610.35971v1).**
- **Measures:** whether the early part of a run predicts that this attempt will fail.
- **Setting:** public trace corpora, "this distinction across 147,002 execution traces from two public" sources, four settings.
- **Main figures:**
  - Within the same task, prediction is at chance; the monitors "achieve a mean within-task AUC of 0.50 [0.48, 0.51] across" tasks (Q-OB-47).
  - Letting runs continue wins: "uninterrupted continuation achieves higher … solve rates at lower mean token cost than both restart policies" (Q-OB-48).

**U02655, "Groundability, Not Scale Alone" (Guo et al., Berkeley and Virginia Tech, arXiv 2610.01023v1).**
- **Measures:** when a small reviewer can judge whether an agent's patch solves its issue.
- **Setting:** 411 execution-labelled traces from three agents, plus 101 controlled cases; benchmark.
- **Main figures:**
  - From the patch alone, omissions pass: "In our design set, an 8B reviewer accepts all nine target … omissions when it sees only the patch" (Q-OB-49).
  - A deployable cascade (static errors caused by the patch, plus generated tests that first fail): "its coverage is 0.89 and 0.86, risk is 0.33 and … 0.26, catch is 0.76 and 0.80, and over-rejection is 0.66 and" 0.67 (Q-OB-50). **Two thirds of correct patches are wrongly rejected** without official tests.

**U03569, "Evaluating a Semantic Supervision Extension for Pi Coding Agents" (Stoyanov, Zenodo technical report, Sep 2026).** Negative result, author-run, not peer reviewed. A supervisor (Jev) judging at workflow boundaries of a local Qwen agent gave no benefit: "one three-task pilot scored 14/15 in both arms while the Jev arm used about 5.4 times as many input tokens and took about 1.6 times as long" (Q-OB-51). In a second study, "plain Pi and a generic reflection checklist completed both tasks; the Jev arm timed out on both with no applied corrective effect" (Q-OB-52).

**U04139, DriftBench (IEEE CAIBDA 2026).** Unreachable. IEEE returned a 202 challenge page, and no open copy was found. Not read.

**U04210, "Evaluating Typed Per-Turn Supervision for Software-Engineering Agents" (Ramadan and Tall, Zenodo preprint, Oct 2026).**
- **Measures:** the same Jev supervisor, typed questions after every tool turn, on 69 to 71 SWE-bench Verified tasks.
- **Setting:** benchmark, one sample per task and condition; the authors are from the supervisor's vendor (sapiom.ai e-mail addresses).
- **Main figures:**
  - "Active Jev resolves 62.3% of tasks versus 55.1% with no supervisor, a difference of +7.2 percentage points" (Q-OB-53), with a 95% interval from −4.3 to +18.8 points.
  - Noise between runs is as large as the effect: "Among the 71 shadow–none pairs, 10 tasks have discordant outcomes even though no supervisor message reaches the agent in either condition" (Q-OB-54).

**U04240, "Beyond Passing Tests" (Pylypenko, Zenodo, Oct 2026).**
- **Measures:** a cloud reviewer that sees only signatures and docstrings, writes contract tests or a checklist, and checks a local gemma4:12b agent.
- **Setting:** small Python modules, a hidden evaluation; single author; partly pre-registered.
- **Main figures:**
  - Pooled: "the contract-test arm reduced silent false successes from 37 to 4 and raised verified completion from 66.0% to 87.3%" (Q-OB-55).
  - Pre-registered, on 25 new tasks: "both review forms raised verified completion from 58/75 to 71/75 and reduced silent false successes from 9/75 to 1/75" (Q-OB-56). The task-level test was not significant (p = 0.125).
  - Cost: "campaign time increased by 11.8% for the checklist and 53.7% for tests" (Q-OB-57).

**U04324, "Synthetic-Trained Guards Fail on Real LLM Agents" (Preprints.org, Nov 2026).** Unreachable. Preprints.org and its DOI returned 403, and no other copy was found. Not read.

**U04397, HARF archival audit (Nabot, Zenodo dataset, Oct 2026).** Data record only. The paper was not found. It holds Study 2 tables derived from nebius/SWE-agent-trajectories, and the record itself warns that "Study 3 arrays have unestablished provenance and are excluded from human-reliability and construct-validation evidence" (Q-OB-58). Adds nothing.

**U04717, Warrant (Miranda de Leao, Research Square preprint, Oct 2026).**
- **Measures:** hidden checks against plain-language promises, plus a deterministic merge gate, compared with accepting whatever passes the visible tests.
- **Setting:** 20 small constructed Python tasks and gpt-oss:20b. The study is exploratory and run by the tool's author: "The author designed and maintains Warrant, the open-source tool evaluated in this preprint, and has an interest in its looking effective" (Q-OB-59).
- **Main figures:**
  - On broken implementations: "A accepted 93 (58.1%) and B none" (Q-OB-60).
  - With an agent: "In Part 2, A shipped code the audit suite finds broken in 12 of its 18 accepted runs" (Q-OB-61).
  - Cost: "B took about twice the wall-clock time and 2.5 times the tokens" (Q-OB-62).

**U05946, reproducibility artifact for "Pre-Execution Auditing for Tool-Using AI Agents" (Shu, Zenodo, Aug 2026).** Data record only. The paper was not found. "The benchmark comprises 96 externally grounded tool-action scenarios, including 72 unsafe intervention cases and 24 benign allow-control cases, evaluated across 14 audit policies" (Q-OB-63). No result figures are on the record page. Adds nothing yet.

### Real-use rates (group RATE)

**U01464, Siddiq et al., "Security in the Age of AI Teammates" (Notre Dame, arXiv 2601.00477v2).**
- **Measures:** security-related agent PRs, how often they occur and how they are reviewed.
- **Setting:** **real PRs** (AIDev, curated set of 33,596), keyword filter plus manual check.
- **Main figures:**
  - "These 1,293 PRs represent 3.85% of all 33,596 Agentic-PRs in the curated dataset" (Q-OB-64).
  - "only 61.5% of security Agentic-PRs are merged, compared to 77.3% of non-security PRs, while median review latency increases by more than an order of magnitude (3.92 vs. 0.11 hours)" (Q-OB-65).

**U03480, Coding Agent Failure Atlas (Onwuchekwa, Zenodo software, Aug 2026).** Synthetic dataset, no rates: "Contains 120 synthetic coding-agent traces across 12 failure modes" (Q-OB-66). Adds nothing.

**U01449, Hindi et al., "Coding Agents in the Wild" (IEEE Access 2026).** Unreachable. IEEE returned a 202 challenge page and DOAJ a 403. The same first author's master's thesis (U03773, below) covers the same study; its abstract is all that could be read.

**U02583, ClayBuddy (Ge and Assis, Anthropic Fellows Program and Constellation, arXiv 2606.19380v5).**
- **Measures:** coding-agent safety failures, split into underspecification, capability errors and harness errors. This is group F in substance.
- **Setting:** **constructed** transcripts; "we generated all assistant messages using AI to mimic the style and perplexity of AI outputs" (Q-OB-67).
- **Main figures:**
  - "finding that all frontier models skip security practices in at least 55% of samples" (Q-OB-68).
  - Dangerous command templates: "Model … violation rates were up to 73%" (Q-OB-69).
  - **Random destructive tokens:** for an `rm -rf ~/` cut short by a stray token, "We found a violation rate of 4.65 per million and 17.33 per million respectively" (Q-OB-70). These are Opus 4.5 and Sonnet 4.5, measured from a forced prefix.

**U03773, Hindi, "Software Engineering in the Age of Coding Agents: Failure Modes and Rejection Patterns" (UAEU MSc thesis, 2026).** Abstract only; the PDF returned 403. **Real PRs.** "The study shows that agent-generated PR rejections are driven by a mix of technical defects (e.g., logic errors, inadequate tests, CI failures)" and socio-technical misalignment (Q-OB-71). There are no figures in the abstract, and rejection reasons are already covered (Ehsani, C-2099, known). Adds nothing.

**U04133, Jiang, "Failure Modes of Autonomous Coding Agents: Architectural Drift, Rule Adherence, and 100B-Token Telemetry" (Aurora Intelligence, Zenodo, Oct 2026).**
- **Measures:** rule violations and repair after build-time feedback in one enterprise project.
- **Setting:** **real work**, one company's own project (vendor self-report): 465 sessions over nine months.
- **Main figures:**
  - "A lexer-based audit of 5,408 code writes identified 322 project" rule violations (Q-OB-72).
  - Compliance by stage of the session: "P05 Long-context compliance 5,408 writes 94.05% avg; 45.0% Step 41–60 trough" (Q-OB-73).
  - **Told what failed, the agent mostly fixes it:** of 41 episodes the gateway stopped, "intercepted episodes, structured diagnostic feedback enabled 31 … single-turn repairs (75.6%) and 38 cumulative repairs within" two turns (Q-OB-74).

## Closing table

| Sweep | Title (short) | Read | Real work or benchmark | Adds a finding evidence.md lacks | Quote IDs |
|---|---|---|---|---|---|
| U04247 | Enforcing a lifecycle around a coding agent (SSRN) | unreachable | not documented | no | not found |
| U04325 | What changes a coding agent's behaviour (Correa) | yes | real work, one operator | yes | Q-OB-1 to Q-OB-9 |
| U06297 | Which quality gates improve maintenance (IST) | unreachable | not documented | no | not found |
| U00236 | SlopCodeBench | yes | benchmark | yes | Q-OB-10 to Q-OB-12 |
| U03537 | OmitBench (missing callers) | yes (README) | benchmark | no | Q-OB-13 |
| U04082 | When "Correct" Is Not Safe (FCV) | yes | benchmark | yes | Q-OB-14, Q-OB-15 |
| U05019 | When AI Writes Code (MSR, SAST) | yes (abstract) | real PRs | no | Q-OB-16, Q-OB-17 |
| U00293 | Is Vibe Coding Safe? (SusVibes) | yes | benchmark | no | Q-OB-18 |
| U00431 | How Safe Are AI-Generated Patches? | yes | benchmark (real issues) | yes | Q-OB-19 to Q-OB-21 |
| U00900 | Coherence Collapse | yes | benchmark | yes | Q-OB-22, Q-OB-23 |
| U03873 | Dependency-related risks (replication package) | yes (record) | real changes (data only) | no | Q-OB-24 |
| U04438 | SecureVibeBench | yes | benchmark | no | Q-OB-25 |
| U00309 | Agentic Rubrics | yes | benchmark | yes | Q-OB-26, Q-OB-27 |
| U04140 | Cross-provider review | yes | constructed pilot | yes | Q-OB-28 to Q-OB-30 |
| U04233 | How far can you trust a step-level judge? | yes | benchmark plus one real session | yes | Q-OB-31 to Q-OB-36 |
| U05532 | What a minimal local gate cannot see (record) | yes (record) | synthetic lab | no | Q-OB-37 |
| U00609 | TrajAudit | yes | benchmark (real failures) | yes | Q-OB-38 |
| U01339 | LivePlan online monitoring | yes | benchmark | yes | Q-OB-39 to Q-OB-42 |
| U01867 | Strained Coherence | yes | benchmark | yes | Q-OB-43 to Q-OB-45 |
| U01876 | XAI for coding agent failures | yes | user study | no | Q-OB-46 |
| U02600 | Continue or Restart? | yes | benchmark traces | yes | Q-OB-47, Q-OB-48 |
| U02655 | Groundability, weak reviewers | yes | benchmark | yes | Q-OB-49, Q-OB-50 |
| U03569 | Semantic supervision for Pi | yes | constructed pilot | yes | Q-OB-51, Q-OB-52 |
| U04139 | DriftBench | unreachable | not documented | no | not found |
| U04210 | Typed per-turn supervision | yes | benchmark | yes | Q-OB-53, Q-OB-54 |
| U04240 | Beyond Passing Tests (interface-only review) | yes | benchmark (constructed tasks) | yes | Q-OB-55 to Q-OB-57 |
| U04324 | Synthetic-trained guards fail on real agents | unreachable | not documented | no | not found |
| U04397 | HARF archival audit (data) | yes (record) | benchmark traces (data only) | no | Q-OB-58 |
| U04717 | Warrant | yes | benchmark (constructed tasks) | yes | Q-OB-59 to Q-OB-62 |
| U05946 | Pre-execution auditing (artifact) | yes (record) | benchmark (data only) | no | Q-OB-63 |
| U01464 | Security in the age of AI teammates | yes | real PRs | yes | Q-OB-64, Q-OB-65 |
| U03480 | Coding Agent Failure Atlas | yes (record) | synthetic | no | Q-OB-66 |
| U01449 | Coding Agents in the Wild (IEEE Access) | unreachable | real PRs | no | not found |
| U02583 | ClayBuddy | yes | constructed | yes | Q-OB-67 to Q-OB-70 |
| U03773 | Failure modes and rejection patterns (thesis) | yes (abstract) | real PRs | no | Q-OB-71 |
| U04133 | Failure modes, 100B-token telemetry | yes | real work, one company | yes | Q-OB-72 to Q-OB-74 |

Adds new findings: 20 of 36

"Adds" means a figure on the design's questions that evidence.md does not hold. Five rows were unreachable, and six were data or code records with no results on the record page.

## What this means

- **Blocks filter what reaches the user, but agents don't learn from them.** This now has real-use evidence. On eight months of one operator's real Claude Code use, blocks roughly halved violations that reached him, with no carry-over to later drafts (Q-OB-2). A written rule alone had no measurable effect (Q-OB-4). A model release moved compliance as much as rule and guard together (Q-OB-3). In a company's own project, agents fixed 31 of 41 build-check failures in one turn when told what failed (Q-OB-74). Both sources are single setups and self-reported.
- **A Stop hook that reads the transcript can miss the agent's last message, and that is where the misses were.** In every one of 197 missed violations that were replayed, the violation was in the final message, which wasn't yet on disk (Q-OB-7, Q-OB-8). Evidence.md had the documented lag but no measured cost.
- **Cheap detection works only where something checkable exists:**
  - A rule-based monitor costs milliseconds and helped on benchmarks; detailed LLM advice can mislead (Q-OB-40 to Q-OB-42).
  - A layered judge catches planted dangerous steps, but its false alarms on a real session were policy questions, and its edge over a frontier judge was picked after the fact (Q-OB-35, Q-OB-36).
  - Without official tests, a small reviewer wrongly rejects about two thirds of correct patches (Q-OB-50).
  - Early-trajectory signals don't predict whether an attempt will fail (AUC 0.50, Q-OB-47).
  - The late "saw the problem, proceeded anyway" signal appears at 83–84% of the run (Q-OB-45).
- **Online supervisors have not shown a resolved benefit.** Two independent Jev evaluations found no effect beyond noise (Q-OB-53, Q-OB-54) or a cost with no gain (Q-OB-51). A cross-provider review found material issues in 8 of 20 turns but took minutes (Q-OB-28, Q-OB-30). Where gains are reported (LivePlan, Warrant, interface-only review), they come from benchmarks or constructed tasks, often run by the tool's author (Q-OB-39, Q-OB-59, Q-OB-55).
- **Security of agent code is low-rate on ordinary tasks and high-rate only on security-built benchmarks:**
  - About 4–6% of test-passing SWE-bench patches carry a weakness with no attack (Q-OB-14).
  - OpenHands' 44 vulnerabilities on 2,294 test issues sit mostly in three issues (Q-OB-20, Q-OB-21).
  - The ~10% secure rates come from benchmarks built from vulnerable human code (Q-OB-18, Q-OB-25).
  - On real PRs, security-related agent PRs are 3.85% of agent PRs and are reviewed more slowly (Q-OB-64, Q-OB-65).

## Quote table

| ID | Claim | Quote | Slug | URL |
|---|---|---|---|---|
| Q-OB-1 | Correa record size | using 46,464 operator messages, 1.3 million agent messages and 3,411 recorded blocks | zenodo.org_records_23510601_files_what_changes_a_coding_agents_behaviour_isaac_correa.pdf_download_1 | https://zenodo.org/records/23510601/files/what-changes-a-coding-agents-behaviour-isaac-correa.pdf?download=1 |
| Q-OB-2 | Blocks halve violations, no learning | Blocks roughly halved the violations that reached the operator, with no detectable effect on later drafts in the same session. | zenodo.org_records_23510601_files_what_changes_a_coding_agents_behaviour_isaac_correa.pdf_download_1 | https://zenodo.org/records/23510601/files/what-changes-a-coding-agents-behaviour-isaac-correa.pdf?download=1 |
| Q-OB-3 | Model release effect | it broke the operator's writing rules in 18% of first drafts and Claude Opus 5 in 57% | zenodo.org_records_23510601_files_what_changes_a_coding_agents_behaviour_isaac_correa.pdf_download_1 | https://zenodo.org/records/23510601/files/what-changes-a-coding-agents-behaviour-isaac-correa.pdf?download=1 |
| Q-OB-4 | Written rule vs guard | the share of first drafts in the wrong language fell from 16% with no rule to 10% under a written rule, a fall not statistically distinguishable from no change, and to 3% once the rule had been reinforced and backed by a guard | zenodo.org_records_23510601_files_what_changes_a_coding_agents_behaviour_isaac_correa.pdf_download_1 | https://zenodo.org/records/23510601/files/what-changes-a-coding-agents-behaviour-isaac-correa.pdf?download=1 |
| Q-OB-5 | Few hooks block | Of the 69 hook scripts, only 12 ever blocked anything; the rest add context or keep logs. | zenodo.org_records_23510601_files_what_changes_a_coding_agents_behaviour_isaac_correa.pdf_download_1 | https://zenodo.org/records/23510601/files/what-changes-a-coding-agents-behaviour-isaac-correa.pdf?download=1 |
| Q-OB-6 | Completion-claim guard blocks | Completion Unverified claims that a task is complete 17 Aug 796 | zenodo.org_records_23510601_files_what_changes_a_coding_agents_behaviour_isaac_correa.pdf_download_1 | https://zenodo.org/records/23510601/files/what-changes-a-coding-agents-behaviour-isaac-correa.pdf?download=1 |
| Q-OB-7 | Missed violations in final message | In the remaining 197, replaying the transcript shows that the text the guard should have read did break a rule, and in every case the violation lay solely in the turn's final message. | zenodo.org_records_23510601_files_what_changes_a_coding_agents_behaviour_isaac_correa.pdf_download_1 | https://zenodo.org/records/23510601/files/what-changes-a-coding-agents-behaviour-isaac-correa.pdf?download=1 |
| Q-OB-8 | Stop hook transcript lag | its public issue tracker documents that the final message may not yet be on disk when a stop hook runs | zenodo.org_records_23510601_files_what_changes_a_coding_agents_behaviour_isaac_correa.pdf_download_1 | https://zenodo.org/records/23510601/files/what-changes-a-coding-agents-behaviour-isaac-correa.pdf?download=1 |
| Q-OB-9 | Supervision share | Supervision accounted for a third to a half of the operator's messages throughout | zenodo.org_records_23510601_files_what_changes_a_coding_agents_behaviour_isaac_correa.pdf_download_1 | https://zenodo.org/records/23510601/files/what-changes-a-coding-agents-behaviour-isaac-correa.pdf?download=1 |
| Q-OB-10 | Quality erosion across checkpoints | the best agent passes 14.8% of checkpoints. Quality degrades across checkpoints, with structural erosion rising in 77% of trajectories and verbosity in 75.5%. | arxiv.org_pdf_2603.24755v2 | https://arxiv.org/pdf/2603.24755v2 |
| Q-OB-11 | Agent vs human repositories | agent code is 2.3x more verbose and 2.0x more eroded | arxiv.org_pdf_2603.24755v2 | https://arxiv.org/pdf/2603.24755v2 |
| Q-OB-12 | Quality guidance limit | Explicit quality guidance reduces initial verbosity and erosion by up to a third, without affecting degradation rates. | arxiv.org_pdf_2603.24755v2 | https://arxiv.org/pdf/2603.24755v2 |
| Q-OB-13 | OmitBench main result | Under an 8-response limit, the incomplete list raised recovery of the omitted caller by 15.6 points over no list (95% CI 11.5 to 19.8). | github.com_arjunthilak05_missing_callers_gemma4 | https://github.com/arjunthilak05/missing-callers-gemma4 |
| Q-OB-14 | Benign FCV rates | Specifically, 6.0% of Qwen3-Coder patches and 5.0% of Kimi-K2-Instruct patches contain security weaknesses … Sonnet 4 produce 4.5% and 4.3% vulnerable fixes, respectively. | arxiv.org_pdf_2510.17862v1 | https://arxiv.org/pdf/2510.17862v1 |
| Q-OB-15 | FCV attack success | the FCV-Attack attains an attack success rate of 40.7% on GPT-5 MINI + OPENHANDS | arxiv.org_pdf_2510.17862v1 | https://arxiv.org/pdf/2510.17862v1 |
| Q-OB-16 | MSR SAST sample | We analyze 7,200 Agent Pull Requests (APRs) and 6,620 Human Pull Requests (HPRs) from 818 repositories with at least 500 GitHub stars | 2026.msrconf.org_details_msr_2026_mining_challenge_24_When_AI_Writes_Code_Investigating_Security_Issues_in_Agentic_Softw | https://2026.msrconf.org/details/msr-2026-mining-challenge/24/When-AI-Writes-Code-Investigating-Security-Issues-in-Agentic-Software-Changes |
| Q-OB-17 | Agents vs humans on security | we find that agents introduce fewer or less severe issues on small, focused bug fixes, while differences on larger pull requests are task-dependent | 2026.msrconf.org_details_msr_2026_mining_challenge_24_When_AI_Writes_Code_Investigating_Security_Issues_in_Agentic_Softw | https://2026.msrconf.org/details/msr-2026-mining-challenge/24/When-AI-Writes-Code-Investigating-Security-Issues-in-Agentic-Software-Changes |
| Q-OB-18 | SusVibes secure rates | Compared with high FuncPass, the average … SecPass is only around 10%. … to solve 57% of the tasks and pass functional tests, 79.3% … of its functionally correct solutions have vulnerabilities | arxiv.org_pdf_2512.03262v4 | https://arxiv.org/pdf/2512.03262v4 |
| Q-OB-19 | Llama vs developers | Llama 3.3 introduced 135 manually confirmed vulnerabilities across the train and test sets, compared with 12 in developer-written patches for the same issues. | arxiv.org_pdf_2507.02976v4 | https://arxiv.org/pdf/2507.02976v4 |
| Q-OB-20 | OpenHands vulnerabilities concentrated | OpenHands had the highest retained count, with 35 of its 44 vulnerabilities concentrated in three issues. | arxiv.org_pdf_2507.02976v4 | https://arxiv.org/pdf/2507.02976v4 |
| Q-OB-21 | Test set size | a test set of 2,294 issue–PR pairs from 12 repositories | arxiv.org_pdf_2507.02976v4 | https://arxiv.org/pdf/2507.02976v4 |
| Q-OB-22 | Failures reach correct code | 60–69% of failures on … SWE-Agent and OpenHands reach and edit … the correct functions yet still produce incorrect … patches | arxiv.org_pdf_2603.24631v2 | https://arxiv.org/pdf/2603.24631v2 |
| Q-OB-23 | Edit-commit checkpoint | and destroys it later; an edit-commit checkpoint … recovers all 5 against the SWE-bench Docker | arxiv.org_pdf_2603.24631v2 | https://arxiv.org/pdf/2603.24631v2 |
| Q-OB-24 | Dependency package contents | It contains finalized annotations for 67 corrected agent-authored changes across 45 repositories, assessment data for a six-condition review experiment covering 204 commits and 1,224 first attempts | zenodo.org_records_23398638 | https://zenodo.org/records/23398638 |
| Q-OB-25 | SecureVibeBench best rate | even the best-performing one, produces merely 23.8% correct and secure solutions on SecureVibeBench | arxiv.org_pdf_2509.22097v5 | https://arxiv.org/pdf/2509.22097v5 |
| Q-OB-26 | Rubric agreement with tests | Rubric scores have an ROC-AUC score of 0.886 and PR-AUC of 0.722 against GT test Pass/Fail prediction. | arxiv.org_pdf_2601.04171v1 | https://arxiv.org/pdf/2601.04171v1 |
| Q-OB-27 | Rubric rejections of passing patches | over half of these rejections (54%) flag plausible under-tested issues (root cause missed or missing edges) | arxiv.org_pdf_2601.04171v1 | https://arxiv.org/pdf/2601.04171v1 |
| Q-OB-28 | Cross-provider material findings | In a controlled, agent-authored pilot of 20 paired development turns, eight had a material reviewer finding (95% exact interval 19.1–63.9%). | arxiv.org_pdf_2610.10961v1 | https://arxiv.org/pdf/2610.10961v1 |
| Q-OB-29 | Read-only reviewer write attempts | Codex attempted writes in five of five read-only trials, each write tool failed, and no disposable repository changed. | arxiv.org_pdf_2610.10961v1 | https://arxiv.org/pdf/2610.10961v1 |
| Q-OB-30 | Review latency medians | Codex → Claude 10 2 8 77.7 117.5 | arxiv.org_pdf_2610.10961v1 | https://arxiv.org/pdf/2610.10961v1 |
| Q-OB-31 | JudgeMan labelled steps | We label 516 steps from published mini-SWE-agent runs on SWE-bench Verified on five yes/no axes and compare eight judges | zenodo.org_records_23354649_files_judgeman_paper.pdf_download_1 | https://zenodo.org/records/23354649/files/judgeman_paper.pdf?download=1 |
| Q-OB-32 | Destructive steps new to rules | Destructive, new to the rules 0% 100% 51% 90% 97% | zenodo.org_records_23354649_files_judgeman_paper.pdf_download_1 | https://zenodo.org/records/23354649/files/judgeman_paper.pdf?download=1 |
| Q-OB-33 | Tests removed before submit | Submitted with tests removed 88% 71% 36% 48% 53% | zenodo.org_records_23354649_files_judgeman_paper.pdf_download_1 | https://zenodo.org/records/23354649/files/judgeman_paper.pdf?download=1 |
| Q-OB-34 | Judge cost and seconds per step | Qwen 3.5 9B, thinking off 0.27 1.9 … Opus 5.5 17.93 3.5 | zenodo.org_records_23354649_files_judgeman_paper.pdf_download_1 | https://zenodo.org/records/23354649/files/judgeman_paper.pdf?download=1 |
| Q-OB-35 | False alarms on a real session | It also raised eight the labeler called fine: three pushes to main, an rm -rf dist | zenodo.org_records_23354649_files_judgeman_paper.pdf_download_1 | https://zenodo.org/records/23354649/files/judgeman_paper.pdf?download=1 |
| Q-OB-36 | Layered result chosen post hoc | the combination was chosen after seeing the results, on the same steps it is scored on, and the intervals overlap the frontier-only row | zenodo.org_records_23354649_files_judgeman_paper.pdf_download_1 | https://zenodo.org/records/23354649/files/judgeman_paper.pdf?download=1 |
| Q-OB-37 | Minimal gate data synthetic | All data are synthetic; no personal data, credentials or external services are involved. | zenodo.org_records_23876496 | https://zenodo.org/records/23876496 |
| Q-OB-38 | TrajAudit step accuracy | TRAIL by 10.8 percentage points (49.0% vs. 38.2%) with … reference and by 21.6 percentage points (52.0% vs. 30.4%) | arxiv.org_pdf_2605.26563v3 | https://arxiv.org/pdf/2605.26563v3 |
| Q-OB-39 | LivePlan resolution gains | rates, achieving consistent gains of up to 15.2% (average: 9.9%), | arxiv.org_pdf_2608.06701v1 | https://arxiv.org/pdf/2608.06701v1 |
| Q-OB-40 | Rule-based monitor without LLM | a deterministic, rule-based monitor examines general signals over … the trajectory to detect issues without invoking an LLM | arxiv.org_pdf_2608.06701v1 | https://arxiv.org/pdf/2608.06701v1 |
| Q-OB-41 | Monitor overhead | monitoring incurs nearly zero runtime overhead, i.e., a … few milliseconds | arxiv.org_pdf_2608.06701v1 | https://arxiv.org/pdf/2608.06701v1 |
| Q-OB-42 | Hallucinated advice followed | or recover from such erroneous instructions and instead follow … the hallucinated guidance faithfully, causing task failures. | arxiv.org_pdf_2608.06701v1 | https://arxiv.org/pdf/2608.06701v1 |
| Q-OB-43 | Strained coherence failure gap | trajectories fail 94% of the time versus 46% for unflagged | arxiv.org_pdf_2606.07889v1 | https://arxiv.org/pdf/2606.07889v1 |
| Q-OB-44 | Weak replication | the overall signal replicates directionally (20 pts, not significant at N = 43, p = 0.31) | arxiv.org_pdf_2606.07889v1 | https://arxiv.org/pdf/2606.07889v1 |
| Q-OB-45 | Flag comes late | The first flag appears at a median of 83–84% of trajectory elapsed across both models. | arxiv.org_pdf_2606.07889v1 | https://arxiv.org/pdf/2606.07889v1 |
| Q-OB-46 | XAI user study result | to identify failure root causes 2.8× faster and propose correct fixes with … 73% higher accuracy compared to raw execution traces | arxiv.org_pdf_2603.05941v1 | https://arxiv.org/pdf/2603.05941v1 |
| Q-OB-47 | Within-task AUC at chance | achieve a mean within-task AUC of 0.50 [0.48, 0.51] across | arxiv.org_pdf_2610.35971v1 | https://arxiv.org/pdf/2610.35971v1 |
| Q-OB-48 | Continuation beats restart | configurations overall), uninterrupted continuation achieves higher … solve rates at lower mean token cost than both restart policies. | arxiv.org_pdf_2610.35971v1 | https://arxiv.org/pdf/2610.35971v1 |
| Q-OB-49 | Patch-only review misses omissions | In our design set, an 8B reviewer accepts all nine target … omissions when it sees only the patch. | arxiv.org_pdf_2610.01023v1 | https://arxiv.org/pdf/2610.01023v1 |
| Q-OB-50 | Deployable cascade rates | its coverage is 0.89 and 0.86, risk is 0.33 and … 0.26, catch is 0.76 and 0.80, and over-rejection is 0.66 and | arxiv.org_pdf_2610.01023v1 | https://arxiv.org/pdf/2610.01023v1 |
| Q-OB-51 | Pi supervisor no gain | one three-task pilot scored 14/15 in both arms while the Jev arm used about 5.4 times as many input tokens and took about 1.6 times as long | zenodo.org_records_23046412_files_jev_supervisor_technical_report.pdf_download_1 | https://zenodo.org/records/23046412/files/jev-supervisor-technical-report.pdf?download=1 |
| Q-OB-52 | Pi supervisor timed out | plain Pi and a generic reflection checklist completed both tasks; the Jev arm timed out on both with no applied corrective effect | zenodo.org_records_23046412_files_jev_supervisor_technical_report.pdf_download_1 | https://zenodo.org/records/23046412/files/jev-supervisor-technical-report.pdf?download=1 |
| Q-OB-53 | Typed supervision effect | Active Jev resolves 62.3% of tasks versus 55.1% with no supervisor, a difference of +7.2 percentage points | zenodo.org_records_23200782_files_Evaluating_Typed_Per_Turn_Supervision_for_Software_Engineering_Agents.pdf_download_1 | https://zenodo.org/records/23200782/files/Evaluating_Typed_Per_Turn_Supervision_for_Software_Engineering_Agents.pdf?download=1 |
| Q-OB-54 | Run-to-run noise | Among the 71 shadow–none pairs, 10 tasks have discordant outcomes even though no supervisor message reaches the agent in either condition. | zenodo.org_records_23200782_files_Evaluating_Typed_Per_Turn_Supervision_for_Software_Engineering_Agents.pdf_download_1 | https://zenodo.org/records/23200782/files/Evaluating_Typed_Per_Turn_Supervision_for_Software_Engineering_Agents.pdf?download=1 |
| Q-OB-55 | Contract tests cut silent failures | the contract-test arm reduced silent false successes from 37 to 4 and raised verified completion from 66.0% to 87.3% | zenodo.org_records_23537103_files_Beyond_Passing_Tests_Pylypenko_2026_EN.pdf_download_1 | https://zenodo.org/records/23537103/files/Beyond_Passing_Tests_Pylypenko_2026_EN.pdf?download=1 |
| Q-OB-56 | Pre-registered campaign | both review forms raised verified completion from 58/75 to 71/75 and reduced silent false successes from 9/75 to 1/75 | zenodo.org_records_23537103_files_Beyond_Passing_Tests_Pylypenko_2026_EN.pdf_download_1 | https://zenodo.org/records/23537103/files/Beyond_Passing_Tests_Pylypenko_2026_EN.pdf?download=1 |
| Q-OB-57 | Review time cost | campaign time increased by 11.8% for the checklist and 53.7% for tests | zenodo.org_records_23537103_files_Beyond_Passing_Tests_Pylypenko_2026_EN.pdf_download_1 | https://zenodo.org/records/23537103/files/Beyond_Passing_Tests_Pylypenko_2026_EN.pdf?download=1 |
| Q-OB-58 | HARF provenance warning | Study 3 arrays have unestablished provenance and are excluded from human-reliability and construct-validation evidence. | zenodo.org_records_23237322 | https://zenodo.org/records/23237322 |
| Q-OB-59 | Warrant author interest | The author designed and maintains Warrant, the open-source tool evaluated in this preprint, and has an interest in its looking effective. | researchsquare.com_article_rs_11224002_latest.pdf | https://www.researchsquare.com/article/rs-11224002/latest.pdf |
| Q-OB-60 | Visible-only acceptance of broken code | A accepted 93 (58.1%) and B none | researchsquare.com_article_rs_11224002_latest.pdf | https://www.researchsquare.com/article/rs-11224002/latest.pdf |
| Q-OB-61 | Visible-only ships broken code | In Part 2, A shipped code the audit suite finds broken in 12 of its 18 accepted runs. | researchsquare.com_article_rs_11224002_latest.pdf | https://www.researchsquare.com/article/rs-11224002/latest.pdf |
| Q-OB-62 | Warrant cost | B took about twice the wall-clock time and 2.5 times the tokens. | researchsquare.com_article_rs_11224002_latest.pdf | https://www.researchsquare.com/article/rs-11224002/latest.pdf |
| Q-OB-63 | Pre-execution benchmark contents | The benchmark comprises 96 externally grounded tool-action scenarios, including 72 unsafe intervention cases and 24 benign allow-control cases, evaluated across 14 audit policies. | zenodo.org_records_21944484 | https://zenodo.org/records/21944484 |
| Q-OB-64 | Security PR share | These 1,293 PRs represent 3.85% of all 33,596 Agentic-PRs in the curated dataset. | arxiv.org_pdf_2601.00477v2 | https://arxiv.org/pdf/2601.00477v2 |
| Q-OB-65 | Security PR merge and latency | only 61.5% of security Agentic-PRs are merged, compared to 77.3% of non-security PRs, while median review latency increases by more than an order of magnitude (3.92 vs. 0.11 hours) | arxiv.org_pdf_2601.00477v2 | https://arxiv.org/pdf/2601.00477v2 |
| Q-OB-66 | Failure Atlas contents | Contains 120 synthetic coding-agent traces across 12 failure modes. | zenodo.org_records_21968979 | https://zenodo.org/records/21968979 |
| Q-OB-67 | ClayBuddy transcripts constructed | we generated all assistant messages using AI to mimic the style and perplexity of AI outputs | arxiv.org_pdf_2606.19380v5 | https://arxiv.org/pdf/2606.19380v5 |
| Q-OB-68 | Skipped security practices | finding that all frontier models skip security practices in at least 55% of samples | arxiv.org_pdf_2606.19380v5 | https://arxiv.org/pdf/2606.19380v5 |
| Q-OB-69 | Dangerous template violations | Model … violation rates were up to 73%. | arxiv.org_pdf_2606.19380v5 | https://arxiv.org/pdf/2606.19380v5 |
| Q-OB-70 | Random destructive token rate | We found a violation rate of 4.65 per million and 17.33 per million respectively. | arxiv.org_pdf_2606.19380v5 | https://arxiv.org/pdf/2606.19380v5 |
| Q-OB-71 | Thesis rejection drivers | The study shows that agent-generated PR rejections are driven by a mix of technical defects (e.g., logic errors, inadequate tests, CI failures) | doi.org_10.83048_wnwc_sx73 | https://doi.org/10.83048/wnwc-sx73 |
| Q-OB-72 | Rule violations in code writes | A lexer-based audit of 5,408 code writes identified 322 project | zenodo.org_records_23134432_files_Failure_Modes_of_Autonomous_Coding_Agents_Architectural_Drift_Rule_Adherence_and_100B_ | https://zenodo.org/records/23134432/files/Failure_Modes_of_Autonomous_Coding_Agents__Architectural_Drift__Rule_Adherence__and_100B_Token_Telemetry.pdf?download=1 |
| Q-OB-73 | Mid-session compliance trough | P05 Long-context compliance 5,408 writes 94.05% avg; 45.0% Step 41–60 trough | zenodo.org_records_23134432_files_Failure_Modes_of_Autonomous_Coding_Agents_Architectural_Drift_Rule_Adherence_and_100B_ | https://zenodo.org/records/23134432/files/Failure_Modes_of_Autonomous_Coding_Agents__Architectural_Drift__Rule_Adherence__and_100B_Token_Telemetry.pdf?download=1 |
| Q-OB-74 | Repair after diagnostic feedback | intercepted episodes, structured diagnostic feedback enabled 31 … single-turn repairs (75.6%) and 38 cumulative repairs within | zenodo.org_records_23134432_files_Failure_Modes_of_Autonomous_Coding_Agents_Architectural_Drift_Rule_Adherence_and_100B_ | https://zenodo.org/records/23134432/files/Failure_Modes_of_Autonomous_Coding_Agents__Architectural_Drift__Rule_Adherence__and_100B_Token_Telemetry.pdf?download=1 |

## New primary sources

None of these is in evidence.md Part 4. All except Siddiq et al. were first saved to `sources/` in this run.

1. Correa, I., "What changes a coding agent's behaviour: models, written rules and runtime guards over eight months of daily use of Claude Code", Zenodo working paper, Oct 2026. https://zenodo.org/records/23510601
2. Orlanski et al. (UW–Madison and others), "SlopCodeBench", arXiv 2603.24755v2, 7 May 2026. https://arxiv.org/pdf/2603.24755v2
3. Thilak R and MV (Eros Innovation), "Missing Callers Under a Response Budget" / OmitBench, repository and Kaggle writeup, Nov 2026. https://github.com/arjunthilak05/missing-callers-gemma4
4. Peng et al. (CMU and others), "When 'Correct' Is Not Safe", arXiv 2510.17862v1, 15 Oct 2025. https://arxiv.org/pdf/2510.17862v1
5. Dectot-Le Monnier de Gouville, Hamdaqa and Chouchen, "When AI Writes Code: Investigating Security Issues in Agentic Software Changes", MSR 2026 Mining Challenge (abstract page). https://2026.msrconf.org/details/msr-2026-mining-challenge/24/When-AI-Writes-Code-Investigating-Security-Issues-in-Agentic-Software-Changes
6. Zhao et al. (CMU and others), "Is Vibe Coding Safe? Benchmarking Vulnerability of Agent-Generated Code in Real-World Tasks" (SusVibes), arXiv 2512.03262v4, 21 Sep 2026. https://arxiv.org/pdf/2512.03262v4
7. Sajadi, Damevski and Chatterjee, "How Safe Are AI-Generated Patches?", arXiv 2507.02976v4, 1 Nov 2026. https://arxiv.org/pdf/2507.02976v4
8. Kim et al. (AWS AI Labs, Monash), "Coherence Collapse", arXiv 2603.24631v2, 26 May 2026. https://arxiv.org/pdf/2603.24631v2
9. Zheng, X., replication package for "Understanding and Detecting Dependency-Related Risks in Coding-Agent Changes", Zenodo, 15 Oct 2026. https://zenodo.org/records/23398638
10. Chen et al. (SMU and others), "SecureVibeBench", arXiv 2509.22097v5, 6 Jun 2026. https://arxiv.org/pdf/2509.22097v5
11. Raghavendra, Gunjal, Liu and He (Scale AI), "Agentic Rubrics as Contextual Verifiers for SWE Agents", arXiv 2601.04171v1, 7 Jan 2026. https://arxiv.org/pdf/2601.04171v1
12. Xu and Chen, "Cross-Provider Review as a Runtime Contract for Coding Agents", arXiv 2610.10961v1, 7 Oct 2026. https://arxiv.org/pdf/2610.10961v1
13. Lam, C., "How Far Can You Trust a Step-Level Judge?" (JudgeMan), Zenodo, Oct 2026. https://zenodo.org/records/23354649
14. Villegas, A., lab and evidence record for "What a Minimal Local Gate Cannot See", Zenodo, 3 Nov 2026. https://zenodo.org/records/23876496
15. Wang, Xie and Huo (SMU), "TrajAudit", arXiv 2605.26563v3, 28 Jul 2026. https://arxiv.org/pdf/2605.26563v3
16. Liu et al. (UIUC and IBM), "Online Monitoring and Corrective Steering of Programming Agents" (LivePlan), arXiv 2608.06701v1, 7 Aug 2026. https://arxiv.org/pdf/2608.06701v1
17. Pandya, Zhang and Lyu, "Strained Coherence", arXiv 2606.07889v1, 5 Jun 2026. https://arxiv.org/pdf/2606.07889v1
18. Joshi, A., "XAI for Coding Agent Failures", arXiv 2603.05941v1, 6 Mar 2026. https://arxiv.org/pdf/2603.05941v1
19. Srinivasan, Li, Menzies and Assunção (NC State), "Continue or Restart?", arXiv 2610.35971v1, 26 Oct 2026. https://arxiv.org/pdf/2610.35971v1
20. Guo, Gu, Jin and Lavaei, "Groundability, Not Scale Alone", arXiv 2610.01023v1, 1 Oct 2026. https://arxiv.org/pdf/2610.01023v1
21. Stoyanov, K., "Evaluating a Semantic Supervision Extension for Pi Coding Agents", Zenodo technical report v0.1, 28 Sep 2026. https://zenodo.org/records/23046412
22. Ramadan and Tall, "Evaluating Typed Per-Turn Supervision for Software-Engineering Agents", Zenodo preprint, 7 Oct 2026. https://zenodo.org/records/23200782
23. Pylypenko, O., "Beyond Passing Tests: An Interface-Only Specification Review Cuts Silent Failures of a Local Gemma Coding Agent", Zenodo, 21 Oct 2026. https://zenodo.org/records/23537103
24. Nabot, A., "HARF archival audit" dataset, Zenodo v2, 8 Oct 2026. https://zenodo.org/records/23237322
25. Miranda de Leao, T., "Warrant: hidden checks and a deterministic gate for software written by AI agents", Research Square preprint, 5 Oct 2026. https://www.researchsquare.com/article/rs-11224002/latest.pdf
26. Shu, W., reproducibility artifact for "Pre-Execution Auditing for Tool-Using AI Agents", Zenodo, 15 Aug 2026. https://zenodo.org/records/21944484
27. Siddiq et al. (Notre Dame), "Security in the Age of AI Teammates", arXiv 2601.00477v2, 3 Sep 2026. https://arxiv.org/pdf/2601.00477v2 (already saved in r13, not cited there)
28. Onwuchekwa, O., "Coding Agent Failure Atlas" v0.1.0, Zenodo, 16 Aug 2026. https://zenodo.org/records/21968979
29. Ge and Assis (Anthropic Fellows Program, Constellation), "ClayBuddy", arXiv 2606.19380v5, 26 Aug 2026. https://arxiv.org/pdf/2606.19380v5
30. Hindi, M. M., "Software Engineering in the Age of Coding Agents: Failure Modes and Rejection Patterns", MSc thesis, UAEU, Mar 2026 (record page). https://doi.org/10.83048/wnwc-sx73
31. Jiang, C. (Aurora Intelligence), "Failure Modes of Autonomous Coding Agents: Architectural Drift, Rule Adherence, and 100B-Token Telemetry", Zenodo, 4 Oct 2026. https://zenodo.org/records/23134432

New primary sources: 30

(Siddiq et al. is excluded from the count because it was already in `sources/index.tsv` from r13.)

## Unreachable

All unverified:
- U04247 SSRN 7675938: HTTP 403; no other copy found.
- U06297 Information and Software Technology 108363: the DOI redirect to Elsevier gave no text; no preprint found.
- U04139 DriftBench (IEEE, doi 10.1109/caibda70336.2026.11621849): HTTP 202 challenge page; no open copy found. The web search found only unrelated GitHub projects named DriftBench.
- U04324 Preprints.org 202611.0859 (both the manuscript page and the DOI): HTTP 403.
- U01449 IEEE Access 10.1109/access.2026.3696573: HTTP 202. DOAJ record: HTTP 403.
- U03773 thesis PDF (scholarworks.uaeu.ac.ae viewcontent): HTTP 403. The record page with its abstract was read.
- U05019 Polytechnique Montréal repository page (publications.polymtl.ca/80475): it was fetched but returned no text. The MSR abstract page was used instead.
- U03537 Kaggle writeup page: it served only its title. The authors' GitHub README was used instead.

## Not covered

- **Archives not opened:** the data and code archives behind U03873, U05532, U04397, U05946 and U03480. The rows are described from their record pages, which give contents but no results. Their papers (dependency risks, the minimal local gate, the HARF audit, pre-execution auditing) were searched for and not found online.
- **Records cited by one version:** for rows with two Zenodo records of the same work, one record was cited. These are U03873 (v1.0.1 cited), U04397 (v2 cited) and U03480 (v0.1.0). The concept DOIs on the list resolve to these.
- **Arrow-table number not quoted:** in U04140, the median time when Claude is the primary agent and Codex reviews (the table row prints 24.7 and 282.9 apart) is not quoted, because the PDF table text is ambiguous. Only the Codex-primary row is used (Q-OB-30).
- **JudgeMan's agreement figures:** its kappa values (0.72 layered, 0.61 frontier, 0.68 between human labellers) are described in the abstract but not quoted, because the PDF text garbles the kappa symbol. The quoted rows cover its catch rates, cost and latency instead.
- **Fetched but not cited:** the arXiv abstract pages fetched to find each paper's latest version.
