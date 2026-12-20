# r6 check, part C: lines 768–865 (Question 1: post-merge fix, revert, defect and incident rates)

Checked 2026-11-16 against the local copies in `sources/`. Three gaps were filled from the web, all from openly published author pages:
- the Xia & Miller project page's own data files (`post-merge-reality.github.io/data/overview.json`, `repos.json`), because the dashboard figures are drawn by JavaScript and are not in the local text copy;
- the arXiv abs page of He et al. v1;
- the arXiv HTML of Cynthia et al. v1, to settle the layout of Table 3.

Claims already in evidence.md are marked "(= C-nnn)". They are listed only where r6 words them differently, adds to them, or where the row is needed for context.

| # | Study | Claim as reported (short) | Verdict | Source quote (verbatim, short) | Source URL |
| --- | --- | --- | --- | --- | --- |
| 1 | Takerngsaksiri et al. | Real GitHub projects, AIDev-pop ≥500 stars; per merged PR; 30 days | Exact. Note: the `/pdf/` link serves **v2** (24 Sep 2026), while earlier checks used v1 HTML. The numbers are identical | "with at least 500 stars"; "within 30 days" | https://arxiv.org/pdf/2609.26847 |
| 2 | Takerngsaksiri et al. | "22.9% of merged agent PRs are followed by a candidate fix and 4.5% by a verified fix within 30 days" | Exact (= C-643/C-920) | "22.9 % of merged agent PRs are followed by a candidate fix and 4.5 % by a verified fix within 30 days" | same |
| 3 | Takerngsaksiri et al. | "203 of the 4,505 PRs carry a verified fix, including 189 judge-verified and 14 human-verified…" | Exact (= C-919) | as quoted | same |
| 4 | Takerngsaksiri et al. | Table 1 "22.9. 4.5. 4.1 (3.7–4.3)" | Exact (AI Agent Overall row) | "AI Agent Overall 4,505 22.9 4.5 4.1 (3.7–4.3)" | same |
| 5 | Takerngsaksiri et al. | ORs 1.41 / 1.62; "half of the 30-day incidence accumulates within the first week" | Exact | "agent merges are fixed at 1.41 times the human odds (candidate) and 1.62 times (verified)" | same |
| 6 | Takerngsaksiri et al. | Label: "No Human Baseline for Uncensored Full Agent Window" | Roughly right. Table 1 has no human row, but Fig. 3's Kaplan–Meier curves give a 30-day human comparison: 4.5% vs 2.6% verified | "the cumulative incidence reaches 4.5 % vs. 2.6 % by day 30 on the verified fix" | same |
| 7 | Takerngsaksiri et al. | Table 2 caption, shared window cut at 28 Jun 2025 | Exact | "both co- horts cut at June 28, 2025" | same |
| 8 | Takerngsaksiri et al. | 3.68% (74 of 2,012) vs 2.34% (95 of 4,063) | Exact (= C-922). The within-repo CI [1.10–2.39] and p = 0.015 are not given here | "3.68 % of agent merges (74 of 2,012) attract a verified fix against 2.34 % of human merges (95 of 4,063)" | same |
| 9 | De Michele & Tantithamthavorn | AIDev; per merged PR and per code file; "within 30-, 60-, and 90-day windows" | Exact | "count subsequent bug-fix PRs that touch the files a PR changed, within 30-, 60-, and 90-day windows" | https://arxiv.org/pdf/2610.27381 |
| 10 | De Michele & Tantithamthavorn | No human baseline (two quotes) | Exact. Both quotes are about the 63.2% drift rate. The fix analysis is also all-AI: it compares documented vs undocumented AI files, not AI vs human | "Lacking a human baseline, we do not claim this rate is specific to agents." | same |
| 11 | De Michele & Tantithamthavorn | "79% more file-attributed fixes … (mean 3.78 vs. 2.11, p < 0.001; 60% vs. 40% …)" | Exact | as quoted | same |
| 12 | De Michele & Tantithamthavorn | Table II rows: Median fixes 1.0/0.0; Files changed 24.83/6.43/+286%; Code files 16.34/4.17/+292%; Fixes/file 0.85/1.06/−20% | Exact. Confirmed in the v1 HTML; the PDF text extraction scrambles the rows | "Fixes/file 0.85 1.06 -20%" | https://arxiv.org/html/2610.27381v1 |
| 13 | De Michele & Tantithamthavorn | RQ2 answer quote "8.6–11.7% (relative) more often…" | Exact (abstract box) | "Undocumented files are followed by a same-file fix 8.6–11.7% (relative) more often than documented ones" | https://arxiv.org/pdf/2610.27381 |
| 14 | De Michele & Tantithamthavorn | Table III: 14.1/15.3 (+8.6%), 14.8/16.5 (+11.3%), 14.9/16.6 (+11.7%); 1.2–1.7 pp | Exact. The percentage-point arithmetic is right | "30 days 14.1% 15.3% +8.6%" | same |
| 15 | De Michele & Tantithamthavorn | "15.6% vs. 11.9% for 1–5 line changes" | Exact | "The gap is not an artefact of a few large files" | same |
| 16 | De Michele & Tantithamthavorn | Filed under "Post-Merge Corrective Fix Rates" | Framing (Flag 5). A "fix" is any later AIDev agent bug-fix PR that touches the same file path. It is temporal, not causal, and one fix is credited to several PRs. Windows are right-censored | "a same-file fix need not stem from or touch the original change, and the defect may be pre-existing" | same |
| 17 | Xia & Miller | "We study 182 repositories with sustained agentic contributions…" | Exact | as quoted | https://arxiv.org/html/2607.09902v1 |
| 18 | Xia & Miller | Portal: "121M+ lifecycle lines tracked", "30K+ agentic commits", "Commits 332,241", "Agentic commit share 9.2%" | Exact. 121M+ and 30K+ are in the page text. 332,241 and 9.2% are computed by the dashboard from its data file (30,529 / 332,241 = 9.19%; the total includes 36,199 bot commits) | overview.json: "commits: 332,241", "agentic_commits: 30,529" | https://post-merge-reality.github.io/ |
| 19 | Xia & Miller | Window 1 May 2025 – 31 May 2026; CIF dots at 10/30/90/180 days | Exact | "observation window from May 1st 2025 to May 31st 2026"; "Dots represent time points of 10/30/90/180 days since merge." | https://arxiv.org/html/2607.09902v1 |
| 20 | Xia & Miller | "Tracked line survival 65.8%" | Exact (dashboard weighted_survival_rate 0.6578). But this pools all authors. The paper's agentic vs human survival (75.8% vs 65.6%, HR 1.11, not significant; C-014) is left out (rules g/h) | "weighted_survival_rate: 0.657802" | https://post-merge-reality.github.io/ |
| 21 | Xia & Miller | RQ1a "does not carry a uniformly higher overall maintenance burden"; RQ1b quotes | Exact | "agentic lines have a significantly higher risk of experiencing corrective maintenance and lower risk of management maintenance" | https://arxiv.org/html/2607.09902v1 |
| 22 | Xia & Miller | "46% higher corrective maintenance rates than human contributions" | Exact (portal; Fine-Gray sHR 1.46 [1.02, 2.08], = C-013). Rule g: the absolute rates in the paper (4.0% vs 2.7% of lines changed by a bug fix within 180 days) are left out | "4.0% of agentic lines changed by a bug-fixing commit by 180 days compared with 2.7% of human lines" | same |
| 23 | Xia & Miller | Termination class proportions "Agentic Corrective 16% Adaptive 16% Perfective 34% Preventive 31% Human Adaptive 18% Perfective 38% Preventive 27%" | Roughly right. Every listed value matches the dashboard data, but the string **drops the human corrective share (9.0%)**, the value the agentic 16% should be compared against. It also drops management (human 8.1%, agentic 3.6%). These are shares of terminated lines, not rates | repos.json aggregate: Agentic corrective 16.2%, Human corrective 9.0% | https://post-merge-reality.github.io/ |
| 24 | Xia & Miller | Semgrep 1.14× and ERROR 1.51× per source line (line 862) | Exact (Poisson GLMM RR 1.14 [1.08, 1.21], 1.51 [1.33, 1.70]). These are static findings at merge, not defects | as quoted | https://arxiv.org/html/2607.09902v1 |
| 25 | Xia & Miller | (omitted) revert outcome | **Not reported in r6**, although the source prints it: revert HR 1.42 [0.57, 3.54], not significant. The "Post-Merge Revert Rates" section leaves it out (rule g) | "Revert 1.42 [0.57, 3.54]" | same |
| 26 | He et al. | 802 developers, 196,212 PRs, Jan 2024 – Apr 2026 | Exact (= C-015, C-272) | "802 developers and 196,212 PRs" | https://arxiv.org/pdf/2607.01904 |
| 27 | He et al. | "Revert rates and postmerge fixes stayed flat…" | Exact (= C-212; v3 text) | as quoted | same |
| 28 | He et al. | "Adoption also restructured code review around automation … while merge and revert rates held steady." | Roughly right. The sentence is in the **v1** abstract (2 Jul 2026) only. It is not in the linked `/pdf/` (v3, 10 Nov 2026) or in v2, whose abstract does not mention reverts (rule c) | v1 abs: "…while merge and revert rates held steady." | https://arxiv.org/abs/2607.01904v1 |
| 29 | He et al. | Revert "rate" per merged PR held steady | Roughly right. The measure is the share of PRs that **are** reverts, not the share of PRs later reverted (C-213). Rule g, left out: revert PRs per developer rose 1.4× (vs 1.8× for all PRs), and bug-fix PRs rose 2.6×. The "post-merge fix" check asks only whether the same author opens a bug-fix PR in the same repo within 7 or 14 days, without file-level data (rule i) | "Revert PRs per developer do increase, but more slowly than all PRs (1.4× versus 1.8×"; "Without file-level change data this link is coarse" | same |
| 30 | Kraishan | ">100 stars", "810" shared repositories; human baseline 11.5% | Roughly right. The 810 repos are the matched human-baseline repos (4,027 human vs 9,750 agent PRs). The Table 2 agent n's (23,248) are mostly from other repos, and the tests are unadjusted χ²/Fisher. So the baseline is only partly from the same repositories (rule h) | "4,027 human PRs alongside 9,750 agent PRs in the same 810 repositories, with the remaining agent PRs providing additional within-agent power" | https://arxiv.org/pdf/2609.17598 |
| 31 | Kraishan | 26,283 merged PRs, 90-day window; churn formula c_i = 100 F_i / C_i | Exact (= C-191; Eq. 2) | "churn is ci = 100 Fi / Ci" | same |
| 32 | Kraishan | Table 2 caption quote | Exact | "Table 2: Revert outcomes within 90 days of merge, each agent vs. the human baseline (11.5%)." | same |
| 33 | Kraishan | Codex 6.1% / Devin 14.5% quote; Copilot 12.5%, Cursor 11.4% (n = 946), Claude Code 10.5% (n = 267) row string; summary quote | Exact (= C-197, C-198/199, C-209). n values align with the C-196 realignment | "Cursor 11.4% 1.00 [0.79, 1.25] 1.00" | same |
| 34 | Kraishan | How a "revert" is detected | Not stated in r6 (rule i). A revert is any revert-style commit message among commits touching the PR's **most-changed file** within 90 days, so it is not necessarily a revert of that PR. No precision check | "The follow-up query also flags revert-style commits by message"; "revert detection by commit message misses silent rewrites" | same |
| 35 | Kraishan | 8,933 PRs / 1,348,822 added lines; human "1,225" analysed PRs | Exact (= C-191; Table 1 "Anal." column) | "which yields 8,933 PRs and 1,348,822 added lines" | same |
| 36 | Kraishan | Pooled smell OR 0.63 [0.47, 0.85]; Fig. 2 Cursor 1.6% / Codex 2.5% / Claude Code 9.5% | Exact (= C-1046, C-207). The pooled rates 2.9% vs 4.6% are not given (rule g, minor) | "2.9% vs. 4.6% (χ2(1) = 8.59, p = .003, odds ratio 0.63" | same |
| 37 | Kraishan | CWE-798 / CWE-95 quote through "fourfold spread" | Exact (= C-206; rest verified) | "No class is over-represented in the pooled agent code" | same |
| 38 | GitClear 2024 | "Code churn -- the percentage of lines … projected to double in 2024 compared to its 2021, pre-AI baseline." | Exact. But it is a **projection** from calendar-year data (153M lines, Jan 2020 – Dec 2023), not a measured rate, and not attributed to AI-written lines. "Human baseline" here is a calendar year, not human code | "GitClear analyzed approximately 153 million changed lines of code, authored between January 2020 and December 2023" | https://www.gitclear.com/coding_on_copilot_data_shows_ais_downward_pressure_on_code_quality |
| 39 | GitClear 2026c | "Heavy AI users are generating 4-10x more durable code … 9x more code churn than non-AI users." | Exact (= C-285, C-236). Unit is per developer-week cohort, not per line. GitClear attributes the gap mainly to who adopts AI (C-286) | as quoted | https://www.gitclear.com/recent_ai_developer_productivity_code_quality_research |
| 40 | GitClear 2026b | "623 million analyzed changes from 2023-2026…"; "+41% … +81% … +47% … +15%" | Exact (= C-228/C-229; +81% also verbatim). Calendar-year trend, not AI-attributed | "code block duplication ( +81% )" | https://www.gitclear.com/the_ai_code_quality_maintainability_gap |
| 41 | GitClear 2026b | Dated "June 2026" | Unverifiable. The page shows no date. The data run to "the first half of 2026" (= C-234) | "in the first half of 2026" | same |
| 42 | Cynthia et al. | 1,210 merged agent bug-fix PRs, 206 Python repos; KLOC density; SonarQube differential quote | Exact (= C-697 for the differential quote) | "density as issues per thousand lines of code (KLOC)" | https://arxiv.org/pdf/2601.20109 |
| 43 | Cynthia et al. | "Human Baseline: None exists in this study" | Exact | "Our study lacks a matched human baseline" | same |
| 44 | Cynthia et al. | Table 2 rows for Claude, Copilot, Cursor, Devin, Codex | Exact (the source prints "53.3 (8/15)" without a % sign). "% w/ Issues" counts any SonarQube issue, mostly code smells. Claude n = 15, Cursor n = 40 | "Copilot 20.8(22/106) 235 2.2 0.0 10.1 94 45.8" | same |
| 45 | Cynthia et al. | Table 3 rows quoted with a trailing cross-agent "Total" column (e.g. "BLOCKER \| 16 \| 4 \| 0 \| 1 \| 20 \| 41") | Roughly right. All per-agent cells are Exact, and the LOW/MEDIUM hotspot rows are assigned correctly (checked against the HTML). But **Table 3 has no cross-agent Total column**: 41, 7, 48, 3, 530, 95, 275, 156, 1059, 7, 59, 17, 83 are r6's own sums, placed inside quotation marks (rules a, b). The sums are correct | HTML Table 3 columns: Claude Code, Copilot, Cursor, Devin, OpenAI Codex only | https://arxiv.org/html/2601.20109v1 |
| 46 | Cynthia et al. | "No Vulnerability issues are detected, and Duplicate LOC remains below 3% across all agents." | Exact | as quoted | https://arxiv.org/pdf/2601.20109 |
| 47 | Cynthia et al. | "41" newly introduced BLOCKER-severity functional bugs across "1,210" PRs (line 862) | Not in source as printed. 41 = 16+4+0+1+20 (correct sum, but put in quotes). These are SonarQube static "Bug" rule hits (nearly half are python:S930), not observed functional failures | "python:S930 (incorrect number of function arguments), accounts for nearly half of all detected bug issues" | same |
| 48 | Patel et al. (Foresight-SWE) | Patel, Liao, Henderson, He, Chen; Oct 2026; NYU / Princeton / Stanford | Exact (v1 31 Oct 2026, only version) | "Shaswat Patel1, Michel Liao2, Peter Henderson2, He He1 & Valerie Chen3" | https://arxiv.org/pdf/2611.01181 |
| 49 | Patel et al. | "212 instances", "35 repositories and four programming languages" | Exact | "212 instances spanning four programming languages and 35 popular open-source repositories" | same |
| 50 | Patel et al. | Django Trac: 4,225 tickets, 1,988 (47.05%) bugs, 947 fixed | Exact | as quoted | same |
| 51 | Patel et al. | Human baseline: "the original human developer's PR1 introduced the defect" | Roughly right / Not in source. The paper never says PR1 authors are human. The instances are **selected because** PR1 introduced a defect, so the historical PR1 has a 100% defect rate by construction and cannot serve as a baseline (rule h) | "it captures many bugs that were critical enough to be raised and resolved by humans" | same |
| 52 | Patel et al. | Table 1 caption: 60.68%, 14.84%, 26.39%; prose 60.7% / 14.8%; best FRR 24.53% | Exact (best = Claude Opus 5) | "agents achieve an average resolve rate of 60.68%, but an average FRR of only 14.84%" | same |
| 53 | Patel et al. | "introduces the latent PR2 defect on 45.84% of all benchmark instances (calculated: 60.68% − 14.84%)" | Roughly right. The arithmetic is right, and FRR is a subset of resolved, so the same population. But the result means "passed PR1 tests, failed the held-out PR2 test", and it is a mean across 11 models. The sentence mixes a conditional ("among instances where … resolves") with an unconditional denominator. The conditional figure would be about 75.5% (1 − 14.84/60.68) | "FRR as the fraction of instances where an agent fully resolves the original task while also avoiding the defect" | same |
| 54 | Patel et al. | Severity quote: 124 major, 83 minor, 5 critical | Exact. But this is the severity of the **historical PR1 defects**, labelled by an LLM judge, not of anything the agents wrote. Line 864 presents it as a proxy for AI-caused incidents (Flag 5) | "We use LLM-as-a-judge to annotate each instance. Among the 212 instances, 124 are classified as major" | same |
| 55 | Patel et al. | PR1→PR2 linking | Not stated in r6 (rule i). Pairs come from explicit author references, or from changelogs, Trac and CVE/GHSA advisories followed by SZZ. Two LLM-judge filters apply; 11,609 candidates → 492 validated → 212. No precision is printed | "use SZZ … to infer PR1"; "We apply two LLM-as-a-judge filters" | same |
| 56 | Qi et al. | 30 merged fixes with test changes, drawn from "1,262 performance issues fixed by six agents in 582 repositories" | Exact. The sample is **purposive**: 30 of the 216 merged fixes that change a test, chosen where a deterministic harness and buildable toolchain were available | "the sample is purposive" | https://arxiv.org/pdf/2609.37985 |
| 57 | Qi et al. | 18 / 3 / 9 / 14 of 30 quote; 30.0% and 46.7% calculated | Exact (= C-950); arithmetic right. Framing: "no significant gain or regressed" is one combined category. The paper's own regression count is 8 of 30 slower than base at one workload size. The 14 are "unmentioned functional change[s]" found by generated tests, not confirmed defects | "8 of 30 fixes are slower than the base at one size, and generated tests over the changed lines found an unmentioned functional change in 14 of 30" | same |
| 58 | Qi et al. | No human baseline for the 30-PR re-execution | Exact (there is no human arm) | — | same |
| 59 | Uplevel | "nearly 800 developers"; "The group using Copilot introduced 41% more bugs…" | Exact (blog published 18 Oct 2024; press release 17 Sep 2024) | as quoted | https://uplevelteam.com/blog/ai-for-developer-productivity |
| 60 | Uplevel | Control group without Copilot access; unit per developer cohort | Roughly right. The test/control design is described in the press release, not in the cited blog. The press release calls it "bugs within pull requests". No data, bug definition, linking method or significance is published (rule j) | "segmented into a test group (those with Copilot access) and control group (those without access)" | https://uplevelteam.com/blog/genai-developers |
| 61 | (all) | Production incident rate per AI change: "not found" | Agree. No cited source links incidents to specific changes. He et al. say their proxies miss incidents | "both proxies miss defects, incidents, and maintainability" | https://arxiv.org/pdf/2607.01904 |
| 62 | Kraishan + He et al. | Proxy: "a full post-merge revert" as a sign of breaking failure; numbers repeated | Numbers Exact; label Roughly right. Neither study measures full reverts of a given PR. Kraishan counts revert-style commits on the PR's most-changed file. He et al. count the share of PRs that are themselves reverts | see rows 29, 34 | both |

## Ratings

No strength rating falls inside lines 768–865. The nearest one, at line 765, is Patel et al., rated "Strong". It is just outside this range, but its claims are checked here, and the rating does not fit the rubric:
- **Significance:** the paper is a descriptive benchmark. No significance test is reported for the headline FRR.
- **N ≥ 200:** N = 212 counts benchmark instances, not independent units.
- **Vendor independence:** the authors are academics and no funding statement was found. But the models evaluated include OpenAI and Anthropic models run through those vendors' own agent harnesses.
- **Human comparison:** the "human baseline" is selected on the outcome (row 51).

On the rubric this is Moderate at most, since one criterion (a significant result) is missing.

## Flags

**1. Too neat, either direction**
- *Toward "AI causes more rework":*
  - The Xia & Miller class-mix string shows agentic corrective 16% but drops human corrective 9% (row 23). The 46% figure is shown without the paper's null overall-maintenance and survival result (only paraphrased in RQ1a) or the absolute 4.0% vs 2.7% (rows 20, 22).
  - Patel's 45.84% "introduces the latent defect" figure (row 53) and the 124/5 major/critical severity counts (row 54) describe a benchmark selected on defects.
  - Uplevel's "41% more bugs" has no published method (row 60).
  - GitClear's churn figure is a 2024 *projection* (row 38).
- *Toward "AI is no worse":*
  - He et al. "revert rates held steady" leaves out that revert PRs per developer rose 1.4× and bug-fix PRs 2.6× (row 29).
  - Xia & Miller's own revert result (HR 1.42, not significant) is missing from the revert section (row 25).

**2. "Strong" ratings resting on vendor funding or small samples**
- None inside the range. Patel's Strong rating at line 765 is discussed under Ratings.
- Small-n per-agent cells are reported without caveat: Cynthia Claude Code 53.3% from 8/15 PRs; Kraishan Claude Code n = 267.

**3. Conclusions built by combining separate datasets**
- Lines 860–864 build an "incident proxy" from four different measures in four studies: Kraishan revert-message commits on a file; He et al. share of PRs that are reverts; Cynthia SonarQube rule hits; Xia & Miller Semgrep findings. Patel's severity labels for human-era benchmark defects are added on top.
- Cynthia's cross-agent totals are r6's own sums, quoted as if printed (row 45).

**4. "Not found" answers**
- Production incidents traced to an AI-written change: "not found" is **correct**. None of the cited sources has it (row 61).

**5. Framing that misstates what was measured**
- De Michele: "later same-file fix PR" (temporal, file overlap, AI-only comparison) is filed under corrective fix rates (row 16).
- Kraishan: a revert-style commit touching the most-changed file is presented as "the PR was reverted" and as "a full post-merge revert" (rows 34, 62).
- He et al.: "PR is a revert" is presented as a per-PR revert rate (row 29).
- Cynthia: SonarQube static "Bug" rule hits are called "functional bugs" (row 47).
- Kraishan's regex security smells and Xia & Miller's Semgrep findings at merge are filed under "Post-Merge Defect and Bug Introduction Rates".
- Patel: severity of the *historical* PR1 defects is presented as a proxy for AI-caused incidents (row 54).
- Qi: "no gain or regressed" and "unmentioned behaviour change" are read as regressions and defects (row 57).
- Uplevel: Copilot *access* per developer cohort, not AI-written changes (row 60).

**r6 rule breaches**
- **(a)/(b)** Cynthia Table 3 "Total" column, and the quoted "41" (rows 45, 47).
- **(c)** Mixed versions:
  - He et al. quote from v1 cited with the `/pdf/` link that serves v3 (row 28).
  - Takerngsaksiri `/pdf/` serves v2 while earlier checks used v1 (row 1; same numbers).
  - Xia & Miller cited three ways (`/html/v1`, `/abs`, portal), but that is one version.
- **(e)** GitClear 2026b dated "June 2026" without support (row 41).
- **(g)** Left out:
  - Xia & Miller absolute rates and revert HR (rows 22, 25);
  - He et al. 1.4× revert count and 2.6× bug-fix PRs (row 29);
  - Qi's 8/30 slower-at-one-size (row 57);
  - Kraishan pooled smell rates 2.9% vs 4.6% (row 36).
- **(h)** Baseline problems:
  - Line 770 claims every rate has a same-study, same-repo human baseline. That is not true for Kraishan, where the agent PRs come mostly from outside the 810 repos (row 30).
  - Patel's "human baseline" is selected on the outcome (row 51).
  - The Xia & Miller class-mix drops the human corrective share (row 23).
- **(i)** No linking method, precision or hand-check count is given in this range for:
  - Takerngsaksiri: file overlap, AIDev "fix" tag and Claude Opus judge, κ = 0.78, precision 27/30 (C-918);
  - Kraishan: revert commit message on the most-changed file (row 34);
  - He et al.: same-author bug-fix PR within 7/14 days (row 29);
  - De Michele: same file path and later AI fix PR (row 16);
  - Patel: author references, SZZ and LLM judges (row 55).
- **(j)** GitClear (sells developer and AI-impact analytics) and Uplevel (sells engineering analytics) are not labelled as vendors in this range. Neither publishes data here. Uplevel publishes no method.

## New primary sources

- **Patel et al., "Do Coding Agents Catch Their Own Bugs? (They Don't.)", Foresight-SWE**: arXiv 2611.01181, v1 31 Oct 2026. Not in Part 4.
- **GitClear 2024, "Coding on Copilot: 2023 Data Suggests Downward Pressure on Code Quality"**: 153M lines, Jan 2020 – Dec 2023. Part 4 lists the GitClear 2025 PDF and the 2026 pages, but not this 2024 report.

All other studies in the range are already in Part 4: Takerngsaksiri, De Michele, Xia & Miller, He et al., Kraishan, GitClear 2026b/c, Cynthia, Qi, Uplevel.

## Not checked

- The broken-up formula lines: there are none in this range.
- Patel's strength rating text at lines 761–765 is outside the range. It is commented on briefly under Ratings.
- GitClear 2024 publication month: no date on the local page.
- The full GitClear PDFs: these sit behind an email form and were not opened.
- Uplevel's underlying data: not published.
