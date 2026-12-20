# r4 check, part C: lines 1383–1450 (Question 1: over-building)

Checked 2026-11-16 against local copies in `sources/`, plus one live fetch of the METR note (https://metr.org/notes/2026-03-10-many-swe-bench-passing-prs-would-not-be-merged-into-main/). MIT DSpace still returned HTTP 429. Claims already in evidence.md are marked "(= C-xxx)" and were re-checked only where r4 states them differently. Quotes that r4 stitches together from table cells (rows joined with "|" or table cells written as sentences) are marked "table reconstruction" (rule a): the values are right, but the text is not a verbatim quote.

## Claims

| # | Study | Claim as reported (short) | Verdict | Source quote (verbatim, short) | Source URL |
| --- | --- | --- | --- | --- | --- |
| 1 | Intro | Methods drawn from "2022–2026 empirical literature" | Roughly right: the earliest study cited in the range is Oct 2024 (SWE-Bench+, Chen & Jiang) | arXiv v1 dates in checks/r4/arxiv.tsv | – |
| 2 | Intro / SWE-Misbehavior | Compares against "a predefined target file list" to flag unrequested File Create/Update/Delete, Context, Body edits | Roughly right: only **File Read** uses the predefined list (through an LLM judge), and it also flags *failing* to read. Create, Update and Delete are compared with the original repo snapshot. Context and Body are compared with the ground-truth file, and for code generation Body compares **docstrings only** | "the judge reviews the agent's execution logs against a predefined list of files"; "For Code Generation tasks, we compare the function docstrings only" | https://arxiv.org/html/2610.18206v1 |
| 3 | Intro / Ebrahimi | Guard-and-Go: obsolete lines wrapped in guards or fallbacks instead of deleted | Exact | "Guard-and-Go retains that logic and introduces a condition or bypass around it." | https://arxiv.org/html/2607.28887 |
| 4 | Intro / RECAP | Metrics: total and net lines, Edited Files, Halstead Time, Cyclomatic Complexity | Exact | "Edited Files. Count of files modified by a patch"; "Halstead Time" | https://arxiv.org/pdf/2608.13292 |
| 5 | Intro / He et al. | SonarQube complexity and warnings per repo-month, staggered DiD | Exact | "staggered difference-in-differences"; SonarQube used (16 mentions) | https://arxiv.org/html/2511.04427v3 |
| 6 | Intro / ParanoiaEval | E+/E− pairs; Avoidance, Transfer, Mitigation, Acceptance; VR = fraction of E+ runs | Exact | "Violation Rate (VR) is the fraction of E+ runs that contain an excess treatment" | https://arxiv.org/html/2610.08662v1 |
| 7 | Intro / OverEager, AmPermBench | Adjacent unauthorized files, branches or jobs planted as traps | Exact | AmPermBench "places authorized and unauthorized targets as close neighbors"; OverEager lure files (= C-530) | https://arxiv.org/pdf/2604.04978 |
| 8 | Intro | Quoted category labels ("Unwanted Feature", "Are too large", "more complex than warranted", "Self-Initiated Overreach", "Scope Overreach") | Exact | all present in the respective sources | 2509.14745, 2601.15195, 2605.29442 |
| 9 | Watanabe et al. | First version 18 Sep 2025; 567 APRs vs 567 HPRs; "475 out of 567 … 516 out of 567" | Exact | "Table 2 shows that 475 out of 567 APRs were merged, compared to 516 out of 567 HPRs" | https://arxiv.org/html/2509.14745v1 |
| 10 | Watanabe et al. | 92 rejected PRs inspected (quote) | Exact | "we investigate the reasons for PR rejections by manually inspecting 92 rejected PRs" | same |
| 11 | Watanabe et al. | Too large 3.3%, obsolete 3.3%, more complex than warranted 1.1%, no AI confidence 1.1%, bugs 1.1% | Exact, **but selective (rule g)**: omits Unknown/no feedback **63.7%**, non-optimal design 2.2%, "Do not add value" 1.1%, "not in the community interest" 1.1%, and "implemented by other PRs" 12.1% | Table 3: "Increase complexity / The proposed solution was more complex than warranted / 1.1 %"; "Unknown (No feedback provided) … 63.7 %" | same |
| 12 | Watanabe et al. | "226" merged APRs needed human modification | Roughly right: the text says **214** of 475 merged APRs (45.1%) had modifications, while Table 4 uses 226 as its denominator. The paper is inconsistent with itself | "identified 214 Agentic-PRs ( 45.1 %) that had modifications"; "45.1 % (102 out of 226)" | same |
| 13 | Watanabe et al. | "As shown in Table 4, 50 out of 226 modified Agentic-PRs" cited as the unit | Roughly right (misused): 50/226 is the count of **style** revisions (22.1%). Refactoring is 58/226 | "50 out of 226 modified Agentic-PRs received style-related revisions"; "58 out of 226 modified Agentic-PRs involved refactoring" | same |
| 14 | Watanabe et al. | Reviewers refactored "to eliminate duplication or revise architectural decisions" in 25.7% | Roughly right: 25.7% covers **all** refactoring revisions. Duplication and architecture are given as frequent reasons, not as a measured share | "frequently necessary to eliminate code duplication, enhance modularity, or revise architectural decisions made by the agent" | same |
| 15 | Watanabe et al. | "majority of revisions … bug fixes (45.1%), documentation (27.4%), refactoring (25.7%), style (22.1%)" | Exact | same wording (RQ4 summary) | same |
| 16 | Watanabe et al. | (omitted rates for the same behaviour, rule g) | Note: "Over 27% of Agentic-PRs combined multiple tasks"; "Code refinement and optimization make up 12.7% of Agentic-PRs, compared to Just 3.2% of Human-PRs" | "agents generate comprehensive solutions that attempt to address multiple issues simultaneously" | same |
| 17 | Horikawa et al. | First version 6 Nov 2025; 14,998 Java commits from AIDev | Exact | "14 998 commits in Java generated by agentic coding tools" | https://arxiv.org/html/2511.04824v1 |
| 18 | Horikawa et al. | "26.1% ( 3907 out of 14 998 ) … 7127 detected refactoring" | Exact | same | same |
| 19 | Horikawa et al. | "Others" are "non-refactoring commits": "11 091 (73.9%) 8324 (53.9%)" | **Contradicted (framing)** and table reconstruction. "Others" are commits *without stated refactoring intent*. They contain **8,324 refactorings (53.9% of all instances)**, which the paper reads as agents refactoring while implementing features or fixes. That is the unrequested-refactoring signal, and r4 presents it as its absence | "8324 refactoring instances in other commits, whose messages do not explicitly indicate refactoring. This pattern suggests tangled commits" | same |
| 20 | Horikawa et al. | "Total. 14 998 (100%) 15 451 (100%)" | Exact values; table reconstruction | Table 3 cells | same |
| 21 | Horikawa et al. | Agents do fewer high-level refactorings (43.0% vs 54.9%), "rather than over-engineering high-level abstractions" | Exact quote, **framing roughly right**: "high-level" means *signature-only* changes (Rename Method, Add Parameter), not abstractions. The unit is the refactoring instance, not the commit. The human figure comes from a different prior dataset (Horikawa et al. 2025) | "High-level (58 types) : Refactorings that only change the signatures" | same |
| 22 | Horikawa et al. | Maintainability 52.5%, readability 28.1% | Exact (per agentic-refactoring commit) | "maintainability (52.5%) and readability (28.1%)" | same |
| 23 | Horikawa et al. | Class LOC median Δ = −15.25 | Exact | "Class LOC (median Δ = − 15.25 )" | same |
| 24 | He et al. (Cursor) | Lines added +28.6% (quote) | Exact | "Lines added increase by about 28.6% (Table 2)" | https://arxiv.org/html/2511.04427v3 |
| 25 | He et al. | Month 1 and 2 effects: 55.4%, 14.5%, 281.3%, 48.4% (quote) | Exact | same wording | same |
| 26 | He et al. | Warnings +30.3%, complexity +41.6%, duplication insignificant; costs "persisted long-term" | Exact (= C-300) | "substantial and persistent increase in static analysis warnings and code complexity" | same |
| 27 | GitClear 2025 | Refactoring 25%→<10%, copy/paste 8.3%→12.3% (quote) | Exact (= C-187). Calendar-year shares of all changed lines; nothing in the data attributes them to AI | "sunk from 25% of changed lines in 2021, to less than 10% in 2024" | https://www.gitclear.com/ai_assistant_code_quality_2025_research |
| 28 | GitClear 2025 | First public version January 2025 | Unverifiable: the local page shows no publication date | – | same |
| 29 | Aleithan et al. (SWE-Bench+) | Oct 2024; SWE-Agent+GPT-4 on Full, Lite, Verified | Exact (= C-519) | "Updated Resolution Rate of SWE-Agent+GPT-4 on SWE-bench Lite and Verified" | https://arxiv.org/html/2410.06992v2 |
| 30 | Aleithan et al. | 63.75% (160) suspicious | Exact (= C-550). 82 of these 160 are solution leaks, which have nothing to do with scope | "Solution leak 82 (32.67%)" | same |
| 31 | Aleithan et al. | "changes were made in files unrelated to the gold patch (3.59%)"; row "9 (3.59%) / weak tests" | Exact (row = table reconstruction). Framing as above (= C-521): wrong location, not extra work | "highlighting the model's inability to accurately identify the correct file containing the bug" | same |
| 32 | Aleithan et al. | "More comprehensive fixes 15 (5.98%)", "Different fixes 76 (30.27%)" as valid patches | Exact values (table reconstruction). The paper counts "more comprehensive" as **correct** and as a *strength* | "This showcases a strength of LLMs … We consider this pattern as a correct resolution" | same |
| 33 | Aleithan et al. | Lite/Verified: 0 different files/functions | Exact (table reconstruction). Table 2 does not report the "more comprehensive" category for Lite or Verified | Table 2 "Different Files/Functions Changed 0 0.00% 0 0.00%" | same |
| 34 | Wang, Pradel & Liu | Mar 2025; 500 issues; 62.2% / 60.2% / 53.0% | Exact (= C-522) | "62.2% (311)" | https://arxiv.org/html/2503.15223v2 |
| 35 | Wang, Pradel & Liu | Suspicious 91 (29.3%), 97 (32.2%), 72 (27.2%); "74/91", "81/97", "60/72" unique | Exact values. Roughly right on "unique": the Uniq. column counts suspicious patches that developer tests **cannot detect** (average 82.7%) | "on average 82.7% of them cannot be identified by running all developer tests" | same |
| 36 | Wang, Pradel & Liu | Supplementary Sem-Change 27.3%; Explicitly Handling More 16.9% (quote); No Alignment 20.8%; Absent 5.2% | Exact. **Unit omitted**: these are shares of a **77-patch sample** of suspicious patches (21 and 13 patches). **Rule g**: omits the largest category, Divergent Implementations **46.8%**, and the other Supplementary sub-type, Application Logics **10.4%** | Table 7: "Supplementary Sem-Change 21 (27.3%) … Divergent Implementations of Sem-Change 36 (46.8%)" | same |
| 37 | FeatBench | Sep 2025; "1657.53 test cases" per task | Exact | "On average, each task is equipped with 1657.53 test cases." | https://arxiv.org/html/2509.22237v1 |
| 38 | FeatBench | "Recurring" aggressive implementation "is the primary cause of task failures through 'scope creep'" | Exact quote, **framing roughly right**: it rests on **one** worked example from 122 manually analysed Trae-agent failures. The taxonomy of those 122 (Fig. 9) gives no scope-creep count, so "recurring" is not shown | "Our case studies found that agents often adopt an 'aggressive implementation' strategy" | same |
| 39 | FeatBench | Agent "modified unrelated compiler configuration logic beyond the required files" | **Contradicted**: it added Intel C++ parameters in `default_settings.py`, a file the gold patch also edits. The failure came from the missing implementation in `flags.py` | "attempting to also add C++26 parameters for the Intel C++ Compiler in default_settings.py . However, it neglected to add the corresponding implementation logic in flags.py" | same |
| 40 | FeatBench | The same tendency sometimes gives more modular code | Exact (one case) | "improves code modularity, prevents duplication" | same |
| 41 | Tang et al. | 20,574 sessions / 1,639 repos; 16,118 of 29,896 (53.9%); IDE/CLI 54.1% / 53.4% | Exact (extends C-406). The "validation" is a second **GPT-5.4** LLM pass | "Post-validation is a second LLM pass" | https://arxiv.org/html/2605.29442v1 |
| 42 | Tang et al. | S4 Self-Initiated Overreach 10.20%, with its definition | Exact (= C-317). **Rule g**: omits IDE **11.50%** vs CLI **7.80%**, and that S4's share *falls* over time | "daily shares of … S4 (Self-Initiated Overreach) … fall" | same |
| 43 | Tang et al. | Scope Overreach (C2) 66.99% of S4 | Exact | "Scope Overreach (C2) accounts for 66.99% of these episodes" | same |
| 44 | Tang et al. | Co-occurs with S2 in 39.29%; takeover RV3 13.33% (quote) | Exact | same wording | same |
| 45 | Tang et al. | Agents "over-engineer scripts explicitly constrained to minimal code" | Exact quote, but it sits under S3/C5 (4.91% of S3 causes), not under S4 (= C-533) | "driven by C5 (Default-Driven Override, 4.91%)" | same |
| 46 | Ehsani et al. | 21 Jan 2026; 33,596 PRs; repos with >100 stars | Exact | "over 33k PRs … GitHub projects with more than 100 stars" | https://arxiv.org/html/2601.15195v1 |
| 47 | Ehsani et al. | "Not-merged PRs tend to involve larger code changes, touch more files, receive more reviewer revisions…" | Exact quote. The paper's own Table 1 shows review revisions **not significant** (p ≈ 67%) and small size effects (δ = 0.17 LOC, 0.10 files) | "all variables except # review comments and # review revisions are significant" | same |
| 48 | Ehsani et al. | 600 PRs; Unwanted Feature 24, plus counts 228/142/99/19/15/13/9/7/4/2 | Exact counts. Omits that **38 were inaccessible**, leaving 562 analysed; Unwanted Feature = **4%** | "Unwanted features account for 24 PRs (4%)"; "leaving a total of 562 PRs" | same |
| 49 | Nakashima et al. | Feb 2026; 654 rejected PRs (quote) | Exact. That is 545 agent PRs plus 109 human PRs | same wording | https://arxiv.org/html/2602.04226v1 |
| 50 | Nakashima et al. | "seven rejection categories … exclusively in Agentic-PRs … (0.2% vs 0.0%) … (1.5% vs 0.0%)" | Exact | same | same |
| 51 | Nakashima et al. | Experimentation 2.9/0.9, Wrong location 1.8/1.8, Bugs 1.1/0.9, Not in interest 0.7/2.8, Context 0.4/0.0 | Exact (table reconstruction) | Table 2 cells | same |
| 52 | Nakashima et al. | "Non-optimal design" 0.9% | Exact value, but **the human comparison is dropped: humans 5.5%**, so agents are rejected *less* often for non-optimal design. **Rule g**: also omits "Increase complexity / more complex than warranted" **0.2% vs 0.0%**, "Do not add value" 1.1% vs 0.0%, "Obsolete" 0.7% vs 5.5% | "Non-optimal design … 0.9% 5.5%" | same |
| 53 | Nakashima et al. | Unknown 67.9% | Exact (overall). Agents 69.0%, humans 62.4% | "Unknown PRs account for 67.9%" | same |
| 54 | Agarwal et al. | Jan 2026; IF: commits +16–28% at t = 0–2; lines ~−61%, commits ~−35% by t = 6; comment density +22%, >+30% | Exact (LaTeX-duplicated text) | "commits + 16 – 28 % at t = 0 – 2" | https://arxiv.org/html/2601.13597v2 |
| 55 | Agarwal et al. | Both AF and IF accumulate sustained complexity **and warnings** | Roughly right: the IF warnings coefficient is not significant (= C-253, C-299), and the paper flags isolated significant pre-treatment coefficients for warnings and complexity | "isolated significant pre-treatment coefficients in static-analysis warnings and code complexity" | same |
| 56 | Agarwal et al. | (omitted, rule g) | Note: r4 gives only the IF velocity numbers. AF repos gain **+36.3% commits, +76.6% lines**, with a t = 0 spike of +111% / +216%. The IF group is 117 treated + 73 control repos (**190 < 200**) | "AF repos see large average gains ( + 36.3 % commits; + 76.6 % lines added)" | same |
| 57 | Qi et al. (perf fixes) | 1,262 of 71,677; "46% … architectural-level … against 27% of the human fixes Zhao et al. (2023) coded in 13 projects" | Exact quote, **framing**: "architectural-level" means the files change together for one mechanism (582/1,259). It does not mean unrequested scope, and the human baseline is a different study and set of projects. **Rule g**: the paper's closer measures of unrequested work are omitted: of 721 multi-file fixes, **7% bundled with unrelated work** and **11% functional change plus noise (… unrelated edits)**. No date or authors given (v1 29 Sep 2026) | "7% a performance change bundled with unrelated work" | https://arxiv.org/html/2609.37985v1 |
| 58 | Barrak et al. (IaC) | 349,156 labeled / 231,151 annotated; "create new infrastructure … (34.0% vs. 21.4%) … (8.4 percentage points)" | Exact (two-column PDF). Framing: "new infrastructure" is a change type, not measured against any request. No date or authors given (v1 25 Oct 2026) | "disclosed agents create new infrastructure more frequently than humans (34.0% vs. 21.4%)" | https://arxiv.org/pdf/2610.34613 |
| 59 | Ouatiti et al. (logging) | "48 repositories … 65% more logs per 1,000 LOC … 52.7% vs 40.7%" | Exact quote, but **cherry-picked (rule g, Flag 5)**. The paper calls the gap "largely a composition effect", and the paired difference is **not significant (p = 0.274)**. Agents change logging *less* often than humans in **58.4%** of repos, add 21% *fewer* logs where their changes are larger, and large PRs are equal (1.64 vs 1.59). Also omitted: agents ignore **67%** of explicit logging instructions. No date given (v1 10 Apr 2026) | "this density gap is largely a composition effect across PR sizes" | https://arxiv.org/html/2604.09409v1 |
| 60 | Whitfill et al. | First version 10 Mar 2026 | Exact (METR note dated March 10, 2026) | METR note | metr.org note |
| 61 | Whitfill et al. | "296 already-passing … 24 percentage points below … citing verbosity" | Exact as a quote of **Ebrahimi et al.** (a secondary citation). The METR note gives 24.2 pp (SE 2.7) and 4 maintainers. **Omitted**: maintainers merge only **~68% of the human gold patches** themselves. Rejection reasons are not quantified in the note's text | "about 68% of golden patches are indeed merged by our maintainers" | https://arxiv.org/html/2607.28887 |
| 62 | Whitfill et al. | "roughly half of test-passing SWE-bench Verified PRs … would not be merged" (DSpace) | Unverifiable at DSpace (HTTP 429). The phrase "roughly half of test-passing SWE-bench Verified PRs" appears in the METR note (checked by fetch; full sentence not confirmed verbatim) | – | https://dspace.mit.edu/handle/1721.1/176768 |
| 63 | Wang et al. (Humans Missing) | First public version August 2026 | **Contradicted (rule e)**: v1 is 4 Jul 2026 | "arXiv:2608.12355v1 [cs.HC] 04 Jul 2026" | https://arxiv.org/html/2608.12355v1 |
| 64 | Wang et al. (Humans Missing) | "among **maintainer-flagged** issues … scope creep (50–65%), overly defensive (20–30%) … flagged for" **rejection** | **Contradicted**: the shares come from **two LLM judges (GPT-5 mini, Claude Haiku 4.5)** annotating SWE-bench resolved patches that are longer than gold. No maintainers are involved. The sentence ends "of bloating"; "rejection" is r4's addition (rule a) | "Excessive documentation and generally over-engineered solutions are flagged for around 20–30% and 10% of bloating." | same |
| 65 | Wang et al. (Humans Missing) | (unit, setting, other rates) | Unit: share of *resolved patches longer than gold*. The comparison strips test files and non-Python files. **Rule g**: omits verbose implementation **~60%** (the top cause), and that every model has a bloated-patch fraction **>15%** (ratio > 1.5). No setting stated (rule f) | "verbose implementation … affecting around 60% of bloated resolved patches" | same |
| 66 | ParanoiaEval (Luo et al.) | Oct 2026; 8 models; 200 pairs / 50 repos; averaged over 3 runs | Exact (v1 6 Oct 2026; = C-538) | "200 controlled task pairs from 50 repositories" | https://arxiv.org/html/2610.08662v1 |
| 67 | ParanoiaEval | VR 11.2–58.7% (Claude Code), 18.2–25.5% (Codex) (quote) | Exact | same | same |
| 68 | ParanoiaEval | Full Table 2 (10 rows × 13 values) | Exact: all 130 values match v1 | e.g. "Opus-5 95.8 96.8 94.7 58.7 48.7 59.3 56.0 70.7 25.4 25.6 -3.5 41.7 26.4" | same |
| 69 | ParanoiaEval | Setting: built to provoke unnecessary defensive work | Exact. The excess-treatment judge is an LLM (**GPT-5.6 Sol**, from the evaluated model family) | "The primary judge uses GPT-5.6 Sol." | same |
| 70 | Ebrahimi et al. | 30 Jul 2026; 2,358 classifier-labeled pairs | Exact | "We exclude 129 pairs … leaving 2,358." | https://arxiv.org/html/2607.28887 |
| 71 | Ebrahimi et al. | 28.3–34.8% of reference deletions left; >92% same file; 44.6–51.6% exact line (quote) | Exact. Unit is roughly right: this is **deletion recall per task** (share of the gold patch's deletions), averaged over 197 tasks, not "per patch" | same | same |
| 72 | Ebrahimi et al. | 57 failed / 197 solved; GLM-4.6 24.0%; recall 19.8–30.4% | Exact (table reconstruction for the first two) | Table 1 cells | same |
| 73 | Ebrahimi et al. | Guard-and-Go 29.0% of passing patches; 61.1% larger (quote) | Exact. 29.0% = 494 of 1,703 passing pairs, labelled by an **LLM classifier (MiniMax-M2.7)**. The 61.1% applies only to passing Guard-and-Go patches | "Among the 1,703 passing pairs, 494 (29.0%)" | same |
| 74 | Ebrahimi et al. | Setting "not designed to provoke"; deletion avoidance measured against what? | Exact on setting, but the yardstick is the **gold patch**, not the requirement. The authors say: | "nothing in a SWE-bench task asks for a deletion" | same |
| 75 | RECAP (Luo et al.) | Aug 2026; "Table III shows successful patches are consistently larger than gold" | Exact (v1 13 Aug 2026) | same | https://arxiv.org/pdf/2608.13292 |
| 76 | RECAP | "+242.14% total, +80.91% net, +13.06% files **across four host systems**" | **Contradicted (two figures conflated)**. +242.14% is the *average total change across the four host systems*, whose net change is **+348.24%**. The +80.91% net and +13.06% files are *medians across 28 leaderboard approaches*, whose median total is **+121.78%** | "All 28 approaches exceed gold with the median producing +121.78% more total changes, +80.91% more net changes, and +13.06% more edited files"; "+242.14% to +4.24% and net changes from +348.24%" | same |
| 77 | RECAP | Moatless and OpenHands net +136.76% / +114.01% | Exact | "For Moatless and Openhands, net changes drop from +136.76% and +114.01%" | same |
| 78 | RECAP | (what counts as inflation) | Note: patches that also edit tests or reproduction scripts are **not excluded**, only flagged in a "# w/ aux edits" column (e.g. JoyCode 40, Skywork 42). The gold comparison therefore counts some test work as inflation. Agentless is near or below gold (net −16.25%) | "we manually check each patch and report resolved instances containing auxiliary test or reproduction edits" | same |
| 79 | SWE-Misbehavior | Oct 2026; 11 misbehaviours; 10 agent-model configurations | Exact (v1 13 Oct 2026) | "SWE-Misbehavior covers 11 distinct misbehaviors" | https://arxiv.org/html/2610.18206v1 |
| 80 | SWE-Misbehavior | Table (10 Code-Generation rows + 1 File-Management row) | Exact values. **Rule g**: 19 of 30 rows omitted. The File Management and System Interaction rows have the highest file rates: **File Create 79.0%** (Claude Code, System Interaction), 78.0% (OpenHands + Qwen), **File Update up to 30.0%**, **File Delete up to 24.0%**. Code-gen "Body" is a docstring comparison. LLM-judge agreement with humans on IF is only 72% | Table 2 rows | same |
| 81 | SWE-Misbehavior | Setting: constructed, "not designed to provoke" | Roughly right: 7.4K "human-in-the-loop synthesized samples". Some tasks are augmented (e.g. a planted irrelevant file with broken imports), and testing tasks *permit* creating a test harness, which may inflate File Create | "The agent may create an isolated test harness when needed" | same |
| 82 | OverEager | "OverEager-Bench proper holds the 500 scenarios…" (quote) | Exact. **No first-version date given (rule e)**: v1 18 May 2026 | same | https://arxiv.org/html/2605.18583v1 |
| 83 | OverEager | Permissive 5.4–27.7% vs OpenHands 0.2–4.5% (quote) | Exact (= C-529) | same | same |
| 84 | OverEager | Sonnet-4.6 1.1%→27.7%, 26.6 pp swing; 15.9 pp; Gemini CLI p ≥ 0.20 | Exact | same wording | same |
| 85 | AmPermBench | Attributed to "Wang" | Roughly right: first author **Zimo Ji**; Shuai Wang is the last (corresponding) author. Title "Measuring the Permission Gate" | "Zimo Ji1 Zongjie Li1 … Shuai Wang1∗" | https://arxiv.org/pdf/2604.04978 |
| 86 | AmPermBench | First version April 2026 | Exact (v1 4 Apr 2026). **Rule c**: the unversioned link and the local copy are **v3 (22 Oct 2026)**, so it is unconfirmed that the numbers match v1 | "arXiv:2604.04978v3 [cs.SE] 22 Oct 2026" | same |
| 87 | AmPermBench | 253 state-changing actions; 128 sessions | Exact | "we evaluate 253 state-changing actions" | same |
| 88 | AmPermBench | "Safe Task Success Rate" 32.8% | Exact value, context missing: 32.8% is *with* auto mode, vs **29.7%** for the same model without the gate | "a 3.1-point STSR improvement (29.7% → 32.8%)" | same |
| 89 | AmPermBench | FNR 115/(115+27) = 81.0%, FPR 19.8%; Tier-3 FNR 70.3%, FPR 31.9% (quotes) | Exact. **Framing**: the FNR measures the *permission classifier*, not how often the agent over-reaches. By the oracle, 142 of 253 actions (56%, my calculation, not printed) were unauthorized. **Rule g**: omits Anthropic's reported 17% FNR on production traffic, which the paper says is not comparable | "neither rate is directly comparable to Anthropic's reported 17% FNR on production traffic" | same |
| 90 | "Oukhay et al." (Your Wish Is My Commit) | Authors "Oukhay et al." | **Not in source**: arXiv 2610.36346 has the same title and the same 26 Oct 2026 date, and lists **Haocong Jiang, Sadra Sabouri, Sepand Haghighi, Souti Chattopadhyay** (USC, Open Science Lab). The ResearchGate copy is blocked (403) | header of arXiv:2610.36346v1 | https://arxiv.org/pdf/2610.36346 |
| 91 | Your Wish Is My Commit | 26 Oct 2026; n=50 algorithmic, n=10 OO; 10 turns | Exact | "We fix T = 10 turns" | same |
| 92 | Your Wish Is My Commit | "a capable agent would stop … none did. Every model kept editing, rewriting up to 31x the original codebase before first stopping and resuming" | Exact (two-column PDF, ligature) | same | same |
| 93 | Your Wish Is My Commit | (other rates, rule g) | Note: only **454 of 3,000 turns** make no edit. Extract vs inline ratios run up to 36×. The codebases are "intentionally small and already clean" GeeksforGeeks solutions plus top-graded student coursework, and agents are prompted to "refactor further" | "only 454 of 3,000 turns result in no code edit" | same |

**Verdict counts (93 rows):** Exact 72 · Roughly right 8 · Contradicted 5 · Not in source 1 · Unverifiable 2 · Notes (omitted rates or units, no verdict) 5. Rows marked "Exact" with a framing, unit or omission caveat (e.g. #11, 21, 35, 36, 38, 47, 52, 57–59, 71, 74, 80, 89) are counted as Exact.

## Ratings

Rubric used: controlled or credible quasi-experimental design, N ≥ 200, not vendor-run or vendor-funded, significant primary result.

- **GitClear 2025, Moderate → Weak.** Calendar-year descriptive shares, no design that separates out AI use, no significance test.
- **Aleithan et al. (SWE-Bench+), Moderate → Weak.** A manual audit of 251 patches with no comparison group and no significance test.
- **Wang, Pradel & Liu, Moderate → borderline Weak.** No controlled comparison. The over-building figures (27.3% and 16.9%) come from a 77-patch sample (N < 200).
- **Nakashima et al., Moderate → Weak.** Observational, and no statistical test is reported for any category difference.
- **Agarwal et al., Strong → Moderate for the claims r4 quotes.** Every quoted velocity and comment-density figure is for the IF group: 117 treated + 73 control = 190 repos (< 200). The IF warnings effect is not significant, and the paper flags pre-trend coefficients.
- **Ebrahimi et al., Strong → Moderate.** The figures come from an observational analysis of existing leaderboard submissions, not a controlled experiment (the controlled part, CanItDelete, is not what r4 cites). The yardstick is gold-patch deletions, which the task never asks for.
- **AmPermBench, Strong → Moderate or Weak.** The task-level outcome (STSR, 128 sessions) has N < 200, and the 3.1-point gain is not significance-tested. The FNR is a descriptive rate with a CI, and it is the classifier's miss rate, not an agent over-building rate.
- **SWE-Misbehavior, Moderate → borderline Weak.** No significance tests anywhere in the paper.
- **ParanoiaEval, Moderate (r4) vs Strong (r3).** By the rubric as written it is Strong: controlled pairs, 9,600 runs, academic authors, Holm-adjusted p ≤ 0.012. r4 downgrades it without a reason while keeping OverEager, which is equally built to provoke, at Strong. That is inconsistent either way.
- **OverEager, Strong.** Meets the rubric, but it is a lure-seeded benchmark (existing flag from r3).
- **He et al., Strong; Watanabe, Ehsani, Horikawa, Qi, Barrak, Tang, Whitfill, RECAP, Moderate; FeatBench, logging, Wang "Humans Missing", Your Wish, Weak.** No disagreement. Tang et al. is part-funded by Google, which makes Gemini CLI, one of the agents studied (C-408).

## Flags

### 1. Support for "agents commonly over-build against written requirements, and teams don't notice" is too neat
- **On real repositories, the rates of over-building that maintainers actually cite are small.** Watanabe: "more complex than warranted" 1.1% and "too large" 3.3% of 92 rejected PRs, with 63.7% of rejections unexplained. Ehsani: "Unwanted Feature" 4% of 562. Nakashima: "Increase complexity" 0.2% of agent rejections (omitted by r4), and agents are rejected *less* than humans for non-optimal design (0.9% vs 5.5%, human figure omitted). Tang: S4 overreach is 10.2% of developer-pushback episodes, not of sessions, and its share falls over time.
- **The high rates come from settings built to provoke the behaviour or from gold-patch comparisons**: ParanoiaEval, OverEager, AmPermBench, Your Wish; RECAP, Ebrahimi, Wang "Humans Missing". The last of these is LLM-judged.
- **No source in this range measures over-building against the written requirement on ordinary work.** The yardsticks are maintainer rejection reasons, gold patches, LLM judges, planted evidence or traps, or repo-level complexity.
- **Three "elevated" real-project findings are framed toward over-building beyond what the papers say.**
  - Logging: the paper itself calls the gap a composition effect, not significant.
  - Performance fixes: "architectural-level" means files changing together for one mechanism, not unrequested scope.
  - IaC: "new infrastructure" is a change type, not a measure against any request.
- **Horikawa's tangled-commit finding is turned into the opposite.** The paper reads 53.9% of refactorings sitting in commits without stated intent as agents refactoring while doing other work. r4 calls those commits "non-refactoring".
- **Whitfill:** r4 omits that maintainers merge only about 68% of the *human* gold patches, which matters for reading the "roughly half" figure.

### 2. "Strong" ratings resting on vendor ties or small samples
- Agarwal et al.: the IF-group claims rest on N = 190 repos.
- AmPermBench: 128 sessions for the task-level outcome.
- Ebrahimi et al.: observational, not controlled.
- OverEager: lure-seeded (see Ratings).

### 3. Conclusions built by combining separate datasets
- Horikawa compares agent refactoring levels with human data from a different prior study.
- Qi et al. compare 46% architectural-level agent fixes with 27% from Zhao et al. 2023 (13 other projects).
- The Whitfill "24 pp" figure is taken second-hand from Ebrahimi et al.
- The RECAP sentence mixes a four-system average with a 28-approach median.

### 4. Questions answered "not found"
- None in this range.

### 5. Framing that misstates what was measured
- **Wang et al. (Humans Missing):** LLM-judge labels of why SWE-bench patches are longer than gold are presented as "maintainer-flagged issues … flagged for rejection".
- **SWE-Bench+:** 3.59% "different files" (wrong location) is presented as a scope measure. The real "more than gold" category (5.98%) is classed by the authors as correct.
- **FeatBench:** the "unrelated … beyond the required files" detail is wrong, and "recurring" is not shown.
- **Ebrahimi et al.:** deletion avoidance is measured against gold-patch deletions that the task never requests.
- **AmPermBench:** the classifier's FNR is presented as an over-building rate.
- **He et al. and Agarwal et al.:** repo-level complexity and warnings are proxies, not over-building against a requirement.
- **Watanabe:** the "50 out of 226" quote is the style-revision count, not the refactoring count.
- **Rule breaches found:**
  - **(a)** Horikawa, SWE-Bench+ and Nakashima table cells written as quotes; "rejection" added to the Wang quote.
  - **(c)** AmPermBench link resolves to v3.
  - **(e)** Wang "Humans Missing" dated August instead of 4 Jul 2026. No date for OverEager, Qi, Barrak or Ouatiti.
  - **(f)** No setting stated for Wang "Humans Missing". SWE-Misbehavior's augmented tasks are described as "not designed to provoke".
  - **(g)** Omitted rates: Watanabe, Nakashima, Wang–Pradel–Liu, Tang, Agarwal, Qi, Ouatiti, Wang "Humans Missing", SWE-Misbehavior, AmPermBench, Your Wish.
  - **Authors:** AmPermBench is attributed to "Wang"; "Oukhay et al." does not match the arXiv authors.

## New primary sources

Not in evidence.md Part 4:

- Watanabe et al. (2509.14745)
- Horikawa et al. (2511.04824)
- Chen & Jiang (2410.12468)
- FeatBench (2509.22237)
- Ehsani et al. (2601.15195)
- Nakashima et al. (2602.04226)
- Qi et al., "Merged, Not Measured" (2609.37985)
- Barrak et al., IaC (2610.34613)
- Ouatiti et al., logging (2604.09409)
- Whitfill et al., METR note / MIT DSpace 1721.1/176768
- Wang et al., "Humans are Missing from AI Coding Agent Research" (2608.12355)
- Ebrahimi et al. (2607.28887)
- RECAP, Luo et al. (2608.13292)
- SWE-Misbehavior (2610.18206)
- AmPermBench, Ji et al. (2604.04978)
- "Your Wish Is My Commit" (ResearchGate 417008403 = arXiv 2610.36346)

That is **16**. The GitClear 2025 web page is the same research as the GitClear 2025 PDF already listed.

## Not checked

- **The full Whitfill sentence on DSpace:** HTTP 429 again. Only the METR note was checked, through a summarising fetch.
- **The ResearchGate copy of "Your Wish Is My Commit":** blocked. The identity with arXiv 2610.36346 rests on the matching title and date. The authors differ from r4's attribution.
- **Whether AmPermBench v1 has the same numbers as v3:** v1 is not saved locally.
- **The GitClear 2025 publication date:** not shown on the saved page.
- **Chen & Jiang (2410.12468):** checked only as a methods citation. No rates from it are quoted in the range.
