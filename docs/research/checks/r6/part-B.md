# r6 check, part B: lines 286–767 (registry of studies first released in 2026)

Checked 2026-11-16 against local copies in `sources/`. arXiv first-version dates not in the local files were taken from the arXiv API (export.arxiv.org): 2606.21804 (Patel et al. EMNLP, v1 2026-06-19), 2607.01904 (v1 2026-07-02), 2603.29378 (v1 2026-03-31), 2603.15911 (v1 2026-03-16, v3 2026-10-30), 2601.17581 (v1 2026-01-24, v3 2026-04-06). Claims already settled in evidence.md are marked "(= C-xxx)" and not re-checked.

| # | Study | Claim as reported (short) | Verdict | Source quote (verbatim, short) | Source URL |
| --- | --- | --- | --- | --- | --- |
| B-1 | GitClear | One row for two reports: "AI Coding Tools Attract Top Performers" (Jan 2026) and "The Maintainability Gap" (Jun 2026) | Exact (both titles and dates exist). Two different reports with different designs share one row | "The Maintainability Gap: AI Code Quality in 2026 … June 2026"; "Coding Tools Attract Top Performers … January 2026" | https://www.gitclear.com/recent_ai_developer_productivity_code_quality_research |
| B-2 | GitClear | "623 million analyzed changes from 2023-2026, tracking eight quality signals as AI authorship reaches record volume" | Exact on the cited Maintainability Gap page (= C-228, there from another page). The same page's abstract says "seven distinct code-quality signals" | "623 million analyzed changes from 2023-2026, tracking eight quality signals as AI authorship reaches record volume" | https://www.gitclear.com/the_ai_code_quality_maintainability_gap |
| B-3 | GitClear | "600M+ analyzed commits" used as part of N | Roughly right. The phrase is there, but it describes GitClear's live chart product, not the report, and it counts commits where the report counts "changes" | "tracked across 600M+ analyzed commits with new data released weekly" | same |
| B-4 | GitClear | Compared against "2022" and "2023" baselines | Exact | "Indexed to 2023 = 100"; "down 74% vs 2022 levels" | same |
| B-5 | GitClear | Design: "within-developer pre/post AI cohort tracking" | Roughly right. That design belongs to the Jan 2026 report. The Maintainability Gap report is a calendar-year trend over all changes and does not separate AI-written code (Flag 5). The page also says most of the heavy-user gap came before AI use | "most of that gap pre-dated AI — compared to their past selves, heavy AI users enjoyed a more modest 25% velocity gain" | same |
| B-6 | GitClear | Agents: Claude, GPT, Gemini, Copilot, Cursor, Codex, Augment | Roughly right. The list page names "Claude, GPT, Gemini, Copilot, Cursor & others", and only for the separate live chart index (May 2026). Codex and Augment are not named. The Jan 2026 report used Cursor, Copilot and Claude Code APIs (C-235) | "eight code-quality signals across Claude, GPT, Gemini, Copilot, Cursor & others" | https://www.gitclear.com/recent_ai_developer_productivity_code_quality_research |
| B-7 | GitClear | Run by GitClear, which "sells git-analytics and AI attribution scorecards" | Roughly right. GitClear sells developer analytics and PR-review tools, and the report is behind an email gate. "AI attribution scorecards" is not on the cited pages (rule j: no data or method published, the full PDF is gated) | "GitClear needs the contact information you provide to us to contact you about our products and services" | https://www.gitclear.com/the_ai_code_quality_maintainability_gap |
| B-8 | Ogenrwot & Businge | Cites both /html/2601.17581 and /pdf/2601.17581 | Rule (c) breach in form only: both serve v3 (6 Apr 2026). The "p ≤ 0.001" is only in the PDF (the HTML lost it) | "arXiv:2601.17581v3" | https://arxiv.org/pdf/2601.17581 |
| B-9 | Ogenrwot & Businge | "After filtering, the analysis set contains 24,014 Agentic PRs (440,295 commits with valid patches) and 5,081 Human PRs (23,242 commits with valid patches)." | Exact. All merged PRs | as quoted | https://arxiv.org/html/2601.17581 |
| B-10 | Ogenrwot & Businge | Filtered from "932,791 … 116,211 repositories"; "retrieved November 1, 2025" | Exact (= C-634, C-382) | – | same |
| B-11 | Ogenrwot & Businge | Jan 2026; University of Nevada Las Vegas; independent | Exact (v1 24 Jan 2026; NSF-funded, C-381) | – | same |
| B-12 | Ogenrwot & Businge | Significant "p ≤ 0.001" | Exact. It tests PR size and structure (commits, files, lines), not any post-merge outcome (Flag 5) | "the result of the Mann–Whitney U test shows that the differences are statistically significant (p ≤ 0.001)" | https://arxiv.org/pdf/2601.17581 |
| B-13 | Cynthia et al. | "In this study, we analyzed 1,210 merged agentic bug-fix PRs from 206 Python repositories in the AIDev dataset" | Exact (= C-697) | as quoted | https://arxiv.org/pdf/2601.20109 |
| B-14 | Cynthia et al. | Table 1: 8,106 / 1,210 / Codex 949 / Copilot 106 / Devin 100 / Cursor 40 / Claude Code 15 | Exact (all 7 cells) | "# of total fix-type agentic PRs 8,106 … # of Claude Code PRs 15" | same |
| B-15 | Cynthia et al. | NSERC Discovery, CFI-JELF, NSERC CREATE SOAR (quote) | Exact | as quoted | same |
| B-16 | Cynthia et al. | Differential before/after SonarQube analysis; no human baseline; Kruskal–Wallis per-KLOC test not significant | Exact. Note: "post-merge" here means static issues present in the merged commit, not later defects (Flag 5) | "differential analysis that compares each PR's base (parent) commit and merged commit"; "Our study lacks a matched human baseline"; "a Kruskal–Wallis test indicates no statistically significant differences" | same |
| B-17 | Zhong et al. | Mar 16, 2026; v1 linked | Exact (v1 16 Mar 2026; v3 30 Oct 2026 exists) | "arXiv:2603.15911v1 [cs.SE] 16 Mar 2026" | https://arxiv.org/html/2603.15911v1 |
| B-18 | Zhong et al. | Projects with ≥100 stars and ≥100 AI-reviewed PRs, 2022–Nov 2025 | Exact. Left out: 300 projects, 54,330 closed PRs, 278,790 conversations | "at least 100 pull requests reviewed by AI agents"; "from 2022 to November 2025" | same |
| B-19 | Zhong et al. | "although AI agents generate more code suggestions (88,011 vs. 25,673), human reviewers achieve significantly higher adoption rates (56.5% vs. 16.6%)." | Exact. This is a per-suggestion adoption rate for AI *reviewers*, not code written by AI (Flag 5) | as quoted | same |
| B-20 | Zhong et al. | Agents: Copilot, CodeRabbit, Claude Code, Greptile, Cursor, Gemini Code Assist | Roughly right. v1 names Claude Code, CodeRabbit, Devin, GitHub Copilot and Gemini Code Assist. Greptile and Cursor are not found in v1, and Devin is left out | "including Claude Code, CodeRabbit, Devin, GitHub Copilot, and Gemini Code Assist" | same |
| B-21 | Zhong et al. | Queen's University; not funded by vendors | Roughly right: the affiliation is Exact, but v1 has no funding statement | "Queen's University, Kingston, ON" | same |
| B-22 | Risse & Böhme | Title given as "SZZ-Agent & Simple-SZZ-Agent" | Roughly right: those are the method names. The paper's title is "LLM-Based Agents for Identifying Bug-Introducing Commits" | arXiv title (checks/r6/arxiv.tsv) | https://arxiv.org/html/2603.29378v2 |
| B-23 | Risse & Böhme | Mar 2026, v2 linked | Exact (v1 31 Mar 2026; v2 23 Sep 2026). The quote is checked against v2 only | "arXiv:2603.29378v2 [cs.SE] 23 Sep 2026" | same |
| B-24 | Risse & Böhme | "outperforming all previous approaches by at least 9 percentage points in F1-score on four popular datasets. We conduct five ablation studies…" | Exact | as quoted | same |
| B-25 | Risse & Böhme | Claude Code as BIC locator; academics, not funded by Anthropic | Exact. MPI-SP and CISPA; EU/ERC-funded; Claude Opus 4.5 backbone | "This research is funded by the European Union" | same |
| B-26 | Risse & Böhme | N field gives no sample size | Missing N (rule d). The source prints DS_LINUX 200, DS_GITHUB-c 100, DS_GITHUB-j 75, DS_APACHE 243 and DS_LINUX-26 100 fix commits, with F1 0.77 / 0.75 / 0.67 / – / 0.81 | "DS_LINUX (200 samples), DS_GITHUB-c (100 samples), DS_GITHUB-j (75 samples …), and DS_APACHE (all 243 samples)" | same |
| B-27 | Peralta et al. | Apr 13, 2026 MSR / May 21, 2026 arXiv | Exact | "MSR '26, April 13–14, 2026"; tsv v1 21 May 2026 | https://arxiv.org/pdf/2605.22534 |
| B-28 | Peralta et al. | "To test this, we conducted a decision-oriented analysis of 11,048 closed Agentic Pull Requests, refined to 9,799 … 717 representative cases …" | Exact (= C-723) | as quoted | same |
| B-29 | Peralta et al. | "353 rejected and 364 merged"; "at least 500 stars"; five agents; Japanese universities | Exact (= C-723, C-724) | – | same |
| B-30 | Peralta et al. | "High inter-rater agreement" | Exact | "Inter-rater reliability: Cohen's κ ≈ 0.90" | same |
| B-31 | Abujadallah et al. | "The AIDev dataset features a total of 3,225 fix pull requests … 46.41% …" and "This results in 1,497 … 306 pull requests to study." | Exact (= C-728, C-944). Rejected PRs only, not post-merge (Flag 5) | as quoted | https://arxiv.org/pdf/2606.13468 |
| B-32 | Abujadallah et al. | Four agents; ÉTS; Apr 13 MSR / Jun 11 arXiv | Exact (Codex excluded; C-946 for the MSR DOI) | "created or co-authored by Copilot, Devin, Cursor, or Claude" | same |
| B-33 | Patel et al. (EMNLP, CodeThread) | Title; NYU & CMU | Exact | "Is Agent Code Less Maintainable Than Human Code?"; "New York University … Carnegie Mellon University" | https://aclanthology.org/2026.emnlp-main.2528.pdf |
| B-34 | Patel et al. (EMNLP) | Jun 19, 2026 arXiv / Oct 24, 2026 EMNLP | Exact. arXiv 2606.21804 v1 19 Jun 2026 (v2 29 Sep). r6 gives no arXiv ID | "October 24-29, 2026" | same; arXiv API |
| B-35 | Patel et al. (EMNLP) | "Across all four models and benchmarks, there are 454 discordant instances. 64.3% … HA wins … 405 instances (64.7% HA wins, 35.3% AA wins)." | Exact | as quoted | same |
| B-36 | Patel et al. (EMNLP) | Claude 4.5 Sonnet, GPT-5, GLM 4.7, MiniMax M2.5 in SWE-Agent; judged by DeepSeek-V4 Pro & Kimi K2.6 | Exact. DeepSeek-V4 Pro is the main judge; Kimi K2.6 is a robustness re-run. 50 judge labels were checked by hand | "We use SWE-Agent … as the scaffolding framework for all models"; "we manually check a subset of 50 LLM-judge labels" | same |
| B-37 | Patel et al. (EMNLP) | Funding quote (NSF IIS-2340345, NSF CAREER 2145542, Coefficient Giving, NYU HPC) | Exact | as quoted | same |
| B-38 | Patel et al. (EMNLP) | Significant "p = 0.007" | Roughly right, but it is **misused**. p = 0.007 is the overall likelihood-ratio test of a logistic regression asking *which features* predict an HA win among discordant pairs (McFadden R² = 0.069). It is not a test that agent-built code does worse. No test of the HA–AA resolve-rate gap is printed | "McFadden R2 = 0.069, LR χ2(18) = 36.1, p = 0.007" | same |
| B-39 | Patel et al. (EMNLP) | N ≥ 200 "with 454 discordant instances" | Roughly right. The 454 pool four models' runs on overlapping instances, so they are not independent tasks. The shared subsets are small (FeatBench 16). Setting: constructed benchmark from SWE-Bench Verified/Multilingual/Pro and FeatBench (1,377 filtered instances). Gaps are in percentage points ("up to 13.1%") | "our smallest overlap set of 16 instances"; "We source a total of 1,377 instances" | same |
| B-40 | He et al. 2607.01904 | /pdf/ link, "v1 submitted '2 Jul 2026'" | Exact for the date (arXiv API v1 2026-07-02). Rule (c): /pdf/ serves v3 (10 Nov 2026), and earlier checks used v2 HTML | "arXiv:2607.01904v3 [cs.SE] 10 Nov 2026" | https://arxiv.org/pdf/2607.01904 |
| B-41 | He et al. | 802 developers; 196,212 PRs; 564 developers, "451 adopt … 113 never" | Exact (= C-211 for 564). The "451 … 113" wording is paraphrased; the source says "451 adopters and 113 never-adopters" | "keeps the 564 developers with at least three active months (451 adopters and 113 never-adopters)" | same |
| B-42 | He et al. | "30.2% of them carrying the created-by-ai label" | Roughly right: the value is in Table V, but the quoted words are not in the paper (rule a) | Table V: "AI-authored (created-by-ai) 30.2%" | same |
| B-43 | He et al. | Jan 2024–Apr 2026; Cursor and Claude Code incl. Opus 4.5 and 4.6; CMU & Stanford | Exact (affiliation caveats in C-271) | "window also spans the Opus 4.5 and 4.6 model generations" | same |
| B-44 | Xia & Miller | Portal quote "Repositories. 182. Commits. 332,241. Agentic commit share. 9.2% Tracked line survival. 65.8%" | **Not in source** (except 182). Not in the portal's static text, a live fetch of the portal, or the paper. It may come from the JS-rendered interactive chart, which could not be read. The paper gives line survival as agentic 75.8% vs human 65.6% (C-014). 65.8% is unlabelled and close to the human figure | static portal: "182 public GitHub repositories"; live fetch: the 332,241, 9.2% and 65.8% figures are absent | https://post-merge-reality.github.io/ |
| B-45 | Xia & Miller | "30K+ agentic commits", "121M+ lifecycle lines tracked", "143K+ security & dependency findings" | Exact | "30K+ agentic commits 121M+ lifecycle lines tracked … 143K+ security & dependency findings" | same |
| B-46 | Xia & Miller | "We conduct our longitudinal analysis over an observation window from May 1st 2025 to May 31st 2026." | Exact | as quoted | https://arxiv.org/html/2607.09902v1 |
| B-47 | Xia & Miller | Cox PH, Fine-Gray, Poisson GLMM, lagged panel; repo clustering / random intercepts | Exact (stratified by repo, clustered SEs; lagged binomial GLMM) | "stratification by repository in the Cox and Fine-Gray models … and a repository random intercept in the Poisson GLMMs" | same |
| B-48 | Xia & Miller | UIUC & GWU; independent | Exact for affiliations; no funding statement found | "University of Illinois Urbana-Champaign"; "George Washington University" | portal |
| B-49 | Kraishan | "This paper studies 37,623 provenance-labeled pull requests (PRs) from five commercial agents (…)" | Exact (the sentence goes on "and a matched human baseline") | as quoted | https://arxiv.org/pdf/2609.17598 |
| B-50 | Kraishan | 33,596 / 4,027 / 2,807 / 810 / 26,283 / 8,933 / 1,348,822; Dec 2024–Jul 2025 | Exact (= C-189 to C-191) | – | same |
| B-51 | Kraishan | Design: matched within-repository, same-window comparison | Roughly right / **overstated**. Only the human sample is restricted to the 810 repos. Agent PRs from all repos stay in ("additional within-agent power"; Codex revert n = 17,756 > the 9,750 agent PRs in matched repos). Revert tests are pooled χ²/Fisher with no repo fixed effects. A "revert" is any message-flagged revert commit touching the PR's *most-changed file* within 90 days: a file-level proxy, not a revert of that PR (Flag 5, rule i) | "for merged PRs, for commits touching the PR's most-changed file during the 90 days after merge. The follow-up query also flags revert-style commits by message" | same |
| B-52 | Kraishan | Texas Tech; independent; BH-adjusted | Exact for affiliation and BH. No funding statement (C-192) | "corrected with the Benjamini–Hochberg procedure" | same |
| B-53 | Takerngsaksiri et al. | "In this paper, we follow 6,774 merged agent PRs across five AI coding agents"; 891 / 4,505 / 2,012 / 5,044 / 4,063; ≥500 stars; 2025 | Exact (= C-772, C-917) | as quoted | https://arxiv.org/pdf/2609.26847 |
| B-54 | Takerngsaksiri et al. | /pdf/ link, "v1 submitted '22 Sep 2026'" | Exact for v1 date. Rule (c): /pdf/ serves v2 (24 Sep 2026) | "arXiv:2609.26847v2 [cs.SE] 24 Sep 2026" | same |
| B-55 | Takerngsaksiri et al. | Claude Opus 4.8 LLM judge | Exact. The judge is an Anthropic model, and Claude Code is one of the studied agents | "An LLM judge (Claude Opus 4.8, temperature=0)" | same |
| B-56 | Takerngsaksiri et al. | Funding: "The review and acquisition of funding was done by Scott Barnett." | Roughly right. That sentence is from the Author Contributions section; the real funder is left out (as C-773) | "This work is supported by the Australian Composites Manufacturing CRC under Grant Number: HPN003 – ForgeX.ai" | same |
| B-57 | Takerngsaksiri et al. | Design: "within-repo conditional logistic regression controlling for size/files" for the agent-vs-human comparison | Roughly right. The agent-vs-human headline is a Mantel–Haenszel OR stratified over 218 repos, not adjusted for size. The conditional logistic regression (Eq. 1) models merge-time signals | "the Mantel–Haenszel odds ratio … stratified over the 218 repositories … is 1.62 (95 % CI=1.10–2.39, p=0.015)" | same |
| B-58 | Qi et al. | "From the 71,677 agent PRs of AIDev v4, … select 1,262 performance issues fixed by six agents in 582 repositories." | Exact | as quoted | https://arxiv.org/pdf/2609.37985 |
| B-59 | Qi et al. | "Of 30 re-executed merged fixes" and "23 re-executed rejected claims" | Roughly right. The second is Exact. The first is not verbatim (rule a). 30 rejected fixes were attempted, 23 ran, 6 held. Of 30 merged, 18 met the delivery criterion; 9 showed no significant gain or regressed | "re-execute 23 rejected and 30 merged fixes"; "of 30 merged fixes, of which 18 met our delivery criterion" | same |
| B-60 | Qi et al. | Six agents incl. Jules; affiliations; "The authors declare no conflict of interest." | Exact | as quoted | same |
| B-61 | Qi et al. | Design: within-repo regression "holding author association, size, and repo fixed" | Roughly right. The within-repo comparison sets merged against rejected agent fixes in 74 repos (outcome: acceptance). There is no AI-vs-human comparison; the only human figure comes from another study (Zhao et al. 2023, C-864) | "the within-repository comparison contrasts the merged and rejected fixes of the 74 repositories that hold both outcomes" | same |
| B-62 | Hill | Title "Specification Artifacts in Open-Source Pull Request Workflows Do Not Reduce Defects" | Roughly right: the subtitle ": An Empirical Test of Spec-Driven Development Claims" is dropped | full title on the PDF | https://drops.dagstuhl.de/entities/document/10.4230/LIPIcs.ESEM.2026.84 |
| B-63 | Hill | Oct 5, 2026 | Exact for the LIPIcs publication. The landing page lists a "Full Version" on Zenodo (record 19432099) that may be earlier (not checked; rule e) | "Publication Date: 2026-10-05" | same |
| B-64 | Hill | "We test five hypotheses … 88,052 pull requests across 119 open-source repositories." "We score 25,209 artifacts …" | Exact | as quoted | PDF (sources/drops…ESEM.2026.84.pdf.txt) |
| B-65 | Hill | Within-author fixed effects and PSM on JIT risk profiles | Exact | "After propensity score matching on just-in-time risk profiles"; "within-author fixed effects" | same |
| B-66 | Hill | Population "AI-tagged PRs vs. non-AI repositories" | Roughly right / misframed (Flag 5). The treatment is *specification artifacts* (spec'd vs unspec'd PRs). AI is only a subgroup: 5,989 AI-tagged PRs, found with 98.8% precision and **24.2% recall**. "Zero AI-tagged repos" means no *detected* AI | "the combined classifier achieves 98.8% precision (1 false positive) but 24.2% recall" | same |
| B-67 | Hill | Independent researcher; not vendor-funded | Exact for affiliation; no funding statement. Claude Haiku (Anthropic) scores spec quality (human agreement ρ = 0.42 on 38 PRs) | "Brenn Hill, Independent Researcher, Germany" | same |
| B-68 | De Michele & Tantithamthavorn | "We present the first large-scale study of documentation co-change … 29,669 PRs from 2,585 repositories, 63.2% …" | Exact (= C-645, C-947) | as quoted | https://arxiv.org/pdf/2610.27381 |
| B-69 | De Michele & Tantithamthavorn | 19,881 merged PRs, 1,513 repos, 177,743 code-file changes, 4,526 bug-fix PRs, 24 Dec 2024–4 Aug 2025; Monash | Exact | "All other analyses use the 19,881 merged PRs (1,513 repositories; 177,743 code-file changes), whose 4,526 bug-fix PRs" | same |
| B-70 | De Michele & Tantithamthavorn | Design: exposure-controlled, repo fixed effects, clustered logistic regression | Roughly right. The repo-FE model is for *later documentation*. The fix outcome is reported "descriptively, without independence-based tests". Fixes are linked by same file and later merge time ("temporal, not causal"). No human baseline (Flag 5, rule i) | "we report file-level rates descriptively, without independence-based tests. This attribution is temporal, not causal" | same |
| B-71 | Patel et al. (Foresight-SWE) | Patel, Liao, Henderson, He, Chen; Oct 31, 2026; NYU, Princeton, Stanford | Exact | "arXiv:2611.01181v1 [cs.SE] 31 Oct 2026" | https://arxiv.org/pdf/2611.01181 |
| B-72 | Patel et al. (Foresight-SWE) | "Among the 212 instances, 124 are classified as major, 83 as minor, and 5 as critical" | Exact. Severity is labelled by an LLM judge | "We use LLM-as-a-judge to annotate each instance." | same |
| B-73 | Patel et al. (Foresight-SWE) | "The initial pool … had 11,609 candidates across 35 repositories and four programming languages" | Exact. Left out: 492 pairs survive validation before the 212 are chosen | "We start from 11,609 candidate PR pairs, of which 492 remain" | same |
| B-74 | Patel et al. (Foresight-SWE) | SZZ tested on "376 instances across 46 repositories … 2.8% of all mined instances" | Exact. The linking precision is in the source but not in r6's row: SZZ is wrong on 34.4% of 262 proposals; after the LLM-judge panel, contamination is 7.8% (95% CI 4.6–12.9). End-to-end hand check: 90.9% of a 10% sample valid (rule i) | "a contamination rate of 34.4% … falls from 34.4% to 7.8% (95% CI [4.6, 12.9])" | same |
| B-75 | Patel et al. (Foresight-SWE) | 11 models "in Codex & Claude Code harnesses" | Roughly right. Only the 5 closed models use native harnesses; the 6 open-weight models (Qwen, DeepSeek) run in mini-swe-agent | "Open-weight models … we evaluate them under a common scaffold using mini-swe-agent" | same |
| B-76 | Patel et al. (Foresight-SWE) | Not funded or run by vendors | Roughly right: the paper has no funding or acknowledgment statement, so it cannot be confirmed | – | same |

**Verdict counts (76 rows):** Exact 53 · Roughly right 22 (B-8, a version-citation breach, and B-26, a missing N, are counted here) · Not in source 1 (B-44) · Contradicted 0 · Unverifiable 0. Several Exact rows rely on earlier checks.

## Ratings

| Study | r6 rating | Proposed | Why |
| --- | --- | --- | --- |
| Cynthia et al. | Moderate | **Weak** | Two criteria are missing by r6's own description: no controlled comparison (no human baseline) and no significant result (Kruskal–Wallis n.s.). The rating contradicts its own reasons |
| Peralta et al. | Moderate | **Weak** | Descriptive dual coding with no control group and no significance test, so two criteria are missing |
| Abujadallah et al. | Moderate | **Weak** | Descriptive qualitative coding of 306 rejected PRs with no tests and no control, so two are missing |
| Patel et al. (EMNLP) | Strong | **Moderate** | The design is controlled, but the "significant p = 0.007" tests whether features predict which condition wins, not whether agent code does worse. No test of the HA–AA gap is printed (rule b forbids adding one). N = 454 pools four models over shared instances. Setting is a constructed benchmark |
| Kraishan | Strong | **Moderate** | It is not a matched within-repo design with fixed effects: agent PRs from non-matched repos are included and tests are pooled χ²/Fisher. The outcome is a file-level revert proxy. Single author |
| Qi et al. | Strong | **Moderate** (Weak for its post-merge part) | The within-repo design compares merged with rejected agent fixes (acceptance), not AI with human or post-merge outcomes. The re-execution of merged fixes is N = 30 |
| De Michele & Tantithamthavorn | Strong | **Moderate** | Observational with no human baseline. The fix outcome is untested and linked by time and file. The repo-FE model concerns documentation, not defects |
| Patel et al. (Foresight-SWE) | Strong | **Moderate** | No significance test printed ("large consistent effects" is r6's wording). N = 212, just above the threshold. The paper has no funding statement. It also does not compare AI and human defect introduction |
| Risse & Böhme | Moderate | (n/a) | The rating isn't based on the rubric. Under the rubric it would be Strong (controlled, ≥ 600 fix commits, EU-funded, p < 0.01), but it measures BIC *location*, not AI-written defects. Better marked "not applicable" |
| Takerngsaksiri et al. | Strong | Strong (borderline) | The within-repo Mantel–Haenszel design over 218 repos with p = 0.015 meets the rubric. But it rests on 74 vs 95 verified-fix events, is unadjusted for size, and the judge is an Anthropic model with Claude Code among the agents studied |
| Xia & Miller | Strong | Strong (borderline) | The repo-stratified Cox/Fine-Gray design is acceptable. The headline corrective sHR CI is 1.02–2.08 and overall survival is null (C-014) |
| He et al. | Strong | Agree (rubric met) | The defect proxy is P(PR is a revert), not reverts of AI changes (C-213) |
| GitClear, Ogenrwot, Zhong, Hill | Weak / Moderate / Moderate / Moderate | Agree | – |

## Flags

### 1. Too-neat support for either side
- **"AI causes more rework":** Patel et al. EMNLP rated Strong on a p-value that does not test AI vs human (B-38). Kraishan's "revert" counts any revert on the PR's most-changed file (B-51). De Michele's "followed by fix" is same-file and time-based, "not causal" (B-70). GitClear's calendar-year signals are filed as AI rework (B-5).
- **"No difference / AI fine":** Cynthia's non-significant per-KLOC test has no human baseline, so it cannot show agents match humans (B-16). Hill's null result is about specification artifacts, not AI vs human (B-66). Ogenrwot's "smaller, localized" agent PRs are merged-only size measures with no outcome (B-12).

### 2. "Strong" ratings resting on vendor ties or small samples
- Patel EMNLP: rests on pooled discordant model runs and FeatBench subsets as small as 16 (B-39).
- Qi: the post-merge part (re-execution) is N = 30 merged / 23 rejected (B-59).
- Foresight-SWE: N = 212, no tests, no funding statement (B-76).
- Takerngsaksiri: the judge is Claude Opus 4.8, and Claude Code is a studied agent (B-55).
- Hill (Moderate): the spec-quality scorer is Claude Haiku.

### 3. Conclusions built by combining datasets or studies
- GitClear row merges two reports with different designs and units: 623M "changes" (report) and 600M+ "commits" (chart product) (B-1, B-3, B-5).
- Seven of the 15 non-GitClear rows (Ogenrwot, Cynthia, Peralta, Abujadallah, Kraishan, Takerngsaksiri, Qi) plus De Michele all draw on **AIDev**. They are not independent replications.
- Qi's only human baseline is from another study (Zhao et al. 2023; C-864; rule h).

### 4. Questions answered "not found"
- None in this range.

### 5. Framing that misstates what was measured
- **Risse & Böhme:** an AI *locating* bug-introducing commits, not writing them. r6 says so itself.
- **Zhong et al.:** adoption of AI *reviewer* suggestions, not AI-written code (B-19). Cursor and Greptile are added to the agent list (B-20).
- **Abujadallah, Peralta:** rejected or closed PRs, not post-merge outcomes.
- **Ogenrwot:** PR structure only (B-12).
- **Cynthia:** static issues in the merged diff, not later defects (B-16).
- **Kraishan:** a revert of the most-changed file presented as a revert of the PR (B-51).
- **De Michele:** a same-file later fix presented as a fix following drift (B-70).
- **Hill:** spec-artifact study presented as AI-tagged vs non-AI; AI detection has 24.2% recall (B-66).
- **Foresight-SWE:** every PR1 is human-written. The benchmark measures whether agents *avoid* defects humans introduced, not how often agents introduce defects.
- **Qi:** acceptance of agent performance fixes (B-61).

### Rule breaches (r6 extras)
- **(a)** Non-verbatim text in quotation marks: B-42 (He, "30.2% of them carrying…"), B-59 (Qi, "Of 30 re-executed merged fixes").
- **(c)** /pdf/ links serve later versions than the v1 named: He (v3), Takerngsaksiri (v2). Ogenrwot is cited as both /html/ and /pdf/ (same v3). Risse is v2 of 2; Zhong is v1 of 3.
- **(d)** Risse row has no N (B-26). GitClear mixes units (changes vs commits).
- **(e)** Hill's Zenodo full version may predate 5 Oct 2026 (not checked).
- **(i)** The registry rarely states the linking method or its precision, though sources print them:
  - Kraishan: message-flagged revert on the most-changed file.
  - De Michele: same file, later merge.
  - Takerngsaksiri: file overlap plus Claude Opus 4.8 judge.
  - Foresight-SWE: SZZ 34.4% wrong, 7.8% after judges, 90.9% hand-check validity.
  - Hill: AI-tag precision 98.8%, recall 24.2%; SZZ (no precision given).
  - Patel EMNLP: 50 hand-checked judge labels.
- **(j)** GitClear publishes no data or method (the PDF is gated) and sells developer analytics. Count it as non-primary.

## New primary sources (not in evidence.md Part 4)
- Zhong, Noei, Zou & Adams, "Human-AI Synergy in Agentic Code Review" (arXiv 2603.15911; v1 16 Mar 2026, 3 versions)
- Risse & Böhme, "LLM-Based Agents for Identifying Bug-Introducing Commits" (arXiv 2603.29378; v1 31 Mar 2026, cited v2)
- Patel, Hou, Purohit, Xu, Pan, He & Chen, "Is Agent Code Less Maintainable Than Human Code?" (EMNLP 2026, ACL Anthology 2026.emnlp-main.2528; arXiv 2606.21804, v1 19 Jun 2026)
- Hill, "Specification Artifacts in Open-Source Pull Request Workflows Do Not Reduce Defects: An Empirical Test of Spec-Driven Development Claims" (ESEM 2026, LIPIcs 10.4230/LIPIcs.ESEM.2026.84)
- Patel, Liao, Henderson, He & Chen, "Do Coding Agents Catch Their Own Bugs? (They Don't.)" / Foresight-SWE (arXiv 2611.01181, v1 31 Oct 2026)
- GitClear "The Maintainability Gap" (= "GitClear 2026 page") and the Jan 2026 report (= GitClear 2026c) are already listed. The research-list page is a secondary index.

## Not checked
- Xia & Miller portal figures 332,241 / 9.2% / 65.8%. These may sit in the JS-rendered interactive chart, which is not in the static HTML or the WebFetch text. I did not try to render it.
- Whether the Risse & Böhme quote appears in v1. Only v2 is local.
- Date of Hill's Zenodo "Full Version" (record 19432099).
- Claims already settled in evidence.md (Ogenrwot N, Peralta, Abujadallah, Kraishan numbers, Takerngsaksiri numbers, He et al. affiliations): only differences were checked.
- The GitClear Jan 2026 full PDF, which is behind an email form.
