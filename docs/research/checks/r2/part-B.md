# r2 check, part B: lines 247–508 (Q2 code output + business outcomes; Q3 build vs validation time)

Checked 2026-11-16 against local copies in `sources/`, plus four web reads: the INSEAD working-paper PDF of Kim, Kim & Koning (sites.insead.edu doc.cfm?did=75343, saved to scratchpad), the INSEAD listing page, arXiv 2511.06545**v1**, and the NBER w35275 landing page (for disclosures). SSRN returned 403.

Claims already in evidence.md are skipped unless r2 states them differently: C-016/C-017/C-018 (Cao & Bhatia), C-028 (Hoffmann 12.4 / −24.9), C-034 (Otis), C-035 (Kim & Koning).

## 1. Claims

| # | Study | Claim as reported (short) | Verdict | Source quote (verbatim, short) | Source URL |
| --- | --- | --- | --- | --- | --- |
| B-01 | Cao & Bhatia | N = 59,642 launches, 2020Q1–2025Q2 (table cites arXiv **v3**) | **Roughly right**: the figures are from v1 (Nov 2025). v3, the version r2 links, has 41,487 ventures from 2021Q1 to 2024Q4 | v3: "41,487 digital ventures first launched between 2021Q1 and 2024Q4"; v1: "The final dataset contains 59,642 distinct launches" | https://arxiv.org/html/2511.06545v3 ; https://arxiv.org/html/2511.06545v1 |
| B-02 | Cao & Bhatia | "1,870 category-quarter obs. (Table 3)" | **Not in source** (not in v3; v1 web read did not find it) | – | https://arxiv.org/html/2511.06545v3 |
| B-03 | Cao & Bhatia | "+42% launches" (cited to ResearchGate) | **Contradicted** by the linked v3 (21%). The 42% is in superseded v1. Adds a version note to C-016 | v3: "increases the number of new ventures launched after treatment by 21% (p = 0.002)"; v1: "42% more initial venture launches" | https://arxiv.org/html/2511.06545v3 |
| B-04 | Cao & Bhatia | Median time to launch is 5 months | **Roughly right**: v1 says five months; v3 says three | v3: "the median interval between website creation and the first public launch is three months" | https://arxiv.org/html/2511.06545v3 |
| B-05 | Cao & Bhatia | "Twice as high" without managerial expertise; p=0.054 (degree); p=0.085 (age); β=−0.029 (managerial × VC) | **Exact** in v1 (web read only; ResearchGate copy 403). Not checked in v3 | v1 (per fetch): "twice as high"; "p=0.054"; "p=0.085"; "β=-0.029, p<0.001" | https://arxiv.org/html/2511.06545v1 |
| B-06 | Cao & Bhatia | 1-yr survival mean 0.424 falls (p<0.01, 2023 and 2024); VC rises among survivors (p<0.05) | **Exact** (v3). The survival analysis is **not in v1**, so r2 mixes two versions with different samples | "coefficient estimates for 2023 and 2024 are negative and statistically significant at the 1% level" | https://arxiv.org/html/2511.06545v3 |
| B-07 | Cai et al. | 12,820,211 new firms; 166,156 H3 grids; 340,771 AI patents; Jan 2021–Dec 2024 | **Exact** | "The resulting dataset contains 12,820,211 newly established firms"; "166,156 spatial cells" | https://arxiv.org/pdf/2512.06506 |
| B-08 | Cai et al. | 6 Dec 2025; Tsinghua grants 2022Z04W02016 and 2022051002 | **Exact** | "Tsinghua University Initiative Scientific Research Program (No. 2022Z04W02016)" | https://arxiv.org/pdf/2512.06506 |
| B-09 | Cai et al. | Table: "~5 extra **small** firms/grid-quarter" | **Roughly right**: 5 is the effect on **all** new firms. Small firms are +7.7 and large firms −3.1 | "roughly five additional new firms per grid–quarter"; coefficients "5.038*** 7.704*** -3.120***" | https://arxiv.org/pdf/2512.06506 |
| B-10 | Cai et al. | ~51,000 firms per quarter, 6.0% of national entry | **Exact** | "approximately 51,000 additional new firms per quarter, accounting for about 6.0%" | https://arxiv.org/pdf/2512.06506 |
| B-11 | Cai et al. | "~85% reduction" quote listed among the findings | **Roughly right** as a quote, but **misframed**. It comes from a placebo test (replacing AI patents with residual entrepreneurship), which **stays significant**. That is a caveat on identification, not a finding | "the interaction term Post × HighResid remains statistically significant ... substantially attenuated" | https://arxiv.org/pdf/2512.06506 |
| B-12 | Cai et al. | New firms are smaller in capital, shareholders and team size | **Exact** | "New firms are smaller in capital, shareholder number, and founding team size" | https://arxiv.org/pdf/2512.06506 |
| B-13 | Demirer, Musolff & Yang | N > 500,000 GitHub developers | **Exact** (521,329 adopters after filters) | "more than 500,000 GitHub developers combined with their AI usage telemetry"; "this leaves 521,329 adopters" | https://www.nber.org/system/files/working_papers/w35275/w35275.pdf |
| B-14 | Demirer, Musolff & Yang | Commits +30% / +180% / +240% across tool generations | **Exact** | "respective cumulative effects of 30%, 180%, and 240%" | same |
| B-15 | Demirer, Musolff & Yang | "240% ... falls to 80% for the number of projects, and to 30% for actual releases" | **Exact** (abstract) | "the 240% cumulative effect falls to 80% for the number of projects, and to 30% for actual releases" | same |
| B-16 | Demirer, Musolff & Yang | LOC +958%, PRs +86%, releases +20% (sync); 234% / 30% / 9% (autocomplete) | **Exact** | "Sync agents raise lines of code by 958% and pull requests by 86%, but releases by only 20%" | same |
| B-17 | Demirer, Musolff & Yang | New apps roughly doubled; "Usage, however, has not followed" | **Exact** quote. It is a descriptive aggregate time series, not an event-study estimate. Authors give two readings (low-quality apps or a discovery bottleneck) and say they "cannot distinguish" | "Usage, however, has not followed: total engagement with new apps after launch has not increased in any marketplace" | same |
| B-18 | Demirer, Musolff & Yang | Code and release measures are within the same developers; marketplace usage is **not** linked to them | **Exact**. r2 says "unlinked" itself. Releases are the only output measure inside the developer panel; users and revenue are aggregate only | "we assemble monthly panels for four of the largest software marketplaces" (separate panels, no developer link) | same |
| B-19 | Demirer, Musolff & Yang | Funded by Mack Institute and Chicago AI Incubator; May 2026, revised Sep 2026; control matched in the same calendar week one year earlier | **Exact** | "funded in part by the Mack Institute For Innovation Management at Wharton and the Chicago AI Incubator" | same |
| B-20 | Demirer, Musolff & Yang | "Funder makes tool? No" / "independent" | **Roughly right**: no vendor funding, but adoption is dated from confidential Microsoft (GitHub Copilot) telemetry. Per NBER, Demirer and Musolff are former Microsoft postdocs and "now work[] as a paid research consultant for the company" | "we combine public GitHub data with internal Microsoft telemetry"; PDF: "At least one co-author has disclosed additional relationships" | https://www.nber.org/papers/w35275 |
| B-21 | Demirer, Musolff & Yang | Sync agents → 79% more branches; abandoned new repos 60% → 69% | **Exact** numbers. The 60→69% is an aggregate trend across all of GitHub since 2021, not an adoption effect. r2's "adopting ... causes" sentence makes it read as causal | "the share of new repositories receiving no further activity after their first month has risen 9 percentage points since 2021, from 60% to 69%" | same |
| B-22 | Chen & Stratton | 655 firms, 720,542 workers, 445M events, Jan 2021–Aug 2026; 73,139,708 issues; 20,315,197 VCS events | **Exact** | "445 million work events of 720,542 workers across 655 firms, from January 2021 to August 2026" | https://fion.ac/jellyfish.pdf |
| B-23 | Chen & Stratton | Funders: Stripe Fellowship, HKS Stone Program, Schmidt Sciences; first 7 Jan 2026, current 14 Nov 2026 | **Exact** | "supported by funding from the Stripe Economics of AI Fellowship; ... Stone Program ...; and the Schmidt Sciences AI at Work Program" | same |
| B-24 | Chen & Stratton | Jellyfish role / "Funder makes tool? No" | **Roughly right**: Jellyfish did not fund the study and does not make coding tools. It is a commercial engineering-analytics vendor that supplied the proprietary data, is thanked "for their partnership", and reviewed the manuscript for proprietary content | "reviewed by the data partner solely to verify that it does not disclose proprietary information ... not reviewed for its scientific content" | same |
| B-25 | Chen & Stratton | LOC +30.4/+44.0%, commits +16.8/+36.0%, PRs +20.9/+35.7% | **Exact** | "an increase of 30.4% in lines of code, 16.8% in commits, and 20.9% in pull requests" | same |
| B-26 | Chen & Stratton | Issues −1.5/+13.7%, epics +3.4/+18.0% | **Exact**. Both agent estimates are "marginally insignificant", and CIs allow up to +30.7% / +41.5%. That is imprecise, not a proven null | "13.7% on Jira issues and 18.0% on Jira epics, both of which are marginally insignificant" | same |
| B-27 | Chen & Stratton | Employment +3.0% (rules out < −4.7%), −2.6% (rules out < −15.6%) | **Exact** | "With AI assistants, we estimate an effect of 3.0%, ruling out changes below −4.7%" | same |
| B-28 | Chen & Stratton | Code and delivery are linked "in the same firms & workers" | **Exact** for firms: a firm-level staggered DiD uses code, Jira and employment outcomes for the same firms. The "business outcome" is Jira tickets and epics, **not users or revenue**. Firms are large (mean 1,676.6 employees, 248.9 active engineers) | "employed 1,676.6 total workers ... and 248.9 active engineers" | same |
| B-29 | Chen & Stratton (Q3) | 40.8% of time coding (imputed); 30.8% (Prolific N=100); calculated 59.2–69.2% non-coding | **Exact**. Arithmetic right, but the range joins two different measures (telemetry imputation vs a survey of other engineers) | "engineers spend only 40.8% of their time writing code"; "engineers spend only 30.8%" | same |
| B-30 | Chen & Stratton (Q3) | Review approval time +56.1% (backlog +59.9%, active review +58.5%) after agents | **Exact** | "the average time from the code's review submission to its approval increases by 56.1%" | same |
| B-31 | Kim, Kim & Koning | Field RCT, N = 515 high-growth startups | **Exact** | "Across 515 high-growth startups, we run a field experiment" | INSEAD WP 2026/20/STR (sites.insead.edu doc.cfm?did=75343) |
| B-32 | Kim, Kim & Koning | +44% use cases (product development, strategy), +12% tasks, +18% paying customers, 1.9× revenue, 90th-pct concentration, −39.5% capital demand, labor unchanged | **Exact** (abstract) | "complete 12% more tasks, are 18% more likely to acquire paying customers, and generate 1.9x higher revenue" | same; https://www.kimhyunjin.com/research |
| B-33 | Kim, Kim & Koning | All marked "sig." | **Roughly right**: customers +11 pp (p<0.01), tasks (p<0.05) and capital ask (p<0.05) are significant, but the **1.9× revenue is only p<0.1**. All outcomes are self-reported in weekly founder surveys over about 10 weeks | "1.9× higher total revenue on average (log(x + 1) coefficient 0.65, p < 0.1)" | same |
| B-34 | Kim, Kim & Koning | Population: early-stage startups in an AI accelerator | **Exact** | "AI Founder Sprint, a three-month global, virtual startup accelerator at INSEAD" | same |
| B-35 | Kim, Kim & Koning | Funder "INSEAD & Harvard Business School; No" | **Roughly right**: only INSEAD is acknowledged. All firms in both arms got about $25k in credits from accelerator partners Google Cloud, OpenAI, NVIDIA and Manus AI | "gratefully acknowledge financial support from INSEAD"; "Partner Resources: $25,000 per venture in API credits ... Google Cloud, OpenAI, NVIDIA, and Manus AI" | same |
| B-36 | Kim, Kim & Koning | "Pub. Jan / Mar / Apr 2026"; INSEAD WP 2026/20/STR | **Roughly right**: WP number exact; dates off: PDF dated 30 Mar 2026, website says April 2026, no January date found (earlier title: "Reimagining the Firm with AI") | "March 30, 2026" | same |
| B-37 | Kim, Kim & Koning | Treatment = information on how other firms reorganised around AI (r2 says this correctly in prose) | **Exact**, but see Flag 5: it is **not an AI coding tool**. Control firms had "the same tools, the same credits, and the same technical training". The "code/technical metric" column is self-reported AI use cases, and no code output is measured | "treated firms received case studies showing how other firms have reorganized production around AI" | same |
| B-38 | Kim, Kang & Song | 160,143 launches; monthly Apr 2020–Jul 2025; yearly 2019–2025; arXiv 11 May 2026 | **Exact** | "The sample includes 160,143 product launches" | https://arxiv.org/pdf/2605.10291 |
| B-39 | Kim, Kang & Song | +40% (29,326 → 41,169); calculated +11,843 | **Exact**; arithmetic correct (41,169 − 29,326 = 11,843, = 40.4%) | "rising by 40% from 29,326 in 2022 to 41,169 in 2023" | same |
| B-40 | Kim, Kang & Song | Solo entry +90% vs teams by 2025 (β = 0.621, p<0.001); distinctiveness 0.036 (0.004) | **Exact**. Note: the DiD has **128 observations** (solo/team × 64 months), not 160,143 units | "By 2025, solo entry grew nearly 90% more than team entry (β = 0.621, p < 0.001)"; "Observations ... 128" | same |
| B-41 | Kim, Kang & Song | Low-commitment entry; teams hold the top-ranked outcomes | **Exact** | "much of this growth reflects low-commitment, experimental entry" | same |
| B-42 | Kim, Kang & Song | Funder "Seoul National University; No" vendor funding | **Not in source**: the paper lists SNU affiliations but has no funding statement | – | same |
| B-43 | Otis et al. | N = 640; quote "A randomized controlled trial (RCT) / field experiment in which 640 small business entrepreneurs" | **Roughly right**: N is exact, but the quote is not verbatim (r2's paraphrase) | "controlled trial (RCT) with 640 Kenyan small business entrepreneurs" | https://www.hbs.edu/ris/download.aspx?name=24-042.pdf |
| B-44 | Otis et al. | Null ATE δ = 0.05 SD, p = 0.36 (ictworks version); δ = −0.48 on challenge-focused questions | **Exact** in the ictworks version (the HBS version gives 0.04 / 0.34, see C-034) | "(δ = 0.05 standard deviations (s.d.), p = 0.36; 95% confidence interval (CI) = [-0.06,0.16])" | https://www.ictworks.org/wp-content/uploads/2024/05/chatgpt-kenyan-entrepreneurs.pdf |
| B-45 | Otis et al. | Low performers β = −0.08 SD, p = 0.01, CI [−0.13, −0.03]; 0.25 SD gap | **Exact** | "CI = [-0.13, -0.03]"; "nearly 0.25 standard deviations" | https://www.hbs.edu/ris/download.aspx?name=24-042.pdf |
| B-46 | Otis et al. | "7 funders including Microsoft" | **Roughly right**: 8 are listed (r2 drops the Cora Jane Flood Endowment) | "the Agency Fund, the South Park Common Social Impact Fellowship, the Weiss Fund, Microsoft, the Cora Jane Flood Endowment at Berkeley Haas, Berkeley Haas, the Digital Data Design (D3) Institute at Harvard, and Harvard Business School" | same |
| B-47 | Otis et al. | Counted among the "five from 2026"; Management Science pre-publication 10 Jul 2026; revised Oct 2025 | **Unverifiable** (not in local copies). Note that the study is a Dec 2023 working paper | – | – |
| B-48 | Hoffmann et al. | HBS and GitHub funding, Microsoft co-authors; version 18 Apr 2025; RDD at the ranking cutoff | **Exact** | "Funding for this research was provided in part by Harvard Business School"; "financial and administrative support from GitHub"; "This version: April 18, 2025" | https://www.hbs.edu/ris/download.aspx?name=25-021.pdf |
| B-49 | Hoffmann et al. | 50,032 top maintainers; Table 2 N = 269,546 / 248,032; Table 1 N = 4,268 | **Exact** | "a sample of 50,032 unique 'top developers'"; "N 269,546 248,032"; "N 4,268" | same |
| B-50 | Hoffmann et al. | Baseline 44% coding, 37% project management | **Exact** (Wharton conference version) | "The average developer allocates 44% of their engagement towards coding and, 37% towards project management" | https://mackinstitute.wharton.upenn.edu/wp-content/uploads/2025/04/WTIC.2025_Nagle-Frank_Generative-AI.pdf |
| B-51 | Hoffmann et al. | With controls: coding +0.041 on 0.457 (9.0%); PM −0.089 on 0.443 (−20.1%) | **Exact**. r2's "quotes" are reconstructed table rows, not prose, and drop some significance stars | "0.054∗∗∗ 0.041∗∗∗ −0.100∗∗∗ −0.089∗∗∗"; "Rel. TE (%) 12.4 9.0 −24.9 −20.1" | https://www.hbs.edu/ris/download.aspx?name=25-021.pdf |
| B-52 | Hoffmann et al. | Tenure: coding +26.6% vs +5.7%; PM −36.9% vs −19.0% | **Exact** | "26.6 5.7"; "−36.9 −19.0" | same |
| B-53 | Synthetic Founders | 15 human founders; 35 LLM personas | **Exact** (30 synthetic founders + 5 investors) | "15 human founders, 30 synthetic founders, and 5 synthetic investors" | https://arxiv.org/html/2509.02605v1 |
| B-54 | Synthetic Founders | "Published September 2025 by independent academic researchers" | **Roughly right**: arXiv v1 is 29 Aug 2025, by a **single author** (J. K. Teutloff, Marymount University). The personas were made on the commercial platform SyntheticUsers.com. No funding statement | "arXiv:2509.02605v1 [cs.MA] 29 Aug 2025"; "generated in July 2025 through SyntheticUsers.com, a commercial platform" | same |
| B-55 | Synthetic Founders | "Things that took six months now take six hours." → "Founders reported dramatic perceived validation speedups" | Quote **Exact**; the generalisation is **Roughly right**: it is **one founder's** line about AI-powered validation tools, not a measured speedup | "Human founder: 'Things that took six months now take six hours.'" | same |
| B-56 | Synthetic Founders | Convergent themes: commitment-based demand signals, black-box trust, efficiency | **Exact** (also in arXiv abstract; r2 cites ResearchGate) | "Convergent themes - commitment-based demand signals, black-box trust barriers, and efficiency gains" | same |
| B-57 | Vella & Blincoe | N = 158 / 101 / 95; two waves six months apart; ACM TOSEM 2026; Auckland | **Exact** | "158 eligible participants at the first time point, 101 at the second, and a matched longitudinal cohort of 95" | https://arxiv.org/pdf/2605.23135 |
| B-58 | Vella & Blincoe | "82% ... less on writing code"; creation-to-verification shift "tilted modestly" | **Exact**. The 82% is the matched cohort by wave 2, self-perceived | "Participants reported spending less time on most development tasks, with 82% reporting less on writing code" | same |
| B-59 | Vella & Blincoe | "Not vendor-funded" | **Exact**, but r2 omits that it was partly supported by Westpac New Zealand (first author's employer, a bank) and a Rutherford Discovery Fellowship | "partially supported by Westpac New Zealand, Annie Vella's employer ... and a Rutherford Discovery Fellowship" | same |
| B-60 | Kim & Koning (26-090) | 9 Jun 2026; funded by HBS and INSEAD; YC W20–F24 N = 2,786; funding data for 2,218 YC and 29,336 PitchBook firms | **Exact** | "financial support from the AI Institute at Harvard Business School and INSEAD"; "2,218 YC firms and 29,336 PitchBook firms with funding data" | https://www.hbs.edu/ris/Publication%20Files/26-090_96f92aa0-37d9-4789-beaa-5c0cb87a4032.pdf |
| B-61 | Kim & Koning (26-090) | 25% smaller; ~70% smaller in services; engineer share 13% greater / +5 pp; 15% fewer managers and entry-level workers | **Exact** | "AI-native firms are 25% smaller. Their share of engineers is 13% greater"; "the share of engineers is 5 percentage points higher" | same |
| B-62 | Kim & Koning (26-090) | Used as a proxy for build vs validation time split | **Roughly right** (numbers fine; misframed, Flag 5): it measures workforce composition. "AI-native" means AI built into the product, and naming coding tools in job postings does not predict smaller firms (extends C-035) | "naming ... ChatGPT, GitHub Copilot, or Cursor does not, on its own, predict smaller firms" (paraphrased across lines 115–169) | same |

**Verdict counts (62 rows):** Exact 44 · Roughly right 14 · Not in source 2 · Contradicted 1 · Unverifiable 1. Rows B-37 and B-62 also carry a framing flag.

## Ratings

r2's rubric: Strong = RCT or credible quasi-experiment AND N ≥ 200 AND not funded or run by the tool's vendor AND significant primary result.

- **Otis et al.: Moderate → Weak.** r2 itself gives two missing criteria (null overall ATE; Microsoft co-funding). Under the rubric, two missing means Weak. It is also not a coding tool (a GPT-4 business mentor on WhatsApp).
- **Demirer, Musolff & Yang: Strong → arguably Moderate.** Two of the three authors are paid research consultants to Microsoft, and the Copilot adoption data are confidential Microsoft telemetry. The paper is not "funded or run by" the vendor in the strict sense, but "independent" overstates it. The marketplace "usage has not followed" result is a descriptive time series, not a quasi-experiment, so the Strong rating covers only the developer panel.
- **Kim, Kang & Song: Strong → Moderate.** The "DiD" compares solo vs team launch counts over time: 128 observations, two groups. Neither group is defined by AI use, so this is a weak quasi-experiment. The N ≥ 200 test is passed only by counting launches, not the units of comparison.
- **Cao & Bhatia: Strong, questionable** (already flagged in r1). Exposure is category-level and observational, and r2 mixes v1 and v3 samples (N 59,642 vs 41,487).
- **Kim, Kim & Koning: Strong is defensible under the rubric** (RCT, N = 515, INSEAD-funded, primary outcomes p<0.01). Caveats: all outcomes are self-reported over about 10 weeks, the headline 1.9× revenue is only p<0.1, and the treatment is information, not an AI coding tool.
- **Chen & Stratton: Strong is defensible on code output.** But the output measures closest to business outcomes (issues, epics) are not significant for either tool generation. The data come from a commercial analytics vendor that reviewed the manuscript (for proprietary content only).
- **Cai et al.: Strong under the rubric**, but its own placebo test stays significant (B-11), which weakens the identification, and it measures neither code nor business outcomes.
- Hoffmann (Moderate), Kim & Koning 26-090 (Moderate), Vella & Blincoe (Weak) and Synthetic Founders (Weak): agree.

## Flags

### 1. Supports "about half fall into an unnoticed trap" too neatly
- Demirer's "Usage, however, has not followed" is aggregate app-store data that cannot be attributed to AI-using developers. The authors say they cannot tell low quality apart from a discovery bottleneck. It does not show that builders who ship more get no users.
- Chen & Stratton's delivery effects for agents (+13.7% issues, +18.0% epics) are imprecise, with CIs up to +30.7% / +41.5%. "Only partially passed through" is fair; "no business effect" would not be.
- Demirer's abandoned-repo rise (60→69%) is a platform-wide trend since 2021, but r2's sentence reads as an effect of agent adoption.
- Cao & Bhatia's "+42%" and "5 months" come from a superseded version; the current version says 21% and 3 months.
- **Counter-evidence inside the range that r2 files only as a "proxy":** Kim, Kim & Koning find that AI use (via better mapping) **raises** paying-customer acquisition and revenue. Vella & Blincoe's engineers report spending **less** time writing code, not more. Neither fits a "trap" story.
- Synthetic Founders: one founder's quote becomes "founders reported dramatic perceived validation speedups".

### 2. "Strong" ratings resting on vendor ties or small samples
- Demirer et al.: co-authors are paid Microsoft consultants, and the adoption data come from Microsoft (B-20).
- Chen & Stratton: proprietary data and partnership from Jellyfish, which reviewed the manuscript (B-24). Not a coding-tool vendor, but a vendor that sells AI-impact analytics.
- Kim, Kim & Koning: OpenAI, Google Cloud, NVIDIA and Manus AI were accelerator partners giving credits to both arms. This does not bias the treatment contrast; noted for completeness.
- Kim, Kang & Song: effective comparison is 2 groups × 64 months (B-40).

### 3. Conclusions built by combining separate studies or datasets
- **Cao & Bhatia: two paper versions combined into one study.** N, years, +42% and 5 months come from v1 (59,642 launches, 2020Q1–2025Q2). Survival and VC results come from v3 (41,487 ventures, 2021Q1–2024Q4). The table links v3 for everything.
- **Q3 §6 pairs Demirer et al. and Kim, Kim & Koning** as "behavioral proxies for the build-versus-validation trade-off". Neither measures validation time: one counts git branches, the other counts self-reported AI use cases in a different population (open-source developers vs accelerator startups).
- The Q2 table column "Code / Technical Metric & Business Outcome" puts unlike things side by side. Only Demirer and Chen & Stratton measure code. The others' "technical metric" is AI patent intensity (Cai), category exposure (Cao), self-reported AI use cases (Kim, Kim & Koning), product-text distinctiveness (Kim, Kang & Song) or GPT-4 query logs (Otis). r2 does not draw a combined Q2 conclusion in this range: it keeps "Not found", which is correct.
- Chen & Stratton's "59.2–69.2% non-coding" joins a telemetry imputation with a separate N=100 Prolific survey (B-29).

### 4. Questions answered "not found"
- **Q2 direct evidence: "Not found". Agree.** No study in the range links repo-level code output with users, revenue or customer conversations in the same builders or firms. Closest: Chen & Stratton (code + Jira delivery + employment, same firms; no users or revenue); Demirer et al. (code → releases in the same developers; usage only in unlinked aggregate app-store panels); Kim, Kim & Koning (customers and revenue in the same startups; no code measured).
- **Q3 direct evidence: "Not found". Agree.** No study measures founders' time on building vs customer validation. Proxies cover OSS maintainers (Hoffmann), engineers at large firms (Chen & Stratton), surveyed professional engineers (Vella & Blincoe), workforce shares (Kim & Koning), and interview themes (Synthetic Founders).

### 5. Framing that misstates what was measured
- **Kim, Kim & Koning:** the intervention is information about AI reorganisation, not an AI coding tool, and control firms had the same tools and credits. r2's prose says this correctly, but the Q2 table lists its "Code / Technical metric" as deployed AI use cases (self-reported), and Q3 recasts it as a build-vs-validation proxy. No code output and no time use are measured.
- **Cai et al.:** Chinese firm registrations × local AI-patent intensity after ChatGPT. No coding tool, no code output, and no business performance (registered capital is an input). It is a weak fit for Q2.
- **Otis et al.:** a GPT-4 business-advice chatbot for Kenyan small and medium businesses, not software builders; "query logs" are not code output.
- **Synthetic Founders:** about founders' views of AI market-validation tools, not coding tools or time split. Half the sample is LLM personas.
- **Kim & Koning 26-090:** AI-native = AI in the product. Engineer workforce share is not founders' time split (B-62).
- **Chen & Stratton:** population is large firms (mean about 1,677 employees), not founders or small teams.
- **Hoffmann et al.:** OSS maintainers' coding vs project-management share. Project management here means community interaction, not customer validation.
- **Kim, Kang & Song:** the treatment group is solo founders (vs teams), not AI users.
- **Demirer et al.:** the 60→69% abandoned-repo figure is descriptive, not causal (B-21).

## New primary sources

Not in evidence.md Part 4:
1. Demirer, Musolff & Yang 2026, "Writing Code vs. Shipping Code", NBER w35275
2. Chen & Stratton 2026, "Artificial Intelligence in the Firm: Bottlenecks in Software Production" (Jellyfish data), fion.ac/jellyfish.pdf
3. Kim, Kim & Koning 2026, "Mapping AI into Production: A Field Experiment on Firm Performance", INSEAD WP 2026/20/STR, SSRN 6513481
4. Cai, Gu, Sheng, Xia, Zhao & Zhu 2025, "AI as 'Co-founder': GenAI for Entrepreneurship", arXiv 2512.06506
5. Kim, Kang & Song 2026, "Generative AI Fuels Solo Entrepreneurship, but Teams Still Lead at the Top", arXiv 2605.10291
6. Teutloff 2025, "Synthetic Founders", arXiv 2509.02605
7. Vella & Blincoe 2026, "The Impact of AI Coding Assistants on Software Engineering: A Longitudinal Study", arXiv 2605.23135 / TOSEM

Already listed: Cao & Bhatia, Otis et al., Hoffmann et al., Kim & Koning 26-090.

## Not checked

- Otis et al.: Management Science pre-publication date (10 Jul 2026) and the Oct 2025 revision date. Not in local copies.
- Cao & Bhatia v1: the B-05 figures were confirmed by a WebFetch summary of the first 100k characters, not a full local read. The ResearchGate/SSRN copy r2 actually cites is 403. Whether v1 contains "1,870" beyond 100k characters was not checked.
- Kim, Kim & Koning: no "January 2026" version was searched for beyond the INSEAD PDF and listing.
- Demirer et al.: the "2021–mid-2026" sample window was only spot-checked (the abandoned-repo panel runs from 2021 to a July 2026 snapshot).
- Claims already in evidence.md (C-016–C-018, C-028, C-034, C-035) were not redone.
