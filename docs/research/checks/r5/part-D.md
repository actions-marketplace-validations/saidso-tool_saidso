# r5 check, part D: lines 958–1075 (Question 4: does faster building lead to more launches that get no users?)

Checked 2026-11-16 against local copies in `sources/`. Where the local text lacked tables, I read the arXiv HTML for Cao & Bhatia v3 (open access) and ran `pdftotext -layout` on the local PDFs. Claims already in evidence.md are skipped unless r5 states them differently (see "Not checked").

The range covers eight studies: Cao & Bhatia, He et al. (Cursor), Appfigures, Cui et al., Kim, Kang & Song, RevenueCat, Chen & Stratton and GitClear. **Cheng & Gao, Stripe Atlas and GitHub repository abandonment are not in this range.** r5 cites Cheng & Gao at line 842 and Stripe Atlas at lines 883 and 1139. Demirer appears only as a Cui et al. co-author.

## Focus: does any figure tie "launches with no users" to AI-assisted building in the same products?

**None does.** Each figure either measures AI use in the same unit but has no user outcome, or measures user outcomes against a market-wide time trend.

| Study | How AI use is measured | Same products/units? | Outcome type | Verdict |
| --- | --- | --- | --- | --- |
| Cao & Bhatia | Category-level exposure score (LLM-rated product descriptions) × post-2022Q4 | **No**. "rather than across ventures' adoption or usage of specific AI tools which cannot be observed in our data" | Website visits ≥50/month one year after launch (Semrush) | Cross-category DiD, so better than a pure time trend. Venture-level AI use is not observed |
| Kim, Kang & Song | Pre/post ChatGPT release (Nov 30, 2022), solo vs team | **No**. No AI-use variable at all | Launch counts; Product Hunt launch-day ranking share (upvotes/engagement); one-shot (no update in 12 months) | Market-wide time trend |
| Appfigures | None. The author attributes the change to AI, TikTok and subscriptions | No | Count of new iOS apps (estimates) | Market-wide time trend, with **no user outcome at all** |
| RevenueCat (charts sourced from Appfigures) | None. "vibe coding era" is a date label (2025+) | No | Launch counts; revenue share by launch cohort | Market-wide trend plus a cohort-age comparison |
| He et al. (Cursor) | Cursor config files in the repo | Yes | Code lines, static-analysis warnings, complexity | Same units, but **no users or launches** |
| Cui et al. | RCT access to Copilot | Yes | PRs, commits, builds | Same developers, but **no users or launches** |
| Chen & Stratton | Firm adoption of AI assistants or agents | Yes | Code volume, Jira issues/epics, employment | Same firms, but **no users or revenue** |
| GitClear | None (calendar years) | No | Shares of code-change types | Market-wide time trend |

The section's opening sentence (line 960) says "faster AI-assisted building has triggered a surge in product launches ... that fail to capture user traffic, top-tier user rankings, revenue share, or resolved software features". **It joins these separate datasets into one causal chain that no single study shows** (Flag 3).

## Claims

| # | Study | Claim as reported (short) | Verdict | Source quote (verbatim, short) | Source URL |
| --- | --- | --- | --- | --- | --- |
| D-01 | Intro (l. 960) | Faster AI building "has triggered a surge in product launches ... that fail to capture user traffic, top-tier user rankings, revenue share, or resolved software features" | **Not in source**: r5's own synthesis across 8 datasets. No cited study measures AI use and user outcomes for the same launches | Cao & Bhatia: AI usage "cannot be observed in our data" | (multiple) |
| D-02 | Cao & Bhatia | First public Nov 9, 2025; v3 linked | Exact | "v1: Sun, 9 Nov 2025"; "v3: Tue, 8 Sep 2026" | https://arxiv.org/abs/2511.06545v3 |
| D-03 | Cao & Bhatia | N = 14,042 one-year surviving ventures | **Roughly right, misapplied**. 14,042 is the survivor subsample (Table 1 Panel B), used for the financing regressions (N = 14,041). The survival results r5 cites use **33,155** ventures (Table 5) | "Observations 33,155 33,155 33,155" (Table 5); "of which 33,155 has standalone websites and are used in venture-level analyses" | https://arxiv.org/html/2511.06545v3 |
| D-04 | Cao & Bhatia | 2021Q1–2024Q4 | Exact | "41,487 digital ventures first launched between 2021Q1 and 2024Q4" | same |
| D-05 | Cao & Bhatia | Controls for team size | Exact | "controls for venture age, founding-team size, and founders' demographic, educational, and employment backgrounds" | same |
| D-06 | Cao & Bhatia | "tests solo share in Table A4" | Exact. r5 omits the result: **no differential change in solo share** (coefficient −0.005, SE 0.017; mean solo share 0.806) | Table A4 col. (1) "indicator of solo founder" | same |
| D-07 | Cao & Bhatia | Semrush "covers nearly all website domains with any observed user traffic at all" (quote) | Exact | "Semrush's data collection covers nearly all website domains with any observed user traffic at all" | same |
| D-08 | Cao & Bhatia | "The outcome Survival 1 Year After Launch has a mean of 0.424." (quote) | Exact. This is the Panel A full-sample mean, pre- and post-period pooled | "Panel A presents statistics for the full sample. The outcome Survival 1 Year After Launch has a mean of 0.424." | same |
| D-09 | Cao & Bhatia | 57.6% (calc. 1 − 0.424) of Product Hunt launches have "zero observed web traffic or inactive domains" one year after launch; labelled the "Baseline Zero-Traffic Rate" | **Contradicted**. The arithmetic is right, but survival means **≥50 monthly visits**, so the 57.6% includes live sites with 1–49 visits. It is also the full-sample mean (both periods, websites only), not a pre-AI baseline | "an indicator equal to 1 if the venture's website receives at least 50 monthly visits a year after its first launch and 0 otherwise"; "We use 50 rather than zero visits as the threshold" | same |
| D-10 | Cao & Bhatia | −3.5% (p = 0.050) / −5.8% (p = 0.003) (quote) | Exact (= C-017). The source does not say whether this is % or pp (rule d) | "suffered declines of 3.5% ( p =0.050) in partially exposed categories and a larger 5.8% ( p =0.003)" | same |
| D-11 | Cao & Bhatia | "Post-AI coding exposure" reduces the chance of keeping traffic | Roughly right (Flag 5). Exposure is a **category** property; venture AI use is not observed. r5 also omits the same-outcome subgroup result: survival does not fall for software-experienced founders in partially exposed categories (rule g) | "survival rate does not suffer in partially exposed product categories among ventures with software-experienced founders" | same |
| D-12 | He et al. (Cursor) | First public Nov 2025; v3 PDF | Exact (v1 6 Nov 2025; v3 26 Jan 2026; = C-682) | "arXiv:2511.04427v3 [cs.SE] 26 Jan 2026" | https://arxiv.org/pdf/2511.04427 |
| D-13 | He et al. | Staggered DiD (Borusyak) + PSM + panel GMM | Exact | "difference-in-differences (DiD) design with staggered adoption"; "Panel GMM models" | same |
| D-14 | He et al. | Appendix balance table: "Users Involved 1247.79 vs 414.90 ... **Commits** 2870.82 vs 564.84 ..." etc. | **Roughly right**. All values match Table 5, but the 2870.82 / 564.84 / 0.147 row is **Comments**, not Commits | "Comments 2870.82 564.84 0.147"; "Users Involved 1247.79 414.90 0.137" | https://arxiv.org/html/2511.04427v3 |
| D-15 | He et al. | Jan 2024–Aug 2025; most adoptions Aug 2024–Mar 2025 | Exact | "entire observation period (Jan 2024 to Aug 2025)"; "most of the adoptions happening between August 2024 and March 2025" | same |
| D-16 | He et al. | CMU authors, independent of Cursor | Exact. Funding: NSF, plus "research awards from Google and the Digital Infrastructure Fund". Google sells AI coding tools but not Cursor | "Foundation (awards 2317168 and 2120323) and research awards from Google" | same |
| D-17 | He et al. | Three abstract quotes (3-5x; warnings +30%, complexity +41%; "self-reinforcing cycle") | Exact | "Static analysis warnings increase by 30% and code complexity increases by 41% post-adoption according to the Borusyak et al. (2024) DiD estimator" | same |
| D-18 | He et al. | Warnings +30%, complexity +41% given as *the* result | **Roughly right (rule g)**. The same paper gives TWFE +18.48% / +26.04%, and a third estimator finds negative, non-significant effects on both outcomes | "(+30.26% and +18.48%) and code complexity (+41.64% and +26.04%), while the Callaway and Sant'Anna (2021) estimator yields negative but statistically insignificant estimates" | same |
| D-19 | Appfigures | First public Dec 5, 2025 | Exact | "12/5/25" | https://appfigures.com/resources/insights/20251205?f=2 |
| D-20 | Appfigures | "App Store release telemetry time series"; all new iOS releases | **Roughly right**. These are Appfigures estimates, with no method or N given. It is a 3-minute newsletter "insight" by one author. The unit varies within the page ("new app submissions", "releases", "new apps") | "Apple's App Store saw 557K new app submissions in 2025"; "All figures included in this report are estimated." | same |
| D-21 | Appfigures | "After hitting all-time highs in 2016 with over 1 million new apps, releases began a steady decline." | Exact | as quoted | same |
| D-22 | Appfigures | 491K (2020), 448K (2024), 557K (2025) quote with "..." | Exact. The ellipsis drops the 2022 (434K) and 2023 (424K, "lowest point since 2012") values | "by 2023 they hit a low of 424K, the lowest point since 2012" | same |
| D-23 | Appfigures | +109K (calc. 557K − 448K) | Exact (the source says +24%) | "a whopping 24% increase from 2024" | same |
| D-24 | Appfigures | Surge "driven by non-technical founders vibe coding uncompetitive apps" | **Roughly right, misframed** (Flags 1, 5). The author gives **three** causes (vibe coding, TikTok virality, subscriptions) and does not call the apps uncompetitive. The tone is positive ("renaissance", "sustainable businesses"). No user or revenue data | "It doesn't mean these apps are competitive on features or experience"; "2. TikTok Proved Viral Growth Is Real"; "3. Subscriptions Actually Make Money" | same |
| D-25 | Appfigures | "LLMs like ChatGPT and Claude ... going into the App Store nevertheless." (quote) | Exact | as quoted | same |
| D-26 | Appfigures | Doesn't sell AI coding tools; sells ASO/analytics | Exact. It does benefit from more app makers: the post ends with a product pitch | "Learn more about the tools or schedule a demo" | same |
| D-27 | Appfigures | Intro (l. 960) cites Google Play "via RevenueCat and Appfigures" | **Roughly right (rule g)**. Appfigures covers iOS only and says Android differs | "Google Play tells a very different story" | same |
| D-28 | Cui et al. | First public version 2024 | **Unverifiable** from the cited draft, which is dated February 2025 | "February 2025" | https://economics.mit.edu/sites/default/files/inline-files/draft_copilot_experiments.pdf |
| D-29 | Cui et al. | N 4,867; MS 1,746 (616 individual, 1,130 team, avg 6.2); Accenture "only a few hundred"; Anon 3,054 | Exact. But 1,746 + 3,054 = 4,800 (calculated), leaving 67 for Accenture against "a few hundred". The paper's subsamples don't add up as printed | "616 developers were individually randomized and 1,130 ... average team size of 6.2"; "only a few hundred developers participated"; "It involved 3,054" | same |
| D-30 | Cui et al. | Sept 2022–April 2024 | Exact | "started in the first week of September 2022"; "By April 2024, the adoption rate for the treated group is 69.4%" | same |
| D-31 | Cui et al. | MIT GenAI funding; co-run by Microsoft | Exact. Jaffe and Peng are Microsoft employees; experiments were "run by the companies" | "Jaffe: Microsoft. ... Peng: Microsoft." | same |
| D-32 | Cui et al. | "Table 3 Complete Results", PR row: all 16 estimates and SEs | Exact (Table 3, Appendix A) | "Pull Requests 7.63*** 6.81*** 10.53 27.38** 52.65*** 22.54** 15.97 17.94 1.70 2.77 54.03 54.03 6.24*** 5.23*** 18.73 26.08**" | same |
| D-33 | Cui et al. | Commits row (incl. MS IV +5.54, SE 22.20) | Exact. The MS IV cell is shifted in the PDF layout, so 5.54 (22.20) is assigned by position. Anon. Company has no commits or builds data | "Commits 7.03*** 6.42*** [5.54] 18.32 12.85 -8.67 -3.60 -4.48 ... 7.25*** 5.82** 0.97 13.55" | same |
| D-34 | Cui et al. | Builds row (incl. MS IV +5.87, SE 27.25) | Exact (same layout caveat) | "Builds 7.11*** 7.25*** ... 23.19 39.66*** 13.70 96.05*** 92.40*** ... 8.23*** 7.56*** 49.66** 38.38***" | same |
| D-35 | Cui et al. | Build success row (incl. MS IV +3.92, SE 8.17) | Exact (layout caveat). The unit is % of the control mean, not pp (C-183) | "-19.59*** -18.10* -17.40**"; "-1.13 -1.05 -5.39 -5.53"; "3.92 (8.17)" | same |
| D-36 | Cui et al. | Quotes: 26.08% "Our preferred estimates..."; 13.55%; 38.38% | Exact | "Our preferred estimates from an instrumental variable regression suggest that usage of the coding assistant causes a 26.08% (SE: 10.3%) increase" | same |
| D-37 | Cui et al. | Adoption quotes: 8.5%; 9.4 pp (81.6 vs 72.1); 4.7 pp (79.2 vs 74.4) | Exact | "during the first two weeks of the Microsoft experiment, only 8.5 percent of the treated group signed up for GitHub Copilot" | same |
| D-38 | Kim, Kang & Song | Product Hunt "more than 315,000 products" as of July 30, 2025 | Exact | "As of July 30, 2025, more than 315,000 products had been launched on the platform." | https://arxiv.org/pdf/2605.10291 |
| D-39 | Kim, Kang & Song | Breaks out 1, 2, 3, 4, 5, 5+ makers | Exact (Table A7). "Makers" are the people listed on the launch, not company headcount | Table A7 "Team size 1 ... 5+" | same |
| D-40 | Kim, Kang & Song | "independent of vendors" | Not in source: there is no funding statement (= C-154) | – | same |
| D-41 | Kim, Kang & Song | "...continued to grow toward twice its pre-release level by 2025" (quote) | Exact | as quoted | same |
| D-42 | Kim, Kang & Song | β = −0.324 quote; Figure A3: Top 100 −0.324, Top 150 −0.401, Top 200 −0.439 | Exact. r5 omits the Top 50 panel (b = −0.315) | "(a) Top 50 categories ... b = - 0.315 ... (b) Top 100 categories ... b = - 0.324" | same |
| D-43 | Kim, Kang & Song | Table A1 monthly means/SD/min/max; calculated +1,675.41, +1,479.66, +195.75 | Exact; arithmetic correct | "Total ventures 1,664.53 260.26 1,298 2,254 3,339.94 1,152.12 2,202 6,934" | same |
| D-44 | Kim, Kang & Song | All products: team share −2.0 pp (quote) | **Roughly right**. The quote is exact and Figure 6a shows −2.0 pp, but Table A6 of the same paper gives **−15.1 pp** (0.342 → 0.191, p < 0.001). Table A1 implies 20.8% → 16.2% (−4.6 pp, calculated). The source contradicts itself; r5 doesn't say so | "All 0.342 0.191 -0.151 [-0.164, -0.139] < 0.001" (Table A6) | same |
| D-45 | Kim, Kang & Song | Top 50: −0.5 pp | Exact, but **not significant** (p = 0.389), which r5 doesn't report | "Top 50 0.344 0.339 -0.005 [-0.018, 0.007] 0.389" | same |
| D-46 | Kim, Kang & Song | Top 30: 38% → 40%, +1.4 pp, p = 0.057 | Exact | "team representation rises from 38% to 40% (p = 0.057)" | same |
| D-47 | Kim, Kang & Song | Top 10: 50% → 53%, +3.3 pp, p = 0.006 | Exact | "increasing from 50% to 53% (p = 0.006)" | same |
| D-48 | Kim, Kang & Song | Top 10 change by team size (−3.8, −0.3, +0.2, +1.1, +0.6, +2.0 pp), cited to "Figure A6" | **Roughly right**. The values are from Figure 6b / Table A7; Figure A6 is a quarterly time series. Sizes 2, 3 and 5 are **not significant** (p = 0.723, 0.676, 0.087). Even so, r5 says duos "lost share" and teams of 3 "expanded their dominance" | "2 0.202 0.200 -0.003 [-0.017, 0.011] 0.723"; "3 0.113 0.115 0.002 [-0.009, 0.014] 0.676" | same |
| D-49 | Kim, Kang & Song | "Post-ChatGPT gains are concentrated among larger teams..." (quote) | Exact | as quoted | same |
| D-50 | Kim, Kang & Song | "Disproportionate Low-Traction Solo Launches"; "Top-Tier **User Engagement** Ranking" | **Roughly right, framing** (Flag 5). The rankings are Product Hunt's launch-day points (upvotes and engagement), not product users. Solo ventures still hold 45.3% of Top 10 slots after ChatGPT (49.1% before) | "daily rankings ... incorporates the number and velocity of user upvotes as well as user engagement"; "1 0.491 0.453 -0.038 ... 0.002" | same |
| D-51 | RevenueCat | First public March 14, 2026 | **Unverifiable**. The report page is undated; the companion blog post says "Published March 19, 2026" | "Published March 19, 2026" | https://www.revenuecat.com/blog/growth/subscription-app-trends-benchmarks-2026 |
| D-52 | RevenueCat | N > 115,000 apps (as the basis for the launch and cohort-revenue figures) | **Roughly right, misattributed** (Flag 3). 115,000 is RevenueCat's own dataset, but **both charts r5 cites are "sourced from: AppFigures"** (logo under each). So no N or method is given for these figures, and RevenueCat is not independent of Appfigures | "two charts within the State of the market chapter feature data not from RevenueCat. This data has been provided by Appfigures" | https://www.revenuecat.com/state-of-subscription-apps |
| D-53 | RevenueCat | Does not break out ≤10 headcount | Exact | "from indie teams to mid-size organizations and large publishers" | same |
| D-54 | RevenueCat | Sells subscription SDKs | Exact. It benefits from more subscription apps; the CEO letter frames AI as removing "a decade old supply constraint on apps" | as quoted | same |
| D-55 | RevenueCat | ~2,000 → 14,700+/month; "almost 15,000"; iOS ~67% → ~77%; Android ~700 → ~3,300 (quote) | Exact | "~2,000 new subscription apps launched per month in Jan 2022; 14,700+ by Jan 2026." | same |
| D-56 | RevenueCat | 7× surge; pre-2020 apps "nearly 70 cents"; 2025+ apps "just 3%" (quote) | Exact. But the comparison is confounded by cohort age (apps launched ≤13 months before vs over 6 years before), which the source itself notes. "Vibe coding era" is a date label, not measured AI use | "these are the apps that had years to build audiences"; "Apps launched in 2024 and 2025 are generating real revenue, but at a fraction" | same |
| D-57 | RevenueCat | Period 2020–January 2026 | Roughly right: launch chart Feb 2022–Feb 2026; cohort revenue Jan 2026; metrics "target time frame ... is 2025" | "New subscription apps launched per month (Feb 2022–Feb 2026)" | same |
| D-58 | Chen & Stratton | Median LOC 3,115 → 4,424 (+42%; +1,309 calc.); commits 26.47 → 30.15 (14%); PRs 4.84 → 5.59 (15%) | Exact; arithmetic right. These are the **median firm's** per-worker monthly values, not "worker-month medians" | "the median firm writes 3,115 lines per worker per month before adopting AI assistants and 4,424 after, a 42% increase" | https://fion.ac/jellyfish.pdf |
| D-59 | Chen & Stratton | Agents: 3,679 → 6,482 (+76%; +2,803 calc.); commits 27.94 → 34.45 (23%); PRs 4.97 → 6.55 (32%) | Exact | "the median rises from 3,679 to 6,482 lines, or 76%" | same |
| D-60 | Chen & Stratton | Issues 2.53 → 2.76 (+9%), 2.76 → 3.08 (+11%); epics 0.125 → 0.137, 0.137 → 0.157 | Exact | "Jira epics barely move: the median goes from 0.125 to 0.137 per worker per month" | same |
| D-61 | Chen & Stratton | Table 6 elasticities 1.50–3.73, mean 2.27 (Google Play 3.73, Apple 1.97, retail software 1.90, console games 1.50) | Exact | "Range 1.50 to 3.73 Reported headline Mean 2.27" | same |
| D-62 | Chen & Stratton | "the frontier AI labs state that AI is already writing 80% of their code" (quote) | Exact. It is the paper repeating a lab claim ("The Anthropic Institute, 2026"), not its own data | as quoted | same |
| D-63 | Chen & Stratton | Quotes: "moderate increases...", "near zero, at −1.5%...", "slightly larger ... borderline significant", "larger additional increases..." | Exact | "The effects from AI assistants are near zero, at −1.5% on issues and 3.4% on epics." | same |
| D-64 | GitClear 2025 | First public January 2026; filed under "2026 Studies" | **Not in source, and likely wrong** (rule e). The page title is "2025 Look Back at 12 Months of Data", data ends Dec 2024, and it "Includes 2025 projections". The page's "January 2026 research" label belongs to a different GitClear report | "AI Copilot Code Quality: 2025 Look Back at 12 Months of Data ... Includes 2025 projections"; "January 2026 research : AI Coding Tools Attract Top Performers" | https://www.gitclear.com/ai_assistant_code_quality_2025_research |
| D-65 | GitClear 2025 | Stack Overflow 2024 "survey of 36,894 responses where 63% used AI and 14% planned to soon" | **Roughly right**. 36,894 is the number who answered one question (hoped-for benefit); 63% and 14% refer to professional developers | "The 36,894 developers who answered 'most important benefit you're hoping to achieve with AI'" | same |
| D-66 | GitClear 2025 | "Emerging trends: 4x more code cloning, 'copy/paste' exceeds 'moved' code for first time in history." | Exact | as quoted | same |

## Ratings

| Study | r5 rating | My view |
| --- | --- | --- |
| Kim, Kang & Song | Strong | **Moderate at most.** The "treatment" is a calendar date (the ChatGPT release), and no venture's AI use is observed. The solo-vs-team DiD has 128 observations (2 groups × 64 months; C-152, Table A2). The pooled DiD is 0.264, not the 0.621 (2025 event-year) r5 headlines. The ranking outcome is upvote-based. That leaves a credible quasi-experiment on AI building questionable and AI use unmeasured, and earlier runs flagged the same thing (evidence.md Flag 2, r2). |
| RevenueCat | "Moderate / Weak" | **Weak.** The figures are descriptive, with no design, and come from third-party (Appfigures) data with no method or N. Giving two ratings breaks the rubric. |
| Cao & Bhatia | Strong | It passes the rubric (exposure DiD, N = 33,155, not vendor-funded, p = 0.003 for full exposure; p = 0.050 for partial is borderline). But r5 gives the wrong N (14,042), and the design cannot tie the outcome to AI use by a venture. |
| He et al. (Cursor) | Strong | It passes the rubric. One of three estimators finds negative, non-significant effects on the same quality outcomes, so the result depends on the estimator. The outcome is not users or launches. |
| Appfigures | Weak | Agree. This is not a study: a short opinion insight with estimated counts and no method. |
| Cui et al. | Moderate | Agree (RCT, large N, significant result, Microsoft co-run). |
| Chen & Stratton | Strong | It passes the rubric. Firms are large (mean 1,676.6 workers), Jellyfish supplied the data, and Stripe co-funded it (Stripe does not sell coding tools). |
| GitClear | Weak | Agree (vendor, calendar trend). |

## Flags

### 1. Supports "AI-heavy founders ship more without better business results; cheaper building crowds out validation" too neatly
- **Cao & Bhatia 57.6% "zero-traffic rate"** (D-09). The survival threshold is ≥50 visits/month, so the figure overstates "no users". It is also the full-sample mean, not a pre-AI baseline.
- **Appfigures "vibe coding uncompetitive apps"** (D-24). The author gives three causes, writes positively ("renaissance", "sustainable businesses"), and says the apps may not be competitive, not that they aren't.
- **RevenueCat "3% for the vibe coding era"** (D-56). This is a cohort-age artefact the source itself explains; it does not measure AI-built apps.
- **Kim, Kang & Song "Disproportionate Low-Traction Solo Launches"** (D-48, D-50). The duo and size-3 changes are not significant, and solo ventures still hold 45% of Top 10 slots.
- **Same-outcome results r5 left out of this section (rule g):**
  - Cao & Bhatia: no survival drop for software-experienced founders in partially exposed categories.
  - He et al.: the TWFE and Callaway–Sant'Anna estimates.
  - Kim, Kang & Song: Top 50 p = 0.389, Table A6's −15.1 pp, and the one-shot result. The solo one-shot rate rose from 95.1% to 97% (≈215 extra one-shot entries/year). This is the paper's measure closest to "launches abandoned", and r5 uses it only later (l. 1178).
  - Appfigures: Google Play "tells a very different story".

### 2. "Strong" ratings resting on vendor funding, vendor-run research or small samples
- Kim, Kang & Song is rated Strong, but its effective N is 128 group-months and no AI use is measured (see Ratings).
- He et al. had partial Google research awards. Google sells coding AI, though not Cursor; this is minor.
- No Strong rating rests on vendor-run research.

### 3. Conclusions built by combining separate datasets
- **Line 960:** one causal chain built from eight studies with different units: launches, traffic, upvote ranks, cohort revenue, Jira tickets and code lines. No study links AI use to no-user launches in the same products (see Focus table).
- **RevenueCat and Appfigures are presented as two app-store sources, but RevenueCat's launch and cohort-revenue charts are Appfigures data** (D-52). They are not independent corroboration.
- Q4 puts enterprise code-volume studies (Cui, Chen & Stratton, He, GitClear) in the same section as launch-platform data, as though they measured unused launches.

### 4. Answered "not found"
- Line 960: "Primary accelerator cohort data with a published methodology on zero-user launches is not found."
- In this range, no source measures users (as opposed to traffic thresholds, upvote ranks or cohort revenue) for AI-built launches.

### 5. Framing misstates what was measured
- Cao & Bhatia: category exposure becomes "post-AI coding exposure" of ventures, and "<50 visits" becomes "zero traffic" (D-09, D-11).
- Kim, Kang & Song: Product Hunt launch-day points become "User Engagement" and "market-traction" (D-50). "Makers" are not headcount.
- He et al., Cui et al., Chen & Stratton, GitClear: code and Jira outputs in OSS projects and large firms are presented under "launches that get no users". None measures launches or users. Cui and Chen & Stratton are large enterprises (rule h): r5 labels them as not breaking out small teams, but they still sit in a founders question.
- RevenueCat: "vibe coding era" is a date range, not AI-built apps.
- Appfigures: "submissions", "releases" and "new apps" are used interchangeably, and all are estimates.
- Rule breaches:
  - (e) GitClear dated Jan 2026, actually early 2025 (D-64).
  - (d) Cao & Bhatia "%" vs pp unclear.
  - (g) omitted results (Flag 1).
  - One table is attributed to the wrong figure (Kim, Kang & Song "Figure A6", D-48).
  - One table row is mislabelled (He et al. "Commits", D-14).

## New primary sources
Not in evidence.md Part 4:
- **Appfigures, "The App Store Just Logged Its Biggest Release Year in Nearly a Decade"** (12/5/25), https://appfigures.com/resources/insights/20251205?f=2. A company insight post with estimated counts and no method.
- **RevenueCat, State of Subscription Apps 2026**, https://www.revenuecat.com/state-of-subscription-apps. The two charts cited here are Appfigures data, so their underlying primary source is Appfigures Explorer, not RevenueCat.

All other studies in the range are already in Part 4: Cao & Bhatia, He et al. 2511.04427, Cui et al., Kim, Kang & Song, Chen & Stratton and GitClear 2025.

## Not checked
- **Already in evidence.md, so skipped:**
  - Cao & Bhatia 3.5%/5.8% numbers and 0.424 (C-017); 310 clusters and Bright Data funding.
  - He et al.: 806/1,380, ≥10 stars, +28.6% lines and funding (C-248, C-300, C-682, C-812, C-831).
  - Cui et al.: 1,746, MIT GenAI and build-success values (C-178 to C-185, C-257).
  - Kim, Kang & Song: 160,143, +40% (29,326 → 41,169) and β = 0.621 (C-150 to C-153).
  - Chen & Stratton: 655 firms, 720,542 workers, 445M events, headline LOC/commits/PRs, issues/epics, employment (C-134 to C-140).
  - GitClear 2025: 211M lines and the 25%→<10%, 8.3%→12.3% figures (C-186, C-834).
- **Outside this range:** Cheng & Gao (Product Hunt idea similarity, l. 842), Stripe Atlas (l. 883, 1139), Demirer et al. NBER (only a co-author here) and GitHub repository abandonment. The focus list named these, but they are not in lines 958–1075.
- **Cui et al. "first public version 2024":** not verified, because the cited document is the Feb 2025 draft.
- **Cui et al. Table 3 Microsoft IV cells:** the PDF layout shifts these cells. I assigned them by position, and r5's assignment matches that reading.
- **Kim, Kang & Song SNU affiliation:** not re-read (C-154 covers it).
