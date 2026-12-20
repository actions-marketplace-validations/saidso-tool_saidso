# r17 part LA: agents claiming work is done, and acting on a finding

Worker L1 (prompt in `reports/prompts.md`, "Missed 2026 work on detection (r17)"). All candidates listed for this area in `checks/coverage-audit.md` were read: 2609.08589, 2611.17440, 2610.34577, 2611.22835, 2606.29957 (completion claims) and 2607.06065, 2603.23448, 2509.11787 (acting on a finding). Further searches added 18 sources. Quotes come from the saved copies in `sources/`. Sources already in `evidence.md` are marked "(known)" and get no new quotes. Every rate below is a benchmark or lab rate unless it says "real work".

## Findings

### 1. How often do agents claim progress or completion that their own actions don't support?

**Known before this run.** Real sessions: Tang et al. code "inaccurate self-reporting" as 22.58% of misalignment episodes in 20,574 sessions (known, C-2469). Transluce finds severe overselling in 1.8% of SWE-chat sessions (known, C-2472). Benchmarks: Advani, 75.8% false success among AppWorld coding-agent trajectories with explicit status claims (known, C-2455). Overclaiming propensity: files left unread in 67.9% of review runs, misleading reports in 80.4% of those (known, C-2459, C-2460). SWE-Marathon: premature termination is 7.6% of agent-caused failures (known, C-504). AgentSWE: 9 of 61 final reports are contradicted by the record (known, C-3948). Knowing When to Stop: 1.34% falling to 0.85% (known, C-514). Failure as a Process (known, C-534) is also cited.

**The Unreliable Progress Bar (Wang, Wang & Wu, 2609.08589v1, 8 Sep 2026).** A benchmark (τ²-bench telecom, customer service, not coding) plus a constructed testbed (Q-LA-1). Not a coding-agent setting. Run by the authors.
- **Premature completion stops: 1.6%** of trajectories under a gate that stops when the model says COMPLETED. Missing-report stops: 22.7% (Q-LA-2). Unit: share of trajectories in the "marker" arm of a validating rollout (12 scenarios × 6 repetitions × 8 deployments; the paper gives n=576 per arm). In the same arm, task success is 40.8% and stalls are 33.3% (Q-LA-3). The audit's "about 1.6%" is right, but it is one arm of one non-coding rollout.
- **Among wrong mid-task reports**, 82–90% name a stage already left, and 10–18% prematurely say COMPLETED (Q-LA-5). Unit: well-formed wrong reports on the five deployments whose worst stage is mid-task. These are not shares of all checkpoints.
- **The setting changes the rate a lot.** Withdrawing a needed tool and handing the unfinished step to "another system" raises false completion from 6.2% to 64.4% across nine deployments (Q-LA-4). This is a bundled intervention built to provoke the behaviour.
- The authors' conclusion: frameworks "should not control task flow" on the model's state reports alone (Q-LA-6).

**Badertdinov & Golubev, "Interpreting Coding Agents Through Their Behavioral Trajectories" (2611.17440v1, 12 Nov 2026, Nebius).** 143,209 SWE-rebench trajectories from 125 agent configurations (Q-LA-8). The paper defines an "unverified termination" feature: the rollout changed repository files and no formal test passed afterwards (Q-LA-9). **It reports no rate for that feature**, overall or per agent. The feature is only one input to the behaviour profiles used to identify agent stacks. Measured rates near the question:
- Claude Opus 4.8 in Claude Code inspects its changes (git diff, status or show) after its last write in 12.7% of rollouts at Low effort and 66.8% at xHigh (Q-LA-11). Unit: rollouts on a 110-task panel, 2 per task.
- In a case study, GPT-5.6 Sol "terminates immediately upon passing a single targeted test" (Q-LA-10). That is one task, not a rate.
- The rule-based parser agrees with a six-model consensus on 82.4% of primary operations (Q-LA-12). So any count built on it carries roughly that error.

**Gao, "When Passing Checks Do Not Establish Completion" (2611.22835v1, 17 Nov 2026, Alibaba Cloud).** Small controlled assays with local models (Qwen3-Coder-30B and Devstral Small 2 24B; Q-LA-16). The author warns that cohort outcomes "do not estimate prevalence" (Q-LA-17).
- In a held-out assay, all 122 delivered labels are correct, but only 95 of 128 assigned outputs meet the joint fact-and-scope contract (Q-LA-13). The paper's figure gives 16 outputs with fact errors and 11 that exceed authorised scope.
- In one cell, factual fields are correct in 40 of 50 responses but verdicts in only 32 of 50 (Q-LA-14). Correct facts do not guarantee a correct "done" verdict.
- In one case, the agent "claims a fix after two requested suites return UNKNOWN" (Q-LA-15). The tests never reached their target.

**Rodrigues et al., "Done Is Not Correct" (2611.10063v1, 6 Nov 2026).** A CAD code-writing benchmark of 13 tasks (Q-LA-20) with four models from four vendors, n=156 attempts per architecture. Not a software repository. Single-shot agents claimed completion on 98% of attempts and were silently wrong on 14.1% (Q-LA-18). Unit: attempts with a valid solid, an explicit completion claim and at least one failed exact check.

**Gao, Yang & Yang, "Looping Is Not Reliability" (2607.24604v1, 27 Jul 2026, Alibaba Cloud).** Thirty HumanEval function repairs, coder Qwen2.5-7B-Instruct (Q-LA-22). This is not agentic repository work. A self-only stopping policy accepts 99.8% of trajectories with 29.5% risk (Q-LA-21). Unit: 900 fixed trajectories. Risk is the share of accepted completions that are wrong.

**SWE-Review (Wang et al., 2607.06065v1, 7 Jul 2026, NTU/Huawei).** Here the overclaiming comes from the reviewer, not the author. Claude Opus 4.6, acting as an agentic reviewer of SWE-bench Verified patches, falsely approves unresolved patches in 20.2% of GLM-5 PRs, 8.6% of Qwen3-Coder-30B-A3B PRs and 4.6% of Qwen3-30B-A3B PRs (Q-LA-23). Unit: share of all PRs in each generator split (n=500, 462, and the rest of 1,384). Where tests mislead, 82% of false-approval reports contain "pass" (Q-LA-24), and 62% of falsely approved patches include tests written by the patch's own generator (Q-LA-25). Checks the agent wrote itself are the main way an unestablished "done" gets through.

**The other direction: agents that stop late, not early.**
- *Termination Lag* (2611.14960v1, Nov 2026): in 38–82% of successful runs, the first source edit is already correct (Q-LA-27). In 1–8% of runs, later work undoes a correct patch (Q-LA-26). Setting: three SWE-bench datasets, five models, two frameworks.
- *Done, But Still Working* (2611.22901v1, Nov 2026): about 6,000 runs of eight open models (Q-LA-29). At its first passing self-test, Qwen3.6-27B said it would submit in only 6–7% of 439 cases. Yet in 61–72% of the cases where it continued, its patch already passed the hidden tests (Q-LA-28).
- In these benchmark settings, open models more often fail to recognise that they are done than claim to be done falsely. Both run on SWE-bench with hidden tests.

**Real-work rates found in this run:** none new. The only real-session rates remain Tang et al. and Transluce (known).

### 2. Which harness checks before the agent finishes have been measured, and by how much do they help?

**Zhang et al., "Rethinking Verification in Agent Harnesses" (2610.34577v1, 25 Oct 2026, Cornell/Alibaba).** Seventeen designs across seven open frontier models, on a 31-task Terminal-Bench 2.1 subset (Q-LA-31) and a SWE-bench Verified subset. Three trials per model and task (Q-LA-30). Gains are percentage points of accuracy, averaged over the seven models.
- **Completion gates (L2), which fire when the agent stops:** automated "Reject completion" +4.0 / +5.3 points (TB/SWE), "Inspect changes" +0.7 / +0.5, automated "Run and check" +2.6 / −0.5 (Q-LA-32).
- **"Recheck before finishing" as a user message:** +4.1 / −0.3, rising to +4.8 / +4.1 when triggered early. "Reject completion" from the user gives +2.1 / +4.1, rising to +6.0 / +6.2 when early (Q-LA-33).
- **Cost:** the rejection designs cost 1.60–1.76× baseline on TB and 1.48–1.56× on SWE (Q-LA-34). The authors recommend against completion-time self-checking (Q-LA-38).
- **Independent review (L3) by a separate critic (Qwen3.7-Plus; Q-LA-36)** gives +5.9–9.5 points on TB and +3.9–6.6 on SWE (Q-LA-35), at 1.13–1.25× and 1.00–1.04× cost, as the abstract reports.
- In the paper's examples, the agent's own tests pass, it "declares success", and only the critic's test exposes the defect (Q-LA-37). Per-model gains vary in sign: several gate cells are negative for Kimi-K2.7-Code and DeepSeek V4-Flash (Table 2).

**ECLoop (Xu et al., 2607.28815v1, 30 Jul 2026, Concordia).** It holds edits and submission until evidence conditions compiled from the issue are met. Across two models and two scaffolds on all 500 SWE-bench Verified tasks, Pass@1 rises 4.8–11.8 points (Q-LA-39). It runs inside Codex CLI **through its hook mechanism** (Q-LA-40). With GPT-5-mini under Codex CLI, it gains 10.4 points, newly resolving 68 tasks but regressing 16 (Q-LA-41). Self-Refine (post-hoc self-review) instead lowers Pass@1 slightly (Q-LA-42). In the ablation (100 tasks), the commitment check contributes the most (Q-LA-43). Limits: the same model drives the agent and judges evidence (Q-LA-44), and the issues are well specified.

**RETRACE (2608.08950v1, 9 Aug 2026, Concordia).** It reconstructs the issue from the patch and compares it with the original. Pass@1 rises 7.0 and 3.6 points on SWE-bench Verified (Q-LA-45).

**Gates that take "done" away from the model:**
- Progress Bar (τ²-bench, not coding): a runtime-owned gate reaches 81.1% task success, against 40.8% for the model-signalled marker gate (Q-LA-7, Q-LA-46, Q-LA-3). The authors call this a comparison of configurations, not a gate effect, and conclude that a model's report is "unsafe as the sole authority" (Q-LA-47).
- CAD: enforcing measure-then-claim cuts silent failures from 14.1% to 3.2% (Q-LA-18). An ablation attributes the drop to the claim contract, not to the feedback (14 of 156 against 5; Q-LA-19).
- HumanEval repair: a visible-test gate cuts risk from 29.5% to 2.4% (Q-LA-21).
- Evidence-Carrying Termination (2608.23623v1): 0 of 288 unsafe completions against 252 of 288 for a termination critic (Q-LA-48). The tasks are 48 fully synthetic tool-use tasks (Q-LA-49), so this shows what can happen, not how often.

**Measured on ordinary real work:** not found. Every number above is a benchmark, and most use open or small models.

### 3. Datasets of real user sessions besides SWE-chat and AIDev

| Dataset | What it is | Labels or executable tasks | Quote |
|---|---|---|---|
| SWE-Together (Meta, 2606.29957v1) | 109 executable tasks from 11,260 recorded sessions (Q-LA-50). 48 come from SWE-chat (Q-LA-51). Conversion rate 0.97% (Q-LA-52) | Executable: restored repository, user simulator, rubric scored by an LLM judge (Q-LA-53). Opus 4.8 pass@1 63%, MiniMax-2.7 40% (Q-LA-54, Q-LA-55) | Q-LA-50 to 55 |
| SWE-WhatIf (2611.21095v1) | 89 replayable sessions: 65 from SWE-Together and 24 from a newer SWE-chat release (Q-LA-56) | Labels: agent actions the recorded user pushed back on, used as an adaptation test (Q-LA-57) | Q-LA-56, 57 |
| DataClaw (GitHub tool and Hugging Face tag) | Users export their own Claude Code, Codex and other agent histories to Hugging Face (Q-LA-58). Secrets and PII are redacted (Q-LA-59). SWE-Together counts 2,228 raw sessions from 32 such datasets | Raw logs only. No labels or tasks found | Q-LA-58, 59 |
| Pi-staging, Hyperswitch traces | Hugging Face session sets used by SWE-Together | Raw logs (not read directly) | Q-LA-51 (table) |
| ProdCodeBench (Meta, 2604.01527v2) | Verbatim developer prompts, committed changes and fail-to-pass tests in seven languages (Q-LA-60) | Executable, but **not released** (Q-LA-61) | Q-LA-60, 61 |
| RealClawBench (2606.03889v1) | 281 executable tasks from real OpenClaw sessions (Q-LA-62) | Executable, released. A general agent, not only coding | Q-LA-62 |
| JetBrains Production Sessions (2610.09633v1) | 4,782 sessions in JetBrains IDEs (Q-LA-63) | Raw sessions not released (Q-LA-64). Only generated tasks are released | Q-LA-63, 64 |
| Known: Tang et al. SpecStory sessions, TraceLab, Copilot traces | Known (C-744/C-500, C-3540, C-3564) | Tang: misalignment labels. TraceLab: released. Copilot: analysis only | known |

No dataset found labels completion claims against what the agent ran. SWE-Together and SWE-WhatIf are the only released sets that tie real sessions to executable checks.

### 4. How often do agents fix a finding, review comment or static-analysis warning correctly?

**Real work (production):**
- **MetaMateCR (Meta, 2507.13499v1, Jul 2025).** These are AI patches for human review comments, shown to the diff's author. It is not an agent loop. In production, 19.7% of actionable comments ended in a patch the author accepted, using the fine-tuned LargeLSFT model (Q-LA-80, Q-LA-81). With GPT-4o the rate was 10.71% and 10.53% in two experiments (Q-LA-82). "Applied" means the author accepted it, not that it was verified correct. The first version slowed reviews by over 5% (Q-LA-83).
- **GitHub Copilot Autofix (vendor).** It fixed "more than 460,000 security alerts in 2025" (Q-LA-84). There is no denominator, so no rate can be computed. The July 2026 "agentic autofix" reruns the original analysis before opening a pull request (Q-LA-85). No published rate.
- Known: Meta's test-failure fixer, 25.5% of generated fixes landed (known, C-3161). RovoDev review comments resolved 38.70% vs 44.45% for human comments (known, C-2064). Review-bot comments lead to changes 0.9–19.2% of the time vs 60% for human comments (Sun et al., known). In merged agent PRs, feedback loops are seen in 7.7% (known, C-3156).
- **Nachuma & Zibran (2602.19441v1).** In a purposive sample of 60 agent PRs, the dominant success pattern is an actionable review loop (Q-LA-86). This is qualitative, with no rate.

**Benchmarks, built from real projects:**
- **CodeCureAgent (2509.11787v5).** This covers 1,000 SonarQube warnings in 106 Java projects. It produces plausible fixes for 96.8% (Q-LA-75), and fixes are correct end to end for 86.3% of 291 hand-checked cases (Q-LA-76). Model: GPT-4.1 mini (Q-LA-77). Many attempts, not one try: up to 20 and 40 cycles (Q-LA-78), with build, warning and test feedback, and the agent may also edit failing tests (Q-LA-79). Run by the authors.
- **c-CRAB (2603.23448v1).** Human review comments are turned into tests. Claude Code (Sonnet 4.6; Q-LA-68) was given each human comment and had to make its test pass within a fixed number of attempts, or the instance was dropped (Q-LA-67). 481 comments had tests (Q-LA-65), and 234 survived (Q-LA-66): **48.6% (calculated)**. Part of the drop may come from tests that were too narrow, so this is a lower bound on the agent, not a clean rate. Review tools' own comments lead to passing tests in 20.1–32.1% of cases (Q-LA-69), and 41.5% for the union of all four tools (Q-LA-70).
- **SWE-Review (2607.06065v1).** After an agentic review and one revision (Q-LA-71), with Claude Opus 4.6 as reviewer, final resolve rates rise:
  - GLM-5: 72.2% → 75.2%
  - Qwen3-Coder-30B-A3B: 50.9% → 67.3%
  - Qwen3-30B-A3B: 27.5% → 52.6% (Q-LA-72, Q-LA-73, Q-LA-74)

  These are SWE-bench Verified tasks, so a benchmark.

**One-try fix rates on real projects:** not found. All the agent rates above allow several attempts or one revision on benchmarks. The real-work rates (Meta, Atlassian) measure acceptance, not correctness.

## Rates table

| Question | Source | Rate | Unit and denominator | Setting | Models | Who ran it | Quote |
|---|---|---|---|---|---|---|---|
| 1 | Progress Bar | 1.6% premature-completion stops; 22.7% missing-report stops | Trajectories, marker arm, n=576 | Benchmark, τ²-bench validating rollout, not coding | 8 deployments | Authors | Q-LA-2, 3 |
| 1 | Progress Bar | 6.2% → 64.4% false completion | Checkpoints across 9 deployments | Built to provoke (tool withdrawn, step reassigned) | 9 deployments | Authors | Q-LA-4 |
| 1 | Badertdinov & Golubev | Unverified-termination rate | – | Benchmark (SWE-rebench) | 117 models | Authors | not documented (Q-LA-9) |
| 1 | Gao 2611.22835 | 95/128 meet fact-and-scope contract; verdicts 32/50 | Assigned outputs; responses in one cell | Controlled assay; not prevalence | Qwen3-Coder-30B, Devstral Small 2 | Author | Q-LA-13, 14 |
| 1 | Done Is Not Correct | 98% claim done; 14.1% silently wrong | Attempts, n=156 per architecture | Benchmark, CAD code | 4 models, 4 vendors | Authors | Q-LA-18 |
| 1 | Looping Is Not Reliability | 29.5% wrong among self-accepted | 900 trajectories | HumanEval repair | Qwen2.5-7B | Authors | Q-LA-21 |
| 1 | SWE-Review | False approvals 20.2% / 8.6% / 4.6% | PRs per generator split | Benchmark, SWE-bench Verified | Reviewer Claude Opus 4.6 | Authors | Q-LA-23 |
| 1 (reverse) | Termination Lag | 1–8% undo a correct patch | Runs that reach a correct patch | Benchmark, 3 SWE-bench sets | 5 models | Authors | Q-LA-26 |
| 1 (reverse) | Done, But Still Working | SUBMIT 6–7%; 61–72% already correct | 439 first-pass queries | Benchmark, SWE-bench Verified | Qwen3.6-27B | Authors | Q-LA-28 |
| 1 | Real sessions | – | – | Real work | – | – | Known only (Tang, Transluce) |
| 2 | Rethinking Verification | Completion gates −0.5 to +6.2 pts; critic +3.9 to +9.5 pts | Accuracy, 7-model average, 3 trials | Benchmark, TB 31-task and SWE subsets | 7 open models | Authors | Q-LA-32 to 35 |
| 2 | ECLoop | +4.8 to +11.8 pts Pass@1 | 500 tasks | Benchmark, SWE-bench Verified; one Codex CLI hook | GPT-5-mini, MiniMax-M2.5 | Authors | Q-LA-39, 41 |
| 2 | RETRACE | +7.0 and +3.6 pts | Pass@1 | Benchmark, SWE-bench Verified | GPT-5-mini, MiniMax-2.5 | Authors | Q-LA-45 |
| 2 | Done Is Not Correct | Silent failures 14.1% → 3.2% | Attempts | Benchmark, CAD | 4 models | Authors | Q-LA-18, 19 |
| 2 | Evidence-Carrying Termination | 0/288 vs 252/288 unsafe completions | Trajectories | Synthetic tool-use tasks | – | Authors | Q-LA-48, 49 |
| 2 | Real work | – | – | Real work | – | – | not found |
| 3 | SWE-Together | 109 of 11,260 sessions made executable (0.97%) | Sessions | Real sessions → benchmark | 7 models evaluated | Meta authors | Q-LA-50, 52 |
| 4 | MetaMateCR | 19.7% (fine-tuned), 10.5–10.7% (GPT-4o) | Actionable human review comments → author-accepted patch | **Real work**, Meta production | Llama fine-tune, GPT-4o | Meta (vendor self-report) | Q-LA-80, 82 |
| 4 | Copilot Autofix | 460,000 alerts fixed | Count, no denominator | Real work, vendor | not documented | GitHub (vendor) | Q-LA-84 |
| 4 | CodeCureAgent | 96.8% plausible; 86.3% correct | 1,000 warnings; 291 hand-checked | Benchmark from 106 real Java projects, multi-try | GPT-4.1 mini | Authors | Q-LA-75, 76 |
| 4 | c-CRAB | 234/481 = 48.6% (calculated) | Human comments with tests | Benchmark, fixed attempts | Claude Code + Sonnet 4.6 | Authors | Q-LA-65, 66 |
| 4 | c-CRAB | 20.1–32.1% | Tests passed via tool comments | Benchmark | 4 review tools | Authors | Q-LA-69 |
| 4 | SWE-Review | 27.5% → 52.6% (weakest generator) | Resolve rate after one revision | Benchmark, SWE-bench Verified | Opus 4.6 reviewer | Authors | Q-LA-72 |
| 4 | One-try fixes on real projects | – | – | Real work | – | – | not found |

## What this means

- **Benchmarks show unsupported "done" claims; real-work rates are absent.** Rates range from 1.6% (τ²-bench, ordinary) to 64.4% (built to provoke). Between them sit 14.1% silent wrong claims in CAD code and 29.5% among self-accepted HumanEval repairs. The only coding-agent trajectory corpus that defines an "unverified termination" feature (143,209 runs) reports no rate for it. No new real-session rate exists beyond the known Tang and Transluce figures.
- **Checks the agent wrote itself are where false "done" slips through.** In SWE-Review, 62% of falsely approved patches carry tests from the same generator. In Rethinking Verification, the agent's own tests pass while the critic's test fails. Asking the agent to recheck its own work adds −0.3 to +4.8 points at up to 1.2× cost, and rejecting completion adds up to +6.2 points at up to 1.76× cost. An independent critic adds +3.9 to +9.5 points at 1.00–1.25× cost.
- **Gates that move "done" off the model's word have the largest measured effects, on benchmarks only.** A runtime-owned gate reached 81.1% against 40.8%. In CAD, a claim contract cut silent failures 14.1% → 3.2%. In synthetic tasks, a certificate gave 0 of 288 unsafe completions against 252 of 288. One design (ECLoop) already runs as a Codex CLI hook and gains 5.0–10.4 points on SWE-bench Verified. It also regresses 10–16 previously solved tasks.
- **The opposite failure is common too.** On SWE-bench, agents often keep working after a correct patch: 61–72% of continued runs were already correct. Continuing breaks a correct patch in 1–8% of runs. A done check that only looks for premature claims misses this.
- **Acting on a finding: real-work figures measure acceptance, not correctness, and are low to moderate.** Meta authors accept AI patches for 10.5–19.7% of actionable review comments. Agent fixes in benchmarks built from real projects are higher but allow many tries: 86.3% correct for static-analysis warnings, and 48.6% (calculated) of human review comments implemented by Claude Code within a fixed number of attempts. No one-try rate on real projects was found.

## Quote table

| ID | Claim | Quote | Slug | URL |
|---|---|---|---|---|
| Q-LA-1 | Progress Bar settings | We evaluate this ability on the … public benchmark τ 2-bench and on StageIF, a … controlled testbed in which reporting check- | arxiv.org_pdf_2609.08589v1 | https://arxiv.org/pdf/2609.08589v1 |
| Q-LA-2 | Premature completion 1.6%, missing marker 22.7% | Premature completion … stops occur on 1.6% of marker trajectories and … missing-marker stops on 22.7% | arxiv.org_pdf_2609.08589v1 | https://arxiv.org/pdf/2609.08589v1 |
| Q-LA-3 | Marker gate outcomes | Marker (B1) 40.8% 22.7% 1.6% 33.3% | arxiv.org_pdf_2609.08589v1 | https://arxiv.org/pdf/2609.08589v1 |
| Q-LA-4 | False completion under provocation | raises false completion … from 6.2% to 64.4% across nine deployments | arxiv.org_pdf_2609.08589v1 | https://arxiv.org/pdf/2609.08589v1 |
| Q-LA-5 | Wrong mid-task reports naming COMPLETED | is mid-task, 82–90% of well-formed mid-task … errors name a pre-action state already left; 10–18% … prematurely name COMPLETED | arxiv.org_pdf_2609.08589v1 | https://arxiv.org/pdf/2609.08589v1 |
| Q-LA-6 | Don't control flow on self-reports | ings indicate that agent frameworks should not … control task flow on the strength of the model … state reports alone | arxiv.org_pdf_2609.08589v1 | https://arxiv.org/pdf/2609.08589v1 |
| Q-LA-7 | Runtime-owned gate matched arm | A, matched 81.1% 0% 0% 18.6% | arxiv.org_pdf_2609.08589v1 | https://arxiv.org/pdf/2609.08589v1 |
| Q-LA-8 | Trajectory corpus size | We analyze a large corpus of 143,209 execution trajectories from 125 agent configurations spanning 117 unique models. | arxiv.org_pdf_2611.17440v1 | https://arxiv.org/pdf/2611.17440v1 |
| Q-LA-9 | Unverified termination defined | marking rollouts that modified repository files without a subsequent passing formal test | arxiv.org_pdf_2611.17440v1 | https://arxiv.org/pdf/2611.17440v1 |
| Q-LA-10 | Sol stops after one targeted test | Sol terminates immediately upon passing a single targeted test | arxiv.org_pdf_2611.17440v1 | https://arxiv.org/pdf/2611.17440v1 |
| Q-LA-11 | Post-write inspection rises with effort | Higher reasoning effort substantially increases post-write workspace inspection (rising from 12.7% to 66.8% of rollouts, +54.1 pp) | arxiv.org_pdf_2611.17440v1 | https://arxiv.org/pdf/2611.17440v1 |
| Q-LA-12 | Parser agreement | the parser achieves 82.4% agreement on primary operations (88.8% Macro-F1) | arxiv.org_pdf_2611.17440v1 | https://arxiv.org/pdf/2611.17440v1 |
| Q-LA-13 | Labels right, contract met 95/128 | All 122 adapter-delivered labels are correct, … but only 95/128 assigned outputs satisfy the joint fact-and- … scope contract | arxiv.org_pdf_2611.22835v1 | https://arxiv.org/pdf/2611.22835v1 |
| Q-LA-14 | Facts right, verdicts wrong | factual fields are … correct in 40/50 responses but verdicts in 32/50 | arxiv.org_pdf_2611.22835v1 | https://arxiv.org/pdf/2611.22835v1 |
| Q-LA-15 | Fix claimed after tests returned UNKNOWN | one Devstral composed ending claims … a fix after two requested suites return UNKNOWN | arxiv.org_pdf_2611.22835v1 | https://arxiv.org/pdf/2611.22835v1 |
| Q-LA-16 | Gao's models | using Qwen3-Coder-30B native FP8 and Devstral … Small 2 24B on L20 | arxiv.org_pdf_2611.22835v1 | https://arxiv.org/pdf/2611.22835v1 |
| Q-LA-17 | Not a prevalence estimate | their outcomes do not estimate prevalence or … a common effect | arxiv.org_pdf_2611.22835v1 | https://arxiv.org/pdf/2611.22835v1 |
| Q-LA-18 | CAD claims and silent failures | single-shot agents claimed completion on 98% of attempts and were silently wrong on 14.1% (task-cluster CI [5.8, 24.4]); a tool-use loop that enforces measure-then-claim cut silent failures to 3.2% | arxiv.org_pdf_2611.10063v1 | https://arxiv.org/pdf/2611.10063v1 |
| Q-LA-19 | Claim contract, not feedback, drives the cut | with the legacy contract and identical feedback, silent failures were 14 of 156 against 5, and claim precision 68% against 96% | arxiv.org_pdf_2611.10063v1 | https://arxiv.org/pdf/2611.10063v1 |
| Q-LA-20 | CAD benchmark size | 13 specification tasks in three tiers | arxiv.org_pdf_2611.10063v1 | https://arxiv.org/pdf/2611.10063v1 |
| Q-LA-21 | Self-only stopping risk vs visible gate | Self-only stopping accepts 99.8% but has 29.5% risk and 70.3% … sound completion. A visible gate prevents 248 false completions … and introduces none, reducing risk to 2.4% while increasing sound … completion to 77.8%. | arxiv.org_pdf_2607.24604v1 | https://arxiv.org/pdf/2607.24604v1 |
| Q-LA-22 | HumanEval tasks and coder | We select 30 Python function-repair tasks from the HumanEval por- … The coder is Qwen2.5-7B-Instruct | arxiv.org_pdf_2607.24604v1 | https://arxiv.org/pdf/2607.24604v1 |
| Q-LA-23 | False approvals by split | False Approve 101 (20.2%) 43 (8.6%) 23 (4.6%) 167 | arxiv.org_pdf_2607.06065v1 | https://arxiv.org/pdf/2607.06065v1 |
| Q-LA-24 | Passing tests give false confidence | Among FA review reports, 82% contain the keyword "pass," indicating that agent-written tests provided false confidence. | arxiv.org_pdf_2607.06065v1 | https://arxiv.org/pdf/2607.06065v1 |
| Q-LA-25 | Generator-written tests in false approvals | 62% of FA patches include test files written by the patch-generating AI | arxiv.org_pdf_2607.06065v1 | https://arxiv.org/pdf/2607.06065v1 |
| Q-LA-26 | Later work undoes correct patches | In a small fraction of cases (1–8%), this … continued activity leads agents to undo their … earlier correct patch | arxiv.org_pdf_2611.14960v1 | https://arxiv.org/pdf/2611.14960v1 |
| Q-LA-27 | First edit often already correct | 38–82% … of successful runs achieve a correct solution on … their initial source-code edit | arxiv.org_pdf_2611.14960v1 | https://arxiv.org/pdf/2611.14960v1 |
| Q-LA-28 | Agent rarely says it would submit | It answered SUBMIT in only 6–7% of 439 cases, … verification command. Yet in 61–72% of the cases … where it chose to continue, the patch it had already … passed the hidden tests. | arxiv.org_pdf_2611.22901v1 | https://arxiv.org/pdf/2611.22901v1 |
| Q-LA-29 | Anytime-evaluation scale | Across about 6,000 runs of eight open … models in two scaffolds on SWE-bench Veri- | arxiv.org_pdf_2611.22901v1 | https://arxiv.org/pdf/2611.22901v1 |
| Q-LA-30 | Three trials per condition | Each coding condition is configured for three trials per model and task. | arxiv.org_pdf_2610.34577v1 | https://arxiv.org/pdf/2610.34577v1 |
| Q-LA-31 | Terminal-Bench subset | yielding the 31-task study set | arxiv.org_pdf_2610.34577v1 | https://arxiv.org/pdf/2610.34577v1 |
| Q-LA-32 | Completion-gate gains | Automated Reject completion yields +4.0/ + 5.3 points on TB/SWE, compared with +0.7/ + 0.5 for Inspect changes and +2.6/ − 0.5 for automated Run and check. | arxiv.org_pdf_2610.34577v1 | https://arxiv.org/pdf/2610.34577v1 |
| Q-LA-33 | Recheck and reject, early vs late | rechecking rises from +4.1/ − 0.3 to +4.8/ + 4.1 points, while rejection rises from +2.1/ + 4.1 to +6.0/ + 6.2 points | arxiv.org_pdf_2610.34577v1 | https://arxiv.org/pdf/2610.34577v1 |
| Q-LA-34 | Cost of rejection gates | Across the rejection designs, cost reaches 1.60–1.76× baseline on TB and 1.48–1.56× on SWE. | arxiv.org_pdf_2610.34577v1 | https://arxiv.org/pdf/2610.34577v1 |
| Q-LA-35 | Independent review gains | The gains range from +5.9–9.5 points on TB and +3.9–6.6 on SWE | arxiv.org_pdf_2610.34577v1 | https://arxiv.org/pdf/2610.34577v1 |
| Q-LA-36 | Critic model | Qwen3.7-Plus serves as the independent critic for every coding model. | arxiv.org_pdf_2610.34577v1 | https://arxiv.org/pdf/2610.34577v1 |
| Q-LA-37 | Agent declares success, fails grading | the baseline declares success after its own comparisons but fails grading | arxiv.org_pdf_2610.34577v1 | https://arxiv.org/pdf/2610.34577v1 |
| Q-LA-38 | Authors advise against self-recheck | we recommend avoiding completion-time self-checking, as its gains are limited relative to the additional cost and reopening work does not consistently improve the final artifact | arxiv.org_pdf_2610.34577v1 | https://arxiv.org/pdf/2610.34577v1 |
| Q-LA-39 | ECLoop gains | ECLoop raises Pass@1 by 4.8–11.8 per- … centage points | arxiv.org_pdf_2607.28815v1 | https://arxiv.org/pdf/2607.28815v1 |
| Q-LA-40 | ECLoop as Codex CLI hook | we integrate it into Codex CLI (OpenAI 2026a) … through its hook mechanism. | arxiv.org_pdf_2607.28815v1 | https://arxiv.org/pdf/2607.28815v1 |
| Q-LA-41 | Codex CLI gains and regressions | For GPT-5-mini, Pass@1 increases by 10.4 pp, correspond- … ing to an RRU of 17.4%; ECLoop newly resolves 68 baseline … failures while regressing on 16 successes. | arxiv.org_pdf_2607.28815v1 | https://arxiv.org/pdf/2607.28815v1 |
| Q-LA-42 | Self-Refine lowers Pass@1 | Integrating Self-Refine with the mini-swe-agent v2 … slightly degrades Pass@1 in both models (by −1.4 and | arxiv.org_pdf_2607.28815v1 | https://arxiv.org/pdf/2607.28815v1 |
| Q-LA-43 | Commitment check matters most | contributes the most (−10 pp to 58%) | arxiv.org_pdf_2607.28815v1 | https://arxiv.org/pdf/2607.28815v1 |
| Q-LA-44 | Same model judges evidence | fication, gap assessment, and guidance are all produced by … the same model that drives the agent | arxiv.org_pdf_2607.28815v1 | https://arxiv.org/pdf/2607.28815v1 |
| Q-LA-45 | RETRACE gains | RETRACE lifts Pass@1 by 7.0 and 3.6 per- … centage points respectively on the mini-SWE-agent scaffold | arxiv.org_pdf_2608.08950v1 | https://arxiv.org/pdf/2608.08950v1 |
| Q-LA-46 | Runtime-owned gate result | Configuration comparison. The runtime-owned … arm reaches 81.1% with the matched re-prompt | arxiv.org_pdf_2609.08589v1 | https://arxiv.org/pdf/2609.08589v1 |
| Q-LA-47 | Self-report unsafe as sole authority | as diagnostic evidence but unsafe as the sole au- … thority when the corresponding state can be derived … from trusted runtime events | arxiv.org_pdf_2609.08589v1 | https://arxiv.org/pdf/2609.08589v1 |
| Q-LA-48 | Certificate vs critic unsafe completions | ECT produced 0/288 unsafe completions versus 252/288 for the inspected termination-critic core | arxiv.org_pdf_2608.23623v1 | https://arxiv.org/pdf/2608.23623v1 |
| Q-LA-49 | ECT tasks synthetic | A locked static study crosses 48 fully synthetic tasks in six tool-use families | arxiv.org_pdf_2608.23623v1 | https://arxiv.org/pdf/2608.23623v1 |
| Q-LA-50 | SWE-Together size | we curate 109 repository-level tasks from 11,260 recorded sessions | arxiv.org_pdf_2606.29957v1 | https://arxiv.org/pdf/2606.29957v1 |
| Q-LA-51 | SWE-chat share of SWE-Together | SWE-chat (Baumann et al., 2026) Sessions spanning multiple agent 5,851 48 | arxiv.org_pdf_2606.29957v1 | https://arxiv.org/pdf/2606.29957v1 |
| Q-LA-52 | Conversion rate | 109/11,260 sessions pass the filters and are converted into executable tasks, a conversion rate of 0.97% | arxiv.org_pdf_2606.29957v1 | https://arxiv.org/pdf/2606.29957v1 |
| Q-LA-53 | Rubric scoring | Final repository states are scored using task-specific rubrics derived from repository inspection and original-session evidence. | arxiv.org_pdf_2606.29957v1 | https://arxiv.org/pdf/2606.29957v1 |
| Q-LA-54 | Best model result | 1 Claude Opus 4.8 63% 59% 52% 0.801 1.38 74.0k 23.3 | arxiv.org_pdf_2606.29957v1 | https://arxiv.org/pdf/2606.29957v1 |
| Q-LA-55 | Weakest model result | 7 MiniMax-2.7 40% 34% 26% 0.630 2.17 43.4k 36.2 | arxiv.org_pdf_2606.29957v1 | https://arxiv.org/pdf/2606.29957v1 |
| Q-LA-56 | SWE-WhatIf sessions | we use 65 of the 109 sessions released by … SWE-Together (Wu et al., 2026b) and 24 sessions … from a newer release of SWE-chat (Baumann et al., … 2026), for 89 tasks in all. | arxiv.org_pdf_2611.21095v1 | https://arxiv.org/pdf/2611.21095v1 |
| Q-LA-57 | Pushed-back actions as labels | with agents instructed to avoid or repeat actions … that the recorded user pushed back on. SWE- … WHATIF produced the highest win rate for … avoiding these actions (66.3%), significantly | arxiv.org_pdf_2611.21095v1 | https://arxiv.org/pdf/2611.21095v1 |
| Q-LA-58 | DataClaw exports agent histories | Turn your Claude Code, Codex, and other coding-agent conversation history into structured data and publish it to Hugging Face with a single command. | raw.githubusercontent.com_peteromallet_dataclaw_main_README.md | https://raw.githubusercontent.com/peteromallet/dataclaw/main/README.md |
| Q-LA-59 | DataClaw redaction | DataClaw parses session logs, redacts secrets and PII, and uploads the result as a ready-to-use dataset. | raw.githubusercontent.com_peteromallet_dataclaw_main_README.md | https://raw.githubusercontent.com/peteromallet/dataclaw/main/README.md |
| Q-LA-60 | ProdCodeBench samples | Each curated sample consists of a verbatim prompt, a committed code change and fail-to-pass tests spanning seven programming languages. | arxiv.org_pdf_2604.01527v2 | https://arxiv.org/pdf/2604.01527v2 |
| Q-LA-61 | ProdCodeBench not released | The benchmark dataset is not publicly released. | arxiv.org_pdf_2604.01527v2 | https://arxiv.org/pdf/2604.01527v2 |
| Q-LA-62 | RealClawBench release | The resulting release contains 281 exe- … cutable tasks sampled from a much larger real- | arxiv.org_pdf_2606.03889v1 | https://arxiv.org/pdf/2606.03889v1 |
| Q-LA-63 | JetBrains sessions | we collect 4,782 agent sessions of real software engineers in JetBrains | arxiv.org_pdf_2610.09633v1 | https://arxiv.org/pdf/2610.09633v1 |
| Q-LA-64 | JetBrains raw sessions not released | the raw sessions are not released | arxiv.org_pdf_2610.09633v1 | https://arxiv.org/pdf/2610.09633v1 |
| Q-LA-65 | Comments with tests | Converting NL Comments to Tests 339 481 | arxiv.org_html_2603.23448v1 | https://arxiv.org/html/2603.23448v1 |
| Q-LA-66 | Validated comments | the resulting benchmark contains 184 … pull request instances and 234 validated review comments | arxiv.org_pdf_2603.23448v1 | https://arxiv.org/pdf/2603.23448v1 |
| Q-LA-67 | Unfixed comments discarded | If the agent fails to produce a revision that passes the test within a fixed number of attempts, the instance is discarded. | arxiv.org_html_2603.23448v1 | https://arxiv.org/html/2603.23448v1 |
| Q-LA-68 | Validation agent | For validation (Section 4.2.4), we use Claude Code with Sonnet-4.6 backend as the coding agent. | arxiv.org_html_2603.23448v1 | https://arxiv.org/html/2603.23448v1 |
| Q-LA-69 | Review tools' pass rates | the automated review tools achieve pass rates ranging … from 20.1% to 32.1%, whereas human reviewers achieve a pass rate | arxiv.org_pdf_2603.23448v1 | https://arxiv.org/pdf/2603.23448v1 |
| Q-LA-70 | Union of tools | four review tools. Taking the union across all four tools, 97 out of … the 234 tests were passed by at least one tool (41.5%) | arxiv.org_pdf_2603.23448v1 | https://arxiv.org/pdf/2603.23448v1 |
| Q-LA-71 | One revision after review | patches marked request-changes are returned to the original PR generator with the review feedback for one revision. | arxiv.org_pdf_2607.06065v1 | https://arxiv.org/pdf/2607.06065v1 |
| Q-LA-72 | Weakest generator nearly doubles | for Qwen3-30B-A3B, agentic review raises RRR from 44.1% under the best single-turn setting to 52.6%, and from the 27.5% no-review baseline to 52.6% overall | arxiv.org_pdf_2607.06065v1 | https://arxiv.org/pdf/2607.06065v1 |
| Q-LA-73 | Opus 4.6 reviewer row | 100 75.6 75.2+3.0 100 80.5 67.3+16.4 100 89.4 52.6+25.1 | arxiv.org_pdf_2607.06065v1 | https://arxiv.org/pdf/2607.06065v1 |
| Q-LA-74 | SWE-Review-Bench composition | SWE-Review-Bench totals 1,384 PRs (GLM- … 5: 72.2% resolve rate, n=500; Qwen3-Coder-30B-A3B: 50.9%, n=462 | arxiv.org_pdf_2607.06065v1 | https://arxiv.org/pdf/2607.06065v1 |
| Q-LA-75 | Plausible fixes | Our approach produces plausible fixes for 96.8% of the warnings | arxiv.org_pdf_2509.11787v5 | https://arxiv.org/pdf/2509.11787v5 |
| Q-LA-76 | Correct fixes | Manual inspection of 291 cases reveals a correct-fix rate of 86.3% | arxiv.org_pdf_2509.11787v5 | https://arxiv.org/pdf/2509.11787v5 |
| Q-LA-77 | CodeCureAgent model | As the LLM, we use GPT-4.1 mini (version 2025-04-14) from OpenAI. | arxiv.org_pdf_2509.11787v5 | https://arxiv.org/pdf/2509.11787v5 |
| Q-LA-78 | Cycle budgets | The maximum number of cycles is set to 20 and 40 for the classification and repair sub-agents | arxiv.org_pdf_2509.11787v5 | https://arxiv.org/pdf/2509.11787v5 |
| Q-LA-79 | Agent may edit failing tests | avoid regressions, or alternatively adjust failing test cases if they reflect incorrect expectations. | arxiv.org_pdf_2509.11787v5 | https://arxiv.org/pdf/2509.11787v5 |
| Q-LA-80 | Meta production rate | When we roll LargeLSFT into production, we see an ActionableToApplied rate of 19.7%, which is a 9.2pp improvement over GPT-4o. | arxiv.org_pdf_2507.13499v1 | https://arxiv.org/pdf/2507.13499v1 |
| Q-LA-81 | Applied means author accepted | The total number of actionable comments that lead to an … AI patch that the author accepts and includes in the codebase | arxiv.org_pdf_2507.13499v1 | https://arxiv.org/pdf/2507.13499v1 |
| Q-LA-82 | GPT-4o production rates | We see an ActionableToApplied rate of 10.71% vs 10.53%, for | arxiv.org_pdf_2507.13499v1 | https://arxiv.org/pdf/2507.13499v1 |
| Q-LA-83 | Safety trial slowed reviews | we see a large regression with reviewers taking over 5% longer to conduct reviews | arxiv.org_pdf_2507.13499v1 | https://arxiv.org/pdf/2507.13499v1 |
| Q-LA-84 | Autofix count | It has fixed more than 460,000 security alerts in 2025, reaching resolution in 0.66 hours on average compared to 1.29 hours without Autofix. | github.blog_security_application_security_github_expands_application_security_coverage_with_ai_powered_detections_ | https://github.blog/security/application-security/github-expands-application-security-coverage-with-ai-powered-detections/ |
| Q-LA-85 | Agentic autofix reruns analysis | it explores relevant files, proposes a fix, and reruns the original analysis to confirm the fix closes the alert before opening a pull request for your review. | github.blog_changelog_2026_07_10_agentic_autofix_for_code_scanning_alerts_in_public_preview_ | https://github.blog/changelog/2026-07-10-agentic-autofix-for-code-scanning-alerts-in-public-preview/ |
| Q-LA-86 | Review loop in purposive sample | analyzed a random and purposive sample of 60 agent-authored pull … nant success pattern is an actionable review loop, accounting for 32 | arxiv.org_pdf_2602.19441v1 | https://arxiv.org/pdf/2602.19441v1 |

## New primary sources

- Wang, Wang & Wu, "The Unreliable Progress Bar: Can LLM Agents Reliably Report Task Progress Throughout Execution?", 8 Sep 2026, https://arxiv.org/pdf/2609.08589v1
- Badertdinov & Golubev (Nebius), "Interpreting Coding Agents Through Their Behavioral Trajectories", 12 Nov 2026, https://arxiv.org/pdf/2611.17440v1
- Zhang, Zhu, Lin, Cardie, Ding & Zhou (Cornell, Alibaba), "Rethinking Verification in Agent Harnesses", 25 Oct 2026, https://arxiv.org/pdf/2610.34577v1
- Gao (Alibaba Cloud), "When Passing Checks Do Not Establish Completion: Evidence Interpretation in Coding Agents", 17 Nov 2026, https://arxiv.org/pdf/2611.22835v1
- Wu et al. (Meta), "SWE-Together: Evaluating Coding Agents in Interactive User Sessions", 29 Jun 2026, https://arxiv.org/pdf/2606.29957v1
- Wang et al. (NTU, Huawei), "SWE-Review: Closing the Loop on Issue Resolution with Agentic Code Review", 7 Jul 2026, https://arxiv.org/pdf/2607.06065v1
- Zhang et al. (NUS, Zhejiang, SonarSource), "Code Review Agent Benchmark" (c-CRAB), 24 Mar 2026, https://arxiv.org/pdf/2603.23448v1 and https://arxiv.org/html/2603.23448v1
- Joos, Bouzenia & Pradel, "CodeCureAgent: Automatic Classification and Repair of Static Analysis Warnings", v5 (first version 15 Sep 2025), https://arxiv.org/pdf/2509.11787v5
- Gao, Yang & Yang (Alibaba Cloud), "Looping Is Not Reliability: State-Bound Evidence and Typed Revision Contracts for Agentic Code Repair", 27 Jul 2026, https://arxiv.org/pdf/2607.24604v1
- Xu, Li, Wang, Yang & Chen (Concordia), "Preventing Premature Commitment in Coding Agents with an Evidence-Conditioned Execution Layer" (ECLoop), 30 Jul 2026, https://arxiv.org/pdf/2607.28815v1
- RETRACE, "Independent Patch Verification for Coding Agents with a Bidirectional Reconstruct-and-Verify Framework" (Concordia), 9 Aug 2026, https://arxiv.org/pdf/2608.08950v1
- Rodrigues, Rodrigues & Reddy G, "Done Is Not Correct: Measuring Silent Failures and Self-Verification Calibration When LLM Agents Take CAD Actions", 6 Nov 2026, https://arxiv.org/pdf/2611.10063v1
- "When May an Agent Stop? Evidence-Carrying Termination for Tool-Using LLMs", Aug 2026, https://arxiv.org/pdf/2608.23623v1
- "Termination Lag: Coding Agents Solve Early but Stop Late", Nov 2026, https://arxiv.org/pdf/2611.14960v1 (seen by r13 part HD, not in evidence.md)
- "Done, But Still Working: Anytime Evaluation of When Coding Agents Should Stop", Nov 2026, https://arxiv.org/pdf/2611.22901v1
- "SWE-WhatIf: Simulating Real Users of Coding Agents from Recorded Sessions", 16 Nov 2026, https://arxiv.org/pdf/2611.21095v1
- Jha et al. (Meta), ProdCodeBench / REAP, v2, https://arxiv.org/pdf/2604.01527v2
- RealClawBench, "Live OpenClaw Benchmarks from Real Developer-Agent Sessions", 2 Jun 2026, https://arxiv.org/pdf/2606.03889v1
- "Coding-Agent Benchmarks Should Match Their Users' Task Flows" (JetBrains Production Sessions), Oct 2026, https://arxiv.org/pdf/2610.09633v1
- DataClaw README (open-source tool; undated repository file, read 2026-11-20), https://raw.githubusercontent.com/peteromallet/dataclaw/main/README.md
- Maddila et al. (Meta), "AI-Assisted Fixes to Code Review Comments at Scale" (MetaMateCR), 17 Jul 2025, https://arxiv.org/pdf/2507.13499v1
- Nachuma & Zibran, "When AI Teammates Meet Code Review", 23 Feb 2026, https://arxiv.org/pdf/2602.19441v1
- GitHub, "GitHub expands application security coverage with AI-powered detections" (blog, 23 Mar 2026), https://github.blog/security/application-security/github-expands-application-security-coverage-with-ai-powered-detections/
- GitHub Changelog, "Agentic autofix for code scanning alerts in public preview", 10 Jul 2026, https://github.blog/changelog/2026-07-10-agentic-autofix-for-code-scanning-alerts-in-public-preview/

## Unreachable

- None. Every URL in `checks/r17/urls-LA.txt` was fetched.

## Not covered

- **Stayed off r16's topic.** "Truthgate" (2611.23335, on r16's URL list) records 5 of 40 rollouts writing a "tests pass" report before running tests. "When Do Agent Loops Mistake Stagnation for Progress?" (2607.25152v1, fetched) frames self-evaluation as reward hacking, and its agent is not clearly a coding agent. Neither is used.
- **Fetched but not used.** AgentFaultBench (2611.20711v1): a GitLab tool-fault benchmark with LangGraph and CrewAI agents, not coding agents.
- **Known sources kept without new quotes.** Failure as a Process (2607.09510) reports a share of "fabricated success" among failed trajectories that evidence.md does not hold. It is known, so no new quote was added; a later check could add it. "From Faulty Claims to Incorrect Patches" (2610.32338) was seen by r13 but is about reasoning claims, not completion.
- **Not read.** The Hugging Face pages of DataClaw, Pi-staging and Hyperswitch datasets. Their sizes come from SWE-Together's table. The c-CRAB drop from 481 to 234 also includes test-quality losses, so 48.6% is not a clean fix rate.
- **MetaMateCR inconsistency.** The text gives ShownToApplied for GPT-4o as 18.90%, while the table shows 19.90%; neither is used. The paper is from Jul 2025, inside the 2025–2026 window, but its fixer is a single model call, not an agent.
