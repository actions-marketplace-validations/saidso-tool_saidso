# r5 check, part C: lines 854–957 (Q3, business outcomes for startups and small teams)

Checked 2026-11-16. Sources: local copies in `sources/` unless noted. Claims already in evidence.md (C-017, C-018, C-115, C-119 to C-124, C-155 to C-158) are skipped unless r5 states them differently.

**Otis access note:** the eScholarship item page is HTTP 202 (empty) locally. I fetched the publisher's open PDF (`https://escholarship.org/content/qt0fb001r8/qt0fb001r8.pdf`, CC BY 4.0). It is the Management Science version (published 2026-07-10, DOI 10.1287/mnsc.2024.06909), and its text differs from the HBS 24-042 working paper in places. Extracted text: `sources/escholarship.org_content_qt0fb001r8_qt0fb001r8.pdf.txt`.

**Carta:** all three Carta data pages return 403 (including the `carta.com/sg/en/...` copy, tried once). No open copy from Carta or Solo Founders was found, so every Carta claim is Unverifiable. A search-engine summary agreed with some figures (23.7% to 36.3%, 399 vs 480 days, 36% vs 31%), but that summary is not a primary read.

## Claims

| # | Study | Claim as reported (short) | Verdict | Source quote (verbatim, short) | Source URL |
| --- | --- | --- | --- | --- | --- |
| 1 | Cai et al. | N = 2,658,496 grid-quarter observations | Exact | "approximately 2,658,496 observations" | https://arxiv.org/pdf/2512.06506 |
| 2 | Cai et al. | Quote "We identify over 12 million new firm registrations … Fang et al. (2025a)." | Exact | "We identify over 12 million new firm registrations from 2021–2024, including over 5.5 million small firms (registered capital < 1 million RMB)" | same |
| 3 | Cai et al. | Small firms average 1.389 shareholders | Exact. It is a grid-quarter mean, and "small" means registered capital, not headcount | "Tot shareholders small 670,018 1.389 0.693 1 1.103 49" | same |
| 4 | Cai et al. | Table 1 summary statistics (all N, means, SDs, mins, medians and maxes quoted) | Exact. Checked with `pdftotext -raw`, because the default extraction misaligns the Median and Max columns. Rendered with pipes, so it is not literal text | "Num small firms 2,658,496 2.082 20.536 0 0 9,672"; "Num large firms … 2.469 22.179 0 0 4,262" | same |
| 5 | Cai et al. | ChatGPT: ~1M users in 5 days, ~100M MAU in 2 months; TikTok 9 months, Instagram ~2.5 years | Exact | "reached roughly 1 million users in five days and about 100 million monthly active users within two months"; "TikTok … around 9 months and Instagram in around 2.5 years" | same |
| 6 | Cai et al. | +5 firms per grid-quarter, "driven entirely by small firms while large-firm entry declined" | Exact in substance (5, 51,000 and 6.0% are already C-121/C-122). Small firms +7.704, large firms −3.120 | "5.038*** 7.704*** -3.120***" | same |
| 7 | Cai et al. | AI-active grids: 6.568 (1.962), +11.62 (2.815), −5.859 (1.942), p<0.01; cited as "Section 6.2, Tables 11 & 12" | Exact numbers; wrong table. The figures are in Table B.1 (Section 6.2.2) | "total firm entry in high-AI grids increased by 6.568 firms per grid–quarter … (s.e. = 1.962, p < 0.01)" | same |
| 8 | Cai et al. | Excluding Beijing, Shanghai and Guangdong: 3.979 (1.537), 6.288 (1.165), −2.684 (0.761) | Exact (Table 12) | "3.979** 6.288*** -2.684*** (1.537) (1.165) (0.761)" | same |
| 9 | Cai et al. | "Residualizing AI exposure against pre-2019 entry (Table 11, where non-AI patent placebos shrink effects by 80–85%)": 0.782 (0.173), 1.216 (0.143), −0.481 (0.0601) | Roughly right. The numbers are exact, but r5 merges two different placebo tests. The non-AI-patent placebo (Table 10) gives near-zero, non-significant effects (0.159, 0.558). The 80–85% shrinkage belongs to the residualised pre-2019-entry test (Table 11), which **stays significant**. r5 also reverses the direction: entry is residualised on AI patents, not the other way round. See C-123 | "The resulting effects shrink by roughly 80–85%"; "Post × HighResid remains statistically significant" | same |
| 10 | Cai et al. | Alternative size thresholds: large-firm coefficients −3.096 (0.473) to −2.573 (0.421) ("Section 6.2.3") | Exact numbers. The section is 6.2.4 (Table B.3) | "ranging from –3.096 (s.e. = 0.473) to –2.573 (s.e. = 0.421)" | same |
| 11 | Cai et al. | 100 random permutations, 10,183 grids, mean 0.064, SD 0.166 (quote) | Exact | "The mean coefficient is 0.064, with a standard deviation of 0.166." | same |
| 12 | Carta solo founders | First public version 9 Dec 2025; summarises the 100-page "The State of Solo Founding"; "tens of thousands of U.S. companies" | Unverifiable (403) | – | https://carta.com/data/solo-founders-report/ |
| 13 | Carta solo founders | Co-author Solo Founders invests $100K (quote) | Unverifiable | – | same |
| 14 | Carta solo founders | Share 23.7% (2019) to 36.3% (H1 2025); "13-point rise" quote; "53% relative increase" | Unverifiable. The 53% is r5's own unmarked calculation (36.3/23.7 = 1.53; arithmetic correct) | – | same |
| 15 | Carta solo founders | "passing 33%+ in H1 2025 and 30.5% in 2024" | Unverifiable, and internally inconsistent: the same sentence gives 36.3% for H1 2025 | – | same |
| 16 | Carta solo founders | Solo founders were 30% of 2024 startups but got 14.7% of priced-round cash (up from ~10% in 2019) | Unverifiable | – | same |
| 17 | Carta solo founders | Sector split: Consumer 17.0% vs 12.0%; Pharma 5.3% vs 8.6% | Unverifiable | – | same |
| 18 | Carta solo founders | Median time to first hire 399 vs 480 days; "81 days earlier (calculated)" | Unverifiable. Arithmetic correct, same unit. Rule g: Stripe's post cites Carta data that "the average time to first hire within 1 year has increased nearly 49%" since 2019, and r5 does not report it | – | same |
| 19 | Carta solo founders | Solo founders hold ~50% more equity at Series B; 75% greater median ownership at exit; "faster M&A exit timelines" | Unverifiable (and no quote given) | – | same |
| 20 | Stripe Atlas | Blog post 18 Dec 2025 by Jesse Carey | Exact | "December 18, 2025 Jesse Carey" | https://stripe.com/blog/stripe-atlas-startups-in-2025-year-in-review |
| 21 | Stripe update | 24 Feb 2026 | Exact | "24 February 2026" | https://stripe.com/newsroom/news/stripe-2025-update |
| 22 | Stripe Atlas | N = 23,000 companies incorporated in 2025 (quote) | Exact | "Looking at our data from the 23,000 companies that incorporated in 2025 versus prior years" | Atlas blog |
| 23 | Stripe | Atlas is "25% of all Delaware corporations" | Roughly right. Exact in the Collison letter quoted in the update, but the Atlas blog cited for the same cohort says one in five (rule g) | Update: "25% of all Delaware corporations are now created with Stripe Atlas"; blog: "Atlas now incorporates one in five Delaware C corps" | both |
| 24 | Stripe update | >5M businesses; $1.9T volume, +34%, ~1.6% of global GDP | Exact (all Stripe, not Atlas) | "Businesses running on Stripe generated $1.9 trillion in total volume, up 34% from 2024, and equivalent to roughly 1.6% of global GDP." | update |
| 25 | Stripe | "57%" of the 2025 cohort outside the US (in the Atlas metadata) | Roughly right / wrong population. The 57% is for all new businesses joining Stripe in 2025. For Atlas, 56% are US-based, so about 44% are outside the US | "More new companies joined Stripe in 2025 than ever before, with more than half (57%) based outside the US"; blog: "56% of Atlas startups are based in the US" | both |
| 26 | Stripe Atlas | Population "≤10 workers at founding, including small/bootstrapped LLCs" | Not in source. Stripe gives no headcount data. LLCs are only described as "often chosen by small teams and bootstrapped businesses" | "the structure often chosen by small teams and bootstrapped businesses" | Atlas blog |
| 27 | Stripe Atlas | January 2025 pre-EIN payment feature (quote) | Exact. Stripe itself says the feature "explains part of the acceleration" | "saving founders outside the US from waiting up to five months for their EIN during tax season" | Atlas blog |
| 28 | Stripe Atlas | "AI Adoption Among Incorporations": 15% (Jan 2023), 33% (2024), 42% (2025); LLCs 5% to 22%; agents 44% vs 27% | Exact. **Misframed** as adoption: it is the share of founders *building AI startups* (AI as the product), from founder self-report. It says nothing about using AI coding tools | "just 15% of Atlas founders told us they were building AI startups. By 2024, that rose to 33%. In 2025, it hit 42%." | Atlas blog |
| 29 | Stripe Atlas | 20% charged their first customer within 30 days in 2025, vs 8% in 2020 | Exact (cohort-year comparison; no split by AI use) | "hit an all-time high of 20% in 2025, up from 8% in 2020" | Atlas blog |
| 30 | Stripe Atlas | Median time to first payment 38 to 34 days, "nearly 11%" (calc: 4 days) | Exact. Only for startups taking payments within 3 months. Arithmetic correct (4/38 = 10.5%) | "fell nearly 11% year over year in 2025, from 38 to 34 days" | Atlas blog |
| 31 | Stripe Atlas | Rork: "no-code app builder", 69 countries, $100,000 in 5 days | Exact quote. Source says "no-code website and app builder"; it is a single case | "The startup generated $100,000 in revenue in 5 days from a viral X post." | Atlas blog |
| 32 | Stripe Atlas | Median first-6-month revenue +39%; 10th percentile +18%; 90th +52% (quote) | Exact | "Startups at the 10th percentile generated 18% more … At the 90th percentile, the increase was 52%" | Atlas blog |
| 33 | Stripe Atlas | 56% more startups hit $100K in 6 months; 108 vs 121 days (calc: 13 days) | Exact. Arithmetic correct | "56% more than in 2024—and they got there nearly 11% faster (108 days versus 121)" | Atlas blog |
| 34 | Stripe Atlas | Average 242 customers in 6 months, up >50% | Exact (a mean, not a median) | "an average of 242 in their first 6 months, up over 50% from the prior year" | Atlas blog |
| 35 | Stripe Atlas | Median countries 1 (2017–2024) to 2 (2025); 90th percentile 15 vs 12 | Exact | "In 2025, that doubled to 2 countries … startups reached 15 countries—up from 12 last year" | Atlas blog |
| 36 | Stripe update | 2025 cohort grew ~50% faster; twice as many reached $10M ARR within 3 months | Exact. This covers all new Stripe businesses, not Atlas or small teams, and gives no method | "Businesses in the 2025 cohort grew around 50% faster than the 2024 cohort." | update |
| 37 | Stripe Atlas | 2.2% fundraised within 3 months, down from 3.1% | Exact | "only 2.2% have fundraised within 3 months of incorporating—down from 3.1% in 2024" | Atlas blog |
| 38 | Otis et al. | Dated Dec 2023/Jan 2024; Management Science July 2026 | Exact for Management Science (published 2026-07-10). Working-paper date as in evidence.md | "Publication Date 2026-07-10 … Journal Management Science" | https://escholarship.org/uc/item/0fb001r8 (PDF at /content/qt0fb001r8/qt0fb001r8.pdf) |
| 39 | Otis et al. | Population "≤10 employees" | Not in source. The working paper says the median entrepreneur had no employees; no ≤10 cap is stated | HBS WP: "had been running their business for one year or less and had no employees" | hbs.edu 24-042 |
| 40 | Otis et al. | "independent academic funding" | Contradicted (by the working-paper version). Funders include Microsoft, OpenAI's main backer; the assistant ran on GPT-4. No funder list was found in the Management Science PDF text | HBS WP: "the Agency Fund, … the Weiss Fund, Microsoft, …" (C-158) | hbs.edu 24-042 |
| 41 | Otis et al. | Quote "…over 0.20 standard deviations lower…nearly 10% worse…over 15%." | Exact in the Management Science version (the working paper says "nearly 0.25") | "the effect for entrepreneurs who were low-performing at baseline is over 0.20 standard deviations lower" | escholarship PDF |
| 42 | Otis et al. | Low performers −0.08 SD, p<0.01 | Exact | "( β = −0.08 s.d., p < 0.01, 95% CI = [-0.13, -0.03])" | escholarship PDF |
| 43 | Otis et al. | −3,957 shillings/month ($28), an 8% drop | Exact | "estimated revenue decline of 3,957 shillings per month ($28) – a 8% drop in revenue" | escholarship PDF |
| 44 | Otis et al. | High performers "gained over 15%" | Roughly right: r5 drops the hedge "may have" | "high performers may have benefited by over 15%" | escholarship PDF |
| 45 | Cao & Bhatia | Clusters from Qwen3-Embedding-4B | Exact | "Using Qwen3-Embedding-4B, a leading open-weight pretrained text-embedding model" | https://arxiv.org/html/2511.06545v3 |
| 46 | Cao & Bhatia | N = 14,042 (Panel B quote) | Exact as a Panel B row, but the wrong N for the study. The sample is 41,487 ventures; survival uses 33,155; only the funding analysis uses 14,042 | "41,487 digital ventures first launched between 2021Q1 and 2024Q4, of which 33,155 has standalone websites" | same |
| 47 | Cao & Bhatia | Table 8 observations 14,041 / 4,961 / 9,053 | Exact | "Observations \| 14,041 \| 4,961 \| 9,053" | same |
| 48 | Cao & Bhatia | Data quote "first-time venture launches between 2021Q1 and 2024Q4 from Product Hunt, website traffic from Semrush" | Exact | same words | same |
| 49 | Cao & Bhatia | Controls for team size; Table A4 tests solo share; "does not break out ≤10" | Exact, but incomplete: 79.2% of the full sample (73.4% of survivors) are **solo founders**, so this study is closer to r5's target group than its placement suggests | Table 1 Panel A: "Solo Founder \| 0.792 \| … \| 33155" | same |
| 50 | Cao & Bhatia | Share with software-experienced founders +5.1 pp over a 34.3% mean, p=0.038 | Exact | "increases by 5.1 percentage points more (compared to the overall average of 34.3%) … ( p = 0.038 )" | same |
| 51 | Cao & Bhatia | Table A4: Models 1, 2, 6, 7 null; startup-hub employment +4 pp (32%, p=0.098); top engineering degree +3 pp (5.5%, p=0.011); female founders −3.6 pp (17%, p=0.061) | Exact. r5's quote splices in footnote text ("12", "13 MIT, Stanford…") | "increased by 3 percentage points relative to a baseline mean of 5.5% ( p = 0.011 )" | same |
| 52 | Cao & Bhatia | "Across the full sample (… 'Months from Website to First Launch, 9.845, 11.936, 0, 5')" | Roughly right / wrong panel. That row is Panel B (one-year survivors). The full sample has mean 7.991, median 3 | Panel A: "Months from Website to First Launch \| 7.991 \| 11.530 \| 0 \| 3 \| 26 \| 33155" | same |
| 53 | Cao & Bhatia | Survival −3.5% (p=0.050) partial, −5.8% (p=0.003) full | Exact (C-017). Unit: these are changes in a 0/1 survival probability (percentage points against a 42.4% mean), but r5 writes "%" (rule d) | "declines of 3.5% ( p =0.050) … 5.8% ( p =0.003)" | same |
| 54 | Cao & Bhatia | Table 6: software experience offsets the partial-exposure decline, triple interaction 6.9% | Exact | "the coefficient of 6.9% on the triple interaction" | same |
| 55 | Cao & Bhatia | 3.8% of survivors raised VC within 1 year | Exact | "Among ventures that survived for at least one year, 3.8% raised venture financing" | same |
| 56 | Cao & Bhatia | VC +3.6% (p=0.080) partial, +6.8% (p=0.001) full | Exact | "increased by 3.6 percent ( p =0.080) … 6.8 percent ( p =0.001)" | same |
| 57 | Cao & Bhatia | Software-experienced founders: 11.0% (p=0.003) and 14.5% (p<0.001); no effect without software experience | Exact | "large post-treatment increases of 11.0% ( p =0.003) and 14.5% ( p <0.001)"; "exposure to AI coding has no effect on venture financing when no founder has prior software experience" | same |
| 58 | Cao & Bhatia | "independent academic authors"; first public version 9 Nov 2025 | Roughly right. Bright Data's Bright Initiative part-funded data collection (not a coding-tool vendor). Nov 2025 fits the arXiv ID; the exact day was not checked | "We acknowledge Bright Data's Bright Initiative for partially funding the data collection." | same |
| 59 | Impink & Wright | First public version 12 Aug 2025 | Unverifiable (SSRN 403; RePEc gives only "2025", NEP listing 2025-12-08) | "Impink, Stephen Michael & Langburd Wright, Nataliya, 2025." | https://ideas.repec.org/p/ebg/heccah/1583.html |
| 60 | Impink & Wright | Matched-sample study of high-tech software startups on GitHub | Exact (abstract only, no N) | "Using a matched sample … high-tech software startups" | same |
| 61 | Impink & Wright | HEC Paris and Columbia Business School | Roughly right: RePEc shows the Columbia affiliation; HEC Paris is the paper series | "(Columbia University - Columbia Business School, Management)" | same |
| 62 | Impink & Wright | −15% funding overall; ~+30% for early adopters in broad markets (quote) | Exact. The abstract says generative AI used "in open product development". It does not establish that this means AI coding tools | "raise about 15% less funding … raise roughly 30% more funding when adopting generative AI early" | same |
| 63 | Carta 2026 | Dated 12 Mar 2026 and 4 May 2026; median seed team of 4 employees | Unverifiable (403) | – | https://carta.com/data/founder-ownership-2026/ ; https://carta.com/data/startup-compensation-h2-2025/ |
| 64 | Carta 2026 | Solo founders 36% of 2025 startups (vs 31% in 2024); two founders 36% of round-closers (40% in SaaS) | Unverifiable | – | founder-ownership-2026 |
| 65 | Carta 2026 | Even splits 21% to 27.3% (3 founders); 10.8% to 16.7% (4 founders) | Unverifiable | – | same |
| 66 | Carta 2026 | Series D −29% to 131; Series B 53 to 45; seed median 4 | Unverifiable | – | startup-compensation-h2-2025 |
| 67 | Carta 2026 | January 2026: 26,030 hires vs 20,378 departures, 1.3x, net +5,652 | Unverifiable. Arithmetic is consistent (26,030 − 20,378 = 5,652; ratio 1.28) | – | same |
| 68 | Carta 2026 | AI companies ~40% of dollars (2025), 54% (early 2026) | Unverifiable. AI companies here means AI products, not AI-tool users | – | same |
| 69 | Carta 2026 | AI/ML engineer equity grants +64% ($1–10M valuations), +52% ($10–25M); salary +9.1% | Unverifiable | – | same |
| 70 | Carta 2026 | Founder ownership: seed ~56% (pool 12.1%), Series A 36% (digital 37.5% vs physical 30.5%), Series B AI 27.3% vs non-AI 21.8%, Series C 16.1% vs pool 16.8% | Unverifiable. 27.3% also appears as the 3-founder even-split rate (row 65); a possible conflation that could not be checked | – | founder-ownership-2026 |
| 71 | Gupta et al. | First public version 24 Feb 2026 | Exact as dated on the document (earlier versions not searched) | "February 24, 2026" | https://afajof.org/management/viewp.php?n=211120 |
| 72 | Gupta et al. | N = 94,789 startups | Exact | "The result is a quarterly panel of 94,789 startups" | same |
| 73 | Gupta et al. | 18,947 matched to GitHub, 20.0% match rate | Exact. All GitHub results rest on this 20% subset | "links 18,947 startups to GitHub, corresponding to a 20.0% match rate" | same |
| 74 | Gupta et al. | Paying "$105,000–110,000" average salary | Roughly right / misattributed. The sample average is ~$120,000; $105–110K is an outside benchmark the paper compares against | "the average employee salary in our data is about $120,000 … aligns closely with the average employee salary of $ 105,000-110,000 for startups reported across publications" | same |
| 75 | Gupta et al. | $3M / $3.1M funding; $700K / $686K sales | Exact | "raise $3 million in external funding, and generate $700,000 in annual revenue" | same |
| 76 | Gupta et al. | Mean 11 workers; −7.5% to −8% under full exposure "toward ~10 workers" | Numbers exact. "~10 workers" is r5's own unmarked calculation (11 × 0.92 ≈ 10.1), breaching rule b | "these firms employ 11 workers"; "about a 7.5 % decline in employment"; "an 8% reduction in employment" | same |
| 77 | Gupta et al. | Founded 2018–2021, observed July 2021–Aug 2025 | Exact (the VC market data run to Feb 2025) | "between July 2021 and August 2025" | same |
| 78 | Gupta et al. | Independent academic authors | Exact. No funder is listed, only thanks to seminar participants | "We are grateful to seminar participants at Purdue University." | same |
| 79 | Gupta et al. | GitHub contributions +64%, +75% per employee | Exact | "increased by 64% (Column (2)), while contributions per employee rose by 75%" | same |
| 80 | Gupta et al. | 20% higher chance of top-quartile sales; top quintile +25%; top quintile per employee +20% | Exact. The paper calls these measures "individually noisy and available only for a subset of firms" | "the probability of being in the top quintile of sales rose by about 25%" | same |
| 81 | Gupta et al. | +21% in the probability of VC funding | Exact | "a 21% increase over the pre-period mean in the probability of receiving VC funding" | same |
| 82 | Gupta et al. | VC: −12% initial size, +7% number of investments | Exact. Rule g: r5 omits that total investment value fell (not significant) | "Although the total investment value declined, the change was not statistically significant." | same |
| 83 | Gupta et al. | +6% startups formed; −4% average size | Exact | "a 6% increase in the total number of startups formed … an overall 4% reduction in average startup size" | same |
| 84 | RevenueCat | First public 14 Mar 2026 / 19 Mar 2026 | Roughly right. The blog's 19 March is exact; 14 March was not found | "Published March 19, 2026" | https://www.revenuecat.com/blog/growth/subscription-app-trends-benchmarks-2026 |
| 85 | RevenueCat | Quote "Over 115,000 apps, representing more than $16 billion in revenue and over a billion transactions." | Roughly right: stitched from two sentences, not verbatim (rule a) | "over 115,000 apps, representing more than $16 billion in revenue"; "more than a billion transactions" | https://www.revenuecat.com/state-of-subscription-apps |
| 86 | RevenueCat | Includes "indie teams"; no headcount split | Exact | "The apps vary in scale, from indie teams to mid-size organizations and large publishers." | same |
| 87 | RevenueCat | Period "2020 to January 2026" | Roughly right: the target time frame is 2025, with some older data | "the target time frame for metrics in this report is 2025" | same |
| 88 | RevenueCat | AI apps: 41% Year 1 LTV premium, $30.16 vs $21.37 (calc +$8.79) | Exact. Arithmetic correct. **"AI app" means AI is the product, not that the app was built with AI tools** | "whether an app uses AI/ML models for its primary value (e.g. generative AI, chatbots …)" | same + blog |
| 89 | RevenueCat | AI apps "churn 30% faster" | Exact on the report page. But the same publisher's blog says "churn 36% faster", so the two RevenueCat pages disagree | Report: "they churn 30% faster"; blog: "those same apps churn 36% faster than non-AI apps" | both |
| 90 | RevenueCat | AI monthly plans retain 36% worse over 12 months | Exact (6.1% vs 9.5%) | "AI monthly plans retain 36% worse over 12 months than traditional apps" | blog |
| 91 | RevenueCat | 2025: AI 12-month retention 9.2% (App Store), 11.5% (Google Play) | Exact in the blog. Not on the 2025 web page (only in its PDF) | "AI apps showed 12-month payer retention of 9.2% (App Store) and 11.5% (Google Play)" | blog |
| 92 | RevenueCat | Median MRR growth 5.3%; top 25% +80%; top 10% +306%; bottom 25% −33% | Exact | "The top 25% of apps grew 80% year-over-year, while the bottom 25% shrank by 33%." | report |
| 93 | RevenueCat | Top 5% earn 400x the bottom 25%, up from 200x in 2024 | Roughly right: this is the 2025 report's finding, about newly launched apps' first-year revenue, presented among the 2026 benchmarks | 2025: "the top 5% of newly launched apps make over 400x as much money after their first year, compared to the bottom 25%" | state-of-subscription-apps-2025 |
| 94 | RevenueCat | Hard paywall 5x (10.7% vs 2.1% by day 35); 12.1% in 2025; RPI 8x ($3.09 vs $0.38) | Exact | "hard paywall apps generate 8x higher RPI at day 60, compared to freemium ($3.09 vs. $0.38)" | report + blog |
| 95 | RevenueCat | Trials of 17+ days convert 70% better (42.5% vs 25.5%); <4-day trials 42.1% to 46.5% | Exact | "trials of <4 days rose from 42.1% in 2025 to 46.5% in 2026" | report + blog |
| 96 | RevenueCat | 84% of 3-day trial cancellations happen between Day 0 and Day 1, "(up ~4% from ~51% on Day 0 in 2025)" | Roughly right. The year comparison is the **Day 0** share (~51% to 55.4%), not the 84%. "~4%" is percentage points | "exactly 55.4% of all 3-day trial cancellations occur on Day 0"; "last year, ~51% … happened on Day 0" | blog |
| 97 | RevenueCat | Annual Year-1 cancellations ~56% to ~72%; billing errors (Google Play 28.2% to 31%, App Store 15.1% to 14%) | Exact | "~56% of annual subscribers cancelled in Year 1 in 2025, while this worsened to ~72% in 2026" | blog |
| 98 | RevenueCat | 2025: nearly 20% of apps reach $1,000, 5% reach $10,000 | Exact quote, but r5 drops the scope: newly launched apps within their first 2 years | heading: "Share of Newly Launched Apps that Hit Revenue Milestones in Their First 2 Years" | state-of-subscription-apps-2025 |
| 99 | Intro (l. 856) | "Primary studies measure five of the six requested business outcomes" | Roughly right as a count, overstated as evidence. Time to first customer (Stripe) and retention (RevenueCat) are never split by AI coding-tool use. Only Cao & Bhatia uses AI-*coding* exposure, and only at category level | – | – |
| 100 | Intro (l. 856) | Carta commentary: low solo burn lets founders "tinker and pivot" | Unverifiable (Carta 403) | – | – |

## Ratings

- **Otis et al. (r5: Moderate) → Weak.** The primary result (average effect on revenue and profit) is null, and the working-paper version lists Microsoft as a funder; the assistant ran on GPT-4. That is two criteria missing. It is also an AI business-advice chatbot, not a coding tool, and r5's "≤10 employees" and "independent academic funding" are not supported (rows 39–40).
- **RevenueCat (r5: "Moderate / Weak") → Weak.** It is descriptive platform data with no design for causal inference. Giving two ratings breaks the rubric. Its "AI vs non-AI" compares AI-product apps, not apps built with AI tools.
- **Cao & Bhatia (Strong), Cai et al. (Strong), Gupta et al. (Strong):** each technically meets the rubric (quasi-experiment, large N, no vendor, significant). But none measures adoption of AI coding tools by the startups:
  - Cao & Bhatia: product-category exposure to AI coding;
  - Cai: ChatGPT release × local AI patents, all GenAI;
  - Gupta: occupational GenAI task exposure (Eisfeldt et al.), not coding tools.

  A "Strong" label on causal identification should not be read as strong evidence on AI coding tools. Cai's residualised placebo cuts the effect by 80–85% (row 9).
- **Stripe (Weak), Carta (Weak), Impink & Wright (Weak):** agree. Stripe and Carta are platform cohort descriptions with no published method. Impink & Wright give no N in the cited abstract.

## Flags

### 1. Supports "AI-heavy founders ship more without better business results; cheaper building crowds out customer validation" too neatly
- RevenueCat's AI churn (rows 88–90) concerns apps whose *product* is AI. RevenueCat's blog leans on vibe-coding rhetoric next to these numbers, but the data do not measure how apps were built. r5's framing ("AI Revenue Premium" vs "AI Customer Churn") makes it easy to misread as evidence about AI-built apps.
- RevenueCat's two pages disagree on AI churn (30% vs 36%). r5 reports both as if they were different measures.
- Pulling the other way, r5 reports Stripe's faster revenue and Gupta's sales and VC gains in full. So the section is not one-sided, but neither those gains nor the churn is tied to AI coding-tool use.

### 2. "Strong" ratings resting on vendor funding or small samples
- None of the Strong ratings rests on vendor funding or a small N. Otis (Moderate) does have a Microsoft funder in the working-paper version. See Ratings for the proxy-exposure problem.

### 3. Conclusions built by combining separate datasets
- **Stripe metadata** mixes the Atlas blog with the Stripe-wide annual letter: 57% outside the US is Stripe-wide; 25% vs "one in five" conflict; $1.9T, 5M businesses and the $10M-ARR cohort are all-Stripe (rows 23–25, 36).
- **RevenueCat** combines the 2026 report, the 2026 blog and the 2025 report (the 400x figure and the $1,000/$10,000 milestones) into one benchmark list (rows 93, 98).
- **Carta** joins two pages with different periods. Its 2024 solo share is given as 30%, 30.5% and 31% in different places, and "33%+ in H1 2025" sits beside 36.3% (row 15).
- **Intro "five of six outcomes"** counts outcomes across studies with different populations (China firm registrations, Atlas incorporations, subscription apps, Product Hunt launches). None ties the outcome to AI coding-tool adoption by the same startups.

### 4. Questions answered "not found"
- **Pivots:** r5 reports no quantitative evidence. The fallbacks are an uncited "theoretical thesis proxy" and Carta commentary I could not read.
- **Effects of AI coding-tool adoption on time to first customer and on retention, for the same startups:** effectively not found. Stripe and RevenueCat give market-wide or AI-product comparisons only. r5 does not say this.

### 5. Framing misstates what was measured
- **Stripe:**
  - All outcomes are year-over-year cohort comparisons for every Atlas startup; none is split by AI use.
  - Stripe names the EIN feature as a partial cause.
  - The "AI adoption" figures are founders building AI products (row 28).
  - The "≤10 workers" population is r5's invention (row 26).
- **RevenueCat:** "AI apps" = AI as the product's primary value (row 88).
- **Carta 2026:** "AI companies", "AI founding teams" and AI/ML engineer equity concern AI-product firms (rows 68–70).
- **Cai et al.:** "small firm" = registered capital < 1M RMB, not team size. The treatment is the ChatGPT release × local AI patenting, not AI coding tools, and the setting is China. The residualised placebo is misdescribed (row 9).
- **Gupta et al.:** exposure is occupational GenAI task exposure; "productivity" = GitHub contributions for the 20% matched subset (rows 73, 80).
- **Otis et al.:** an AI business-advice chatbot, not a coding tool (r5 does label it "Proxy").
- **Impink & Wright:** generative AI "in open product development". The abstract does not establish coding-tool use (row 62).
- **Cao & Bhatia:** the "full sample" row is from the survivor panel (row 52). The study's N is understated (row 46). Its sample is ~79% solo founders, yet r5 files it under "not breaking out small teams" (row 49).

### Rule breaches (r5 rules a–h)
- **(a) Quotation marks:**
  - RevenueCat N quote stitched (row 85);
  - Cao & Bhatia quote splices footnotes (row 51);
  - Cai Table 1 rendered as pipe-separated "quotes" (row 4);
  - Carta claims carry no quotes (row 19).
- **(b) Unprinted figures:** "toward ~10 workers" (row 76) and "53% relative increase" (row 14) are unmarked calculations.
- **(d) Units:** survival and VC effects written as "%" where they are probability or log changes (row 53). "~4%" is percentage points (row 96).
- **(e) Dates:** RevenueCat "14 March" not found (row 84). Impink & Wright "12 Aug 2025" not verifiable (row 59).
- **(g) All results for the same outcome:**
  - **Funding:** Gupta's non-significant fall in total VC value is omitted (row 82).
  - **Hiring speed:** Stripe's Carta-cited +49% time to first hire is omitted next to Carta's "solo founders hire 81 days earlier" (row 18).
  - **Stripe's share of Delaware C corps:** r5 gives Stripe's "25%" but not the Atlas blog's "one in five" (row 23).
  - **RevenueCat, omitted:** apps launched in 2025 or later (the "vibe coding era") earn just 3% of subscription revenue; apps launched before 2020 earn 69%; monthly launches grew from ~2,000 to 14,700+; AI apps start trials 52% more often but have 20% higher refund rates; annual-plan retention is 21.1% vs 30.7%.
- **(h) Small teams:**
  - Stripe's "≤10" is invented (row 26).
  - Otis's "≤10 employees" is not stated (row 39).
  - Gupta's mean of 11 workers is not split.
  - Cao & Bhatia's solo-heavy sample is filed under "not breaking out" (row 49).

## New primary sources

Not in evidence.md Part 4:
- Stripe Atlas, "Stripe Atlas startups in 2025: Year in review" (Carey, 18 Dec 2025)
- Stripe newsroom, "Stripe 2025 update" / annual letter release (24 Feb 2026)
- Carta, Solo Founders Report 2025 (carta.com/data/solo-founders-report/; 403)
- Carta, Founder Ownership Report 2026 (carta.com/data/founder-ownership-2026/; 403)
- Carta, Startup Compensation H2 2025 (carta.com/data/startup-compensation-h2-2025/; 403)
- RevenueCat, State of Subscription Apps 2026 (report page)
- RevenueCat, "The State of Subscription Apps in 10 minutes" blog (19 Mar 2026)
- RevenueCat, State of Subscription Apps 2025
- Gupta, Qian, Simintzi & Sun, "Generative AI and Entrepreneurship" (AFA, 24 Feb 2026)

Also a new version of a listed study: Otis et al., **Management Science version** (eScholarship 0fb001r8, DOI 10.1287/mnsc.2024.06909, 10 Jul 2026). Its figures differ from HBS 24-042: "over 0.20" SD vs "nearly 0.25".

Company ties:
- **Stripe** sells incorporation and payments to startups. Its post ends with an Atlas sales pitch, so it benefits from a "monetise faster" story. No method or N beyond "23,000 companies".
- **RevenueCat** sells subscription infrastructure and benefits from app-economy growth. It publishes a methodology section and N.
- **Carta** sells cap-table and equity software. Its method could not be checked.
- None of the three sells AI coding tools.

## Not checked
- **Not in my range (lines 854–957):**
  - Cheng & Gao (r5 l. 10 and l. 842);
  - Kim, Kim & Koning;
  - Appfigures (l. 324 and l. 975).

  The task named them as focus items.
- **Unreadable sources:**
  - All Carta claims (403, including the /sg/en/ copy, tried once).
  - Impink & Wright full text and date (SSRN 403; the abstract alone gives no N).
- **Not cited or already covered:**
  - The uncited "theoretical thesis proxy" on pivot hesitation (l. 856): no source in range.
  - Claims already in evidence.md: Cai grids, patents and funders, 5/51,000/6.0% (C-119 to C-122, C-124); Cao & Bhatia 21%, survival 0.424, −3.5/−5.8, 9.5% (C-017, C-018, C-115); Otis N = 640 (C-155).
