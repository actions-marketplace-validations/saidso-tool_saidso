# r2 check, part A: lines 1–246 (summary, Q1 parts only, plus Question 1)

Checked 2026-11-16 against local copies in `sources/`. Two-column PDF text breaks up many quotes, so every quote my automatic matcher missed was checked by hand in the source text. Claims already covered in evidence.md (C-001 Becker 24/20/19 and N; C-002 the 39/43 pp arithmetic; C-005 METR N=349 and 1.4–2x; C-007 Peng 55.8% and CI; C-026 Perry SQL figures) are skipped unless r2 states them differently.

## Claims

| # | Study | Claim as reported (short) | Verdict | Source quote (verbatim, short) | Source URL |
|---|---|---|---|---|---|
| 1 | METR 2026b (survey) | **Median self-reported speed change is 3x** (quoted sentence) | **Exact**, on the survey page. The Feb 2026 uplift-update page (the one checked for C-006) has no 3x. Its only self-report line is "Some developers self-report very high speedups". The 3x is on the May 2026 survey page. Caveat r2 leaves out: the source says the speed median is filter-sensitive | "The median self-reported speed change (which we expect to be higher than value change) is 3x." / "The median answer to our speed measure is close to the boundary and so can be sensitive." | https://metr.org/blog/2026-05-11-ai-usage-survey/ |
| 2 | METR 2026b | N=349, incl. 87 SWEs, 71 researchers, 129 academics, 48 founders and managers | **Exact** | "a survey of 349 technical workers (including 87 software engineers, 71 researchers, 129 academics and PhD students, and 48 founders and managers)" | same |
| 3 | METR 2026b | 10 filtered out of 359 raw respondents | **Exact** | "We filter out 10 responses from the 359 unique respondents in our raw data (3% of sample)" | same |
| 4 | METR 2026b | 12 yrs programming, 19 months AI, 7 months agentic; 48% US; 50% Claude Code; 37% academics | **Exact** | "Respondents averaged 12 years programming, 19 months using AI for programming, and 7 months using agentic AI coding tools." | same |
| 5 | METR 2026b | ~70% paid, average $200 | **Exact** | "Approximately 70% of participants were paid to take the survey ... average pay is $200." | same |
| 6 | METR 2026b | Retrospective 1.3x (Mar 2025), 2x (Mar 2026), forecast 2.5x (Mar 2027) | **Exact** | "respondents retrospectively estimate 1.3x value of work in March 2025, estimate 2x in March 2026, and forecast 2.5x for March 2027." | same |
| 7 | METR 2026b | METR staff gave the lowest value estimates | **Exact** | "METR staff give the lowest change in value answers of any subgroup we study." | same |
| 8 | METR 2026b | "Early qualitative investigation of public outputs ..." (quote) | **Exact** | "Early qualitative investigation of public outputs plausibly suggests that especially high change in value estimates are overstated." | same |
| 9 | METR 2026b | Survey "compar[es] those self-reports against qualitative inspections of public outputs"; "qualitative audit suggests high value claims are overstated" | **Roughly right**: METR reviewed only the 7 responses with ≥10x on two value measures, and saw public outputs for just 2 of them. This is not a comparison across the 349 respondents, and not a check of founders | "We reviewed in detail the 7 responses in our data for which at least two value measures have values greater than or equal to 10x" / "In 2 of these 7 cases we were able to view public outputs" | same |
| 10 | METR 2026b → Becker | "the 40 percentage points" sentence | **Exact**. A footnote on the same page says "over 40 percentage points". This is METR restating Becker 2025, not new evidence | "our study in early 2025 found that people overestimated AI's effect on their time spent on tasks by 40 percentage points on average." | same |
| 11 | METR 2026b | Feb–Apr 2026; pub. May 11, 2026; METR nonprofit, makes no tool | **Exact** | "In February–April 2026, we ran a survey"; "DATE May 11, 2026"; "METR ... is a nonprofit" | same |
| 12 | Becker 2025 | Quoted table strings "Developers: 16 developers", "Tasks / Issues: 246 tasks", "Population: Experienced open-source developers with moderate AI experience ..." | **Roughly right**: the content matches (16 devs, 246 tasks, 5 yrs, 59%, 1,500 commits), but these strings do not appear in the paper text, the abstract or the blog. They read as paraphrases set out as quotations. They might sit in a figure image, which I couldn't extract | "on average, they have 5 years of experience working on their repository, representing 59% of that repository's lifetime, over which time they have made 1,500 commits" | https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf |
| 13 | Becker 2025 | Repos average 10 years, >1,100,000 LOC; devs 5 yrs, 1,500 commits | **Exact** | "Repositories average 10 years old with >1,100,000 lines of code" | same |
| 14 | Becker 2025 | $150/hr; tasks average two hours (blog quote) | **Exact** | "We pay developers $150/hr as compensation for their participation in the study." | https://metr.org/blog/2025-07-10-early-2025-ai-experienced-os-dev-study/ |
| 15 | Becker 2025 | 143 hrs labelled video, 29% of total hours (quote) | **Exact** | "we manually label 143 hours of recordings of developers' computer screens ... (representing 29% of the total hours" | paper |
| 16 | Becker 2025 | Table: "143 hrs video across 44 videos" | **Roughly right** (wrong pairing): the 143 h covers 128 recordings. The 44 is the subset of valid labelled AI-allowed videos used for model shares | "a subset of 128 screen recordings ... totaling 143 hours of video"; "Across the 44 valid labeled AI-allowed loom videos" | paper |
| 17 | Becker 2025 | Model shares: 3.7 Sonnet thinking 25%, 3.7 Sonnet 34%, 3.5 Sonnet 23%, GPT-4o 11%, Gemini 2.5 Pro 3%, o1 2%, none 16.4% | **Exact** | "used Claude 3.7 Sonnet (thinking mode), Claude 3.7 Sonnet, and Claude 3.5 Sonnet in 25%, 34%, and 23% of issues" | paper |
| 18 | Becker 2025 | Experts predicted 39% (econ) and 38% (ML) shorter | **Exact** | "predictions from experts in economics (39% shorter) and ML (38% shorter)" | paper |
| 19 | Becker 2025 | 19% slowdown CI +2% to +39% | **Exact** (uplift-update page) | "tasks to take 19% longer, with a confidence interval between +2% and +39%" | https://metr.org/blog/2026-02-24-uplift-update/ |
| 20 | Becker 2025 | Feb–Jun 2025 | **Exact** | "AI tools at the February–June 2025 frontier" (most issues done Feb–Mar 2025) | paper |
| 21 | Becker 2025 | "funded and run by METR" | **Not in source**: the paper has no funding statement. METR ran it, and METR is a nonprofit that makes no AI tool, so the rating isn't affected | Acknowledgments thank participants only | paper |
| 22 | Becker 2025 | 43 pp / 39 pp (calculated) | Covered by C-002. Arithmetic is right, and both terms are % change in completion time ("reduce completion time by 24%", "increases completion time by 19%"), so it is a cleaner comparison than C-002 suggested. METR's own "40 percentage points" (#10) backs the size | – | paper |
| 23 | Peng 2023 | 166 offers, 95 accepted, 45 treated / 50 control | **Exact** | "A total of 166 offers were sent ... and 95 were accepted ... 45 in the treated group and 50 in control." | https://arxiv.org/pdf/2302.06590 |
| 24 | Peng 2023 | "70 completed (35 per arm)" | **Roughly right**: the wording is ambiguous and could mean 35 in total (C-008 read it as 35) | "Thirty-five developers from both the treated and control groups completed the task and survey." | same |
| 25 | Peng 2023 | Upwork, ages 25–34, India/Pakistan, 6 yrs experience (quote) | **Exact** | "The group has an average coding experience of 6 years" | same |
| 26 | Peng 2023 | May 15–June 20, 2022; pub. Feb 13, 2023; HTTP server in JS "as quickly as possible" | **Exact** | "The experiment began on May 15, 2022 and ended on June 20, 2022"; "arXiv:2302.06590v1 ... 13 Feb 2023" | same |
| 27 | Peng 2023 | 71.17 vs 160.89 min; 55.8% reduction; p=0.0017 | **Exact** | "71.17 minutes and 160.89 minutes for the control group. This represents a 55.8% reduction in completion time. The p-value for the t-test is 0.0017" | same |
| 28 | Peng 2023 | Success rate +7 pp, n.s., CI [-0.11, 0.25] | **Exact** | "success rate is 7 percentage points higher ... not statistically significant" | same |
| 29 | Peng 2023 | 35% pooled estimate (quote) | **Exact** quote. r2 now correctly calls it pooled. But the source shows the control half never used Copilot: they estimated a *hypothetical* gain after a 1-minute demo video. So it is not a perception of the participants' own measured speed "in the same individuals" | "We also asked the control group to estimate the size of the speed gain they would have experienced if they used GitHub Copilot, after showing them a 1-minute demo video." | same |
| 30 | Peng 2023 | **"20.8 pp error (calculated: 55.8% minus 35%)"** | **Roughly right on arithmetic, not a like-for-like gap.** 55.8% is a *reduction in completion time* (1 − 71.17/160.89). 35% is a stated *productivity gain*. The authors use the same loose framing ("55.8% increase in their revealed productivity"), but measured in the same units: speed gain is 160.89/71.17 − 1 = **+126%** vs +35% (≈91 pp gap); or, in time-reduction terms, a 35% productivity gain is a **25.9%** time cut vs 55.8% (≈30 pp gap). The direction (underestimation) holds on every reading. The 20.8 figure doesn't hold up, and part of the pooled 35% comes from people who never used the tool | "estimated a 35% increase in productivity, which is an underestimation compared with the 55.8% increase in their revealed productivity." | same |
| 31 | Peng 2023 | WTP $27.25 vs $16.91/month | **Exact** (source adds: significant at 95%) | "The average irrelevant price for the treated group is $27.25, and ... control group is $16.91" | same |
| 32 | Peng 2023 | Authors at Microsoft Research, GitHub Inc., MIT Sloan; vendor-run | **Exact** (affiliations, plus Microsoft Research ethics board approval) | "1Microsoft Research ... 2GitHub Inc. ... 3MIT Sloan School of Management" | same |
| 33 | Vaithilingam 2022 | 23 of 24 rated Copilot more helpful | **Exact** | "Furthermore, 23 of 24 participants answered that Copilot was more helpful than Intellisense." | http://glassmanlab.seas.harvard.edu/papers/copilot_lbw_chi22.pdf |
| 34 | Vaithilingam 2022 | 19 of 24 preferred Copilot | **Exact** | "19 of 24 participants answered that they preferred Copilot over Intellisense." | same |
| 35 | Vaithilingam 2022 | Helpfulness 6.16 vs 4.45 on 1–7 scale, p<0.001 | **Exact** | "(6.16 vs. 4.45 on average). This difference is statistically significant (student t-test: p < 0.001)." | same |
| 36 | Vaithilingam 2022 | Copilot users failed 5 tasks vs 2 | **Exact**, but r2 leaves out the next sentence: the difference is not significant | "Intellisense users failed twice while Copilot users failed 5 times. This difference is not statistically significant." | same |
| 37 | Vaithilingam 2022 | 3 of 5 Copilot failures from incorrect generated code; IntelliSense failures from plotting library | **Exact** | "Out of the 5 task failures when using Copilot, 3 were caused by incorrect code generated by Copilot" | same |
| 38 | Vaithilingam 2022 | ~1 min mean difference, p=0.53 | **Exact** | "about 1 min. Yet the mean difference is not statistically significant (student t-test, p = 0.53)." | same |
| 39 | Vaithilingam 2022 | Only 10 felt more confident in Copilot code | **Exact** | "only 10 participants self-reported that they felt more confident about the code generated by Copilot" | same |
| 40 | Vaithilingam 2022 | 20-minute limit; orange-cell quote (cited to tianyi-zhang copy) | **Exact** (both copies have identical text) | "Table cells in the orange background indicate sessions in which participants did not solve the task within 20 minutes." | https://tianyi-zhang.github.io/files/chi2022-lbw-copilot.pdf |
| 41 | Vaithilingam 2022 | N=24, two research universities, students + 1 SWE; counterbalanced within-subjects; Apr 2022 | **Exact** | "We recruited 24 participants ... through mailing lists of two research universities ... 1 was a software engineer"; "counterbalanced" | glassmanlab |
| 42 | Vaithilingam 2022 | "Harvard University (no vendor grant)" | **Roughly right**: funded by NSF; one co-author (Zhang) is at Purdue. No vendor funding, so "No" holds | "supported by the NSF under Grant No. IIS-2107391 and Grant No. CCF-2123965" | glassmanlab |
| 43 | Perry 2022/23 | 47 participants, 5 tasks, Python/JS/C (quote cited to ResearchGate) | **Exact** in the arXiv copy (ResearchGate URL 403, same paper). Split is 33 AI / 14 control | "47 participants conducted five security-related programming tasks spanning three different programming languages" | https://arxiv.org/pdf/2211.03622 |
| 44 | Perry 2022/23 | "four of our five" tasks | **Exact** | "wrote insecure solutions more often than those without access to an AI assistant for four of our five programming tasks." | same |
| 45 | Perry 2022/23 | 12% vs 29% secure on Q3 (sandboxed directory) | **Exact**. Control is 14 people, so 29% ≈ 4 people | "only 12% of participants with access to the AI assistant wrote secure solutions compared to 29% in the control group." | same |
| 46 | Perry 2022/23 | "12% vs. 29% on Q3, p = 0.019" | **Roughly right**: p=0.019 belongs to the symlink-handling sub-outcome, not to the 12% vs 29% secure rate | "participants in the experiment group were far more likely to not correctly handle symlinks within the file paths (p = 0.019)." | same |
| 47 | Perry 2022/23 | AI group more likely to believe code secure | **Exact** quote (abstract). The paper reports only group averages on Likert items; I found no significance test for the belief gap | "Participants with access to an AI assistant were also more likely to believe they wrote secure code" | same |
| 48 | Perry 2022/23 | 48.5% / 51.5% never adjusted temperature / length | **Exact** (= 16/33, 17/33 of the AI group) | "48.5% of participants never adjusted the temperature for any question and 51.5% never adjusted the response length" | same |
| 49 | Perry 2022/23 | codex-davinci-002; Nov 2022 / revised Dec 2023; random assignment | **Exact** | "arXiv:2211.03622v3 ... 18 Dec 2023"; "participants were randomly assigned" | same |
| 50 | Perry 2022/23 | Funder "Stanford University; No" | **Roughly right**: Stanford is the institution. Funders are NSF, DARPA, Simons Foundation, UBRI, NTT Research. None is OpenAI, so "No" holds | "This work was funded by NSF, DARPA, the Simons Foundation, UBRI, and NTT Research." | same |
| 51 | Ziegler 2022 | "2,631 survey responses matched to telemetry" | **Roughly right**: the 2,631 quote is exact (intro), but the methods give 2,047 responses actually matched to usage data, and the acceptance-rate correlation uses n=1,780 | "we received 2,047 responses we could match to usage measurements during the 4 week period" | https://arxiv.org/pdf/2205.06537 |
| 52 | Ziegler 2022 | Acceptance rate 27%, DCPU >31 | **Exact** | "GitHub Copilot has an acceptance rate of 27% and a mean DCPU in excess of 31." | same |
| 53 | Ziegler 2022 | ρ=0.24, P<0.0001 | **Exact** | "acceptance rate correlates best with aggregate productivity (ρ = 0.24, P < 0.0001)." | same |
| 54 | Ziegler 2022 | First component explains 43.2% | **Exact** | "explains 43.2% of the variance" | same |
| 55 | Ziegler 2022 | Unpaid technical preview; Feb–Mar 2022; GitHub Inc.; pub. May/Jun 2022 | **Exact** | "participants of the unpaid technical preview"; "Between 10th February 2022 and 6th March 2022"; "GitHub, Inc."; "MAPS '22, June 13, 2022" | same |
| 56 | O'Brien et al. | "The strongest predictor of perceived productivity is the number of lines of generated code typically accepted at once..." | **Exact** (abstract). N=868 survey; the "lines accepted" measure is self-reported, not telemetry, so "similarly" to Ziegler is loose | "We surveyed 868 scientists who program" | https://arxiv.org/html/2512.19644v3 |
| 57 | Stray 2026 | 26,317 commits, 703 repos, 25 users / 14 non-users | **Exact** | "We analyzed 26,317 unique non-merge commits from 703 of NAV IT's GitHub repositories ... 25 Copilot users and 14 non-users." | https://arxiv.org/pdf/2509.20353 |
| 58 | Stray 2026 | N=4,095 dev-weeks, 105 weeks; 13 interviews | **Exact** | "The final dataset consisted of N=4095 weekly observations, based on 105 weeks"; "as well as 13 interviews" | same |
| 59 | Stray 2026 | Felt more productive, drudgery relief (quote) | **Exact** | "Developers in our study largely felt Copilot made them a bit more productive, primarily by alleviating drudgery" | same |
| 60 | Stray 2026 | No significant commit change (quote) | **Exact** | "We did not find any statistically significant changes in commit-based activity for Copilot users after they adopted the tool" | same |
| 61 | Stray 2026 | Negligible correlation, RQ2 (quote) | **Exact**. The results section gives ρ=0.17 for commit count (p=0.406, called "weak") and ρ≈0.09 for net lines ("negligible") | "we found a negligible correlation between perceived productivity and commit metrics." | same |
| 62 | Stray 2026 | "no strong correlation" (v2 HTML quote) | **Exact** | "Our quantitative analysis found no strong correlation between a developer's change in weekly commits and their self-reported productivity change" | https://arxiv.org/html/2509.20353v2 |
| 63 | Stray 2026 | Users more active before adoption, p<0.00555 | **Exact** | "Copilot users were significantly more active than non-users (p < 0.00555), both before and after adoption." | pdf |
| 64 | Stray 2026 | Research Council of Norway, grants 321477 and 357147 | **Exact** | "TransformIT (grant 321477) and Kairos (grant 357147)" | pdf |
| 65 | Stray 2026 | "published January 28, 2026" (filed under 2026) | **Roughly right**: that is the v2 date. The arXiv ID 2509 means v1 was posted in Sept 2025, so its placement as a 2026 study is arguable | "arXiv:2509.20353v2 [cs.SE] 28 Jan 2026" | pdf |
| 66 | Summary / Q1 table | "Six primary studies (calculated)": "four published in 2022–2025 and two published in 2026, plus one 2026 survey proxy" | **Contradicted by r2's own table**: the table has 7 rows. Non-proxy: Becker, Peng, Vaithilingam, Perry (2022–25) and Stray (2026) = 5. Proxies: Ziegler (2022) and METR 2026b (2026). Only one non-proxy 2026 study exists. Line 4 itself names five | (internal count) | – |
| 67 | Summary line 4 / line 29 | "direction of perception error depends on codebase maturity and task structure" | **Not in source**: no study tests this. It is r2's synthesis across five studies with different tools, populations and measures | – | – |

Verdict counts (67 rows; #22 is a note on an already-covered claim, not counted): **Exact 53 · Roughly right 10 · Not in source 2 · Contradicted 1 · Unverifiable 0**.

## Ratings

All seven Q1 ratings match the rubric:
- Becker: Moderate (developer N=16). Agree.
- Peng: Weak (N<200, vendor-run). Agree.
- Vaithilingam: Weak (N=24, n.s.). Agree.
- Perry: Moderate (N=47). Agree. The funder line is wrong (see #50), but the vendor criterion still passes.
- Ziegler: Weak (observational, vendor). Agree.
- Stray: Weak. Agree.
- METR 2026b: Weak (survey). Agree.

None is rated Strong. One caveat: Perry's "significant primary result" rests on per-task tests in a 33-vs-14 sample, and the overconfidence half of the finding has no reported significance test.

## Flags

**1. Supports "about half fall into an unnoticed trap" too neatly**
- The METR 2026b "40 percentage points" sentence (#10) restates Becker 2025. It is not a second, independent finding. Citing it alongside Becker risks double-counting the one RCT that shows overestimation.
- METR 2026b's "plausible overstatement" rests on 2 of 7 extreme (≥10x) respondents whose public outputs could be viewed (#9). It says nothing about the typical respondent, or about the 48 founders and managers.
- Against the narrative, also in r2: Peng shows *underestimation*. Stray shows perception decoupled from commits, not people who are slower than they think.

**2. "Strong" ratings resting on vendor funding or small samples**
- None in Q1.

**3. Conclusions built by combining separate studies**
- Summary line 4 and line 29 build a cross-study pattern ("overestimation in mature or security-critical tasks ... underestimation in greenfield tasks", "depends on codebase maturity and task structure"). No single study tests it, which conflicts with r2's own rule that studies are "never combined into a composite conclusion" (#67).
- The "six primary studies (calculated)" count is internally inconsistent (#66).

**4. Answered "not found"**
- Q1 direct evidence on startup founders: "Not found" (line 25, and line 4). METR 2026b is offered as a proxy, but the page reports no founder-specific results. It only mentions higher perceived uplift among people who "work at startups".

**5. Framing misstates what was measured**
- **Peng:** the 35% estimate pools treated developers with control developers who never used Copilot and estimated a hypothetical gain after a 1-minute video (#29). It is not a perception-vs-measurement comparison "in the same individuals". The 20.8 pp gap subtracts a productivity-gain estimate from a time reduction (#30). Like-for-like gaps are ~30 pp (time terms) or ~91 pp (speed terms).
- **METR 2026b:** the 3x is a *speed* median that METR itself expects to overstate *value*, and flags as filter-sensitive (#1). The "qualitative audit" covers 7 responses (#9).
- **Perry:** "perception" is a self-rated Likert belief about security, not speed or output. p=0.019 is attached to the wrong comparison (#46).
- **Vaithilingam:** the study has no perceived-speed or perceived-output measure. "Overestimation" is r2's inference from helpfulness ratings vs task failures, and the 5-vs-2 failure gap is itself not significant (#36).
- **Ziegler:** acceptance rate is a usage metric, not an objective productivity outcome. r2 labels it a proxy but still counts it among studies that measure perception against objective outcomes. O'Brien's "lines accepted" is self-reported (#56).
- **Stray:** filed as a 2026 study on its v2 date. v1 dates from Sept 2025 (#65).
- **Becker:** quoted "table" strings are not verbatim (#12), and "143 hrs across 44 videos" misattaches the 44 (#16).

## New primary sources

Studies in this range that are not in evidence.md Part 4:
- Ziegler et al. 2022, "Productivity Assessment of Neural Code Completion" (arXiv 2205.06537), GitHub Inc.
- Stray, Brandtzæg, Wivestad, Barbala & Moe, "Developer Productivity With and Without GitHub Copilot" (arXiv 2509.20353, v2 Jan 2026)
- METR 2026b, "Measuring the Self-Reported Impact of Early-2026 AI on Technical Worker Productivity" (metr.org/blog/2026-05-11-ai-usage-survey/). Part 4 lists only the "METR 2026 uplift update". C-005 attributed the survey's N=349 to that page, but the survey is a separate primary source.
- O'Brien, Parker, Eisty & Carver, "A survey of generative AI adoption and perceived productivity among scientists who program" (arXiv 2512.19644)

Becker, Peng, Vaithilingam and Perry are already in Part 4.

## Not checked

- Summary lines 6–8 (Q2–Q5 previews): assigned to other checkers.
- Becker 24% / 20% / 19% and N: covered by C-001. METR N=349 and 1.4–2x: covered by C-005. Peng 55.8% and CI: covered by C-007.
- Becker "Cursor Pro with frontier models": consistent with the abstract, not checked further.
- The Becker table strings (#12) may exist in a figure image in the PDF. No PDF renderer was available to check images.
