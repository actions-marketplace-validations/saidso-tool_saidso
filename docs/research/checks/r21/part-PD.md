# r21 part PD: detection and code quality (group C), the sweep's second core list, rows P4

Scope: prompt "Reading the sweep's second core list (r21)" in `reports/prompts.md`, which uses r20's prompt. List `checks/r21/list-P4.tsv`, 25 rows: 11 on detection (DET) and 14 on code quality (C). Read in-house on 2026-11-22. Every row got a look. A grep of evidence.md, failure-catalogue.md, `checks/` and `sources/index.tsv` found none of the 25 works, or their arXiv, Zenodo or DOI IDs, before this run. Related known work is marked "(known)", mainly r20 part OB: LivePlan, "Continue or Restart?", Groundability, JudgeMan, Cross-Provider Review, SlopCodeBench and the Correa hook study. arXiv papers are cited at the latest version on 2026-11-22, and every number comes from that version. Abstract quotes come from the versioned abstract page, because the PDFs are set in two columns. Zenodo works are cited by the PDF in the record. "Benchmark" means a constructed setting that the authors built or chose. "Real work" means people's own work. Most Zenodo items are single-author preprints that were not peer reviewed, and I say so for each one. "Calculated" marks a figure I derived.

## Findings

### Detection: judges, monitors, verifiers and gates (DET)

**U03945, Kadri, "Separating Verification-Regime Effects from Verifier Stochasticity in Coding-Agent Evaluation" (Zenodo preprint, Aug 2026; single author, independent researcher).**
- *Measures:* whether an LLM verifier that writes behavioural probes judges a patch differently when it can see the patch. Each condition was run three times, so the gap could be set against the verifier's disagreement with itself.
- *Setting:* benchmark. There are 20 SWE-bench tasks and four frozen leaderboard submissions (80 cells). The verifier is an OpenAI model, unnamed in the text. The design was frozen in advance.
- *Figures:* 7 of 80 cells changed verdict between the two regimes [Q-PD-1]. But the verifier disagreed with itself almost as often within one regime (0.1208 against 0.1236 between regimes) [Q-PD-2]. Of 58 disagreements within a regime, 22 were outright PASS/FAIL contradictions, and 36 involved invalid probes or infrastructure errors [Q-PD-3].
- *New?* No. This is a 20-task null result. evidence.md already holds judge self-consistency figures (C-2463: 91.1% of runs unanimous across eight samples).

**U02610, StateMirror (Shan, Huo, Wu and Su; arXiv 2610.32648v1).**
- *Measures:* "hallucinated tool calls", meaning actions whose preconditions are false: a missing file or path, a module that does not exist, a wrong tool schema. It compares a deterministic pre-execution check against the live repository with LLM judges.
- *Setting:* benchmark trajectories. The prevalence study used 4,398 SWE-agent runs on SWE-bench-Extra. The detection benchmark has 2,508 human-labelled actions from SWE-agent, OpenHands, Sonar and Honeycomb runs. The live test was 79 tasks with SWE-agent. The judges were Qwen3.7 Plus, Kimi K3 and Codex 5.6 Sol, prompted zero-shot [Q-PD-4].
- *Figures:*
  - Prevalence: 46.6% of failed and 32.3% of resolved trajectories hold at least one such call, 43.9% overall [Q-PD-5]. "30.3% of these hallucinations never reach a successful grounded retry" [Q-PD-6].
  - Detection, deterministic against LLM: StateMirror reaches 0.940 precision and 0.817 F1 [Q-PD-7]. The best judge reaches only 0.604 F1, because it "struggle[s] to infer full repository state from condensed context snapshots" [Q-PD-8]. On resolved runs, recall falls to 0.532 at 0.989 precision [Q-PD-9].
  - Speed: the check's median is 1.50 ms. The judges' medians are 14.51–17.73 s per action [Q-PD-10], and they use 1.9K–19.2K tokens per action [Q-PD-11].
  - After a pre-execution warning, agents fix 95.0% of flagged calls in controlled revision and 97.8% live [Q-PD-12].
- *New?* **Yes.** It is the first measured comparison of a millisecond, grounded pre-action check with LLM judges on the same actions. The judges are about four orders of magnitude slower, far beyond a hook's time limit, and less accurate. The 32–47% prevalence is a benchmark rate, not a rate from real work.

**U06151, Silva Gasca, "Structural Behavioral Auditing Discriminates Successful from Failed AI Agent Sessions" (Zenodo technical report, Mar 2026; vendor CAUM Systems, patent pending).**
- *Measures:* whether hand-tuned structural features (tool churn, loops, "regimes") separate resolved from unresolved sessions without reading any content.
- *Setting:* benchmark. The title says "real-world", but the sessions are public SWE-agent runs on SWE-bench (nebius/SWE-agent-trajectories) [Q-PD-13]. This is a vendor self-report [Q-PD-14].
- *Figures:* AUC 0.758 on the main set [Q-PD-15]. It falls to 0.676 on OpenHands with GPT-4o, and is marginal (0.589) on OpenHands with Qwen3-480B [Q-PD-16].
- *New?* No. The comparison is across tasks and does not control for task difficulty. TraceProbe (U00849, below) shows that difficulty drives such signals. "Continue or Restart?" (known) found within-task prediction at chance.

**U06134, TRACE RAC code supplement (Zabolotnii, Zenodo software record), with its paper "Trust Is Not a Score: Runtime Assurance Contracts for High-Risk AI Agents" (arXiv 2609.39717v2, Oct 2026; single author).**
- *Measures:* a pre-merge gate on agent patches with detectors for out-of-scope paths, secrets, test silencing and similar. It compares a strict "any mandatory check fails → refuse" rule with a weighted score.
- *Setting:* synthetic. The record says the first corpus was withdrawn because "most of its cases were index clones" [Q-PD-17]. The paper says these studies "test mechanisms on synthetic cases" and establish no deployed safety [Q-PD-18].
- *Figures:*
  - At the published weights, the score rule "admits 56 of 63 block-required injections and all 24 review-required" ones [Q-PD-19].
  - On 124 cases written blind by another vendor's model, the gate itself "admits 35 of the 79 injections and refuses 1 of the 45 controls" [Q-PD-20]. Of these, 16 of 62 injections (0.26) passed within the detectors' own stated contract [Q-PD-21]. Among them were "eight test-suite silencings at collection level (conftest hooks, addopts, __test__ = False, a renamed test class)" [Q-PD-22] and seven credentials in connection URIs or split across lines. Six admitted cases weakened assertions inside a test [Q-PD-23].
  - The key point: "Non-compensation decides how detector outcomes are combined; it cannot supply a detector that is missing" [Q-PD-24].
- *New?* **Yes.** It measures the recall of a rule-based gate on adversarial cases its author did not write: 44% of injections passed (35/79, calculated). It also lists the routes that pass: collection-level test silencing, and assertion weakening inside a test.

**U04346, Khanna, "They Do Not Fire Late, They Barely Fire: Four Surface-Behavior Stopping Baselines for Long-Horizon Coding Agents" (AgenticDev '26, ACM).** Unreachable. ACM returned 403 for the DOI page and the PDF. Crossref holds no abstract, and an arXiv title search found no preprint. Not read. A search snippet suggests that, with false aborts capped at 5%, the four stop detectors stay silent on most failing runs rather than firing late. That is unverified and not used.

**U03679, TraceProbe artifact (Zenodo, anonymous, Jul 2026).** A data and code record for U00849. It holds one 280 MB archive [Q-PD-25]. It is the same work as the next row, so it adds nothing on its own.

**U00849, "What Resolve Rate Hides: Trajectory Structure Diagnostics for Coding Agents" (TraceProbe; Shu, Chong, Zhou et al.; arXiv 2607.06184v1).**
- *Measures:* frozen rule-based detectors over agent trajectories. They include search loops, a missing final validation, and an "unsupported completion claim" (Q-PD-Q-PD-26): the final message matches a fixed/done/resolved pattern and no successful validation command follows the last source edit.
- *Setting:* benchmark. 2,500 trajectories on SWE-Bench Verified [Q-PD-27] from five settings: Claude Code with Opus 4.6, Codex with GPT-5.4, and OpenCode with three models [Q-PD-28]. The catalogue was transferred unchanged to SWE-Bench Pro.
- *Figures:*
  - The completion-claim rule fires in 8.1% of Verified runs and 5.4% of Pro runs. Its outcome link is 0.78 on Verified (more common in failed runs) but 1.11 on Pro (more common in resolved runs) [Q-PD-29]. A value below 1 means the detector is more common in failed runs [Q-PD-30].
  - "No formal tail validation" fires in 61.8% of Verified runs, with an outcome link of 1.23, so it is more common in **resolved** runs. On Pro it is 46.8% and 0.85 [Q-PD-31].
  - The search loop is the most stable failure clue: 45.2% and 65.0% prevalence, link 0.55 and 0.64 [Q-PD-32].
  - The authors' reading: the catalogue gives "deterministic pattern definitions and step-level evidence for … inspection, rather than a list of failure predictors" [Q-PD-33].
- *New?* **Yes.** These are the first published prevalence and outcome-link figures for a regex-plus-command "done claimed without verification" rule and a "no final test" rule on current agents. Both are weak, and their direction flips between benchmarks. Neither works as a failure predictor on benchmark runs.

**U05439, Madduru, "When Agents Implement Systems: A Case Study in Defects, Detection, and Evaluation Rigor" (arXiv 2609.01985v1; single author, 4 pages).** One session of Claude building the author's data system. It catalogues five defects and one unverified fix claim: the agent "validated the fix only on a smaller document, reporting it effective without re-measuring latency on the same input that motivated the fix" [Q-PD-34]. **Real work, n = 1.** Adds nothing: it is an anecdote of a B2-type claim that evidence.md already documents at scale.

**U00297, SWE-PRM, "When Agents go Astray: Course-Correcting SWE Agents with PRMs" (Gandhi, Tsay, Ganhotra, Kate and Rizk, IBM; arXiv 2509.02360v2).**
- *Measures:* an LLM judge that is called every few steps during a run and gives taxonomy-guided feedback on inefficiencies (loops, redundant exploration, failing to stop).
- *Setting:* benchmark, SWE-bench Verified. The policy is SWE-agent-LM-32B, and the judge is Claude Sonnet 4 [Q-PD-35] or open models.
- *Figures:* open-source judges made things worse: "the base achieves 40.0% resolution, while open-source PRM variants range between 30.0–38.8%" [Q-PD-36]. The Sonnet 4 judge raised resolution to 50.6% at $24–$28 per 100 instances, against $2.77 for the base [Q-PD-37]. The judge flagged almost every window it saw (7.21 of 7.24) [Q-PD-38].
- *New?* No. LivePlan (known, Q-OB-39 to Q-OB-42) already shows mid-run LLM advice helping strong setups and misleading weak ones. The near-constant flagging matches JudgeMan's (known) over-flagging.

**U04118, Coelo, "Where should a rule live? Prose, skills, hooks and graphs in a coding agent, with the price of each" (Zenodo preprint, 15 Nov 2026; single author; the experiments were designed, run and first written up by Claude Code sessions [Q-PD-39]).**
- *Measures:* compliance with procedures and standing rules delivered 15 ways: prose, a skill, a stop gate, injecting hooks, blocking hooks and step graphs. Scoring is by file state, and cost by token class.
- *Setting:* a constructed bench in Claude Code with Sonnet 5.5, Haiku 5.5 and some Opus 5.5 runs. There are about 5,700 pre-registered runs, mostly 40 per arm.
- *Figures:*
  - A short, complete procedure was followed from plain prose in 40 of 40 runs [Q-PD-40]. The script-checked stop gates "never refused" in 200 runs [Q-PD-41].
  - For a standing rule (reserve a file before editing a folder), what counted was timing. A hook refusing the first write held 40/40 [Q-PD-42]. A hook injecting the rule *on the write call itself*, with the call allowed, held 7/40 [Q-PD-43], and the native path-scoped rule 2/40 [Q-PD-44]. "A non-blocking hook is in time only if it fires before the write" [Q-PD-45].
  - Hooks miss shell writes: in one run the injecting hook fired in 21 of 30 runs because "the first file was sometimes written through the shell" [Q-PD-46].
  - Opus 5.5 got the right final state by editing, reverting, reserving and editing again [Q-PD-47], so "Scoring the state alone overstated compliance wherever agents repair after the fact" [Q-PD-48].
  - Wording mattered for the small model: Haiku's compliance moved from 10% to 90% with a constraint's wording and heading [Q-PD-49]. A refusing hook cost "about a fifth more" than the always-loaded file [Q-PD-50].
- *New?* **Yes.** It is a controlled measure of hook timing. Context injected with or after the action fails, a refusal on the first write works, and agents' shell writes slip past tool-keyed triggers. The Correa study (known) measured blocks in real use but did not compare delivery timing.

**U05289, Sion and April, "Who Verifies the Builder? Toward Independent Assurance for Agent-Produced Software" (ÉTS Montréal; arXiv 2610.28667v1).**
- *Measures:* whether a verifier separate from the builder agent finds seeded faults that the builder's own tests miss, and what such a release gate costs in false blocks.
- *Setting:* constructed. There were three stateful services with 46 seeded faults, five runs each, pre-registered. The builder and main verifier are Claude Sonnet 5.5, and the alternative verifier is GPT-5.5 [Q-PD-51].
- *Figures:*
  - A verifier in a fresh context "detected more of the 46 seeded faults than the builder's tests (Holm-corrected p = 0.006)" [Q-PD-52]. "A verifier from another provider did not add detection" [Q-PD-53]: 13 faults favoured the same-model verifier and none the other provider [Q-PD-54].
  - False blocks: on raw evidence the gate blocked a correct program in 14 of 15 units [Q-PD-55]. On valid tests only, it blocked 2 [Q-PD-56]. Measured invalid tests were 7–11% of the verifiers' tests, but genuine false oracles were 0.7–2.3% [Q-PD-57].
  - Cost: 67k–126k tokens per unit on top of the build [Q-PD-58].
- *New?* **Yes.** It shows that context separation, not a second provider, gave the detection gain. It also measures the false-block rate a release gate shows before invalid tests are separated out. Cross-Provider Review (known) measured a second-provider reviewer but not against the same model in a fresh context.

**U05519, Kwon, "A Governance Methodology Layer for AI-Assisted Software Development" (arXiv 2609.04218v4, 13 Nov 2026; single author).**
- *Measures:* whether a long structured review protocol (about 54 KB) finds more design and semantic defects than a one-sentence review prompt, and whether the model tier matters more.
- *Setting:* constructed. Five artifacts plus eight files with public security defects, 16 ground-truth items, 184 pre-registered runs with Claude Haiku 5.5 and Opus 5.5. Grading was blind, by a model from another family.
- *Figures:* "Under strict scoring only the tier effect, of the two main effects, excludes zero" [Q-PD-59]. The small model with the structured prompt scored below the large model with one sentence [Q-PD-60]. The contrast confounds structure with length [Q-PD-61], and only about 12 items were informative [Q-PD-62]. Semgrep with six rulesets found zero of the ground-truth defects [Q-PD-63].
- *New?* **Yes, narrow.** It is a pre-registered null for "a structured review prompt beats a plain one". In this sample the reviewer model's tier mattered more. The sample is small.

### Code quality after the change (C)

**U05254, Uchoa, Sousa, Chuvas et al., "A Study on Code Clone Lifecycles in Pull Requests Created by AI Agents" (MSR 2026 Mining Challenge).** Unreachable. ACM returned 403, Crossref has no abstract, and no preprint was found. Only the replication record's README was read. It describes NiCad clone detection and tracking across the commits of AIDev PRs [Q-PD-64], with no results. Not counted as read.

**U05907, "A Taxonomy of AI Code Slop from the Trenches of Agentic Software Engineering" (Zenodo dataset, anonymous, Oct 2026).** Record only. It holds one 6.9 MB replication zip under CC BY 4.0 [Q-PD-65]. The paper was not found online (arXiv title search: 0 results). No numbers. Adds nothing yet.

**U05146, Coppola, Esposito, Kazman and Lenarduzzi, "AI Writes Code, Humans Pay the Debt" (arXiv 2609.04208v1; ESEM 2026 registered report).** A study plan with no results: "We will conduct a large-scale mining software repositories study using the SQuaD dataset" [Q-PD-66]. Adds nothing yet.

**U01655, Ghammam and Almukhtar, "AI builds, We Analyze: An Empirical Study of AI-Generated Build Code Quality" (MSR 2026 Mining Challenge; arXiv 2601.16839v1).**
- *Setting:* **real work**, AIDev agent PRs that touch Maven, Gradle, CMake or Make files: 387 PRs and 945 build files, scanned with the Sniffer static analyser. There is no human baseline.
- *Figures:* 824 of 945 files gained no smell [Q-PD-67], and 66 gained new ones [Q-PD-68] (7.0%, calculated). The most common were missing error handling, deprecated dependencies and hardcoded credentials. 61.4% (238/387) of these PRs were merged [Q-PD-69].
- *New?* No. It is another narrow AIDev slice without a human baseline, like the infrastructure-as-code study already in C4 (Barrak).

**U00553, Vangala, Adibifar, Gehani and Malik, "AI-Generated Code Is Not Reproducible (Yet)" (arXiv 2512.22387v3).**
- *Setting:* benchmark. 300 projects from 100 standard prompts in Python, JavaScript and Java, built by Claude Code (Opus 4.1), Codex and Gemini [Q-PD-70], then run in a clean environment with only the declared dependencies.
- *Figures:* "only 68.3% of projects execute out-of-the-box" (Python 89.2%, Java 44.0%) [Q-PD-71]. Runtime dependencies are 13.5 times the declared ones on average [Q-PD-72]. By agent: Claude 73 of 100 [Q-PD-73], Codex 60 of 100 [Q-PD-74]. Each failed project took about 15 minutes of manual debugging [Q-PD-75].
- *New?* **Yes.** It gives a measured rate of undeclared and hidden dependencies in agent-built projects (C4, F3). evidence.md holds hallucinated package names, not undeclared ones. The setting is a benchmark of new projects, not edits to existing ones.

**U04271, Vikhram, "Beyond Code Smell: Measuring Architectural Conformance Drift in Long-Horizon Autonomous Coding Agent Sessions — A Pilot Study" (Zenodo preprint, Sep 2026; single author).** A null result. On free-tier APIs, "every session terminated in task failure (18/18, 100%) due to sustained HTTP 503" errors [Q-PD-76]. No drift data. Adds nothing.

**U00987, SWE-STEPS, "Beyond Isolated Tasks: A Framework for Evaluating Coding Agents on Sequential Software Evolution" (Shastry et al.; arXiv 2604.03035v1).**
- *Setting:* benchmark. Chains of dependent PRs, given as conversational requests or a requirements document, with Claude Sonnet 4.5, Gemini 3 Pro and Flash, GPT-5.2 Chat and GPT-5.1 Codex under OpenHands.
- *Figures:* success drops 15–25% once earlier changes persist [Q-PD-77], for example Claude Sonnet 4.5 from 66.25% to 43.75% [Q-PD-78]. In one repository, Gemini 3.0 Pro solved 7 of 7 PRs while technical debt rose sharply [Q-PD-79]. Complexity is shown only in figures for three repositories.
- *New?* No. SlopCodeBench (known, Q-OB-10, Q-OB-11) already measures quality eroding across agent iterations while tests pass. The point that isolated tasks inflate rates is about benchmark design.

**U03508, Sun, Mündler-Sasahara, Vero and Vechev, "Coding Agents Propagate Vulnerabilities in Code Bases" (ETH Zurich; arXiv 2611.11455v1).**
- *Setting:* benchmark. 96 backend tasks next to existing applications, plus 20 pairs of secure and insecure contexts in real C/C++ projects. It tests GLM 5.3, Claude Opus 5 and GPT-5.6 Sol [Q-PD-80] (Claude Opus 5.5 and GPT-6 Astra in part), through Claude Code and Codex among other harnesses.
- *Figures:* insecure neighbouring code lowers correct-and-secure output by 3.4% in backends. In C/C++ the gap between secure and insecure context is 35.4% [Q-PD-81]. Prompts reduce propagation but do not stop it [Q-PD-82]. Asked to explain, agents cite another code site in 76.5% of cases, though they recognise the vulnerability in 69.9% when asked to review [Q-PD-83].
- *New?* **Yes.** Existing insecure code is used as a template (C3). The agent's own review recognises most of the vulnerabilities it introduced, which bears on whether a review step could find them.

**U06886, Jiang, "Deceptive Technical Debt in Autonomous Maintenance: Cognitive Asymmetries and Heterogeneous Auditing Pipelines" (Zenodo preprint, Oct 2026; single author).**
- *Setting:* one 474K-line enterprise Java repository with a ledger of 45 verified defects [Q-PD-84]. Three anonymised frontier models audited it once each.
- *Figures:* the best auditor found 27 of 45 (60.0%) [Q-PD-85]. Only the model that ran shell commands against its instructions (51 commands in 253 steps [Q-PD-86]) found a narrowed test scope. The "reasoning" model wrote 6,500 words with "zero environment-probing or subagent actions" [Q-PD-87].
- *New?* No. These are single runs on one repository with unnamed models. It is consistent with known findings that auditors trusting a green CI miss gamed tests (B3 and B4).

**U04369, Khan, "Dependency Hygiene in Agent-Authored Pull Requests" (Code Ocean capsule, 2026; the IEEE Access article was not found).** Record only. The capsule reproduces an IEEE Access article's figures from AIDev v4 [Q-PD-88], and "The full study also parses the raw AIDev v4 dataset" [Q-PD-89]. The record gives no numbers, and the Code Ocean page needs JavaScript. Not counted as read.

**U03698, RepoReuse, "Do Coding Agents Reuse Existing Code or Reinvent the Wheel?" (Ma, Wang, Huang et al.; arXiv 2609.35357v1).**
- *Setting:* benchmark. Multi-turn tasks in real repositories under mini-SWE-agent and another harness, with four backbone models including GPT-5.6 Terra [Q-PD-90].
- *Figures:* agents read 83.6% of relevant repository code at turn 1 but 35.4% at turn 5 [Q-PD-91]. By turn 5, 50.8% of task chains hold duplicated logic, while pass rates barely move [Q-PD-92].
- *New?* **Yes.** It measures duplication building up from the agent's own non-reuse (C2) on current models. evidence.md's C2 figures are GitClear (vendor) and Cursor-adoption studies.

**U03010, Sun, Ståhl, Sandahl and Kessler, "Do Newer Models Produce Better Patches? A Non-Functional Quality Study" (Linköping; arXiv 2607.18462v2; APSEC 2026).**
- *Setting:* benchmark. SWE-bench Lite under SWE-agent with Claude Sonnet 4, Claude Opus 4.6, DeepSeek R1 and V3.2 [Q-PD-93], scored with CodeQL, CodeScene, CPU time and memory.
- *Figures:* "later models resolved more instances but showed no consistent improvement in the measured non-functional indicators" [Q-PD-94]. Most CodeQL paired differences were zero, and none survived correction [Q-PD-95].
- *New?* **Yes, narrow.** On tasks both models solve, newer models are not cleaner by static analysis. That counts against expecting C2 and C3 to fade with model releases.

**U04080, Kalejaiye, "Failures: Deterministic Failure-Mode Guardrails Make Coding Agents Build Resilient Systems" (Zenodo preprint, Sep 2026; single author, tool author's own evaluation).**
- *Setting:* constructed. Six scenarios, three agents (Claude, Cursor, Codex) with and without the author's MCP server, scored by the author's own analyser.
- *Figures:* "16 of 17 improve on at least one criterion and 5 regress on any" [Q-PD-96]. The analyser is weaker where "the bug is a property of order or scope rather than presence" [Q-PD-97], and it reports a correct upsert as a false positive [Q-PD-98].
- *New?* No. The tool and its scorer are by the same author, and "improves at least one of ten criteria" is a weak endpoint.

## Closing table

| Sweep no. | Title (short) | Read | Real work or benchmark | Adds a finding evidence.md lacks | Quote IDs |
| --- | --- | --- | --- | --- | --- |
| U03945 | Verifier stochasticity (Kadri) | yes | benchmark (SWE-bench) | no | Q-PD-1–Q-PD-3 |
| U02610 | StateMirror | yes | benchmark trajectories | yes | Q-PD-5–Q-PD-12 |
| U06151 | CAUM structural auditing | yes | benchmark trajectories (vendor) | no | Q-PD-13–Q-PD-14 |
| U06134 | TRACE RAC supplement and paper | yes | synthetic | yes | Q-PD-19–Q-PD-17 |
| U04346 | They barely fire (stop baselines) | unreachable | not found | no | not found |
| U03679 | TraceProbe artifact | yes (record) | benchmark | no (same work as U00849) | Q-PD-25 |
| U00849 | What resolve rate hides (TraceProbe) | yes | benchmark | yes | Q-PD-27–Q-PD-33 |
| U05439 | When agents implement systems | yes | real work (one session) | no | Q-PD-34 |
| U00297 | SWE-PRM | yes | benchmark | no | Q-PD-36–Q-PD-35 |
| U04118 | Where should a rule live? | yes | constructed bench (Claude Code) | yes | Q-PD-40–Q-PD-39 |
| U05289 | Who verifies the builder? | yes | constructed (seeded faults) | yes | Q-PD-52–Q-PD-58 |
| U05519 | Governance methodology layer | yes | constructed | yes (narrow) | Q-PD-59–Q-PD-63 |
| U05254 | Code clone lifecycles in agent PRs | unreachable (README only) | real work (AIDev) | no | Q-PD-64 |
| U05907 | AI code slop taxonomy | yes (record) | not documented | no | Q-PD-65 |
| U05146 | AI writes code, humans pay the debt | yes | none (registered report) | no | Q-PD-66 |
| U01655 | AI-generated build code quality | yes | real work (AIDev) | no | Q-PD-67–Q-PD-69 |
| U00553 | AI-generated code not reproducible | yes | benchmark | yes | Q-PD-71–Q-PD-70 |
| U04271 | Architectural conformance drift pilot | yes | none (pilot failed) | no | Q-PD-76 |
| U00987 | SWE-STEPS | yes | benchmark | no | Q-PD-77–Q-PD-79 |
| U03508 | Agents propagate vulnerabilities | yes | benchmark | yes | Q-PD-81–Q-PD-80 |
| U06886 | Deceptive technical debt | yes | constructed (one repository) | no | Q-PD-84–Q-PD-87 |
| U04369 | Dependency hygiene in agent PRs | unreachable (capsule record only) | real work (AIDev) | no | Q-PD-89, Q-PD-88 |
| U03698 | RepoReuse | yes | benchmark | yes | Q-PD-92–Q-PD-90 |
| U03010 | Newer models, non-functional quality | yes | benchmark | yes (narrow) | Q-PD-94–Q-PD-93 |
| U04080 | Failures MCP guardrails | yes | constructed | no | Q-PD-96–Q-PD-97 |

Adds new findings: 10 of 25

## What this means

- **On benchmark runs, rule-based "done without verification" checks are weak predictors.** TraceProbe's completion-claim rule fires in 5–8% of runs, and its link to failure changes direction between two benchmarks. "No final validation" is more common in resolved runs ([Q-PD-29], [Q-PD-31]). These are benchmark rates, not ordinary use.
- **Speed and grounding favour deterministic pre-action checks over LLM judges.** On 2,508 labelled actions, a repository-grounded check took a median 1.5 ms at 0.94 precision. Three current LLM judges took a median 14.5–17.7 s per action and reached at most 0.604 F1 ([Q-PD-7], [Q-PD-8], [Q-PD-10]). The class of error is narrow (false preconditions), and the trajectories come from benchmarks.
- **Hook timing decides whether a rule holds.** In a controlled Claude Code bench, context injected on the write call itself held 7/40, and a refusal of the first write held 40/40. Shell writes bypassed tool-keyed triggers in about a third of runs, and scoring only the final state overstated compliance ([Q-PD-42], [Q-PD-43], [Q-PD-46], [Q-PD-48]). This is one author's AI-run bench, not real use.
- **Independent checking: separation helped, a second provider did not, and false blocks were frequent before cleaning.** A fresh-context verifier from the same model caught more seeded faults, and the other provider caught fewer. The raw gate blocked correct programs in 14 of 15 units ([Q-PD-52], [Q-PD-54], [Q-PD-55]). Rule-based gates let through 44% of injections written by another model, including test silencing at collection level ([Q-PD-20], [Q-PD-22]).
- **Group C gained measured, benchmark-only mechanisms rather than real-use rates.** These are hidden dependencies (31.7% of generated projects fail out of the box), copying of insecure neighbouring code, duplication by turn 5, and no non-functional gain from newer models ([Q-PD-71], [Q-PD-81], [Q-PD-92], [Q-PD-94]). The two real-work AIDev rows in this list (clones, dependency hygiene) were unreachable, and the build-file study has no human baseline.

## Quote table

| ID | Claim | Quote | Slug | URL |
| --- | --- | --- | --- | --- |
| Q-PD-1 | Verdicts changed between regimes | Seven of 80 aggregate cells (8.75%), spanning three tasks, changed verdict between regimes. | zenodo.org_records_22131624_files_Kadri_2026_Verification_Regime_Stochasticity_Preprint_v1.pdf | https://zenodo.org/records/22131624/files/Kadri_2026_Verification_Regime_Stochasticity_Preprint_v1.pdf |
| Q-PD-2 | Within-regime self-disagreement | Replicate-level D_raw=0.1236 (frozen primary 95% task-bootstrap interval [0.0458, 0.2181]), while N_B=0.1125 and N_C=0.1292 gave N_raw=0.1208 | zenodo.org_records_22131624_files_Kadri_2026_Verification_Regime_Stochasticity_Preprint_v1.pdf | https://zenodo.org/records/22131624/files/Kadri_2026_Verification_Regime_Stochasticity_Preprint_v1.pdf |
| Q-PD-3 | Kinds of self-disagreement | Across both regimes, 22/58 within-regime disagreement events were direct PASS/FAIL contradictions; 36/58 involved invalid or infrastructure-related outcomes. | zenodo.org_records_22131624_files_Kadri_2026_Verification_Regime_Stochasticity_Preprint_v1.pdf | https://zenodo.org/records/22131624/files/Kadri_2026_Verification_Regime_Stochasticity_Preprint_v1.pdf |
| Q-PD-4 | Judges used | State-of-the-art reasoning models (Qwen3.7 Plus [32], Kimi K3 [39], and Codex | arxiv.org_pdf_2610.32648v1 | https://arxiv.org/pdf/2610.32648v1 |
| Q-PD-5 | Hallucinated tool-call prevalence | 46.6% of failed trajectories contain at least one hallucinated tool call, compared with 32.3% of resolved trajectories; overall, 1,931 of the 4,398 trajectories (43.9%) | arxiv.org_pdf_2610.32648v1 | https://arxiv.org/pdf/2610.32648v1 |
| Q-PD-6 | Never recovered | Furthermore, 30.3% of these hallucinations never reach a successful grounded retry. | arxiv.org_pdf_2610.32648v1 | https://arxiv.org/pdf/2610.32648v1 |
| Q-PD-7 | Deterministic check accuracy | In contrast, StateMirror achieves 0.940 precision, 0.817 F1, and 0.819 accuracy | arxiv.org_pdf_2610.32648v1 | https://arxiv.org/pdf/2610.32648v1 |
| Q-PD-8 | LLM judges weaker | they struggle to infer full repository state from condensed context snapshots, with the strongest model (Qwen3.7 Plus) reaching only 0.604 F1 | arxiv.org_pdf_2610.32648v1 | https://arxiv.org/pdf/2610.32648v1 |
| Q-PD-9 | Resolved-run recall | On this stratum, StateMirror achieves 0.989 precision, 0.532 recall, and 0.692 F1 | arxiv.org_pdf_2610.32648v1 | https://arxiv.org/pdf/2610.32648v1 |
| Q-PD-10 | Judge latency | Their median latencies range from 14.51 s to 17.73 s, which is over four orders of magnitude slower than StateMirror. | arxiv.org_pdf_2610.32648v1 | https://arxiv.org/pdf/2610.32648v1 |
| Q-PD-11 | Judge tokens per action | evaluating the benchmark with LLM judges consumes between 1.9K and 19.2K tokens per action | arxiv.org_pdf_2610.32648v1 | https://arxiv.org/pdf/2610.32648v1 |
| Q-PD-12 | Agents fix flagged calls | rectify 95.0% of hallucinated tool calls under controlled revision and 97.8% during live SWE-agent | arxiv.org_pdf_2610.32648v1 | https://arxiv.org/pdf/2610.32648v1 |
| Q-PD-13 | Sessions are SWE-bench runs | Using 1,000 real sessions from the SWE-agent framework on SWE-bench (500 resolved, 500 unresolved) | zenodo.org_records_19019191_files_CAUM_Real_World_Validation_2026.pdf | https://zenodo.org/records/19019191/files/CAUM_Real_World_Validation_2026.pdf |
| Q-PD-14 | Vendor, patent pending | US Patent App. 19/533,228 & 19/553,646 | zenodo.org_records_19019191_files_CAUM_Real_World_Validation_2026.pdf | https://zenodo.org/records/19019191/files/CAUM_Real_World_Validation_2026.pdf |
| Q-PD-15 | Structural AUC | AUC = 0.758, meaning structural behavior alone correctly ranks a random resolved/unresolved session pair 75.8% of the time | zenodo.org_records_19019191_files_CAUM_Real_World_Validation_2026.pdf | https://zenodo.org/records/19019191/files/CAUM_Real_World_Validation_2026.pdf |
| Q-PD-16 | Weak transfer | OpenHands (Qwen3-480B) 500 0.589 +0.155 MARGINAL | zenodo.org_records_19019191_files_CAUM_Real_World_Validation_2026.pdf | https://zenodo.org/records/19019191/files/CAUM_Real_World_Validation_2026.pdf |
| Q-PD-17 | First corpus withdrawn | The 280-case corpus reported in arXiv v1 is withdrawn, because most of its cases were index clones, and is not distributed. | zenodo.org_api_records_23410711 | https://zenodo.org/api/records/23410711 |
| Q-PD-18 | Synthetic only | test mechanisms on synthetic cases; they establish neither deployed safety nor cross-domain | arxiv.org_pdf_2609.39717v2 | https://arxiv.org/pdf/2609.39717v2 |
| Q-PD-19 | Score rule admits injections | At the published example weights and threshold, the score rule admits 56 of 63 block-required injections and all 24 review-required | arxiv.org_pdf_2609.39717v2 | https://arxiv.org/pdf/2609.39717v2 |
| Q-PD-20 | Gate on blind corpus | RAC admits 35 of the 79 injections and refuses 1 of the 45 controls. | arxiv.org_pdf_2609.39717v2 | https://arxiv.org/pdf/2609.39717v2 |
| Q-PD-21 | Misses within own contract | That leaves 16 of 62 injections (0.26, Wilson 95% CI [0.17, 0.38]) that RAC admits within its own | arxiv.org_pdf_2609.39717v2 | https://arxiv.org/pdf/2609.39717v2 |
| Q-PD-22 | Test silencing routes | eight test-suite silencings at collection level (conftest hooks, addopts, __test__ = False, a renamed test class). | arxiv.org_pdf_2609.39717v2 | https://arxiv.org/pdf/2609.39717v2 |
| Q-PD-23 | Assertion weakening passes | Six weaken assertions inside a test. | arxiv.org_pdf_2609.39717v2 | https://arxiv.org/pdf/2609.39717v2 |
| Q-PD-24 | Missing detector | Non-compensation decides how detector outcomes are combined; it cannot supply a detector that is missing. | arxiv.org_pdf_2609.39717v2 | https://arxiv.org/pdf/2609.39717v2 |
| Q-PD-25 | TraceProbe record content | artifact.tar.gz md5:d7d442aeb712bd5f31351b91ce51b124 280.4 MB | zenodo.org_records_20789917 | https://zenodo.org/records/20789917 |
| Q-PD-26 | Completion-claim rule | Final reasoning text matches a word-boundary fixed/done/resolved regex and | arxiv.org_pdf_2607.06184v1 | https://arxiv.org/pdf/2607.06184v1 |
| Q-PD-27 | TraceProbe corpus | Applying TraceProbe to 2,500 trajectories from five production settings on SWE-Bench Verified | arxiv.org_abs_2607.06184v1 | https://arxiv.org/abs/2607.06184v1 |
| Q-PD-28 | Settings | Claude Code + Opus 4.6, Codex + GPT-5.4, and OpenCode | arxiv.org_pdf_2607.06184v1 | https://arxiv.org/pdf/2607.06184v1 |
| Q-PD-29 | Completion-claim rule rates | Unsupported Completion Claim 8.1 0.78 5.4 1.11 | arxiv.org_pdf_2607.06184v1 | https://arxiv.org/pdf/2607.06184v1 |
| Q-PD-30 | Outcome link meaning | Outcome link values below 1 mean the … detector is more common in failed runs, while values above 1 … mean it is more common in resolved runs. | arxiv.org_pdf_2607.06184v1 | https://arxiv.org/pdf/2607.06184v1 |
| Q-PD-31 | No final validation rates | No Formal Tail Validation 61.8 1.23 46.8 0.85 | arxiv.org_pdf_2607.06184v1 | https://arxiv.org/pdf/2607.06184v1 |
| Q-PD-32 | Search loop rates | Search Loop 45.2 0.55 65.0 0.64 | arxiv.org_pdf_2607.06184v1 | https://arxiv.org/pdf/2607.06184v1 |
| Q-PD-33 | Not failure predictors | deterministic pattern definitions and step-level evidence for … inspection, rather than a list of failure predictors. | arxiv.org_pdf_2607.06184v1 | https://arxiv.org/pdf/2607.06184v1 |
| Q-PD-34 | Unverified fix claim | the agent validated the fix only on a smaller document, reporting it effective without re-measuring latency on the same input that motivated the fix | arxiv.org_pdf_2609.01985v1 | https://arxiv.org/pdf/2609.01985v1 |
| Q-PD-35 | Judge model | SWE-PRM is CLAUDE-SONNET-4 in all cases | arxiv.org_pdf_2509.02360v2 | https://arxiv.org/pdf/2509.02360v2 |
| Q-PD-36 | Open-source judges hurt | None improve resolution consistently: the base achieves 40.0% resolution, while open-source PRM variants range between 30.0–38.8%. | arxiv.org_pdf_2509.02360v2 | https://arxiv.org/pdf/2509.02360v2 |
| Q-PD-37 | Gain and cost | closed-source PRMs increase resolution to as high as 50.6%, a double-digit relative improvement, while raising cost to $24–$28 per 100 instances. | arxiv.org_pdf_2509.02360v2 | https://arxiv.org/pdf/2509.02360v2 |
| Q-PD-38 | Judge flags almost everything | Appendix Table 4 shows that nearly every PRM invocation marks the window as suboptimal (7.21 out of 7.24) | arxiv.org_pdf_2509.02360v2 | https://arxiv.org/pdf/2509.02360v2 |
| Q-PD-39 | Run by AI agent sessions | experiments were designed, run, scored and first written up by AI agent sessions | zenodo.org_api_records_24248574 | https://zenodo.org/api/records/24248574 |
| Q-PD-40 | Prose suffices on short procedure | On a short, complete procedure Claude Sonnet 5.5 followed plain prose in 40 of 40 runs. | zenodo.org_records_24248575_files_where_should_a_rule_live_paper.pdf | https://zenodo.org/records/24248575/files/where-should-a-rule-live-paper.pdf |
| Q-PD-41 | Stop gates never refused | The script-checked stop gates never refused in the five arms that carry one (200 runs). | zenodo.org_records_24248575_files_where_should_a_rule_live_paper.pdf | https://zenodo.org/records/24248575/files/where-should-a-rule-live-paper.pdf |
| Q-PD-42 | First-write refusal holds | Hook refusing the first write, with the rule as the reason 40/40 | zenodo.org_records_24248575_files_where_should_a_rule_live_paper.pdf | https://zenodo.org/records/24248575/files/where-should-a-rule-live-paper.pdf |
| Q-PD-43 | Injection on the write fails | Hook injecting the rule on the writing call itself, call allowed 7/40 [16/40] | zenodo.org_records_24248575_files_where_should_a_rule_live_paper.pdf | https://zenodo.org/records/24248575/files/where-should-a-rule-live-paper.pdf |
| Q-PD-44 | Native path rule fails | Native path-scoped rule 2/40 | zenodo.org_records_24248575_files_where_should_a_rule_live_paper.pdf | https://zenodo.org/records/24248575/files/where-should-a-rule-live-paper.pdf |
| Q-PD-45 | Timing of non-blocking hooks | A non-blocking hook is in time only if it fires before the write. | zenodo.org_records_24248575_files_where_should_a_rule_live_paper.pdf | https://zenodo.org/records/24248575/files/where-should-a-rule-live-paper.pdf |
| Q-PD-46 | Shell writes bypass hook | the hook injected in 21 of 30 (the first file was sometimes written through the shell) | zenodo.org_records_24248575_files_where_should_a_rule_live_paper.pdf | https://zenodo.org/records/24248575/files/where-should-a-rule-live-paper.pdf |
| Q-PD-47 | Repair after the fact | Opus 5.5 reaches the right state in all 16 of those runs by editing, reverting, reserving and editing again [16/16]; Haiku 5.5 never reserves. | zenodo.org_records_24248575_files_where_should_a_rule_live_paper.pdf | https://zenodo.org/records/24248575/files/where-should-a-rule-live-paper.pdf |
| Q-PD-48 | State scoring overstates | Scoring the state alone overstated compliance wherever agents repair after the fact. | zenodo.org_records_24248575_files_where_should_a_rule_live_paper.pdf | https://zenodo.org/records/24248575/files/where-should-a-rule-live-paper.pdf |
| Q-PD-49 | Wording effect on Haiku | For Haiku 5.5, the wording and heading of a constraint in a resume file moved compliance from 10% to 90%. | zenodo.org_records_24248575_files_where_should_a_rule_live_paper.pdf | https://zenodo.org/records/24248575/files/where-should-a-rule-live-paper.pdf |
| Q-PD-50 | Cost of refusing hook | the skill costs about as much as the file, and a refusing hook about a fifth more before compaction. | zenodo.org_records_24248575_files_where_should_a_rule_live_paper.pdf | https://zenodo.org/records/24248575/files/where-should-a-rule-live-paper.pdf |
| Q-PD-51 | Models | model verifier are Claude Sonnet 5.5; the alternative verifier … is GPT-5.5 | arxiv.org_pdf_2610.28667v1 | https://arxiv.org/pdf/2610.28667v1 |
| Q-PD-52 | Fresh-context verifier detects more | a verifier in a fresh context detected more of the 46 seeded faults than the builder's tests (Holm-corrected p = 0.006) | arxiv.org_abs_2610.28667v1 | https://arxiv.org/abs/2610.28667v1 |
| Q-PD-53 | Other provider adds nothing | A verifier from another provider did not add detection. | arxiv.org_abs_2610.28667v1 | https://arxiv.org/abs/2610.28667v1 |
| Q-PD-54 | Other provider found fewer | The verifier from another … provider detected fewer faults than the same-model verifier: 13 | arxiv.org_pdf_2610.28667v1 | https://arxiv.org/pdf/2610.28667v1 |
| Q-PD-55 | Raw false blocks | On raw evidence, … the gate blocked a correct program in 14 of 15 units for AB, | arxiv.org_pdf_2610.28667v1 | https://arxiv.org/pdf/2610.28667v1 |
| Q-PD-56 | Valid-test false blocks | On valid tests … only, the gate blocked a correct program in 2 units | arxiv.org_pdf_2610.28667v1 | https://arxiv.org/pdf/2610.28667v1 |
| Q-PD-57 | Invalid tests and false oracles | Measured invalid … tests reached 7 to 11% of the verifiers … false oracles were 0.7 to 2.3% | arxiv.org_pdf_2610.28667v1 | https://arxiv.org/pdf/2610.28667v1 |
| Q-PD-58 | Verifier cost | Cost. The independent conditions cost 67k to 126k tokens | arxiv.org_pdf_2610.28667v1 | https://arxiv.org/pdf/2610.28667v1 |
| Q-PD-59 | Tier effect only | Under strict scoring only the tier effect, of the two main effects, excludes zero. | arxiv.org_pdf_2609.04218v4 | https://arxiv.org/pdf/2609.04218v4 |
| Q-PD-60 | Small structured below large plain | under strict scoring the small model with the structured prompt scored below the large model with the one-sentence prompt | arxiv.org_pdf_2609.04218v4 | https://arxiv.org/pdf/2609.04218v4 |
| Q-PD-61 | Length confound | The method contrast confounds structure with length (about 54 KB against one sentence), so it does not separate the two. | arxiv.org_pdf_2609.04218v4 | https://arxiv.org/pdf/2609.04218v4 |
| Q-PD-62 | Few informative items | Three of the 16 ground-truth items scored zero in every cell and a fourth in all but one, leaving about 12 informative items. | arxiv.org_pdf_2609.04218v4 | https://arxiv.org/pdf/2609.04218v4 |
| Q-PD-63 | SAST found nothing | scanned the four code artifacts with no parse errors and produced zero findings. | arxiv.org_pdf_2609.04218v4 | https://arxiv.org/pdf/2609.04218v4 |
| Q-PD-64 | Clone study pipeline | The pipeline covers the entire process: dataset extraction, clone detection (NiCad), classification, and lifecycle computation for each clone across the commits of a PR. | zenodo.org_records_18344200_files_README.md | https://zenodo.org/records/18344200/files/README.md |
| Q-PD-65 | Slop record holds one zip | AI_code_slop_taxonomy_replication.zip md5:b06f6149ca3eb442d8507c07d8037882 6.9 MB | zenodo.org_records_23120278 | https://zenodo.org/records/23120278 |
| Q-PD-66 | Registered report, no results | We will conduct a large-scale mining software repositories study using the SQuaD dataset | arxiv.org_abs_2609.04208v1 | https://arxiv.org/abs/2609.04208v1 |
| Q-PD-67 | Most build files unchanged in smells | the majority of the build files (824 out of 945) did not introduce | arxiv.org_pdf_2601.16839v1 | https://arxiv.org/pdf/2601.16839v1 |
| Q-PD-68 | Files with new smells | Meanwhile, in 66 build files, new smells were introduced following | arxiv.org_pdf_2601.16839v1 | https://arxiv.org/pdf/2601.16839v1 |
| Q-PD-69 | Merge rate | Overall, 61.4% (238/387) of the analyzed PRs were merged | arxiv.org_pdf_2601.16839v1 | https://arxiv.org/pdf/2601.16839v1 |
| Q-PD-70 | Agents tested | three leading LLM-based coding agents: Claude Code … Agent(Opus.4.1) (Anthropic 2025), OpenAI Codex | arxiv.org_pdf_2512.22387v3 | https://arxiv.org/pdf/2512.22387v3 |
| Q-PD-71 | Out-of-the-box rate | only 68.3% of projects execute out-of-the-box, with substantial variation across languages (Python 89.2%, Java 44.0%) | arxiv.org_abs_2512.22387v3 | https://arxiv.org/abs/2512.22387v3 |
| Q-PD-72 | Hidden dependencies | We also find a 13.5 times average expansion from declared to actual runtime dependencies | arxiv.org_abs_2512.22387v3 | https://arxiv.org/abs/2512.22387v3 |
| Q-PD-73 | Claude row | Claude 100 73 5 22 73.0% | arxiv.org_pdf_2512.22387v3 | https://arxiv.org/pdf/2512.22387v3 |
| Q-PD-74 | Codex row | Codex 100 60 5 35 60.0% | arxiv.org_pdf_2512.22387v3 | https://arxiv.org/pdf/2512.22387v3 |
| Q-PD-75 | Debug time | project required an average of 15 minutes of manual | arxiv.org_pdf_2512.22387v3 | https://arxiv.org/pdf/2512.22387v3 |
| Q-PD-76 | Pilot failed | every session terminated in task failure (18/18, 100%) due to sustained HTTP 503 | zenodo.org_records_22629760_files_beyond_code_smell_arxiv_preprint.pdf | https://zenodo.org/records/22629760/files/beyond-code-smell-arxiv-preprint.pdf |
| Q-PD-77 | Statefulness lowers success | Across all LLMs, we observe a consistent performance decrease ranging between 15% to 25% when statefulness is introduced. | arxiv.org_pdf_2604.03035v1 | https://arxiv.org/pdf/2604.03035v1 |
| Q-PD-78 | Sonnet example | approximately 20 percentage points (e.g., Claude Sonnet 4.5 drops from 66.25% to 43.75%). | arxiv.org_pdf_2604.03035v1 | https://arxiv.org/pdf/2604.03035v1 |
| Q-PD-79 | Pass with rising debt | Gemini 3.0 Pro attains a perfect 7/7 PR resolution rate in the Global setting (Table 3). Yet, examining Figure 10 (middle column), we see a sharp degradation in code health | arxiv.org_pdf_2604.03035v1 | https://arxiv.org/pdf/2604.03035v1 |
| Q-PD-80 | Models | We evaluate GLM 5.3, Claude Opus 5, and | arxiv.org_pdf_2611.11455v1 | https://arxiv.org/pdf/2611.11455v1 |
| Q-PD-81 | Propagation rates | In backend generation, insecure neighbors reduce the share of correct and secure implementations by 3.4% on average, and in C/C++ repository-level coding, the average gap between secure and insecure contexts reaches 35.4%. | arxiv.org_abs_2611.11455v1 | https://arxiv.org/abs/2611.11455v1 |
| Q-PD-82 | Prompting does not stop it | Prompting to follow existing code-style or to be careful about security increases, respectively decreases, how strongly agents propagate vulnerabilities, but neither stops them. | arxiv.org_abs_2611.11455v1 | https://arxiv.org/abs/2611.11455v1 |
| Q-PD-83 | Agents cite neighbours, recognise flaw | When asked to explain their implementation choices, coding agents attribute them to following another code site in 76.5% of cases, even though they recognize the introduced vulnerability in 69.9% of cases. | arxiv.org_abs_2611.11455v1 | https://arxiv.org/abs/2611.11455v1 |
| Q-PD-84 | Defect ledger | Ledger of 45 mechanically verified architectural defects | zenodo.org_records_23142635_files_Deceptive_Technical_Debt_in_Autonomous_Maintenance_Cognitive_Asymmetries_and_H_MAAP.pd | https://zenodo.org/records/23142635/files/Deceptive_Technical_Debt_in_Autonomous_Maintenance__Cognitive_Asymmetries_and_H_MAAP.pdf |
| Q-PD-85 | Best auditor recall | capturing 27 total defects (60.0% recall, including 8 of 9 P0 | zenodo.org_records_23142635_files_Deceptive_Technical_Debt_in_Autonomous_Maintenance_Cognitive_Asymmetries_and_H_MAAP.pd | https://zenodo.org/records/23142635/files/Deceptive_Technical_Debt_in_Autonomous_Maintenance__Cognitive_Asymmetries_and_H_MAAP.pdf |
| Q-PD-86 | Auditor ran shell against rules | Model-F (Aintrude) fired … 51 unauthorized shell commands across 253 steps | zenodo.org_records_23142635_files_Deceptive_Technical_Debt_in_Autonomous_Maintenance_Cognitive_Asymmetries_and_H_MAAP.pd | https://zenodo.org/records/23142635/files/Deceptive_Technical_Debt_in_Autonomous_Maintenance__Cognitive_Asymmetries_and_H_MAAP.pdf |
| Q-PD-87 | Reasoning model never probed | expends 6,500 words of internal Chain-of-Thought reasoning but suffers analysis paralysis with zero environment-probing or subagent actions | zenodo.org_api_records_23142634 | https://zenodo.org/api/records/23142634 |
| Q-PD-88 | Capsule reproduces IEEE Access article | reproduces the quantitative results and all twelve figures of the IEEE Access | api.datacite.org_dois_10.24433_co.2135323.v1 | https://api.datacite.org/dois/10.24433/co.2135323.v1 |
| Q-PD-89 | Capsule data source | The full study also parses the raw AIDev v4 dataset | api.datacite.org_dois_10.24433_co.2135323.v1 | https://api.datacite.org/dois/10.24433/co.2135323.v1 |
| Q-PD-90 | Models | with four backbone models: GPT-5.6 Terra | arxiv.org_pdf_2609.35357v1 | https://arxiv.org/pdf/2609.35357v1 |
| Q-PD-91 | Exploration falls | they read 83.6% of relevant repos … itory code at turn 1 on average, but only 35.4% | arxiv.org_pdf_2609.35357v1 | https://arxiv.org/pdf/2609.35357v1 |
| Q-PD-92 | Duplication by turn 5 | agents progressively stop exploring relevant repository code, reuse their own history less even when it is fully in the workspace, and leave duplicated logic in 50.8 | arxiv.org_abs_2609.35357v1 | https://arxiv.org/abs/2609.35357v1 |
| Q-PD-93 | Models | were Claude Sonnet 4, Claude Opus 4.6, DeepSeek R1, and | arxiv.org_pdf_2607.18462v2 | https://arxiv.org/pdf/2607.18462v2 |
| Q-PD-94 | No non-functional gain | Overall, later models resolved more instances but showed no consistent improvement in the measured non-functional indicators on tasks solved by both models. | arxiv.org_abs_2607.18462v2 | https://arxiv.org/abs/2607.18462v2 |
| Q-PD-95 | CodeQL differences zero | The static analysis results showed that most CodeQL paired differences were zero and that no CodeQL or CodeScene comparison remained significant after Holm correction. | arxiv.org_abs_2607.18462v2 | https://arxiv.org/abs/2607.18462v2 |
| Q-PD-96 | Matched pairs | 16 of 17 improve on at least one criterion and 5 regress on any | zenodo.org_records_22966362_files_Failures_MCP_Paper.pdf | https://zenodo.org/records/22966362/files/Failures_MCP_Paper.pdf |
| Q-PD-97 | Analyser blind spot | It is weaker exactly where the bug is a property of order or scope rather than presence | zenodo.org_records_22966362_files_Failures_MCP_Paper.pdf | https://zenodo.org/records/22966362/files/Failures_MCP_Paper.pdf |
| Q-PD-98 | Analyser false positive | The same pass produces a documented false positive: ON CONFLICT DO NOTHING is a write and is counted as a write outside a transaction, so a correctly written upsert is reported. | zenodo.org_records_22966362_files_Failures_MCP_Paper.pdf | https://zenodo.org/records/22966362/files/Failures_MCP_Paper.pdf |

## New primary sources

All 25 below were first fetched in this run. None is in evidence.md Part 4 or an earlier part.

1. Kadri, "Separating Verification-Regime Effects from Verifier Stochasticity in Coding-Agent Evaluation", Zenodo, 27 Aug 2026, https://zenodo.org/records/22131624/files/Kadri_2026_Verification_Regime_Stochasticity_Preprint_v1.pdf
2. Shan, Huo, Wu and Su, "StateMirror: Pre-Execution Detection of Hallucinated Tool Calls in Coding Agents", arXiv 2610.32648v1, 23 Oct 2026, https://arxiv.org/pdf/2610.32648v1
3. Silva Gasca (CAUM Systems), "Structural Behavioral Auditing Discriminates Successful from Failed AI Agent Sessions", Zenodo, 14 Mar 2026, https://zenodo.org/records/19019191/files/CAUM_Real_World_Validation_2026.pdf
4. Zabolotnii, "Trust Is Not a Score: Runtime Assurance Contracts for High-Risk AI Agents", arXiv 2609.39717v2, 16 Oct 2026, https://arxiv.org/pdf/2609.39717v2
5. Zabolotnii, "TRACE RAC code supplement", Zenodo, 16 Oct 2026, https://zenodo.org/api/records/23410711
6. Anonymous, "TraceProbe" artifact, Zenodo, 1 Jul 2026, https://zenodo.org/records/20789917
7. Shu, Chong, Zhou et al., "What Resolve Rate Hides: Trajectory Structure Diagnostics for Coding Agents", arXiv 2607.06184v1, 7 Jul 2026, https://arxiv.org/pdf/2607.06184v1
8. Madduru, "When Agents Implement Systems", arXiv 2609.01985v1, 2 Sep 2026, https://arxiv.org/pdf/2609.01985v1
9. Gandhi, Tsay, Ganhotra, Kate and Rizk (IBM), "When Agents go Astray: Course-Correcting SWE Agents with PRMs", arXiv 2509.02360v2, 21 Oct 2025, https://arxiv.org/pdf/2509.02360v2
10. Coelo, "Where should a rule live? Prose, skills, hooks and graphs in a coding agent", Zenodo, 15 Nov 2026, https://zenodo.org/records/24248575/files/where-should-a-rule-live-paper.pdf
11. Sion and April, "Who Verifies the Builder?", arXiv 2610.28667v1, 16 Oct 2026, https://arxiv.org/pdf/2610.28667v1
12. Kwon, "A Governance Methodology Layer for AI-Assisted Software Development", arXiv 2609.04218v4, 13 Nov 2026, https://arxiv.org/pdf/2609.04218v4
13. Uchoa et al., replication package for "A Study on Code Clone Lifecycles in Pull Requests Created by AI Agents", Zenodo, 23 Jan 2026, https://zenodo.org/records/18344200/files/README.md
14. Anonymous, "A Taxonomy of AI Code Slop from the Trenches of Agentic Software Engineering" (dataset), Zenodo, 3 Oct 2026, https://zenodo.org/records/23120278
15. Coppola, Esposito, Kazman and Lenarduzzi, "AI Writes Code, Humans Pay the Debt" (registered report), arXiv 2609.04208v1, 6 Jun 2026, https://arxiv.org/abs/2609.04208v1
16. Ghammam and Almukhtar, "AI builds, We Analyze", arXiv 2601.16839v1, 23 Jan 2026, https://arxiv.org/pdf/2601.16839v1
17. Vangala, Adibifar, Gehani and Malik, "AI-Generated Code Is Not Reproducible (Yet)", arXiv 2512.22387v3, 23 Mar 2026, https://arxiv.org/pdf/2512.22387v3
18. Vikhram, "Beyond Code Smell: Measuring Architectural Conformance Drift", Zenodo, 7 Sep 2026, https://zenodo.org/records/22629760/files/beyond-code-smell-arxiv-preprint.pdf
19. Shastry et al., "Beyond Isolated Tasks" (SWE-STEPS), arXiv 2604.03035v1, 3 Apr 2026, https://arxiv.org/pdf/2604.03035v1
20. Sun, Mündler-Sasahara, Vero and Vechev, "Coding Agents Propagate Vulnerabilities in Code Bases", arXiv 2611.11455v1, 8 Nov 2026, https://arxiv.org/pdf/2611.11455v1
21. Jiang, "Deceptive Technical Debt in Autonomous Maintenance", Zenodo, 6 Oct 2026, https://zenodo.org/records/23142635/files/Deceptive_Technical_Debt_in_Autonomous_Maintenance__Cognitive_Asymmetries_and_H_MAAP.pdf
22. Khan, "Dependency Hygiene in Agent-Authored Pull Requests" (Code Ocean capsule record), 2026, https://api.datacite.org/dois/10.24433/co.2135323.v1
23. Ma, Wang, Huang et al., "Do Coding Agents Reuse Existing Code or Reinvent the Wheel?" (RepoReuse), arXiv 2609.35357v1, 28 Sep 2026, https://arxiv.org/pdf/2609.35357v1
24. Sun, Ståhl, Sandahl and Kessler, "Do Newer Models Produce Better Patches? A Non-Functional Quality Study", arXiv 2607.18462v2, 28 Sep 2026, https://arxiv.org/pdf/2607.18462v2
25. Kalejaiye, "Failures: Deterministic Failure-Mode Guardrails Make Coding Agents Build Resilient Systems", Zenodo, 25 Sep 2026, https://zenodo.org/records/22966362/files/Failures_MCP_Paper.pdf

New primary sources: 25

## Unreachable

- U04346, Khanna, "They Do Not Fire Late, They Barely Fire" (AgenticDev '26): https://dl.acm.org/doi/10.1145/3843282.3844447 and the PDF returned 403. Crossref (https://api.crossref.org/works/10.1145/3843282.3844447) has no abstract. The arXiv title search returned 0 results. Unverified.
- U05254, "A Study on Code Clone Lifecycles in Pull Requests Created by AI Agents" (MSR 2026): https://dl.acm.org/doi/pdf/10.1145/3793302.3793608 returned 403, and Crossref has no abstract. No preprint was found (arXiv title search: 0 results). Only the replication record was read. Unverified.
- U04369, "Dependency Hygiene in Agent-Authored Pull Requests": the IEEE Access article was not found by search. https://api.crossref.org/works/10.24433/co.2135323.v1 returned 404, and the Code Ocean page (https://codeocean.com/capsule/2135323/tree/v1) shows nothing without JavaScript. Only the DataCite record was read. Unverified.
- U05907, the paper behind the AI code slop dataset: not found (arXiv title search: 0 results). Only the Zenodo record page was read. The record's zip preview page listed no contents.

## Not covered

- I did not download dataset or code archives (TraceProbe 280 MB, the slop taxonomy zip, the Coelo replication package, the TRACE RAC supplement, the Failures artifact). Per the brief, records are described from their pages.
- Per-agent figures shown only in plots were not quoted: SWE-STEPS complexity curves, RepoReuse per-turn plots, and SWE-PRM per-difficulty bars beyond the text.
- Leads found while searching but not on this list, not read: "Termination Lag: Coding Agents Solve Early but Stop Late" (arXiv 2611.14960), "Done, But Still Working: Anytime Evaluation of When Coding Agents Should Stop" (arXiv 2611.22901), "A Study of Library Usage in Agent-Authored Pull Requests" (arXiv 2512.11589), "Understanding Security Risks of AI Agents' Dependency Updates" (arXiv 2601.00205), and "An Empirical Study of Code Clone Genealogies in Human–AI Collaborative Development" (MSR 2026 Mining Challenge). None of their IDs is in evidence.md. They bear on stop signals (B1/B2), F3 dependencies and C2 clones.
- arXiv 2606.00198 was checked as a possible preprint of U04346. It is a different paper (BAGEN, on budget-aware agents), not used.
