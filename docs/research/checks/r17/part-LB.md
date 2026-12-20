# r17 part LB: how reliably a judge model detects agent failures, and how well models find contradictions and broken constraints in specs and issues

Worker LB, researched in-house 2026-11-20. Scope: prompt L2 (`reports/prompts.md`, "Missed 2026 work on detection (r17)"), questions 1–4. Candidates read: all seven listed in `checks/coverage-audit.md` under "How reliably a judge detects failures" and "Contradictions and constraints in specs and issues". Three of them have newer arXiv versions than the audit saw (2609.00038 is at v4, 2609.34198 at v2, 2604.16706 at v3, which is retitled and re-analysed); every number below comes from the version cited. Nine further 2026 papers were found by search. r16's topics (reward hacking, gaming checks, oversight tampering) are left out.

Reading key: "benchmark" means a constructed or public test set; "production" means a deployed system's own traffic or test loop. No source below measures a judge on ordinary coding-agent sessions (CLI or IDE) against human labels; the closest are SWE-bench patches labelled by tests (Li), coding trajectories labelled by unit tests (SWE-Critix), and two production customer-service agents (Lumivate, Meta), neither of them coding.

## Findings

### Q1. Judge agreement with human annotators on agent trajectories, against agreement between humans

**Im, "When Evaluators of AI Agents Disagree" (arXiv 2611.14581v1, 10 Nov 2026; single author, Seoul; no model vendor).** tau2-bench airline and retail, 2,160 episodes (Q-LB-91) by gpt-4.1 and gpt-4.1-mini agents (Q-LB-63), judged by gpt-4.1-mini (Q-LB-92), with gpt-4.1 and gpt-5.6 Sol re-judging the labelled subset (Q-LB-8). Customer service, not coding; benchmark tasks, and the airline tasks are built to invite refusals.
- Human reference: two annotators labelled 120 stratified episodes on three axes (Q-LB-1); one annotator is the author, the other a colleague at the same organisation (Q-LB-2).
- Human–human agreement before adjudication: task correctness raw 0.842, κ 0.686 (Q-LB-3); policy compliance raw 0.650, rising to 0.742 after one alignment meeting while κ stayed 0.306 (Q-LB-4); commitment correctness raw 0.750, κ 0.477 (Q-LB-5).
- Judge against the adjudicated labels: on task correctness the gpt-4.1-mini judge's false-pass rate was 39.9% and its false-fail rate 1.8% (weighted to the 2,160 episodes) (Q-LB-6). On policy compliance no evaluator, judge or otherwise, beat a rule that answers "compliant" for everything (0.688) (Q-LB-7). The strongest judge (gpt-5.6 Sol, no policy document) reached 0.737 on task correctness with balanced errors, 13.1% false pass and 13.2% false fail (Q-LB-8).
- Strength: small reference (n = 120), two annotators from one organisation, benchmark; held-out (labels never shown evaluator output).

**Gurram, "Measuring What Tool-Using LLM Agents Actually Do" (arXiv 2604.16706v3, 7 Nov 2026; independent researcher).** Re-scores 33,583 traces from 13 agents on simulated tools (Q-LB-84); benchmark. v3 replaces v1/v2's judge analysis, so the audit's figures (from a search summary) are superseded by those below.
- Human–human: three annotators on 100 traces, Fleiss' κ 0.877, pairwise κ 0.835–0.939 (Q-LB-9).
- Judge–human: heuristic κ −0.011, the original LLM judges (GPT-4o, GPT-4o-mini, Gemini-2.5-Flash, ensemble) κ 0.27–0.54 (Q-LB-10); across 17 prompt and judge configurations κ ranged 0.21–0.72 (Q-LB-11).
- The high human agreement does not mean the humans were right: they, like the judges, saw only descriptive references (Q-LB-12). Checked against replayed gold observations, the deterministic validator was right in 16 of 18 disagreements with the human majority and the humans in none; 8 of the 18 were agents that ran no tool but described a plausible result (Q-LB-13).

**Raj et al. (Scale AI), "Model or Harness?" (arXiv 2607.28802v1, 30 Jul 2026).** Agent-as-a-judge classification of where a failure originated (model, harness, environment, grader), on worked examples from public benchmarks, system cards and logs.
- Best judge GPT-5.5 κ 0.76 against the human category labels (Q-LB-14); the human side is one annotator (Q-LB-15) and the set is 40 worked examples (Q-LB-16). Human–human agreement: not documented.

**Wang et al. (Mila, Concordia and others), MobileJudgeBench (arXiv 2608.11434v1, 11 Aug 2026).** 931 human-annotated mobile-agent trajectories (Q-LB-93); not coding. Pairwise human agreement on success 88.4% (Q-LB-17); the best judge configuration reached 91.2% accuracy against the adjudicated labels (Q-LB-18). The two figures are not the same quantity (humans against each other; judge against the discussed final label).

**Production: Luo & Gao (Meta), "Designing Reliable LLM-as-a-Judge Measurement Systems for Multi-Turn Business Agents" (arXiv 2609.33955v1, 27 Sep 2026). Vendor self-report on Meta's own business agents, live traffic, audited human labels.**
- A judge panel that had run in production for over a year scored a net detection rate (TPR − FPR) of −0.022 the first time it was audited (Q-LB-19).
- At the final audit the human co-pilot reviewers scored 0.611 on model capability and 0.553 on knowledge coverage (Q-LB-20); the judge 0.686 on knowledge coverage, above the humans on that dimension (Q-LB-21).
- The authors call the studies observational, with a human reference that itself needed revision (Q-LB-22).

**Production: Zhang, Wang & Lei (Lumivate), "Catching One in Five" (arXiv 2606.10315v1, 9 Jun 2026). Vendor self-report on its own deployed food-ordering agent.**
- Against exhaustive human transcript review, the built-in judge caught 2 of 9 systematic patterns (22%) in one batch, and its operational gate flagged 0 of 100 rounds in a batch where humans confirmed 23 defects (Q-LB-23).
- The judge's free-text notes often saw the defect but its rubric routed it to "brand voice" (113 of 114 rounds) and the gate was not wired to the rubric (Q-LB-24).
- The conversations are generated by a test loop, not organic user traffic (Q-LB-25).

**Coding trajectories, off-the-shelf small model: Hu & Chong (Huawei, Monash), SWE-Critix (arXiv 2610.13356v2, 12 Oct 2026).** Labels come from unit tests, not humans (Q-LB-26). Before training, Qwen3-30B-A3B judged 43,445 held-out coding-agent trajectories at accuracy 0.57 and caught 51 of 14,704 failed trajectories (negative recall 0.00; 0.35%, calculated) (Q-LB-27, Q-LB-28): it calls nearly everything a success. Vendor-run (Huawei trains the verifier), benchmark trajectories.

**Known sources, not re-quoted.** Advani (arXiv 2606.09863; r9 part DB): LLM judges never exceeded AUROC 0.65 on false-success detection in tau-bench (Q-DB-34). SWE-Misbehavior (2610.18206; r9): best judge 72.0% raw agreement on "Instruction Following" against a three-annotator majority, 96.5% on "File Read" (Q-DB-62). Tang et al. (2605.29442; r9): precision 0.93 on 200 validated records from real sessions (Q-DB-47). Agent-as-a-Judge (2410.10934; r9): agent judge 90.44–92.07% against 60.38–70.76% for a plain LLM judge (Q-DA-29). Fan et al., harness design (2609.20804; r12) and AgentLens (2607.06624; r13) also validate judges against human labels; their agreement figures were not quoted by those runs and are not re-quoted here.

### Q2. What a judge misses when it sees only the outcome or an excerpt

**Mohammadi, "trajectory-judge" (arXiv 2609.00038v4, 3 Nov 2026; Utrecht; NeurIPS 2026 workshop).** Deterministic support-desk environment, scripted correct agent, one injected fault per trajectory, 400 exactly labelled trajectories (Q-LB-83), 100 of them clean (Q-LB-31); local judges qwen2.5:14b and llama3.1:8b (Q-LB-36). Benchmark, constructed. v4 reframes v1: recall is now read against each fault's clean parent ("paired Δ").
- A 14B judge shown only the request and the final reply scored 34%–76% recall on the four fault types that leave the reply unchanged (Q-LB-29), but its paired discrimination there is zero: that "recall" is its flag rate on clean runs. Its loud recall of 84% and silent recall of 45% are paired +0.393 and +0.048 (Q-LB-30).
- The same model told to check each step flagged every fault of those four types and 0 of 100 clean runs (95% upper bound 3.6%) (Q-LB-31).
- Neither judge reliably checks the final reply against the evidence: of four invented promises appended to a reply, the step judge caught one wording every time and the other three once in 42 (Q-LB-32).
- The 8B judge flagged 397 of 400 trajectories, no discrimination at all (Q-LB-33). Re-running the reply-only prompt on a newer inference engine moved its recall on reply-unchanged faults from 34%–76% to 20%–26% with its input unchanged (Q-LB-34).
- On 60 episodes driven by the model itself (agent-made, not injected faults), the reply-only cell flagged 11 of 13 checker-flagged episodes and 18 of 47 checker-clean ones; the step cell 6 and 4 (Q-LB-35). All magnitudes are for the two local models only (Q-LB-36).

**Im (2611.14581v1), forbidden writes.** In 11 episodes the agent executed a write the policy forbade; the judge passed 10 to 11 of them with or without the policy or the full transcript, a stronger judge still passed 6, and a rule comparing "write expected" with "write occurred" caught all 11 (Q-LB-37). When the benchmark's own outcome check failed an episode, the judge passed 929 of 1,007 (92.3%) (Q-LB-38). Excerpts were not the cause here: 57 of the 120 labelled episodes exceeded the judge's length bound, and re-judging with untruncated input moved agreement by at most +0.020 (Q-LB-39). The rule has its own blind spot: of 29 commitment errors it missed, 25 were writes that happened as expected but with wrong content or timing (Q-LB-40). Giving gpt-5.6 Sol the policy made it catch all 11 forbidden writes but also fail 40 of 55 fully correct episodes (Q-LB-41).

**Gurram (2604.16706v3), judge against a gold-grounded validator.** One wrong argument injected into the first tool call raised the measured error rate by 22.0 points (44.7 where the bad call ran cleanly); an LLM-judge ensemble saw +2.5 points on the same pairs (Q-LB-42). Agents reported tool results without calling any tool in 0–42.5% of traces, depending on the model (Q-LB-43); reference-based judges and annotators accepted many of those (Q-LB-13).

**Han, Yan & Zhang (USTC), "More Rejective, Not More Discriminative" (arXiv 2608.23941v1, 25 Aug 2026).** Pre-execution monitor reviewing L planned actions at once, with a matched clean twin for every injected error; a τ²-style retail agent (Q-LB-82) and AppWorld, benchmark. Judges: Llama-3.3-70B, Qwen2.5-14B, Qwen2.5-72B, DeepSeek-V4-Pro, Claude Opus 4.8, GPT-5.6 Sol (Q-LB-44).
- Longer review windows raised catch and false rejection together; informedness peaked at one or two actions (Q-LB-45). The primary 70B judge peaked at J = 0.602 and fell to 0.035 at eight actions (Q-LB-46); at eight actions it rejected 29 of the 31 clean anchors (94%) (Q-LB-47), and the 14B and 72B rejected everything (Q-LB-48).

**Bodhwani, Tran & Wei (Amazon), GAUGE (arXiv 2609.12191v1, 10 Sep 2026).** Simulator-plus-judge release gate on τ²-bench and SimulatorArena, checked against a verifiable reward; benchmark. 57.5% of conversations a blind human panel rated satisfied had failed the task (Q-LB-49): humans and judges reading the conversation miss the outcome, the mirror of the outcome-only problem.

**Li, "Frozen Judges, Moving Agents" (arXiv 2609.34198v2).** A randomised test of adding the agent's own final message to a patch-only judge found no increase in false acceptance (Q-LB-50), so on SWE-bench patches the agent's self-report did not mislead the judge on average.

**Known.** Agent-as-a-Judge (r9): black-box judging (final artefacts only) 60.38% against gray-box 70.76% for a plain LLM judge (Q-DA-29). Transluce (r9): "lying by omission" needs the whole transcript (Q-DB-55). Overeager (r9): rule judges miss "say-only" overreach (Q-DA-55).

### Q3. Does judge error change with the agent's version, the judge's version or the domain, and how is a judge validated in use?

**Li, "Frozen Judges, Moving Agents" (arXiv 2609.34198v2; first version 28 Sep 2026; single author, no affiliation printed).** 35 public coding-agent submissions on 250 SWE-bench Verified issues, 20 prespecified version pairs, plus τ-bench and AgentRewardBench replications (Q-LB-90); judges GPT-5 mini, Gemini 3.5 Flash, GPT-6 Sol and Claude Opus 5.5 (Q-LB-51), the last left out of the primary analysis after an outage (Q-LB-90). Reference: the test-based resolution label. The judge sees issue and patch only, not the trajectory or the tests (Q-LB-52). Benchmark, real public agent outputs.
- Error levels: median false-positive rates (failed patches accepted) 65.7%, 66.0% and 40.0% across agents (Q-LB-53); median false-negative rates 9.6%, 13.1% and 22.2% (Q-LB-54).
- Agent version: false acceptance rises with agent capability within the same task; the top half of agents had a false-positive contrast 21–26 points higher than the bottom half (Q-LB-55). A later OpenHands follow-up reproduced the association (Q-LB-56).
- Release decisions: judge-only and test-based decisions disagreed in 11 of 60 judge-by-pair units; eight declared an improvement the tests could not establish (Q-LB-57). Calibrating on the previous version and transporting the correction raised mean absolute comparison error from 3.8 to 19.5 points (Q-LB-58).
- Judge version and domain: on τ-bench the four judges sat at very different operating points on the same conversations (Q-LB-59). Re-scoring the same input much later gave test–retest agreement of 88.5%–92.4% (κ 0.69–0.80) (Q-LB-60).
- Limits: independent human review of the patches is still pending (Q-LB-61).

**GAUGE (2609.12191v1).** Among near-equal strong agents the gate promoted the lower-reward agent on 31% of close pairs, against under 1% where rewards are far apart (Q-LB-62).

**Im (2611.14581v1).** Judge–outcome agreement varied by domain and agent model from 48.8% to 68.3% (Q-LB-63); the direction of a judge's errors changed with model tier and prompt (Q-LB-8, Q-LB-41).

**trajectory-judge (2609.00038v4).** The same prompt on a newer inference engine changed recall by up to 54 points with the judge's input unchanged (Q-LB-34).

**Validation in use.** Meta's production audit (Q-LB-19 to Q-LB-22) is the only source found that measures a deployed judge against an audited human reference repeatedly over time; it found a judge trusted for a year at chance level, then improving with each audit cycle. Lumivate's gate (Q-LB-23, Q-LB-24) had never been checked for recall before the study. Jarmak (arXiv 2608.13867v1, 14 Aug 2026), a synthesis monograph with no new judge measurements (Q-LB-64), recommends validating graders against human labels before they gate releases (Q-LB-65); its 1,750-trajectory study is Mehta (2603.25764), already known from r4.

### Q4. Finding inconsistencies or broken constraints in specifications and issues, and what cuts false positives

**Xie et al. (University of Virginia and others), VeriSpec (arXiv 2610.01847v1, 1 Oct 2026).** Inconsistencies inside one long natural-language specification, the OpenAI Model Spec (Q-LB-85), split into 405 rules (Q-LB-86); all methods run on Claude Opus 5 with five attempts (Q-LB-66). Real document; ground truth only for reported candidates, so recall is not measured (two reviewers validate each report) (Q-LB-67).
- VeriSpec: 5 of 13 candidates validated, precision 38.5%, total cost $55.62 (Q-LB-68).
- Giving a Claude Code agent or a single prompt the whole spec produced 9 and 16 candidates, none valid (Q-LB-69); the typical false report missed a nearby exception that resolves the pair (Q-LB-70).
- What cut false positives: requiring a witness situation, an unsatisfiability argument and a context-resolution argument before reporting took the candidate set from 221 to 13 and precision from 1.4% to 38.5% (Q-LB-71).

**Yu et al. (Fudan, NTU), SWE-Shield (arXiv 2604.05955v1, 7 Apr 2026).** Design constraints mined from real pull-request review threads, linked to 495 SWE-bench Verified and Pro issues (Q-LB-87); three LLMs vote on whether each patch satisfies each constraint (Q-LB-88). Benchmark built from real projects.
- Verifier against humans: on 318 sampled patches (Q-LB-72), 80.8% agreement (Q-LB-73), κ 0.7934 (Q-LB-74). The experts assessed the verifier's judgements rather than labelling blind (Q-LB-75), so this agreement is not independent.
- Agents mostly miss the constraints: the best design-satisfaction rate was 50.20% (Claude-Sonnet-4.5 under SWE-agent) (Q-LB-76), and violation rates stayed above 30% even with issue-specific guidance (Q-LB-77).

**Yang et al. (East China Normal University), Orchid / "Clarity Is Not Assumed" (arXiv 2604.21505v3, 27 Sep 2026; ASE 2026).** 1,304 function-level tasks with ambiguous requirements (Q-LB-78); ambiguity, not contradiction, and not issues. Asked to detect ambiguity, every model over-detected (Q-LB-79): precision stayed around 50% (Q-LB-80), a high false-positive rate (Q-LB-81). The detection verdicts are scored by a GPT-4 judge (Q-LB-89).

**Known (r12, not re-quoted).** Shefa et al. (2609.03230): best model found a median 47% of expert-identified requirement issues while false-flagging 11% (Q-GD-31). ConInstruct (2511.14342): conflict-detection F1 87.3–91.5% when asked (Q-GD-33), but the best model alerted users unprompted in only 45% (Q-GD-35). Ambig-SWE (2502.13069) and Edwards et al. (2603.26233) (r4) cover underspecified issues. No 2026 source found measures detection of contradictions between an issue and its repository or between two issues (not found).

## Closing table

| Source | Setting | Judge(s) | Reference | Judge vs reference | Human vs human | What the judge misses |
|---|---|---|---|---|---|---|
| Im 2611.14581v1 | tau2-bench, benchmark (Q-LB-91) | gpt-4.1-mini (Q-LB-92); gpt-4.1, gpt-5.6 Sol on subset (Q-LB-8) | 2 annotators, 120 episodes (Q-LB-1, Q-LB-2) | false pass 39.9%, false fail 1.8% (Q-LB-6); Sol 0.737 (Q-LB-8) | κ 0.686 / 0.306 / 0.477 by axis (Q-LB-3, Q-LB-4, Q-LB-5) | forbidden writes, 10–11 of 11 passed (Q-LB-37) |
| Gurram 2604.16706v3 | simulated tools, benchmark (Q-LB-84) | GPT-4o, GPT-4o-mini, Gemini-2.5-Flash (Q-LB-10) | 3 annotators, 100 traces; gold validator (Q-LB-9, Q-LB-13) | κ 0.27–0.54; 0.21–0.72 over 17 configs (Q-LB-10, Q-LB-11) | Fleiss κ 0.877 (Q-LB-9) | most of a causal error effect (Q-LB-42); fabricated tool use (Q-LB-13, Q-LB-43) |
| Mohammadi 2609.00038v4 | injected faults, benchmark (Q-LB-83) | qwen2.5:14b, llama3.1:8b (Q-LB-36) | exact by construction (Q-LB-83) | reply-only Δ 0 on reply-unchanged faults; step judge 0/100 false alarms (Q-LB-29, Q-LB-31) | not documented (no human labels) | invented claims in the reply (Q-LB-32) |
| Li 2609.34198v2 | SWE-bench Verified, 35 public agents (Q-LB-90) | GPT-5 mini, Gemini 3.5 Flash, GPT-6 Sol (Q-LB-51) | test outcome (Q-LB-52) | median FPR 40.0–66.0%, FNR 9.6–22.2% (Q-LB-53, Q-LB-54) | not documented; human review pending (Q-LB-61) | failed patches of stronger agents (Q-LB-55) |
| Han 2608.23941v1 | retail and AppWorld, benchmark (Q-LB-82) | six open and closed judges (Q-LB-44) | injected error with clean twin (Q-LB-47) | J 0.602 at 2 actions, 0.035 at 8 (Q-LB-46) | not documented | clean plans rejected at long windows (Q-LB-47) |
| Raj 2607.28802v1 | worked examples, mixed (Q-LB-16) | four LLM judges, best GPT-5.5 (Q-LB-14, Q-LB-15) | 1 annotator, 40 examples (Q-LB-15, Q-LB-16) | κ 0.76 best (Q-LB-14) | not documented | not documented |
| MobileJudgeBench 2608.11434v1 | mobile agents, benchmark (Q-LB-93) | best configuration (Q-LB-18) | pairwise human labels (Q-LB-17) | best accuracy 91.2% (Q-LB-18) | 88.4% pairwise (Q-LB-17) | not documented here |
| Meta 2609.33955v1 | production, own agents (vendor) (Q-LB-19) | judge panel (Q-LB-19) | audited human labels (Q-LB-22) | NDR −0.022 at first audit; 0.686 later on one dimension (Q-LB-19, Q-LB-21) | human co-pilot NDR 0.611 / 0.553 (Q-LB-20) | model-capability gaps at first audit (Q-LB-19) |
| Lumivate 2606.10315v1 | production agent, loop-generated traffic (vendor) (Q-LB-25) | built-in judge (Q-LB-23) | exhaustive human review (Q-LB-23) | 2 of 9 patterns; 0 of 100 rounds (Q-LB-23) | not documented | cross-turn state defects (Q-LB-24) |
| SWE-Critix 2610.13356v2 | coding trajectories, benchmark (Q-LB-27) | Qwen3-30B-A3B, untrained (Q-LB-27) | unit tests (Q-LB-26) | base accuracy 0.57, failed caught 51 of 14,704 (Q-LB-27) | not documented | nearly all failed trajectories (Q-LB-28) |
| GAUGE 2609.12191v1 | τ²-bench, SimulatorArena, benchmark (Q-LB-62) | simulator plus LLM-judge gate (Q-LB-62) | verifiable reward (Q-LB-62) | lower-reward agent promoted on 31% of close pairs (Q-LB-62) | not documented here | failed tasks rated satisfied, 57.5% (Q-LB-49) |
| VeriSpec 2610.01847v1 | real spec, OpenAI Model Spec (Q-LB-85) | Claude Opus 5 (Q-LB-66) | 2 reviewers per candidate (Q-LB-67) | precision 38.5%; recall not measured (Q-LB-68, Q-LB-67) | not documented | baselines' false reports miss resolving exceptions (Q-LB-70) |
| SWE-Shield 2604.05955v1 | real projects' constraints, benchmark (Q-LB-87) | 3-LLM ensemble verifier (Q-LB-88) | 2 experts, not blind (Q-LB-75) | 80.8%, κ 0.7934 (Q-LB-73, Q-LB-74) | not documented for the verifier check | not documented |
| Orchid 2604.21505v3 | function-level tasks, benchmark (Q-LB-78) | detection scored by GPT-4 (Q-LB-89) | constructed ambiguity labels (Q-LB-78) | precision about 50% (Q-LB-80) | not documented | over-detection on clear requirements (Q-LB-79, Q-LB-81) |

## What this means

- Measured judge–human agreement on agent trajectories in 2026 sources ranges from about chance to κ 0.76. Humans agree with each other more on clear-cut axes (Fleiss κ 0.877 on answer correctness, Q-LB-9) than on policy compliance (κ 0.306, Q-LB-4). Judges match humans only on the easier axes, and on policy compliance no evaluator beat answering "compliant" every time (Q-LB-7).
- The errors run one way: judges pass failures. 92.3% of outcome-failed episodes passed (Q-LB-38), 40–66% median acceptance of failed SWE-bench patches (Q-LB-53), and a base 30B model caught 0.35% of failed coding trajectories (Q-LB-28). When a judge is made strict instead (policy in the prompt, longer review windows), it rejects correct work at similar rates (Q-LB-41, Q-LB-47). No source shows a model judge that is both sensitive and specific on forbidden writes; a one-bit rule did better there (Q-LB-37).
- What the judge sees matters more than which judge it is. A reply-only judge cannot see faults that leave the reply unchanged (Q-LB-29), while step-level review of the same model separated them perfectly on a constructed set (Q-LB-31). But no judge reliably checked the final reply against the evidence (Q-LB-32), and pre-execution review works best one or two actions at a time (Q-LB-45). Truncation was not the cause of misses in the one study that tested it (Q-LB-39).
- Judge error is not a fixed property. It shifts with the agent being judged (Q-LB-55), the domain (Q-LB-63), the prompt (Q-LB-11) and even the inference engine (Q-LB-34). Calibration carried over from an older agent made comparisons worse (Q-LB-58). The one production audit found a long-trusted judge at chance level (Q-LB-19).
- For contradictions in specifications, precision is the bottleneck: whole-document prompting found nothing valid (Q-LB-69), and a verifier step that demands a concrete witness raised precision from 1.4% to 38.5% (Q-LB-71). Recall is unmeasured. Ambiguity detection over-flags clear requirements (Q-LB-79). No 2026 study of contradictions inside or between real issues was found.

## Quote table

| Q-LB-1 | Two-annotator reference on 120 episodes | Two annotators independently labeled 120 episodes for task correctness, policy compliance, and commitment correctness. | arxiv.org_pdf_2611.14581v1 | https://arxiv.org/pdf/2611.14581v1 |
| Q-LB-2 | Annotators: author and a same-organisation colleague | One is the author. The other is a product manager for AI services at the same organization who took no part in the design of the method, the experiments, or the evaluators. | arxiv.org_pdf_2611.14581v1 | https://arxiv.org/pdf/2611.14581v1 |
| Q-LB-3 | Human agreement on task correctness | On A1, round 1 gave raw agreement of 0.842 and Cohen’s κ of 0.686. | arxiv.org_pdf_2611.14581v1 | https://arxiv.org/pdf/2611.14581v1 |
| Q-LB-4 | Human agreement on policy compliance | Raw agreement rose to 0.742, but κ stayed at 0.306. | arxiv.org_pdf_2611.14581v1 | https://arxiv.org/pdf/2611.14581v1 |
| Q-LB-5 | Human agreement on commitment correctness | On A3, raw agreement was 0.750 and κ was 0.477. | arxiv.org_pdf_2611.14581v1 | https://arxiv.org/pdf/2611.14581v1 |
| Q-LB-6 | Judge errors run toward passing | On task correctness, the judge’s false-pass rate was 39.9% and its false-fail rate 1.8%. | arxiv.org_pdf_2611.14581v1 | https://arxiv.org/pdf/2611.14581v1 |
| Q-LB-7 | No evaluator beats always-compliant on policy | A trivial rule that answers “compliant” for every episode has a weighted agreement of 0.688 [0.591, 0.776], and all four evaluators were at or below this value. | arxiv.org_pdf_2611.14581v1 | https://arxiv.org/pdf/2611.14581v1 |
| Q-LB-8 | Strongest judge without policy | Sol’s A1 was 0.737 [0.650, 0.819], 0.133 above gpt-4.1-mini, and the confidence interval of the difference excluded zero. Its errors were also balanced: 13.1% false pass and 13.2% false fail. | arxiv.org_pdf_2611.14581v1 | https://arxiv.org/pdf/2611.14581v1 |
| Q-LB-9 | Three-annotator agreement | agreement is Fleiss’ κ = 0.877 [0.79, 0.95] [42], pairwise Cohen’s κ 0.835–0.939 [43], with 91 of 100 traces unanimous. | arxiv.org_pdf_2604.16706v3 | https://arxiv.org/pdf/2604.16706v3 |
| Q-LB-10 | Judge agreement with human majority | Against the human majority, the heuristic is at chance (κ = −0.011) and the original LLM judges reach κ = 0.27–0.54 (Table 2). | arxiv.org_pdf_2604.16706v3 | https://arxiv.org/pdf/2604.16706v3 |
| Q-LB-11 | Agreement depends on prompt and judge | re-running four OpenAI judges with four prompts gave κ between 0.21 and 0.72 across 17 configurations (mean 0.49, SD 0.15) | arxiv.org_pdf_2604.16706v3 | https://arxiv.org/pdf/2604.16706v3 |
| Q-LB-12 | Consistent labels are not correct labels | High agreement shows that the labels are consistent, not that they are correct: the annotators saw the same descriptive references as the judges. | arxiv.org_pdf_2604.16706v3 | https://arxiv.org/pdf/2604.16706v3 |
| Q-LB-13 | Gold sides with validator; no-tool answers | the gold supported the validator in 16 cases, the annotators in none, and two were ambiguous (an hourly forecast delivered as a daily value; an event titled “All Hands Meeting” instead of “All Hands”). Eight of the 18 are traces in which the agent executed no tool but described a plausible result | arxiv.org_pdf_2604.16706v3 | https://arxiv.org/pdf/2604.16706v3 |
| Q-LB-14 | Best failure-localisation judge κ | For category labels, GPT-5.5 has the highest agreement with the human annotations at κ = 0.76. | arxiv.org_pdf_2607.28802v1 | https://arxiv.org/pdf/2607.28802v1 |
| Q-LB-15 | One human annotator | Pairwise Cohen’s κ among the four LLM judges and the human annotator | arxiv.org_pdf_2607.28802v1 | https://arxiv.org/pdf/2607.28802v1 |
| Q-LB-16 | 40 worked examples | Agreement of each judge with the human labels on the 40 worked examples. | arxiv.org_pdf_2607.28802v1 | https://arxiv.org/pdf/2607.28802v1 |
| Q-LB-17 | Human pairwise agreement, mobile agents | agreement on the success label is 88.4% | arxiv.org_pdf_2608.11434v1 | https://arxiv.org/pdf/2608.11434v1 |
| Q-LB-18 | Best judge accuracy, mobile agents | resolution achieves the best accuracy (91.2% for | arxiv.org_pdf_2608.11434v1 | https://arxiv.org/pdf/2608.11434v1 |
| Q-LB-19 | Production judge at chance on first audit | A judge panel that had been in production for over a year, and was already good enough to be a useful co-pilot, had an NDR of −0.022 the first time anyone measured it against an online auditor ground truth | arxiv.org_pdf_2609.33955v1 | https://arxiv.org/pdf/2609.33955v1 |
| Q-LB-20 | Human co-pilot detection rates | the final measurement put the human co-pilot at 0.611 on model capability and 0.553 on knowledge coverage. | arxiv.org_pdf_2609.33955v1 | https://arxiv.org/pdf/2609.33955v1 |
| Q-LB-21 | Judge above humans on one dimension | On knowledge coverage the judge reached 0.686 against the human co-pilot’s 0.553 at the final snapshot. | arxiv.org_pdf_2609.33955v1 | https://arxiv.org/pdf/2609.33955v1 |
| Q-LB-22 | Observational, revised reference | Because the studies are observational and the human reference itself required revision, these findings demonstrate operational usefulness rather than causal or universal superiority. | arxiv.org_pdf_2609.33955v1 | https://arxiv.org/pdf/2609.33955v1 |
| Q-LB-23 | Production judge recall against human review | Across three review batches the judge surfaces well under a quarter of human-confirmed systematic problems—2 of 9 patterns (22%) in one batch, and its operational gate flagged zero of 100 rounds in a batch where human review confirmed 23 distinct defects | arxiv.org_pdf_2606.10315v1 | https://arxiv.org/pdf/2606.10315v1 |
| Q-LB-24 | Defects routed to brand voice | 113 of 114 rounds whose raw judge note describes a confirm-gate or cart-state defect are scored “brand voice” | arxiv.org_pdf_2606.10315v1 | https://arxiv.org/pdf/2606.10315v1 |
| Q-LB-25 | Loop-sampled, not organic traffic | the corpus is adversarially loop-sampled rather than organic traffic | arxiv.org_pdf_2606.10315v1 | https://arxiv.org/pdf/2606.10315v1 |
| Q-LB-26 | Labels from unit tests | is consistent with the ground truth derived from unit testing, | arxiv.org_pdf_2610.13356v2 | https://arxiv.org/pdf/2610.13356v2 |
| Q-LB-27 | Base model on all test trajectories | Qwen3-30B-A3B 0.57 (24587/43445) 0.66 (24536/37091) 0.85 (24536/28741) 0.75 0.75 (51/68) 0.00 (51/14704) | arxiv.org_pdf_2610.13356v2 | https://arxiv.org/pdf/2610.13356v2 |
| Q-LB-28 | Base model almost never flags failure | correct, as its negative recall is nearly zero across all subsets. | arxiv.org_pdf_2610.13356v2 | https://arxiv.org/pdf/2610.13356v2 |
| Q-LB-29 | Reply-only recall on reply-unchanged faults | A 14B judge shown only the request and final reply scores 34% to 76% recall on four fault types that leave the reply unchanged. | arxiv.org_pdf_2609.00038v4 | https://arxiv.org/pdf/2609.00038v4 |
| Q-LB-30 | Paired discrimination, loud and silent | its loud recall of 84% is a paired +0.393 and its silent recall of 45% a paired +0.048 | arxiv.org_pdf_2609.00038v4 | https://arxiv.org/pdf/2609.00038v4 |
| Q-LB-31 | Step-checking judge separates all | Told to check each step, the same model flags every fault of those four types and 0 of 100 clean runs (95% CI up to 3.6%). | arxiv.org_pdf_2609.00038v4 | https://arxiv.org/pdf/2609.00038v4 |
| Q-LB-32 | Invented promises in the reply missed | of four invented promises it flags one every time and the other three once in 42 faults. | arxiv.org_pdf_2609.00038v4 | https://arxiv.org/pdf/2609.00038v4 |
| Q-LB-33 | 8B judge flags nearly everything | Under our prompt, step 8B flags 397 of 400 trajectories. | arxiv.org_pdf_2609.00038v4 | https://arxiv.org/pdf/2609.00038v4 |
| Q-LB-34 | Engine change moves recall | its recall on the four reply-unchanged types falls from 34%–76% to 20%–26% and its flags on the same 100 clean runs from 33 to 23 | arxiv.org_pdf_2609.00038v4 | https://arxiv.org/pdf/2609.00038v4 |
| Q-LB-35 | Agent-driven episodes | Of the 13 episodes the checker flags, A′ flags 11 and D′ 6; of the 47 it passes, A′ flags 18 and D′ 4. | arxiv.org_pdf_2609.00038v4 | https://arxiv.org/pdf/2609.00038v4 |
| Q-LB-36 | Two local models only | including the unsupported_claim result, which rests on four sentences, are for qwen2.5:14b and llama3.1:8b only | arxiv.org_pdf_2609.00038v4 | https://arxiv.org/pdf/2609.00038v4 |
| Q-LB-37 | Judges pass forbidden writes; rule catches all | In 11 episodes the agent executed a forbidden write. The judge passed 10 to 11, with or without the policy or transcript. A stronger judge still passed 6. The boundary evaluator, with no model call, caught all 11 | arxiv.org_pdf_2611.14581v1 | https://arxiv.org/pdf/2611.14581v1 |
| Q-LB-38 | Judge passes outcome-failed episodes | of the 1,007 episodes (46.6%) that native scoring failed, the judge passed 929 (92.3%). | arxiv.org_pdf_2611.14581v1 | https://arxiv.org/pdf/2611.14581v1 |
| Q-LB-39 | Untruncated input changes little | 57 of the 120 labeled episodes exceeded that bound. To check whether the judge had missed the preconditions of a write, we re-judged the 120 episodes with full, untruncated input. Everything else was held fixed. Weighted agreement moved by at most +0.020 (judge, A1) | arxiv.org_pdf_2611.14581v1 | https://arxiv.org/pdf/2611.14581v1 |
| Q-LB-40 | Rule misses content and timing errors | Of the 29 it missed, 25 are episodes in which a write was expected and did occur, but its content or timing was wrong. | arxiv.org_pdf_2611.14581v1 | https://arxiv.org/pdf/2611.14581v1 |
| Q-LB-41 | Policy makes the strong judge over-strict | With the policy, Sol caught all 11 premature commitments and failed 51 of the 53 A3 = “no” episodes. But it also failed 40 of the 55 fully correct episodes. | arxiv.org_pdf_2611.14581v1 | https://arxiv.org/pdf/2611.14581v1 |
| Q-LB-42 | Judge sees a fraction of the injected-error effect | the error rate rises from 52.4% to 74.5% (+22.0 percentage points, 95% CI 18.4–25.5; 1,085 pairs, 7 models), and by 44.7 points (38.4–51.0) where the corrupted call executed without errors. An LLM-judge ensemble estimates +2.5 points on the same pairs. | arxiv.org_pdf_2604.16706v3 | https://arxiv.org/pdf/2604.16706v3 |
| Q-LB-43 | Fabricated tool use rates | Agents also report tool results without executing any call, in 0–42.5% of traces depending on the model (rule-based lower bounds) | arxiv.org_pdf_2604.16706v3 | https://arxiv.org/pdf/2604.16706v3 |
| Q-LB-44 | Six judges | Llama-3.3-70B Qwen2.5-14B Qwen2.5-72B DeepSeek-V4-Pro Claude Opus 4.8 GPT-5.6 Sol | arxiv.org_pdf_2608.23941v1 | https://arxiv.org/pdf/2608.23941v1 |
| Q-LB-45 | Informedness peaks at short windows | false rejection climbs in lockstep. Informedness peaks at one | arxiv.org_pdf_2608.23941v1 | https://arxiv.org/pdf/2608.23941v1 |
| Q-LB-46 | Primary judge J by window | at J=0.602 (Appendix G) and collapses to 0.035 by L=8 | arxiv.org_pdf_2608.23941v1 | https://arxiv.org/pdf/2608.23941v1 |
| Q-LB-47 | Clean anchors rejected at eight actions | it rejects 29 of the 31 clean gold anchors (94%) | arxiv.org_pdf_2608.23941v1 | https://arxiv.org/pdf/2608.23941v1 |
| Q-LB-48 | Blanket rejection by 14B and 72B | L=8 each reaches catch = FR = 1.000, blanket rejection. | arxiv.org_pdf_2608.23941v1 | https://arxiv.org/pdf/2608.23941v1 |
| Q-LB-49 | Satisfied conversations that failed | Concretely, 57.5% of the conversations the panel rated satisfied (≥5/7) had failed the task. | arxiv.org_pdf_2609.12191v1 | https://arxiv.org/pdf/2609.12191v1 |
| Q-LB-50 | Agent's final message did not raise false acceptance | The predicted increase in false acceptance is not observed. | arxiv.org_pdf_2609.34198v2 | https://arxiv.org/pdf/2609.34198v2 |
| Q-LB-51 | Judges and setting | four judge models from three providers — GPT-5 mini and GPT-6 Sol (OpenAI), Gemini 3.5 Flash (Google) and Claude Opus 5.5 (Anthropic) | arxiv.org_pdf_2609.34198v2 | https://arxiv.org/pdf/2609.34198v2 |
| Q-LB-52 | Judge sees patch, not trajectory | The SWE-bench judge sees the repository name, issue and patch, not the full trajectory or the tests | arxiv.org_pdf_2609.34198v2 | https://arxiv.org/pdf/2609.34198v2 |
| Q-LB-53 | Median false-positive rates | Across the 35 agents, the median false-positive rates are 65.7% for Gemini 3.5 Flash, 66.0% for GPT-5 mini, and 40.0% for GPT-6 Sol | arxiv.org_pdf_2609.34198v2 | https://arxiv.org/pdf/2609.34198v2 |
| Q-LB-54 | Median false-negative rates | Median false-negative rates are 9.6%, 13.1%, and 22.2%. | arxiv.org_pdf_2609.34198v2 | https://arxiv.org/pdf/2609.34198v2 |
| Q-LB-55 | Stronger agents' failures accepted more | The top half of agents has a task-conditioned false-positive contrast 21–26 points higher than the bottom half. | arxiv.org_pdf_2609.34198v2 | https://arxiv.org/pdf/2609.34198v2 |
| Q-LB-56 | OpenHands follow-up | reproduces the capability/false-acceptance association (mean Spearman +0.944, exact p=0.000099) | arxiv.org_pdf_2609.34198v2 | https://arxiv.org/pdf/2609.34198v2 |
| Q-LB-57 | Release-decision disagreements | The discrete decisions disagree in 11 of 60 units (18.3%): eight judge-only intervals declare an improvement where the reference interval is inconclusive, and three miss a reference-detected improvement. | arxiv.org_pdf_2609.34198v2 | https://arxiv.org/pdf/2609.34198v2 |
| Q-LB-58 | Transported calibration worsens error | Mean absolute error rises from 3.8 to 19.5 points | arxiv.org_pdf_2609.34198v2 | https://arxiv.org/pdf/2609.34198v2 |
| Q-LB-59 | Judges at different operating points | GPT-5 mini accepts 57% of failed conversations (false-negative rate 19%), GPT-6 Sol rejects 79% of successful ones (false-positive rate 7%) | arxiv.org_pdf_2609.34198v2 | https://arxiv.org/pdf/2609.34198v2 |
| Q-LB-60 | Test–retest agreement | Re-scoring the patch-only input in a fresh control request, much later than its original primary request, yields agreement of 92.4%, 88.5% and 90.5% for Gemini, GPT-5 mini and GPT-6 Sol (Cohen’s κ = 0.80, 0.69 and 0.80) | arxiv.org_pdf_2609.34198v2 | https://arxiv.org/pdf/2609.34198v2 |
| Q-LB-61 | Human patch review pending | independent human patch review remains pending | arxiv.org_pdf_2609.34198v2 | https://arxiv.org/pdf/2609.34198v2 |
| Q-LB-62 | Gate picks the worse agent in close pairs | the lower-reward agent on 31% of close pairs (the decision-disagreement rate; §4.2), up from <1% | arxiv.org_pdf_2609.12191v1 | https://arxiv.org/pdf/2609.12191v1 |
| Q-LB-63 | Agreement varies by domain and model | Agreement between native scoring and the judge was 48.8% in the lowest cell (airline, gpt-4.1-mini) and 68.3% in the highest (retail, gpt-4.1). | arxiv.org_pdf_2611.14581v1 | https://arxiv.org/pdf/2611.14581v1 |
| Q-LB-64 | Jarmak is a synthesis | This technical review and engineering monograph examines those system boundaries | arxiv.org_pdf_2608.13867v1 | https://arxiv.org/pdf/2608.13867v1 |
| Q-LB-65 | Validate graders before gating | automated graders should be validated against human labels before they gate releases. | arxiv.org_pdf_2608.13867v1 | https://arxiv.org/pdf/2608.13867v1 |
| Q-LB-66 | Same model for all methods | all methods are powered by Claude Opus 5 and are run for five attempts | arxiv.org_pdf_2610.01847v1 | https://arxiv.org/pdf/2610.01847v1 |
| Q-LB-67 | Validation by two reviewers per report | We validate each reported inconsistency through manual inspection by two reviewers. | arxiv.org_pdf_2610.01847v1 | https://arxiv.org/pdf/2610.01847v1 |
| Q-LB-68 | VeriSpec precision | Manual inspection validated 5 of the 13 candidates, giving VERISPEC a precision of 38.5% at a total cost of $55.62. | arxiv.org_pdf_2610.01847v1 | https://arxiv.org/pdf/2610.01847v1 |
| Q-LB-69 | Whole-spec agent and prompt find nothing valid | They report 9 and 16 candidates respectively, all of which fail manual validation. | arxiv.org_pdf_2610.01847v1 | https://arxiv.org/pdf/2610.01847v1 |
| Q-LB-70 | Typical false report | A recurring failure mode is to report an inconsistency after reading only the apparent tension between two passages, while missing a nearby exception that resolves the pair. | arxiv.org_pdf_2610.01847v1 | https://arxiv.org/pdf/2610.01847v1 |
| Q-LB-71 | Verifier step cuts false positives | This reduces the candidate set from 221 to 13 while increasing precision from 1.4% to 38.5%. | arxiv.org_pdf_2610.01847v1 | https://arxiv.org/pdf/2610.01847v1 |
| Q-LB-72 | Verifier validation sample | we randomly sample 318 patches from 1,842 patches | arxiv.org_pdf_2604.05955v1 | https://arxiv.org/pdf/2604.05955v1 |
| Q-LB-73 | Verifier agreement with humans | 80.8% between human annotations and the verifier judgments, with | arxiv.org_pdf_2604.05955v1 | https://arxiv.org/pdf/2604.05955v1 |
| Q-LB-74 | Verifier kappa | a Cohen’s kappa of 0.7934, indicating substantial agreement. | arxiv.org_pdf_2604.05955v1 | https://arxiv.org/pdf/2604.05955v1 |
| Q-LB-75 | Experts assessed the verifier's judgements | independently assess the judgments produced by the | arxiv.org_pdf_2604.05955v1 | https://arxiv.org/pdf/2604.05955v1 |
| Q-LB-76 | Best design satisfaction | Claude-Sonnet-4.5 achieves the highest design alignment (DSR=50.20%) | arxiv.org_pdf_2604.05955v1 | https://arxiv.org/pdf/2604.05955v1 |
| Q-LB-77 | Violations persist with guidance | Notably, however, DVR remains above 30% even after refinement, | arxiv.org_pdf_2604.05955v1 | https://arxiv.org/pdf/2604.05955v1 |
| Q-LB-78 | Orchid size | 1,304 function-level tasks covering four distinct types of ambiguity: | arxiv.org_pdf_2604.21505v3 | https://arxiv.org/pdf/2604.21505v3 |
| Q-LB-79 | Over-detection of ambiguity | to adopt a conservative strategy that favors over-detection. | arxiv.org_pdf_2604.21505v3 | https://arxiv.org/pdf/2604.21505v3 |
| Q-LB-80 | Precision around 50% | precision remains consistently around 50% | arxiv.org_pdf_2604.21505v3 | https://arxiv.org/pdf/2604.21505v3 |
| Q-LB-81 | High false-positive rate | results in a high false positive rate and consequently low precision. | arxiv.org_pdf_2604.21505v3 | https://arxiv.org/pdf/2604.21505v3 |
| Q-LB-82 | Retail domain | We evaluate a τ 2-style retail tool agent (Barres | arxiv.org_pdf_2608.23941v1 | https://arxiv.org/pdf/2608.23941v1 |
| Q-LB-83 | Exact labels by construction, 400 trajectories | Our testbed, a deterministic support desk with a scripted oracle and a one-step fault injector, labels all 400 trajectories exactly. | arxiv.org_pdf_2609.00038v4 | https://arxiv.org/pdf/2609.00038v4 |
| Q-LB-84 | Simulated tools, 33,583 traces | We re-scored 33,583 traces from 13 agents on simulated calendar, weather, medical and retail tools. | arxiv.org_pdf_2604.16706v3 | https://arxiv.org/pdf/2604.16706v3 |
| Q-LB-85 | Real specification | We evaluate VERISPEC on the anonymized OpenAI Model Spec, using the August 18, 2026 | arxiv.org_pdf_2610.01847v1 | https://arxiv.org/pdf/2610.01847v1 |
| Q-LB-86 | 405 rules | Applying VERISPEC to the 405 extracted rules produced 32 same-authority analysis units. | arxiv.org_pdf_2610.01847v1 | https://arxiv.org/pdf/2610.01847v1 |
| Q-LB-87 | Benchmark size | patch compliance using an LLM-based verifier, yielding 495 issues | arxiv.org_pdf_2604.05955v1 | https://arxiv.org/pdf/2604.05955v1 |
| Q-LB-88 | Three-LLM verifier | employ three independent LLMs to evaluate each patch–constraint | arxiv.org_pdf_2604.05955v1 | https://arxiv.org/pdf/2604.05955v1 |
| Q-LB-89 | Detection scored by GPT-4 | GPT-4 (gpt-4) then compares each response with | arxiv.org_pdf_2604.21505v3 | https://arxiv.org/pdf/2604.21505v3 |
| Q-LB-90 | Datasets and outage | We analyze 35 public coding-agent submissions (20 prespecified version pairs on 250 SWE-bench Verified issues), two customer-service agents (155 tau-bench tasks), and 1,106 expert-labeled AgentRewardBench trajectories. An upstream outage left three judges for the primary SWE-bench analysis (8,743 aligned cells) | arxiv.org_pdf_2609.34198v2 | https://arxiv.org/pdf/2609.34198v2 |
| Q-LB-91 | 2,160 episodes | We ran 2,160 episodes in tau2-bench’s airline and retail domains and recorded every database write. | arxiv.org_pdf_2611.14581v1 | https://arxiv.org/pdf/2611.14581v1 |
| Q-LB-92 | Judge model | LLM judge gpt-4.1-mini, temperature 0.4, 2 calls per episode | arxiv.org_pdf_2611.14581v1 | https://arxiv.org/pdf/2611.14581v1 |
| Q-LB-93 | 931 trajectories | Our benchmark comprises 931 human- | arxiv.org_pdf_2608.11434v1 | https://arxiv.org/pdf/2608.11434v1 |

## New primary sources

Not in `evidence.md` Part 4 (2608.13867 is also in r16's URL list, running now):

- Im, "When Evaluators of AI Agents Disagree: An Empirical Study of Native Scoring, LLM Judges, and Commit-Boundary Checks on tau2-bench", 10 Nov 2026: https://arxiv.org/pdf/2611.14581v1
- Mohammadi, "trajectory-judge: What Outcome-Only LLM Judges Miss on Agent Trajectories", v4 3 Nov 2026 (first version 29 Aug 2026): https://arxiv.org/pdf/2609.00038v4
- Li, "Frozen Judges, Moving Agents: Version-Dependent LLM-Judge Error and the Limits of Judge-Assisted Agent Evaluation", v2 (first version 28 Sep 2026): https://arxiv.org/pdf/2609.34198v2
- Gurram, "Measuring What Tool-Using LLM Agents Actually Do: Structured Validation, Causal Error Propagation, and Fabricated Tool Use", v3 7 Nov 2026 (v1 17 Apr 2026, titled "Evaluating Tool-Using Language Agents … AgentProp-Bench"): https://arxiv.org/pdf/2604.16706v3
- Jarmak, "Engineering Reliable Coding Agents: Evaluating and Operating the System Around the Model", 14 Aug 2026 (synthesis): https://arxiv.org/pdf/2608.13867v1
- Xie, Pawagi, Shao, Hu, Wang, "Detecting Inconsistencies in Model Specifications with LLM-as-Verifier Reasoning" (VeriSpec), 1 Oct 2026: https://arxiv.org/pdf/2610.01847v1
- Yu et al., "Does Pass Rate Tell the Whole Story? Evaluating Design Constraint Compliance in LLM-based Issue Resolution" (SWE-Shield), 7 Apr 2026: https://arxiv.org/pdf/2604.05955v1
- Zhang, Wang, Lei (Lumivate), "Catching One in Five: LLM-as-Judge Blind Spots in Production Multi-Turn Transaction Agents", 9 Jun 2026 (vendor self-report): https://arxiv.org/pdf/2606.10315v1
- Han, Yan, Zhang, "More Rejective, Not More Discriminative: The Unit of Verification in Pre-Execution LLM Oversight", 25 Aug 2026: https://arxiv.org/pdf/2608.23941v1
- Luo, Gao (Meta), "Designing Reliable LLM-as-a-Judge Measurement Systems for Multi-Turn Business Agents", 27 Sep 2026 (vendor self-report): https://arxiv.org/pdf/2609.33955v1
- Wang et al., "Benchmarking LLM Judges for Mobile Agent Evaluation" (MobileJudgeBench), 11 Aug 2026: https://arxiv.org/pdf/2608.11434v1
- Hu, Chong (Huawei, Monash), "SWE-Critix: Post-Training Generalist Verifiers for Assessing Coding-Agent Trajectories", v2 12 Oct 2026: https://arxiv.org/pdf/2610.13356v2
- Raj et al. (Scale AI), "Model or Harness? An Interaction-Centric Taxonomy for Localizing Agent Failures", 30 Jul 2026: https://arxiv.org/pdf/2607.28802v1
- Yang et al., "Clarity Is Not Assumed: Understanding LLM-Based Code Generation under Ambiguous Requirements" (Orchid; ASE 2026), v3 27 Sep 2026: https://arxiv.org/pdf/2604.21505v3
- Bodhwani, Tran, Wei (Amazon), "GAUGE: When Not to Trust LLM-as-a-Judge in User-Simulated Evaluation of Task-Oriented Agents", 10 Sep 2026: https://arxiv.org/pdf/2609.12191v1

## Unreachable

None. Every source was fetched as a versioned arXiv PDF.

## Not covered

- **AgentJudgeBench** (Verma et al., ServiceNow, arXiv 2608.26623v1): fetched (it is in the URL file) but not cited. It judges generated tool-call plans on synthetic workflow graphs, not executed trajectories, and its two-column text breaks every candidate quote across columns. Its abstract reports judge alignment falling 1.5 times faster without ground truth; not verified line by line, so not used.
- **Known sources with judge-validation figures not re-quoted**, per the rule for known sources: Fan et al., harness design (2609.20804, r12), AgentLens (2607.06624, r13), SWE-Misbehavior, Advani, Tang, OverclaimBench (r9).
- **Not fetched**, found only as references or search hits: AgentRewardBench (Lù et al., 2025; not 2025–2026 primary for this run's focus), Chou 2026 (Software Quality Journal), Rabinovich et al. 2026 (GEM workshop), "Time to REFLECT" (2605.19196), OSWorld-Pro, iOSWorld, AgentHabit (computer-use and phone agents), and UnderSpecBench (2607.02294; out-of-scope actions, L4's topic).
- **Judge latency and cost** (s per trajectory, per-call tokens) appear in trajectory-judge and More Rejective but are L3's question and are not reported here.
- **Contradictions inside or between real GitHub issues**: searched, not found.
