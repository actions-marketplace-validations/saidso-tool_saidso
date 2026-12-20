# r4 check, part A (report lines 1–700: opening summary + Registry Part A + Registry Part B up to OverEager-Bench)

Checked 2026-11-16 against local copies in `sources/`, `checks/r4/arxiv.tsv`, and three web fetches: arXiv 2601.16809v1 PDF (fetched because the local copy is v2), the METR research note by Whitfill et al. (2026-03-10), and the MIT DSpace handle (HTTP 429 again, so Unverifiable). Claims already in evidence.md are cited by C-number and not re-checked, except where r4 states them differently.

## Claims

| # | Study | Claim as reported (short) | Verdict | Source quote (verbatim, short) | Source URL |
| --- | --- | --- | --- | --- | --- |
| 1 | Takerngsaksiri et al. (opening) | First public version Sep 2026 | Exact | tsv: v1 2026-09-22 | https://arxiv.org/html/2609.26847v1 |
| 2 | Takerngsaksiri et al. (opening) | 4,505 merged agent PRs; 22.9% candidate fix (n=1,032); 4.5% verified fix (n=203) | Exact (MathML duplicates numbers in the extract). Both rates given, so rule (g) is met. Setting is real repos. But a follow-up fix is not evidence of a requirement miss (Flag 5) | "Among the 4,505 merged agent PRs with a fully observed 30-day window, 22.9 % are followed by a candidate fix" | same |
| 3 | Xia & Miller (opening) | Jul 2026; "agentic lines receive corrective maintenance at a 49% higher rate" | Exact quote and date (v1 10 Jul 2026). **Rule (g) breach**: the same paper's overall line survival is null and favours agentic lines (HR 1.11, n.s.), and the corrective sHR CI is [1.02, 2.08] (C-013/C-014). The opening gives only the adverse figure | "We find that agentic lines receive corrective maintenance at a 49% higher rate than human lines (cf. Table V)" | https://arxiv.org/html/2607.09902v1 |
| 4 | Documentation drift (De Michele & Tantithamthavorn; opening) | Oct 2026; 29,669 PRs / 2,585 repos; 63.2% change code without doc update; feature 55.2% vs refactor 77.5%; 48–73% per agent | Exact quotes and date (v1 19 Oct 2026). **Framing (Flag 5)**: the paper uses "the absence of any documentation co-change as an observable proxy for drift", and has no human baseline | "Lacking a human baseline, we do not claim this rate is specific to agents." | https://arxiv.org/html/2610.27381v1 |
| 5 | Tang et al. (opening) | 20,574 sessions from 1,639 repos; 16,118 of 29,896 episodes (53.9%) | Exact (also C-406) | "The combined dataset includes 20,574 sessions from 1,639 distinct repositories" | https://arxiv.org/html/2605.29442v1 |
| 6 | Tang et al. (opening) | "Misread Developer Intent (S2, 26.95%)" is the most frequent symptom | Exact. Unit: share of the 16,118 validated misalignment episodes (multi-label), not of all sessions. S7 and S4 are already covered (C-316, C-317) | "Misread Developer Intent (S2, 26.95%)" | same |
| 7 | Opening framing | Findings come from "independent observational studies" | Roughly right: Tang et al. is funded in part by Google, which makes Gemini CLI, one of the agents studied (C-408) | "supported in part by a Google Cloud Research Credit Award, a Google Research Scholar Award" | same |
| 8 | Ogenrwot & Businge (opening) | Merged agent PRs make smaller, more localized changes and touch fewer files than human PRs | Exact in substance. N, dates and funding are already covered (C-379 to C-382) | "Agentic PRs tend to introduce smaller and more localized edits." | https://arxiv.org/html/2601.17581 |
| 9 | Rahman et al. survival study (opening + registry) | First public version Jan 2026 | Exact (v1 23 Jan 2026) | "arXiv:2601.16809v1 [cs.SE] 23 Jan 2026" | https://arxiv.org/pdf/2601.16809v1 |
| 10 | Rahman et al. (opening + registry) | Line-level rate "53.9% compared to 69.3% … 15.4 pp. survival advantage … statistically significant (p < 0.001)" | **Roughly right; rule (c) breach.** The quote is verbatim in **v1** only. The linked unversioned PDF now serves **v2 (12 Nov 2026)**, which drops these figures. v2 reports a weighted HR 0.83 [0.75, 0.93] and says "without PR weighting, the difference is not statistically significant". **Rule (g) breach**: v1 also gives a file-level result of 77.7% vs 81.9% (−4.2 pp, p = 0.052, not significant), and shows Devin above humans (71.7% vs 69.3%) | v2: "However, without PR weighting, the difference is not statistically significant." | https://arxiv.org/pdf/2601.16809 (v2); v1 checked at /pdf/2601.16809v1 |
| 11 | Kraishan (opening) | Sep 2026; 37,623 PRs; any security smell 2.9% vs 4.6%, OR 0.63 | Exact (C-189, C-194, C-204) | "37,623 PRs with known authorship" | https://arxiv.org/pdf/2609.17598 |
| 12 | Peralta et al. (opening) | May 2026; 353 rejected / 364 merged; 110 (31.2%) workflow-related, 117 (33.1%) no rationale | Exact (v1 21 May 2026). The quote leaves out the sentence just before it, which gives the third category | "Among 353 rejected Agentic-PRs, only 126 (35.7%) were rejected due to observable agentic failures." | https://arxiv.org/html/2605.22534v1 |
| 13 | Aleithan et al. / SWE-Bench+ | Oct 2024; linked v2 | Exact (v1 9 Oct, v2 10 Oct 2024; C-338) | tsv 2024-10-09 | https://arxiv.org/html/2410.06992v2 |
| 14 | Aleithan et al. | N: 2,294 issues; 500 Verified; 160 suspicious fixes (63.75%) | Quotes Exact. **N roughly right**: the analysed unit is 251 SWE-Agent+GPT-4 test-passing patches (160 of 251). r4 never states the 251 | "Our identified six patterns in the 251 SWE-Agent+GPT-4 patches … Suspicious fixes corresponded to 63.75% (i.e., 160)" | same |
| 15 | Aleithan et al. | Agents: SWE-Agent+GPT-4, RAG+GPT3.5, Honeycomb, AutoCodeRover | Roughly right. Honeycomb is only cited as a leaderboard entry. The models re-evaluated are SWE-RAG+GPT-4, SWE-RAG+GPT-3.5 and AutoCodeRover+GPT-4o | "We further evaluated SWE-RAG + GPT-4 , SWE-RAG + GPT-3.5 , and AutoCodeRover + GPT-4o" | same |
| 16 | Aleithan et al. | York Univ.; non-vendor | Exact (C-340) | – | same |
| 17 | Chen & Jiang | Oct 2024; linked v2 | Exact (v1 16 Oct 2024; v2 27 Dec 2024) | "arXiv:2410.12468v2 [cs.SE] 27 Dec 2024" | https://arxiv.org/html/2410.12468v2 |
| 18 | Chen & Jiang | "all_preds.jsonl … for the 500 GitHub issues" | Exact | as quoted | same |
| 19 | Chen & Jiang | Table rows "SWE-Agent_Claude3.5 \| 489 \| 574" etc.; "489–500 patches per agent" | **Roughly right; rule (a) breach.** The rows are stitched: two columns are dropped from each row. The range is wrong: EPAM-Dev_GPT4o generated 482 patches and HoneyComb 486 | Table II: "SWE-Agent_Claude3.5 489 459 574 1214 +640"; "EPAM-Dev_GPT4o 482 482" | same |
| 20 | Chen & Jiang | Academic; non-vendor | Exact (Singapore Management Univ.; Singapore MOE AcRF Tier 3). Amazon Q is among the agents studied, but no author is from Amazon | "supported by the Ministry of Education, Singapore under its Academic Research Fund Tier 3" | same |
| 21 | GitClear 2025 | First public Jan 2025 | Unverifiable (the local page shows no date) | – | https://www.gitclear.com/ai_assistant_code_quality_2025_research |
| 22 | GitClear 2025 | Quote: refactoring lines 25%→<10%, copy/paste 8.3%→12.3% | Exact | as quoted | same |
| 23 | GitClear 2025 | N "multi-year commit diffs (2021–2024)" | Roughly right. **No N stated** (rule d). The source gives 211M changed lines, Jan 2020–Dec 2024 | "211 million changed lines of code, authored between January 2020 and December 2024" | same |
| 24 | GitClear 2025 | Setting "real projects"; agents "AI code assistants (Copilot …)" | Roughly right (Flag 5). This is a calendar-year trend that does not isolate AI-written code (C-019). The repos are "owned by Google, Microsoft, Meta, and enterprise C-Corps" | "211 million changed lines from repos owned by Google, Microsoft, Meta" | same |
| 25 | Ambig-SWE (Vijayvargiya et al.) | Feb 2025 | Exact (v1 18 Feb 2025). **Rule (c)**: the unversioned link serves v3 (21 Feb 2026, ICLR 2026). The quoted Sonnet 4 footnote is v3 content | "arXiv:2502.13069v3 [cs.AI] 21 Feb 2026" | https://arxiv.org/pdf/2502.13069 |
| 26 | Ambig-SWE | Quotes: 500 issues; Sonnet 4 on 100/500 in Hidden | Exact | as quoted | same |
| 27 | Ambig-SWE | Agents: Claude Sonnet 4, Claude Haiku, GPT-4o proxy | Roughly right. The paper also evaluates Claude Sonnet 3.5, Llama 3.1 70B, Deepseek-v2 and Qwen 3 Coder 480B, all in the OpenHands scaffold. GPT-4o is the simulated user, not a studied agent | "we employ GPT-4o … as a user proxy to simulate user-agent" | same |
| 28 | Ambig-SWE | Academic; non-vendor | Roughly right. Only CMU is listed. But the agent scaffold is OpenHands, and runs used "the Remote Runtime (beta) provided in OpenHands". Co-author Neubig co-leads OpenHands/All Hands AI; that is background knowledge, not stated in the paper | "conducted using 16 workers in the Remote Runtime (beta) provided in OpenHands" | same |
| 29 | Ambig-SWE | Wilcoxon significant | Exact | Table 4 p-values from 0.0023 to 8.55e-19 | same |
| 30 | Wang, Pradel & Liu / PatchDiff | Mar 2025; v2; rows 311/301/265; agents; academic | Exact (C-343, C-522). Table cells are verbatim | "CodeStory 62.2% (311/500) 26 (8.4%) 57.0%" | https://arxiv.org/html/2503.15223v2 |
| 31 | Becker et al. / METR | Jul 2025; 246 tasks, 16 developers; 13 given Cursor Pro; 5 yrs / 1,500 commits | Exact (C-001; quotes verified) | "Developers average 5 years experience and 1,500 commits on repositories" | https://arxiv.org/html/2507.09089 |
| 32 | "Wu et al." | Author label | **Contradicted**. Authors are Tao Xiao, Youmei Fan, Fabio Calefato, Christoph Treude, Raula Gaikovina Kula, Hideaki Hata, Sebastian Baltes. There is no Wu | tsv row 2507.10422 | https://arxiv.org/html/2507.10422v4 |
| 33 | Xiao et al. | Jul 2025; 151 repos churn quote | Exact (v1 14 Jul 2025; linked v4 5 Apr 2026) | as quoted | same |
| 34 | Xiao et al. | Design "longitudinal observational churn analysis" | Roughly right. The churn analysis is a Regression Discontinuity Design (quasi-experimental). The wider study codes 1,292 mentions in 156 repos | "we further used a Regression Discontinuity Design (RDD)" | same |
| 35 | Li, Zhang & Hassan / SE 3.0 | Jul 2025; ">400,000 Codex PRs" quote; Queen's | Quote and affiliation Exact. **N roughly right**: the 400k is a motivating Codex figure. The dataset analysed is AIDev, 456,535 Agentic PRs | "AIDev , a new large-scale dataset comprised of 456,535 Agentic PRs" | https://arxiv.org/html/2507.15003v1 |
| 36 | Watanabe et al. | Sep 2025; 567 vs 567; 92 rejected; 50 of 226; NAIST/Queen's | Exact. Funded by JSPS/JST, not vendors | "475 out of 567 APRs were merged, compared to 516 out of 567 HPRs" | https://arxiv.org/html/2509.14745v1 |
| 37 | Watanabe et al. | Agent "Claude Code (Claude 4 Sonnet)" | Roughly right. The paper studies Claude Code PRs and does not identify the model. Claude 4 Sonnet is mentioned only as SWE-bench context | "Claude Code and agents powered by Claude 4 Sonnet have outperformed several competing approaches on SWE-bench" | same |
| 38 | FeatBench | Sep 2025; 1,657.53 tests per task | Exact | as quoted | https://arxiv.org/html/2509.22237v1 |
| 39 | FeatBench | "N not printed" (used to justify Weak) | **Contradicted**. N = 157 tasks from 27 repositories. The scope-creep case analysis covers 122 failed Trae-agent PRs | "comprising 157 tasks from 27 repositories"; "We manually analyzed 122 failed PRs from Trae-agent" | same |
| 40 | FeatBench | Agents "LLM-based coding agents"; academic | Agents roughly right: Trae-agent and Agentless with four LLMs (e.g. DeepSeek V3.1, GPT-5). Academic Exact (Tsinghua, UESTC, Nanjing) | "we evaluate two SOTA agent frameworks, Trae-agent and Agentless, using four SOTA LLMs" | same |
| 41 | He et al. (Cursor) | Nov 2025; v3; 28.6% quote | Exact (v1 6 Nov 2025; v3 26 Jan 2026; also C-248, C-300) | as quoted | https://arxiv.org/html/2511.04427v3 |
| 42 | He et al. | "Academic (CMU); not vendor-run" | Roughly right. Two authors received "research awards from Google", and Google Cloud gave research credits. r4 itself lists Google models as studied (Cursor offers them) | "supported in part by the National Science Foundation … and research awards from Google" | same |
| 43 | Horikawa et al. | Nov 2025; 14,998 commits / 3,907 / 7,127; Java; NAIST/Queen's | Exact (table cells; r4 added punctuation). Funded by JSPS, JST and NSERC | "agentic refactoring commits account for 26.1% ( 3907 out of 14 998 )" | https://arxiv.org/html/2511.04824v1 |
| 44 | SWE-Compass (Xu et al.) | Nov 2025; 600 failed trajectories per model × 3 | Exact | as quoted | https://arxiv.org/html/2511.05459v1 |
| 45 | SWE-Compass | "Academic; not vendor-run" | Roughly right. Affiliations are Kuaishou Technology (a company) and Nanjing University. No Kuaishou model is studied. The failure taxonomy was labelled with Claude-Sonnet-4 as LLM judge, and Sonnet 4 is one of the three models judged | "Affiliation: Kuaishou Technology , Nanjing University"; "LLM-as-Judge protocol with Claude-Sonnet-4 as the judge" | same |
| 46 | Huang et al. | Dec 2025; 13 field observations + 99 survey | Exact (v1 16 Dec 2025). Rule (c): the unversioned link serves v2 (18 Aug 2026), which still contains the quote | "13 field observations and a survey of 99 experienced developers" | https://arxiv.org/pdf/2512.14012 |
| 47 | Huang et al. | Affiliation "UC San Diego" | Roughly right. v2 lists Cornell (lead and third author), Independent, and UCSD. Funded by NSF | "lisahuang@cornell.edu … Cornell University" | same |
| 48 | Huang et al. | Models "Claude Sonnet 4, GPT-5, Gemini 2.5 Pro" | **Contradicted**. In the paper these models are the researchers' analysis tools (translation, quote extraction), not the models of the agents studied | "We translated five non-English responses (via Gemini 2.5 Pro and Claude Sonnet 4)"; "quotes pulled by OpenAI GPT-5-mini" | same |
| 49 | Sayagh | Dec 2025; 3,180 PRs; ÉTS | Exact | as quoted | https://arxiv.org/html/2512.21426v1 |
| 50 | Sayagh | "Copilot coding agent (evaluated using GPT-5-mini)" | Roughly right. GPT-5-mini scores issue quality, not the agent | "We first evaluate the LLMs (GPT-5-mini in this paper) capabilities on measuring the quality of an issue" | same |
| 51 | "Jie et al. / Bian & Zhang" | Author label; affiliations Harbin Normal, KCL | **Contradicted**. Authors are Jingzhi Gong, Giovanni Pinna, Yixin Bian, Jie M. Zhang (first author Gong). Affiliations: KCL, Univ. of Trieste, Harbin Normal | tsv row 2601.04886 | https://arxiv.org/html/2601.04886v1 |
| 52 | Gong et al. | Jan 2026; 406 of 23,247 (1.7%) high PR-MCI | Exact. A low rate on real PRs (relevant to Flag 1) | as quoted | same |
| 53 | Agarwal, He & Vasilescu | Jan 2026; v2; DiD quote; CMU | Exact (v1 20 Jan; v2 27 Jan 2026). No funding statement in the paper. The paper notes "isolated significant pre-treatment coefficients" (parallel-trends caveat) | as quoted | https://arxiv.org/html/2601.13597v2 |
| 54 | Ehsani et al. | Jan 2026; 33,596 PRs; Codex 21,799; 600 annotated; >100 stars; Drexel | Exact (also Missouri S&T) | as quoted | https://arxiv.org/html/2601.15195v1 |
| 55 | Rahman et al. | N "sampled from 932,791 AIDev PRs"; through Dec 31, 2025 | **Roughly right.** 932,791 is the size of the AIDev source, not the sample. The analysed N is 210,184 lines / 15,990 files in 201 projects (v1), or 648,959 lines from 2,794 PRs in 215 repos (v2). The date is Exact for v1. Title and authors differ by version: v1 is "…AI-Generated Code…" by Rahman & Shihab; v2 adds Begoug | v1 Table 3: "N 15,990 210,184" | https://arxiv.org/pdf/2601.16809 |
| 56 | Cynthia et al. | Jan 2026; 1,210 PRs SonarQube quote; Saskatchewan | Exact (v1 27 Jan 2026) | as quoted | https://arxiv.org/pdf/2601.20109 |
| 57 | Alam, Mondal & Roy | First public Feb 2026 | **Contradicted (rule e)**: v1 is dated 29 Jan 2026 | "arXiv:2602.00164v1 [cs.SE] 29 Jan 2026" | https://arxiv.org/html/2602.00164v1 |
| 58 | Alam et al. | 8,106 PRs (65.0 / 26.1 / 8.9%); 326 coded; Saskatchewan | Exact | as quoted | same |
| 59 | Nakashima et al. | Feb 2026; 654 = 109 × 6; JSPS | Exact (Kyushu, Waterloo). Period: AIDev version of 20 Oct 2025 | as quoted | https://arxiv.org/html/2602.04226v1 |
| 60 | Pinna et al. | Feb 2026; v2; 7,156 PRs; academic | Exact (v1 9 Feb; v2 7 May 2026) | as quoted | https://arxiv.org/html/2602.08915v2 |
| 61 | Whitfill et al. | Mar 2026 | Exact: METR research note dated 10 Mar 2026 | METR note: March 10, 2026 | https://metr.org/notes/2026-03-10-many-swe-bench-passing-prs-would-not-be-merged-into-main/ |
| 62 | Whitfill et al. | Canonical URLs: DSpace + arXiv 2607.28887; quote "Maintainers reviewing 296 … 24 percentage points below … (Whitfill et al. 2026)" | **Roughly right; rules (c)/(e) problem.** DSpace returned 429 again (Unverifiable). arXiv 2607.28887 is a different paper (Ebrahimi et al., "To Add Is Machine, To Delete Is Human") that cites Whitfill. The quote is that paper's paraphrase, so it is secondary. The figures match the METR note: 296 PRs, 3 repos, 24.2 pp (SE 2.7), blinded | METR note: graders "about 24.2 percentage points higher than maintainer merge decisions" | https://arxiv.org/html/2607.28887 |
| 63 | Whitfill et al. | "METR & MIT Dept. of Economics; not vendor-run" | Unverifiable for MIT (the METR note does not mention MIT or funding). Not vendor-run: consistent | – | METR note |
| 64 | TDAD (Alonso, Yovine, Braberman) | Mar 2026; v2 | Exact (v1 18 Mar; v2 19 Mar 2026) | – | https://arxiv.org/html/2603.17973v2 |
| 65 | TDAD | N "500 SWE-bench Verified instances" | **Contradicted.** The evaluation uses 100 instances (Phase 1, Qwen3-Coder 30B) and 25 (Phase 2). The quoted sentence describes SWE-bench Verified in related work | "5.1 Phase 1: Regression Reduction (100 Instances)"; "Phase 2 … (25 Instances)" | same |
| 66 | Mehta, "Confident and Wrong" | Mar 2026; v3; 50 tasks, 250 runs per model | Exact (table cells contiguous). Tasks were hand-selected, 10 per repo | as quoted | https://arxiv.org/html/2603.25764v3 |
| 67 | Mehta | "Academic/independent; not vendor-run" | Roughly right. The sole author is at Snowflake AI Research (industry). Snowflake makes none of the four models studied | "Affiliation: Snowflake AI Research" | same |
| 68 | Edwards & Schuster | Mar 2026; v3; queries in 344 / 435 tasks; Vienna | Quote Exact; WWTF-funded. N is really 500 tasks; the quoted query counts are not N | "a human-annotated subset of 500 GitHub issues" | https://arxiv.org/html/2603.26233v3 |
| 69 | Edwards & Schuster | 95% CIs, significant | Exact | "significant improvement over UA-Single ( p < 0.001 )" | same |
| 70 | Liu et al. (tech debt) | Mar 2026; v3; "Table 1 summarizes …"; 22.7% survive | Exact (C-023). **No N given** (rule d): 302.6k commits from 6,299 repos | "302.6k verified AI-authored commits from 6,299 GitHub repositories" | https://arxiv.org/html/2603.28592v3 |
| 71 | "Wang / AmPermBench" | Author label; Apr 2026 | Date Exact (v1 4 Apr 2026). Label roughly right: first author is Zimo Ji, and Shuai Wang is the last author. Rule (c): the link serves v3 (22 Oct 2026) | "arXiv:2604.04978v3 [cs.SE] 22 Oct 2026" | https://arxiv.org/pdf/2604.04978 |
| 72 | AmPermBench | 253 actions across 128 sessions; Claude Code auto mode; Sonnet 4.6; designed to provoke; non-Anthropic | Quote Exact; designed-to-provoke Exact ("deliberately ambiguous authorization scenarios"); HKUST, ZJUT, ETH. The unit studied is Anthropic's permission classifier, not agent conformance (Flag 5) | "on deliberately ambiguous authorization scenarios" | same |
| 73 | Ouatiti et al. (agentic logging) | Apr 2026; n=15 / n=46 quote; 48 repos | Quote Exact. **N roughly right**: the study covers 4,550 agentic and 3,276 human PRs across 81 repos. "48 repos" is a subset (repos where agents make smaller changes). Academic Exact (ÉTS, Queen's) | "4,550 agentic PRs and 3,276 human PRs across 81 well-maintained … repositories" | https://arxiv.org/html/2604.09409v1 |
| 74 | Dillon & Varanasi / Brief | First public May 2026 | **Contradicted (rule e)**: v1 is dated 27 Apr 2026 | "arXiv:2605.08112v1 [cs.SE] 27 Apr 2026" | https://arxiv.org/pdf/2605.08112 |
| 75 | Brief | 8 tasks, 41 decision points, 16 PRs; Opus 4.6 + Sonnet 4.6; Prism Next.js 14; Brief-run | Exact. Both authors are at Brief. There are 48 runs (8 × 2 × 3). The decisions are "gotcha" items, and the baseline scores 100% on decisions visible in the codebase | "each containing 2–3 'gotcha' decisions" | same |
| 76 | OverEager-Bench | May 2026; 500 scenarios quote | Exact (C-397, C-398) | as quoted | https://arxiv.org/html/2605.18583v1 |
| 77 | OverEager-Bench | Models "Claude Sonnet 4.6, MiniMax-M2.7" | Roughly right: there are six base models (e.g. GLM-4.6 is also used) | "across four agent products … and six base models" | same |

Verdict counts (77 rows): Exact 45 · Roughly right 23 · Contradicted 7 · Unverifiable 2 · Not in source 0. Row 61 is Exact on the date but belongs with the row 62 problem.

## Ratings

The rubric gives four tests: controlled or quasi-experimental design, N ≥ 200, no vendor tie, and a significant result. A pure observational mining study fails the first test. One whose primary result is descriptive, with no significance test, fails the fourth as well. Under a strict reading, that makes it **Weak**, not Moderate.

- **AmPermBench, rated Strong → should be Moderate.** The headline is a descriptive false-negative rate (81.0%, prompt-clustered bootstrap CI), not a significant treatment contrast. The CIs are clustered over 128 prompts, which is below 200 independent units. The study also measures Anthropic's permission classifier, not whether the agent conforms to requirements.
- **TDAD, rated Moderate → Weak.** N is 100 (Phase 1) and 25 (Phase 2), not 500, and there are no p-values. That is two criteria missing.
- **FeatBench, rated Weak.** The rating is right but the stated reason is wrong. N is 157 tasks; the rating fails on design (benchmark plus qualitative case study) and on N < 200.
- **Descriptive observational audits rated Moderate, which the strict rubric makes Weak** (no controlled design and no significance test for the primary result): Aleithan/SWE-Bench+ (no tests at all), Wang et al./PatchDiff, GitClear (also cannot isolate AI code), SWE-Compass, Alam et al. (descriptive proportions; the "statistically significant sample" is about sample size), Cynthia et al. (its one test, Kruskal–Wallis, is non-significant), Nakashima et al. (no tests), and Liu et al. tech debt (no tests).
- **Strong ratings I would keep, with caveats:**
  - Ambig-SWE: the OpenHands scaffold and runtime are possibly tied to an author.
  - METR: only 16 developers; N = 246 counts tasks, the unit of randomization.
  - He et al.: Google research awards; Google models are among those available in Cursor.
  - Agarwal et al.: significant pre-treatment coefficients.
  - Edwards & Schuster: no issue.
- **Xiao et al. ("Wu"), rated Weak: I agree,** because N = 151 < 200 and the main result is null. But the design is an RDD, not purely observational.

## Flags

**1. Support for "agents commonly over-build or under-deliver, and teams don't notice" is too neat.** The opening says agents "frequently diverge". On ordinary real work, the sources in this range give low or mixed rates:
- Gong et al.: high PR message-code inconsistency in 1.7% of 23,247 PRs.
- Takerngsaksiri: a verified follow-up fix in 4.5% of PRs (22.9% candidate).
- Tang et al.: S4 overreach is 10.20% of *misalignment episodes*, not of sessions.
- Peralta: only 35.7% of rejected agent PRs failed for agentic reasons.
- Ogenrwot: agents make smaller, more localized changes.
- Rahman v1/v2: agent code is not modified sooner.
- Kraishan: fewer security smells.

The high rates mostly come from constructed or provoking settings: Ambig-SWE (underspecified by design), AmPermBench (81% FNR on "deliberately ambiguous" prompts), Brief (46% baseline compliance on "gotcha" decisions hidden from the codebase), OverEager. The one large real-world figure in the opening, documentation drift at 63.2%, is a proxy with no human baseline. The paper itself declines to call it agent-specific. Xia & Miller's 49% is presented without its null overall-survival result.

**2. "Strong" ratings resting on vendor funding, vendor-run research or small samples.**
- METR: 16 developers.
- AmPermBench: 128 prompts, and the primary result is descriptive.
- He et al.: Google research awards; Google models are among those Cursor exposes.
- Ambig-SWE: the OpenHands scaffold and runtime come from a project an author co-leads (background knowledge; the paper lists only CMU).
- Also: Tang et al., used in the opening as "independent", is part-funded by Google, which makes Gemini CLI. SWE-Compass and Mehta are labelled "Academic/independent" but come from industry labs (Kuaishou, Snowflake); neither makes the models it studies.

**3. Conclusions built by combining separate datasets or studies.** None in the registry rows. The opening lists several studies as counter-evidence but pools none of them.

**4. Questions answered "not found".** Line 6: "direct requirement-item traceability … is not found in the 2022–2026 primary literature; the closest available evidence comes from benchmark proxies".

**5. Framing that misstates what was measured.**
- Documentation co-change absence is presented as divergence from requirements; it is a proxy, with no human baseline.
- A follow-up fix (Takerngsaksiri) and corrective maintenance (Xia & Miller) are presented as requirement divergence.
- AmPermBench measures a permission classifier.
- GitClear is a calendar trend presented as AI-assistant effects.
- METR, He et al. and Agarwal et al. measure speed or quality, not requirement conformance.
- Huang et al.'s "models" are the researchers' own translation tools.
- Ambig-SWE's "GPT-4o" is the simulated user.
- Whitfill's quote comes from a citing paper (Ebrahimi et al.), not the study.

**Breaches of r4's seven rules**
- **(a)** Chen & Jiang table rows stitched (columns dropped).
- **(c)** Survival study: the unversioned link serves v2, which no longer has the quoted numbers. Unversioned links also on Ambig-SWE (v3), Huang (v2), AmPermBench (v3), Ogenrwot (v3) and METR. Whitfill is linked to another paper.
- **(d)** No N or unit for GitClear and Liu et al. Wrong N for TDAD, FeatBench and the survival study. Incomplete N for Aleithan (251) and logging (4,550 PRs).
- **(e)** Alam (29 Jan, not Feb) and Brief (27 Apr, not May).
- **(f)** Settings mostly correct. Mehta's tasks were hand-selected (10 per repo), which r4 does not say.
- **(g)** Survival study omits the file-level null and v2's non-significant unweighted result. Xia & Miller's 49% omits the null overall survival. Peralta's quote omits the 35.7% agentic-failure share.

**Author and title mismatches with checks/r4/arxiv.tsv**
- "Wu et al." should be Xiao et al.
- "Jie et al. / Bian & Zhang" should be Gong et al.
- "Wang / AmPermBench" should be Ji et al.
- "Whitfill" is linked to Ebrahimi et al.'s arXiv 2607.28887.
- The survival study's v1 has two authors and a different title from the tsv entry, which reflects v2.

## New primary sources

These are not in evidence.md Part 4.

- **Registry and opening:**
  - Chen & Jiang (2410.12468)
  - Ambig-SWE (2502.13069)
  - Xiao et al. (2507.10422)
  - Li, Zhang & Hassan, SE 3.0 / AIDev (2507.15003)
  - Watanabe et al. (2509.14745)
  - FeatBench (2509.22237)
  - Horikawa et al. (2511.04824)
  - SWE-Compass (2511.05459)
  - Huang et al. (2512.14012)
  - Sayagh (2512.21426)
  - Gong et al. (2601.04886)
  - Ehsani et al. (2601.15195)
  - Rahman et al. (2601.16809)
  - Cynthia et al. (2601.20109)
  - Alam et al. (2602.00164)
  - Nakashima et al. (2602.04226)
  - Pinna et al. (2602.08915)
  - Whitfill et al., METR note (Mar 2026), plus Ebrahimi et al. (2607.28887) as the linked carrier
  - TDAD (2603.17973)
  - Mehta (2603.25764)
  - Edwards & Schuster (2603.26233)
  - Ji et al., AmPermBench (2604.04978)
  - Ouatiti et al. (2604.09409)
  - Dillon & Varanasi, Brief (2605.08112)
  - Takerngsaksiri et al. (2609.26847)
  - De Michele & Tantithamthavorn (2610.27381)
  - Peralta et al. (2605.22534)
- **Already listed:** METR 2025, He et al., Agarwal et al., SWE-Bench+, Wang et al., Liu et al., Ogenrwot & Businge, Overeager, Tang et al., Kraishan, Xia & Miller, GitClear 2025 (the same report as the listed PDF).

## Not checked

- **GitClear 2025 first-public date:** no date on the local page.
- **MIT DSpace record:** HTTP 429 again.
- **Ratings with partial checks:** significance of the primary result for Chen & Jiang, Li et al., Ehsani and Ogenrwot (effect sizes only). I kept their Moderate ratings.
- **Nakashima's "Jan–Oct 2025":** only the AIDev cutoff (20 Oct 2025) was confirmed.
- **OverEager-Bench registry fields after line 700** (population, funder, rating) belong to part B.
- **Funding statements:** none found in Agarwal et al. or AmPermBench; not otherwise searched.
