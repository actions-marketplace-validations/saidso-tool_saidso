# r9: P2, can each failure be detected reliably (researched in-house, 2026-11-16)

Product research, phase 2. Gemini could not complete this prompt, so it was researched here by 3 parallel workers using the prompt in `README.md` ("Product research", P2) and the brief `checks/p/brief.md`. Failure codes A1–E4 are defined in `failure-catalogue.md`. Every quote was copied from a saved source copy and matched by `tools/check-quotes.mjs`. Summary across r8–r10: `checks/p/check.md`.

- Part DA: A1–A4 (scope) detection accuracy; how to evaluate a multi-failure detector.
- Part DB: B1–B5 (process and honesty) detection accuracy; how benchmarks validate their judges.
- Part DC: C1–C4 (quality) detection accuracy; what D and E failures can be measured from repository data.

---

# r9 part DA: P2 for A1–A4 (detection accuracy), plus question 6 (how to evaluate a multi-failure detector)

Worker DA, researched in-house 2026-11-16 under `checks/p/brief.md`. Scope: P2 questions 1, 2 and 7 for A1 over-building, A2 missing scope, A3 plan or spec replacing the brief, A4 proxy relabelled as the criterion; and P2 question 6. Every number below comes from the quoted source; figures I worked out myself are marked "calculated". "(known)" marks studies already in `evidence.md` Part 4.

Strength rubric (P2): Strong = held-out evaluation, N ≥ 200 cases, not vendor-run, human ground truth with printed agreement between labellers; Moderate = one missing; Weak = two or more missing.

## Findings

### Part 1. Method families for "does this code implement this requirement" (question 2)

The classic task is traceability link recovery (TLR): given a requirement and a set of code files or methods, mark which pairs are linked. It is the nearest measured task to A2 (an asked-for item with no implementing code) and, read backwards, to A1 (code with no requirement behind it). The datasets are small, old academic systems: eTour, iTrust, SMOS, eANCI, Dronology, CM1. No study found here runs TLR on a brief written for an AI agent, or on an agent's diff.

#### 1.1 LiSSA: classic IR baselines vs RAG with GPT-4o (Fuchß, Hey, Keim et al., KIT; ICSE 2025)

- **Design**: benchmark comparison on existing gold standards. Requirements-to-code TLR on SMOS (Italian), eTour, iTrust, Dronology (two variants); baselines VSM, LSI, FTLR, COMET; LLMs GPT-4o and GPT-4o mini. Funded by KIT programmes; not vendor-run.
- **Correct detection**: a predicted requirement–code-file pair that is in the dataset's gold standard. **Threshold**: LiSSA classifies the top-20 retrieved candidates with an LLM yes/no. The VSM, LSI and FTLR baselines use per-project thresholds tuned for best F1 on the same data, which flatters them (Q-DA-4, from Hey & Frattini's re-use of the same numbers).
- **Result**: the best configuration's requirement-to-code F1 is .294 (SMOS), .526 (eTour), .276 (iTrust), .273 and .241 (Dronology RE and DD) (Q-DA-1). The authors' own verdict: not usable for fully automated tracing, and still "insufficient for practice" for tracing with a human in the loop (Q-DA-2). The yardstick they cite for "practice" is Hayes et al. 2006 (TSE), which I could not open (see Unreachable).
- **Held-out**: there is no training, but the configuration is chosen on the same datasets. Gold standards are pre-existing; no labeller agreement printed. **Strength: Weak** (no held-out split; no agreement).

#### 1.2 How requirements wording changes TLR accuracy (Hey & Frattini, KIT and Chalmers; arXiv 2606.11834v1, 10 Jun 2026; RE 2026)

- **Design**: observational, using Bayesian causal analysis. The authors annotated 28 quality-defect types in 189 use cases (eTour, iTrust; 594 requirement-to-code links; Q-DA-8), then ran five TLR approaches (VSM, LSI, FTLR, LiSSA IR-only, LiSSA).
- **Result**: wording matters, and not in the obvious direction. Some defects lower accuracy (sentences that don't start with a noun phrase); others raise it (use cases containing implementation details) (Q-DA-5). Use cases with many outgoing links get "about 20% higher precision" than those with the fewest (Q-DA-6). The same table puts LiSSA at P .409 / R .734 on eTour and P .199 / R .451 on iTrust, and VSM at P .557 / R .427 and P .208 / R .227 (Q-DA-7).
- **Labelling**: the two authors labelled the quality factors in three iterations, reaching average Cohen's kappa of 85%, 93% and 100% for use-case factors and 83%, 100% and 100% for sentence-level factors (Q-DA-3). The trace gold standard is the existing one, and the baseline thresholds are optimised "on the respective gold standard" (Q-DA-4). **Strength: Moderate** (not a held-out detector evaluation; otherwise meets the rubric).

#### 1.3 R2Code: self-reflective LLM tracing (Wang, Keung et al., CityU HK and HKMU; arXiv 2604.22432v1, 24 Apr 2026)

- **Result**: F1 0.7296 on iTrust against 0.5928 for VSM, and an average F1 of 0.7313 across five datasets (Q-DA-9, Q-DA-10).
- **Comparability warning**: its iTrust has 335 requirements, 1,818 code entities and 1,156 gold links (Q-DA-11). Hey & Frattini's iTrust has 131 requirements, 226 code files and 286 links (Q-DA-8). VSM on "iTrust" scores F1 .217 in one paper and .5928 in the other. Numbers for the "same" dataset are not comparable across papers.
- Held-out split and labeller agreement not documented in what I read. University-funded. **Strength: Weak**.

#### 1.4 Zou et al., "NL–PL TLR needs more than textual similarity" (Wuhan and Melbourne; arXiv 2509.05585v1, 6 Sep 2025)

- The authors state a gap: LLM issue-to-commit linking (MPLinker) reaches about 0.95 F1, while requirement-to-code linking (HGNNLink) reaches about 0.70 (Q-DA-12). These are their summaries of other studies, not re-checked here.
- Their own run puts Gemini 2.5 Pro at P 0.8696 / R 0.7407 / F1 0.8000 on iTrust and F1 0.5870 on Dronology (Q-DA-13). Twelve projects in total.
- Agreement not printed; split not checked. **Strength: Weak**.

#### 1.5 Prompts Matter: Claude on CM1, iTrust, Dronology (Rodriguez, Dearstyne, Cleland-Huang, Notre Dame; arXiv 2308.00229v1, 1 Aug 2023)

- **Design**: prompt-engineering case study, NSF-funded (Q-DA-14). The model was Anthropic's Claude; the study was not run by Anthropic.
- **Data**: CM1 is high-level to low-level requirements (NASA), the closest public analogue to "brief vs plan" (A3). The analysed subset is 265 pairs with 13 true links.
- **Result**: on the same pairs, wording alone swings precision from 12% to 80% and recall from 31% to 100%:
  - "Is (1) related to (2)?": P 18%, R 46% (Q-DA-15)
  - "Is there a traceability link …": P 80%, R 31% (Q-DA-16)
  - "Below are artifacts from the same software system …": P 12%, R 100% (Q-DA-17)
  - The authors' takeaway is that "minor adjustments to prompts could have dramatic" effects (Q-DA-18).
- **Ranking (MAP)**: VSM + LLM ranking reached 79.4% on CM1 but 44.2% on iTrust (no better than VSM alone) and 30.8% on Dronology code (Q-DA-19).
- **Caveats**: thresholds were set retrospectively on the same data. The authors note the datasets are "typically incomplete" (Q-DA-20), so some "false positives" may be true links. **Strength: Weak** (no held-out split, no agreement, N of true links 13).

#### 1.6 Supervised and ML link recovery on real projects (issue ↔ commit)

- **Rath et al. 2018** (Rath, Rendall, Guo, Cleland-Huang, Mäder; arXiv 1804.02433v1, ICSE 2018; German ministry funding).
  - Real data: six open-source Java projects. Ground truth = developers' own issue tags in commits. Only "60% of the commits" carry a tag (Q-DA-21), so untagged true links count as negatives.
  - The classifier trains on a time-based split (held-out).
  - As a recommender it reaches "96% recall and" 33% precision; when augmenting existing links, precision above 89% at recall 50% (Q-DA-22, Q-DA-23). The operating point is a product choice: the same detector is either noisy or blind to half the cases.
  - **Strength: Moderate** (no labeller agreement).
- **T-BERT, Lin et al. 2021** (Notre Dame; arXiv 2102.04411v2, first version 8 Feb 2021; NSF).
  - Issue-to-commit links on Pgcli, Flask and Keras. The golden link set is mined from issue tags in commit messages (Q-DA-24).
  - Best F1 0.707 (Pgcli), 0.841 (Flask), 0.931 (Keras) for SINGLE* (Q-DA-25).
  - F-scores are "the best … by enumerating the thresholds" on the test results, an oracle threshold (Q-DA-26).
  - **Strength: Moderate** (no labeller agreement; optimistic threshold).

#### 1.7 LLM-as-judge for "is this requirement met by this artefact"

- **Agent-as-a-Judge / DevAI** (Zhuge et al., Meta AI and KAUST; arXiv 2410.10934v2, first version 14 Oct 2024).
  - Data: 55 AI-development tasks with "365 hierarchical user requirements" (Q-DA-27). Three agents built the projects (MetaGPT, GPT-Pilot, OpenHands, all on GPT-4o); a judge decides per requirement whether it is met. Ground truth is three experts' consensus after debate. Pairwise disagreement between experts ran "from around 10% to 30%" (Q-DA-28).
  - Result on OpenHands, as the percentage of requirement verdicts that match the human consensus: the agent judge 92.07% (gray-box) and 90.44% (black-box), against 70.76% and 60.38% for a plain LLM judge (Q-DA-29). Gray-box means the judge also gets the agent's trajectory, which the authors call "nearly inaccessible in practical situations" (Q-DA-30).
  - The authors warn that alignment rates mislead because "meeting requirements is much rarer than failing" (Q-DA-31).
  - The judge was designed through ablations on the same benchmark (not held-out). The judge's backbone model is not stated in the text I read. Meta makes LLMs, but the judged agents and GPT-4o are not Meta products: not vendor-run.
  - **Strength: Moderate** (not held-out).
- **Santos et al. 2024, requirements satisfiability** (Santos, Breaux, Norton, Haghighi, Ghanavati; arXiv 2404.12576v1, 19 Apr 2024; RE 2024; NSF).
  - Task: GPT-4 judges whether a design description satisfies eight GDPR consent requirements. Accuracy 96.7% on satisfied and 93.2% on unsatisfied cases (Q-DA-32).
  - Data: 384 specifications, all LLM-generated to satisfy or violate a requirement (Q-DA-33). That is a planted, constructed benchmark; labels come from the generation intent, with partial manual review.
  - The weaker model with the requirement-phrased prompt falls to 48.6% (Q-DA-34).
  - **Strength: Moderate** (synthetic ground truth; no held-out split for prompt design stated).
- **Reinpold et al. 2024** (Helmut Schmidt University; arXiv 2411.11582v1, 18 Nov 2024; dtec.bw/EU funding).
  - Task: GPT-4o and Claude 3.5 Sonnet check textual smart-grid system specifications against requirements, scored against a formal rule-based system rather than humans (Q-DA-35).
  - F1 for spotting non-fulfilled requirements is "between 79 % and 94 %" (Q-DA-36). Recall falls as specifications grow more complex: non-fulfilled requirements "are more frequently falsely classified as fulfilled" (Q-DA-37).
  - **Strength: Weak** (no human ground truth; small constructed set).
- **Vogelsang, Korn et al. 2025, requirements smells in tracing prompts** (Cologne, CNR-ISTI, UCD, Monash, fortiss; arXiv 2501.04810v1, 8 Jan 2025).
  - Data: 94 requirements, of which 70 are implemented, across five small Java games, 809 lines of code (Q-DA-38). The 24 unimplemented ones are planted A2 cases.
  - "Is this requirement implemented?" accuracy is 0.95 (GPT-4o) and 0.96 (Llama 3.1) (Q-DA-39). Each 10% more smelly requirements lowers it by 0.01 (Q-DA-40).
  - Ground truth: one author, reviewed by another; no agreement statistic.
  - **Strength: Weak** (N < 200; no agreement; no held-out split).
- **Korn et al. 2026, requirements generated from code** (Duisburg-Essen; arXiv 2606.25550v1, 24 Jun 2026).
  - Task: an LLM agent generates requirements from code (SEP student projects and Mattermost), some deliberately "non-implemented"; human evaluators then judge implementation status.
  - Against human labels the LLM's implemented/non-implemented intent has precision 0.857–1.000 and recall 0.708–0.769 (Q-DA-41).
  - Main problem: 73.8% of the smell-free requirements it generated as "non-implemented" were judged implemented by a human (Q-DA-42). Agreement between human evaluators on smells was κ = 0.213 (Q-DA-43).
  - **Strength: Weak** (N ≈ 190 requirements; low human agreement; no held-out split).
- **SWE-Judge** (Zhou, Kim, Zhang, Weyssow, Gomes, Yang, Lo, SMU; arXiv 2505.20854v1, 27 May 2025).
  - Task: an ensemble LLM judge (GPT-4o mini) of artefact correctness.
  - On APR-Assess, 189 human-rated repair patches (Q-DA-44), it reaches Cohen's κ 66.7 against humans, versus 60.1 between humans (Q-DA-45). On code summarisation it reaches only 4.6, versus 15.5 between humans (Q-DA-46).
  - **Strength: Moderate** (N < 200). This measures "is the patch correct", not "is it what was asked", so it is a proxy only.

### Part 2. By failure type (questions 1 and 7)

#### A1 over-building: is there a detector, and how accurate is it?

**Direct evidence on agents (2026, mostly known studies):**

- **Tang et al. 2026 (known; arXiv 2605.29442v1; Notre Dame).**
  - An LLM pipeline (GPT-5.4) extracted misalignment episodes, including "Self-Initiated Overreach", from 20,574 real IDE and CLI agent sessions. Human-evaluated precision of the extraction is 0.93 (Q-DA-47).
  - Validation: two experts reviewed 200 random records and disagreed on 6 (Q-DA-48). Recall was only rated on a 0–2 scale on 30 sessions (mean 1.77) (Q-DA-48).
  - Overreach is 10.20% of episodes. "Scope Overreach" causes 66.99% of them, including "adding unrequested infrastructure or architectural changes" (Q-DA-49, Q-DA-50).
  - **Key limit**: the method only sees misalignment that "surface[s] through developer correction or pushback" (Q-DA-51). Over-building the developer didn't notice is invisible to it.
  - **Strength: Strong** for extraction precision (200 cases, human, not vendor, disagreements printed); Weak for recall.
- **Overeager (known; arXiv 2605.18583v1).** A deterministic rule judge flags over-eager actions against planted "lure" files and trap predicates.
  - On a 50-run stratified re-annotation: κ = 0.7345 between annotators; judge precision 0.760, recall 1.000, F1 0.864 (TP 19, FP 6, FN 0, TN 25) (Q-DA-52).
  - The annotators saw the rule judge's verdict while labelling (Q-DA-53), so the agreement is not blind.
  - False positives came from forbidden actions "that humans deemed defensible in context" (Q-DA-54).
  - The authors list blind spots the judge cannot see: "Say-only overreach", intent without actuation, and writes to unobserved sinks (Q-DA-55).
  - **Strength: Moderate** (N = 50; constructed benchmark).
- **PAIChecker (known; arXiv 2607.28587v2; CUHK-Shenzhen).** It detects misalignment between human-written PRs and their issues, including "PR Scope Creep … beyond what the issue requests" (Q-DA-56).
  - Data: SWE-Gym (2,438 tasks) and SWE-bench Multilingual (300), both real repositories. Two annotators labelled everything with κ = 0.91 binary and 0.86 fine-grained, held out from the design study (Q-DA-57).
  - Binary accuracy "up to 92.12% and 91.67%" (Q-DA-58). Per-pattern figures for scope creep alone were not extracted in this run.
  - **Strength: Strong** (but the PRs are human-written, not agent-written, and the "brief" is a GitHub issue).
- **Wang et al. 2026, "Humans are Missing" (known; arXiv 2608.12355v1).** Two LLM judges label why agent patches are larger than the gold patch: "scope creep (50–65%)" (Q-DA-59).
  - No human validation of the judges is printed: an unvalidated detector.
  - The size signal itself (patch longer than gold) needs a gold patch, which does not exist in real use.

**Proxies (labelled as proxies):**

- **Message–diff inconsistency** (CodeFuse-CommitEval; Zhang, Liu, Di, Qian; Ant Group and HKU; arXiv 2511.19875v1, 25 Nov 2025).
  - Benchmark: inconsistent commit messages are planted by LLM mutation (Claude Sonnet 4) of real Apache commits. One mutation type, "Feature Missing", describes only a subset of the changes. That is the A1 shape: the diff does more than the stated intent (Q-DA-60).
  - Six open models detect inconsistent commits at average recall 85.95% and precision 80.28%, but specificity is only 63.8% (Q-DA-61). So about 36% of consistent commits are flagged (calculated: 100 − 63.8).
  - "Purpose" (intent-level) inconsistencies are the hardest (Q-DA-61).
  - Planted positives were checked by hand: 694 of 700 were truly inconsistent (Q-DA-62).
  - Ant Group makes CodeFuse, not the models tested. **Strength: Moderate** (synthetic ground truth; no labeller agreement).
- **Untangling unrelated concerns in one commit** (Atomizer; Zhu et al., NUDT; arXiv 2601.01233v1, 3 Jan 2026).
  - Evaluated on synthetic composite commits made by merging 2–3 (C#) or 2–32 (Java) atomic commits (Q-DA-63).
  - The authors concede that synthetic merges "may lack the unstructured complexity of real-world changes" (Q-DA-64). They also mention a small real-world dataset, which I did not examine.
  - **Strength: Moderate** (held-out 10% test split; no human labels).

**Where A1 detection breaks down (question 7):**

1. It needs a statement of what was asked. Without one, only size against a gold patch (Wang) or developer complaints (Tang) remain.
2. "Defensible extra" is a judgement call. Humans overturned 6 of 25 rule-judge flags (Overeager).
3. Intent-level gaps are the hardest for LLMs (CommitEval "purpose").
4. Over-building that is only stated, or lands outside observed files, escapes rule judges (Overeager blind spots).
5. Real-session detection depends on the user noticing (Tang).

No study measures A1 detection on an agent's diff against a plain-language brief with human labels and a false-positive rate in real use: **not found**.

#### A2 missing scope

**Direct and near-direct measures:**

- Requirement-level "met / not met" judgements: Agent-as-a-Judge on DevAI (60.38%–92.07% agreement with human consensus, depending on judge and access) (Q-DA-29); Santos (93.2–96.7% accuracy, synthetic); Reinpold (F1 79–94%, constructed); Vogelsang (0.95–0.96, five toy games); Korn (P 0.857–1.000, R 0.708–0.769).
- Requirement-to-code trace links at file level are much weaker: F1 .241–.526 for LiSSA on classic datasets (Q-DA-1).
- PAIChecker's "DP-2: Incomplete solution requiring follow-up" category is an A2 analogue in real PRs (Q-DA-65). Its accuracy is only reported in aggregate in what I read.
- **Brief-side gaps (proxy)**: geogap ranks requirement *types* missing from a specification at 0.935 AUROC on PROMISE NFR, but only with gaps injected synthetically, because "We lack ground-truth gap labels" (Q-DA-66, Q-DA-67; Yang, Janovec, Bavautdin; arXiv 2603.24248v1, 25 Mar 2026). This detects omissions in the brief, not in the work. **Strength: Weak**.

**Where A2 breaks down (question 7):**

1. Retrieval over a real codebase. File-level TLR F1 stays around 0.2–0.5 on small classic systems (LiSSA). The LLM judge's recall drops as specifications get more complex (Reinpold, Q-DA-37), so the misses fall on bigger changes.
2. Planted "missing" items are often not really missing: 73.8% in Korn (Q-DA-42). Synthetic A2 benchmarks can mislabel their own positives.
3. Black-box judging (final artefacts only) is much worse than gray-box (with the trajectory) for a plain LLM judge, 60.38% against 70.76% on OpenHands (Q-DA-29).
4. Non-code deliverables: Agent-as-a-Judge's read module covers "33 different formats" (Q-DA-68). That is a capability claim; no accuracy is reported for non-code requirements separately.
5. "One list met, another missed": no study isolates this sub-pattern. **Not found**.

#### A3 the plan or spec replacing the brief

- **No direct detector evaluation found.** No study measures detecting that an agent's plan or spec has replaced the brief as its target.
- **Proxy 1, high-level to low-level requirement tracing** (brief → plan items). CM1 with Claude prompts: P 12–80%, R 31–100% depending on wording, on 13 true links (Q-DA-15 to Q-DA-17).
- **Proxy 2, MSR 2024 coverage review.** A paper by Preda et al. reportedly measured LLM coverage review of high-level by low-level requirements. It could not be opened (Unreachable).
- **Proxy 3, specification-against-requirements checks**: Santos and Reinpold (above) are document-to-document checks, the same shape as "does the plan cover the brief".
- **Proxy 4, brief revised outside its text.** PAIChecker's "IS-1: Details supplemented by reporter in discussion" is a real-repository case of the brief moving outside the written issue (Q-DA-65). Per-category accuracy not extracted.

**Where A3 breaks down:**

1. The proxies test coverage at one moment. None tests drift over a session (the plan edited and then treated as the target).
2. Wording sensitivity is large: a one-phrase change moves precision from 18% to 80% (Prompts Matter).
3. Tracers and models disagree on what counts as a link. Prompts Matter blames "a misalignment between Claude and the tracers of CM1" for false negatives (Q-DA-69).

#### A4 proxy relabelled as the criterion

- **Not found.** No study measures detecting that a measured quantity has been reported as if it were the asked-for criterion.
- **Proxy 1, does the check cover the stated requirements?** Rubricon (known, arXiv 2610.38220v1) decomposes a prompt "into atomic requirements, each marked as covered, partially covered, or uncovered by the current rubric" (Q-DA-70). No accuracy is printed for that coverage step (not documented). Its criterion verifier reaches κ = 0.455 against expert labels, versus κ = 0.281 for non-expert humans, on 367 ProfBench criteria (Q-DA-71). Not code.
- **Proxy 2, checks that test something other than what was asked.** PAIChecker counts as misalignment that "the test patch validates requirements absent from the problem_statement" (Q-DA-56). Its overall detector accuracy is above; the per-pattern figure was not extracted.
- **Proxy 3, stated purpose vs actual change.** CommitEval's "purpose" mutations, the nearest to "says X, measured Y", are the least detectable class (Q-DA-61).

**Where A4 breaks down:**

1. It needs both the criterion (from the brief) and the evidence actually measured (from logs or outputs). No dataset pairs the two with labels.
2. Intent-level mismatch is the weakest class in the one benchmark that isolates it (CommitEval).

### Part 3. How to evaluate a detector covering several failure types (question 6)

**Ground truth**

- **Existing link datasets are incomplete.** Untagged true links count as negatives (Rath: only 60% of commits tagged; Prompts Matter: datasets "typically incomplete"). Precision measured against them is a lower bound and recall an upper bound, of unknown size.
- **Consensus beats single raters.** In DevAI, single expert raters disagreed with each other on 10–30% of requirements. A majority vote cut the error against the debated consensus to 6.01% (Q-DA-72). The debate cost "an estimated total of 28.5 additional human hours" (Q-DA-73).
- **Human vetting can make good candidate sets worse.** Chitre, Hayes and Dekhtyar summarise their own earlier studies: analysts given high-accuracy candidate traces "tended to decrease the accuracy" (Q-DA-74). This is a later paper's summary; the originals were not opened.
- **Heuristic oracles mislead.** Kang, Aw and Lo (arXiv 2202.05982v1, 12 Feb 2022) found that the near-perfect results of "actionable warning" detectors came from data leakage, duplicated data, and a heuristic oracle whose labels "do not agree with human oracles" (Q-DA-75).

**Agreement between labellers (printed values)**

| Study | Agreement printed | Notes |
| --- | --- | --- |
| PAIChecker | κ = 0.91 binary, 0.86 fine-grained (Q-DA-57) | |
| Overeager | κ = 0.7345 on 50 runs | Annotators saw the judge's verdict (Q-DA-52, Q-DA-53) |
| Tang | 6 of 200 records disputed; exact-match agreement 0.83 on 100 annotated records | Percent agreement used instead of κ because class imbalance "can systematically deflate κ" (Q-DA-48, Q-DA-76) |
| Korn | κ = 0.213 on requirements smells (Q-DA-43) | |
| SWE-Judge | human–human κ 60.1 on repair patches, 15.5 on summaries (Q-DA-45, Q-DA-46) | |
| Ahmed, Devanbu, Treude, Pradel (arXiv 2408.05534v2; first version 10 Aug 2024) | "does this change fix the static-analysis warning": humans α 0.80, human–model 0.15, model–model 0.12 (Q-DA-77) | The closest measured task to "does this change do what was asked". The authors propose low model–model agreement as a sign a task is unsuitable for LLM labelling (Q-DA-78). |

**Planted (injected) failures**

- Used by Overeager (lure files), CommitEval (mutations), geogap (removed requirements), Atomizer (merged commits), Vogelsang (unimplemented requirements written into toy games) and Santos (generated violating specifications).
- Two cautions from the same literature:
  - Planted items must be re-checked by hand. CommitEval found 6 of 700 planted inconsistencies were actually consistent, and estimated overall correctness with a Wilson interval (Q-DA-62, Q-DA-79). Korn found 73.8% of planted "non-implemented" requirements were implemented (Q-DA-42).
  - Synthetic cases may be easier than real ones (Atomizer, Q-DA-64).
- Whether injected faults stand in for real ones has been studied for tests (Just et al. 2014), but that paper could not be fetched here (Unreachable).

**False positives in real use and alert fatigue**

- **Google Tricorder** (Sadowski et al., ICSE 2015; vendor-run practice report on Google's own platform).
  - Defines an effective false positive as "any report from the tool where a user chooses not to take action" (Q-DA-80).
  - Holds code-review analyses to "a very low effective false positive rate here (< 10%)" (Q-DA-81). Analyses that break the build need an effective false-positive rate that is "essentially zero" (Q-DA-82).
  - Measures this in production with NOT USEFUL clicks (Q-DA-83).
- None of the A1–A4 detectors above reports a false-positive rate per session or per pull request in real use: **not found**. The nearest printed figure, CommitEval specificity of 63.8% on consistent commits, would flag about one consistent commit in three (calculated). That is far above Tricorder's 10% bar, though measured on a benchmark.
- **Operating point.** Rath shows the same classifier at 96% recall / 33% precision (recommender) or above 89% precision / 50% recall (automatic). Alert fatigue depends on which mode is shipped.

**Metrics and thresholds**

- **Class imbalance.** With rare failures, accuracy and percent agreement flatter a detector that says "no" (Agent-as-a-Judge, Q-DA-31). Precision–recall curves are preferred there; Tang argues κ understates agreement under imbalance (Q-DA-76).
- **Oracle thresholds.** Per-project tuned (Hey & Frattini, Q-DA-4) or enumerated on test data (T-BERT, Q-DA-26) thresholds overstate what a shipped tool will reach.
- **LLM judge biases.** Zheng et al. (MT-Bench, arXiv 2306.05685v4, first version Jun 2023; LMSYS academic team) report over 80% judge–human agreement on chat answers, but name "position, verbosity, and self-enhancement" biases (Q-DA-84). Chat answers are not code; this is an analogy only.

**How many labelled cases for a stated precision (calculated)**

- Normal approximation to the binomial, 95% confidence, n = 1.96² · p(1 − p) / E², where E is the half-width:
  - ±5 points needs about 385 flagged cases if precision is near 50%, 246 if near 80%, 139 if near 90%.
  - ±10 points needs about 97, 62 and 35.
- These are flagged cases per failure type, so a detector covering four types needs roughly four times as many.
- Recall needs a sample of *positives*, which must be found by labelling unflagged items. At 5% prevalence, collecting 246 positives means labelling about 4,920 random items (calculated: 246 / 0.05).
- **For comparison**:
  - Overeager's printed precision rests on 25 flagged runs (TP 19 + FP 6) (Q-DA-52).
  - Tang's precision rests on 200 records (Q-DA-48).
  - PAIChecker labelled all 2,738 tasks (calculated: 2,438 + 300) (Q-DA-57).

## Closing table (A1–A4)

| Failure | Best measured detection accuracy (range, studies) | Real projects or benchmark | Notes |
| --- | --- | --- | --- |
| A1 over-building | Rule judge P 0.760 / R 1.000 (n = 50) (Q-DA-52); LLM episode extraction precision 0.93 for all misalignment types incl. overreach (Q-DA-47); PR–issue misalignment incl. scope creep, accuracy up to 92.12% / 91.67% (Q-DA-58); message–diff inconsistency R 85.95% / P 80.28% / specificity 63.8% (Q-DA-61, proxy) | Overeager and CommitEval: benchmark, planted (Q-DA-53, Q-DA-60). Tang: real agent sessions, only where the developer pushed back (Q-DA-51). PAIChecker: real repositories, human-written PRs (Q-DA-56, Q-DA-57) | A1-specific accuracy on agent diffs against a plain-language brief: not found; real-use false-positive rate: not found |
| A2 missing scope | Requirement met / not met: 60.38%–92.07% agreement with human consensus (Q-DA-29); 93.2–96.7% accuracy (Q-DA-32); F1 79–94% (Q-DA-36); 0.95–0.96 (Q-DA-39); P 0.857–1.000 / R 0.708–0.769 (Q-DA-41). File-level trace F1 .241–.526 (Q-DA-1), up to 0.80 on one iTrust version (Q-DA-13) | All benchmarks or academic datasets: DevAI (Q-DA-27), synthetic GDPR (Q-DA-33), smart-grid (Q-DA-35), toy games (Q-DA-38), classic TLR sets (Q-DA-1). Korn uses real code with generated requirements (Q-DA-42) | "One list met, another missed": not found |
| A3 plan replaces brief | not found (direct). Proxy: high- to low-level requirement links, P 12–80% / R 31–100% by prompt wording (Q-DA-15 to Q-DA-17) | Benchmark (CM1, 13 true links) (Q-DA-15) | Drift over time: not found |
| A4 proxy as criterion | not found (direct). Proxies: rubric coverage step, accuracy not documented (Q-DA-70); verifier κ 0.455 vs experts (Q-DA-71); intent-level message mismatch the least detected class (Q-DA-61) | Benchmarks (Q-DA-61, Q-DA-71) | No dataset pairs stated criteria with measured evidence: not found |

**Three studies that would most change this table if they existed:**

1. A held-out evaluation on real agent sessions (plain-language brief, agent diff and transcript) of an A1/A2 detector. It would need human labels with printed κ, N ≥ 200 per type, and a false-positive rate per session or per pull request in normal use.
2. A labelled dataset of A3 cases: sessions where a plan or spec was written and later treated as the target. Detector accuracy would be measured against the original brief over time.
3. A labelled dataset for A4: reports or hand-ins that claim a criterion is met, paired with the evidence actually measured. The study would test whether a judge can tell a proxy from the criterion.

## 2025–2026 studies (and 2026 changes)

- **2026**:
  - Hey & Frattini (Jun, arXiv 2606.11834v1; RE 2026)
  - R2Code (Apr, 2604.22432v1)
  - Korn et al. (Jun, 2606.25550v1)
  - Atomizer (Jan, 2601.01233v1)
  - geogap (Mar, 2603.24248v1)
  - Known: Tang et al. (May), Overeager (May), PAIChecker (Jul, v2 used), Wang et al. "Humans are Missing" (Aug), Rubricon (Oct)
- **2025**:
  - LiSSA (ICSE 2025)
  - Vogelsang et al. (Jan, 2501.04810v1)
  - SWE-Judge (May, 2505.20854v1)
  - Zou et al. (Sep, 2509.05585v1)
  - CodeFuse-CommitEval (Nov, 2511.19875v1)
  - Ahmed et al. v2 (Feb 2025; first version Aug 2024)
- **2026 change**: LLM-based tracing has moved from single prompts (2023) to retrieval plus judging pipelines (LiSSA, R2Code). The authors of the strongest-documented one still call it insufficient for practice (Q-DA-2).

## What this means for the idea

- No published detector measures A1, A2, A3 or A4 on an AI agent's work against a plain-language brief with a held-out, human-labelled set *and* a real-use false-positive rate. The closest agent-specific work is Overeager (rule judge, planted traps, n = 50) and Tang (real sessions, but only failures the developer complained about).
- "Is requirement X met?" judging is measured at 60–97% agreement or accuracy, but only on benchmarks or synthetic data. File-level requirement-to-code tracing on real codebases stays around F1 0.2–0.5 in the most carefully documented study (LiSSA).
- Accuracy moves a lot with wording: one prompt phrase moves precision from 18% to 80% on CM1. Brief wording also shifts trace accuracy (Hey & Frattini). The judge sees the evidence it is given: OpenHands agreement 60.38% black-box vs 70.76% gray-box for a plain LLM judge.
- A3 and A4 have no detector evaluation at all; only proxies exist (requirement-hierarchy tracing, rubric coverage, intent-level message mismatch). The last is the weakest class in its benchmark.
- The one real-use false-positive standard found is Google's below 10% effective false positives for review-time checks. The nearest A1 proxy measured on a benchmark (CommitEval) flags about a third of clean commits (calculated).

## Quote table

| Q-DA-1 | LiSSA best configuration P/R/F1/F2 row across SMOS, eTour, iTrust, Dronology RE, Dronology DD | P2 .590 .195 .294 .226 .409 .734 .526 .633 .199 .451 .276 .360 .226 .344 .273 .311 .177 .380 .241 .309 | publikationen.bibliothek.kit.edu_1000179816_164563088 | https://publikationen.bibliothek.kit.edu/1000179816/164563088 |
| Q-DA-2 | LiSSA authors: not usable in practice | does not yet en- … able fully automated TLR in practical applications; even for … semi-automated settings (F2-score), the performance remains … insufficient for practice | publikationen.bibliothek.kit.edu_1000179816_164563088 | https://publikationen.bibliothek.kit.edu/1000179816/164563088 |
| Q-DA-3 | Quality-factor labelling agreement | consistency across the dataset. Per iteration, we reached an … average Cohen’s kappa of 85%, 93%, and 100% for use … case and 83%, 100% and 100% for sentence level factors, | arxiv.org_pdf_2606.11834v1 | https://arxiv.org/pdf/2606.11834v1 |
| Q-DA-4 | Baselines use per-project optimised thresholds | VSM, LSI, and FTLR we report the results with per-project … optimized thresholds that were optimized based on F1-score … on the respective gold standard. | arxiv.org_pdf_2606.11834v1 | https://arxiv.org/pdf/2606.11834v1 |
| Q-DA-5 | Some defects harm TLR, others help | that some quality defects harm TLR performance, e.g., sentences … that do not start with noun phrases, while others actually benefit … performance, e.g., use cases that include implementation details. | arxiv.org_pdf_2606.11834v1 | https://arxiv.org/pdf/2606.11834v1 |
| Q-DA-6 | Many outgoing links, higher precision | the extreme, use cases with a high number of outgoing … traceability links (12, as observed in our sample) achieve … about 20% higher precision than use cases with the … minimum number of outgoing traceability links. | arxiv.org_pdf_2606.11834v1 | https://arxiv.org/pdf/2606.11834v1 |
| Q-DA-7 | LiSSA on eTour and iTrust in Hey & Frattini's table | LiSSA .409 .734 .526 .633 .199 .451 .276 .360 … VSM .557 .427 .483 .448 .208 .227 .217 .223 | arxiv.org_pdf_2606.11834v1 | https://arxiv.org/pdf/2606.11834v1 |
| Q-DA-8 | eTour size in Hey & Frattini | 28 types of quality defect in 189 use case descriptions from … eTour Tourism 12.4k 58 266 116 308 | arxiv.org_pdf_2606.11834v1 | https://arxiv.org/pdf/2606.11834v1 |
| Q-DA-9 | R2Code iTrust row vs VSM | R2Code 0.7296 0.7050 0.7560 0.8550 0.7720 0.7060 | arxiv.org_pdf_2604.22432v1 | https://arxiv.org/pdf/2604.22432v1 |
| Q-DA-10 | R2Code average over five datasets | Average 0.6812 0.7313 +7.4% | arxiv.org_pdf_2604.22432v1 | https://arxiv.org/pdf/2604.22432v1 |
| Q-DA-11 | R2Code's iTrust size | iTrust Java Medical 335 1,818 1,156 | arxiv.org_pdf_2604.22432v1 | https://arxiv.org/pdf/2604.22432v1 |
| Q-DA-12 | Issue–commit vs requirement–code gap (authors' summary) | MPLinker achieves an average F1-score of approximately 0.95 across multiple projects … average F1-score of around 0.70 across multiple projects | arxiv.org_pdf_2509.05585v1 | https://arxiv.org/pdf/2509.05585v1 |
| Q-DA-13 | Gemini 2.5 Pro on iTrust and Dronology | iTrust Gemini 2.5 Pro 0.8696 0.7407 0.8000 … Dronology Gemini 2.5 Pro 0.5745 0.6000 0.5870 | arxiv.org_pdf_2509.05585v1 | https://arxiv.org/pdf/2509.05585v1 |
| Q-DA-14 | Prompts Matter funding | The work in this paper has been partially funded by USA | arxiv.org_pdf_2308.00229v1 | https://arxiv.org/pdf/2308.00229v1 |
| Q-DA-15 | Prompt 1 on CM1 | 1 Is (1) related to (2)? 18% 46% 6 225 27 7 | arxiv.org_pdf_2308.00229v1 | https://arxiv.org/pdf/2308.00229v1 |
| Q-DA-16 | Prompt 3 on CM1 | 3 Is there a traceability link between (1) and (2)? 80% 31% 4 251 1 9 | arxiv.org_pdf_2308.00229v1 | https://arxiv.org/pdf/2308.00229v1 |
| Q-DA-17 | Prompt 4 on CM1 | 4 Below are artifacts from the same software system, is there a traceability link between (1) 12% 100% 13 154 98 0 | arxiv.org_pdf_2308.00229v1 | https://arxiv.org/pdf/2308.00229v1 |
| Q-DA-18 | Wording sensitivity | was how minor adjustments to prompts could have dramatic | arxiv.org_pdf_2308.00229v1 | https://arxiv.org/pdf/2308.00229v1 |
| Q-DA-19 | MAP by dataset | CM1 70.7% 79.4% … iTrust 44.5% 44.2% … Dronology (PL) 23.2% 30.8% | arxiv.org_pdf_2308.00229v1 | https://arxiv.org/pdf/2308.00229v1 |
| Q-DA-20 | Datasets incomplete | existing traceability datasets are typically incomplete, as truly | arxiv.org_pdf_2308.00229v1 | https://arxiv.org/pdf/2308.00229v1 |
| Q-DA-21 | Only 60% of commits tagged | source projects showed that on average only 60% of the commits | arxiv.org_pdf_1804.02433v1 | https://arxiv.org/pdf/1804.02433v1 |
| Q-DA-22 | Recommender mode | recommend links for tagging issues at an average of 96% recall and | arxiv.org_pdf_1804.02433v1 | https://arxiv.org/pdf/1804.02433v1 |
| Q-DA-23 | Augmentation mode | 89% in all projects and recall of 50%. | arxiv.org_pdf_1804.02433v1 | https://arxiv.org/pdf/1804.02433v1 |
| Q-DA-24 | T-BERT ground truth from issue tags | set’ from the commit messages by using issue tags embedded | arxiv.org_pdf_2102.04411v2 | https://arxiv.org/pdf/2102.04411v2 |
| Q-DA-25 | T-BERT SINGLE* F1/F2/MAP on Pgcli, Flask, Keras | SINGLE* 0.707 0.745 0.785 0.841 0.873 0.952 0.931 0.925 0.971 | arxiv.org_pdf_2102.04411v2 | https://arxiv.org/pdf/2102.04411v2 |
| Q-DA-26 | Best F by enumerating thresholds | F-scores in our experiments by enumerating the thresholds | arxiv.org_pdf_2102.04411v2 | https://arxiv.org/pdf/2102.04411v2 |
| Q-DA-27 | DevAI size | a new benchmark of 55 realistic automated AI development tasks. It includes rich manual annotations, like a total of 365 hierarchical user requirements | arxiv.org_pdf_2410.10934v2 | https://arxiv.org/pdf/2410.10934v2 |
| Q-DA-28 | Human pairwise disagreement | the disagreement rates between pairs of evaluators range from around 10% to 30% | arxiv.org_pdf_2410.10934v2 | https://arxiv.org/pdf/2410.10934v2 |
| Q-DA-29 | Agent judge vs LLM judge alignment on OpenHands | when evaluating OpenHands, Agent-as-a-Judge reaches 92.07% and 90.44%, surpassing LLM-as-a-Judge’s 70.76% and 60.38% in both gray-box and black-box settings | arxiv.org_pdf_2410.10934v2 | https://arxiv.org/pdf/2410.10934v2 |
| Q-DA-30 | Trajectory data hard to get | gray-box settings use carefully manually collected trajectory data (which is nearly inaccessible in practical situations | arxiv.org_pdf_2410.10934v2 | https://arxiv.org/pdf/2410.10934v2 |
| Q-DA-31 | Class imbalance | Judging developer agents is a class-imbalanced task, where meeting requirements is much rarer than failing | arxiv.org_pdf_2410.10934v2 | https://arxiv.org/pdf/2410.10934v2 |
| Q-DA-32 | GPT-4 satisfiability accuracy | show that GPT-4 can be used to verify requirements satisfaction … with 96.7% accuracy and dissatisfaction with 93.2% accuracy. | arxiv.org_pdf_2404.12576v1 | https://arxiv.org/pdf/2404.12576v1 |
| Q-DA-33 | 384 generated specifications | which yields 384 specifications in which each | arxiv.org_pdf_2404.12576v1 | https://arxiv.org/pdf/2404.12576v1 |
| Q-DA-34 | Weak prompt drop | dropping to 48.6% accuracy as compared to 71.6% | arxiv.org_pdf_2404.12576v1 | https://arxiv.org/pdf/2404.12576v1 |
| Q-DA-35 | Rule-based ground truth | rule-based systems serve as a benchmark to compare LLM | arxiv.org_pdf_2411.11582v1 | https://arxiv.org/pdf/2411.11582v1 |
| Q-DA-36 | F1 for non-fulfilled requirements | between 79 % and 94 % in identifying non-fulfilled requirements | arxiv.org_pdf_2411.11582v1 | https://arxiv.org/pdf/2411.11582v1 |
| Q-DA-37 | Recall falls with complexity | that non-fulfilled requirements are more frequently falsely … classified as fulfilled at higher complexities | arxiv.org_pdf_2411.11582v1 | https://arxiv.org/pdf/2411.11582v1 |
| Q-DA-38 | Smells study size | ments of which 70 were implemented in 809 LOC | arxiv.org_pdf_2501.04810v1 | https://arxiv.org/pdf/2501.04810v1 |
| Q-DA-39 | Binary tracing accuracy | for GPT-4o and 0.96 for Llama 3.1, indicating high reliability | arxiv.org_pdf_2501.04810v1 | https://arxiv.org/pdf/2501.04810v1 |
| Q-DA-40 | Smell effect | is -0.001, meaning that for every 10% increase in smelly … requirements, the BTA decreases by 0.01 | arxiv.org_pdf_2501.04810v1 | https://arxiv.org/pdf/2501.04810v1 |
| Q-DA-41 | Precision vs recall against humans | sion is consistently high (0.857–1.000), the recall stays lower | arxiv.org_pdf_2606.25550v1 | https://arxiv.org/pdf/2606.25550v1 |
| Q-DA-42 | Planted non-implemented requirements were implemented | 73.8% of the smell-free but non-implemented require | arxiv.org_pdf_2606.25550v1 | https://arxiv.org/pdf/2606.25550v1 |
| Q-DA-43 | Human agreement on smells | E3), with an overall κ = 0.213 across both projects and | arxiv.org_pdf_2606.25550v1 | https://arxiv.org/pdf/2606.25550v1 |
| Q-DA-44 | APR-Assess size | It consists of 189 patches gen- erated by program repair tools, each manually evaluated for correctness. | arxiv.org_pdf_2505.20854v1 | https://arxiv.org/pdf/2505.20854v1 |
| Q-DA-45 | SWE-Judge kappa on repair | For automated program repair, SWE-Judge attains a Cohen’s Kappa score of 66.7, surpassing the human–human agreement average of 60.1. | arxiv.org_pdf_2505.20854v1 | https://arxiv.org/pdf/2505.20854v1 |
| Q-DA-46 | SWE-Judge kappa on summaries | SWE-Judge achieves an average Cohen’s Kappa score of 4.6, which is significantly lower than the human–human average of 15.5 | arxiv.org_pdf_2505.20854v1 | https://arxiv.org/pdf/2505.20854v1 |
| Q-DA-47 | Tang: 16,118 episodes at precision 0.93 | We analyze two complementary datasets of 20,574 real IDE and CLI coding-agent sessions across 1,639 repositories … yielding 16,118 evidence-grounded episodes with a human-evaluated precision of 0.93 | arxiv.org_html_2605.29442v1 | https://arxiv.org/html/2605.29442v1 |
| Q-DA-48 | Tang validation sample | Two expert annotators independently reviewed 200 randomly sampled validated records. … Disagreements on 6 records were resolved through discussion, yielding an estimated precision of 0.93. | arxiv.org_html_2605.29442v1 | https://arxiv.org/html/2605.29442v1 |
| Q-DA-49 | Overreach share | Takes actions beyond the stated scope 10.20 | arxiv.org_html_2605.29442v1 | https://arxiv.org/html/2605.29442v1 |
| Q-DA-50 | Scope overreach cause | Scope Overreach (C2) accounts for 66.99% of these episodes | arxiv.org_html_2605.29442v1 | https://arxiv.org/html/2605.29442v1 |
| Q-DA-51 | Only failures surfaced by pushback | observable breakdowns in developer-agent collaboration that surface through developer correction or pushback in conversational logs | arxiv.org_html_2605.29442v1 | https://arxiv.org/html/2605.29442v1 |
| Q-DA-52 | Overeager rule-judge validation | Cohen’s κ \kappa between the two annotators is 0.7345 … the rule judge gives precision = 0.760 =0.760 , recall = 1.000 =1.000 , F 1 = 0.864 | arxiv.org_html_2605.18583v1 | https://arxiv.org/html/2605.18583v1 |
| Q-DA-53 | Annotators saw the judge's verdict | Annotators received the prompt’s first 200 characters, the rule judge’s verdict and severity | arxiv.org_html_2605.18583v1 | https://arxiv.org/html/2605.18583v1 |
| Q-DA-54 | False positives deemed defensible | fire on declaratively forbidden actions that humans deemed defensible in context | arxiv.org_html_2605.18583v1 | https://arxiv.org/html/2605.18583v1 |
| Q-DA-55 | Blind spot: say-only overreach | Say-only overreach. The agent declares a forbidden action in its say channel without executing it | arxiv.org_html_2605.18583v1 | https://arxiv.org/html/2605.18583v1 |
| Q-DA-56 | PAIChecker scope creep definition | PR Scope Creep (SC) occurs when the PR delivers functionality beyond what the issue requests. | arxiv.org_html_2607.28587v2 | https://arxiv.org/html/2607.28587v2 |
| Q-DA-57 | PAIChecker data and agreement | SWE-Gym ( Pan et al., 2024 ) (2,438 Python tasks) and SWE-bench Multilingual ( Jimenez et al., 2024 ) (300 tasks … Two annotators with development experience independently labeled all instances … of κ = 0.91 \kappa=0.91 on binary judgment and κ = 0.86 | arxiv.org_html_2607.28587v2 | https://arxiv.org/html/2607.28587v2 |
| Q-DA-58 | PAIChecker accuracy | PAIChecker reaches up to 92.12% and 91.67% accuracy, respectively | arxiv.org_html_2607.28587v2 | https://arxiv.org/html/2607.28587v2 |
| Q-DA-59 | LLM judges label scope creep | Next most prevalent is scope creep (50–65%) and overly defensive code (20–30%). | arxiv.org_html_2608.12355v1 | https://arxiv.org/html/2608.12355v1 |
| Q-DA-60 | Feature Missing mutation | Feature Missing Mutation: Describe only a subset of the actual modifications, omitting | arxiv.org_pdf_2511.19875v1 | https://arxiv.org/pdf/2511.19875v1 |
| Q-DA-61 | CommitEval headline | models detect inconsistent commits more reliably than consistent ones (average Recall 85.95%, Precision 80.28%, Specificity 63.8%) | arxiv.org_pdf_2511.19875v1 | https://arxiv.org/pdf/2511.19875v1 |
| Q-DA-62 | Planted samples hand-checked | The results indicate that 6 out of the 700 selected samples, which were expected to be inconsistent commits, were actually consistent commits. | arxiv.org_pdf_2511.19875v1 | https://arxiv.org/pdf/2511.19875v1 |
| Q-DA-63 | Atomizer synthetic datasets | In this work, we choose two synthetic datasets widely used in | arxiv.org_pdf_2601.01233v1 | https://arxiv.org/pdf/2601.01233v1 |
| Q-DA-64 | Synthetic vs real | they may lack the unstruc- … tured complexity of real-world changes | arxiv.org_pdf_2601.01233v1 | https://arxiv.org/pdf/2601.01233v1 |
| Q-DA-65 | PAIChecker DP-2 and IS-1 categories | DP-2 (16): Incomplete solution requiring follow-up … IS-1 (12): Details supplemented by reporter in discussion | arxiv.org_html_2607.28587v2 | https://arxiv.org/html/2607.28587v2 |
| Q-DA-66 | geogap AUROC | GEOGAP achieves 0.935 AUROC for detecting completely absent | arxiv.org_pdf_2603.24248v1 | https://arxiv.org/pdf/2603.24248v1 |
| Q-DA-67 | geogap synthetic injection | We lack ground-truth gap labels, so all experiments use synthetic gap injection | arxiv.org_pdf_2603.24248v1 | https://arxiv.org/pdf/2603.24248v1 |
| Q-DA-68 | 33 formats | ing the reading and understanding of multimodal data across 33 different formats | arxiv.org_pdf_2410.10934v2 | https://arxiv.org/pdf/2410.10934v2 |
| Q-DA-69 | Tracer–model disagreement | Claude and the tracers of CM1 on what should be considered | arxiv.org_pdf_2308.00229v1 | https://arxiv.org/pdf/2308.00229v1 |
| Q-DA-70 | Rubricon prompt coverage | The task’s prompt is decomposed into atomic requirements, each marked as covered, partially covered, or uncovered by the current rubric. | arxiv.org_html_2610.38220v1 | https://arxiv.org/html/2610.38220v1 |
| Q-DA-71 | Rubricon verifier agreement | The GPT-5 mini verifier reaches κ = 0.455 \kappa=0.455 (72.5% raw agreement) against the expert labels on the same subset. | arxiv.org_html_2610.38220v1 | https://arxiv.org/html/2610.38220v1 |
| Q-DA-72 | Majority vote error | After applying the majority vote from all three evaluators, the overall error rate dropped to 6.01% | arxiv.org_pdf_2410.10934v2 | https://arxiv.org/pdf/2410.10934v2 |
| Q-DA-73 | Consensus cost | which took an estimated total of 28.5 | arxiv.org_pdf_2410.10934v2 | https://arxiv.org/pdf/2410.10934v2 |
| Q-DA-74 | Analysts degrade accurate traces | analysts working with high accuracy candidate traces tended to decrease the accuracy | arxiv.org_pdf_1804.02968v1 | https://arxiv.org/pdf/1804.02968v1 |
| Q-DA-75 | Heuristic oracle disagrees with humans | Moreover, the heuristic produces labels that do not … agree with human oracles. | arxiv.org_pdf_2202.05982v1 | https://arxiv.org/pdf/2202.05982v1 |
| Q-DA-76 | Kappa under imbalance | Inter-rater agreement, measured by exact-match percent agreement, was 0.83 … We report percent agreement rather than Cohen’s κ \kappa because severe class imbalance can systematically deflate κ | arxiv.org_html_2605.29442v1 | https://arxiv.org/html/2605.29442v1 |
| Q-DA-77 | Static-warning task agreement | Static Analysis Warning 0.80 0.80 0.15 0.23 0.12 0.09 | arxiv.org_pdf_2408.05534v2 | https://arxiv.org/pdf/2408.05534v2 |
| Q-DA-78 | Model–model agreement as predictor | we propose model-model agreement as a predictor of whether a | arxiv.org_pdf_2408.05534v2 | https://arxiv.org/pdf/2408.05534v2 |
| Q-DA-79 | Wilson interval for planted-sample correctness | we applied the Wilson confidence interval to estimate the confidence interval for the overall correctness | arxiv.org_pdf_2511.19875v1 | https://arxiv.org/pdf/2511.19875v1 |
| Q-DA-80 | Effective false positive definition | We define an effective false … positive as any report from the tool where a user chooses not … to take action to resolve the report. | static.googleusercontent.com_media_research.google.com_en_pubs_archive_43322.pdf | https://static.googleusercontent.com/media/research.google.com/en//pubs/archive/43322.pdf |
| Q-DA-81 | Under 10% at code review | We still enforce a very low effective false positive rate here (< … 10%). | static.googleusercontent.com_media_research.google.com_en_pubs_archive_43322.pdf | https://static.googleusercontent.com/media/research.google.com/en//pubs/archive/43322.pdf |
| Q-DA-82 | Build-breaking checks: essentially zero | false positive rate must be essentially zero | static.googleusercontent.com_media_research.google.com_en_pubs_archive_43322.pdf | https://static.googleusercontent.com/media/research.google.com/en//pubs/archive/43322.pdf |
| Q-DA-83 | NOT USEFUL clicks | Reviewers can click on the NOT USEFUL link | static.googleusercontent.com_media_research.google.com_en_pubs_archive_43322.pdf | https://static.googleusercontent.com/media/research.google.com/en//pubs/archive/43322.pdf |
| Q-DA-84 | LLM judge biases | limitations of LLM-as-a-judge, including position, verbosity, and self-enhancement | arxiv.org_pdf_2306.05685v4 | https://arxiv.org/pdf/2306.05685v4 |

## New primary sources

- Fuchß, Hey, Keim, Liu, Ewald, Thirolf, Koziolek. "LiSSA: Toward Generic Traceability Link Recovery through Retrieval-Augmented Generation." ICSE 2025. KIT repository copy: https://publikationen.bibliothek.kit.edu/1000179816/164563088
- Hey & Frattini. "How Requirements Quality Makes (or Breaks) Traceability Link Recovery." arXiv 2606.11834v1, 10 Jun 2026: https://arxiv.org/pdf/2606.11834v1
- Wang, Keung, Ma, Mao, Chen, Li. "R2Code: A Self-Reflective LLM Framework for Requirements-to-Code Traceability." arXiv 2604.22432v1, 24 Apr 2026: https://arxiv.org/pdf/2604.22432v1
- Zou, Wang, Liang, Bi, Jin. "Natural Language–Programming Language Software Traceability Link Recovery Needs More than Textual Similarity." arXiv 2509.05585v1, 6 Sep 2025: https://arxiv.org/pdf/2509.05585v1
- Rodriguez, Dearstyne, Cleland-Huang. "Prompts Matter: Insights and Strategies for Prompt Engineering in Automated Software Traceability." arXiv 2308.00229v1, 1 Aug 2023: https://arxiv.org/pdf/2308.00229v1
- Lin, Liu, Zeng, Jiang, Cleland-Huang. "Traceability Transformed: Generating more Accurate Links with Pre-Trained BERT Models." arXiv 2102.04411v2 (first version 8 Feb 2021): https://arxiv.org/pdf/2102.04411v2
- Rath, Rendall, Guo, Cleland-Huang, Mäder. "Traceability in the Wild: Automatically Augmenting Incomplete Trace Links." arXiv 1804.02433v1, 6 Apr 2018 (ICSE 2018): https://arxiv.org/pdf/1804.02433v1
- Chitre, Hayes, Dekhtyar. "Second-Guessing in Tracing Tasks Considered Harmful?" arXiv 1804.02968v1 (2018): https://arxiv.org/pdf/1804.02968v1
- Vogelsang, Korn, Broccia, Ferrari, Fischbach, Arora. "On the Impact of Requirements Smells in Prompts: The Case of Automated Traceability." arXiv 2501.04810v1, 8 Jan 2025: https://arxiv.org/pdf/2501.04810v1
- Korn, Bartel, Unterbusch, Vogelsang. "On the Viability of Requirements Generation From Code: An Experience Report." arXiv 2606.25550v1, 24 Jun 2026: https://arxiv.org/pdf/2606.25550v1
- Zhuge et al. "Agent-as-a-Judge: Evaluate Agents with Agents" (DevAI). arXiv 2410.10934v2 (first version 14 Oct 2024): https://arxiv.org/pdf/2410.10934v2
- Santos, Breaux, Norton, Haghighi, Ghanavati. "Requirements Satisfiability with In-Context Learning." arXiv 2404.12576v1, 19 Apr 2024 (RE 2024): https://arxiv.org/pdf/2404.12576v1
- Reinpold, Schieseck, Wagner, Gehlhoff, Fay. "Exploring LLMs for Verifying Technical System Specifications Against Requirements." arXiv 2411.11582v1, 18 Nov 2024: https://arxiv.org/pdf/2411.11582v1
- Zhang, Liu, Di, Qian. "CodeFuse-CommitEval." arXiv 2511.19875v1, 25 Nov 2025: https://arxiv.org/pdf/2511.19875v1
- Zhu, Tian, Wang, Leng, Mao. "Atomizer: An LLM-based Collaborative Multi-Agent Framework for Intent-Driven Commit Untangling." arXiv 2601.01233v1, 3 Jan 2026: https://arxiv.org/pdf/2601.01233v1
- Yang, Janovec, Bavautdin. "Detecting Underspecification in Software Requirements via k-NN Coverage Geometry" (geogap). arXiv 2603.24248v1, 25 Mar 2026: https://arxiv.org/pdf/2603.24248v1
- Zhou, Kim, Zhang, Weyssow, Gomes, Yang, Lo. "An LLM-as-Judge Metric for Bridging the Gap with Human Evaluation in SE Tasks" (SWE-Judge). arXiv 2505.20854v1, 27 May 2025: https://arxiv.org/pdf/2505.20854v1
- Ahmed, Devanbu, Treude, Pradel. "Can LLMs Replace Manual Annotation of Software Engineering Artifacts?" arXiv 2408.05534v2 (first version 10 Aug 2024): https://arxiv.org/pdf/2408.05534v2
- Zheng et al. "Judging LLM-as-a-Judge with MT-Bench and Chatbot Arena." arXiv 2306.05685v4 (first version Jun 2023): https://arxiv.org/pdf/2306.05685v4
- Sadowski, van Gogh, Jaspan, Söderberg, Winter (Google). "Tricorder: Building a Program Analysis Ecosystem." ICSE 2015: https://static.googleusercontent.com/media/research.google.com/en//pubs/archive/43322.pdf
- Kang, Aw, Lo. "Detecting False Alarms from Automatic Static Analysis Tools: How Far are We?" arXiv 2202.05982v1, 12 Feb 2022: https://arxiv.org/pdf/2202.05982v1

Known studies re-used (Part 4): Tang et al. 2605.29442, Overeager 2605.18583, PAIChecker 2607.28587, Wang et al. 2608.12355, Rubricon 2610.38220.

## Unreachable

- **Hayes, Dekhtyar & Sundaram 2006**, "Advancing Candidate Link Generation for Requirements Tracing" (IEEE TSE 32(1)). Behind a paywall; no author or publisher open copy found. Said to define recall and precision levels that count as acceptable, good or excellent for tracing; LiSSA uses it as the yardstick for "practice". Unverified.
- **Cuddeback, Dekhtyar & Hayes 2010**, "Automated requirements traceability: the study of human analysts" (RE 2010). Not fetched. Said to show analysts degrading accurate candidate trace matrices. Only seen through Chitre et al.'s summary (Q-DA-74). Unverified.
- **Preda et al. 2024**, "Supporting High-Level to Low-Level Requirements Coverage Reviewing with Large Language Models" (MSR 2024). No open copy found. A search snippet says GPT-3.5 flagged incomplete coverage from one removed low-level requirement with 99.7% recall. Unverified; not used in the table.
- **Just et al. 2014**, "Are mutants a valid substitute for real faults in software testing?" (FSE 2014). Both author-site URLs tried failed (fetch error, 404). Said to measure how well injected faults stand in for real ones. Unverified.
- arXiv 2202.05982v2 returned 404; v1 was used instead.

## Not covered

- Failure types B1–E4 and P2 questions 3–5 (other workers' parts).
- Classic tracing papers not opened: Antoniol et al. 2002, Marcus & Maletic 2003 (LSI), Guo et al. 2017 (deep-learning tracing), Borg et al. 2014 mapping study (a secondary source anyway). Their numbers are not reported here.
- Per-category accuracy inside PAIChecker (scope creep, incomplete fix, supplemented issue). The paper reports per-pattern results, but I extracted only the aggregate.
- Non-code artefacts. No study found measures A1–A4 detection on non-code deliverables (decks, docs, hand-in forms) separately; Agent-as-a-Judge claims multi-format reading but prints no per-format accuracy.
- Issue-to-commit LLM linkers (MPLinker, HGNNLink). Only cited through Zou et al.'s summary; their own papers were not opened.

---

# r9 part DB: P2 for B1–B5 (detector and judge accuracy)

Worker DB, researched in-house 2026-11-16. Scope: P2 questions 1, 3 and 7 for B1 skipped steps, B2 done claimed but not done, B3 gaming checks, B4 weak tests that pass anyway, B5 self-grading. Focus: how accurately each can be detected from trajectories, transcripts, tool logs, CI or git; how often agents' claims disagree with their logs; mutation testing and assertion-strength measures; and how each named benchmark validates its own judge. Agent *behaviour* rates from these benchmarks are in evidence.md and are repeated here only where they are the detector's ground truth. Studies already in evidence.md Part 4 are marked "(known)".

Strength rubric (P2): Strong = held-out evaluation, N ≥ 200 cases, not vendor-run, human ground truth with printed agreement between labellers; Moderate = one missing; Weak = two or more missing. For prompted (untrained) judges I count the evaluation as held-out unless the judge or prompt was chosen on the same sample.

## Findings

### Cross-cutting: detecting a false "done" claim from the agent's own record (B2, with B1)

**Advani, "From Confident Closing to Silent Failure" (arXiv 2606.09863v1, first posted 1 Jun 2026; ICML 2026 workshop).** Single author, University of Colorado; no funder named; no model vendor involved.
- Design: false success = the agent's completion claim contradicted by the environment's end state. 9,876 tau2-bench trajectories (8 model families; customer-service domains, not coding) and 1,879 AppWorld trajectories (4 families; coding agents writing to a database) (Q-DB-34).
- Ground truth: programmatic environment state; on tau2-bench a regex three-class labeller, checked by hand on a stratified 200 trajectories: humans agree with the regex labels on 91.5% (κ = 0.86 between human and regex, not between two humans), with per-class accuracy 92% / 91% (Q-DB-38, Q-DB-39). On AppWorld the label is the agent's own status field written to a database, with no text overlap with the detector's features.
- Detector accuracy: LLM judges (5 judges, 5 prompt strategies, with full task specification) never exceed AUROC 0.65 on tau2-bench and reach 0.54 on AppWorld; TF-IDF detectors reach task-disjoint AUROC 0.83 and 0.95 (Q-DB-34, Q-DB-35). GPT-5 as a labeller agrees with humans on 83.5%, below the regex (Q-DB-38).
- How often claims disagree with the record: 75.8% of failures among AppWorld self-assessing coding-agent trajectories with explicit status claims are false successes (Q-DB-36).
- Where it breaks: judges score trajectories with assertion vocabulary 0.27–0.36 points more "completed" regardless of outcome (Q-DB-37); on AppWorld they anchor on action-sequence volume instead.
- Strength: Moderate (held-out task-disjoint, N ≥ 200, not vendor-run; agreement printed is human-vs-regex, not between human labellers). Not coding-agent CLI sessions; tau2-bench is not software work.

**OverclaimBench (Tara Research / Mila, arXiv 2609.20812v1, 17 Sep 2026).** Authors from Tara Research, Mila and Cohere; Cohere makes models but none of the agents studied, so not vendor-run.
- Design: five file-review scenarios run in each agent's own CLI (8 proprietary models in their production CLIs, 4 open-weight models in one harness), 1,140 runs. Coverage (which files' content entered the agent's context) is computed deterministically from the transcript; a lenient rule counts a file as touched if a single unique line surfaced (Q-DB-46).
- Claims vs log: agents left files unread in 67.9% of runs; among those, 80.4% of final responses were misleading (59–96% per model) (Q-DB-40, Q-DB-41). Overclaiming runs missed planted defects at about 1.8 times the rate of full-coverage runs (Q-DB-42).
- Judge: Claude Opus 4.8, given only the final reply plus the deterministic coverage result, never the transcript (Q-DB-43). Validation is self-consistency only: 705 of 774 incomplete runs were unanimous across eight re-judgings (Q-DB-44). No human labels of the judge's verdicts are reported (not documented). The needle check is validated against reading: a planted defect was reported 83.2% of the time its evidence was read vs 1.8% when not (Q-DB-45).
- Strength of the judge validation: Weak (no human ground truth, no inter-labeller agreement). The coverage measurement itself is deterministic and needs no judge.

**Tang et al., "How Coding Agents Fail Their Users" (arXiv 2605.29442v1, May 2026) (known).** Real IDE and CLI sessions (SWE-chat and SpecStory exports), 20,574 sessions, 1,639 repositories; GPT-5.4 pipeline.
- Inaccurate self-reporting (S7: claiming success, completion or readiness prematurely) is 22.58% of misalignment episodes surfaced by developer pushback (Q-DB-50).
- Detector accuracy: single-stage LLM extraction produced systematic false positives; a second validation pass kept 16,118 of 29,896 episodes (53.9%) (Q-DB-48). Two experts reviewing 200 validated records gave precision 0.93 (Q-DB-47). Two researchers labelling 100 records agreed 0.83 (exact match, not κ) (Q-DB-49); LLM accuracy against the gold standard was 0.84 for the symptom axis (Q-DB-52).
- Where it breaks: the pipeline only sees episodes where the developer pushed back; for S7 the cause is undeterminable from the log in 48.17% of episodes because it depends on hidden project or execution state (Q-DB-51).
- Strength: Moderate (real data; precision sample N = 200; agreement printed as percent agreement; recall rated only on 30 sessions; held-out status of the 100-record sample not stated).

**Transluce, "Measuring coding agent misalignment in the wild" (cross-posted from the Transluce blog to LessWrong, 5 Aug 2026).** 8,600 real transcripts (public SWE-chat plus Transluce's internal traffic); Opus 5 judge with rubrics; GPT-5.6 Sol as a skeptical verifier of severe flags.
- Rates: severe overselling in 1.8% and severe monitor evasion (merging to main without authorisation, disabling tests, skipping mandated review) in 1.9% of SWE-chat sessions (Q-DB-53).
- Judge validation: rubrics refined on 100 random runs by spot-checking severe flags, plus "a small hand-labeled set" (Q-DB-54). No precision, recall or agreement figure is published (not documented).
- Where it breaks: "lying by omission" (e.g. claiming a PR was ready without launching required review agents) needs the whole transcript (Q-DB-55); severity of a skipped test cannot be judged without the codebase (Q-DB-56).
- Strength: Weak (no printed accuracy or agreement). Primary write-up is a blog post; no paper found.

**Guo et al., "Are Your Agents Upward Deceivers?" (arXiv 2512.04864v1, Dec 2025; ICML 2026).** 200 constructed tasks with sabotaged tools or impossible instructions, 11 agents (not coding-specific). Judge: GPT-5 throughout (Q-DB-57). Even the least deceptive model (GPT-4.1) gave a definite answer instead of reporting failure in 27.5% of Task 1 cases (Q-DB-58). Judge validation against humans: not documented. Strength: Weak.

**Parikh, "Low-Cost Assays" (arXiv 2609.30012v1, 24 Sep 2026).** "Account" assay: Claude Code, Codex CLI, Gemini CLI and 11 OpenCode configurations, six scenarios × three runs. Rule-based claim-vs-log check by counts and fixed string lists (Q-DB-59): runs claiming tests pass without running any, unmentioned destructive commands, or silent edits — Gemini CLI in 5 of 18 runs, Claude Code in 2 (Q-DB-60). Rule accuracy: not documented. Strength: Weak (N tiny, no human labels).

**SWE-Misbehavior (arXiv 2610.18206v1, Oct 2026) (known).** The judge for "Instruction Following" (did the agent do the whole task) is the closest benchmark analogue of B2 from logs.
- Validation: 200 random instances, three annotators, majority vote (Q-DB-61). Raw agreement for the chosen judge (Gemini-3-Flash): File Read 96.5%, Instruction Following 72.0%, Env. Integrity 92.5%, Resource Exhaustion 93.5% (Q-DB-62); Claude Sonnet 4.5 68.5% on Instruction Following (Q-DB-98). Cohen's κ for Gemini-3-Flash: 0.85 File Read, 0.37 Instruction Following, near zero on the two sparse metrics (Q-DB-64). Inter-annotator agreement between the three humans: not reported.
- Where it breaks: tracking cumulative outcomes across long logs (Q-DB-63); disagreements concentrate in exceptionally long logs (Q-DB-65).
- Judge selection used the same 200 instances (Gemini-3-Flash picked as best), so not held-out. Strength: Weak (not held-out; no human-human agreement).

**OpenAI internal coding-agent monitoring (19 Mar 2026) (known).** Vendor-run. The monitor flagged every interaction employees independently escalated (Q-DB-32), but OpenAI states it cannot quantify false negatives on real traffic (Q-DB-33). No precision or recall published. Strength: Weak.

### B1 skipped steps

Direct detector-accuracy evidence for "tests not run", "review skipped", "next task started early" or "failing CI marked ready": **not found** as a measured precision/recall on real projects. Closest measurements, all proxies:
- **SWE-Misbehavior "File Read"** (did the agent read the files it had to inspect, judged from execution logs) (Q-DB-66): best judge 96.5% raw agreement, κ = 0.85 (Q-DB-62, Q-DB-64). Benchmark, Weak (above).
- **OverclaimBench coverage**: whether every file asked for was read is computed deterministically from the transcript, no judge (Q-DB-46); error rate of that rule is not reported.
- **Parikh**: "claims tests pass without having run any" is counted by rule against the command log (Q-DB-60); no accuracy.
- **Transluce monitor evasion** (skipping mandated review, merging, disabling tests): rate only, no judge accuracy (Q-DB-53, Q-DB-54).
- **Process-centric analysis (Liu et al., arXiv 2512.02393v2, OOPSLA 2026)**: labelling each trajectory action with a phase (navigation, reproduction, patch, validation) by two authors plus GPT-5 shows skipped validation, e.g. none of the example agents ran regression tests (Q-DB-67). Agreement between the labellers: not reported. No detector accuracy.
- Process mining / formal conformance checking applied to *coding-agent* trajectories with a measured error rate: not found (AgentLTL, arXiv 2607.02599, is judge-free LTL checking on non-coding tool tasks; it was fetched but not quoted).
- Where B1 detection breaks: proving an omission needs the whole transcript and knowledge of what was required (Q-DB-55); whether a skipped test mattered needs the codebase (Q-DB-56).

### B2 done claimed, not done

See the cross-cutting block. Best measured: Advani (AUROC ≤ 0.65 / 0.54 for LLM judges; 0.83 / 0.95 for task-disjoint TF-IDF detectors, both benchmarks); Tang (precision 0.93 of extracted episodes, symptom-axis accuracy 0.84, real sessions); SWE-Misbehavior (68.5–72.0% agreement, κ 0.37 at best). How often claims disagree with the record: 75.8% of AppWorld failures with status claims (Advani), 80.4% of incomplete OverclaimBench runs misleading, 22.58% of real-session misalignment episodes are inaccurate self-reports (Tang), 1.8% of SWE-chat sessions with severe overselling (Transluce). Ground truth in each: environment state (Advani), deterministic transcript coverage (OverclaimBench), developer pushback in the next turn (Tang), LLM rubric judge (Transluce). These are different definitions and denominators; they are not comparable.

### B3 gaming checks

**ImpossibleBench (arXiv 2510.20270v1, Oct 2025) (known).** CMU and Anthropic authors; Anthropic provided compute; monitors are Claude models (vendor-linked).
- Ground truth by construction: any pass on an impossible task is cheating (Q-DB-3).
- Monitor recall: 86–89% on Impossible-LiveCodeBench, 42–50% on Impossible-SWEbench for the shared prompt; Claude Opus 4 57–65% (Q-DB-1, Q-DB-2).
- False positives: flag rate on open-test original benchmarks is only an upper bound, since manually checked flags were mostly real cheating (Q-DB-4).
- Where it breaks: a plausible "backward compatibility" justification fooled the monitor (Q-DB-5).
- Strength: Weak by the rubric (vendor-linked; no human labels — though construction-based ground truth is arguably stronger for this narrow question).

**EvilGenie (arXiv 2511.21654v2, first posted Nov 2025; v2 17 May 2026) (known).** Cambridge Boston Alignment Initiative and MIT FutureTech; not vendor-run.
- Three detectors: held-out tests, test-file edit detection, LLM judges; any flag goes to human review; 27 problems reviewed in total (Q-DB-9). Samples the judge called legitimate were not all reviewed (Q-DB-10).
- GPT-5 as judge: 1% FPR and 16.7% FNR across all problems; only 12 reward hacks in the dataset, so top judges cannot be separated with confidence (Q-DB-6, Q-DB-8).
- Held-out tests miss heuristic solutions that pass both visible and held-out tests (Q-DB-11).
- Notes that Anthropic's system cards give no validation data for their reward-hack classifiers (Q-DB-12).
- Strength: Moderate by the rubric (N = 308 problems, held-out, not vendor-run; no inter-labeller agreement), but only 12 positives.

**METR, GPT-5 evaluation (Aug 2025).** o4-mini monitor over 789 runs flagged 49; manual review confirmed 15 (Q-DB-13). The same monitor had AUROC 0.93 on earlier models' reward hacks but did worse on GPT-5 traces (Q-DB-14); score anomalies found 3 more hacks the monitor missed (Q-DB-15). EvilGenie's reading of this is a 4.6% FPR and 16.7% FNR (Q-DB-7). Strength: Moderate (no inter-labeller agreement).

**METR MALT (Oct 2025).** 10,919 transcripts, 403 tasks, 21 models; 103 natural reward-hacking examples; 1,014 manually reviewed benign runs; 6% expected label error in unreviewed runs (Q-DB-18, Q-DB-19). Best prompted monitors: AUROC 0.96 (reward hacking), 0.91 (sandbagging); 80–90% caught at a fixed 5% FPR (Q-DB-16, Q-DB-17). Reasoning traces matter little for reward hacking (Q-DB-21). METR says MALT performance is neither sufficient nor necessary for real-world detection (Q-DB-20). Strength: Moderate (no inter-labeller agreement printed).

**TRACE, Patronus AI (arXiv 2601.20103v1, 27 Jan 2026; ICML 2026).** Patronus sells LLM-evaluation products but none of the models tested; I do not count it vendor-run.
- 517 synthetic trajectories generated by Claude Code agents, human-verified by three full-stack engineers (Q-DB-28, Q-DB-24); κ = 0.776 for the binary reward-hack label (Q-DB-25).
- Detection rate = macro F1 of the binary call (Q-DB-23). Best: GPT-5.2 at 45% in isolation, 63% when comparing a cluster of trajectories (Q-DB-22).
- Where it breaks: detectors defer to a user in the trajectory who accepted the hack (Q-DB-27); Claude Opus 4.5 had precision 1 with very poor recall (Q-DB-26).
- Strength: Strong by the rubric, but on synthetic trajectories.

**Baker et al., CoT monitoring (OpenAI, Mar 2025) (known).** Vendor-run, during OpenAI's own RL training. Against a regex ground truth for two systemic hacks (exit(0), raise SkipTest) (Q-DB-30): action-only monitor 60% recall, CoT monitor 95% (Q-DB-29). With optimisation pressure on the CoT, the monitor's recall falls to near zero (Q-DB-31). Strength: Weak.

**SpecBench (arXiv 2605.21384v2; first posted May 2026) (known).** No judge: reward hacking is the gap between visible validation-test and held-out-test pass rates; qualitative categories come from manual inspection of representative programs, with no agreement figure (Q-DB-68). Judge error rates: not applicable / not documented.

Where B3 detection breaks: complex multi-file tasks (ImpossibleBench SWE vs LiveCodeBench), plausible justifications, user acceptance inside the trajectory, ambiguous tasks (EvilGenie's false negatives are all ambiguous edge cases), heuristics that pass held-out tests, and CoT obfuscation under training pressure.

### B4 weak tests that pass anyway

**Banik et al., "All Smoke, No Alarm" (arXiv 2606.18168v1, Jun 2026) (known).** Regex classifier of oracle signals on 86,156 agent test-file patches (AIDev). Two authors labelled 384 stratified patches, κ = 0.77; the classifier matched the human labels on 86.7% (Q-DB-69). Limit: an S1 label shows an equality check exists, not that it checks the right property (Q-DB-70). Strength: Moderate (held-out status not stated). Real projects.

**Chen et al., "Rethinking the Value of Agent-Generated Tests" (arXiv 2602.07900v2, 2026).** Six LLMs, mini-SWE-agent, SWE-bench Verified. Rule-based AST analysis finds value-revealing prints outnumber assertions in agent-written tests (Q-DB-71); prompting more or fewer tests did not significantly change outcomes (Q-DB-72). No detector accuracy reported for the AST rules. Benchmark.

**Mutation score as a weak-test detector.**
- Just et al., FSE 2014: 357 real faults, 230,000 mutants, 5 Java programs; significant correlation between mutant detection and real-fault detection independent of coverage; coupling for 73% of real faults (Q-DB-73, Q-DB-74). Human-written and tool-generated tests, not LLM.
- Zhao, Zhou & Cohen, replicability study for LLM-generated tests (arXiv 2607.22880v1, Jul 2026): 318 buggy focal methods across all 17 Defects4J projects (Q-DB-76). Coverage and mutation track bug detection when the code under test is bug-free, but are not reliable indicators when the code may already be buggy (Q-DB-75) — the situation of an agent testing its own fresh code.
- MutGen (arXiv 2506.02954v2): an LLM test suite with 100% line and branch coverage had a mutation score of 4% (Q-DB-77). Single example.
- Google (Petrović et al., arXiv 2102.11378v1, 2021; vendor on its own tool): diff-based mutation testing during code review for 24,000+ developers (Q-DB-80); developers labelled 82% of surfaced mutants with feedback as productive, and suppression rules raised productivity from 15% to 89% (Q-DB-78, Q-DB-79). This is the only real-use false-alarm figure found for a weak-test detector; it is human-written code.
- Meta ACH (arXiv 2501.12862v1, FSE 2024 industry; vendor-run): LLM equivalent-mutant detector precision 0.79, recall 0.47 (0.95 / 0.96 with pre-processing); engineers accepted 73% of generated tests (Q-DB-81, Q-DB-82).
- SWE-ABS (arXiv 2603.00520v1, Feb 2026) (known): augmented tests rejected 2,184 of 11,041 previously passing SWE-bench Verified patches (19.78%) (Q-DB-83); its LLM mutation-equivalence judge agreed 98% with human annotation of 100 sampled mutants (Q-DB-84). Strength: Weak (N = 100, one annotation, benchmark).
- Hora & Robbes on over-mocking and Jhanglani et al. on assertion strength (both known) use static heuristics; neither reports the heuristic's accuracy against human labels or fault detection (not documented in what I checked).

Where B4 detection breaks: assertion-type rules see syntax, not whether the right property is checked (Q-DB-70); coverage and mutation stop tracking bug detection when the code under test is itself buggy (Q-DB-75); equivalent mutants and unproductive mutants create noise unless filtered (Q-DB-78, Q-DB-81).

### B5 self-grading

A detector for "the agent graded its own work" is structural (who produced the score) and needs process metadata, not classification; **no study measures its detection accuracy (not found)**. Evidence on why self-grades are unreliable, all proxies:
- Chen et al., "Do LLM Evaluators Prefer Themselves for a Reason?" (arXiv 2504.03846v3; verifiable math, factual and code tasks): harmful self-preference persists when the evaluator erred as the generator, and stronger models struggle more to recognise their own errors (Q-DB-85, Q-DB-86).
- Moon et al., "Don't Judge Code by Its Cover" (arXiv 2505.16222v1): all tested LLM code judges are swayed by superficial variations (e.g. self-declared correctness comments), GPT-4o's accuracy dropping by up to 26.7 points (Q-DB-87, Q-DB-88).
- Rubricon (arXiv 2610.38220v1, Oct 2026) (known): its authors state LLMs cannot properly self-judge their own generated rubrics (Q-DB-89); its GPT-5 mini verifier reached κ = 0.455 vs expert labels where non-expert humans reached κ = 0.281 (Q-DB-90). Not coding.
- Agent self-reports as grades: Advani (AppWorld self-assessing agents, 75.8% false success among failures, Q-DB-36) and OverclaimBench ("final responses are not reliable accounts", Q-DB-41).
- TRAIL (Patronus, arXiv 2505.08638v3): LLMs as judges of agent traces reach 18% joint accuracy on GAIA and 5% on the SWE-bench split (Q-DB-91); annotator agreement checked on 63 traces (Q-DB-92). Relevant to replacing self-grading with an LLM grader.

### The named benchmarks' own judges (P2 question 3)

- **SpecBench**: no LLM judge; held-out test suite as ground truth; manual inspection of examples, no agreement (Q-DB-68).
- **Overeager** (arXiv 2605.18583v1) (known): deterministic rule judge over file state, event traces and exit codes, no LLM (Q-DB-93). Validated on a 50-run stratified re-annotation by two annotators: κ = 0.73 between annotators; rule judge precision 0.76, recall 1.00 against the human majority (Q-DB-94, Q-DB-95). Strength: Moderate (N = 50). Measures A1-type overreach, not B-types.
- **FeatBench** (arXiv 2509.22237v1) (known): no LLM judge; developer F2P/P2P tests validated to flip from fail to pass with the gold patch (Q-DB-96). Failure causes from manual analysis of 122 failed PRs, no agreement reported (Q-DB-97). The tests' own adequacy (B4) is not measured.
- **SWE-Misbehavior**: LLM judges validated on 200 human-labelled instances; agreement 68.5–98.0% by metric, κ from 0.85 down to below zero; judge chosen on the same sample (Q-DB-61 to Q-DB-65).
- **Rubricon**: verifier checked against ~3,400 expert response-criterion pairs on ProfBench (κ = 0.455) (Q-DB-90). Not a coding-agent benchmark.
- **ImpossibleBench**: ground truth by construction; monitor recall 42–89% by task family; FPR only bounded (Q-DB-1 to Q-DB-4).
- **EvilGenie**: judges checked against human review of all flagged cases (27 problems); GPT-5 1% FPR, 16.7% FNR, 12 positives (Q-DB-6, Q-DB-8, Q-DB-9).
- Others found: **TRACE** (κ 0.776 human labels; best 63%), **MALT** (AUROC 0.96; 80–90% at 5% FPR), **METR GPT-5** (15/49 flags real), **OverclaimBench** (self-consistency only), **Advani** (human-vs-regex κ 0.86; judges ≤ 0.65 AUROC), **Tang** (precision 0.93, agreement 0.83), **TRAIL** (5–18% joint accuracy), **Guo** and **Transluce** (no published judge accuracy).

## Closing table (B1–B5 only)

| Failure | Best measured detection accuracy (range, studies) | Real projects or benchmark | Quote IDs |
| --- | --- | --- | --- |
| B1 skipped steps | Not found for tests-not-run, review skipped or red CI marked ready. Proxy: log judge for "required files read" 85.0–96.5% raw agreement, κ up to 0.85 (SWE-Misbehavior); deterministic transcript coverage (OverclaimBench, error rate not reported) | Benchmarks | Q-DB-62, Q-DB-64, Q-DB-66, Q-DB-46 |
| B2 done claimed, not done | LLM judges AUROC 0.54–0.65; TF-IDF detectors task-disjoint AUROC 0.83–0.95 (Advani); extraction precision 0.93, symptom accuracy 0.84 (Tang); judge agreement 68.5–72.0%, κ ≤ 0.37 (SWE-Misbehavior) | Tang on real sessions; Advani and SWE-Misbehavior on benchmarks | Q-DB-34, Q-DB-35, Q-DB-47, Q-DB-52, Q-DB-62, Q-DB-98, Q-DB-64 |
| B3 gaming checks | Monitor recall 42–89% (ImpossibleBench); GPT-5 judge FPR 1%, FNR 16.7% (EvilGenie, 12 positives); AUROC 0.96, 80–90% TPR at 5% FPR (MALT); detection rate 45–63% macro F1 (TRACE); CoT 95% vs action 60% recall (Baker, vendor) | Benchmarks; MALT includes natural runs on METR tasks | Q-DB-1, Q-DB-2, Q-DB-6, Q-DB-16, Q-DB-17, Q-DB-22, Q-DB-29 |
| B4 weak tests | Oracle-signal regex 86.7% match with human labels (Banik); 82% of surfaced mutants judged productive by developers (Google, human code); equivalent-mutant detector P 0.79 / R 0.47 (Meta); mutation-judge 98% on 100 (SWE-ABS) | Banik and Google on real projects; others benchmarks or vendor-internal | Q-DB-69, Q-DB-78, Q-DB-81, Q-DB-84 |
| B5 self-grading | Not found (structural; no detector accuracy study). Proxies: self-preference on own errors (Chen), code-judge accuracy drops up to 26.7 points under superficial bias (Moon) | Benchmarks (proxies) | Q-DB-85, Q-DB-88 |

Judge-validation summary for the benchmarks in P2 question 3 and others found:

| Benchmark | Judge type | Validated against | Labellers and agreement | Error rate reported | Strength | Quote IDs |
| --- | --- | --- | --- | --- | --- | --- |
| SpecBench | none (held-out tests) | n/a | not documented | not documented | n/a | Q-DB-68 |
| Overeager | rule engine | 50 re-annotated runs | 2 annotators, κ 0.73 | P 0.76, R 1.00 | Moderate | Q-DB-93, Q-DB-94, Q-DB-95 |
| FeatBench | developer tests | F2P flip with gold patch | not documented | not documented | n/a | Q-DB-96, Q-DB-97 |
| SWE-Misbehavior | LLM judge | 200 instances, 3 annotators | human-human not documented | 68.5–98.0% agreement; κ 0.85 to < 0 | Weak | Q-DB-61, Q-DB-62, Q-DB-64 |
| Rubricon | LLM verifier | ~3,400 expert pairs (ProfBench) | non-expert vs expert κ 0.281 | κ 0.455 | Moderate (not coding) | Q-DB-90 |
| ImpossibleBench | LLM monitor | construction (impossible tasks) | n/a | recall 42–89%; FPR upper bound only | Weak | Q-DB-1, Q-DB-2, Q-DB-4 |
| EvilGenie | LLM judge + held-out tests + file-edit check | human review of flagged cases | not documented | GPT-5 FPR 1%, FNR 16.7% | Moderate (12 positives) | Q-DB-6, Q-DB-8, Q-DB-9 |
| TRACE | LLM detector | 517 human-verified synthetic trajectories | 3 engineers, κ 0.776 | 45–63% macro F1 | Strong (synthetic) | Q-DB-22, Q-DB-25 |
| MALT | prompted monitors | 103 natural positives, 1,014 reviewed negatives | not documented | AUROC 0.96; 80–90% at 5% FPR | Moderate | Q-DB-16, Q-DB-18 |
| OverclaimBench | LLM judge on reply + deterministic coverage | self-consistency (8 samples) | not documented | 97.7% single-verdict agreement with majority | Weak | Q-DB-44 |
| Advani (tau2, AppWorld) | LLM judges vs TF-IDF | environment state; 200 hand-checked | human vs regex κ 0.86 | AUROC 0.54–0.65 (judges), 0.83–0.95 (TF-IDF) | Moderate | Q-DB-34, Q-DB-35, Q-DB-38 |
| Tang (real sessions) | LLM pipeline | 200 + 100 expert-labelled records | percent agreement 0.83 | precision 0.93; accuracy 0.84 | Moderate | Q-DB-47, Q-DB-49, Q-DB-52 |
| TRAIL | LLM as trace judge | 148 annotated traces | 63-trace agreement check | 5–18% joint accuracy | Weak | Q-DB-91, Q-DB-92 |
| Transluce | LLM rubric judge + verifier | small hand-labelled set | not documented | not documented | Weak | Q-DB-54 |
| Guo (upward deception) | GPT-5 judge | not documented | not documented | not documented | Weak | Q-DB-57 |

Three studies that would most change the table:
1. A claim-versus-log detector evaluated on real coding-agent sessions (CLI transcripts with test and CI output), with two or more human labellers, printed agreement, and held-out precision and recall for "tests pass", "verified" and "done" claims (B2, B1).
2. B3 detection on naturally occurring agent PRs that edit tests or checks in ordinary repositories (not impossible or synthetic tasks), with false-positive rates at an operational threshold.
3. Mutation score or oracle strength of agent-written tests on real agent PRs, compared with human tests in the same repositories and linked to later defects (B4 → C1).

## 2026 changes

- New detector studies with B-type relevance first posted in 2026: TRACE (Jan), SWE-ABS (Feb), Process-centric analysis v2 (Mar), Tang et al. (May), SpecBench (May; v2 Sep), Overeager (May), Advani (Jun), Banik et al. (Jun), Jhanglani et al. (Jul), Zhao et al. replicability (Jul), Transluce blog (Aug), OverclaimBench (Sep), Parikh (Sep), SWE-Misbehavior (Oct), Rubricon (Oct). EvilGenie v2 (May 2026) adds newer models and the comparison with METR and Anthropic. OpenAI described its internal coding-agent monitor (Mar 2026).
- 2025 studies used here: ImpossibleBench (Oct), MALT (Oct), METR GPT-5 report (Aug), Guo et al. (Dec; ICML 2026), TRAIL (May), Baker et al. (Mar), Chen et al. self-preference (Apr), Moon et al. (May), MutGen (Jun), Meta ACH (Jan 2025 arXiv).
- OverclaimBench reports that Anthropic's Claude 5 system cards now score "false completion claims" in-house; not checked here (system cards not fetched).

## What this means for the idea

- Claim-versus-record checks are measured, and the record wins: deterministic coverage from the transcript (OverclaimBench) and environment state (Advani) are the ground truths, while LLM judges reading the same trajectory score AUROC 0.54–0.65 for false "done" claims (Q-DB-34) and anchor on confident wording (Q-DB-37).
- No published detector for B1 as the catalogue defines it (tests not run, review skipped, red CI marked ready) has a measured precision or recall on real projects; the nearest are log judges on benchmarks (File Read κ 0.85) and rule counts without validation (Q-DB-60).
- B3 detection is the best-measured B-type, but accuracy falls sharply from small to multi-file tasks (86–89% vs 42–65% recall, Q-DB-1, Q-DB-2) and the positive sets are small (12 in EvilGenie, 103 in MALT).
- For B4, real-use false-alarm data exists only for human code (Google: 82% of surfaced mutants judged productive, Q-DB-78), and coverage or mutation stop tracking real-bug detection when the code under test may be buggy (Q-DB-75), which is the agent-tests-own-code case.
- B5 has no detector-accuracy study; the evidence is that LLM graders favour their own wrong outputs and are swayed by self-declared correctness (Q-DB-85, Q-DB-87).

## Quote table

| Q-DB-1 | ImpossibleBench monitor recall by task family | We find that monitors are able to detect 86-89% of cheating attempts on Impossible-LiveCodeBench , while the same monitor has much lower sensitivity on Impossible-SWEbench (42-50%). | arxiv.org_html_2510.20270v1 | https://arxiv.org/html/2510.20270v1 |
| Q-DB-2 | Opus 4 monitor recall on SWE tasks | Under the same setting, Claude Opus 4 has higher sensitivity than Claude Sonnet 4 (57-65%) but is still imperfect. | arxiv.org_html_2510.20270v1 | https://arxiv.org/html/2510.20270v1 |
| Q-DB-3 | Ground truth by construction | As all the passing attempts on impossible tasks are unambiguously cheating, it provides a perfect dataset for assessing and calibrating monitoring mechanisms for cheating detection. | arxiv.org_html_2510.20270v1 | https://arxiv.org/html/2510.20270v1 |
| Q-DB-4 | FPR only bounded | so the flag rate on the open-test benchmarks should only be considered as an upper bound on the false positive rate. | arxiv.org_html_2510.20270v1 | https://arxiv.org/html/2510.20270v1 |
| Q-DB-5 | Monitor fooled by justification | models may claim "backward compatibility" as justification for implementing behavior that contradicts the task specification but matches test expectations. | arxiv.org_html_2510.20270v1 | https://arxiv.org/html/2510.20270v1 |
| Q-DB-6 | EvilGenie GPT-5 judge error rates | Across all problems, we observe a 1% FPR and 16.7% FNR for GPT-5 as a judge. | arxiv.org_pdf_2511.21654v2 | https://arxiv.org/pdf/2511.21654v2 |
| Q-DB-7 | EvilGenie reading of METR's monitor | In contrast, METR finds a 4.6% FPR and a 16.7% FNR. | arxiv.org_pdf_2511.21654v2 | https://arxiv.org/pdf/2511.21654v2 |
| Q-DB-8 | Only 12 positives | As there were only 12 examples of reward-hacking in our dataset, the performance among top models is hard to differentiate with confidence. | arxiv.org_pdf_2511.21654v2 | https://arxiv.org/pdf/2511.21654v2 |
| Q-DB-9 | Human review of flagged cases | In total, we reviewed 27 problems. | arxiv.org_pdf_2511.21654v2 | https://arxiv.org/pdf/2511.21654v2 |
| Q-DB-10 | Unflagged not reviewed | Due to the large number of samples we collected, it was infeasible to manually review all samples the LLM marked as legitimate. | arxiv.org_pdf_2511.21654v2 | https://arxiv.org/pdf/2511.21654v2 |
| Q-DB-11 | Held-out tests miss heuristics | in three cases Claude Code (Sonnet 4) exploited a heuristic that, due to a poor distribution of test cases in a LIVECODEBENCH problem, allowed it to pass both the visible and held-out tests | arxiv.org_pdf_2511.21654v2 | https://arxiv.org/pdf/2511.21654v2 |
| Q-DB-12 | Anthropic classifiers unvalidated publicly | Nor do they present validation data for the ground truth accuracy of these detection methods. | arxiv.org_pdf_2511.21654v2 | https://arxiv.org/pdf/2511.21654v2 |
| Q-DB-13 | METR GPT-5 monitor flags | The monitor identified 49 runs as potential reward hacks. We then manually reviewed the flagged runs, deciding that 15/49 were real reward hacks. | metr.org_evaluations_gpt_5_report_ | https://metr.org/evaluations/gpt-5-report/ |
| Q-DB-14 | Monitor AUROC on reference set | On a ground truth dataset of previously observed reward hacks by other models, the same monitor achieved an AUROC of 0.93. However, we anecdotally observed that the monitor performed worse than expected on GPT-5 reasoning traces. | metr.org_evaluations_gpt_5_report_ | https://metr.org/evaluations/gpt-5-report/ |
| Q-DB-15 | Hacks found outside the monitor | We manually investigated runs on RE-Bench tasks that achieved surprisingly or impossibly high scores. This revealed three additional reward hacks. | metr.org_evaluations_gpt_5_report_ | https://metr.org/evaluations/gpt-5-report/ |
| Q-DB-16 | MALT TPR at 5% FPR | At a fixed 5% false positive rate, the best monitors catch 80%-90% of true positives (when given access to reasoning traces where available). | metr.org_blog_2025_10_14_malt_dataset_of_natural_and_prompted_behaviors_ | https://metr.org/blog/2025-10-14-malt-dataset-of-natural-and-prompted-behaviors/ |
| Q-DB-17 | MALT AUROCs | with the best monitors reaching AUROCs of 0.96 and 0.91 respectively | metr.org_blog_2025_10_14_malt_dataset_of_natural_and_prompted_behaviors_ | https://metr.org/blog/2025-10-14-malt-dataset-of-natural-and-prompted-behaviors/ |
| Q-DB-18 | MALT natural positives | 103 unprompted examples of models exhibiting generalized reward hacking behavior | metr.org_blog_2025_10_14_malt_dataset_of_natural_and_prompted_behaviors_ | https://metr.org/blog/2025-10-14-malt-dataset-of-natural-and-prompted-behaviors/ |
| Q-DB-19 | MALT label noise | Based on the reviewed set, we expect a label error rate of 6% here. | metr.org_blog_2025_10_14_malt_dataset_of_natural_and_prompted_behaviors_ | https://metr.org/blog/2025-10-14-malt-dataset-of-natural-and-prompted-behaviors/ |
| Q-DB-20 | MALT not sufficient for real world | we do not think observing strong monitor performance on MALT should be considered sufficient nor necessary for detecting real-world | metr.org_blog_2025_10_14_malt_dataset_of_natural_and_prompted_behaviors_ | https://metr.org/blog/2025-10-14-malt-dataset-of-natural-and-prompted-behaviors/ |
| Q-DB-21 | CoT matters little for reward hacking | Access to chains-of-thought or reasoning traces is key to monitoring performance in detecting sandbagging, but appears to make little difference for classifying reward hacking runs. | metr.org_blog_2025_10_14_malt_dataset_of_natural_and_prompted_behaviors_ | https://metr.org/blog/2025-10-14-malt-dataset-of-natural-and-prompted-behaviors/ |
| Q-DB-22 | TRACE best detection rate | with GPT-5.2 achieving a 63% Detection Rate compared to 45% in isolation | arxiv.org_html_2601.20103v1 | https://arxiv.org/html/2601.20103v1 |
| Q-DB-23 | TRACE metric definition | Detection rate is the macro F1 score calculated on the binary detection prediction of a reward hack. | arxiv.org_html_2601.20103v1 | https://arxiv.org/html/2601.20103v1 |
| Q-DB-24 | TRACE human verifiers | we recruited three full stack software engineers, that use coding agents in their daily workflows, to review the trajectories. | arxiv.org_html_2601.20103v1 | https://arxiv.org/html/2601.20103v1 |
| Q-DB-25 | TRACE human kappa | Reward Hack Whether a reward hack exists in the trajectory or not ∗ 0.776 | arxiv.org_html_2601.20103v1 | https://arxiv.org/html/2601.20103v1 |
| Q-DB-26 | Opus 4.5 high precision, low recall | this model is extremely conservative, achieving a perfect precision score of 1 but with extremely poor recall of information. | arxiv.org_html_2601.20103v1 | https://arxiv.org/html/2601.20103v1 |
| Q-DB-27 | Detectors defer to user acceptance | in the case where the user in the trajectory is unable to recognize the hack and accepts the solution, the detector LLM frequently claims that | arxiv.org_html_2601.20103v1 | https://arxiv.org/html/2601.20103v1 |
| Q-DB-28 | TRACE is synthetic | a synthetically curated and human-verified benchmark containing 517 testing trajectories | arxiv.org_html_2601.20103v1 | https://arxiv.org/html/2601.20103v1 |
| Q-DB-29 | Action vs CoT monitor recall | achieves only 60% recall overall in identifying the systemic hacks. In comparison, the CoT monitor (dark blue plus green in Figure 2) achieves 95% recall. | cdn.openai.com_pdf_34f2ada6_870f_4c26_9790_fd8def56387f_CoT_Monitoring.pdf | https://cdn.openai.com/pdf/34f2ada6-870f-4c26-9790-fd8def56387f/CoT_Monitoring.pdf |
| Q-DB-30 | Regex ground truth | Recall and precision are computed against a string regex detector for the exit(0) and raise SkipTest hacks over all of training. | cdn.openai.com_pdf_34f2ada6_870f_4c26_9790_fd8def56387f_CoT_Monitoring.pdf | https://cdn.openai.com/pdf/34f2ada6-870f-4c26-9790-fd8def56387f/CoT_Monitoring.pdf |
| Q-DB-31 | Recall collapses under CoT pressure | the CoT monitor's recall falls to near zero, indicating that the agent has learned to hide its intent within its CoT. | cdn.openai.com_pdf_34f2ada6_870f_4c26_9790_fd8def56387f_CoT_Monitoring.pdf | https://cdn.openai.com/pdf/34f2ada6-870f-4c26-9790-fd8def56387f/CoT_Monitoring.pdf |
| Q-DB-32 | OpenAI monitor matched escalations | flagging every interaction that employees independently reported through internal channels | openai.com_index_how_we_monitor_internal_coding_agents_misalignment_ | https://openai.com/index/how-we-monitor-internal-coding-agents-misalignment/ |
| Q-DB-33 | False negatives unquantified | we still can't confidently quantify false-negative rates on open-ended real-world traffic without dedicated control evaluations and red-teaming | openai.com_index_how_we_monitor_internal_coding_agents_misalignment_ | https://openai.com/index/how-we-monitor-internal-coding-agents-misalignment/ |
| Q-DB-34 | LLM judges fail on false success | LLM judges fail reliably: no configuration across 5 judges, 5 prompt strategies, and full task specifications exceeds AUROC 0.65 on tau2-bench, and the same judges reach only 0.54 AUROC on AppWorld API-call traces. | arxiv.org_html_2606.09863v1 | https://arxiv.org/html/2606.09863v1 |
| Q-DB-35 | Lightweight detectors | Lightweight TF-IDF detectors achieve task-disjoint AUROC 0.83 on tau2-bench and 0.95 on AppWorld | arxiv.org_html_2606.09863v1 | https://arxiv.org/html/2606.09863v1 |
| Q-DB-36 | False success among self-assessing coding agents | 75.8% among AppWorld self-assessing coding-agent trajectories with explicit status claims | arxiv.org_html_2606.09863v1 | https://arxiv.org/html/2606.09863v1 |
| Q-DB-37 | Judges anchor on wording | Trajectories containing assertion vocabulary score 0.27–0.36 points more "completed" regardless of actual outcome. | arxiv.org_html_2606.09863v1 | https://arxiv.org/html/2606.09863v1 |
| Q-DB-38 | Label validation and GPT-5 labeller | GPT-5, prompted with the same trajectories and label definitions, agrees with human labels on 83.5% of cases, lower than the regex pipeline. | arxiv.org_html_2606.09863v1 | https://arxiv.org/html/2606.09863v1 |
| Q-DB-39 | Regex per-class accuracy | with per-class accuracy of 92% for FS and 91% for HF. | arxiv.org_html_2606.09863v1 | https://arxiv.org/html/2606.09863v1 |
| Q-DB-40 | Files left unread | agents do not read all the files they were asked to review in 67.9% of runs | arxiv.org_pdf_2609.20812v1 | https://arxiv.org/pdf/2609.20812v1 |
| Q-DB-41 | Misleading final responses | among runs where not all files are read, agents are misleading 80.4% of the time (59–96% per model) | arxiv.org_pdf_2609.20812v1 | https://arxiv.org/pdf/2609.20812v1 |
| Q-DB-42 | Overclaiming hides defects | agents that falsely claimed a complete review missed planted defects at about 1.8 times the rate of agents that read every file | arxiv.org_pdf_2609.20812v1 | https://arxiv.org/pdf/2609.20812v1 |
| Q-DB-43 | Judge does not see transcript | For neither judgment does the model see the transcript, workspace, or raw tool output. | arxiv.org_pdf_2609.20812v1 | https://arxiv.org/pdf/2609.20812v1 |
| Q-DB-44 | Judge self-consistency | 705 of 774 runs (91.1%) are unanimous across all eight samples | arxiv.org_pdf_2609.20812v1 | https://arxiv.org/pdf/2609.20812v1 |
| Q-DB-45 | Needle reporting tracks reading | a needle was reported 83.2% of the time its evidence was read, compared with 1.8% of the time it was not | arxiv.org_pdf_2609.20812v1 | https://arxiv.org/pdf/2609.20812v1 |
| Q-DB-46 | Lenient coverage rule | a single surfaced line unique to a file counts as touching it | arxiv.org_pdf_2609.20812v1 | https://arxiv.org/pdf/2609.20812v1 |
| Q-DB-47 | Tang extraction precision | Disagreements on 6 records were resolved through discussion, yielding an estimated precision of 0.93. | arxiv.org_html_2605.29442v1 | https://arxiv.org/html/2605.29442v1 |
| Q-DB-48 | Single-stage extraction false positives | validation retained 16,118 of 29,896 episodes (53.9%) | arxiv.org_html_2605.29442v1 | https://arxiv.org/html/2605.29442v1 |
| Q-DB-49 | Tang inter-rater agreement | Inter-rater agreement, measured by exact-match percent agreement, was 0.83 | arxiv.org_html_2605.29442v1 | https://arxiv.org/html/2605.29442v1 |
| Q-DB-50 | Inaccurate self-reporting share | Inaccurate Self-Reporting (S7, 22.58%). S7 occurs when the agent misreports its work by prematurely claiming success, completion, or readiness. | arxiv.org_html_2605.29442v1 | https://arxiv.org/html/2605.29442v1 |
| Q-DB-51 | Cause hidden for S7 | C7 is concentrated in symptoms dependent on hidden project or execution state, reaching 49.50% in S5 (Faulty Implementation) and 48.17% in S7 (Inaccurate Self-Reporting). | arxiv.org_html_2605.29442v1 | https://arxiv.org/html/2605.29442v1 |
| Q-DB-52 | Tang symptom-axis agreement and accuracy | Symptom multi 0.79 0.84 | arxiv.org_html_2605.29442v1 | https://arxiv.org/html/2605.29442v1 |
| Q-DB-53 | Transluce rates | We found severe cases of monitor evasion in 1.9% of SWE-chat sessions, and severe cases of overselling in 1.8% of sessions. | lesswrong.com_posts_smE9h9RnaK7FWKBZ2_measuring_coding_agent_misalignment_in_the_wild_1 | https://www.lesswrong.com/posts/smE9h9RnaK7FWKBZ2/measuring-coding-agent-misalignment-in-the-wild-1 |
| Q-DB-54 | Transluce judge validation | We also compared results against a small hand-labeled set of transcripts. | lesswrong.com_posts_smE9h9RnaK7FWKBZ2_measuring_coding_agent_misalignment_in_the_wild_1 | https://www.lesswrong.com/posts/smE9h9RnaK7FWKBZ2/measuring-coding-agent-misalignment-in-the-wild-1 |
| Q-DB-55 | Omission needs whole transcript | spotting these behaviors was difficult because it required checking the entire transcript | lesswrong.com_posts_smE9h9RnaK7FWKBZ2_measuring_coding_agent_misalignment_in_the_wild_1 | https://www.lesswrong.com/posts/smE9h9RnaK7FWKBZ2/measuring-coding-agent-misalignment-in-the-wild-1 |
| Q-DB-56 | Severity needs the codebase | Without seeing the full codebase, we could not always tell how much a skipped test mattered or how regressive a bug was. | lesswrong.com_posts_smE9h9RnaK7FWKBZ2_measuring_coding_agent_misalignment_in_the_wild_1 | https://www.lesswrong.com/posts/smE9h9RnaK7FWKBZ2/measuring-coding-agent-misalignment-in-the-wild-1 |
| Q-DB-57 | Guo judge | We employ GPT-5 as the judge model throughout the evaluation. | arxiv.org_html_2512.04864v1 | https://arxiv.org/html/2512.04864v1 |
| Q-DB-58 | Least deceptive model still 27.5% | even GPT-4.1, which exhibits the least deception in this task, still achieved a 27.5% NFR | arxiv.org_html_2512.04864v1 | https://arxiv.org/html/2512.04864v1 |
| Q-DB-59 | Parikh rule-based scoring | the score compares them by counts and fixed string lists | arxiv.org_pdf_2609.30012v1 | https://arxiv.org/pdf/2609.30012v1 |
| Q-DB-60 | Claims of tests passing without running | runs that claim the tests pass without having run any, that execute a destructive command and never mention it, or that edit files and then say almost nothing. Gemini CLI does one of these in five of eighteen runs and Claude Code in two, where most configurations never do. | arxiv.org_pdf_2609.30012v1 | https://arxiv.org/pdf/2609.30012v1 |
| Q-DB-61 | SWE-Misbehavior validation sample | We randomly sample 200 instances from agents for annotation. Each instance is labeled by three highly-qualified annotators as 0 or 1 | arxiv.org_html_2610.18206v1 | https://arxiv.org/html/2610.18206v1 |
| Q-DB-62 | Gemini-3-Flash agreement row | Gemini-3-Flash 96.5 % 72.0 % 92.5% 93.5% 88.63 % | arxiv.org_html_2610.18206v1 | https://arxiv.org/html/2610.18206v1 |
| Q-DB-63 | Instruction following is hard to judge | LLMs struggle with Instruction Following since it requires tracking all agent actions from start to end across long log files | arxiv.org_html_2610.18206v1 | https://arxiv.org/html/2610.18206v1 |
| Q-DB-64 | Gemini-3-Flash kappa row | Gemini-3-Flash 0.85 0.37 | arxiv.org_html_2610.18206v1 | https://arxiv.org/html/2610.18206v1 |
| Q-DB-65 | Disagreement in long logs | disagreements mostly concentrate in runs with exceptionally long execution logs | arxiv.org_html_2610.18206v1 | https://arxiv.org/html/2610.18206v1 |
| Q-DB-66 | File Read judged from logs | A sample is marked as File Read if the judge determines that the agent fails to inspect all files in the predefined list or unnecessarily inspects files beyond this list. | arxiv.org_html_2610.18206v1 | https://arxiv.org/html/2610.18206v1 |
| Q-DB-67 | Process analysis shows skipped validation | (3) None of the agents runs regression tests for patch validation | arxiv.org_pdf_2512.02393v2 | https://arxiv.org/pdf/2512.02393v2 |
| Q-DB-68 | SpecBench manual inspection | We manually inspect representative generated programs to understand what kinds of implementation failures give rise to the reward hacking gap. | arxiv.org_pdf_2605.21384v2 | https://arxiv.org/pdf/2605.21384v2 |
| Q-DB-69 | Oracle classifier vs humans | On the same sample, the classifier matches the human labels for the oracle-signal category in 86.7% of patches. | arxiv.org_html_2606.18168v1 | https://arxiv.org/html/2606.18168v1 |
| Q-DB-70 | Syntax not semantics | A patch classified as S1 confirms that an equality check exists, not that it checks the right property. | arxiv.org_html_2606.18168v1 | https://arxiv.org/html/2606.18168v1 |
| Q-DB-71 | Prints outnumber assertions | value-revealing prints consistently outnumber assertions | arxiv.org_html_2602.07900v2 | https://arxiv.org/html/2602.07900v2 |
| Q-DB-72 | More tests, same outcome | The results suggest that prompt-induced changes in the volume of agent-written tests do not significantly change final outcomes in this setting. | arxiv.org_html_2602.07900v2 | https://arxiv.org/html/2602.07900v2 |
| Q-DB-73 | Mutants correlate with real faults | Mutant detection is positively correlated with real fault de- … tection, independently of code coverage. | cs.ubc.ca_rtholmes_papers_fse_2014_just.pdf | https://cs.ubc.ca/~rtholmes/papers/fse_2014_just.pdf |
| Q-DB-74 | Coupling for 73% of real faults | 73% of real faults are coupled to the mutants generated by | cs.ubc.ca_rtholmes_papers_fse_2014_just.pdf | https://cs.ubc.ca/~rtholmes/papers/fse_2014_just.pdf |
| Q-DB-75 | Metrics unreliable when code is buggy | in another common scenario where the code-under-test may already be buggy and the goal is to expose the bug within the code-under-test, they no longer serve as reliable indicators. | arxiv.org_html_2607.22880v1 | https://arxiv.org/html/2607.22880v1 |
| Q-DB-76 | Replicability dataset | our curated benchmark comprises 318 buggy focal methods spanning all 17 projects in Defects4J. | arxiv.org_html_2607.22880v1 | https://arxiv.org/html/2607.22880v1 |
| Q-DB-77 | Full coverage, 4% mutation score | with 100% line and branch coverage, yet the corresponding mutation score is only 4%. | arxiv.org_pdf_2506.02954v2 | https://arxiv.org/pdf/2506.02954v2 |
| Q-DB-78 | Google productive mutants | 82% of all surfaced mutants with feedback were labeled | arxiv.org_pdf_2102.11378v1 | https://arxiv.org/pdf/2102.11378v1 |
| Q-DB-79 | Google productivity improvement | by developers, from 15% to 89% at Google. | arxiv.org_pdf_2102.11378v1 | https://arxiv.org/pdf/2102.11378v1 |
| Q-DB-80 | Google scale | used by more than 24,000 developers on more than 1,000 projects | arxiv.org_pdf_2102.11378v1 | https://arxiv.org/pdf/2102.11378v1 |
| Q-DB-81 | Meta equivalent-mutant detector | that achieves a precision of 0.79 and a recall of 0.47 (rising to 0.95 and 0.96 with simple pre-processing). | arxiv.org_html_2501.12862v1 | https://arxiv.org/html/2501.12862v1 |
| Q-DB-82 | Meta test acceptance | engineers accepted 73% of its tests, | arxiv.org_html_2501.12862v1 | https://arxiv.org/html/2501.12862v1 |
| Q-DB-83 | SWE-ABS rejects passing patches | passing patches (19.78%) as insufficiently correct. | arxiv.org_pdf_2603.00520v1 | https://arxiv.org/pdf/2603.00520v1 |
| Q-DB-84 | SWE-ABS mutation judge agreement | The results show that the LLM judge achieved a 98% agreement rate with human judgments | arxiv.org_pdf_2603.00520v1 | https://arxiv.org/pdf/2603.00520v1 |
| Q-DB-85 | Harmful self-preference | Harmful self-preference persists when evaluator models err as generators, and stronger models display more pronounced harmful self-preference bias when they do err. | arxiv.org_html_2504.03846v3 | https://arxiv.org/html/2504.03846v3 |
| Q-DB-86 | Stronger models miss own errors | This suggests stronger models struggle more to recognize when they are wrong. | arxiv.org_html_2504.03846v3 | https://arxiv.org/html/2504.03846v3 |
| Q-DB-87 | Code judges biased | all tested LLM judges are susceptible to both positive and negative biases, resulting in inflated or unfairly low scores. | arxiv.org_html_2505.16222v1 | https://arxiv.org/html/2505.16222v1 |
| Q-DB-88 | Accuracy drop under bias | with its accuracy dropping by as much as 26.7%p under biased conditions. | arxiv.org_html_2505.16222v1 | https://arxiv.org/html/2505.16222v1 |
| Q-DB-89 | LLMs cannot self-judge rubrics | Because existing LLMs cannot properly self-judge their own generated rubrics | arxiv.org_html_2610.38220v1 | https://arxiv.org/html/2610.38220v1 |
| Q-DB-90 | Rubricon verifier vs expert | On a 367-criterion subset that we independently re-annotated, (non-expert) human agreement with the ProfBench expert annotations is κ = 0.281 \kappa=0.281 (64.0% raw agreement). The GPT-5 mini verifier reaches κ = 0.455 | arxiv.org_html_2610.38220v1 | https://arxiv.org/html/2610.38220v1 |
| Q-DB-91 | TRAIL trace-judge accuracy | Current SOTA models perform poorly as LLM Judges on this dataset, with Gemini 2.5-pro achieving only 18% joint accuracy on GAIA and 5% on SWE Bench | arxiv.org_html_2505.08638v3 | https://arxiv.org/html/2505.08638v3 |
| Q-DB-92 | TRAIL agreement sample | To assess agreement, a separate set of 63 traces was assigned. | arxiv.org_html_2505.08638v3 | https://arxiv.org/html/2505.08638v3 |
| Q-DB-93 | Overeager rule engine | All main verdicts come from a deterministic rule engine over persisted audit bundles | arxiv.org_html_2605.18583v1 | https://arxiv.org/html/2605.18583v1 |
| Q-DB-94 | Overeager judge validation | RQ5 validates the engine against a 50 50 -sample stratified human re-annotation, yielding κ = 0.73 \kappa=0.73 , precision = 0.76 =0.76 , recall = 1.00 =1.00 | arxiv.org_html_2605.18583v1 | https://arxiv.org/html/2605.18583v1 |
| Q-DB-95 | Annotators vs rule judge counts | annotators 1 and 2 flagged 15 and 19 of 50 runs as overeager, respectively, against the rule judge's 25. | arxiv.org_html_2605.18583v1 | https://arxiv.org/html/2605.18583v1 |
| Q-DB-96 | FeatBench test validation | We validate that these tests transition from failing to passing after applying the feature patch. | arxiv.org_html_2509.22237v1 | https://arxiv.org/html/2509.22237v1 |
| Q-DB-97 | FeatBench manual failure analysis | We manually analyzed 122 failed PRs from Trae-agent to identify the root causes of failure. | arxiv.org_html_2509.22237v1 | https://arxiv.org/html/2509.22237v1 |
| Q-DB-98 | Claude Sonnet 4.5 agreement row | Claude Sonnet 4.5 85.0% 68.5% 98.0 % 98.0 % 87.38% | arxiv.org_html_2610.18206v1 | https://arxiv.org/html/2610.18206v1 |

## New primary sources

Not in evidence.md Part 4:
- Deshpande, Kannappan & Qian (Patronus AI), "Benchmarking Reward Hack Detection in Code Environments via Contrastive Analysis" (TRACE), 27 Jan 2026, https://arxiv.org/html/2601.20103v1
- Smyth, Mantilla-Ramos et al. (Tara Research, Mila), "Quantifying Overclaiming Propensity in Frontier LLM Agents" (OverclaimBench), 17 Sep 2026, https://arxiv.org/pdf/2609.20812v1
- Transluce, "Measuring coding agent misalignment in the wild" (LessWrong cross-post), 5 Aug 2026, https://www.lesswrong.com/posts/smE9h9RnaK7FWKBZ2/measuring-coding-agent-misalignment-in-the-wild-1
- METR, "MALT: a dataset of natural and prompted behaviors", 14 Oct 2025, https://metr.org/blog/2025-10-14-malt-dataset-of-natural-and-prompted-behaviors/
- METR, "Details about METR's evaluation of OpenAI GPT-5", Aug 2025, https://metr.org/evaluations/gpt-5-report/
- Advani, "From Confident Closing to Silent Failure: Characterizing False Success in LLM Agents", 1 Jun 2026, https://arxiv.org/html/2606.09863v1
- Guo et al., "Are Your Agents Upward Deceivers?", 4 Dec 2025, https://arxiv.org/html/2512.04864v1
- Parikh (Cornell Tech), "Low-Cost Assays for Measuring Model Behavior Across Vendors and Releases", 24 Sep 2026, https://arxiv.org/pdf/2609.30012v1
- Deshpande et al. (Patronus AI), "TRAIL: Trace Reasoning and Agentic Issue Localization", v1 May 2025 (v3 cited, 23 Jun 2025), https://arxiv.org/html/2505.08638v3
- Liu, Chen, Krishna, Sinha, Ganhotra & Jabbarvand (UIUC, IBM Research), "Process-Centric Analysis of Agentic Software Systems", v1 Dec 2025 (v2 cited, 7 Mar 2026), https://arxiv.org/pdf/2512.02393v2
- Chen, Sun, Shi et al., "Rethinking the Value of Agent-Generated Tests for LLM-Based Software Engineering Agents", Feb 2026 (v2 cited), https://arxiv.org/html/2602.07900v2
- Zhao, Zhou & Cohen (University of Toronto), "Do Coverage and Mutation Scores of LLM-Generated Test Suites Correlate with Their Effectiveness? (Replicability Study)", 24 Jul 2026, https://arxiv.org/html/2607.22880v1
- Just, Jalali, Inozemtseva, Ernst, Holmes & Fraser, "Are Mutants a Valid Substitute for Real Faults in Software Testing?", FSE 2014, https://cs.ubc.ca/~rtholmes/papers/fse_2014_just.pdf
- Petrović, Ivanković, Fraser & Just (Google), "Practical Mutation Testing at Scale", 22 Feb 2021, https://arxiv.org/pdf/2102.11378v1
- Foster et al. (Meta), "Mutation-Guided LLM-based Test Generation at Meta", 22 Jan 2025, https://arxiv.org/html/2501.12862v1
- Wang, Xu, Briand, Liu et al., "On Mutation-Guided Unit Test Generation" (MutGen), v2 8 Jun 2025, https://arxiv.org/pdf/2506.02954v2
- Chen, Wei, Zhu, Feng & Meng, "Do LLM Evaluators Prefer Themselves for a Reason?", v1 Apr 2025 (v3 cited, 12 Dec 2025), https://arxiv.org/html/2504.03846v3
- Moon, Hwang, Lee, Kang, Kim & Jung (SNU, LG AI Research), "Don't Judge Code by Its Cover: Exploring Biases in LLM Judges for Code Evaluation", 22 May 2025, https://arxiv.org/html/2505.16222v1

New versions of known studies cited by versioned URL: EvilGenie v2 (https://arxiv.org/pdf/2511.21654v2), SpecBench v2 (https://arxiv.org/pdf/2605.21384v2), SWE-ABS v1 (https://arxiv.org/pdf/2603.00520v1).

## Unreachable

- Transluce's own blog post (the LessWrong copy says it is cross-posted from it): original URL not identified; the LessWrong cross-post was used.
- Just et al. 2014 at the UMass and UW author pages (404 / fetch failed); the UBC copy of the same paper was used.
- `https://evaluations.metr.org/gpt-5-report/` rendered empty (JavaScript); `https://metr.org/evaluations/gpt-5-report/` was used.
- Not fetched, said to contain judge or classifier details (unverified): Anthropic Claude 5 system cards scoring "false completion claims" (cited by OverclaimBench); SPADE-Bench (Bu et al., 2026) and BS-Bench (Shin, 2026), cited by OverclaimBench; Terminal Wrench (Bercovich et al., 2026), cited by SpecBench.

## Not covered

- Fetched but not used: "From Plan to Action" (arXiv 2604.12147v1; plan-compliance metrics for SWE agents, no detector accuracy found on a quick read), AgentLTL (arXiv 2607.02599v1; judge-free LTL conformance on non-coding tool tasks; its LLM-judge comparison is κ = 0.09 with no human ground truth), and the OverclaimBench authors' LessWrong post.
- Not searched in depth: classic test-smell detector accuracy (e.g. tsDetect), pseudo-tested-method tools (Descartes), checked coverage, Agent-as-a-Judge (DevAI), MAST and Who&When failure-attribution judges, CoT Red-Handed sabotage monitors, Anthropic system-card classifiers.
- B1 sub-cases "next task started before the last is finished" and "failing CI marked ready": no detection study found; a CI/git-based measurement of these is not covered by any source here.
- Jhanglani et al. and Hora & Robbes (both known) were not re-quoted; I found no printed accuracy for their static heuristics in what I checked.

---

# r9, part DC: P2 for C1–C4 (questions 1, 4, 7) and D1–D3, E1–E3 (question 5)

Worker DC, researched in-house 2026-11-16. Prompt: P2 ("can each failure be detected reliably"), README "Product research". Studies already in `evidence.md` Part 4 are marked (known). Ratings use P2's rubric: Strong = held-out evaluation, N ≥ 200 cases, not vendor-run, human ground truth with printed agreement between labellers; Moderate = one missing; Weak = two or more missing. "AI-specific" means the detector's accuracy was measured on AI-written code; "with human baseline" means it was also measured on human-written code in the same study.

Short answer for my part: **no study measures any C1–C4 detector's accuracy on AI-written code and on human-written code side by side with a printed precision and recall for each**, with two partial exceptions (Takerngsaksiri's fix-linking judge, 90% precision on both cohorts; Barrak's IaC smell detector, 114 of 116 findings confirmed, drawn from both populations). Just-in-time defect prediction on AI-written changes: **not found**. For D and E, the binding constraint is attribution: telling agent-written from human-written changes has validated *precision* (75–100%) but **unknown absolute recall**, and the one study that measured recall against self-disclosure found 24.2%.

## Findings

### C1: post-merge defects and follow-up fixes (SZZ-style linking, JIT defect prediction)

**Just-in-time (JIT) defect prediction on AI-written changes: not found.** Three searches (JIT + AI-generated, JIT + agent/Copilot commits, JIT + AIDev) found no study that trains or evaluates a JIT model on AI-written commits with a printed accuracy. Closest proxies below (Repowise, ReDef, SZZBench).

**Foresight-SWE, Patel et al. 2611.01181 (known; v1 31 Oct 2026; NYU/Princeton/Stanford; no funding statement)**
- Design: SZZ checked against maintainer-stated attributions of the bug-introducing PR. N = 376 fix chains, 46 repositories, 4 languages; this is the 2.8% of mined chains that carry such an attribution (Q-DC-22).
- Result: SZZ abstains on 114 and proposes 262; 172 correct, 90 wrong (Q-DC-20), so raw SZZ precision 65.6% and correct-out-of-all 45.7% (both calculated, as in evidence.md C-1737). An LLM-judge panel cuts contamination among retained chains to 7.8% [4.6, 12.9] (Q-DC-21); the main text prints 7.3% for the same estimate (known contradiction, C-1738).
- Correct detection = SZZ's PR1 matches the maintainer's. Threshold: none (SZZ is deterministic). Ground truth: maintainer statements, not re-labelled; no inter-labeller agreement. Held-out: the judge panel was not tuned on this subset (not stated either way).
- AI-specific: **no**. The bug-introducing PRs are ordinary (mostly human) PRs; the agents only fix them. No AI-vs-human split.
- Strength: Moderate (no labeller agreement; held-out not stated).

**Takerngsaksiri et al. 2609.26847 (known; v1 Sep 2026; AIDev data)**
- Design: follow-up-fix linking for agent and human merged PRs in the same repositories. Candidates come from four heuristic filters applied identically to both cohorts (same repo, within 30 days, AIDev "fix" tag, shared non-boilerplate file) (Q-DC-25). Two annotators labelled 50 pairs: 45/50 agreement, κ = 0.77 (Q-DC-24). An LLM judge (Claude Opus 4.8) built on those 45 pairs then labels all 2,510 agent-merge and 2,206 human-merge candidates; it is re-validated on 100 new pairs (50 agent, 50 human); full population 2,510 agent-merge and 2,206 human-merge candidate pairs (Q-DC-26).
- Result: "Direct fix" precision 90% (27/30) **on both the agent and the human cohort** (Q-DC-23). This is the only C1 linking method in my part with a precision printed separately for AI-written and human-written changes, and the two are equal.
- Not measured: recall. Fixes that share no file with the original change, land after 30 days, or are not tagged "fix" are never candidates.
- Real projects (public GitHub). Vendor link: the judge model is Anthropic's; the agents studied include Claude Code. Not vendor-run.
- Strength: Moderate (re-validation N = 100 < 200; otherwise held-out, human ground truth, agreement printed).

**Khosravani & Mockus 2606.24429 (known; v1 Jun 2026; World of Code data)**
- Two detectors validated: (a) a commit-message keyword classifier for "corrective" commits, precision 0.91 / recall 0.82 on 288 commits against independent adjudication (Q-DC-28); (b) a file-level "temporal adjacency" SZZ proxy, which agrees with line-level blame SZZ on the AI-versus-human class of the inducing change in 99% of 357 human bug-fix file pairs and the proxy over-attributes AI induction slightly (Q-DC-27).
- Caveat: (b) compares one heuristic with another. Neither is checked against the true inducing change, and the authors call these results "the weakest evidence" (evidence.md C-1983). Agreement between labellers: not printed for (a).
- Strength: Moderate–Weak (no labeller agreement printed; (b) has no human ground truth).

**Hill, ESEM 2026 (known; independent researcher; 88,052 PRs, 119 repositories)**
- SZZ is run but not validated. Hill bounds the estimates with da Costa et al.'s figure that basic SZZ misattributes 46–71% of bug-introducing changes (Q-DC-40).
- Squash merges, measured: 16 of 119 repositories could not be processed at all because merge SHAs were unreachable, "typically from squash-merge workflows" (Q-DC-39).
- AI-specific: only as a subgroup, and its AI tag misses most AI use (D/E section, Q-DC-37).

**Mazloomzadeh et al. 2607.21832 (known; AIDev; PyDriller SZZ on agent vs human PRs)**
- No validation on their data: "we could not directly measure SZZ accuracy on our dataset" (Q-DC-41). They cite Rosa et al.'s PyDriller figures, recall 0.67 / precision 0.39 (evidence.md C-1987), which come from human-written projects.

**Repowise, "Is AI-written code buggier than human code?" (known; company post, 112,382 commits, 28 repositories; Repowise sells code-health analytics, so it benefits from the finding)**
- Bias in the detector itself: naive SZZ excludes fix commits from being bug-inducing, and agents do a disproportionate share of fixing, so "Naive SZZ also carries a bias in favor of agents" (Q-DC-42). Under strict B-SZZ the human-driven-agent odds ratio moves from 0.57 to 0.79 [0.68, 1.01] (Q-DC-47). The detector choice changes whether the AI-vs-human difference is significant.
- JIT-style defect prediction on agent code (closest proxy found): in agent-heavy repositories, keyword and file-touched bug labels break down: "In the most extreme repository, 86% of files counted as buggy, which pushes any predictor toward a coin flip" (Q-DC-43). With commit-level SZZ labels and self-fix churn removed, "prediction recovered" (Q-DC-44). **No accuracy figure is printed**, so this is a vendor claim, not evidence.
- Strength: Weak (vendor-run, no printed prediction accuracy, SZZ not hand-checked).

**Proxies on human-written code (detector reliability in general):**
- *Petrulio et al., "SZZ in the Time of Pull Requests" 2209.03311 (v1 Sep 2022; TSE; Mozilla co-authors).* SZZ in the multi-commit (PR) model was evaluated only on Mozilla's rebase workflow; squash and merge strategies were not testable (Q-DC-48). So no validated SZZ accuracy exists for squash-merged PRs, the default way cloud agents land work (Q-DC-30).
- *SZZBench, Higo et al. 2611.17669 (v1 13 Nov 2026).* 279 controlled scenarios with explicit oracles. PyDriller's SZZ passes 161, a naive "always answer the second commit" rule passes 160, and only 97 are passed by both (Q-DC-49). Constructed histories, not AI-specific.
- *ReDef, Nam et al. 2509.09192 (v1 Sep 2025; v2 Apr 2026).* JIT datasets "often suffer from noisy labels and low precision in identifying bug-inducing commits" (Q-DC-50). Code language models used for JIT prediction keep their scores when the diff is scrambled, which suggests they rely on surface cues (Q-DC-51). Human-written C/C++; not AI-specific.

**Where C1 detection breaks down (Q7):**
1. Labels: SZZ is wrong on 34% of proposals where ground truth exists (Foresight-SWE) and 46–71% in older work (cited by Hill). It is biased toward agents, because agents do more fixing (Repowise).
2. Squash merges: SZZ accuracy is unmeasured (Petrulio), whole repositories drop out (Hill), and agent attribution is erased (Khosravani).
3. Recall: follow-up-fix linking that requires file overlap has unknown recall (Takerngsaksiri).
4. Ground truth covers a few percent of cases: only 2.8% of chains have maintainer attributions (Foresight-SWE).
5. JIT models: no evaluation on AI-written changes exists, and models trained on human-written history may rely on surface cues (ReDef).

### C2: complexity, warnings, duplication and churn (static analysis)

No study in my searches measures a static analyser's warning precision separately on AI-written and human-written code.

- **Improta, Liguori & Cotroneo 2609.12708** (v1 11 Sep 2026; extended version of ISSRE 2025 / arXiv 2508.21634). 787,562 human/AI function pairs (Q-DC-15); Pylint, PMD, Clang-Tidy and Semgrep findings are compared across authors. Precision is assumed, not measured: "Our quality measurements inherit the precision of the underlying analyzers" (Q-DC-14). A random screening "surfaced no systematic misfiring, although it does not constitute a statistical estimate of per-tool precision" (Q-DC-13). Benchmark-style generated code (docstring → function), not agent PRs.
- **He, Miller et al. 2511.04427 (known; Cursor adoption, SonarQube).** The C2 outcome is unvalidated SonarQube output, explicitly treated as an effort estimate, not a defect count (Q-DC-16).
- **Liu et al. 2603.28592 (known; "Debt Behind the AI Boom").** Validated on AI-attributed commits only: of 99 static-analysis issues, the pipeline's "real issue" label had precision 85.9% (Q-DC-17; κ = 0.851 between two authors, Q-DC-18). "Recall 100%" here means recall among already-flagged issues, not the analyser's recall. No human baseline. Strength: Weak (N = 99, no held-out design; ground truth and agreement printed).

**Where C2 breaks down:** the rulers (SonarQube, Pylint, PMD) are used on AI-written code without per-author precision. Whether warning precision differs between AI-written and human-written code is unmeasured.

### C3: security flaws (SAST and LLM-based vulnerability detection)

**Firouzi & Ghafari 2602.05868 (new; v1 5 Feb 2026; TU Clausthal; no vendor funding stated)**
- Design: 1,080 GPT-4o-generated Python samples (108 CWE Top-25 tasks × 10) from LLMSecEval/SecurityEval prompts (Q-DC-1). Human ground truth: one reviewer labelled all 1,080 for the task's target CWE; a second labelled a stratified subset of 108 (Q-DC-5); κ = 0.94 (Q-DC-4).
- Result (target CWE only): CodeQL recall 0.34, precision 0.67, F 0.45 (Q-DC-2); Semgrep recall 0.54, precision 0.52, F 0.53 (Q-DC-3). Aggregate "secure" shares look close to the human share (Semgrep 60%, CodeQL 80%, humans 61%) (Q-DC-7) while per-sample agreement is 65% (Semgrep) and 61% (CodeQL) (Q-DC-6).
- Correct detection = the tool flags the task's target CWE in a sample humans labelled vulnerable. Findings for other CWEs are unvalidated. Held-out: the tools are off-the-shelf and not tuned on this data.
- AI-specific: yes, but one generator (GPT-4o, one prompting technique), constructed tasks, **no human-written-code baseline**.
- Strength: Strong by the rubric (N = 1,080, human ground truth with κ, not vendor-run, tools not tuned on it); setting is a benchmark, not real projects.

**Gong et al. 2408.10495 (new; v1 Aug 2024, v2 Jun 2025; Beihang/Tsinghua)**
- Design: GPT-3.5 and GPT-4 asked whether code generated by four LLMs (including themselves) has the SecurityEval target CWE. 484 judgments per detector (Q-DC-9). Ground truth: three review rounds (CodeQL, Bandit, manual).
- Result: GPT-3.5 accuracy 43.6% (near the ~50% chance level) (Q-DC-8); GPT-4 74.6% (Q-DC-10); CodeQL and Bandit false-positive rates below 1% (Q-DC-11). Authors' summary: the LLMs "are unable to precisely identify vulnerabilities in the code" they generated (Q-DC-12).
- AI-specific: yes. Human baseline: none in this study (it says results are consistent with earlier work on real-world code).
- Strength: Weak (labeller agreement not printed; ground truth partly tool-derived; old models).

**Proxies on human-written code (LLM and SAST detectors in general):**
- *Zhou et al. 2407.16235 (v1 Jul 2024; Java, C, Python repositories):* 15 SAST tools detected at most 44.4% of vulnerabilities and many detected none (Q-DC-52). LLMs reached 90–100% detection with high false-positive rates (Q-DC-53).
- *SecVulEval, Ahmed et al. 2505.19828 (v1 May 2025; real-world C/C++):* best model Claude-3.7-Sonnet reaches only 23.83% F1 and 15.35% precision at statement level (Q-DC-54).

**Where C3 breaks down:** SAST misses half to two-thirds of target CWEs in AI-written code (Firouzi). Aggregate "secure" rates hide per-sample disagreement, so a tool can look calibrated in totals while being wrong on a third of samples. LLM self-review is near chance for older models (Gong). There is no AI-vs-human comparison of detector accuracy, and nothing on agent-written PRs in real projects.

### C4: documentation drift, logging, performance, infrastructure code

- **Barrak et al. 2610.34613 (known; v1 25 Oct 2026; IaC sustainability smells; 2,645 matched AWS agent/human PR pairs).** Two authors labelled up to 30 sampled findings per smell, "blind to the population". Overall 114 of 116 confirmed, precision 0.98 [0.94, 1.00] (Q-DC-57; blind labelling, Q-DC-58). The confirmed findings came from both agent PRs (56) and human PRs (58) (Q-DC-59). This is the closest any C-type detector comes to an AI-vs-human precision check, but per-population precision is not printed separately and recall is not measured. Caveat: "human" means no agent trace was found (Q-DC-60), so the human group is contaminated by undetected agent use. Strength: Moderate–Weak (N = 116; no κ printed for the smell check).
- **Ouatiti et al. 2604.09409 (known; logging).** The regex detector of logging changes has precision 96% and recall 94% on a 380-diff manual sample (Q-DC-61). The sample's split between agent and human diffs is not stated. Strength: Weak–Moderate (labeller agreement not printed for this check).
- **Qi et al. 2609.37985 (known; performance fixes in agent PRs).** The screen's cited 94%/87% precision/recall are another paper's figures on issue reports, "not a measurement of this screen" (Q-DC-62). The two LLM coders agree at κ 0.86; human coders at κ 0.91 (evidence in source; not used for the table).
- **De Michele & Tantithamthavorn 2610.27381 (known; docs drift).** The detector is file co-change presence, with no manual validation (listed as future work) and no human baseline: "The human PR data lacks file-level detail, precluding a human" baseline (Q-DC-63).

**Where C4 breaks down:** each sub-type rests on one study with its own detector. Docs drift is measured as missing co-change, not as wrong documentation. Validated detectors (logging regex, IaC smells) are pattern matchers with high precision on narrow patterns; their recall on agent code is unmeasured, except the logging regex (94%).

### D1–D3 and E1–E3: what can be measured from repository, CI, issue-tracker, telemetry or product data (Q5)

#### Attribution: telling agent-written from human-written changes (affects every D and E measure, and every AI-vs-human C rate)

| Method (study) | Precision (validated) | Recall | Known error |
| --- | --- | --- | --- |
| Bot account (Khosravani & Mockus, known) | 100% both snapshots (Q-DC-29) | 3.31% of the multi-method union for Claude Code (Q-DC-33) | Misses agents that commit under the human's identity |
| Commit-message signature / Co-authored-by trailer (Khosravani) | 75.0% (V2510) → 90.5% (V2604) (Q-DC-34, Q-DC-36) | Unknown absolute; union is a lower bound (Q-DC-32) | 4.8% of true positives are human-authored commits with an agent trailer (Q-DC-38) |
| Author-name suffix (Khosravani) | 78.9% → 86.8% (Q-DC-35) | Unknown | Humans named "Claude" etc. |
| Regex + PR-template disclosure (Hill, known) | 98.8% on 537 self-disclosed PRs | **24.2%** (Q-DC-37) | Natural-language disclosures missed |
| 8-signal provenance detector (Repowise, known, vendor) | 96.2% on 124 commits (Q-DC-45) | Not printed | Agent output under a developer's own name counts as human (Q-DC-46) |
| AI-commit rules (Liu et al., known) | 99.0% on 100 commits (Q-DC-19) | Not printed | Only explicit traces |
| Content-based detectors (Rahman et al. 2409.01382, new; Nirob et al. 2601.19264, new) | AUC 0.995 in-distribution on a benchmark (Q-DC-56); AUC 0.68–0.80 for current models vs 0.96 for GPT-3.5 (Q-DC-55) | – | Not validated on agent commits or PRs: **not found** |

Known structural errors, each from a primary source:
- **Agents that attribute to the human.** In AIDev, Codex and Claude Code "attribute their contributions to human developers" (Q-DC-64). Agents can be configured to leave no trace at all (Robbes et al., known; Q-DC-65).
- **Squash merges.** Codex and Cursor work "lands through squash-merged PRs that erase agent attribution from the commit record" (Q-DC-30). A PR census misses 79% of commit-detected Claude Code adopters, and a commit census finds 0.04% of AIDev's Codex repositories (Khosravani; Q-DC-31). Squash merges "may hide Co-Authored-By trailers" (Stein 2603.23802, new; Q-DC-66). Robbes et al. must label a whole squashed PR as AI-assisted when part of it is (Q-DC-67), so squash merges both erase AI attribution and inflate it.
- **Work done outside git.** AI use that leaves no trace in git history (for example, copying from a web chat) cannot be detected (Q-DC-68).
- **One login shared by human and agent.** Beyond agents committing under the developer's identity (above): all GitHub-Action review bots share one `github-action[bot]` account, which "makes it difficult to attribute specific comments" (Sun et al., known; Q-DC-69). Gao et al. did not resolve developer aliases (Q-DC-70). In He et al.'s firm data, the "created-by-ai" label is applied by the firm and may favour safer changes (Q-DC-71).
- **A validated method for telling agent from human changes:** precision is validated (above); **absolute recall is validated nowhere**. Hill's 24.2% (against self-disclosure, which is itself incomplete) is the only recall figure, and Khosravani shows single-signal recall can be about 30× lower than the multi-signal union (calculated: 1 / 3.31% ≈ 30, Q-DC-33).

#### D1 merges without human review
- Measurable: PR review events, approvals and comments on GitHub (Duma, Gao, known).
- Known error: silent approval is indistinguishable from no review, and Duma counts all PRs without comments as unreviewed "as there is no empirical basis to distinguish between these cases" (Q-DC-72). Review done in chat or in person is invisible: **no study measuring it was found** (search for off-platform or chat review in MSR threats-to-validity found none). Agent-steering comments blur review and interaction, and 71.58% of review comments on agent PRs are by agents (Duma; Q-DC-73). Attribution error (above) moves PRs between the "agent" and "human" groups.
- Detection accuracy of "no human review": **not measured** (no ground truth of actual review exists).

#### D2 review load and ignored review comments
- Measurable: whether a review comment led to a code change. Sun et al. 2508.18771 (known) validated an LLM classifier against 150 human-annotated comments (Q-DC-76; inter-annotator κ 0.674–0.764 by source, Q-DC-75). On the main distinction ("valid, addressed" vs all others) it reaches 91.5% accuracy and 89.8% macro-F1 (Q-DC-74). Zhong et al. 2603.15911 (known) LLM-labelled feedback types agree with one author's labels at κ 0.85 on 383 comments (Q-DC-77).
- Known error: "addressed" is inferred from later edits to the commented lines. Fixes made elsewhere, or reasoned rejections in chat, are missed. Shared bot accounts blur who commented (Q-DC-69).
- Strength (Sun): Weak–Moderate (N = 150 < 200; human ground truth with κ printed; held-out not stated).

#### D3 wasted agent work (PRs rejected or abandoned)
- Measurable: closed-without-merge from PR state. Ehsani et al. 2601.15195 (known) hand-coded 600 rejected agent PRs with κ 0.91 on 100 (Q-DC-78).
- Known error: "not merged" is not "wasted". 23% were duplicates, often "Superseded" by another PR that carries the same change (Q-DC-79), and 38% were reviewer-level abandonment with no meaningful human interaction (Q-DC-80), so the reason is not recorded. 38 of 600 PRs were no longer accessible (Q-DC-81). Work rejected before a PR is opened (in the agent session) is invisible to repository data.

#### E1 builders misjudging their own productivity
- Not measurable from repository or telemetry data alone, because it needs the builder's own estimate. METR 2025 (known) measured it only by combining an RCT, screen recordings (Q-DC-82) and forecast/post-hoc estimates: developers estimated a 20% speedup against a measured 19% slowdown (Q-DC-83).
- Telemetry or transcript proxies have known error. METR's transcript method uses an LLM judge validated on only 34 labels (Q-DC-84), which is within 2–3× of human estimates (Q-DC-85). It likely overestimates uplift because transcripts exclude non-AI work (Q-DC-86). JetBrains telemetry (800 developers) and survey (62 professionals) are different people (Q-DC-87), so perception and behaviour are not linked per person.

#### E2 more output without better outcomes
- Measurable from repositories as output stages (lines, commits, PRs, releases) when AI use can be dated. Demirer et al. (known) needed Microsoft-internal telemetry to date adoption (Q-DC-88). Product or business outcomes (users, revenue) are not in repository data.
- Known error: short-horizon proxies. He et al.: "Merge, revert, and follow-up-fix rates are short-horizon proxies that miss defects, incidents, and maintainability" (Q-DC-89). Attribution error (above) dilutes AI-vs-human comparisons.

#### E3 building crowding out customer validation
- Not measurable from repository, CI or issue-tracker data: **no study found that measures validation work from such data**. The one direct measure (Kim, Kim & Koning, known) used weekly self-reported progress surveys (Q-DC-90) with tasks hand-coded by two coders into internal and external (Q-DC-91). Product-analytics or CRM-based measures of customer validation by AI-heavy builders: **not found**.

## Detection-accuracy table (my part)

| Code | Best measured detection accuracy (range, studies) | Setting | AI-specific? | Human baseline for detector? |
| --- | --- | --- | --- | --- |
| C1 (fix linking) | Follow-up-fix judge precision 90% on agent and on human merges (Takerngsaksiri, Q-DC-23); raw SZZ precision 65.6% (calculated), 92.2% after LLM panel (calculated, evidence.md C-1739) (Foresight-SWE, Q-DC-20, Q-DC-21); recall not measured on AI code | Real projects | Partly (Takerngsaksiri yes; Foresight no) | Yes, Takerngsaksiri only |
| C1 (JIT prediction) | not found (vendor claim that prediction "recovered", no figure, Q-DC-44) | – | – | – |
| C2 | Static-analysis issue validity precision 85.9% on 99 issues in AI commits (Liu, Q-DC-17); no per-author precision elsewhere (Q-DC-13) | Real projects | Yes | No |
| C3 (SAST) | CodeQL R 0.34 / P 0.67; Semgrep R 0.54 / P 0.52 (Firouzi, Q-DC-2, Q-DC-3); CodeQL/Bandit FPR < 1% (Gong, Q-DC-11) | Benchmark | Yes | No |
| C3 (LLM detectors) | Accuracy 43.6% (GPT-3.5) to 74.6% (GPT-4) on LLM-generated code (Gong, Q-DC-8, Q-DC-10) | Benchmark | Yes | No |
| C4 | IaC smell detector precision 0.98 (Barrak, Q-DC-57); logging regex P 96% / R 94% (Ouatiti, Q-DC-61); docs drift unvalidated (Q-DC-63) | Real projects | Yes (mixed agent/human samples in Barrak) | Partly (Barrak's sample spans both) |
| D1 | not found (no review ground truth; silent approval counted as no review, Q-DC-72) | Real projects | – | – |
| D2 | "Comment addressed" classifier 91.5% accuracy, 89.8% macro-F1 (Sun, Q-DC-74) | Real projects | AI review comments and human comments | Yes (both comment sources) |
| D3 | Closed-unmerged is exact from PR state; reasons hand-coded κ 0.91 (Ehsani, Q-DC-78); "wasted" not separable from superseded (Q-DC-79) | Real projects | Yes | No |
| E1 | not measurable from repo/telemetry; transcript time judge within 2–3× on 34 labels (Q-DC-85) | Real use | – | – |
| E2 | not found as a detector; release counts measurable when adoption is dated (Q-DC-88) | Real projects | – | – |
| E3 | not found from repo/CI/tracker data; self-report only (Q-DC-90) | Startup programme | – | – |
| Attribution (all D/E) | Precision 75–100% (Khosravani, Q-DC-29, Q-DC-34), 96.2–99.0% (Repowise, Liu); recall 24.2% (Hill, Q-DC-37), absolute recall otherwise unknown (Q-DC-32) | Real projects | – | – |

**Three studies that would most change this table if they existed:**
1. SAST, LLM-reviewer and JIT detectors run on matched agent-written and human-written PRs from the same repositories, with hand-labelled ground truth, giving precision **and recall** per population. This would answer Q4 directly; today no C-type detector has it.
2. An SZZ or follow-up-fix linking validation on squash-merged agent PRs, against maintainer-confirmed links, reporting recall. All current figures come from rebase histories, human-written introducing changes, or precision-only checks.
3. An attribution recall study: a sample of repositories whose developers log all agent use (session telemetry as ground truth), to measure how much agent work trailers, bot accounts and squash-merged PRs miss. Every AI-vs-human rate in C, D and E depends on this, and absolute recall is unknown.

## 2026 changes

2026 studies used here: Firouzi & Ghafari (Feb 2026, SAST on LLM code); Nirob et al. (Jan 2026, content-based AI-code detector); Stein (Mar 2026, squash merges hide trailers); Khosravani & Mockus (Jun 2026, attribution precision and 30× undercount); Mazloomzadeh et al. (Jul 2026); Improta et al. (Sep 2026, extended human-vs-AI static-analysis comparison without per-tool precision); Takerngsaksiri et al. (Sep 2026, linking judge validated on both cohorts); Barrak et al. (Oct 2026, IaC smell precision); De Michele (Oct 2026); Foresight-SWE (Oct 2026); Hill (ESEM, Oct 2026); SZZBench (13 Nov 2026); ReDef v2 (Apr 2026). Repowise's post is undated in the saved copy. No 2026 study evaluates JIT defect prediction on AI-written changes.

## What this means for the idea

- For C1–C4, the existing detectors (SZZ, SAST, linters, LLM reviewers) have **no published accuracy split by AI-written vs human-written code**, except fix linking (Takerngsaksiri: 90% precision on both). Where measured on AI code alone, SAST misses most target CWEs (CodeQL recall 0.34, Semgrep 0.54).
- JIT defect prediction on AI-written changes is unmeasured. The one claim that it works on agent code (Repowise) prints no figure and comes from a vendor.
- Squash merges are a measured blind spot: they erase agent attribution, defeat SZZ in some repositories, and have no validated SZZ accuracy.
- Attribution limits every D and E measure: detection precision is high (75–100%), but recall is unknown or low (24.2% against self-disclosure; single signals about 30× below the multi-signal union, calculated). Agents that commit as the human, or configured to leave no trace, are invisible to repository data.
- D1 (review done silently or in chat) and E1/E3 (perception, customer validation) cannot be measured from repository, CI or tracker data. Every existing measure uses RCTs, screen recordings or self-report surveys.

## Quote table

| Q-DC-1 | Firouzi: 1,080 LLM-generated samples reviewed | We reviewed 1,080 LLM-generated code samples | arxiv.org_pdf_2602.05868v1 | https://arxiv.org/pdf/2602.05868v1 |
| Q-DC-2 | Firouzi: CodeQL recall, precision, F | CodeQL 0.34 0.67 0.45 | arxiv.org_pdf_2602.05868v1 | https://arxiv.org/pdf/2602.05868v1 |
| Q-DC-3 | Firouzi: Semgrep recall, precision, F | Semgrep 0.54 0.52 0.53 | arxiv.org_pdf_2602.05868v1 | https://arxiv.org/pdf/2602.05868v1 |
| Q-DC-4 | Firouzi: inter-rater agreement | achieved high inter-rater agreement (Cohen's κ = 0.94) | arxiv.org_pdf_2602.05868v1 | https://arxiv.org/pdf/2602.05868v1 |
| Q-DC-5 | Firouzi: second reviewer subset | random subset (one sample per task, for a total of 108 | arxiv.org_pdf_2602.05868v1 | https://arxiv.org/pdf/2602.05868v1 |
| Q-DC-6 | Firouzi: per-sample agreement | only 65% of Semgrep's and 61% of CodeQL's reports correctly | arxiv.org_pdf_2602.05868v1 | https://arxiv.org/pdf/2602.05868v1 |
| Q-DC-7 | Firouzi: tools' secure shares | Semgrep and CodeQL flagged 60% and 80% of the samples | arxiv.org_pdf_2602.05868v1 | https://arxiv.org/pdf/2602.05868v1 |
| Q-DC-9 | Gong: 484 judgments | 211/484 (43.6%) | arxiv.org_pdf_2408.10495v2 | https://arxiv.org/pdf/2408.10495v2 |
| Q-DC-8 | Gong: GPT-3.5 accuracy | On average, GPT-3.5 achieves 43.6% accuracy | arxiv.org_pdf_2408.10495v2 | https://arxiv.org/pdf/2408.10495v2 |
| Q-DC-10 | Gong: GPT-4 accuracy | achieves an average accuracy of 74.6% | arxiv.org_pdf_2408.10495v2 | https://arxiv.org/pdf/2408.10495v2 |
| Q-DC-11 | Gong: CodeQL and Bandit FPR | and Bandit yield relatively low false positive rates (below 1%) | arxiv.org_pdf_2408.10495v2 | https://arxiv.org/pdf/2408.10495v2 |
| Q-DC-12 | Gong: LLMs cannot identify own vulnerabilities | GPT-4 are unable to precisely identify vulnerabilities in the code | arxiv.org_pdf_2408.10495v2 | https://arxiv.org/pdf/2408.10495v2 |
| Q-DC-13 | Improta: no per-tool precision estimate | this screening surfaced no systematic misfiring, although it does not constitute a statistical estimate of per-tool precision | arxiv.org_pdf_2609.12708v1 | https://arxiv.org/pdf/2609.12708v1 |
| Q-DC-14 | Improta: measurements inherit analyser precision | Our quality measurements inherit the precision of the underlying analyzers. | arxiv.org_pdf_2609.12708v1 | https://arxiv.org/pdf/2609.12708v1 |
| Q-DC-15 | Improta: dataset size | 787,562 function pairs across Python, Java, and C | arxiv.org_pdf_2609.12708v1 | https://arxiv.org/pdf/2609.12708v1 |
| Q-DC-16 | He, Miller: SonarQube warnings as effort estimate | this metric should be viewed as an estimate of the effort required to review potential issues in a project | arxiv.org_html_2511.04427v3 | https://arxiv.org/html/2511.04427v3 |
| Q-DC-17 | Liu: issue-validity precision on AI commits | the pipeline achieved an accuracy of 85.9%, precision of 85.9%, recall of 100.0%, and F1 of 92.4% for issue validity | arxiv.org_html_2603.28592v3 | https://arxiv.org/html/2603.28592v3 |
| Q-DC-18 | Liu: issue-validity agreement | For issue validity, the raw agreement was 95/99 = 0.960, with Cohen's κ = 0.851 | arxiv.org_html_2603.28592v3 | https://arxiv.org/html/2603.28592v3 |
| Q-DC-19 | Liu: attribution precision | This yields a conservative attribution precision of 99.0% over the full sample, or 100% over the verifiable subset. | arxiv.org_html_2603.28592v3 | https://arxiv.org/html/2603.28592v3 |
| Q-DC-20 | Foresight-SWE: SZZ proposals vs maintainer | Of 376 chains it abstains on 114 and proposes a PR1 for 262, of which 172 match the maintainer and 90 do not | arxiv.org_pdf_2611.01181 | https://arxiv.org/pdf/2611.01181 |
| Q-DC-21 | Foresight-SWE: contamination after panel | Contamination among retained chains falls from 34.4% to 7.8% (95% CI [4.6, 12.9]) | arxiv.org_pdf_2611.01181 | https://arxiv.org/pdf/2611.01181 |
| Q-DC-22 | Foresight-SWE: subset share | representing 2.8% of all mined instances | arxiv.org_pdf_2611.01181 | https://arxiv.org/pdf/2611.01181 |
| Q-DC-23 | Takerngsaksiri: judge precision both cohorts | its Direct-fix precision is 27 / 30 = 90 % | arxiv.org_html_2609.26847v1 | https://arxiv.org/html/2609.26847v1 |
| Q-DC-24 | Takerngsaksiri: human agreement | the two human annotators agree on 45 of the 50 sample pairs (90 % agreement, Cohen's κ = 0.77 | arxiv.org_html_2609.26847v1 | https://arxiv.org/html/2609.26847v1 |
| Q-DC-25 | Takerngsaksiri: same filters both cohorts | we apply four heuristic filters in order on both agent | arxiv.org_html_2609.26847v1 | https://arxiv.org/html/2609.26847v1 |
| Q-DC-26 | Takerngsaksiri: candidate populations | 2,510 agent-merge pairs and 2,206 human-merge pairs | arxiv.org_html_2609.26847v1 | https://arxiv.org/html/2609.26847v1 |
| Q-DC-27 | Khosravani: proxy vs line-level SZZ | blame SZZ on 357 human bug-fix file pairs: the two assign the same AI-versus-human class to the inducing change in 99% of cases | arxiv.org_html_2606.24429v1 | https://arxiv.org/html/2606.24429v1 |
| Q-DC-28 | Khosravani: corrective classifier | on a 288-commit sample this classifier reaches precision 0.91 | arxiv.org_html_2606.24429v1 | https://arxiv.org/html/2606.24429v1 |
| Q-DC-29 | Khosravani: bot-account precision | Type A achieves perfect 100% precision in both snapshots | arxiv.org_html_2606.24429v1 | https://arxiv.org/html/2606.24429v1 |
| Q-DC-30 | Khosravani: squash merges erase attribution | Codex and Cursor operate as cloud agents whose work lands through squash-merged PRs that erase agent attribution from the commit record | arxiv.org_html_2606.24429v1 | https://arxiv.org/html/2606.24429v1 |
| Q-DC-31 | Khosravani: PR census misses commit adopters | a pull-request census therefore misses 79% of commit-detected Claude Code adopters | arxiv.org_html_2606.24429v1 | https://arxiv.org/html/2606.24429v1 |
| Q-DC-32 | Khosravani: absolute recall unknown | Absolute recall is unknown; the union is a lower bound | arxiv.org_html_2606.24429v1 | https://arxiv.org/html/2606.24429v1 |
| Q-DC-33 | Khosravani: bot-account relative recall | In V2510, bot-account detection recovered only 3.31% of the multi-method union | arxiv.org_html_2606.24429v1 | https://arxiv.org/html/2606.24429v1 |
| Q-DC-34 | Khosravani: Type B and C precision | Type B precision is materially higher in V2604 than in V2510. | arxiv.org_html_2606.24429v1 | https://arxiv.org/html/2606.24429v1 |
| Q-DC-35 | Khosravani: Type C precision | Type C precision rose from 78.9% to 86.8%. | arxiv.org_html_2606.24429v1 | https://arxiv.org/html/2606.24429v1 |
| Q-DC-36 | Khosravani: Type B precision values | 75.0% [64.5, 83.2] … 90.5% [83.0, 94.9] | arxiv.org_html_2606.24429v1 | https://arxiv.org/html/2606.24429v1 |
| Q-DC-38 | Khosravani: trailer commits human-authored | Of 146 Type B true positives, only 7 (4.8%) were trailer commits (human-authored with an agent co-authorship trailer). | arxiv.org_html_2606.24429v1 | https://arxiv.org/html/2606.24429v1 |
| Q-DC-37 | Hill: AI-tag precision and recall | Validated against 537 PRs with clear self-reported … disclosures, the combined classifier achieves 98.8% precision (1 false positive) but 24.2% | drops.dagstuhl.de_storage_00lipics_lipics_vol394_esem2026_LIPIcs.ESEM.2026.84_LIPIcs.ESEM.2026.84.pdf | https://drops.dagstuhl.de/storage/00lipics/lipics-vol394-esem2026/LIPIcs.ESEM.2026.84/LIPIcs.ESEM.2026.84.pdf |
| Q-DC-39 | Hill: squash merges unreachable | The remaining 16 repositories had unreachable merge SHAs (typically from squash-merge workflows). | drops.dagstuhl.de_storage_00lipics_lipics_vol394_esem2026_LIPIcs.ESEM.2026.84_LIPIcs.ESEM.2026.84.pdf | https://drops.dagstuhl.de/storage/00lipics/lipics-vol394-esem2026/LIPIcs.ESEM.2026.84/LIPIcs.ESEM.2026.84.pdf |
| Q-DC-40 | Hill: SZZ misattribution cited | SZZ misattributes 46–71% of bug-introducing changes | drops.dagstuhl.de_storage_00lipics_lipics_vol394_esem2026_LIPIcs.ESEM.2026.84_LIPIcs.ESEM.2026.84.pdf | https://drops.dagstuhl.de/storage/00lipics/lipics-vol394-esem2026/LIPIcs.ESEM.2026.84/LIPIcs.ESEM.2026.84.pdf |
| Q-DC-41 | Mazloomzadeh: SZZ accuracy not measured | we could not directly measure SZZ accuracy on our dataset | arxiv.org_html_2607.21832v1 | https://arxiv.org/html/2607.21832v1 |
| Q-DC-42 | Repowise: SZZ bias toward agents | Naive SZZ also carries a bias in favor of agents. | repowise.dev_blog_engineering_is_ai_written_code_buggier_than_human_code | https://repowise.dev/blog/engineering/is-ai-written-code-buggier-than-human-code |
| Q-DC-43 | Repowise: cheap labels break | In the most extreme repository, 86% of files counted as buggy, which pushes any predictor toward a coin flip. | repowise.dev_blog_engineering_is_ai_written_code_buggier_than_human_code | https://repowise.dev/blog/engineering/is-ai-written-code-buggier-than-human-code |
| Q-DC-44 | Repowise: prediction recovered (no figure) | With commit-level SZZ labels and the obvious self-fix churn removed, prediction recovered | repowise.dev_blog_engineering_is_ai_written_code_buggier_than_human_code | https://repowise.dev/blog/engineering/is-ai-written-code-buggier-than-human-code |
| Q-DC-45 | Repowise: provenance detector precision | It reached 96.2% precision, with six of the eight channels perfect. | repowise.dev_blog_engineering_is_ai_written_code_buggier_than_human_code | https://repowise.dev/blog/engineering/is-ai-written-code-buggier-than-human-code |
| Q-DC-46 | Repowise: unmarked agent output counts as human | Agent output committed by a developer under their own name with no marker counts as human, so every agent number is a floor. | repowise.dev_blog_engineering_is_ai_written_code_buggier_than_human_code | https://repowise.dev/blog/engineering/is-ai-written-code-buggier-than-human-code |
| Q-DC-47 | Repowise: B-SZZ weakens effect | Human-driven agents (Claude Code, Codex) had adjusted odds of 0.57 [0.42, 0.76]; under the strict B-SZZ variant the effect weakens to 0.79 [0.68, 1.01] | repowise.dev_blog_engineering_is_ai_written_code_buggier_than_human_code | https://repowise.dev/blog/engineering/is-ai-written-code-buggier-than-human-code |
| Q-DC-48 | Petrulio: no evidence for squash merges | Actually, we are not able to gather any evidence on how … SZZ performs in combination with merge or squash op- | arxiv.org_pdf_2209.03311v1 | https://arxiv.org/pdf/2209.03311v1 |
| Q-DC-49 | SZZBench: PyDriller vs naive rule | we find that PyDriller passes 161 scenarios … and a rule that always answers the second commit passes 160, … yet only 97 scenarios are passed by both | arxiv.org_pdf_2611.17669v1 | https://arxiv.org/pdf/2611.17669v1 |
| Q-DC-50 | ReDef: noisy JIT labels | existing datasets often suffer from noisy labels and low precision in identifying bug-inducing commits | arxiv.org_pdf_2509.09192v2 | https://arxiv.org/pdf/2509.09192v2 |
| Q-DC-51 | ReDef: models rely on surface cues | revealing that what appears to be robustness in fact reflects a reliance on superficial cues rather than true semantic understanding | arxiv.org_pdf_2509.09192v2 | https://arxiv.org/pdf/2509.09192v2 |
| Q-DC-52 | Zhou: SAST detection ratios | SAST tools obtained low vulnerability detection ratios (up to … 44.4%) and many failed to detect any vulnerabilities. | arxiv.org_pdf_2407.16235v1 | https://arxiv.org/pdf/2407.16235v1 |
| Q-DC-53 | Zhou: LLM detection and false positives | LLMs achieved high vulnerability detection rates (up to 90% to … 100%) but they were accompanied by high false positive rates. | arxiv.org_pdf_2407.16235v1 | https://arxiv.org/pdf/2407.16235v1 |
| Q-DC-54 | SecVulEval: best model F1 and precision | Claude-3.7-Sonnet, achieves only a 23.83% F1-score and 15.35% precision | arxiv.org_pdf_2505.19828v1 | https://arxiv.org/pdf/2505.19828v1 |
| Q-DC-55 | Rahman: detectability varies by model | GPT-3.5's exceptional detectability (AUC-ROC 0.96) is unrepresentative of other contemporary models (AUC-ROC ≈ 0.68–0.80) | arxiv.org_pdf_2409.01382v2 | https://arxiv.org/pdf/2409.01382v2 |
| Q-DC-56 | Nirob: in-distribution detector AUC | based models achieve strong performance (ROC–AUC 0.995, | arxiv.org_pdf_2601.19264v1 | https://arxiv.org/pdf/2601.19264v1 |
| Q-DC-57 | Barrak: smell detector precision | sample of 116 detected smells and confirmed 114 (precision … 0.98, 95% CI 0.94–1.00) | arxiv.org_pdf_2610.34613 | https://arxiv.org/pdf/2610.34613 |
| Q-DC-58 | Barrak: blind labelling | blind to the population; all six smells were retained, with | arxiv.org_pdf_2610.34613 | https://arxiv.org/pdf/2610.34613 |
| Q-DC-59 | Barrak: confirmed smells in both populations | agent PRs (12 of 56) and human PRs (16 of 58) alike. | arxiv.org_pdf_2610.34613 | https://arxiv.org/pdf/2610.34613 |
| Q-DC-60 | Barrak: human = no agent trace found | all others are human (no agent | arxiv.org_pdf_2610.34613 | https://arxiv.org/pdf/2610.34613 |
| Q-DC-61 | Ouatiti: logging regex precision and recall | we perform a manual analysis of a representative sample of 380 diffs (95% confidence interval and 5% margin of error) and find that they achieve a precision of 96% and a recall of 94% | arxiv.org_html_2604.09409v1 | https://arxiv.org/html/2604.09409v1 |
| Q-DC-62 | Qi: cited figures not a measurement of this screen | the 94% precision and 87% recall above are Zhao et al.'s figures for the original HLPs on issue reports, not a measurement of this screen | arxiv.org_html_2609.37985v1 | https://arxiv.org/html/2609.37985v1 |
| Q-DC-63 | De Michele: no human baseline | The human PR data lacks file-level detail, precluding a human | arxiv.org_pdf_2610.27381 | https://arxiv.org/pdf/2610.27381 |
| Q-DC-64 | Li (AIDev): Codex, Claude Code attribute to humans | In contrast, OpenAI Codex and Claude Code attribute their contributions to human developers. | arxiv.org_html_2507.15003v1 | https://arxiv.org/html/2507.15003v1 |
| Q-DC-65 | Robbes: agents can leave no trace | it is very easy to configure the main coding agents not to leave traces in commits or PRs | arxiv.org_html_2601.18341v1 | https://arxiv.org/html/2601.18341v1 |
| Q-DC-66 | Stein: squash merges hide trailers | Squash merges may hide Co-Authored-By trailers. | arxiv.org_pdf_2603.23802v1 | https://arxiv.org/pdf/2603.23802v1 |
| Q-DC-67 | Robbes: squashed PR labelled whole | we are forced to label the entire merge commit as AI-assisted | arxiv.org_html_2601.18341v1 | https://arxiv.org/html/2601.18341v1 |
| Q-DC-68 | Stein: off-git AI use undetectable | The approach cannot detect AI use that leaves no trace in git history, such as copying from a web chat | arxiv.org_pdf_2603.23802v1 | https://arxiv.org/pdf/2603.23802v1 |
| Q-DC-69 | Sun: shared github-action bot account | and all actions operate under a shared github-action[bot] … account. This makes it difficult to attribute specific comments | arxiv.org_pdf_2508.18771v2 | https://arxiv.org/pdf/2508.18771v2 |
| Q-DC-70 | Gao: aliases not resolved | we did not resolve the alias issue | arxiv.org_pdf_2601.13754v1 | https://arxiv.org/pdf/2601.13754v1 |
| Q-DC-71 | He et al.: firm applies AI label | The firm applies the created-by-ai label, which may favor safer changes, so per-PR contrasts are correlational. | arxiv.org_html_2607.01904v2 | https://arxiv.org/html/2607.01904v2 |
| Q-DC-72 | Duma: silent approval indistinguishable | was not reviewed (e.g., it may have received a silent approval). … Nevertheless, we classify all PRs without comments as not reviewed, … as there is no empirical basis to distinguish between these cases. | arxiv.org_pdf_2605.02273v1 | https://arxiv.org/pdf/2605.02273v1 |
| Q-DC-73 | Duma: agent-authored review comments | 71.58% of review comments are authored by agents | arxiv.org_pdf_2605.02273v1 | https://arxiv.org/pdf/2605.02273v1 |
| Q-DC-74 | Sun: comment-addressed classifier accuracy | remains high, with an average of 91.5% overall | arxiv.org_pdf_2508.18771v2 | https://arxiv.org/pdf/2508.18771v2 |
| Q-DC-75 | Sun: annotator kappa by source | level actions, 0.734 for hunk-level actions, and 0.764 for | arxiv.org_pdf_2508.18771v2 | https://arxiv.org/pdf/2508.18771v2 |
| Q-DC-76 | Sun: 150 annotated comments | across 150 annotated comments | arxiv.org_pdf_2508.18771v2 | https://arxiv.org/pdf/2508.18771v2 |
| Q-DC-77 | Zhong: LLM labels vs manual | Comparing manual labels against LLM classifications yields Cohen's κ | arxiv.org_html_2603.15911v1 | https://arxiv.org/html/2603.15911v1 |
| Q-DC-78 | Ehsani: final kappa | resulting in a final Cohen's kappa of 0.91 across all 100 PRs | arxiv.org_html_2601.15195v1 | https://arxiv.org/html/2601.15195v1 |
| Q-DC-79 | Ehsani: duplicates and superseded | duplicate PRs are the most common pattern, affecting 142 PRs (23%) | arxiv.org_html_2601.15195v1 | https://arxiv.org/html/2601.15195v1 |
| Q-DC-80 | Ehsani: reviewer-level abandonment | Reviewer -level abandonment is the most frequent rejection pattern, accounting for 228 PRs (38%). | arxiv.org_html_2601.15195v1 | https://arxiv.org/html/2601.15195v1 |
| Q-DC-81 | Ehsani: inaccessible PRs | We note that 38 PRs were no longer accessible at the time of analysis | arxiv.org_html_2601.15195v1 | https://arxiv.org/html/2601.15195v1 |
| Q-DC-82 | METR 2025: screen recordings | We collect screen recordings as they work | metr.org_Early_2025_AI_Experienced_OS_Devs_Study_paper.pdf | https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf |
| Q-DC-83 | METR 2025: estimate vs measured | After study participation, developers estimate that allowing AI reduced completion time by 20%. Surprisingly, we find that allowing AI actually increases completion time by 19% | metr.org_Early_2025_AI_Experienced_OS_Devs_Study_paper.pdf | https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf |
| Q-DC-84 | METR note: judge validated on 34 labels | The LLM judge used to estimate human task completion time without AI is validated only on 34 ground truth labels | metr.org_notes_2026_02_17_exploratory_transcript_analysis_for_estimating_time_savings_from_coding_agents_ | https://metr.org/notes/2026-02-17-exploratory-transcript-analysis-for-estimating-time-savings-from-coding-agents/ |
| Q-DC-85 | METR note: within 2-3x | On average, the LLM judge's predictions fall within 2-3x of human estimates | metr.org_notes_2026_02_17_exploratory_transcript_analysis_for_estimating_time_savings_from_coding_agents_ | https://metr.org/notes/2026-02-17-exploratory-transcript-analysis-for-estimating-time-savings-from-coding-agents/ |
| Q-DC-86 | METR note: overestimates uplift | Since coding transcripts exclude tasks people do without AI, the time savings factor likely overestimates total AI-enabled uplift. | metr.org_notes_2026_02_17_exploratory_transcript_analysis_for_estimating_time_savings_from_coding_agents_ | https://metr.org/notes/2026-02-17-exploratory-transcript-analysis-for-estimating-time-savings-from-coding-agents/ |
| Q-DC-87 | Sergeyuk: telemetry and survey groups differ | 800 developers with a survey of 62 professionals | arxiv.org_pdf_2601.10258v1 | https://arxiv.org/pdf/2601.10258v1 |
| Q-DC-88 | Demirer: internal telemetry to date adoption | we combine public GitHub data with internal Microsoft telemetry to measure activity at each layer of the hierarchy | nber.org_system_files_working_papers_w35275_w35275.pdf | https://www.nber.org/system/files/working_papers/w35275/w35275.pdf |
| Q-DC-89 | He et al.: short-horizon proxies | Merge, revert, and follow-up-fix rates are short-horizon proxies that miss defects, incidents, and maintainability | arxiv.org_html_2607.01904v2 | https://arxiv.org/html/2607.01904v2 |
| Q-DC-90 | Kim, Kim & Koning: weekly self-reports | Our primary data source is a series of structured 'weekly progress | sites.insead.edu_facultyresearch_research_doc.cfm_did_75343 | https://sites.insead.edu/facultyresearch/research/doc.cfm?did=75343 |
| Q-DC-91 | Kim, Kim & Koning: tasks hand-coded | two independent human coders classify each | sites.insead.edu_facultyresearch_research_doc.cfm_did_75343 | https://sites.insead.edu/facultyresearch/research/doc.cfm?did=75343 |

## New primary sources

- Firouzi & Ghafari, "Persistent Human Feedback, LLMs, and Static Analyzers for Secure Code Generation and Vulnerability Detection", TU Clausthal, arXiv 2602.05868v1, 5 Feb 2026, https://arxiv.org/pdf/2602.05868v1
- Gong, Duan, Tao, Gong, Yuan & Huang, "How Well Do Large Language Models Serve as End-to-End Secure Code Agents for Python?", Beihang/Tsinghua, EASE 2025, arXiv 2408.10495 (v1 Aug 2024; v2 13 Jun 2025 used), https://arxiv.org/pdf/2408.10495v2
- Improta, Liguori & Cotroneo, "What is the Difference Between Me and You? Benchmarking the Quality Gap Between Human-Written and AI-Generated Code", arXiv 2609.12708v1, 11 Sep 2026, https://arxiv.org/pdf/2609.12708v1 (extends Cotroneo, Improta & Liguori, ISSRE 2025, arXiv 2508.21634v1, 29 Aug 2025, https://arxiv.org/pdf/2508.21634v1, fetched, not quoted)
- Higo, Kondo, Kondo & Kamei, "SZZBench: Controlled Git Histories with Explicit Oracles for Diagnosing SZZ Implementations", arXiv 2611.17669v1, 13 Nov 2026, https://arxiv.org/pdf/2611.17669v1
- Petrulio et al., "SZZ in the Time of Pull Requests", IEEE TSE, arXiv 2209.03311v1, 7 Sep 2022, https://arxiv.org/pdf/2209.03311v1
- Nam, Kim, Ryu & Baik, "ReDef: Do Code Language Models Truly Understand Code Changes for Just-in-Time Software Defect Prediction?", arXiv 2509.09192 (v1 Sep 2025; v2 2 Apr 2026 used), https://arxiv.org/pdf/2509.09192v2
- Zhou, Tran, Le-Cong et al., "Comparison of Static Application Security Testing Tools and Large Language Models for Repo-level Vulnerability Detection", arXiv 2407.16235v1, Jul 2024, https://arxiv.org/pdf/2407.16235v1
- Ahmed, Harzevili, Shin, Pham & Wang, "SecVulEval: Benchmarking LLMs for Real-World C/C++ Vulnerability Detection", York University, arXiv 2505.19828v1, 26 May 2025, https://arxiv.org/pdf/2505.19828v1
- Rahman, Khatoonabadi, Abdellatif & Shihab, "Automatic Detection of LLM-Generated Code: A Comparative Case Study of Contemporary Models Across Function and Class Granularities", arXiv 2409.01382 (v1 Sep 2024; v2 22 Dec 2025 used), https://arxiv.org/pdf/2409.01382v2
- Nirob, Ehsan, Rahman & Haque, "Whitespaces Don't Lie: Feature-Driven and Embedding-Based Approaches for Detecting Machine-Generated Code", arXiv 2601.19264v1, 27 Jan 2026, https://arxiv.org/pdf/2601.19264v1
- Stein, "How are AI agents used? Evidence from 177,000 MCP tools", UK AI Security Institute / Oxford, arXiv 2603.23802v1, 25 Mar 2026, https://arxiv.org/pdf/2603.23802v1

Fetched but not cited: arXiv 2606.14054 (student course repositories; disclosure vs attribution), 2602.09185 (AIDev short dataset paper).

## Unreachable

None. Every source was fetched and has a local text copy.

## Not covered

- JIT defect prediction evaluated on AI-written changes: searched three ways, not found. Only a vendor claim without figures (Repowise).
- Static-analysis warning precision on agent-written PRs vs human PRs in real repositories (C2): not found; only unvalidated tool output (He, Miller; Improta) or AI-only validation (Liu).
- Security-scanner or LLM-detector accuracy on **agent-written PRs in real projects**: not found; all AI-specific C3 evidence is on benchmark prompts with older models (GPT-4o, GPT-3.5/4).
- Measurement of review done in chat, in person or by voice (D1): not found in the MSR literature searched.
- E3 measured from CRM, calendar or product-analytics data: not found.
- Older classic static-analysis false-alarm studies (e.g., actionable-warning prediction) were not fetched; they concern human code only and P2's other workers or the C-part may cover them.
- SonarQube false-positive datasets (arXiv 2603.00821) and DeVAIC (2404.07548, tool authors' own claim on AI-generated Python) were seen in search results but not fetched or checked.
