# r5 check, part A: opening summary and master study registry (lines 1–760)

Checked 2026-11-16 against local copies in `sources/` (index.tsv), plus arXiv for Li et al. (2509.10652, not saved locally) and one blocked SSRN attempt for Cheng & Gao. Claims already in evidence.md are skipped unless r5 states them differently (see "Not checked").

Verdicts: Exact / Roughly right / Not in source / Contradicted / Unverifiable.

| # | Study | Claim as reported (short) | Verdict | Source quote (verbatim, short) | Source URL |
| --- | --- | --- | --- | --- | --- |
| A-01 | Kim, Kang & Song | Quote "Using data on over 160,000 product launches on Product Hunt" | Exact | "Using data on over 160,000 product launches on Product Hunt" | https://arxiv.org/pdf/2605.10291 |
| A-02 | Kim, Kang & Song | One-shot launches (no update within 12 months) rose from ~95% to ~97%, presented as all launches | Roughly right. Footnote quote is exact, but the 95.1%→97% rise is for **solo** ventures; teams rose less than half as much (b=0.004 vs 0.009) | "The one-shot rate among solo ventures rises from 95.1% to 97%, more than twice the increase observed for team-based ventures" | same |
| A-03 | Kim, Kang & Song | Footnote quote "baseline one-shot rate ... nearly 97% represents a substantial effect" | Exact | "the baseline one-shot rate is already relatively high at around 95%. The fact that ChatGPT-3.5 further increased this figure to nearly 97% represents a substantial effect." | same |
| A-04 | Kim, Kang & Song | Solo founders lost −3.8 pp of Top 10 share | Exact (figure annotation only, Fig. 6b; not in text). Note Fig. 6a gives teams +3.3 pp for the same tier, so the two panels don't mirror exactly | Fig. 6b label "-3.8pp"; text: "solo and duo ventures experience declines" | same |
| A-05 | Kim, Kang & Song | Quote: teams' Top 10 share "from 50% to 53% (p = 0.006)" | Exact | "with their share even increasing from 50% to 53% (p = 0.006) following the release of ChatGPT-3.5." | same |
| A-06 | Kim, Kang & Song (registry) | DiD, event study and placebo permutation | Exact | "we conduct placebo permutation tests in Figure A2" | same |
| A-07 | Kim, Kang & Song (registry) | Breaks out solo vs teams of 2, 3, 4, 5, 5+ makers | Exact. But "makers" are whoever is listed on the Product Hunt page, not headcount: "makers, such as founders, designers" | "size bins (2, 3, 4, 5, and 5+ members)" | same |
| A-08 | Kim, Kang & Song (registry) | Apr 2020 – July 2025 monthly, 2019–2025 annual | Exact (= C-150) | "monthly data from April 2020 to July 2025 and yearly data from 2019 to 2025" | same |
| A-09 | Kim, Kang & Song (registry) | "SNU Business School authors; no vendor funding" | Exact on affiliation; funding: Not in source (no funding statement; C-154) | "SNU Business School, Seoul National University" | same |
| A-10 | Cheng & Gao (summary and registry) | First public version January 2026; 291,314 launches, Jan 2018 – Apr 2026; distinctive share 25%→16%; quote "We study 291,314 product launches ..." | Unverifiable. ResearchGate 403; SSRN 7151418 returned 403. **Internal contradiction:** a paper first posted in January 2026 cannot cover launches through April 2026, so either the date or the figures come from a later version | – | https://www.researchgate.net/publication/410660744 (403); SSRN 10.2139/ssrn.7151418 (403) |
| A-11 | Cheng & Gao (registry) | Exposure-gradient DiD with "outcome-blind LLM ideation index"; compares first-time vs experienced teams; independent, no vendor funding | Unverifiable | – | same |
| A-12 | Cao & Bhatia | "14,042 surviving ventures in Panel B" / Table 1 row quote | Exact (Panel B of Table 1, financing subsample) | "Panel B presents statistics for the subsample of ventures that survived for at least one year after launch" ; N column "14042" | https://arxiv.org/html/2511.06545v3 |
| A-13 | Cao & Bhatia | +11.0% and +14.5% VC funding among survivors with a software-experienced founder (quote) | Exact quote; r5's "VC funding" is the source's "venture financing" (all external funding from PitchBook). r5 omits that the pooled Model 1 effect is null (rule g) | "both partial and full exposure are associated with large post-treatment increases of 11.0% ( p =0.003) and 14.5% ( p <0.001)"; "the baseline effects ... on venture financing amount are null" | same |
| A-14 | Cao & Bhatia (registry) | Linked v3 dated Sept 8, 2026 | Exact | "arXiv:2511.06545v3 [econ.GN] 08 Sep 2026" | same |
| A-15 | Cao & Bhatia (registry) | N = 14,042 1-year surviving ventures; Table 8 "14,041, 4,961, 9,053" | Roughly right. Table 8 numbers exact. But 14,042 is only the financing subsample: the study has 41,487 ventures, 33,155 used in venture-level (survival) analyses. Registry N understates the sample | "41,487 digital ventures first launched between 2021Q1 and 2024Q4, of which 33,155 has standalone websites" | same |
| A-16 | Cao & Bhatia (registry) | Controls for founding team size; solo share tested in Table A4 | Exact | "Model 1 shows no differential change in the share of solo-founded ventures relative to team-founded ventures" | same |
| A-17 | Cao & Bhatia (registry) | 2021Q1 – 2024Q4 | Exact | "first-time venture launches between 2021Q1 and 2024Q4" | same |
| A-18 | Cao & Bhatia (registry) | "Independent academic authors"; no funder named | Roughly right: data collection partly funded by Bright Data (not a coding-tool vendor; = C-017) | "We acknowledge Bright Data's Bright Initiative for partially funding the data collection." | same |
| A-19 | RevenueCat | Over 115,000 apps; quote "we analyzed the data from all 115k+ of them" | Exact (quote is on the Whitman blog post, the second cited URL) | "And we analyzed the data from all 115k+ of them." | https://www.revenuecat.com/blog/growth/subscription-app-trends-benchmarks-2026 |
| A-20 | RevenueCat | Monthly launches 7×, ~2,000 (Jan 2022) → 14,700+ (Jan 2026) | Exact (14,700/2,000 = 7.35) | "~2,000 new subscription apps launched per month in Jan 2022; 14,700+ by Jan 2026." | https://www.revenuecat.com/state-of-subscription-apps |
| A-21 | RevenueCat | Apps launched 2025+ = 3% of revenue (quote) | Exact. Note: a share of all 2025 revenue by launch cohort; new apps have had less time to earn, so it is not a per-app or same-age comparison | "Apps launched in 2025 or later (aka, the vibe coding era) account for just 3%." | same |
| A-22 | RevenueCat | AI apps: 41% higher Y1 realized LTV, $30.16 vs $21.37 | Exact (30.16/21.37 = 1.41) | "AI sustains a 41% Y1 RLTV premium ($30.16 vs. $21.37 median)" | same |
| A-23 | RevenueCat | AI apps "churn 30% to 36% faster" | Roughly right: two different metrics from two pages merged into one range. Main page: "churn 30% faster"; blog: "churn 36% faster" and monthly plans "retain 36% worse over 12 months" | "AI-powered apps generate 41% more revenue per payer, but they churn 30% faster." | both URLs |
| A-24 | RevenueCat | "AI-powered apps" read as evidence about AI-built apps | Roughly right / framing (Flag 5): AI apps are apps with AI in the product ("AI vs. non-AI"), not apps built with AI coding tools | "We sliced it by ... AI vs. non-AI" | https://www.revenuecat.com/state-of-subscription-apps |
| A-25 | RevenueCat (registry) | First public version Mar 14, 2026 | Unverifiable (no date on the saved page). Whitman post Mar 19, 2026: Exact | datePublished "2026-03-19" (blog) | both URLs |
| A-26 | RevenueCat (registry) | ">$16 billion in revenue", "over a billion transactions" | Roughly right: source says "more than $16 billion" and "more than a billion transactions"; quotes are not verbatim (rule a) | "covering more than $16 billion in revenue across more than a billion transactions" | https://www.revenuecat.com/state-of-subscription-apps |
| A-27 | RevenueCat (registry) | Includes "indie teams"; no ≤10 headcount split | Exact | "The apps vary in scale, from indie teams to mid-size organizations and large publishers." | same |
| A-28 | RevenueCat (registry) | Jan 2020 – Jan 2026; "2025" target window | Roughly right: target window 2025 is exact; "Jan 2020" is r5's reading of the "before 2020" cohort label | "the target time frame for metrics in this report is 2025" | same |
| A-29 | RevenueCat (registry) | Publishes method and N? | Partly: methodology section with scope, N (115k apps), thresholds; no raw data, no causal design; full 330-page PDF behind an email sign-up | "Download the full 330+ page PDF report" | same |
| A-30 | Stripe Atlas / Carey | First public version Dec 18, 2025; author Carey | Exact | "December 18, 2025" ; "Jesse Carey" | https://stripe.com/blog/stripe-atlas-startups-in-2025-year-in-review |
| A-31 | Stripe Atlas | Quote "Looking at our data from the 23,000 companies that incorporated in 2025" | Exact | as quoted | same |
| A-32 | Stripe Atlas | 20% charge first customer within 30 days, up from 8% in 2020 (quote) | Exact | "hit an all-time high of 20% in 2025, up from 8% in 2020." | same |
| A-33 | Stripe Atlas (summary framing) | Presented as "Contradicting the notion that faster coding always crowds out customer acquisition" | Not in source (Flag 5): the page never links the 20% to AI coding use; Stripe attributes part of the rise to its own Jan 2025 EIN change | "The infrastructure change explains part of the acceleration" | same |
| A-34 | Stripe Atlas (registry) | "≤10 workers at founding" | Not in source. No headcount data is given. LLCs are broken out only for the AI-company share (5% → 22%) | "In January 2023, 5% of Atlas LLCs identified as AI companies; today, it's 22%." | same |
| A-35 | Stripe Atlas (registry) | Cohort telemetry + founder survey; 2017–2025 | Exact. Survey = "a subset of Atlas teams with cofounders based in different countries" and self-reported AI focus | "we surveyed a subset of Atlas teams" | same |
| A-36 | Stripe Atlas (registry) | Confounded by the Jan 2025 EIN payment change | Exact | "Beginning in January 2025, Atlas enabled founders to accept payments immediately after incorporation" | same |
| A-37 | Stripe Atlas (registry) | Publishes method and N? | No method section; one overall N (23,000); no per-metric N, definitions or data. Fails r5's own "publishes its own data and methodology" test | – | same |
| A-38 | Stripe 2025 update (registry) | Feb 24, 2026 Stripe update | Exact date; repeats the 20%/8% figure. It is a press release about a tender offer, and notes Stripe powers Cursor, Replit, Lovable (benefits from the AI-building narrative) | "20% of Atlas startups charged their first customer within 30 days, up from 8% in 2020" | https://stripe.com/newsroom/news/stripe-2025-update |
| A-39 | Gupta et al. | First public version Feb 24, 2026 | Exact for the linked version ("February 24, 2026"). An NBER conference version dated Apr 14, 2026 also exists; no earlier version found | "February 24, 2026" | https://afajof.org/management/viewp.php?n=211120 |
| A-40 | Gupta et al. | Quote "The result is a quarterly panel of 94,789 startups ... $700,000 in annual revenue." | Exact | as quoted | same |
| A-41 | Gupta et al. | 64% GitHub contributions, 20% top-quartile sales (quote) | Exact. But the GitHub result comes from the 18,947 GitHub-linked startups (20% match rate), not the 94,789 (rule d) | "This procedure links 18,947 startups to GitHub, corresponding to a 20.0% match rate." | same |
| A-42 | Gupta et al. | 21% VC funding (quote) | Exact | "with a 21% increase over the pre-period mean in the probability of receiving VC funding." | same |
| A-43 | Gupta et al. (registry) | DiD and event study incl. PPML, pre-ChatGPT task exposure | Exact | "using a Poisson pseudo-maximum likelihood (PPML)" | same |
| A-44 | Gupta et al. (registry) | Headcount 11, shrinking "7.5%"–"8%" to ~10 workers | Roughly right: 7.5% and 8% are in source; "~10 workers" is r5's own calculation, not marked "calculated" (rule b) | "fully exposed startup (exposure = 1) experiences about a 7.5"; "an 8% reduction in employment" | same |
| A-45 | Gupta et al. (registry) | Founded 2018–2021, observed July 2021 – Aug 2025 | Exact | "between July 2021 and August 2025" | same |
| A-46 | Gupta et al. (registry) | "UNC Kenan-Flagler & Wharton"; no vendor funding | Roughly right: Sun is listed at "University of Pennsylvania" (sas.upenn.edu), not Wharton. No funding statement at all | "¶University of Pennsylvania" | same |
| A-47 | Gupta et al. (framing) | Treated as evidence on AI coding tools for founders | Roughly right / Flag 5: the treatment is occupational GenAI task exposure (one third of tasks exposed, ~16% tech tasks), not AI coding tool adoption; firms average 11 workers | "Roughly one-third of the tasks in our sample are exposed to Gen AI." | same |
| A-48 | Ziegler et al. | First public version June 2022 | Contradicted: arXiv v1 is 13 May 2022 (MAPS '22 was 13 June) | "arXiv:2205.06537v1 [cs.SE] 13 May 2022" | https://arxiv.org/pdf/2205.06537 |
| A-49 | Ziegler et al. | Quote "A survey of 2,047 matched Copilot users" | Not in source (arXiv version). The number 2,047 is exact (responses matched to usage). CACM 2024 wording unverifiable (ResearchGate 403) | "we received 2,047 responses we could match to usage measurements" | same; https://www.researchgate.net/publication/378414685 (403) |
| A-50 | Ziegler et al. (registry) | Feb 2022; GitHub/Microsoft; vendor makes the tool | Exact | "Between 10th February 2022 and 6th March 2022"; "GitHub, Inc." | https://arxiv.org/pdf/2205.06537 |
| A-51 | Otis et al. | N "not printed"; described via a ResearchGate author profile as "hundreds of small business owners in Kenya" | Contradicted on availability: N = 640 is printed in the HBS working paper. The quote's source is an author profile page (ResearchGate 403), not a study (flag) | "controlled trial (RCT) with 640 Kenyan small business entrepreneurs" | https://www.hbs.edu/ris/download.aspx?name=24-042.pdf |
| A-52 | Otis et al. (registry) | Funders: Weiss Fund, HBS, Berkeley Haas, Flood, Agency Fund, SPC, D^3; "does not make tool studied" | Roughly right: **Microsoft is omitted** from the funder list. The tool was GPT-4 (OpenAI), and Microsoft is OpenAI's main commercial partner | "the Weiss Fund, Microsoft, the Cora Jane Flood Endowment at Berkeley Haas" | same |
| A-53 | Otis et al. (registry) | Years 2023–2024 | Contradicted: the experiment ran 21 May – 5 Nov 2023 | "Start Date May 21st, 2023 ... End Date Nov. 5th, 2023" | same |
| A-54 | Otis et al. (registry) | "Small retail/service firms (≤10 workers)" | Roughly right: "≤10 workers" not printed; the median firm had no employees | "The median entrepreneur ... had no employees." | same |
| A-55 | Otis et al. (registry) | Dec 2023 HBS WP; Management Science July 2026 | Roughly right: copyright "2023, 2024, and 2026" consistent with Dec 2023 start; Management Science date Unverifiable (eScholarship 202 empty) | "Copyright © 2023, 2024, and 2026" | same |
| A-56 | Cui et al. | First public version 2024 SSRN | Unverifiable locally (SSRN 4945566 is cited by METR as a June 2025 version; the linked draft is Feb 2025, = C-178) | – | https://economics.mit.edu/sites/default/files/inline-files/draft_copilot_experiments.pdf |
| A-57 | Cui et al. (registry) | N = 4,867: 1,746 Microsoft, "only a few hundred" Accenture, 3,054 Anonymous | Roughly right: each figure is in the source, but they don't add up (4,867 − 1,746 − 3,054 = 67, not "a few hundred"). 1,746 is Microsoft's initial sample, not its analysis sample | "volving a sample size of 1,746 developers"; "only a few hundred developers participated"; "It involved 3,054 developers" | same |
| A-58 | Cui et al. (registry) | "average team size: 6.2" | Roughly right: number exact, quote not verbatim (rule a); these are teams inside Microsoft | "randomized at the team level, with an average team size of 6.2" | same |
| A-59 | Cui et al. (registry) | Sept 2022 – Apr 2024 | Exact | "started in the first week of September 2022"; "By April 2024" | same |
| A-60 | METR 2025 (registry) | First public July 10, 2025; arXiv July 12, 2025 | Exact | "DATE July 10, 2025"; arXiv "Submitted on 12 Jul 2025 (v1)" | https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf |
| A-61 | METR 2025 (registry) | "143 hours of recordings"; ~10-second resolution | Exact | "we manually label 143 hours of recordings"; "at a resolution of ∼ 10 seconds" | same |
| A-62 | METR 2025 (registry) | Repos average "710 committers" | Exact | "20,000 commits, and 710 committers" | same |
| A-63 | METR 2025 (registry) | Paid "$150 per hour"; Feb–June 2025 | Exact | "We pay developers $150 per hour" | same |
| A-64 | Impink & Wright | First public Aug 12, 2025; HEC Paris / Columbia | Roughly right: RePEc gives year 2025, affiliations exact; day not shown (SSRN 5386212 not opened) | "Impink, Stephen Michael (HEC Paris) ... Langburd Wright, Nataliya (Columbia University - Columbia Business School" | https://ideas.repec.org/p/ebg/heccah/1583.html |
| A-65 | Impink & Wright (registry) | Matched sample; high-tech software startups; N not printed | Exact for the abstract. The study is about startups using open-source GenAI **in their product**, with funding as outcome, not about AI coding tools (Flag 5). N likely in the SSRN paper r5 did not open | "startups that use generative AI in open product development raise about 15% less funding" | same |
| A-66 | Teutloff | Aug 29, 2025; Marymount; Weak | Exact (= C-166) | "arXiv:2509.02605v1 [cs.MA] 29 Aug 2025" | https://arxiv.org/pdf/2509.02605 |
| A-67 | Teutloff | Quotes "15 early-stage startup founders", "30 synthetic founder personas", "5 synthetic early-stage investor personas" | Roughly right: numbers exact, quotes not verbatim (rule a) | "Fifteen early-stage startup founders were inter-viewed"; "thirty founder personas"; "five early-stage investor personas" | same |
| A-68 | Teutloff (registry) | Years 2025; "no external funder" | Roughly right: human interviews Dec 2024 – Jan 2025, personas July 2025; no funding statement. Personas built on the commercial SyntheticUsers.com, and the author cites her own "AI validation playbook" | "interviewed under IRB-approved procedures in December 2024 - January 2025" | same |
| A-69 | Li et al. (UX) | Linked via ResearchGate; first public Sept 12, 2025 | Exact on date. The paper **is on arXiv** (2509.10652; v1 12 Sep 2025, v2 6 Feb 2026, v3 1 May 2026), contrary to the brief's note; r5 should have linked it (rule c) | arXiv listing: v1 "Fri, 12 Sep 2025" | https://arxiv.org/abs/2509.10652v1 |
| A-70 | Li et al. (UX) | Quote "Drawing on interviews with 20 UX professionals across enterprises, startups, and academia" | Exact (abstract) | as quoted | same |
| A-71 | Li et al. (registry) | Affiliations Cake/EPAM, Notion, Collov AI, Cornell, Emory, CWI | Roughly right: "EPAM" is not printed (first author "Cake Researcher, Netherlands"); others match. Interviews May–June 2025 | "Each participant completed a 60-minute online interview between May and June 2025." | https://arxiv.org/html/2509.10652v1 |
| A-72 | Li et al. (registry) | Includes startup founders; no ≤10 split | Roughly right: about 6 of 20 are founders or at startups "<50 employees"; team size not reported | Table 2 band "Small startups (<50 employees)" | same |
| A-73 | He et al. (Cursor) | Nov 2025 first; v3 Jan 26, 2026; 806 + 1,380 = 2,186 (calculated) | Exact (= C-248, C-682); arithmetic correct | "arXiv:2511.04427v3 [cs.SE] 26 Jan 2026" | https://arxiv.org/pdf/2511.04427 |
| A-74 | He et al. (registry) | Staggered DiD (Borusyak) + PSM + panel GMM | Exact | "we use the Borusyak et al. [29] imputation estimator"; "Arellano-Bond dynamic panel GMM" | same |
| A-75 | He et al. (registry) | "Does not break out ≤10 contributors (treated mean '1247.79' users involved)" | Roughly right / misleading. The 1247.79 row label is not recoverable from the extracted table, and it is a mean. Table 1 shows **median contributors 3, 75th percentile 10**: most Cursor repos are ≤10-contributor projects, though not broken out | Table 1 "Contributors 215.9 0* 1.0 3.0 10.0" | same |
| A-76 | He et al. (registry) | Jan 2024 – Aug 2025 | Exact (adoptions Jan 2024 – Mar 2025; data to Aug 2025) | "adoption dates between January 2024 and March 2025 ... (August 2025)" | same |
| A-77 | He et al. (registry) | "Carnegie Mellon University; independent of Cursor vendor" | Roughly right: funders omitted (NSF; "research awards from Google"; Google Cloud credits). Google is not Cursor's vendor | "research awards from Google and the Digital Infrastructure Fund" | same |
| A-78 | Stack Overflow 2025 | 49,000+ responses, 177 countries, 62 questions, 314 technologies | Exact | "over 49,000+ responses from 177 countries across 62 questions focused on 314 different technologies" | https://survey.stackoverflow.co/2025/ |
| A-79 | Stack Overflow (registry) | Not broken out for solo founders or ≤10 | Roughly right: the survey reports "Company size" (section 4.2), but AI results are not split by it | "4.2. Company info / Company size" | same |
| A-80 | Appfigures | Dec 5, 2025 | Exact | "12/5/25"; published_time 2025-12-05 | https://appfigures.com/resources/insights/20251205?f=2 |
| A-81 | Appfigures | 557K (2025), 448K (2024), 491K (2020), over 1 million (2016) | Exact. The source calls 557K "submissions" and the others "new apps"/"releases" | "Apple's App Store saw 557K new app submissions in 2025, a whopping 24% increase from 2024" | same |
| A-82 | Appfigures (registry) | "App store release telemetry time series" | Roughly right: a 3-minute opinion insight by "Ariel"; figures are model estimates, no method or N described. Fails r5's own primary-source test | "All figures included in this report are estimated." | same |
| A-83 | Appfigures (registry) | Qualitative discussion of indie devs | Exact | "reachable for indie developers and small teams" | same |
| A-84 | Cai et al. | N = 2,658,496 grid-quarters | Exact | "approximately 2,658,496 observations" | https://arxiv.org/pdf/2512.06506 |
| A-85 | Cai et al. | "over 12 million" new firms; "over 5.5 million" small; "over 6.5 million" large; "< 1 million RMB" | Exact | "over 12 million new firm registrations from 2021–2024, including over 5.5 million small firms (registered capital < 1 million RMB)" | same |
| A-86 | Cai et al. | Small firms' mean "1.389" shareholders | Exact (summary table) | "Tot shareholders small 670,018 1.389" | same |
| A-87 | Cai et al. (registry) | "Explicitly breaks out small firms" as the ≤10 breakout | Roughly right: "small" = registered capital below RMB 1M, not headcount; all sectors in China, not software startups | as above | same |
| A-88 | Cai et al. (registry) | Patents 2010–2019 ("pre-2019 AI patents") | Exact | "AI invention patents filed between 2010 and 2019" | same |
| A-89 | Carta solo founders | Dec 9, 2025; "tens of thousands of U.S. companies"; solo vs multi-founder; 2019 – H1 2025; "$100K" | Unverifiable (403) | – | https://carta.com/data/solo-founders-report/ |
| A-90 | Carta (registry) | "Carta & Solo Founders (invests '$100K' in solo founders ...)" | Unverifiable (403). As written, the entry names a co-publisher and an investment that cannot be checked | – | same |
| A-91 | Chen & Stratton | "20,315,197" labelled Calendar events | Exact (corrects r2's error, C-245) | "Our analysis sample covers 20,315,197 events" (Calendar) | https://fion.ac/jellyfish.pdf |
| A-92 | Chen & Stratton | + 100 surveyed + 21 interviewed | Exact | "a survey of 100 Prolific engineers"; "We interview 21 software engineers, engineering managers, product managers" | same |
| A-93 | Chen & Stratton | Structural model + procurement timing | Exact | "based on the timing of take-up and our qualitative conversations regarding the procurement process" | same |
| A-94 | GitClear 2025 | First public version Jan 2026; placed in the 2026 table | Contradicted by page context. The only "January 2026" on the page labels a *different* GitClear report in the menu; this report "Includes 2025 projections" and covers data to Dec 2024. Earlier checks: date unverifiable (C-662, C-835), r4 said Jan 2025 | "January 2026 research : AI Coding Tools Attract Top Performers"; "Includes 2025 projections." | https://www.gitclear.com/ai_assistant_code_quality_2025_research |
| A-95 | GitClear 2025 (registry) | Quote "5 years worth of data (2020-2024)" | Exact | "We examine 5 years worth of data (2020-2024)" | same |
| A-96 | GitClear 2025 (registry) | "does not sell AI coding tools, sells code-review analytics" | Exact as far as it goes. GitClear sells developer analytics that measure AI impact, so it benefits from "AI code needs review" findings | page menu: "AI Velo & Quality Research" | same |
| A-97 | METR 2026 uplift | Aug 2025 – early 2026; 10 returning, 47 new; $50/hour | Exact (counts and pay = C-003) | "we started a new experiment in August 2025"; "10 developers from the original study, plus a new set of 47" | https://metr.org/blog/2026-02-24-uplift-update/ |
| A-98 | METR 2026 uplift (registry) | "Task-level RCT + selection-effect survey" | Exact | "30% to 50% of developers told us that they were choosing not to submit some tasks" | same |
| A-99 | Carta 2026 | Mar 12, 2026; May 4, 2026 comp report; "26,030 new hires"; "four employees"; 2021 – Jan 2026 | Unverifiable (403) | – | https://carta.com/data/founder-ownership-2026/ ; https://carta.com/data/startup-compensation-h2-2025/ |
| A-100 | JetBrains | Apr 15, 2026; Fraser & Sergeyuk | Roughly right: date exact (og:updated_time 2026-04-15). Fraser and Sergeyuk are the blog authors; the study is by JetBrains' HAX team, and the paper the blog links was not cited by r5 (rule c) | "Our Human-AI Experience team (HAX) ... analyzed two years of log data from 800 software developers" | https://blog.jetbrains.com/research/2026/04/ai-impact-developer-workflows/ |
| A-101 | JetBrains (registry) | 400 AI users / 400 non-users; 151,904,543 events; 62 surveyed | Exact | "our dataset comprised 151,904,543 logged events performed by the 800 users"; "62 developers completed the survey" | same |
| A-102 | JetBrains (registry) | Oct 2022 – Oct 2024 | Exact | "active in both October 2022 and October 2024" | same |
| A-103 | JetBrains (registry) | Vendor makes the tool studied (JetBrains AI Assistant) | Exact | "devices interacted with JetBrains AI Assistant at least once a month" | same |
| A-104 | METR survey 2026 (registry) | ~2% email response rate; convenience sample | Exact | "approximately 2% for respondents we email" ; "Participants come from a convenience sample." | https://metr.org/blog/2026-05-11-ai-usage-survey/ |
| A-105 | METR survey 2026 (registry) | "public output audit of 7 respondents" | Roughly right (= C-054): 7 responses reviewed; public outputs seen for only 2 | "In 2 of these 7 cases we were able to view public outputs" | same |
| A-106 | METR survey 2026 (registry) | Medians pooled across 349; founders not separated | Exact: subgroup results are reported by AI use, tool and METR staff, not by founder role | "we find higher perceived value gains among respondents who use AI more" | same |
| A-107 | Fotaris & Mastoras | 2026; four student submissions; Brighton; time not measured | Unverifiable (Brighton PDF 403) | – | https://research.brighton.ac.uk/files/69723762/C01_2026_From_Vibe_Coding_To_Playable_EERs.pdf |
| A-108 | Registry rules (line 20) | "Every study ... publishes its own underlying data and methodology" | Contradicted for Appfigures (no method, estimated figures) and Stripe Atlas (no method); Carta unverifiable; JetBrains entry is a blog summary of an unlinked paper; one N comes from a ResearchGate author profile | see A-37, A-82, A-100, A-51 | – |
| A-109 | Summary (line 4) | Q1, Q2 pre-build validation counts, Q3 pivot rates, Q5 validation time checks "not found" | Consistent with this range: no registry study measures founder time on validation, pre-build validation counts or pivot rates. Closest near-miss not used by r5: Linear's founder minutes in Customer Requests (C-027) | – | – |

## Ratings

| Study | r5 rating | Disagreement |
| --- | --- | --- |
| METR 2025 | "Strong (task N = 246) / Moderate (dev N = 16)" | Should be **Moderate**. Tasks are clustered within 16 developers; counting tasks to pass N ≥ 200 is not how r5 treats METR 2026 (rated on developers' selection problems). Two ratings for one study break the rubric. |
| METR 2026 uplift | Moderate | By developers (N = 57 < 200) and with CIs crossing zero, two criteria fail → **Weak**. Rated at task level (800+) it is Moderate. r5 uses task-level N here only when it helps. |
| RevenueCat | "Moderate / Weak" | **Weak** under r5's own rubric ("descriptive platform report without causal identification"). A split rating is a rubric breach. |
| Otis et al. | Moderate | Grade defensible, reason wrong. N = 640 is printed (HBS WP). The missing criterion is a significant main result: the average effect is null (0.04 SD, p = 0.34; C-034). Microsoft, OpenAI's partner, is a funder and is omitted; if counted as a vendor tie, two criteria fail → **Weak**. |
| Kim, Kang & Song | Strong | Arguably **Moderate**: one common shock with a solo-vs-team comparison; the entry DiD has 128 month-group observations (C-152), so N ≥ 200 holds only in launches. No funding statement. |
| Cheng & Gao | Strong | Not checkable (source blocked), and its stated date (Jan 2026) contradicts its sample end (Apr 2026). A Strong rating resting on an unread, internally inconsistent record. |
| Gupta et al. | Strong | Fine on the rubric, but the "tool" is occupational GenAI exposure, not AI coding tools; the GitHub output result uses a 20% subsample. |
| Cai et al. | Strong | Fine on the rubric, but the exposure is local pre-2019 AI patenting and the placebo stays significant (C-123); not about coding tools or software firms. |
| Impink & Wright | Weak | Weak only because r5 didn't open the SSRN paper for N; a matched-sample observational design with unknown N fails at least two criteria anyway, so the grade stands. |

## Flags

### 1. Too neat for "ship more, no better business results; cheap building crowds out validation"
- Kim, Kang & Song one-shot rise (95%→97%) is quoted without saying it is the solo rate, and the team rise is half as large (A-02).
- RevenueCat "3% of revenue from 2025+ apps" is a revenue share by launch cohort, where new apps have had little time to earn (A-21), and "AI apps churn faster" is about AI in the product, not AI-built apps (A-24). The "30% to 36%" range merges two metrics (A-23).
- Cao & Bhatia: the pooled financing effect is null; only the software-experience subsample gains (A-13).

### 2. "Strong" ratings on vendor ties or small samples
- METR 2025 rated Strong at task level with 16 developers (Ratings).
- Otis: Microsoft funding omitted (A-52), though rated Moderate, not Strong.
- He et al.: Google research awards omitted (A-77); not Cursor's vendor, so no rating change.
- Cheng & Gao rated Strong on a source no one could open (A-10).

### 3. Conclusions built by combining separate datasets or studies
- Summary line 16 joins Stripe Atlas (no AI measure at all) and Gupta et al. (GenAI task exposure) into one argument against "faster coding crowds out customer acquisition" (A-33, A-47).
- RevenueCat churn range combines the main report (30%) and a blog post's monthly-plan retention figure (36%) (A-23).
- Cui et al. N components come from different sample stages and don't sum (A-57).
- Ziegler N quote attributed to the CACM version but the number matches the 2022 arXiv methods; versions mixed (A-49).

### 4. Questions answered "not found"
- Summary line 4: no study on how founders split time between building and validation (Q1), no pre-build validation counts (Q2), no pivot rates (Q3), no checks of self-reported validation time against calendar or CRM logs (Q5). Nothing in lines 1–760 contradicts these. Linear's in-app founder minutes (C-027) is the closest proxy and isn't cited.

### 5. Framing that misstates what was measured
- Stripe Atlas 20% within 30 days is presented as AI-era evidence; the page doesn't measure AI coding and credits part of the rise to Stripe's EIN change (A-33).
- RevenueCat "AI-powered apps" = AI in the product, not apps built with AI (A-24).
- Gupta et al. = occupational GenAI exposure across all roles, firms averaging 11 workers (A-47).
- Cai et al. "small firms" = registered capital, not headcount; all sectors in China (A-87).
- Impink & Wright = startups using open-source GenAI in their product (A-65).
- He et al. is described as a large-repo study, yet the median Cursor repo has 3 contributors (A-75). It's the most founder-sized population in the registry, but r5 frames it the other way.
- Otis et al. is an AI business advisor for Kenyan micro-firms, not a coding tool (r5 does say so).
- Population: Cui (Microsoft, Accenture, large anonymous firm), Chen & Stratton (mean 1,676 employees), JetBrains (all IDE users), Stack Overflow and METR survey (all developers) carry no founder breakout. r5 labels most of them "Proxy", which is fair.

## New primary sources
Cited in lines 1–760 and not in evidence.md Part 4:
1. Cheng & Gao, "Does Generative AI Make Startup Ideas Alike? Evidence from Product Hunt" (SSRN 7151418; blocked)
2. RevenueCat, State of Subscription Apps 2026 (plus the Whitman blog post, 19 Mar 2026)
3. Stripe Atlas, "Startups in 2025: Year in review" (Carey, 18 Dec 2025), plus Stripe 2025 update (24 Feb 2026)
4. Gupta, Qian, Simintzi & Sun, "Generative AI and Entrepreneurship" (AFA, 24 Feb 2026)
5. Li et al., "Vibe Coding for UX Design" (arXiv 2509.10652)
6. Appfigures insight, 5 Dec 2025
7. Carta, Solo Founders report (Dec 2025; blocked)
8. Carta, Founder Ownership 2026 and Startup Compensation H2 2025 (blocked)
9. JetBrains HAX study (blog by Fraser & Sergeyuk, 15 Apr 2026)
10. Fotaris & Mastoras, "From Vibe Coding to Playable EERs" (Brighton 2026; blocked)

Already in Part 4: Kim, Kang & Song; Cao & Bhatia; Ziegler; Otis; Cui; METR 2025, 2026 and the May 2026 survey; Impink & Wright; Teutloff; He et al. (2511.04427); Stack Overflow 2025; Cai et al.; Chen & Stratton; GitClear 2025.

## Not checked
- Already in evidence.md, same statement: Kim, Kang & Song 160,143 / +40% / β = 0.621 (C-150 to C-152); Cao & Bhatia 21%, 3.5%/5.8% (C-016, C-017; r5 uses the v3 figure correctly); Chen & Stratton N, dates and funders (C-134, C-135, C-304); METR 2025 16 developers / 246 tasks (C-001); METR 2026 counts and $50 (C-003); METR survey 349 breakdown, 70% paid, $200, Feb–Apr, May 11 (C-047, C-050, C-056); Cui funding quote (C-181); GitClear 211M lines (C-186); Cai Tsinghua grants (C-120); He et al. N (C-248); Teutloff date (C-166).
- Carta (3 pages), Brighton PDF, Cheng & Gao (ResearchGate and SSRN 403), eScholarship Otis item: access-blocked, marked Unverifiable. No workaround tried.
- RevenueCat main-report date (Mar 14), Impink & Wright day (Aug 12), Cui SSRN first date: no date in local copies; not fetched.
- Stack Overflow vendor status (data licensing to AI firms) is outside the cited page; not checked.
- Report text after line 760.
