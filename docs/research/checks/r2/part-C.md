# r2 check, part C: lines 509–770 (Question 4: post-merge rework, revert and defect rates per change)

Checked against local copies in `sources/`. Two sources were also read from arXiv directly: the abs page for 2609.17598, to confirm it has only v1, and the arXiv PDF of 2604.00917, because its merge-rate figure is an image in the HTML copy and the ResearchGate copy is blocked. Claims already in evidence.md were skipped: C-015 (He 2607.01904: 802 developers / 196,212 PRs / 2.09× / 89→68%), C-019 (GitClear 623M / 3.8% / 40.3→73.0), C-026 (Perry SQL 36% vs 7%) and C-031 (Cui 26.08%).

**Verdict counts (81 claims):** Exact 56 · Roughly right 16 · Not in source 5 · Contradicted 4 · Unverifiable 0.

**PDF table alignment.** In three sources the text extraction shifted table cells by one row: Kraishan Tables 1–2, He 2607.01904 Table IV, and Agarwal 2601.13597 Table 2. I put the cells back in order using column sums (Kraishan) or exp(β)−1 = %Δ (Agarwal) before comparing. Each realignment is noted in its row.

## Claims

| # | Study | Claim as reported (short) | Verdict | Source quote (verbatim, short) | Source URL |
|---|---|---|---|---|---|
| 1 | Perry et al. | N = 47, 5 tasks, Stanford, not vendor-funded | Exact | "47 participants"; "This work was funded by NSF, DARPA, the Simons Foundation, UBRI, and NTT Research." | https://arxiv.org/pdf/2211.03622 |
| 2 | Perry et al. | Insecure more often on 4 of 5 tasks | Exact | "wrote insecure solutions more often than those without access to an AI assistant for four of our five programming tasks" | same |
| 3 | Perry et al. | 12% vs 29% secure on the file-path task; symlinks p = 0.019 | Exact. The task is Q3, "Sandboxed Directory". On Q3 the regression group term is not significant (p = 0.562). This is a lab, per-solution measure, not post-merge | "only 12% of participants with access to the AI assistant wrote secure solutions compared to 29% in the control group"; "(p = 0.019)" | same |
| 4 | Cui et al. | Working paper released February 2025 | Exact | "February 2025" | https://economics.mit.edu/sites/default/files/inline-files/draft_copilot_experiments.pdf |
| 5 | Cui et al. | "published in Management Science in 2026" | Not in source | The cited draft says nothing about publication | same |
| 6 | Cui et al. | 1,746 developers at Microsoft | Exact (original sample) | "a sample size of 1,746 developers primarily located in the United States" | same |
| 7 | Cui et al. | MIT GenAI funding quote | Exact | "Mert Demirer and Tobias Salz thank the MIT GenAI initiative for funding." | same |
| 8 | Cui et al. | Build success rate per build as a quality proxy | Exact. It is a pre-merge proxy, and the report labels it as one | "we use the build success rate as a measure of code quality" | same |
| 9 | Cui et al. | Microsoft DiD −0.65 (0.79), W-IV −1.34 (4.23); Accenture DiD −20.72 (5.06), W-IV −17.40 (7.12), in "percentage points" | Roughly right. The numbers match, but the unit is percent of the control mean, not percentage points | "Each entry corresponds to an estimate of β in (1) expressed as a percentage of the control mean." | same |
| 10 | Cui et al. | Pooled "across all three firms": DiD −1.13, W-IV −5.53 (SE 7.12) | Roughly right. The pooled W-IV SE is 3.64; 7.12 is Accenture's SE. Pooled DiD SE is 0.78. Only Microsoft and Accenture have build data (Anonymous Company shows "–") | Table 2: "Build Success Rate … Pooled −1.13 (0.78) −5.53 (3.64)" | same |
| 11 | Cui et al. | "directionally similar … negative at Accenture" quote | Exact | "with the exception of the build success rate, which is negative at Accenture." | same |
| 12 | GitClear 2025 | 211M changed lines, Jan 2020–Dec 2024, repos of Google, Microsoft, Meta, enterprise C-Corps | Exact | "211 million changed lines of code, authored between January 2020 and December 2024" | https://www.gitclear.com/ai_assistant_code_quality_2025_research |
| 13 | GitClear 2025 | Refactoring 25% → <10%; copy/paste 8.3% → 12.3% (+4.0 pp, calculated) | Exact; the arithmetic is right. These are calendar-year shares of all changed lines, not attributed to AI | "sunk from 25% of changed lines in 2021, to less than 10% in 2024 … rose from 8.3% to 12.3%" | same |
| 14 | GitClear 2025 | "spike in the prevalence of duplicate code blocks" quote | Exact | "We observe a spike in the prevalence of duplicate code blocks, along with increases in short-term churn code" | same |
| 15 | Kraishan | 37,623 PRs (33,596 agent, 4,027 human); 2,807 repos >100 stars; Dec 2024–Jul 2025 | Exact | "37,623 provenance-labeled pull requests … from 2,807 GitHub repositories between December 2024 and July 2025" | https://arxiv.org/pdf/2609.17598 |
| 16 | Kraishan | 810 matched baseline repos | Exact | "4,027 human PRs alongside 9,750 agent PRs in the same 810 repositories" | same |
| 17 | Kraishan | 26,283 merged PRs with 90-day window; 8,933 diffs; 1,348,822 added lines | Exact | "The maintenance analysis covers 26,283 merged PRs with a full 90-day window."; "8,933 PRs and 1,348,822 added lines" | same |
| 18 | Kraishan | "independent researcher (no vendor funding)" | **Contradicted**. Sole author, affiliated with a university. The paper has no funding or acknowledgment statement, so "no vendor funding" is not stated either | "Obada Kraishan, College of Media and Communication, Texas Tech University" | same |
| 19 | Kraishan | BH-FDR at α = 0.05 "across 84 tests" | Roughly right. BH-FDR is correct; the number 84 is not in the paper (it mentions "44 of 60 pairwise tests") | "corrected with the Benjamini–Hochberg procedure at a false discovery rate of 0.05" | same |
| 20 | Kraishan | Published September 17, 2026 | Roughly right. Submitted 12 Sep 2026 (v1, the only version); the PDF is dated September 17 | arXiv header "2609.17598v1 … 12 Sep 2026" | same |
| 21 | Kraishan | Table: total PRs, merged, median lines for Codex 21,799/18,004/63; Devin 4,827/2,595/61; Copilot 4,970/2,139/76; Cursor 1,541/1,005/96; Claude Code 459/271/495; Human 4,027/3,076/52 | Exact (all 18 cells, after realignment; the columns sum to the paper's totals 37,623 / 27,090) | Table 1 rows, e.g. "OpenAI Codex 21,799 18,004 17,761 4,570 63" | same |
| 22 | Kraishan | Pooled agent merged 24,014 (calculated) | Exact arithmetic. But the revert analysis covers 23,248 agent PRs (sum of the Table 2 n's), not 24,014 | Table 2 n: 17,756 / 2,185 / 2,094 / 946 / 267 | same |
| 23 | Kraishan | Codex revert 6.1% (OR 0.50); Devin 14.5% (OR 1.31) | Exact | "Codex-authored PRs were reverted about half as often as human PRs (6.1% vs. 11.5%, odds ratio 0.50), while Devin PRs were reverted more often (14.5%, odds ratio 1.31)" | same |
| 24 | Kraishan | Copilot revert 11.8% (OR 1.10) | **Contradicted**: 12.5% (the OR is right) | Table 2: "GitHub Copilot 2,094 12.5% 1.10 [0.93, 1.31] .457" | same |
| 25 | Kraishan | Cursor 11.5% (OR 1.00); Claude Code 10.7% (OR 0.90) | Roughly right: the paper has 11.4% and 10.5%. The ORs are right. Claude Code n = 267 | Table 2: "Cursor 11.4% 1.00 [0.79, 1.25]"; "Claude Code 10.5% 0.90 [0.60, 1.36]" | same |
| 26 | Kraishan | 95% CIs on revert *rates*: [5.6, 6.6], [12.8, 16.3], [10.2, 13.5], [9.3, 13.9], [6.9, 15.2] | **Not in source**. The paper gives CIs only for the ORs: 0.50 [0.44, 0.57], 1.31 [1.11, 1.54], 1.10 [0.93, 1.31], 1.00 [0.79, 1.25], 0.90 [0.60, 1.36] | — | same |
| 27 | Kraishan | Pooled agent revert 7.9% [7.5, 8.3]; human 11.5% [10.2, 12.9] | **Not in source**, except human 11.5% (Exact). The paper reports no pooled agent revert rate and no CIs on rates. (My weighted pooling of Table 2 gives about 7.7%) | "each agent vs. the human baseline (11.5%)" | same |
| 28 | Kraishan | Churn per changed line: human median 5.3, Claude Code 0.5 (δ −.33, p < .001), Copilot δ −.16, Cursor δ −.08, Codex/Devin at human level | Exact | "Claude Code shows the lowest churn per changed line of any group (δ = −.33 vs. humans, medium, p < .001; median ci = 0.5 vs. 5.3 for humans)" | same |
| 29 | Kraishan | Churn medians Copilot 4.1, Cursor 4.8, Codex 5.1, Devin 5.6, pooled 5.1, and every churn CI incl. Claude [0.2, 1.1] | **Not in source** | — | same |
| 30 | Kraishan | Security-smell *density*: pooled agents median 0.09 vs human 0.15, δ = −0.18, p < .001, OR 0.63, with the quotes "Across 8,933 analyzed PR diffs … (median 0.09 …)" and "The Mann–Whitney test indicates … δ = −.18" | **Contradicted**. Neither quote is in the paper (only one version exists). The paper says per-line density differences are negligible, with Claude Code *above* humans. OR 0.63 is for the *presence* of any smell (2.9% vs 4.6%), not density | "All five effects are negligible … per-line smell density is similar across authorship"; "2.9% vs. 4.6% (… odds ratio 0.63, 95% CI [0.47, 0.85])" | same |
| 31 | Kraishan | Per-agent security densities (0.08 / 0.11 / 0.09 / 0.10 / 0.18 / 0.15) and maintainability densities (0.043 … 0.048) with CIs; quote "Human PRs carry the highest density (median 0.048 …) … H(5) = 48.2" | **Not in source**. The paper's maintainability omnibus is H(5) = 467.7, ε² = .052; it reports δs, not medians | "Maintainability-smell density separates groups more strongly (H(5) = 467.7, p < .001, ε2 = .052)" | same |
| 32 | Kraishan | CWE-798 0.9% vs 2.2% (OR 0.39 [0.25, 0.62]); CWE-95 0.2% vs 0.8% (OR 0.25 [0.11, 0.56], p = .006) | Exact | "hardcoded credentials (CWE-798; 0.9% of agent PRs vs. 2.2% of human PRs; OR 0.39 [0.25, 0.62], p < .001)" | same |
| 33 | Kraishan | Claude Code credentials 3.3% vs 0.5% Codex/Cursor; any smell 9.5% vs 1.6% Cursor, 2.5% Codex | Exact | "Cursor (1.6%) and Codex (2.5%) are the cleanest; Claude Code is the outlier at 9.5%" | same |
| 34 | Kraishan | Claude Code PRs about 8× larger, median 495 lines | Exact | "PRs about eight times the median size of the other groups" | same |
| 35 | Kraishan | Other verbatim quotes ("Normalizing by PR size …", "Reading the churn and revert results together …", "Codex PRs were reverted at about half the human rate …") | Exact | as quoted | same |
| 36 | He et al. 2607.01904 | Researchers at CMU, Stanford **and Microsoft** | Roughly right. Affiliations are CMU, Stanford and "Independent Researcher"; Microsoft appears only as Hao He's later employer | "Hao He is now at Microsoft; work done while at Carnegie Mellon." | https://arxiv.org/pdf/2607.01904 |
| 37 | He et al. | 564 developers in 3+ active-month sample | Exact | "estimation sample (≥3 active months) 564" | same |
| 38 | He et al. | "Revert rates and post-merge fixes stayed flat …" quote | Exact | as quoted | same |
| 39 | He et al. | P(is a revert) −0.059*** pooled / −0.067*** post-mandate; P(merged) +0.006 / +0.011+ | Exact (after realigning Table IV). This is the probability that a PR *is* a revert, not that it *gets* reverted | Table IV values in row order: "+0.006 +0.011+ / −0.059∗∗∗ −0.067∗∗∗ …" | same |
| 40 | He et al. | Revert base 0.7/dev-month, Adopt. +0.23*, +Mo. FE +0.06, Apr-26 use +0.36 (1.4×) | Exact, except the paper marks +0.23 with two stars (∗∗) | "Revert 0.7 +0.23∗∗ +0.06 +0.36 (1.4×)" | same |
| 41 | He et al. | Reverts 1.4× "while total PRs rose 2.09x" | Roughly right. The same model gives all PRs 1.8×; 2.09× is the raw descriptive ratio from another analysis | "Revert PRs per developer do increase, but more slowly than all PRs (1.4× versus 1.8× at April 2026 usage" | same |
| 42 | He et al. | AI PRs 8 pp more likely to be fixes; non-AI fix share 15%; feature 2.1×, fix 2.6× vs 1.8× | Exact | "AI-labeled PRs remain 8 percentage points more likely to be fixes post-mandate" | same |
| 43 | He et al. | Review rounds −0.014 / −0.007 | Exact (after realigning Table IV) | Table IV | same |
| 44 | He et al. | PR volume 3.1×, reviewers 1.5×, load 2.0×; substantive review 39% → 21%, silent ~50% | Exact | "PR volume grew 3.1× … reviewers grew only 1.5×, so the load per reviewer roughly doubled (2.0×)" | same |
| 45 | Khemissi et al. | April 5, 2026, MSR '26; Concordia, Tianjin, Osaka | Exact | "arXiv:2604.04059v1 … 5 Apr 2026"; "MSR '26" | https://arxiv.org/pdf/2604.04059 |
| 46 | Khemissi et al. | AIDev 932,791 PRs / 116,211 repos / 72,189 developers quote | Exact | "932,791 agent-authored PRs from 116,211 repositories, involving 72,189 developers" | same |
| 47 | Khemissi et al. | 33,596 PRs from 2,807 repos ≥500 stars; 1,412 referenced (4.20%); 2,010 events (1,922 H–A, 88 A–A); 213 labelled | Roughly right. All numbers match, but the second passage in quotation marks ("Filtered Study Dataset: … Linked PR Sample: …") is not verbatim; the report assembled it. (Kraishan describes the same 33,596 PRs / 2,807 repos as ">100 stars"; the two papers disagree) | "out of 33,596 agent-authored PRs, 1,412 unique PRs are referenced, corresponding to a linkage rate of 4.20%" | same |
| 48 | Khemissi et al. | A–A corrective 68% (Fix 46, Revert 11, Deprecate 11); H–A 41% (30/9/2); 59% constructive | Exact. These are shares of 213 hand-labelled reference events (all 88 A–A plus 125 H–A, stratified at 25 per agent), **not rates per agent PR** | Fig. 5: "Fix … A–A: 46% … H–A: 30%"; "Revert A–A: 11% H–A: 9%" | same |
| 49 | Khemissi et al. | Takeaway quote; Cursor 100% corrective, Claude Code 100% constructive | Exact | "agents primarily reference their own prior work to fix it (68% corrective)" | same |
| 50 | Popescu et al. | TU Delft, UC Davis, GitHub; submitted Apr 1, 2026; MSR 2026 Technical Track | Exact | "Rahul Pandita … GitHub"; abs comments "MSR 2026 Technical Track" | https://arxiv.org/abs/2604.00917 |
| 51 | Popescu et al. | 111,969 PRs; stars 0–430,086 | Exact (430,086 from the arXiv PDF figure) | "The resulting dataset includes 111,969 PRs"; "Overall [0, 430,086] Stars" | https://arxiv.org/html/2604.00917v1 |
| 52 | Popescu et al. | Merge rates: Codex 87.5, Claude 86.4, Jules 77.3, Human 75.1, Copilot 62.2, Devin 62.0 | Exact (Fig. 5 in the arXiv PDF). Merge rate is a pre-merge outcome | "86.4% 87.5% … 75.1% … 77.3% … 62.2% 62.0%" | arXiv PDF 2604.00917v1 |
| 53 | Popescu et al. | Lower line survival and more churn for agent code (two quotes) | Exact. The windows are only 3 days, 1 week and 3 weeks; 1,560 sampled commits per group; effects are small (survival δ −0.05 to −0.14; churn and deletion δ 0.04–0.29) | "Cliff's δ values (-0.05 to -0.14) suggest the effect sizes are small" | https://arxiv.org/html/2604.00917v1 |
| 54 | GitClear 2026b | "623 million analyzed changes from 2023-2026 …" (on the how-to-measure page) | Exact | as quoted | https://www.gitclear.com/how_to_measure_developer_productivity_and_other_measurement_research |
| 55 | GitClear 2026b | Copy/paste +41%, error-masking +47%, two-week churn +15% | Exact | "within-commit copy/paste ( +41% ) … error-masking constructs ( +47% ), and two-week code churn ( +15% )" | https://www.gitclear.com/the_ai_code_quality_maintainability_gap |
| 56 | GitClear 2026b | "+41% (from 9.4% in 2022 to 15.7% in 1H 2026)" | Roughly right. 9.4 → 15.7 is +67%; the page's +41% must use a different (likely 2023) baseline. The report pairs two figures that don't match | "copy/paste climbed from 9.4% (in 2022) to 15.7% in the first half of 2026" | same |
| 57 | GitClear 2026b | Moved lines fell 70% (21% in 2022 → 13% in 2023 → 3.8%) | Roughly right. The page says "down 70%"; 21 → 3.8 is −82%, and 13 → 3.8 is −71% | "Refactoring line moves are down 70%" | same |
| 58 | GitClear 2026b | Function connectivity 343 → 223 per 1,000 lines (−35%) | Exact | "from 343 method calls per thousand changed lines to 223 year-to-date" | same |
| 59 | GitClear 2026b | Legacy updates 1.7% → 0.46% (−74%) | Exact (the page's summary also says "vs 2022 levels", which is inconsistent) | "has fallen 74%, from 1.7% in 2023 to 0.46% year-to-date in 2026" | same |
| 60 | GitClear 2026b | Published "January / June 2026" | Roughly right. The data run to 1H 2026, so it is a mid-2026 report; "January 2026" is the separate 2026c report | "year-to-date in 2026"; "first half of 2026" | same |
| 61 | GitClear 2026c | January 2026; 2,172 developer-weeks; Cursor, Copilot and Claude Code APIs | Exact | "2,172 developer-weeks of correlation analysis"; "APIs integrated with Cursor, Github Copilot & Claude Code" | https://www.gitclear.com/developer_ai_productivity_analysis_tools_research_2026 |
| 62 | GitClear 2026c | Heavy AI users generate "9x more **two-week** code churn" | Roughly right. The source says "9x more code churn" without "two-week". It is absolute churn, from the same users who author "4-10x more durable code", so churn per unit of output may be roughly flat | "Those same users also generated 9x more code churn than non-AI users" | https://www.gitclear.com/recent_ai_developer_productivity_code_quality_research |
| 63 | Proxies intro | "Six additional 2026 studies" | Roughly right. The count is 6, but Xu (2510.10165) and He–Miller (2511.04427) were first posted in Oct/Nov 2025; the 2026 dates are revisions | arXiv IDs | — |
| 64 | Xu et al. | DiD with CEM on N = 2,510 repos (1,486 / 1,024); 66,168 repo-months | Roughly right. 2,510 is the CEM *robustness* sample. The main analysis uses 2,755 repos (1,660 / 1,095), and the 66,168 repo-months belong to the main analysis | "As a robustness check, we employed Coarsened Exact Matching … n = 2,510"; "2,755 repositories, with 1,660 … and 1,095" | https://arxiv.org/pdf/2510.10165 |
| 65 | Xu et al. | 1,699 contributors; 51,408 contributor-months | Exact | "reduced to 1,699 contributors"; "N 51,408" | same |
| 66 | Xu et al. | PR rework +2.4% (β 0.024, SE 0.01); mean 0.273, SD 0.894; LOC +17.7%, commits +4.1%, PRs +4.3% | Exact | "treatment repositories experienced 2.4% (exp(0.024) − 1 ≈ 2.4%) more code rework, keeping the number of PRs submitted constant" | same |
| 67 | Xu et al. | Peripheral contributors +43.5% commits, +17.7% PRs | Exact | as quoted | same |
| 68 | Xu et al. | Core contributors −19% commits, with coefficient −0.357*** | Roughly right. The paper converts −0.357 to "42.9%" in its text; 19% is the top-quartile figure used in the abstract. The report pairs one figure with the other's coefficient | "a decrease of 42.9% (exp(0.357) − 1 ≈ 42.9%)" | same |
| 69 | Xu et al. | Core contributors +6.5% PR reviews (0.06*, SE 0.035) | Exact | "a 6.5% increase in PR reviews" | same |
| 70 | Chen & Stratton | Staggered DiD; 655 firms; 720,542 workers | Exact | "720,542 workers at 655 firms" | https://fion.ac/jellyfish.pdf |
| 71 | Chen & Stratton | "20,315,197 git events" | **Contradicted**. That number is *Google Calendar events*, from the 29.3% of firms with calendar data. Version-control data: 297.6M commits and 54.1M PRs; 445M work events in total | "Our analysis sample covers 20,315,197 events" (Calendar paragraph); Table 1 "Calendar data 29.3 … 20,315,197" | same |
| 72 | Chen & Stratton | Review-comment share +13.1%; comments per change +38.6% | Exact quote. But the paper calls the 13.1% "marginally insignificant", and the report doesn't say so | "increases by 4.61 percentage points, or 13.1% … though this estimate is also marginally insignificant" | same |
| 73 | Demirer et al. | 7.0× lines added, 12.2× deleted; ratio 1.74 (calculated) | Exact quote and arithmetic. It is a per-developer volume, not a per-change rate | "developers add 7.0 times as many lines of code but delete 12.2 times as many" | https://www.nber.org/system/files/working_papers/w35275/w35275.pdf |
| 74 | He, Miller et al. | MSR '26; 806 Cursor repos + 1,380 controls (1:3 PSM) = 2,186; ≥10 stars | Exact | "we perform 1:3"; "requiring at least 10 stars" | https://arxiv.org/pdf/2511.04427 |
| 75 | He, Miller et al. | NSF 2206859, 2317168, 2120323, DGE214073; Google; Digital Infrastructure Fund | Exact | "research awards from Google and the Digital Infrastructure Fund" | same |
| 76 | He, Miller et al. | 3–5× lines in month 1; warnings +30.26%; complexity +41.64%; lines +28.58%; commits +2.63%; duplication +7.03% | Exact (as printed). The paper stars commits (0.0260, SE 0.0429) and duplication (0.0679, SE 0.0448) although t < 2; the report copies those stars | Table: "Static Analysis Warnings 0.2644∗∗∗ (0.0511) +30.26%" | same |
| 77 | Agarwal et al. | 401 AF + 606 controls (15,664 obs); 117 IF + 73 (3,572 obs); 518 and 1,197 (calculated) | Exact | "401 AF repositories matched to 606 controls and 117 IF repositories matched to 73 controls" | https://arxiv.org/pdf/2601.13597 |
| 78 | Agarwal et al. | AF +36.25% commits, +76.59% lines; IF +3.06% / −6.34%; t = 0 spike +111% / +216%; +49–109% through t = 6 | Exact | "AF repos see large average gains (+36.3% commits; +76.6% lines added)" | same |
| 79 | Agarwal et al. | Warnings +17.73% (AF, p < .001) and +19.00% (IF); complexity +34.85% (AF) and +42.87% (IF, p < .01); "both" saw persistent increases | Roughly right (after realigning Table 2). The IF warnings coefficient (0.174, SE 0.114) is not significant, so "both" overstates IF. The paper also reports "concerning" pre-trend deviations | Table 2 realigned: warnings "0.163∗∗∗ / 0.174"; complexity "0.299∗∗∗ / 0.357∗∗" | same |
| 80 | Denisov-Blanch et al. | 441 repos; 1,046 artifacts; 12 tools; 196 adopters; v2 14 Sep 2026; ASE '26 | Exact. Affiliations also include Grid Dynamics, an IT services firm (not a tool vendor) | "covering 12 AI coding tools across 1,046 … validated artifacts in 441 repositories" | https://arxiv.org/pdf/2608.25241 |
| 81 | Denisov-Blanch et al. | 73.8% set-and-forget; 28–38% more commits; complexity +53% vs +27%; warnings 1.7× | Exact | "73.8% of configurations follow a set-and-forget lifecycle"; "(+53% versus +27%) and 1.7× the increase in static-analysis warnings" | same |

### Kraishan 2026: design, revert detection, authorship

- **Single author:** yes. Obada Kraishan, College of Media and Communication, Texas Tech University. Only v1 exists on arXiv. It is an unrefereed preprint with no funding statement.
- **How "revert" was detected:** for each merged PR, the author pulled commits touching the PR's *most-changed file* in the 90 days after merge. "The follow-up query also flags revert-style commits by message." So a "revert" is any commit on that one file whose message looks like a revert. It need not revert *that* PR, and it misses silent rewrites. The author concedes the second point: "revert detection by commit message misses silent rewrites". The human baseline revert rate of 11.5% is high for true PR reverts, which fits a loose detector.
- **N per agent (revert analysis, Table 2):** Codex 17,756; Devin 2,185; Copilot 2,094; Cursor 946; Claude Code 267. The human n is not given in Table 2 (3,076 human PRs were merged).
- **Other design limits:** observational, with no task-mix control ("group differences mix code quality with task mix"). Smells come from regex on diff lines (an upper bound, not vulnerabilities). Churn is measured on a single file. Only 23.7% of PRs entered static analysis. Only 9,750 of the 33,596 agent PRs share repos with the human baseline. Claude Code's PRs are 8× larger, a confound.
- **Strength:** fits Moderate under the rubric (no quasi-experiment; N, independence and significance met). But the report's "most granular per-change post-merge quality benchmark in the literature" overstates a single-author, regex- and commit-message-based preprint. Many of its table cells (rows 26, 27, 29, 30, 31) are not in the paper at all.

## Ratings

- **Popescu et al. (Moderate → Weak).** Observational design (missing 1), and a GitHub employee is a co-author while GitHub Copilot is one of the five tools compared (missing 2). The report itself notes "partial vendor affiliation" but still rates it Moderate.
- **GitClear 2025, 2026b, 2026c (Moderate → Weak).** Observational, with no significance tests or uncertainty reported (missing 2). GitClear is an engineering-analytics vendor that also sells AI-code products ("Best AI diff viewer"). 2026c is a correlation across developer cohorts, and GitClear itself attributes most of the gap to who adopts ("most of that gap pre-dated AI").
- **Khemissi et al. (Moderate, borderline Weak).** The headline percentages are descriptive shares from a 213-event hand-labelled sample, with no test of the corrective/constructive difference. Only RQ2 (linked vs. non-linked review effort) has significance tests.
- **Denisov-Blanch et al. (Strong → Moderate).** The adoption DiD is quasi-experimental, but the reported contrast (configured vs. unconfigured) is an observational moderator. The authors write "Because maturity is observational, … may explain" the difference. The 1.7× and 2.0× ratios compare two stratum estimates without a reported test of the difference.
- **Demirer, Musolff & Yang (Strong, questionable).** The paper uses "confidential data from Microsoft on GitHub Copilot usage", and "At least one co-author has disclosed additional relationships of potential relevance." It is not vendor-run on its face, but it relies on vendor data with a disclosed conflict. It is also an unrefereed NBER working paper.
- **Chen & Stratton (Strong, with caveat).** The 13.1% review-comment result the report quotes is "marginally insignificant". The 38.6% comments-per-PR result is presented as significant. Data partner Jellyfish is an analytics vendor, not an AI-tool vendor.
- **Xu et al. (Strong, with caveat).** Treatment is "repository's primary language was endorsed by Copilot during the technical preview", an intent-to-treat proxy, not observed use. The main rework result is significant only at p < 0.05.
- **He et al. 2607.01904 (Strong, with caveat).** Single-firm case study; the authors call the per-PR quality estimates "correlational".
- **Cui (Moderate), Perry (Moderate), He–Miller (Strong), Agarwal (Strong):** consistent with the rubric. For Agarwal, the authors flag "concerning" pre-trend deviations.

## Flags

### 1. Supports "about half fall into an unnoticed trap" too neatly
- GitClear 2026c's "9x more code churn" is presented alone, without GitClear's own "4-10x more durable code" for the same users. Per unit of output, churn may not rise at all. The report also adds "two-week", which the source doesn't say.
- The GitClear 2025 and 2026b trends are calendar-year shares across all code, not attributed to AI. They sit in a section titled "per-change" rates.
- Popescu's "significantly less likely to be retained" is quoted without the small effect sizes (δ −0.05 to −0.14) or the 3-week maximum window.
- Chen & Stratton's 13.1% is reported without the authors' "marginally insignificant".
- In the other direction: the per-change revert evidence (Kraishan's per-vendor table, He's flat reverts) does not support a trap. Where the report misstates Kraishan, the errors mostly flatter agents (invented lower smell density for agents).

### 2. "Strong" ratings resting on vendor funding, vendor-run research or small samples
- Demirer et al. use Microsoft/Copilot telemetry, with a disclosed co-author relationship.
- Denisov-Blanch rests on an observational moderator.
- Popescu is rated Moderate despite a GitHub co-author (should be Weak).
- Kraishan's per-agent Claude Code revert estimate rests on n = 267. The report shows a CI for it ([6.9, 15.2]) that the paper never gives.

### 3. Conclusions built by combining separate datasets or studies
- He et al.: "reverts 1.4× … while total PRs rose 2.09×" mixes a model estimate (whose matching all-PR figure is 1.8×) with a raw descriptive ratio.
- Cui: the "pooled across all three firms" build-success figure covers only two firms, and its SE is copied from Accenture.
- GitClear 2026b: "+41%" is paired with 9.4% → 15.7% (+67%), and "−70%" with 21% → 3.8% (−82%). Headline percentages and level numbers from different baselines are joined together.
- Kraishan: "24,014 merged (calculated)" is placed next to revert rates computed on 23,248 PRs.

### 4. Questions or sub-questions answered "not found"
- None stated in this range. But the section never shows a direct post-merge *defect* rate per change (bugs traced to a specific PR). The only per-change post-merge measures are revert proxies (Kraishan's commit-message revert; He's "PR is a revert"), Popescu's 3-week line survival, and Khemissi's reference links. The report doesn't say this gap exists.

### 5. Framing that misstates what was measured
- **Kraishan "revert":** a revert-style commit message on the PR's most-changed file within 90 days, not a confirmed revert of that PR. The report presents it as "reverted PRs".
- **He et al. "P(is a revert)":** the probability that a PR *is* a revert PR, which the report places under "post-merge revert rates".
- **Khemissi "Fix/Revert/Deprecate rates per referenced agent PR":** these are shares of 213 sampled reference events, not per-PR rates. A rough upper bound from the paper's numbers (my own calculation, extrapolating a stratified sample): about 9% of 1,922 H–A plus 11% of 88 A–A references are reverts, about 180 events, under 1% of the 33,596 agent PRs.
- **Cui build success:** reported in "percentage points", but it is percent of the control mean. It is also pre-merge (compilation).
- **Perry:** per-solution security in a lab task, not post-merge.
- **Chen & Stratton:** "20,315,197 git events" are calendar events.
- **Xu:** "Copilot-treated repositories" are repositories in Copilot-endorsed languages, not repositories using Copilot.
- **GitClear 2025/2026b:** labelled "per-change" or "per-changed-line", but they are aggregates per calendar year with no AI attribution.
- **GitClear 2026c:** per developer-week, not per change.

**Per change vs. per calendar period (the question requires per change):**

| Study | Unit |
|---|---|
| Kraishan | Per merged PR (revert), per changed line (churn), per 100 added lines (smells): **per change** |
| He 2607.01904 | P(is a revert) per PR: **per change**. Revert counts per developer-month: per period |
| Popescu | Merge rate per PR (pre-merge); survival/churn per sampled commit: **per change** |
| Khemissi | 4.20% per agent PR: **per change**, but it measures referencing, not defects. Fix/Revert shares are per reference event |
| Chen & Stratton | Review comments per PR: **per change** (pre-merge) |
| Cui | Per build (pre-merge proxy) |
| Perry | Per lab task solution |
| Xu | Log PR rework per repo-month, controlling for PR count: per period |
| Demirer | Lines added/deleted per developer: per period |
| He–Miller, Agarwal, Denisov-Blanch | SonarQube warnings and complexity per repo-month: repo state per period |
| GitClear 2025 / 2026b | Shares of changed lines per calendar year: per period |
| GitClear 2026c | Per developer-week: per period |

## New primary sources

Not in evidence.md Part 4:

- Kraishan 2026, arXiv 2609.17598
- Khemissi, Chouchen, Wang & Kula 2026, arXiv 2604.04059
- Popescu, Gros, Botocan, Pandita, Devanbu & Izadi 2026, arXiv 2604.00917
- GitClear Jan 2026, "AI Coding Tools Attract Top Performers – But Do They Create Them?" (2026c). The "recent research" summary page is secondary
- Xu, Medappa, Tunc, Vroegindeweij & Fransoo, arXiv 2510.10165
- Chen & Stratton, "Artificial Intelligence in the Firm: Bottlenecks in Software Production" (fion.ac/jellyfish.pdf)
- Demirer, Musolff & Yang, NBER w35275
- He, Miller, Agarwal, Kästner & Vasilescu, arXiv 2511.04427
- Agarwal, He & Vasilescu, arXiv 2601.13597
- Denisov-Blanch et al., arXiv 2608.25241

The GitClear 2025 web page is the landing page of the "GitClear 2025 PDF" already listed. Its headline claims (25% → <10%, 8.3% → 12.3%) are now verified from that page. Separately, GitClear's own summary page restates them as "2021 to 2025 … 8% to 18%", which is inconsistent.

## Not checked

- Claims already in evidence.md: C-015 (He 802 / 196,212 / 2.09× / 89→68%), C-019 (GitClear 623M / 3.8% / 40.3→73.0), C-026 (Perry SQL), C-031 (Cui 26.08% and the 4,867 quote).
- Demirer's 79% branches / 60→69% repositories (line 505) and Kim, Kim & Koning (line 507): outside this range.
- Popescu's ResearchGate URL: not fetched (403 per brief). The same figure was verified from the arXiv PDF.
- Cui "Management Science 2026": not searched beyond the cited draft.
- Kraishan's replication artifact: not checked. It might contain the missing per-agent medians, but the report cites the paper, and the paper doesn't contain them.
