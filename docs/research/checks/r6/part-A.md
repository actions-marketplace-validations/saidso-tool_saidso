# r6 check, part A (lines 1–285: summary and 2022–2025 registry)

Checked 2026-11-16 against local copies in `sources/` (Grep/Read first). Web fetches were used only for arXiv version histories (2607.01904, 2509.14745, 2511.04824, 2308.05060, 2507.00788) and to re-check two pages whose local copy lacked a quoted phrase (GitClear 2025 page, post-merge-reality.github.io). Claims already in evidence.md are marked with their C-number and only re-checked where r6 words them differently or cites a different URL or version.

| # | Study | Claim as reported (short) | Verdict | Source quote (verbatim, short) | Source URL |
| --- | --- | --- | --- | --- | --- |
| 1 | Takerngsaksiri et al. | AIDev-pop, "more than 500 GitHub stars" | Exact | "filtering popular repositories with more than 500 GitHub stars as of June 22, 2025" | https://arxiv.org/pdf/2609.26847 |
| 2 | Takerngsaksiri et al. | "22.9% … candidate fix and 4.5% by a verified fix within 30 days" | Exact (C-643). The unversioned /pdf/ link serves **v2 (24 Sep 2026)**. The text is identical to v1 | "22.9 % of merged agent PRs are followed by a candidate fix and 4.5 % by a verified fix within 30 days" | same |
| 3 | Takerngsaksiri et al. | 3.68% (74 of 2,012) vs 2.34% (95 of 4,063), shared window | Exact (C-922). The human baseline is from the same study and the same repos, so rule (h) is met | "3.68 % of agent merges (74 of 2,012) attract a verified fix against 2.34 % of human merges (95 of 4,063)" | same |
| 4 | Takerngsaksiri et al. | 1.41× candidate, 1.62× verified; half within first week | Exact | "agent merges are fixed at 1.41 times the human odds (candidate) and 1.62 times (verified), and the fixes arrive early" | same |
| 5 | Takerngsaksiri et al. | Authors Takerngsaksiri, Duong, Barnett (2026) | Exact (checks/r6/arxiv.tsv; 2 versions) | "Wannita Takerngsaksiri · Nhat Duong · Scott Barnett" | same |
| 6 | Xia & Miller | "121M+ lifecycle lines tracked", "182" repos, "1 year May 2025 to May 2026" | Exact (project page). The paper's window is 1 May 2025 – 31 May 2026, so 13 months | "121M+ lifecycle lines tracked"; "1 year May 2025 to May 2026" | https://post-merge-reality.github.io/ |
| 7 | Xia & Miller | "332,241" commits | **Not in source**. The figure is in neither the paper (v1 HTML, abs page) nor the project page (local copy and live re-fetch). The project page gives "30K+ agentic commits". Table I gives only per-repo means (2,273.5 commits) | "30K+ agentic commits" | https://arxiv.org/html/2607.09902v1 ; project page |
| 8 | Xia & Miller | "Our results indicate that agentic code does not carry a uniformly higher overall maintenance burden" | Exact | same wording | https://arxiv.org/html/2607.09902v1 |
| 9 | Xia & Miller | "46% higher corrective maintenance rates than human contributions" | Exact (project page). In the paper it is a Fine-Gray sHR of 1.46 [1.02, 2.08] (C-013) | "46% higher corrective maintenance rates than human contributions" | project page |
| 10 | Xia & Miller | Semgrep 1.14×, ERROR 1.51× per source line | Exact (C-013) | "Semgrep security-related findings at 1.14 times and high-severity findings ( ERROR ) at 1.51 times the human per-source-line rate" | https://arxiv.org/html/2607.09902v1 |
| 11 | Patel et al. (EMNLP, CodeThread) | "AA generally underperforms HA, with drops in downstream resolve rate of up to 13.1%" | Exact | same wording (Sec. 4.2) | https://aclanthology.org/2026.emnlp-main.2528.pdf |
| 12 | Patel et al. (EMNLP) | 13.1% drop "across 454 discordant instances" | **Roughly right**. 454 is exact, but it is the count of discordant instances used for the driver analysis (Sec. 5). The 13.1% is a single cell of Table 2 (GLM 4.7 on SWE-Bench Pro, shared instances), in **percentage points**. Other cells are positive: GPT +3.1 (Multilingual) and +0.8 (Pro), Claude +6.2 (FeatBench). Each pair is run once per instance (rule g) | "Across all four models and benchmarks, there are 454 discordant instances. 64.3% of these are HA wins" | same |
| 13 | Patel et al. (2611.01181, Foresight-SWE) | "212 instances" | Exact | "Foresight-SWE, which consists of 212 instances" | https://arxiv.org/pdf/2611.01181 |
| 14 | Patel et al. (2611.01181) | "average resolve rate of 60.68%, but an average FRR of only 14.84%" | Exact (Table 1 caption) | "Across eleven models, agents achieve an average resolve rate of 60.68%, but an average FRR of only 14.84%" | same |
| 15 | Patel et al. (2611.01181) | Dated Oct 2026 | Exact (v1 31 Oct 2026; 1 version) | "arXiv:2611.01181v1 [cs.SE] 31 Oct 2026" | same |
| 16 | Kraishan | "90 days", "37,623 provenance-labeled pull requests (PRs)" | Exact (C-189) | "we follow each merged change for 90 days" | https://arxiv.org/pdf/2609.17598 |
| 17 | Kraishan | 37,623 PRs in "810" shared repos with ">100" stars | **Roughly right**. The 37,623 PRs come from 2,807 repos. Only the matched subset (4,027 human + 9,750 agent PRs) is in the 810 shared repos | "The result is 4,027 human PRs alongside 9,750 agent PRs in the same 810 repositories" | same |
| 18 | Kraishan | Failure measured by "full PR reverts" | **Roughly right (framing)**. Reverts are revert-style commit messages on commits that touch the PR's most-changed file within 90 days, not confirmed reverts of the PR | "The follow-up query also flags revert-style commits by message"; "revert detection by commit message misses silent rewrites" | same |
| 19 | Kraishan | "none of the five agents imposes a measurably higher per-line maintenance burden … opposite directions on the most severe outcome" | Exact | same wording (p. 5) | same |
| 20 | Kraishan | Codex 6.1% vs 11.5% (OR 0.50); Devin 14.5% (OR 1.31) | Exact (C-197) | as quoted | same |
| 21 | Kraishan | Copilot "12.5%. 1.10 [0.93, 1.31] .457"; Cursor "11.4%. 1.00 [0.79, 1.25]. 1.00"; Claude Code "10.5%. 0.90 [0.60, 1.36] .878" | Exact (Table 2; p values are BH-adjusted). Cursor's n is missing in the PDF extract. Claude Code n is 267 merged PRs (C-199) | "Claude Code 946 10.5% 0.90 [0.60, 1.36] .878" | same |
| 22 | Kraishan | Three agents "statistically indistinguishable" from the 11.5% baseline | Exact | "the other three agents were statistically indistinguishable from humans" | same |
| 23 | He et al. | 802 developers, 196,212 PRs, Jan 2024 – Apr 2026 | Exact (C-015, C-735) | "802 developers and 196,212 PRs (January 2024–April 2026)" | https://arxiv.org/pdf/2607.01904 |
| 24 | He et al. | "per-reviewer load roughly doubled and automated review overtook human review, while merge and revert rates held steady" | **Roughly right; rule (c) breach**. This sentence is in the **v1** abstract (2 Jul 2026) only. The linked /pdf/ serves **v3** (10 Nov 2026), whose abstract reads differently. r6 mixes v1 and v3 text under one link | v3: "load per reviewer doubled and automated review exceeded human review in coverage within months of the mandate" | same |
| 25 | He et al. | "Revert rates and postmerge fixes stayed flat, so the merged-PR count …" | Exact in v3 (and v2). But the paper adds that these proxies "miss defects, incidents, and maintainability" and that "revert shares are diluted as PR volume grows" | "Revert rates and post-merge fixes stayed flat, so the merged-PR count that defined success recorded the speedup" | same |
| 26 | Abujadallah et al. | "3,225 fix pull requests … 1,497 were rejected fixes, forming 46.41%" | Exact (C-944; the PDF link has the same text as v1 HTML). The summary sentence does not name the authors | "The AIDev dataset features a total of 3,225 fix pull requests contributed by the four agents" | https://arxiv.org/pdf/2606.13468 |
| 27 | Peralta et al. | "only 35.7% … clear agentic failures, while 31.2% … workflow constraints and 33.1% lacked observable decision rationale" | Exact (abstract; the PDF matches v1). This time r6 gives all three categories (fixes the C-1041 omission) | same wording | https://arxiv.org/pdf/2605.22534 |
| 28 | Peralta et al. | 364 merged; "15.4% required explicit reviewer involvement … and 5.5% showed no visible interaction trace" | Exact (abstract). But in the body the 5.5% are "Unknown" (ambiguous evidence). The cases with no observed feedback loop are 288 (79.1%) | "20 PRs (5.5%) had ambiguous or insufficient interaction evidence" | same |
| 29 | Watanabe et al. | 54.947 37 % (261) vs 58.527 13 % (302) merged as-is | Exact (C-1032). Chi-squared shows no significant difference | "the chi-squared test revealed no statistically significant difference between the two groups" | https://arxiv.org/html/2509.14745v1 |
| 30 | Watanabe et al. | 45.05263% revised (calculated: 100 − 54.94737) | Exact arithmetic (= 214/475 merged APRs with modifications). But the category shares that follow (45.1% bug fixes, etc.) are multi-label shares of **226** revised PRs, a different denominator (C-819). Five decimals is false precision | "identified 214 Agentic-PRs ( 45.1 %) that had modifications" | same |
| 31 | Watanabe et al. | bug fixes 45.1%, docs 27.4%, refactoring 25.7%, style 22.1% | Exact (C-822) | as quoted | same |
| 32 | Lyu et al. | Dated Aug 2023 | Exact (v1 9 Aug 2023). The linked v2 is from 7 Jun 2024 (accepted to IEEE TSE) | arXiv history: "v1 Wed, 9 Aug 2023" | https://arxiv.org/html/2308.05060v2 |
| 33 | Lyu et al. | TC-SZZ; Linux kernel KFC dataset | Exact | "named the Linux Kernel Fixing Commits (KFC) dataset … more than 76K 'Fixes:' commits" | same |
| 34 | Lyu et al. | ChatGPT evaluated as a locator of bug-inducing commits, not as a code author | Exact (GPT-4, 375 samples, P 0.28 / R 0.62 on Function-Blame) | "we consider whether ChatGPT, specifically the GPT-4 version, can help SZZ algorithms identify bug-inducing commits" | same |
| 35 | Lyu et al. | Academic, not funded or run by OpenAI | Exact. The funder r6 doesn't name is NRF Singapore | "supported by the National Research Foundation, under its Investigatorship Grant (NRF-NRFI08-2022-0002)" | same |
| 36 | GitClear 2024 | Dated Jan 2024 | **Unverifiable**: the page shows no date | – | https://www.gitclear.com/coding_on_copilot_data_shows_ais_downward_pressure_on_code_quality |
| 37 | GitClear 2024 | "approximately 153 million changed lines … January 2020 and December 2023 [A1]" | Exact | same wording | same |
| 38 | GitClear 2024 | "4 years worth of data … more than 150m changed lines" | Exact | same wording | same |
| 39 | GitClear 2024 | Sells "Best AI diff viewer", "Databricks Enrichment for Enterprise" | Exact (footer product menu; also lists "AI Velo & Code Quality Research") | "Best AI diff viewer"; "Databricks Enrichment for Enterprise" | same |
| 40 | GitClear 2024 | "no formal significance tests printed" | **Unverifiable**. The full report is behind an email form. The landing page uses "significant" informally | "We find a significant uptick in churn code" | same |
| 41 | Uplevel | "SEATTLE — September 17, 2024" | Exact | "SEATTLE — September 17 , 2024" | https://uplevelteam.com/blog/genai-developers |
| 42 | Uplevel | "Analyzing actual engineering data from a sample of nearly 800 developers …" | Exact, on the **second** URL (ai-for-developer-productivity). The press release says "800" | same wording | https://uplevelteam.com/blog/ai-for-developer-productivity |
| 43 | Uplevel | Products "AI Impact and ROI", "DevEx Discovery™ AI Gap Analysis" | Exact, but these are separate menu items (r6 runs two of them together) | "AI Impact and ROI"; "DevEx Discovery™"; "AI Gap Analysis" | both |
| 44 | Uplevel | Pre/post, treatment vs control cohort | Exact | "segmented into a test group (those with Copilot access) and control group (those without access)" | genai-developers |
| 45 | Cui et al. | Trial registered "October 07, 2024" | Exact. But the paper calls it **post-registered**: the Microsoft experiment began Sep 2022 | "Initial registration date October 07, 2024"; paper: "This RCT was post-registered as AEARCTR-0014530" | https://www.socialscienceregistry.org/trials/14530 |
| 46 | Cui et al. | Paper Feb 2025 | Exact (C-178). First public version unverifiable (C-1110) | "February 2025" | economics.mit.edu draft |
| 47 | Cui et al. | "when data is combined across three experiments and 4,867 developers" | Exact | same wording (abstract) | same |
| 48 | Cui et al. | "These experiments lasted 2 to 8 months" | Exact | same wording | same |
| 49 | Cui et al. | RCTs analysed via DiD and weighted IV | Exact. The paper notes the DiD estimates "do not exploit experimental variation" | "difference-in-difference (DiD) estimates … and our main (weighted) results (W-IV)" | same |
| 50 | Cui et al. | "significant Accenture build failure effect" | Exact (W-IV −17.40**, % of control mean). It is a pre-merge build proxy, and the authors say it "only (weakly)" supports a quality cost | "our results on build success rate only (weakly) support such an interpretation for the Accenture experiment" | same |
| 51 | Cui et al. | Co-authored by Microsoft Research "with Microsoft/GitHub/Accenture staff" | **Roughly right**. The only Microsoft co-authors are Jaffe and Peng. GitHub and Accenture staff are thanked for "data help", not listed as authors. Vendor-run is right (C-1379) | "Thanks also for data help from employees at Microsoft, GitHub, and Accenture" | same |
| 52 | GitClear 2025 | "Does unchecked LLM-generated code threaten software maintainability? … analyzes 211m changed lines for answers." | **Not in source** (local copy and a live re-fetch). Probably a search snippet or social blurb | "211 million changed lines from repos owned by Google, Microsoft, Meta, and enterprise C-Corps" | https://www.gitclear.com/ai_assistant_code_quality_2025_research |
| 53 | GitClear 2025 | 2020–2024; Google, Microsoft, Meta, enterprise C-Corps | Exact (C-186) | "We examine 5 years worth of data (2020-2024)" | same |
| 54 | GitClear 2025 | Sells "AI ROI scorecard tools" | **Not in source**. No GitClear page in sources mentions an ROI scorecard. The 2026c page does describe AI-usage analytics via Cursor/Copilot/Claude Code APIs | – | same |
| 55 | GitClear 2025 | Dated Feb 2025 | **Unverifiable**: the page shows no date | – | same |
| 56 | Borg et al. | First posted "1 July 2025" | Exact as a date (v1 Tue 1 Jul 2025; 3 versions, v3 linked). The quoted string is not verbatim (rule a, minor) | arXiv history | https://arxiv.org/html/2507.00788v3 |
| 57 | Borg et al. | Two-phase preregistered controlled experiment; Phase 2 RCT | Exact | "a two-phase, preregistered controlled experiment involving 151 participants" | same |
| 58 | Borg et al. | N cell: "A total of 118 participants (26.2%) …" | **Roughly right**: the quote is exact, but it is not the study N. 118 is the self-declared AI-user share of the 449 who signed up. The study N is **151** (75 in Phase 2) | "involving 151 participants, 95% of whom were professional developers"; "we had a total of 75 Phase 2 participants" | same |
| 59 | Borg et al. | Funder: "Academic/industry authors (CodeScene sells code-analysis tools …)" | **Roughly right**. The funders r6 doesn't name are Vinnova (2023-00541), WASP and ELLIIT/SSF. The first author is at CodeScene, whose CodeHealth metric is one of the outcome measures. Co-authors are from Equal Experts | "partly funded by the NextG2Com Competence Centre … Vinnova grant number 2023-00541" | same |
| 60 | Borg et al. | Phase 2 null | Exact | "Phase 2 revealed no significant differences in subsequent evolution with respect to completion time or code quality" | same |
| 61 | Li, Zhang & Hassan | 456,535 PRs / 47,303 devs / 61,453 repos (quote) | Exact | same wording | https://arxiv.org/pdf/2507.15003 |
| 62 | Li, Zhang & Hassan | AIDev-pop ≥ 500 stars: 7,122 PRs / 1,240 devs / 856 repos (quote) | Exact | same wording | same |
| 63 | Li, Zhang & Hassan | Human comparison "6,628 PRs" | Exact (same popular repos, 2025) | "This comparison set comprises 6,628 PRs" | same |
| 64 | Li, Zhang & Hassan | 1 Jan 2025 – 22 Jun 2025; GPT-4.1-mini classifier; v1 20 Jul 2025 | Exact (1 version) | "The data collection cut-off date is June 22, 2025"; "using GPT-4.1-mini" | same |
| 65 | Li, Zhang & Hassan | "not funded or run by agent vendors" | **Not in source**: the paper has no funding statement. The Queen's affiliation is exact | – | same |
| 66 | Watanabe et al. | Dated Sep 18, 2025 | Exact (v1 18 Sep 2025; 3 versions, v1 linked) | arXiv history | https://arxiv.org/html/2509.14745v1 |
| 67 | Watanabe et al. | Matched by author, repository and timeframe | Exact. Matching is by sampling, with no fixed effects or regression | "we selected PRs created during a similar time frame and by the same author, originating from the same project repositories" | same |
| 68 | Watanabe et al. | 83.774 25 % vs 91.005 29 % accepted | Exact | "83.774 25 % of Agentic-PRs are accepted … lower than Human-PRs ( 91.005 29 %)" | same |
| 69 | Watanabe et al. | Funding "Major funding support from. Simons Foundation" | **Contradicted**. That line is **arXiv's own site footer**, not the paper's. The paper is funded by JSPS KAKENHI and JST | "We gratefully acknowledge the financial support of JSPS KAKENHI grants (JP24K02921, JP25K21359), as well as JST PRESTO grant" | same |
| 70 | Watanabe et al. | "statistically significant merge rate difference" | Exact for acceptance (83.8% vs 91.0%). But the 261 vs 302 merged-as-is outcome that r6 lists as the N is **not** significant | "their acceptance rate remains statistically lower than Human-PRs" | same |
| 71 | Horikawa et al. | v1 "6 Nov 2025"; v2 linked | Exact (v1 6 Nov 2025; v2 26 Oct 2026, accepted to TOSEM) | arXiv history | https://arxiv.org/html/2511.04824v2 |
| 72 | Horikawa et al. | "51 412 refactoring instances across 12 256 pull requests and 14 998 commits" | Exact in **v2**. v1 says **15 451** instances. r6 uses one version consistently but dates the study by v1 | v1: "We identify 15 451 refactoring instances across 12 256 pull requests" | same |
| 73 | Horikawa et al. | "932,791 pull requests … from over 61,000 repositories" | Exact quote. The error is the source's own: AIDev's 932,791 PRs span 116,211 repos, and 61,453 repos belongs to the 456,535-PR version (C-220) | same wording | same |
| 74 | Horikawa et al. | Independent academic (NAIST, Queen's) | Exact. Funders are JSPS, JST and NSERC | "We gratefully acknowledge the financial support of JSPS KAKENHI … NSERC" | same |
| 75 | Horikawa et al. | "significant structural changes" | Exact | "small but statistically significant improvements in structural metrics" | same |

**Tally (75 rows):** Exact 60 · Roughly right 7 (rows 12, 17, 18, 24, 51, 58, 59) · Not in source 4 (rows 7, 52, 54, 65) · Contradicted 1 (row 69) · Unverifiable 3 (rows 36, 40, 55).

## Ratings

- **Watanabe et al.: Strong → should be Moderate (arguably Weak).** (1) The design is matched sampling (same author, same repo, similar time) compared with chi-squared and Mann-Whitney tests. There are no fixed effects or regression, so it falls short of the brief's "credible quasi-experimental" bar. (2) The N r6 cites (261 vs 302 merged as-is) belongs to a comparison the paper finds **not significant**. The significant result is acceptance rate, a pre-merge outcome. (3) The funder line r6 uses to show independence is arXiv's footer (row 69). With design missing, it is Moderate at best. If you count significance on the outcome r6 actually uses, it is Weak.
- **Lyu et al.: Moderate → Weak / not applicable.** It is an SZZ-method study on Linux kernel fix commits. No AI-written code is studied, there is no controlled design and no significance test on an AI-vs-human outcome. That is two criteria missing under the rubric. r6 itself gives "no treatment-control" as a reason, which already costs one criterion.
- **Li, Zhang & Hassan: Moderate**. This holds only if you accept r6's "significant differences" (Mann-Whitney on turnaround and merge rates). Independence from vendors is assumed: the paper has no funding statement.
- **Horikawa et al.: Moderate**. This holds. Note that its human comparison is from a prior study (C-828).
- **Borg et al.: Weak.** This is correct, but r6's stated N (118) is wrong. The real N is 151, with 75 in Phase 2, still under 200.
- **Cui et al.: Moderate.** This holds (vendor-run is the one missing criterion). Note that the trial was post-registered.
- **GitClear 2024 / 2025, Uplevel: Weak.** This holds. Under rule (j), none of the three publishes its data or full method openly: GitClear's reports sit behind an email form, and Uplevel has a press release and blog only. So they are arguably not primary sources at all.

## Flags

**1. Too neat for "AI changes cause more post-merge rework":**
- Patel et al. (EMNLP): "up to 13.1%" is the single worst of 16 model×benchmark cells. Three cells favour agent code, and each pair is run once. r6 attaches the 13.1% to "454 discordant instances", which makes the maximum read as a pooled result.
- Patel et al. (2611.01181): FRR 14.84% has no human baseline. By construction, every one of the 212 PR1s (human-written) introduced the later-fixed defect, so the implied human "FRR" is 0%. The benchmark measures foresight on known-bad changes, not a real-world defect rate (rule h is not stated).
- Xia & Miller: "46% higher corrective" (lower CI 1.02) and the 1.51× ERROR findings are given prominence. The overall null is quoted, which is good, but the absolute rates (4.0% vs 2.7% of lines, C-932) are not given in this range.

**1b. Too neat for the opposite:**
- Kraishan's "none of the five agents imposes a measurably higher per-line maintenance burden" sits beside Devin's significantly higher revert odds (OR 1.31, p = .004). The "revert" is a commit-message signal on the most-changed file, and the paper is single-authored.
- He et al.'s "revert rates and postmerge fixes stayed flat" is presented without the authors' own caveat. They say these proxies "miss defects, incidents, and maintainability", that revert shares "are diluted as PR volume grows", and that the evidence "cannot rule out quality costs".
- Peralta's "only 35.7% … clear agentic failures" frames rejected PRs as mostly not the agent's fault. But 33.1% simply have no recorded rationale.

**2. "Strong" resting on weak grounds:** Watanabe et al. (see Ratings). The rating rests on a non-significant outcome, a simple matched design and a misread funder line. No vendor tie, though.

**3. Conclusions built by combining separate studies:**
- Summary, sentence 1: post-merge outcomes "diverge sharply by outcome metric, agent vendor, change size, and human review coverage". This is assembled across Takerngsaksiri, Xia & Miller, Kraishan and He et al., which differ in repos, windows, units (per PR, per line, per developer-month) and linkage methods. No single study tests all four moderators.
- Line 8: "Much of the rework … occurs before merge" chains Abujadallah (rejected fix PRs), Peralta (rejected and merged sample) and Watanabe (Claude Code revisions). None of them compares pre-merge with post-merge rework in the same data.

**4. "Not found" answers (line 8):**
- *AI changes linked to production incidents or outages*: this holds for the sources checked. He et al. explicitly say their proxies "miss defects, incidents". No local source measures incidents per change.
- *Post-merge defect rates under test-first (TDD)*: this holds for post-merge. The nearest is TDAD (2603.17973, already in evidence), which measures **pre-merge regressions on SWE-bench** (vanilla 6.08%, TDD-only 9.94%, TDAD 1.82%; C-1003). That is a benchmark proxy, not post-merge. r6 promises to label proxies later (outside this range).

**5. Framing that misstates what was measured:**
- Kraishan's "full PR reverts" (row 18): the paper detects revert-style commit messages on the PR's most-changed file. These are not confirmed PR reverts.
- Peralta's "5.5% showed no visible interaction trace" (row 28): in the body these are "Unknown" (ambiguous evidence). The real no-feedback-loop share is 79.1%.
- Cui et al.'s build success is a pre-merge compile proxy, not a post-merge defect. r6 does not call it post-merge in this range, but the registry lists it as the key significant effect.
- Lyu et al.: r6 correctly labels ChatGPT as a *locator* of bug-inducing commits, not as an author. No breach.
- Borg et al.: the N cell gives a prescreening subgroup (118) as the sample.

**Rule breaches (r6 extras):**
- (a) Non-verbatim text in quotation marks: GitClear 2025 "Does unchecked …" sentence (not on the page); Watanabe "Major funding support from. Simons Foundation" (arXiv footer, not the paper); He et al. "held steady" (not in the linked version); "1 July 2025" (arXiv shows "1 Jul 2025").
- (c) Version mixing: He et al. quotes v1 (2 Jul 2026) and v3 text under one unversioned /pdf/ link (3 versions). Takerngsaksiri /pdf/ serves v2, but the numbers are the same as v1. Horikawa's 51,412 is v2-only, while the study is dated by v1 (which says 15,451).
- (d)/(f): in the summary, Kraishan's revert unit (per merged PR, 90-day window) and Patel's unit (percentage points, benchmark) are not stated. Settings are mostly given ("controlled two-step benchmark", "popular open-source repositories").
- (g): Patel EMNLP shows the maximum drop only. Uplevel's registry entry omits its own headline outcome (41% more "bugs within pull requests").
- (h): Patel 2611.01181 FRR is given with no baseline and no statement that none exists. Peralta and Abujadallah rates are also given without a baseline statement.
- (i): the summary's post-merge rates don't state how defects were linked: Takerngsaksiri uses file overlap plus a validated LLM judge; Xia & Miller use line-level blame tracing with an intent classifier (κ 0.94 on 100 commits); Kraishan uses commit-message reverts. This may be covered in the detailed sections outside this range.
- (j): GitClear (code-analysis / AI-impact analytics) and Uplevel (engineering intelligence, "AI Impact and ROI") were checked. Neither sells AI coding assistants, both sell AI-impact measurement, and neither publishes data and method openly on the cited pages.

## New primary sources

Studies cited in lines 1–285 that are not in evidence.md Part 4:
- **Lyu et al., "Evaluating SZZ Implementations: An Empirical Study on the Linux Kernel"** (arXiv 2308.05060; v1 9 Aug 2023; IEEE TSE).
- **Borg et al., "Echoes of AI: Investigating the Downstream Effects of AI Assistants on Software Maintainability"** (arXiv 2507.00788; v1 1 Jul 2025; ICSME 2025 registered report).
- **GitClear, "Coding on Copilot: 2023 Data Suggests Downward Pressure on Code Quality"** (Jan 2024 report; Part 4 lists only the GitClear 2025 PDF, 2026 page and 2026c).
- **Patel et al., "Is Agent Code Less Maintainable Than Human Code?"** (EMNLP 2026, CodeThread).
- **Patel et al., "Do Coding Agents Catch Their Own Bugs? (They Don't.)"** (arXiv 2611.01181, Foresight-SWE).

The others (Takerngsaksiri, Xia & Miller, Kraishan, He et al., Abujadallah, Peralta, Watanabe, Uplevel, Cui, GitClear 2025, Li/Zhang/Hassan, Horikawa) are already listed.

## Not checked

- Lines 16–283 contain only the 2022–2025 registry. The detailed per-study sections and the 2026 registry are outside this range, so rule (i) linkage details for Takerngsaksiri, Xia & Miller and Kraishan were judged only on what the summary says.
- Abujadallah: whether the paper prints a human baseline for fix rejection (rule h) was not searched.
- GitClear 2024/2025 full PDFs (behind an email form) were not read, so "no formal significance tests printed" and the report dates could not be checked.
- The funding statement for Patel et al. (both papers) was not checked; it is not needed for any claim in this range.
- No headless browsers or bot-block workarounds were used.
