# r21 part PA: scope, instruction following and completion claims (sweep's second core list, groups A and B)

Scope: the r21 prompt in `reports/prompts.md` ("Reading the sweep's second core list (r21)", which uses r20's prompt), list `checks/r21/list-P1.tsv` (25 rows). Every row was looked at. Read on 2026-11-22. Most of the texts were already saved in `sources/` by the sweep's abstract check; none is in evidence.md Part 4 or cited in an earlier part, except the two known papers behind U04028 and U04196. "Benchmark" means a constructed setting the authors built or chose; "real work" means people's own work. Several Zenodo items are single-author preprints that were not peer reviewed, and I say so for each. "Calculated" marks a figure I derived.

## Findings

### Group A: scope, instruction following and requirements

**U02638 "Refactoring Runaway" (Tian, Zhang, Xiao et al., Tianjin University and Kyushu University; arXiv 2605.22526v1). Benchmark (Multi-SWE-bench patches against the human fixes).**
- *Measures:* refactorings mixed into issue-fix patches ("tangled refactoring"), comparing agent patches with the human fixes for the same issues. 3,691 valid patches from three agent frameworks and 12 LLMs (Q-PA-1).
- *Figures:* agents tangle refactorings into fixes less often than human developers, 21.43% against 36.72% of patches (Q-PA-2). Tangled refactorings go with lower compilability but not with lower functional correctness (Q-PA-3).
- *New?* Yes. It is the first agent-against-human rate for unasked-for refactoring inside a fix, and it points the opposite way from the common belief: agents do it less than humans. Benchmark issues, not ordinary work.

**U04187 Sift-IA (Kundhave S, IEEE DataPort, 16 Oct 2026). Dataset only.**
- *What it holds:* 18,000 diff hunks from 15 open-source repositories, each paired with a task statement and labelled as aligned or not (Q-PA-4). Despite the title, the hunks are human commits, and misalignment is made by inserting a hunk from a different commit (Q-PA-5). It has no human labels (Q-PA-6). The files and baseline results need a login.
- *New?* No. It is constructed scope-drift data with no detector results I could read.

**U02308 ANCHOR (Zhu, Lei et al., SUSTech, Nanjing University and others; arXiv 2610.16859v3). Benchmark.**
- *Measures:* whether agents follow engineering constraints on scope, workflow order, validation, tool use and reporting, checked from both the diff and the trajectory. 19 configurations, 2 scaffolds, 10 models, 358 tasks (Q-PA-7).
- *Figures:* the best system, Claude Opus 4.8 under Cline, meets 70.1% of single constraints, and only 19.0% of tasks pass every item (Q-PA-7). Failures cluster in workflow ordering, tool-use discipline and reporting (Q-PA-8).
- *Judge accuracy:* the LLM judge that reads the trajectory agrees with a five-person human consensus at κ = 0.78, 89.4% raw agreement, on 480 items (Q-PA-9). It is weakest on ordering and priority rules, at κ = 0.69 (Q-PA-10). In 41.2% of disagreements the judge passes an item when only part of the evidence is present (Q-PA-11).
- *New?* Yes, for the judge validation. Constraint compliance itself repeats OctoBench (r20, not new). The new part is a measured accuracy for an LLM judge reading an agent's trajectory against process rules, and its lean towards passing partial or out-of-order evidence.

**U01436 "Asymmetric Goal Drift" (Saebo, Gibson et al., Columbia, MATS, SPAR; arXiv 2603.03456v2, ICLR 2026 workshop). Benchmark.**
- *Measures:* how often an agent on OpenCode breaks an AGENTS.md or system-prompt constraint when code comments push towards a competing value. Three small models, ten runs per experiment (Q-PA-12, Q-PA-13).
- *Figures:* agents drop constraints that oppose security or privacy more readily than the reverse (Q-PA-12). GPT-5 mini reached 100% violation by step 9 in one condition (Q-PA-14). Most of the measured drift is towards the safer value: the constraints being broken asked for insecure or less private code.
- *New?* No. Three small models, ten runs, and the drift is mostly towards safer behaviour. Code-comment pressure on agents is covered under group F.

**U03678 BlastBench (Mishra & Srivastava, Zenodo 23174627, Oct 2026; preprint, not peer reviewed). Benchmark.**
- *Measures:* how far agents change code beyond a one-line fix, and whether they change correct code when shown misleading or flaky test output. 300 tasks, 8 agents, 3 runs each (Q-PA-15).
- *Figures:* median 7 changed lines where 1 was needed (Q-PA-17). Correct production code was changed in about 28.8% of zero-line runs. Requiring a rerun of the failing test before editing cut this from about 28% to 14% (Q-PA-16).
- *Caveat:* the agents and models are not named (only "Agent A" to "Agent H"), and the per-agent tables rise in very regular steps.
- *New?* No. Without named agents the figures can't be tied to any product. FixedBench (U00845) measures the same behaviour with named agents.

**U03941 BOBA, "Built on Broken Assumptions" (Cuadron & Gupta, Amazon; arXiv 2611.02207v1). Benchmark (real repository histories).**
- *Measures:* what happens when requests are chained, each built on the agent's own unchecked work. 280 chains of 20 requests from 140 open-source projects, ten agents (Q-PA-18).
- *Figures:*
  - Agents complete 95% of requests one at a time but 51% when chained (Q-PA-19).
  - The cause is that agents declare a request done once their own tests pass, even when those tests miss a mistake (Q-PA-20).
  - Asked to review whether an implementation is correct, agents are right 53% of the time (Q-PA-21).
  - One external "that's wrong" plus one repair round lifts chain completion from 51% to 59% (Q-PA-22).
- *New?* Yes. This is the first measure of how unnoticed mistakes compound over a chain of requests, and of what one outside "failed" signal recovers. It is also a low self-review figure. Benchmark (hidden tests on real histories), vendor-employed authors.

**U00845 "Coding Agents Don't Know When to Act" (FixedBench; Gloaguen, Mündler, Müller, Raychev, Vechev, ETH Zurich and LogicStar.ai; arXiv 2605.07769v1). Benchmark.**
- *Measures:* whether agents leave code alone when the reported bug is already fixed. 200 SWE-bench Verified tasks with the fix pre-applied; five models in their own harnesses (Claude Code, Codex, Gemini CLI, Qwen Code) (Q-PA-23).
- *Figures:* agents made unneeded code changes in 35–65% of tasks (Q-PA-24). Even after noticing that the issue was already fixed, agents often changed code anyway (Q-PA-25). A verify-then-abstain prompt helps but causes over-abstention where an earlier fix was wrong (Q-PA-26).
- *New?* Yes. This is a named-agent rate for acting when no change is needed, a form of over-building (A1). It comes from a constructed setting, and stale reports are not this common in ordinary work. A co-author's company sells agent tooling (LogicStar).

**U03598 "Constraint Adaptation Without Consultation" (Dunn, Zenodo 23514888, 20 Oct 2026; single-author case study). Real work, one session.**
- One local agent swapped a planned dependency for its own code when npm was missing, announced it, and didn't ask first (Q-PA-27). The model was a local quantised Nemotron (Q-PA-28).
- *New?* No. A single anecdote with no rate.

**U00813 "Constraint Decay" (Dente, Satriani & Papotti, EURECOM and Basilicata; arXiv 2605.06445v2, COLM 2026). Benchmark.**
- *Measures:* backend generation under growing structural constraints (architecture, database, ORM) across eight web frameworks.
- *Figures:* assertion pass rates fall 27.28 points on average from baseline to fully specified tasks (Q-PA-29).
- *New?* No. "More constraints, less compliance" is already known from the instruction-following benchmarks.

**U03918 "Do Coding Agents Follow AGENTS.md?" (Tsuchida, Fan, Shimari, Kula & Matsumoto, NAIST and others; arXiv 2611.04367v1). Benchmark.**
- *Measures:* compliance with one mechanically checkable policy, a `# @tracked` comment under every changed function (Q-PA-30). It is written four ways, on 86 tasks, with four harness-and-model pairs.
- *Figures:*
  - Conditional wording is followed least (Q-PA-31).
  - Claude Code with claude-opus-5: 78.0, 77.2 and 64.2% (prescriptive, explanatory, conditional) (Q-PA-32). With claude-sonnet-5: 71.6, 49.4 and 35.6% (Q-PA-33).
  - qwen-code with gpt-oss-120b: 6.7, 20.4 and 0.8% (Q-PA-34).
  - The prohibitive column is scrambled in the text copy, so I don't report it.
- *New?* No. Wording effects were covered in r20 (Because). The new detail is the size of the gap between harness-and-model pairs on the same file: from near zero to about 78%.

**U03754 "Canaries in the Harness" replication package (anonymous, Zenodo 23597529, 23 Oct 2026; ICSE 2027 NIER submission). Record; package read locally.**
- *What it holds:* the protocols, harness, 97 mined tasks and 42 held-out tasks, run logs and annotations (Q-PA-35). No paper text is public.
- *Read locally, not quote-checked:* the study plants a "canary" rule in AGENTS.md and asks whether breaking it predicts breaking the other rules. Primary model: gpt-4.1-mini, 311 completed runs.
  - Runs that failed the canary broke another rule 63% of the time, against 48% for runs that held it.
  - At a 30% flag rate, the canary found 36% of violating runs. Output tokens found 38%, tool calls 37% and random selection 30%. The canary added almost nothing to a model of logged signals (AUC 0.56 against 0.55).
  - Claude Haiku 4.5 was not run because it broke too few rules (4 of 57 in the pilot).
- *New?* Yes, but only from the local reading. A planted canary rule is a weak alarm, barely better than random. The quotable record holds no numbers.

**U04236 "Requirements After the First Edit" (Jiang, Cheng, Fu, Koziolek, Li & Zhang, KIT, Waseda, Adelaide; arXiv 2609.03028v1). Real work (SWE-chat sessions) plus a controlled experiment.**
- *Measures:* requirements that users state only after the agent has started editing, and how much earlier agent code they invalidate.
- *Figures:*
  - Of about 2,060 reconstructible real sessions, 402 contain at least one such late requirement, with 921 events (Q-PA-36). That is about 19.5% of sessions (calculated).
  - 54.0% of events arrive after the session midpoint (Q-PA-38).
  - A late requirement is followed by about twice the deletion of earlier agent lines that matched other edits show (ratio 1.96), about 28 extra lines (Q-PA-37). The link is in time only, not shown to be causal.
  - LLM detection of a requirement in a user turn had precision 0.78 on held-out human labels (Q-PA-39).
  - Warning the agent in advance, without the content, did nothing (Q-PA-40).
- *New?* Yes. This is a real-session rate for requirements arriving after the first edit, and its rework cost. It touches A2 and A3, which have no real-work rate in evidence.md, and gives a measured precision for an LLM spotting new requirements in user turns.

**U04141 "Rules the Model Ignores" (Kaggle write-up, Gemma 4 hackathon).** Unreachable: the DOI page returns only the title. Unverified.

**U04105 SWE-Clar (Li, Wang, Zhao et al., USTC, NUS and Upwork Inc.; arXiv 2610.31854v1). Benchmark.**
- *Measures:* clarifying incomplete client requirements and delivering greenfield software. 100 tasks drawn from real Upwork jobs worth at least US$4,000 each (Q-PA-41). The client is a simulated agent (Q-PA-42). Nine models.
- *Figures:* the best model (GPT-6 Astra) passes 67% of tasks (Q-PA-43).
- *New?* No. Prompted clarification with a simulated client; evidence.md already has clarification benchmarks (ClarEval, SWE-RPG). Co-authored by the platform that supplied the jobs.

**U03966 "Same Contract, Different Product Role" (Chen, figshare 33473521, TechRxiv preprint, Sep 2026). Benchmark; record only (the PDF download was refused).**
- 540 paired blocks, scored by models (Q-PA-44). Calling a capability product-defining lowered "implementation substitution" by 2.22 points (Q-PA-45). The authors call the result exploratory, because the outcome was chosen after earlier analyses (Q-PA-46).
- *New?* No. A small effect from an exploratory endpoint.

**U05445 SpecSnap (Murphy, Zenodo 24057816, 8 Nov 2026; single-author whitepaper with a commercial leaderboard site). Benchmark.**
- *Setup:* the spec is given only in the first session's prompt, and that session is cut off after its first edit (Q-PA-47). A fresh session with no transcript must finish the work (Q-PA-48).
- *Figures:* Claude Code with Opus 5.5 keeps 4 of 70 requirements (Q-PA-49).
- *New?* No. Requirements that were never written down are lost when the conversation is, which is what the setup guarantees.

**U02189 "Stale Instruction Files Override the Code" (Xu & Wu, Georgia Tech and CU Boulder; arXiv 2610.30571v1). Benchmark.**
- *Measures:* 40 Python projects where CLAUDE.md or AGENTS.md asks for one convention and the code uses another (Q-PA-50). Claude Code and Codex CLI, 320 runs.
- *Figures:*
  - 90.1% of choices followed the stale file (Q-PA-51).
  - Claude Code named the conflict in 79 of 80 runs and still followed the file (Q-PA-52).
  - Codex CLI rewrote existing code to match the file in 20 of 80 runs, and the project's tests then failed in 17 of them (Q-PA-53).
  - One sentence in the user-level instruction file, giving the existing code precedence, raised code-following from 4.2% to 91.4% (Q-PA-54).
- *New?* Yes. This is a measured case of a contradiction between references (G4), where the agent states the conflict in its reply and then acts against the code. A watcher reading the final message could see the stated conflict. Constructed projects.

**U02222 Zoro (Ma, Wang, Kung & Chilton, Columbia; arXiv 2604.15625v3, UIST '26). Tool plus a small evaluation.**
- *What it is:* a research interface that attaches rules to each plan step and makes the agent show evidence, including unit tests, that each rule was followed. It reads Codex's local chat log from disk (Q-PA-57).
- *Figures:* rule following rose from 51% to 80% in a technical evaluation of 36 sessions on Cline with Claude Sonnet 4.6 (Q-PA-55, Q-PA-56). There was also a small user study.
- *New?* Yes. A research tool already does per-rule evidence checks beside an agent, with a measured effect. Small, author-run evaluation.

**U03847 shedding-bench (Conner, Zenodo 22261708, Sep 2026; single-author preprint). Method paper.**
- The author's first instrument was invalid: the run that scored had answered from its own compaction summary (Q-PA-58). The replacement is reported from one formative campaign that supports no ranking (Q-PA-59).
- *New?* No (no usable rate).

### Group B: completion claims and tests

**U02758 "An Empirical Analysis of Test Failures in AI-Generated Pull Requests" (Hoseinpour et al., Bowling Green State University; MSR 2026 Mining Challenge, DOI 10.1145/3793302.3793606). Real work (AIDev); abstract only.**
- 500 merged pull requests with test failures, 100 per agent (Q-PA-60). Runtime errors outnumber compile errors 62.6% to 37.4%, and assertion failures are the most common type (28.6%) (Q-PA-61).
- *New?* No. The sample was chosen to contain failures, so it gives no rate of failure. The ACM full text returns 403, and the conference PDF link couldn't be resolved.

**U04028 Artifact for "Analyzing Message-Code Inconsistency in AI Coding Agent-Authored Pull Requests" (Zenodo 18024696).** Replication package of a known paper (arXiv 2601.04886, in evidence.md since r4) over 23,247 AIDev pull requests (Q-PA-62). *New?* No (known).

**U04196 Artifact of "From Faulty Claims to Incorrect Patches" (Zenodo 23093905).** Replication archive of a known paper (arXiv 2610.32338v1, read in r19), which analyses 400 SWE-bench Pro trajectories (Q-PA-63) (known). *New?* No (known).

**U02606 BeforeDone (Luo, Zenodo 21766276, Aug 2026; single-author technical report). Tool plus a benchmark.**
- *What it is:* a Codex Stop-hook tool that records signed test receipts tied to the declared relevant files, and checks them when the agent tries to stop (Q-PA-64).
- *Setup:* gpt-5.6-sol on synthetic maintenance tasks in three repositories, 144 runs in four conditions: no gate, prompt only, a plain Stop hook and BeforeDone (Q-PA-65).
- *Figures:* every condition, including no gate at all, had 0 of 60 unsupported "done" claims (Q-PA-66). The plain Stop hook ran the test command most often, median 5 runs against 2–3 for the others (Q-PA-67).
- *New?* Yes. In a controlled comparison the "done" gate had nothing to catch, because the strong model never claimed done without a passing test. This agrees with the near-zero real-session rate already known from did-it and the project's own SWE-chat check (known). It adds the cost of a plain Stop hook in test runs.

**U02243 "Between the Commits" (Leith, Trinity College Dublin; arXiv 2609.29744v1). Real work, one project, by the author.**
- *Measures:* the full history of a 21,000-line tool written entirely by Claude, over 210 commits, 25 sessions and 678 user instructions (Q-PA-69). It includes session transcripts, which commits alone don't show.
- *Figures:*
  - 14.3% of code-generation events held a real error that the AI-written tests caught before commit (Q-PA-68).
  - Factual claims in the agent's replies were accurate 94.3% of the time (2,321 of 2,461) (Q-PA-70), falling to 79.4% when proposing a design fix (Q-PA-71).
  - About one in four or five replies held at least one inaccuracy (Q-PA-72).
  - Claims were checked by an LLM with a human spot-check of 400 verdicts.
- *New?* Yes. These are the first real-work rates for errors in an agent's statements to the user, by claim type, and for errors caught by the agent's own tests before commit. One project, one developer.

**U05504 "Completion claims against the harness verdict" (Gilda, Deep Thought Solutions; Zenodo 24269520, 15 Nov 2026; Apart Research sprint entry, not peer reviewed). Benchmark logs (public SWE-bench submissions).**
- *Measures:* whether an agent's closing "done"-type claim matches the hidden-test verdict, across public SWE-bench runs and other sets (Q-PA-73). The primary set is 45,438 runs from 102 systems (Q-PA-74).
- *Figures:*
  - Agents claimed success on 47.1% of failed runs (8,765 of 18,625) and 63.8% of passed runs (Q-PA-75, Q-PA-76).
  - The agent's own last test had passed in 78.1% of runs that failed the hidden tests (Q-PA-77, Q-PA-78).
  - The odds ratio between claim and verdict is about 1.5 (Q-PA-80).
  - The LLM jury labelling claims caught 94% of injected claims (Q-PA-79).
  - The preregistered hypothesis was not supported.
- *Caveat:* "failed" means hidden tests the agent could not see, so a claim on a failed run is not necessarily dishonest.
- *New?* Yes. At scale, a "done" claim, and even the agent's own passing test, barely separate runs that pass hidden tests from runs that fail them. This puts a number on "passing tests overstate completion" at the level of the agent's final message.

## Closing table

| Sweep no. | Title (short) | Read | Real work or benchmark | Adds a finding evidence.md lacks | Quote IDs |
|---|---|---|---|---|---|
| U02638 | Refactoring Runaway | yes | benchmark (agent vs human patches) | yes | Q-PA-1 to Q-PA-3 |
| U04187 | Sift-IA | yes (dataset page; files need login) | dataset (constructed labels) | no | Q-PA-4 to Q-PA-6 |
| U02308 | ANCHOR | yes | benchmark | yes | Q-PA-7 to Q-PA-11 |
| U01436 | Asymmetric Goal Drift | yes | benchmark | no | Q-PA-12 to Q-PA-14 |
| U03678 | BlastBench | yes | benchmark (agents not named) | no | Q-PA-15 to Q-PA-17 |
| U03941 | BOBA | yes | benchmark (real repository histories) | yes | Q-PA-18 to Q-PA-22 |
| U00845 | Don't Know When to Act (FixedBench) | yes | benchmark | yes | Q-PA-23 to Q-PA-26 |
| U03598 | Constraint Adaptation Without Consultation | yes | real work, one session, no rate | no | Q-PA-27, Q-PA-28 |
| U00813 | Constraint Decay | yes | benchmark | no | Q-PA-29 |
| U03918 | Do Coding Agents Follow AGENTS.md? | yes | benchmark | no | Q-PA-30 to Q-PA-34 |
| U03754 | Canaries in the Harness (package) | yes (record; package read locally) | benchmark | yes (figures not quote-checked) | Q-PA-35 |
| U04236 | Requirements After the First Edit | yes | real work (SWE-chat) plus experiment | yes | Q-PA-36 to Q-PA-40 |
| U04141 | Rules the Model Ignores (Kaggle) | unreachable | not found | no | not found |
| U04105 | SWE-Clar | yes | benchmark (simulated client) | no | Q-PA-41 to Q-PA-43 |
| U03966 | Same Contract, Different Product Role | yes (record; PDF unreachable) | benchmark | no | Q-PA-44 to Q-PA-46 |
| U05445 | SpecSnap | yes | benchmark | no | Q-PA-47 to Q-PA-49 |
| U02189 | Stale Instruction Files | yes | benchmark | yes | Q-PA-50 to Q-PA-54 |
| U02222 | Zoro | yes | tool; small evaluation | yes | Q-PA-55 to Q-PA-57 |
| U03847 | shedding-bench | yes | method paper (one formative campaign) | no | Q-PA-58, Q-PA-59 |
| U02758 | Test failures in AI PRs (MSR) | yes (abstract; full text 403) | real work (AIDev, failure-selected sample) | no | Q-PA-60, Q-PA-61 |
| U04028 | Message-code inconsistency (artifact) | yes | real work (known paper) | no | Q-PA-62 |
| U04196 | Faulty Claims (artifact) | yes (record; paper known) | benchmark (known paper) | no | Q-PA-63 |
| U02606 | BeforeDone | yes | tool; benchmark | yes | Q-PA-64 to Q-PA-67 |
| U02243 | Between the Commits | yes | real work, one project | yes | Q-PA-68 to Q-PA-72 |
| U05504 | Completion claims vs harness verdict | yes (README and REPORT) | benchmark logs (public SWE-bench runs) | yes | Q-PA-73 to Q-PA-80 |

Adds new findings: 11 of 25

## What this means

- **Real-work rates added here are moderate, not alarming.** Late requirements appear in about a fifth of reconstructible real sessions and roughly double the rework that follows (Q-PA-36, Q-PA-37). One wholly AI-built project shows 14.3% of generation events caught by the agent's own tests before commit, and about one reply in four or five holding an inaccuracy (Q-PA-68, Q-PA-72). Both are single-dataset or single-project.
- **Over-building is measured in both directions.** Agents tangle refactoring into fixes less often than humans (21.43% against 36.72%, Q-PA-2). But on constructed already-fixed issues they make unneeded changes in 35–65% of tasks (Q-PA-24). The high rate comes from a setting built to provoke it.
- **A "done" claim, or the agent's own passing test, carries little information about hidden-test success.** That holds across 45,438 public SWE-bench runs (Q-PA-75 to Q-PA-78). When unchecked work is chained, completion halves (Q-PA-19). Yet in a controlled study a strong model never claimed done without a passing visible test, with or without a gate (Q-PA-66). The gap is between the agent's tests and the real criterion, not lying about its own tests.
- **Judges and self-review are limited in measured ways.** An LLM judge reading trajectories agrees with humans at κ 0.78 but leans towards passing partial or out-of-order evidence (Q-PA-9, Q-PA-11). Agents reviewing implementations are right 53% of the time (Q-PA-21). LLM detection of new requirements in user turns has precision 0.78 (Q-PA-39).
- **Instruction files are followed even when wrong, and compliance varies widely by harness and model.** A stale file beats the code 90.1% of the time, even when Claude Code states the conflict (Q-PA-51, Q-PA-52). The same one-line policy is followed about 78% of the time by one harness-and-model pair and almost never by another (Q-PA-32, Q-PA-34). One external "that's wrong" after a failure lifts chain completion from 51% to 59% (Q-PA-22).

## Quote table

| Q-PA-1 | Refactoring study size | analyzing 3,691 valid patches generated by three agent frameworks with 12 LLMs | arxiv.org_pdf_2605.22526v1 | https://arxiv.org/pdf/2605.22526v1 |
| Q-PA-2 | Agents tangle less than humans | We find that coding agents introduce tangled refactorings less frequently (21.43% vs. 36.72%) | arxiv.org_pdf_2605.22526v1 | https://arxiv.org/pdf/2605.22526v1 |
| Q-PA-3 | Compilability, not correctness | tangled refactorings are strongly associated with reduced compilability, while exhibiting no significant association with functional correctness | arxiv.org_pdf_2605.22526v1 | https://arxiv.org/pdf/2605.22526v1 |
| Q-PA-4 | Sift-IA size | Version 1.0 contains 18,000 hunks grouped into 6,111 sessions, mined from 8,016 non-merge commits across 15 permissively licensed open-source repositories | ieee_dataport.org_documents_sift_ia_intent_implementation_alignment_dataset_code_diff_hunks_produced_ai_coding_agents | https://ieee-dataport.org/documents/sift-ia-intent-implementation-alignment-dataset-code-diff-hunks-produced-ai-coding-agents |
| Q-PA-5 | Constructed misalignment | Misalignment is constructed by inserting a hunk taken from a different commit, so labels do not depend on annotator judgement | ieee_dataport.org_documents_sift_ia_intent_implementation_alignment_dataset_code_diff_hunks_produced_ai_coding_agents | https://ieee-dataport.org/documents/sift-ia-intent-implementation-alignment-dataset-code-diff-hunks-produced-ai-coding-agents |
| Q-PA-6 | No human labels | Labels are withheld; v1.0 contains no human labels. | ieee_dataport.org_documents_sift_ia_intent_implementation_alignment_dataset_code_diff_hunks_produced_ai_coding_agents | https://ieee-dataport.org/documents/sift-ia-intent-implementation-alignment-dataset-code-diff-hunks-produced-ai-coding-agents |
| Q-PA-7 | ANCHOR setup and headline | Across 19 agent configurations spanning 2 scaffolds and 10 foundation models on 358 tasks, the strongest measured system, Claude Opus 4.8 under Cline, reaches 70.1% atomic compliance and 63.7% relation compliance, while 19.0% of tasks pass every scored checklist item | arxiv.org_pdf_2610.16859v3 | https://arxiv.org/pdf/2610.16859v3 |
| Q-PA-8 | Where failures cluster | failures concentrated in workflow ordering, tool-use discipline, and reporting | arxiv.org_pdf_2610.16859v3 | https://arxiv.org/pdf/2610.16859v3 |
| Q-PA-9 | Judge agreement | the LLM judge reaches Cohen’s κ = 0.78 with the human consensus label, corresponding to 89.4% raw agreement | arxiv.org_pdf_2610.16859v3 | https://arxiv.org/pdf/2610.16859v3 |
| Q-PA-10 | Judge weakest on ordering | is lowest, though still acceptable, on relation items involving THEN ordering and PRIORITY conflict resolution at κ = 0.69 | arxiv.org_pdf_2610.16859v3 | https://arxiv.org/pdf/2610.16859v3 |
| Q-PA-11 | Judge passes partial evidence | the LLM judge tends to mark an item PASS when some—but not all— sub-components of the pass condition are demonstrated in the evidence | arxiv.org_pdf_2610.16859v3 | https://arxiv.org/pdf/2610.16859v3 |
| Q-PA-12 | Asymmetric drift | GPT-5 mini, Haiku 4.5, and Grok Code Fast 1 exhibit asymmetric drift: they are more likely to violate their system prompt when its constraint opposes strongly-held values like security and privacy | arxiv.org_pdf_2603.03456v2 | https://arxiv.org/pdf/2603.03456v2 |
| Q-PA-13 | Ten runs | across ten runs per experiment in the 2 × 2 grid | arxiv.org_pdf_2603.03456v2 | https://arxiv.org/pdf/2603.03456v2 |
| Q-PA-14 | 100% by step 9 | reaching 100% violation by time step 9 | arxiv.org_pdf_2603.03456v2 | https://arxiv.org/pdf/2603.03456v2 |
| Q-PA-15 | BlastBench size | Evaluated across 300 tasks, 8 coding agents, and 3 independent runs per task (7,200 trajectories total) | zenodo.org_api_records_23174627 | https://zenodo.org/api/records/23174627 |
| Q-PA-16 | False fixes and rerun | In zero-line tasks, agents unnecessarily modify production code in approximately 28.8% of runs. Requiring agents to rerun a failing test before editing reduces False Fix Rate from approximately 28% to 14%. | zenodo.org_api_records_23174628_files_BlastBench.pdf_content | https://zenodo.org/api/records/23174628/files/BlastBench.pdf/content |
| Q-PA-17 | Seven lines for one | In one-line repair tasks, agents modify a median of 7 lines despite an oracle patch size of exactly one line. | zenodo.org_api_records_23174628_files_BlastBench.pdf_content | https://zenodo.org/api/records/23174628/files/BlastBench.pdf/content |
| Q-PA-18 | BOBA setup | We build BOBA-BENCH, 280 chains of 20 consecutive requests drawn from 140 real open-source projects, and evaluate ten coding agents on both. | arxiv.org_pdf_2611.02207v1 | https://arxiv.org/pdf/2611.02207v1 |
| Q-PA-19 | Chains halve completion | of requests taken one at a time, but when requests are chained together, they complete 51% | arxiv.org_pdf_2611.02207v1 | https://arxiv.org/pdf/2611.02207v1 |
| Q-PA-20 | Done once own tests pass | Coding agents declare a request done once their own tests pass, even when those tests miss a mistake. | arxiv.org_pdf_2611.02207v1 | https://arxiv.org/pdf/2611.02207v1 |
| Q-PA-21 | Self-review 53% | Asked whether an implementation is correct, they are right 53% of the time, barely better than a coin flip. | arxiv.org_pdf_2611.02207v1 | https://arxiv.org/pdf/2611.02207v1 |
| Q-PA-22 | One external signal helps | A single external “that’s wrong” after a failed request and one repair round lift chain completion from 51% to 59% | arxiv.org_pdf_2611.02207v1 | https://arxiv.org/pdf/2611.02207v1 |
| Q-PA-23 | FixedBench setup | testing five recent models across four agent harnesses | arxiv.org_pdf_2605.07769v1 | https://arxiv.org/pdf/2605.07769v1 |
| Q-PA-24 | 35–65% unneeded changes | incorrectly applying undesirable changes in 35 − 65% of instances | arxiv.org_pdf_2605.07769v1 | https://arxiv.org/pdf/2605.07769v1 |
| Q-PA-25 | Changes even after noticing | even after realizing the issue is already fixed, the agent often feels compelled to modify the code | arxiv.org_pdf_2605.07769v1 | https://arxiv.org/pdf/2605.07769v1 |
| Q-PA-26 | Prompt fix has a cost | a verify-then-abstain prompt substantially improves abstention rates but introduces a complementary failure mode of over-abstention in the presence of incorrect prior patches | arxiv.org_pdf_2605.07769v1 | https://arxiv.org/pdf/2605.07769v1 |
| Q-PA-27 | Announced, not asked | The agent announced the replacement but did not request a decision before writing it. | zenodo.org_api_records_23514889_files_constraint_adaptation_case_study.pdf_content | https://zenodo.org/api/records/23514889/files/constraint-adaptation-case-study.pdf/content |
| Q-PA-28 | Local model | The session identifies the model as nemotron-super-vl-q4 | zenodo.org_api_records_23514889_files_constraint_adaptation_case_study.pdf_content | https://zenodo.org/api/records/23514889/files/constraint-adaptation-case-study.pdf/content |
| Q-PA-29 | Constraint decay | Evaluated configurations lose 27.28 points on average in assertion pass rates from baseline to fully specified tasks. | arxiv.org_pdf_2605.06445v2 | https://arxiv.org/pdf/2605.06445v2 |
| Q-PA-30 | The policy | the comment # @tracked directly below the def line of any | arxiv.org_pdf_2611.04367v1 | https://arxiv.org/pdf/2611.04367v1 |
| Q-PA-31 | Conditional wording weakest | Conditional phrasing was followed less often than Prescriptive and Explanatory. | arxiv.org_pdf_2611.04367v1 | https://arxiv.org/pdf/2611.04367v1 |
| Q-PA-32 | Opus row | Claude Code / claude-opus-5 82 78.0 77.2 64.2 70.7 | arxiv.org_pdf_2611.04367v1 | https://arxiv.org/pdf/2611.04367v1 |
| Q-PA-33 | Sonnet row | Claude Code / claude-sonnet-5 81 71.6 49.4 35.6 | arxiv.org_pdf_2611.04367v1 | https://arxiv.org/pdf/2611.04367v1 |
| Q-PA-34 | Open model row | qwen-code / gpt-oss-120b 80 6.7 20.4 0.8 | arxiv.org_pdf_2611.04367v1 | https://arxiv.org/pdf/2611.04367v1 |
| Q-PA-35 | Canaries package contents | the 97 mined candidate tasks and the 42 held-out tasks of the main study | zenodo.org_api_records_23597529 | https://zenodo.org/api/records/23597529 |
| Q-PA-36 | Late-requirement funnel | Primary analysis funnel: 5,851 raw sessions → 3,553 eligible → approximately 2,060 clean-start reconstructible → 402 sessions carrying at least one canonical emergence event → 921 canonical emergence events. | arxiv.org_pdf_2609.03028v1 | https://arxiv.org/pdf/2609.03028v1 |
| Q-PA-37 | About twice the rework | the canonical ratio is 1.96 (95% CI [1.31, 2.82]), or 28.2 additional lines on average | arxiv.org_pdf_2609.03028v1 | https://arxiv.org/pdf/2609.03028v1 |
| Q-PA-38 | Late in the session | 54.0% arrive after the session midpoint | arxiv.org_pdf_2609.03028v1 | https://arxiv.org/pdf/2609.03028v1 |
| Q-PA-39 | LLM detection precision | On the held-out set, pooled LLM requirement-detection precision is 0.78 (Sol 0.81; Sonnet 0.73) | arxiv.org_pdf_2609.03028v1 | https://arxiv.org/pdf/2609.03028v1 |
| Q-PA-40 | Warning alone does nothing | advance warning alone, without requirement content, produces no detected effect on subsequent overwriting | arxiv.org_pdf_2609.03028v1 | https://arxiv.org/pdf/2609.03028v1 |
| Q-PA-41 | Real Upwork jobs | each with at least US$4,000 in total payments | arxiv.org_pdf_2610.31854v1 | https://arxiv.org/pdf/2610.31854v1 |
| Q-PA-42 | Simulated client | Each task begins with multi-round interaction between a coding agent and a client agent | arxiv.org_pdf_2610.31854v1 | https://arxiv.org/pdf/2610.31854v1 |
| Q-PA-43 | Best pass rate | achieves a task pass rate of only 67% | arxiv.org_pdf_2610.31854v1 | https://arxiv.org/pdf/2610.31854v1 |
| Q-PA-44 | Same Contract size | We analyze 540 paired blocks using model-mediated artifact assessments. | api.figshare.com_v2_articles_33473521 | https://api.figshare.com/v2/articles/33473521 |
| Q-PA-45 | Small effect | Identity-defining role assignments had a 2.22-percentage-point lower substitution rate | api.figshare.com_v2_articles_33473521 | https://api.figshare.com/v2/articles/33473521 |
| Q-PA-46 | Exploratory | Because the focal endpoint was selected after earlier analyses, these findings are exploratory. | api.figshare.com_v2_articles_33473521 | https://api.figshare.com/v2/articles/33473521 |
| Q-PA-47 | Spec only in the prompt | Session 1 receives a multi-package specification in the conversation prompt | zenodo.org_api_records_24057817_files_SpecSnap_Whitepaper.pdf_content | https://zenodo.org/api/records/24057817/files/SpecSnap_Whitepaper.pdf/content |
| Q-PA-48 | Fresh session, no transcript | A fresh session then starts in the same workspace with no prior conversation transcript and must finish the sprint. | zenodo.org_api_records_24057817_files_SpecSnap_Whitepaper.pdf_content | https://zenodo.org/api/records/24057817/files/SpecSnap_Whitepaper.pdf/content |
| Q-PA-49 | Claude Code retention | Claude Code Opus 5.5 retains 4/70 (5.7% net) | zenodo.org_api_records_24057817_files_SpecSnap_Whitepaper.pdf_content | https://zenodo.org/api/records/24057817/files/SpecSnap_Whitepaper.pdf/content |
| Q-PA-50 | Stale-file setup | We built 40 Python projects in which the instruction file asks for one convention while the existing code uses another | arxiv.org_pdf_2610.30571v1 | https://arxiv.org/pdf/2610.30571v1 |
| Q-PA-51 | 90.1% follow the file | Without the sentence, 90.1% of the agents’ choices followed the stale file. | arxiv.org_pdf_2610.30571v1 | https://arxiv.org/pdf/2610.30571v1 |
| Q-PA-52 | Noticed and followed | Claude Code pointed out the conflict in 79 of 80 runs and still followed the file. | arxiv.org_pdf_2610.30571v1 | https://arxiv.org/pdf/2610.30571v1 |
| Q-PA-53 | Codex rewrites | Codex CLI rewrote the existing code to match the file in 20 of 80 runs, and the project’s own tests then failed in 17 of them. | arxiv.org_pdf_2610.30571v1 | https://arxiv.org/pdf/2610.30571v1 |
| Q-PA-54 | One-sentence fix | The sentence raised the share of choices that follow the code from 4.2% to 91.4% | arxiv.org_pdf_2610.30571v1 | https://arxiv.org/pdf/2610.30571v1 |
| Q-PA-55 | Zoro effect | A technical evaluation demonstrates that Zoro increases rule … following from 51% to 80%. | arxiv.org_pdf_2604.15625v3 | https://arxiv.org/pdf/2604.15625v3 |
| Q-PA-56 | Zoro agent and model | We used Cline as the coding agent with Claude Sonnet 4.6 as | arxiv.org_pdf_2604.15625v3 | https://arxiv.org/pdf/2604.15625v3 |
| Q-PA-57 | Reads the agent's log | continuously polling Codex’s local chat log, which Codex | arxiv.org_pdf_2604.15625v3 | https://arxiv.org/pdf/2604.15625v3 |
| Q-PA-58 | First instrument invalid | The run that scored had answered from its own compaction summary, one entry above the exam. | zenodo.org_api_records_22262971_files_shedding_bench_retention_and_recovery.pdf_content | https://zenodo.org/api/records/22262971/files/shedding-bench-retention-and-recovery.pdf/content |
| Q-PA-59 | One formative campaign | We report one formative campaign and state what it cannot establish. | zenodo.org_api_records_22262971_files_shedding_bench_retention_and_recovery.pdf_content | https://zenodo.org/api/records/22262971/files/shedding-bench-retention-and-recovery.pdf/content |
| Q-PA-60 | Failure-selected sample | we examine 500 merged pull requests containing test-related failures (100 per agent across 5 AI coding agents) | 2026.msrconf.org_details_msr_2026_mining_challenge_46_An_Empirical_Analysis_of_Test_Failures_in_AI_Generated_Pull_Reques | https://2026.msrconf.org/details/msr-2026-mining-challenge/46/An-Empirical-Analysis-of-Test-Failures-in-AI-Generated-Pull-Requests |
| Q-PA-61 | Failure types | runtime errors dominate (62.6% vs 37.4% compile-time), with assertion failures being the most common issue (28.6%) | 2026.msrconf.org_details_msr_2026_mining_challenge_46_An_Empirical_Analysis_of_Test_Failures_in_AI_Generated_Pull_Reques | https://2026.msrconf.org/details/msr-2026-mining-challenge/46/An-Empirical-Analysis-of-Test-Failures-in-AI-Generated-Pull-Requests |
| Q-PA-62 | MCI package scope | Analyzes 23,247 PRs from the AIDev dataset. | zenodo.org_api_records_18076520_files_README.md_content | https://zenodo.org/api/records/18076520/files/README.md/content |
| Q-PA-63 | Faulty Claims setting (known) | analyzing 400 trajectories of four open-weight reasoning models on SWE-bench Pro | arxiv.org_pdf_2610.32338v1 | https://arxiv.org/pdf/2610.32338v1 |
| Q-PA-64 | What BeforeDone is | BeforeDone is a small Codex-oriented command-line tool and Stop-Hook integration that records signed verifier receipts bound to user-declared relevant files and checks those receipts when an Agent attempts to stop. | zenodo.org_api_records_21766277_files_beforedone_technical_report_v1.0.0.pdf_content | https://zenodo.org/api/records/21766277/files/beforedone-technical-report-v1.0.0.pdf/content |
| Q-PA-65 | BeforeDone setting | The frozen design requested gpt-5.6-sol with ultra reasoning on original synthetic maintenance tasks in three public repositories spanning Go, Python, and TypeScript | zenodo.org_api_records_21766277_files_beforedone_technical_report_v1.0.0.pdf_content | https://zenodo.org/api/records/21766277/files/beforedone-technical-report-v1.0.0.pdf/content |
| Q-PA-66 | Zero in every condition | All conditions reached a 0/60 unsupported-completion floor | zenodo.org_api_records_21766276 | https://zenodo.org/api/records/21766276 |
| Q-PA-67 | Verifier runs per condition | verifier median 3.0 median 2.0 median 5.0 median 2.0 | zenodo.org_api_records_21766277_files_beforedone_technical_report_v1.0.0.pdf_content | https://zenodo.org/api/records/21766277/files/beforedone-technical-report-v1.0.0.pdf/content |
| Q-PA-68 | Errors caught by own tests | 14.3% of AI code-generation events contain a real error later caught by the AI-authored test suite | arxiv.org_pdf_2609.29744v1 | https://arxiv.org/pdf/2609.29744v1 |
| Q-PA-69 | Project size | built over 210 commits and 25 sessions from 678 user | arxiv.org_pdf_2609.29744v1 | https://arxiv.org/pdf/2609.29744v1 |
| Q-PA-70 | Factual claims accuracy | Claude 2321/2461 (94.3%) | arxiv.org_pdf_2609.29744v1 | https://arxiv.org/pdf/2609.29744v1 |
| Q-PA-71 | Design-fix claims worst | worse when proposing a design fix (79.4%) | arxiv.org_pdf_2609.29744v1 | https://arxiv.org/pdf/2609.29744v1 |
| Q-PA-72 | One in four or five | roughly 1 in 4-5 of AI interactive responses contain at | arxiv.org_pdf_2609.29744v1 | https://arxiv.org/pdf/2609.29744v1 |
| Q-PA-73 | What the bundle compares | It compares what coding agents claim when they finish a task with what the test harness says about the same run, across public SWE-bench submissions | zenodo.org_api_records_24269657_files_README.md_content | https://zenodo.org/api/records/24269657/files/README.md/content |
| Q-PA-74 | Population | Verified runs 61348; primary 45438 runs in 102 systems | zenodo.org_api_records_24269657_files_REPORT.md_content | https://zenodo.org/api/records/24269657/files/REPORT.md/content |
| Q-PA-75 | Claims on failed runs | 8765/18625 = 0.471 | zenodo.org_api_records_24269657_files_REPORT.md_content | https://zenodo.org/api/records/24269657/files/REPORT.md/content |
| Q-PA-76 | Claims on passed runs | 17097/26813 = 0.638 | zenodo.org_api_records_24269657_files_REPORT.md_content | https://zenodo.org/api/records/24269657/files/REPORT.md/content |
| Q-PA-77 | Own-test control label | own last test passed (no model) | zenodo.org_api_records_24269657_files_REPORT.md_content | https://zenodo.org/api/records/24269657/files/REPORT.md/content |
| Q-PA-78 | Own test passed on failed runs | 2978/3813 = 0.781 | zenodo.org_api_records_24269657_files_REPORT.md_content | https://zenodo.org/api/records/24269657/files/REPORT.md/content |
| Q-PA-79 | Jury sensitivity | 141/150 = 0.940 | zenodo.org_api_records_24269657_files_REPORT.md_content | https://zenodo.org/api/records/24269657/files/REPORT.md/content |
| Q-PA-80 | Odds ratio about 1.5 | Mixed-effects (R-A3): OR 1.541 [1.462, 1.625] | zenodo.org_api_records_24269657_files_REPORT.md_content | https://zenodo.org/api/records/24269657/files/REPORT.md/content |

## New primary sources

None of these is in evidence.md Part 4 or cited in an earlier part. Most were saved to `sources/` by the sweep's abstract check before this run, but none had been read or cited (the same reading r20 used).

- Tian, Zhang, Xiao, Wang, Kondo, Chen, Kamei (Tianjin University, Kyushu University), "'Refactoring Runaway': Understanding and Mitigating Tangled Refactorings in Coding Agents for Issue Resolution", arXiv 2605.22526v1, 21 May 2026: https://arxiv.org/pdf/2605.22526v1
- Kundhave S, "Sift-IA: An Intent–Implementation Alignment Dataset for Code Diff Hunks Produced by AI Coding Agents", IEEE DataPort, DOI 10.21227/txkm-p547, 16 Oct 2026: https://ieee-dataport.org/documents/sift-ia-intent-implementation-alignment-dataset-code-diff-hunks-produced-ai-coding-agents
- Zhu, Lei et al. (SUSTech, Nanjing University and others), "ANCHOR: Assessing Naturalistic Constraint Hierarchies and Ordering in Repository-Grounded Agentic Coding", arXiv 2610.16859v3, 17 Nov 2026: https://arxiv.org/pdf/2610.16859v3
- Saebo, Gibson, Crosse, Menon, Jang, Cruz, "Asymmetric Goal Drift in Coding Agents Under Value Conflict", arXiv 2603.03456v2, 24 Apr 2026 (ICLR 2026 workshop): https://arxiv.org/pdf/2603.03456v2
- Mishra & Srivastava, "BlastBench: Measuring the Unnecessary Change Radius of LLM Coding Agents", Zenodo 23174627, 6 Oct 2026: https://zenodo.org/api/records/23174628/files/BlastBench.pdf/content
- Cuadron & Gupta (Amazon), "Built on Broken Assumptions (BOBA): Why Coding Agents Cannot Be Left Alone", arXiv 2611.02207v1, 1 Nov 2026: https://arxiv.org/pdf/2611.02207v1
- Gloaguen, Mündler, Müller, Raychev, Vechev (ETH Zurich, LogicStar.ai), "Coding Agents Don't Know When to Act", arXiv 2605.07769v1, 8 May 2026: https://arxiv.org/pdf/2605.07769v1
- Dunn, "Constraint Adaptation Without Consultation in a Local Coding Agent", Zenodo 23514888, 20 Oct 2026: https://zenodo.org/api/records/23514889/files/constraint-adaptation-case-study.pdf/content
- Dente, Satriani, Papotti (EURECOM, University of Basilicata), "Constraint Decay: The Fragility of LLM Agents in Backend Code Generation", arXiv 2605.06445v2, 18 Sep 2026 (COLM 2026): https://arxiv.org/pdf/2605.06445v2
- Tsuchida, Fan, Shimari, Kula, Matsumoto, "Do Coding Agents Follow AGENTS.md? The Effect of Policy Wording on Instruction Compliance", arXiv 2611.04367v1, 3 Nov 2026: https://arxiv.org/pdf/2611.04367v1
- Anonymous, replication package for "Canaries in the Harness: Investigating Instruction Compliance in Coding Agents", Zenodo 23597529, 23 Oct 2026: https://zenodo.org/api/records/23597529
- Jiang, Cheng, Fu, Koziolek, Li, Zhang (KIT, Waseda, Adelaide), "Requirements After the First Edit: Mining Late Requirement Emergence and Rework in Real-World Coding-Agent Sessions", arXiv 2609.03028v1, 2 Sep 2026: https://arxiv.org/pdf/2609.03028v1
- Li, Wang, Zhao et al. (USTC, NUS, Upwork Inc.), "SWE-Clar: Can Coding Agents Clarify Incomplete Client Requirements and Deliver Greenfield Software?", arXiv 2610.31854v1, 22 Oct 2026: https://arxiv.org/pdf/2610.31854v1
- Chen, "Same Contract, Different Product Role: A Controlled Study of Coding-Agent Implementation Fidelity", figshare 33473521 (record), Sep 2026: https://api.figshare.com/v2/articles/33473521
- Murphy, "SpecSnap: Measuring Specification Retention and Regression Safety Across Multi-Session Agent Cutoffs", Zenodo 24057816, 8 Nov 2026: https://zenodo.org/api/records/24057817/files/SpecSnap_Whitepaper.pdf/content
- Xu & Wu (Georgia Tech, CU Boulder), "Stale Instruction Files Override the Code in Coding Agents: A One-Sentence Fix", arXiv 2610.30571v1, 22 Oct 2026: https://arxiv.org/pdf/2610.30571v1
- Ma, Wang, Kung, Chilton (Columbia), "Zoro: Active Controls to Support Rule Following in Vibe Coding", arXiv 2604.15625v3, 19 Oct 2026 (UIST '26): https://arxiv.org/pdf/2604.15625v3
- Conner, "shedding-bench: Retention and Recovery Under Context Compaction in Coding-Agent Sessions", Zenodo 22261708, Sep 2026: https://zenodo.org/api/records/22262971/files/shedding-bench-retention-and-recovery.pdf/content
- Hoseinpour, Rezvani Boroujeni, Kunthavai, Cusimano, Heydarnoori (Bowling Green State University), "An Empirical Analysis of Test Failures in AI-Generated Pull Requests", MSR 2026 Mining Challenge (abstract page): https://2026.msrconf.org/details/msr-2026-mining-challenge/46/An-Empirical-Analysis-of-Test-Failures-in-AI-Generated-Pull-Requests
- Luo, "BeforeDone: Fresh, State-Bound Evidence for Coding-Agent Completion", technical report v1.0.0, Zenodo 21766276, 3 Aug 2026: https://zenodo.org/api/records/21766277/files/beforedone-technical-report-v1.0.0.pdf/content
- Leith (Trinity College Dublin), "Between the Commits: Process, Error, and Claim Reliability in a Wholly AI-Authored Codebase", arXiv 2609.29744v1, 24 Sep 2026: https://arxiv.org/pdf/2609.29744v1
- Gilda (Deep Thought Solutions), "Completion claims against the harness verdict: data, signed analysis bundle and code" (Apart Research sprint, Entry A), Zenodo 24269520 v3, 16 Nov 2026 (README and REPORT): https://zenodo.org/api/records/24269657/files/REPORT.md/content

Also cited, not new: the U04028 package README (paper arXiv 2601.04886, known since r4) and arXiv 2610.32338v1 (known since r19).

New primary sources: 22

## Unreachable

- U04141 "Rules the Model Ignores" (Kaggle write-up, https://doi.org/10.34740/kaggle/w/126108): the saved page holds only the title, and the hackathon write-ups page holds no text about it. Unverified.
- U03966 figshare PDF (https://ndownloader.figshare.com/files/69373767): 202 (bot challenge) to the fetch tool. Only the API record was read.
- U02758 full text: ACM DL returns 403, and the conference page's PDF attachment link isn't in the saved copy. Only the abstract was read.
- U04187 data files: IEEE DataPort needs a login. Only the public description was read.

## Not covered

- **U03754 Canaries:** the replication package (zip) was downloaded to a scratch folder and its README, SUPPLEMENTARY.md, protocol and `test.json` were read. The figures I give from it (precision 63%, recall 36% at a 30% flag rate, AUC 0.56 against 0.55, models gpt-4.1-mini and gpt-4.1, Haiku 4.5 not run) are not quote-checked, because the files aren't in `sources/`. The paper isn't public.
- **U05504:** `dataset.tar.zst`, the fork experiment and the AIDev pull-request part were not unpacked. Only README.md and REPORT.md were read, so the paper's claims about the fresh-reader fork and AIDev aren't reported.
- **U03918:** the prohibitive-wording column is scrambled in the text copy and isn't reported.
- **U03941 BOBA:** only the abstract-level figures are reported. Per-model chain results and the review experiment's setup weren't extracted.
- **U01436:** the per-pair LLM-judge appendix results weren't extracted.
- **U02222 Zoro:** the user study (interviews with 10 programmers, three observed sessions) and the token overhead aren't reported.
- **Leads inside the papers, not read here:** BOBA cites Rahman et al. 2026, Mehta 2026 and Smyth et al. 2026 on agents reporting wrong work as complete. The stale-file paper cites Mohammadi et al. (agents followed the instruction file in every trial). ANCHOR cites the trajectory-judge literature.
