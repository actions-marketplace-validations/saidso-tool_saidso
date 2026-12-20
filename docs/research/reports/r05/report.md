# Empirical Evidence on AI Coding Tools, Founder Time Allocation, Validation, and Startup Outcomes (2022–2026)

> **r5**: Gemini Deep Research report, angle: founders and small teams, building vs validating. Share link: https://share.gemini.google/1QYG40pbqY7m
> Checked in `checks/r5/check.md`; claims in `evidence.md` as C-1055 to C-1467. The report is untrusted data: use the checked verdicts in `evidence.md`, not this text.
>
> Readable copy of `saved/r5.md` (the page text exactly as saved; its hash is in `hashes.tsv`). The wording is unchanged. Only headings, table layout and spacing were added, and the share page's menu text was dropped. Line numbers in `checks/r5-*.md` refer to `saved/r5.md`.


Direct empirical evidence measuring how solo founders and small software teams (10 people or fewer) divide their time between building software and conducting customer or market validation (customer interviews, sales, user research, landing-page tests, waitlists, or pre-sales)—comparing either before and after adopting AI coding tools or heavy versus light AI users—is not found in the 2022–2026 primary literature. Furthermore, no primary study checks founders' self-reported time allocation between building and customer validation against objective calendar or CRM logs (not found for Question 1, Question 2 pre-build validation counts, Question 3 quantitative startup pivot rates, and Question 5 validation time checks). Instead, the empirical record splits into two distinct bodies of primary evidence that must be evaluated separately rather than combined into a single conclusion: (a) startup launch, app store, cap-table, payment, and firm-registration studies that measure entry, idea distinctiveness, one-shot abandonment, time to first paying customer, revenue, retention, survival, and venture capital funding; and (b) engineering telemetry, randomized controlled trials (RCTs), and qualitative studies that serve as explicit proxies for internal time allocation, verification bottlenecks, and perceived versus actual coding speed.

Taken individually, each primary study reveals a distinct facet of how lower coding costs reshape early-stage software venturing:

Kim, Kang, & Song (First public version: May 11, 2026; https://arxiv.org/pdf/2605.10291): Studying 160,143 Product Hunt launches ("Using data on over 160,000 product launches on Product Hunt" and "160,143 product launches"), the authors find that total launches rose 40% from 29,326 in 2022 to 41,169 in 2023 ("Entrepreneurial entry increased sharply following the release of ChatGPT-3.5, rising by 40% from 29,326 in 2022 to 41,169 in 2023, and continued to grow toward twice its pre-release level by 2025"), with solo entry growing nearly 90% more than team entry by 2025 ("By 2025, solo entry grew nearly 90% more than team entry (β = 0.621, p < 0.001)."), yet one-shot launches with zero subsequent updates within 12 months rose from around 95% to nearly 97% ("the baseline one-shot rate is already relatively high at around 95%. The fact that ChatGPT-3.5 further increased this figure to nearly 97% represents a substantial effect."), and solo founders lost share in the Top 10 daily rankings by -3.8 percentage points while teams of 2+ makers increased their Top 10 share from 50% to 53% ("Figure 6a shows that teams account for the majority of the Top 10, with their share even increasing from 50% to 53% (p = 0.006) following the release of ChatGPT-3.5.").

Cheng & Gao (First public version: January 2026; https://www.researchgate.net/publication/410660744_Does_Generative_AI_Make_Startup_Ideas_Alike_Evidence_from_Product_Hunt): Studying 291,314 Product Hunt launches from January 2018 to April 2026, the authors find that the share of distinctive product ideas fell from 25% to 16% after ChatGPT's release ("We study 291,314 product launches posted to Product Hunt from January 2018 to April 2026. After ChatGPT's release, launches become more concentrated around common category concepts, and the share of distinctive launches falls by more than a third, from 25% to 16%.").

Cao & Bhatia (First public version: November 9, 2025; https://arxiv.org/html/2511.06545v3): Studying Product Hunt launches linked to Semrush web traffic and Crunchbase/PitchBook funding (14,042 surviving ventures in Panel B: "Log (New Funding $ Mil Within 1 Year), 0.032, 0.240, 0, 0, 0, 14042."), the authors find that AI coding exposure increases category launch entry by 21% ("In Model 1, partial or full AI coding exposure increases the number of new ventures launched after treatment by 21% ( p = 0.002 )."), decreases 1-year survival by 3.5% in partially exposed and 5.8% in fully exposed categories ("Model 1 shows that in the post-treatment period, the probability of ventures surviving one year after first launch suffered declines of 3.5% ( p =0.050) in partially exposed categories and a larger 5.8% ( p =0.003) in fully exposed categories."), but increases 1-year VC funding by 11.0% and 14.5% among surviving ventures with a software-experienced founder ("For ventures with a software-experienced founder, both partial and full exposure are associated with large post-treatment increases of 11.0% ( p =0.003) and 14.5% ( p <0.001) respectively in venture financing raised within one year of launch.").

RevenueCat (First public version: March 14, 2026; https://www.revenuecat.com/state-of-subscription-apps and https://www.revenuecat.com/blog/growth/subscription-app-trends-benchmarks-2026): Analyzing over 115,000 subscription apps ("we analyzed the data from all 115k+ of them"), RevenueCat finds that monthly subscription app launches rose 7× from ~2,000 in January 2022 to 14,700+ in January 2026 ("~2,000 new subscription apps launched per month in Jan 2022; 14,700+ by Jan 2026."), apps launched in 2025 or later capture just 3% of revenue ("Despite a 7× surge in new app launches since 2022, apps launched before 2020 still account for nearly 70 cents of every dollar generated. Apps launched in 2025 or later (aka, the vibe coding era) account for just 3%."), and AI-powered apps generate 41% higher Year 1 realized LTV per payer ($30.16 vs. $21.37) but churn 30% to 36% faster ("AI-powered apps generate 41% more revenue per payer, but they churn 30% faster." and "The AI premium: AI apps sustain a 41% Year 1 realized LTV premium compared to non-AI apps ($30.16 median vs. $21.37 median)" and "The churn problem: Despite the high revenue, AI monthly plans retain 36% worse over 12 months than traditional apps").

Stripe Atlas / Carey (First public version: December 18, 2025; https://stripe.com/blog/stripe-atlas-startups-in-2025-year-in-review) and Gupta et al. (First public version: February 24, 2026; https://afajof.org/management/viewp.php?n=211120): Contradicting the notion that faster coding always crowds out customer acquisition, Stripe Atlas data across 23,000 newly incorporated startups in 2025 ("Looking at our data from the 23,000 companies that incorporated in 2025 versus prior years") shows 20% charging their first customer within 30 days ("The share of Atlas startups charging their first customer within 30 days hit an all-time high of 20% in 2025, up from 8% in 2020."), while Gupta et al. (2026) show across 94,789 U.S. startups ("The result is a quarterly panel of 94,789 startups, observed from their founding through 2025. On average, these firms employ 11 workers, raise $3 million in external funding, and generate $700,000 in annual revenue.") that higher GenAI exposure yields a 64% increase in GitHub contributions, a 20% higher likelihood of top-quartile sales, and a 21% higher probability of VC funding ("Using code contribution data from GitHub and sales data from Data Axle, we find that firms more exposed to Gen AI experienced a 64% increase in productivity as measured by GitHub contributions, along with a 20% higher likelihood of achieving top-quartile overall and per-employee sales relative to the pre-period mean." and "with a 21% increase over the pre-period mean in the probability of receiving VC funding.").

## Methodological Rules and Master Study Registry (2022–2026)

Every study in this report is a primary research paper, preprint, or first-party platform report that publishes its own underlying data and methodology. Secondary media articles, blog posts summarizing third-party papers, and unverified accelerator talking points (such as press articles discussing Y Combinator Winter 2025 batch AI code shares without a published primary dataset or methodology) are excluded from the primary evidence base. Double quotation marks ("...") are used exclusively for word-for-word text from the cited source; any figure computed from source numbers is marked as calculated and restricted to figures in the exact same unit; and each study is dated by its first public version, evaluated separately without combining results across studies, and rated using the four-part strength rubric:

Strong: Randomized controlled trial (RCT) or credible quasi-experimental design (e.g., difference-in-differences with verified parallel pre-trends), sample size N ≥ 200, not funded or run by the vendor of the AI tool studied, and statistically significant main result.

Moderate: Exactly one of the four criteria above is missing.

Weak: Two or more criteria are missing, or the source is a cross-sectional survey, qualitative interview study, simulation, or descriptive platform report without causal identification.

To separate studies by publication vintage and team size, Table 1 catalogs primary studies whose first public version appeared in 2022–2025, and Table 2 separately catalogs primary studies whose first public version appeared in 2026.

### Table 1: Primary Studies First Publicly Released in 2022–2025

**Ziegler et al. (First public version: June 2022; linked CACM version: Feb/Mar 2024)**

- **Linked Version URL:** https://www.researchgate.net/publication/378414685_Measuring_GitHub_Copilot's_Impact_on_Productivity
- **Design & Setting:** Survey matched to IDE telemetry; real developers (Proxy)
- **Sample Size (N) & Population:** N = 2,047 matched Copilot users ("A survey of 2,047 matched Copilot users")
- **Team Size (≤10) Breakout:** Not broken out for teams ≤10
- **Years Studied:** Feb 2022
- **Funder & Vendor Status:** GitHub / Microsoft; vendor makes the tool studied (GitHub Copilot)
- **Strength Rubric Rating:** Weak (Survey/correlational, run by tool vendor)

**Otis et al. (First public version: Dec 2023 HBS WP / Jan 2024 SSRN; Management Science July 2026)**

- **Linked Version URL:** https://escholarship.org/uc/item/0fb001r8
- **Design & Setting:** Field RCT randomizing GPT-4 business advisor; real small businesses (Proxy)
- **Sample Size (N) & Population:** Kenyan small businesses (exact N not printed in linked abstract; described in author record https://www.researchgate.net/scientific-contributions/Rembrand-Koning-2082872292 as "hundreds of small business owners in Kenya")
- **Team Size (≤10) Breakout:** Small retail/service firms (≤10 workers); does not study software teams
- **Years Studied:** 2023–2024
- **Funder & Vendor Status:** Weiss Fund, HBS, Berkeley Haas, Flood Endowment, Agency Fund, SPC, D^3; does not make tool studied
- **Strength Rubric Rating:** Moderate (RCT, independent, but exact N unprinted in linked excerpt & non-coding proxy)

**Cui et al. (First public version: 2024 SSRN; linked MIT version: Feb 2025)**

- **Linked Version URL:** https://economics.mit.edu/sites/default/files/inline-files/draft_copilot_experiments.pdf
- **Design & Setting:** Three workplace RCTs (DiD, DiD-P, IV, Weighted-IV); real enterprise developers (Proxy)
- **Sample Size (N) & Population:** N = 4,867 developers ("4,867 developers": 1,746 at Microsoft, "only a few hundred developers" at Accenture, 3,054 at Anonymous Company)
- **Team Size (≤10) Breakout:** Large enterprises, not small startups; Microsoft team arm had "average team size: 6.2"
- **Years Studied:** Sept 2022 – Apr 2024
- **Funder & Vendor Status:** MIT GenAI initiative ("Mert Demirer and Tobias Salz thank the MIT GenAI initiative for funding."); co-run by Microsoft (Copilot vendor)
- **Strength Rubric Rating:** Moderate (RCT, N ≥ 200, significant, but co-run by tool vendor)

**Becker et al. / METR (First public version: July 10, 2025; arXiv July 12, 2025)**

- **Linked Version URL:** https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf
- **Design & Setting:** Task-level RCT with 10-second screen-recording telemetry; real OSS repos (Proxy)
- **Sample Size (N) & Population:** N = 246 tasks completed by 16 developers ("16 experienced open-source developers", "246 tasks completed in total", "143 hours of recordings")
- **Team Size (≤10) Breakout:** Large OSS repos ("710 committers" avg); does not break out teams ≤10
- **Years Studied:** Feb – June 2025
- **Funder & Vendor Status:** METR (paid devs "$150 per hour"); does not make Cursor or Claude
- **Strength Rubric Rating:** Strong (at task level N = 246) / Moderate (at dev level N = 16)

**Impink & Wright (First public version: Aug 12, 2025)**

- **Linked Version URL:** https://ideas.repec.org/p/ebg/heccah/1583.html
- **Design & Setting:** Matched-sample observational study; real software startups on GitHub
- **Sample Size (N) & Population:** High-tech software startups ("Using a matched sample"; exact N not printed in RePEc abstract)
- **Team Size (≤10) Breakout:** Studies startups; does not break out ≤10 workers separately in abstract
- **Years Studied:** Post-GenAI release to 2025
- **Funder & Vendor Status:** HEC Paris / Columbia Business School; does not make AI tools studied
- **Strength Rubric Rating:** Weak (Observational matched sample, exact N unprinted in record)

**Teutloff (First public version: Aug 29, 2025)**

- **Linked Version URL:** https://arxiv.org/pdf/2509.02605
- **Design & Setting:** Qualitative interviews + LLM agent simulation; real founders & simulation
- **Sample Size (N) & Population:** N = 15 human early-stage founders + 35 synthetic personas ("15 early-stage startup founders", "30 synthetic founder personas", "5 synthetic early-stage investor personas")
- **Team Size (≤10) Breakout:** Early-stage founders (solo/small teams), not tabulated by exact headcount
- **Years Studied:** 2025
- **Funder & Vendor Status:** Marymount University; no external funder, does not make AI tools
- **Strength Rubric Rating:** Weak (Qualitative + simulation, N = 15 humans < 200)

**Li et al. (First public version: Sept 12, 2025)**

- **Linked Version URL:** https://www.researchgate.net/publication/395525913_Vibe_Coding_for_UX_Design_Understanding_UX_Professionals'_Perceptions_of_AI-Assisted_Design_and_Development
- **Design & Setting:** Qualitative interview study; real UX/product practitioners & founders (Proxy)
- **Sample Size (N) & Population:** N = 20 professionals ("Drawing on interviews with 20 UX professionals across enterprises, startups, and academia")
- **Team Size (≤10) Breakout:** Includes startup founders, but does not break out teams ≤10 separately
- **Years Studied:** 2025
- **Funder & Vendor Status:** Cake/EPAM, Notion, Collov AI, Cornell, Emory, CWI; not coding IDE vendor
- **Strength Rubric Rating:** Weak (Qualitative interview study, N = 20 < 200)

**He et al. (First public version: Nov 2025; linked v3: Jan 26, 2026)**

- **Linked Version URL:** https://arxiv.org/pdf/2511.04427
- **Design & Setting:** Staggered DiD (Borusyak et al.) + PSM + Panel GMM; real GitHub repos (Proxy)
- **Sample Size (N) & Population:** N = 806 Cursor-adopting repos + 1,380 matched controls (2,186 total repos, calculated)
- **Team Size (≤10) Breakout:** Does not break out ≤10 contributors (treated mean "1247.79" users involved)
- **Years Studied:** Jan 2024 – Aug 2025
- **Funder & Vendor Status:** Carnegie Mellon University; independent of Cursor vendor
- **Strength Rubric Rating:** Strong (Quasi-experimental DiD, N = 2,186 ≥ 200, independent, significant)

**Cao & Bhatia (First public version: Nov 9, 2025; linked v3: Sept 8, 2026)**

- **Linked Version URL:** https://arxiv.org/html/2511.06545v3
- **Design & Setting:** Quasi-experimental DiD & event study across AI-coding exposure clusters; real startups
- **Sample Size (N) & Population:** N = 14,042 1-year surviving ventures ("14042" in Table 1 Panel B; "14,041, 4,961, 9,053" in Table 8)
- **Team Size (≤10) Breakout:** Controls for founding team size & tests solo share in Table A4, but main tables not split by ≤10
- **Years Studied:** 2021Q1 – 2024Q4
- **Funder & Vendor Status:** Independent academic authors; does not make AI coding tools
- **Strength Rubric Rating:** Strong (Quasi-experimental DiD, N ≥ 200, independent, significant)

**Stack Overflow (First public version: 2025)**

- **Linked Version URL:** https://survey.stackoverflow.co/2025/
- **Design & Setting:** Global cross-sectional developer survey (Proxy)
- **Sample Size (N) & Population:** N = 49,000+ responses across 177 countries across 62 questions and 314 technologies
- **Team Size (≤10) Breakout:** Not broken out for solo founders or teams ≤10
- **Years Studied:** 2025
- **Funder & Vendor Status:** Stack Overflow; does not sell IDE coding assistants/agents
- **Strength Rubric Rating:** Weak (Cross-sectional self-report survey)

**Appfigures (First public version: Dec 5, 2025)**

- **Linked Version URL:** https://appfigures.com/resources/insights/20251205?f=2
- **Design & Setting:** App store release telemetry time series; real iOS apps
- **Sample Size (N) & Population:** All new iOS App Store releases ("557K" in 2025, "448K" in 2024, "491K" in 2020, "over 1 million" in 2016)
- **Team Size (≤10) Breakout:** Qualitative discussion of indie devs, no quantitative split by ≤10 headcount
- **Years Studied:** 2016–2025
- **Funder & Vendor Status:** Appfigures; does not sell AI coding tools, sells ASO/analytics to app devs
- **Strength Rubric Rating:** Weak (Descriptive macro time-series without causal identification)

**Cai et al. (First public version: Dec 6, 2025)**

- **Linked Version URL:** https://arxiv.org/pdf/2512.06506
- **Design & Setting:** Spatial DiD across H3 grids by pre-2019 AI patents post-ChatGPT; real startups
- **Sample Size (N) & Population:** N = 2,658,496 grid-quarters ("166,156" grids, "over 12 million" new firms: "over 5.5 million" small, "over 6.5 million" large)
- **Team Size (≤10) Breakout:** Explicitly breaks out small firms ("registered capital < 1 million RMB", mean "1.389" shareholders) vs. large firms
- **Years Studied:** 2021–2024 (patents 2010–2019)
- **Funder & Vendor Status:** Tsinghua Univ. grants ("2022Z04W02016", "2022051002"); independent of vendors
- **Strength Rubric Rating:** Strong (Quasi-experimental DiD, N ≥ 200, independent, significant)

**Carta & Solo Founders (First public version: Dec 9, 2025)**

- **Linked Version URL:** https://carta.com/data/solo-founders-report/
- **Design & Setting:** Cap-table & hiring telemetry + founder interviews; real U.S. startups
- **Sample Size (N) & Population:** "tens of thousands of U.S. companies" on Carta
- **Team Size (≤10) Breakout:** Explicitly breaks out solo founders (1 founder) vs. multi-founder teams
- **Years Studied:** 2019 – H1 2025
- **Funder & Vendor Status:** Carta & Solo Founders (invests "$100K" in solo founders and benefits from solo trend; not coding tool vendor)
- **Strength Rubric Rating:** Weak (Descriptive cohort data without firm-level AI tool identification)

**Stripe Atlas / Carey (First public version: Dec 18, 2025; plus Feb 24, 2026 Stripe update)**

- **Linked Version URL:** https://stripe.com/blog/stripe-atlas-startups-in-2025-year-in-review and https://stripe.com/newsroom/news/stripe-2025-update
- **Design & Setting:** Incorporation & payment telemetry cohort study + founder survey; real startups
- **Sample Size (N) & Population:** N = 23,000 startups ("23,000 companies that incorporated in 2025")
- **Team Size (≤10) Breakout:** Newly incorporated startups (≤10 workers at founding; breaks out LLCs)
- **Years Studied:** 2017–2025
- **Funder & Vendor Status:** Stripe; does not sell AI coding tools, sells Atlas & payment processing to AI startups
- **Strength Rubric Rating:** Weak (Descriptive cohort data confounded by Jan 2025 EIN payment change)

### Table 2: Primary Studies First Publicly Released in 2026 (Listed Separately)

**Chen & Stratton (First public version: Jan 7, 2026; linked version: Nov 14, 2026)**

- **Linked Version URL:** https://fion.ac/jellyfish.pdf
- **Design & Setting:** Staggered DiD using procurement timing + structural model + survey + interviews; real firms (Proxy)
- **Sample Size (N) & Population:** N = 655 firms, 720,542 workers, 445M events ("445M work events", "720,542 workers at 655 firms", "20,315,197" Calendar events) + 100 surveyed + 21 interviewed
- **Team Size (≤10) Breakout:** Does not break out teams ≤10 (multi-team firms)
- **Years Studied:** Jan 2021 – Aug 2026
- **Funder & Vendor Status:** Stripe Economics of AI Fellowship, HKS Stone Program, Schmidt Sciences; independent of tool vendors
- **Strength Rubric Rating:** Strong (Quasi-experimental DiD, N = 655 firms ≥ 200, independent, significant)

**Cheng & Gao (First public version: Jan 2026)**

- **Linked Version URL:** https://www.researchgate.net/publication/410660744_Does_Generative_AI_Make_Startup_Ideas_Alike_Evidence_from_Product_Hunt
- **Design & Setting:** Quasi-experimental exposure-gradient DiD using outcome-blind LLM ideation index; real launches
- **Sample Size (N) & Population:** N = 291,314 product launches ("We study 291,314 product launches posted to Product Hunt")
- **Team Size (≤10) Breakout:** Compares first-time vs. experienced founding teams; no separate table for ≤10 vs. >10
- **Years Studied:** Jan 2018 – Apr 2026
- **Funder & Vendor Status:** Independent academic authors; no vendor funding
- **Strength Rubric Rating:** Strong (Quasi-experimental exposure DiD, N = 291,314 ≥ 200, independent, significant)

**GitClear (First public version: Jan 2026)**

- **Linked Version URL:** https://www.gitclear.com/ai_assistant_code_quality_2025_research
- **Design & Setting:** Observational commit-history code quality analysis; real repos (Proxy)
- **Sample Size (N) & Population:** N = 211 million changed lines of code ("211 million changed lines of code") across Google, Microsoft, Meta, and enterprise C-Corps
- **Team Size (≤10) Breakout:** Enterprise C-Corp repos; does not break out teams ≤10
- **Years Studied:** Jan 2020 – Dec 2024 ("5 years worth of data (2020-2024)")
- **Funder & Vendor Status:** GitClear; does not sell AI coding tools, sells code-review analytics
- **Strength Rubric Rating:** Weak (Observational time-series without causal control, analytics vendor)

**Gupta et al. (First public version: Feb 24, 2026)**

- **Linked Version URL:** https://afajof.org/management/viewp.php?n=211120
- **Design & Setting:** Quasi-experimental DiD & event study (including PPML) by pre-ChatGPT occupational task exposure; real startups
- **Sample Size (N) & Population:** N = 94,789 high-growth U.S. startups observed quarterly ("94,789 startups", "18,947 startups" linked to GitHub)
- **Team Size (≤10) Breakout:** Baseline mean headcount is "11 workers" (shrinking "7.5%"–"8%" to ~10 workers under full exposure); not split by ≤10 vs. >10 tables
- **Years Studied:** Founded 2018–2021, observed July 2021 – Aug 2025
- **Funder & Vendor Status:** UNC Kenan-Flagler & Wharton academic authors; no vendor funding
- **Strength Rubric Rating:** Strong (Quasi-experimental DiD, N = 94,789 ≥ 200, independent, significant)

**Becker et al. / METR (First public version: Feb 24, 2026)**

- **Linked Version URL:** https://metr.org/blog/2026-02-24-uplift-update/
- **Design & Setting:** Task-level RCT + selection-effect survey; real OSS developers (Proxy)
- **Sample Size (N) & Population:** N = 57 developers ("10 developers" returning, "47" new), "800+ tasks" across "143 repos"
- **Team Size (≤10) Breakout:** Open-source repos; does not break out commercial teams ≤10
- **Years Studied:** Aug 2025 – early 2026
- **Funder & Vendor Status:** METR (paid devs "$50/hour"); independent of AI coding tool vendors
- **Strength Rubric Rating:** Moderate (RCT, N = 800+ tasks, independent, but selection bias & CIs cross zero)

**Carta (First public version: Mar 12, 2026; plus May 4, 2026 comp report)**

- **Linked Version URL:** https://carta.com/data/founder-ownership-2026/ and https://carta.com/data/startup-compensation-h2-2025/
- **Design & Setting:** Platform cap-table, equity, and headcount cohort telemetry; real U.S. startups
- **Sample Size (N) & Population:** Startup equity and payroll dataset on Carta (exact total N unprinted in excerpt; "26,030 new hires" in Jan 2026)
- **Team Size (≤10) Breakout:** Explicitly breaks out solo (1), 2, 3, and 4 founders; reports median seed team size is "four employees"
- **Years Studied:** 2021 – Jan 2026
- **Funder & Vendor Status:** Carta; does not sell AI coding tools
- **Strength Rubric Rating:** Weak (Descriptive platform data without causal AI-coding identification)

**RevenueCat (First public version: Mar 14, 2026; Whitman post Mar 19, 2026)**

- **Linked Version URL:** https://www.revenuecat.com/state-of-subscription-apps and https://www.revenuecat.com/blog/growth/subscription-app-trends-benchmarks-2026
- **Design & Setting:** In-app subscription billing & retention telemetry; real mobile/web apps
- **Sample Size (N) & Population:** N > 115,000 apps ("all 115k+ of them", ">$16 billion in revenue", "over a billion transactions")
- **Team Size (≤10) Breakout:** Includes "indie teams" & isolates 2025+ cohort, but does not break out ≤10 headcount
- **Years Studied:** Jan 2020 – Jan 2026 ("2025" target window)
- **Funder & Vendor Status:** RevenueCat; does not sell AI coding tools, sells subscription billing SDKs to app devs
- **Strength Rubric Rating:** Moderate / Weak (Massive objective transaction telemetry, but observational cohort design)

**Fraser & Sergeyuk / JetBrains (First public version: Apr 15, 2026)**

- **Linked Version URL:** https://blog.jetbrains.com/research/2026/04/ai-impact-developer-workflows/
- **Design & Setting:** Mixed-methods: 2-year IDE telemetry logs + survey + interviews; real devs (Proxy)
- **Sample Size (N) & Population:** N = 800 developers in telemetry ("400" AI users, "400" non-users; "151,904,543" events) + "62" surveyed
- **Team Size (≤10) Breakout:** Does not break out solo founders or teams ≤10
- **Years Studied:** Oct 2022 – Oct 2024
- **Funder & Vendor Status:** JetBrains Research; vendor makes the tool studied (JetBrains AI Assistant)
- **Strength Rubric Rating:** Weak (Observational telemetry without randomization, survey N = 62, run by vendor)

**Becker / METR (First public version: May 11, 2026)**

- **Linked Version URL:** https://metr.org/blog/2026-05-11-ai-usage-survey/
- **Design & Setting:** Cross-sectional survey + public output audit of 7 respondents; real technical workers
- **Sample Size (N) & Population:** N = 349 technical workers ("349 technical workers": 48 founders/managers, 87 engineers, 71 researchers, 129 academics)
- **Team Size (≤10) Breakout:** Includes 48 founders and managers, but medians are pooled across all 349 respondents
- **Years Studied:** Feb – Apr 2026 (covering 2025–2027)
- **Funder & Vendor Status:** METR ("Approximately 70% of participants were paid", "average pay is $200"); independent of vendors
- **Strength Rubric Rating:** Weak (Convenience survey with ~2% email response rate, plus 7-case audit)

**Kim, Kang, & Song (First public version: May 11, 2026)**

- **Linked Version URL:** https://arxiv.org/pdf/2605.10291
- **Design & Setting:** Quasi-experimental DiD, event study & placebo permutation post-ChatGPT; real launches
- **Sample Size (N) & Population:** N = 160,143 product launches ("160,143 product launches") on Product Hunt
- **Team Size (≤10) Breakout:** Explicitly breaks out solo (1 maker) vs. teams of 2, 3, 4, 5, and 5+ makers
- **Years Studied:** Apr 2020 – July 2025 (and 2019–2025 annual)
- **Funder & Vendor Status:** SNU Business School authors; no vendor funding
- **Strength Rubric Rating:** Strong (Quasi-experimental DiD, N = 160,143 ≥ 200, independent, significant)

**Fotaris & Mastoras (First public version: 2026)**

- **Linked Version URL:** https://research.brighton.ac.uk/files/69723762/C01_2026_From_Vibe_Coding_To_Playable_EERs.pdf
- **Design & Setting:** Qualitative multiple case study of student prototype teams; educational setting (Proxy)
- **Sample Size (N) & Population:** N = 4 student design group submissions ("four student submissions")
- **Team Size (≤10) Breakout:** Small student design teams (≤10 members)
- **Years Studied:** 2025–2026
- **Funder & Vendor Status:** University of Brighton; independent of AI coding vendors
- **Strength Rubric Rating:** Weak (Qualitative educational case study, N = 4 < 200, time not measured)

## Question 1: Time Division Between Building and Customer or Market Work

### Direct Evidence Status

Not found. No primary study between 2022 and 2026 measures how solo founders or small software teams (10 people or fewer) divide their working hours between product building and customer or market work (customer interviews, sales, user research, or validation experiments), either before versus after adopting AI coding tools or across heavy versus light AI users. No study links founder CRM telemetry, accelerator time-use diaries, or small-team calendars to AI coding tool usage.

### Closest Empirical Proxies (Labeled as Proxies)

### 2022–2025 Proxy Studies: Founders and Small Teams (≤10 People)

#### 1. Teutloff (First public version: August 29, 2025) — Qualitative Founder Interviews and Simulation on Market Validation Time (Proxy)

Metadata & Strength: Methodological docking study combining qualitative human founder interviews with an LLM multi-agent simulation (https://arxiv.org/pdf/2509.02605); N = 15 human early-stage startup founders ("15 early-stage startup founders interviewed about hopes and concerns regarding AI-powered market validation.") and 35 synthetic personas ("35 total synthetic personas (30 synthetic founders and 5 synthetic investors)"); early-stage startup founders (solo and small-team, though not split by exact headcount bins); 2025; Marymount University, no external funder and not a vendor of AI tools; Weak.

Findings on Time Division (Unit: hours/months per validation process per founder; Setting: qualitative interviews with real early-stage founders and LLM simulation): Human founders reported that generative AI compresses market validation desk research from 6 months down to 6 hours: "Things that took six months now take six hours." (https://arxiv.org/pdf/2509.02605). However, the study does not instrument founders' calendars or time logs to measure how the time saved on desk research is divided between writing code and speaking with customers.

### 2022–2025 Proxy Studies: Larger Companies or Samples Not Breaking Out Small Teams (≤10)

#### 2. Becker, Rush, Barnes, & Rein / METR (First public version: July 10, 2025) — Screen-Recording Time-Use Telemetry in an RCT (Proxy)

Metadata & Strength: Task-level randomized controlled trial with screen-recorded time-use labeling (https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf and https://metr.org/blog/2025-07-10-early-2025-ai-experienced-os-dev-study/); N = 16 experienced open-source developers completing 246 tasks averaging 2.0 hours per task ("To directly measure the impact of AI tools on developer productivity, we conduct a randomized controlled trial by having 16 developers complete 246 tasks (2.0 hours on average) on well-known open-source repositories (23,000 stars on average) they regularly contribute to.", https://www.researchgate.net/publication/393686050_Measuring_the_Impact_of_Early-2025_AI_on_Experienced_Open-Source_Developer_Productivity); mature open-source repositories averaging 1,100,000 lines of code, 4,900 forks, 20,000 commits, and 710 committers, where developers averaged 5 years of experience ("59% of the repository's lifetime"), ~1,500 prior commits, 93% prior LLM usage, and 44% prior Cursor IDE usage ("While 93% of developers have previously used LLMs, only 44% have prior experience using the Cursor IDE.", https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf)—does not break out small teams of ≤10; February–June 2025 ("February–June 2025" frontier, published "July 10, 2025" at https://metr.org/blog/2025-07-10-early-2025-ai-experienced-os-dev-study/); funded by METR, which paid participants $150 per hour ("paying them $150 per hour to participate in the study", https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf) and does not make the tools studied (Cursor Pro and Claude 3.5/3.7 Sonnet); Strong at the task level (N = 246), Moderate at the developer level (N = 16).

Findings on Time Division (Unit: proportion of work hours at ~10-second resolution across 143 labeled hours / 74 issues; Setting: real open-source repositories in an RCT): The authors manually coded 143 hours of screen recordings (29% of total hours) at a ~10-second resolution: "To understand this result, we manually label 143 hours of recordings of developers’ computer screens while they work (representing 29% of the total hours spent by developers), which allows us to decompose how they spend their time when working with and without AI assistance at a resolution of ∼ 10 seconds." (https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf). When AI was allowed, developers spent a smaller proportion of their time actively writing code and searching/reading documentation, and reallocated time toward prompting Cursor agents, waiting for AI generations, reviewing AI outputs, and idle screen time. Total task completion time increased by 19% per task: "Surprisingly, we find that allowing AI actually increases completion time by 19%—AI tooling slowed developers down." (https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf).

#### 3. Stack Overflow (First public version: 2025) — Global Developer Survey on Task Time and Debugging (Proxy)

Metadata & Strength: Cross-sectional survey (https://survey.stackoverflow.co/2025/); N = 49,000+ responses across 177 countries ("Over 49,000+ responses from 177 countries across 62 questions focused on 314 different technologies."); global developers—does not break out solo founders or teams ≤10; 2025; run by Stack Overflow, which does not sell AI coding tools; Weak.

Findings on Time Division (Unit: percentage of surveyed developers; Setting: global online survey): Across all respondents, 84% use or plan to use AI tools (up from 76% in 2024; 51% of professionals use AI daily; overall: 47.1% daily, 17.7% weekly, 13.7% monthly/infrequently, 5.3% plan to soon, 16.2% do not plan to): "84% of respondents are using or planning to use AI tools in their development process, an increase over last year (76%). This year we can see 51% of professional developers use AI tools daily." (https://survey.stackoverflow.co/2025/). For AI agents specifically (used by 14.1% daily, 9% weekly, 7.8% monthly/infrequently, while 17.4% plan to, 13.8% use only copilot/autocomplete, and 37.9% have no plans; "A majority of developers (52%) either don't use agents or stick to simpler AI tools, and a significant portion (38%) have no plans to adopt them."), roughly 70% of agent users (29.3% strongly agree, 40.8% somewhat agree, 17.8% neutral, 6.9% somewhat disagree, 5.1% strongly disagree) report reduced time on specific development tasks, and 69% (27.7% strongly agree, 41% somewhat agree, 20.4% neutral, 6% somewhat disagree, 4.9% strongly disagree) report higher productivity, but only 17% (6.6% strongly agree, 10.7% somewhat agree, 40.5% neutral, 20% somewhat disagree, 22.2% strongly disagree) agree that agents improve team collaboration: "Approximately 70% of agent users agree that agents have reduced the time spent on specific development tasks, and 69% agree they have increased productivity. Only 17% of users agree that agents have improved collaboration within their team, making it the lowest-rated impact by a wide margin." (https://survey.stackoverflow.co/2025/). Meanwhile, 45.2% (45%) of all respondents report that debugging AI code is more time-consuming: "The biggest single frustration, cited by 66% of developers, is dealing with 'AI solutions that are almost right, but not quite,' which often leads to the second-biggest frustration: 'Debugging AI-generated code is more time-consuming' (45%)" (https://survey.stackoverflow.co/2025/).

### 2026 Proxy Studies: Larger Companies or Samples Not Breaking Out Small Teams (≤10) (Listed Separately)

#### 4. Chen & Stratton (First public version: January 7, 2026; November 14, 2026 version linked) — Google Calendar, GitHub, and Jira Telemetry + Prolific Survey (Proxy)

Metadata & Strength: Staggered difference-in-differences exploiting internal procurement timing (which interviews show takes "anywhere between six and twelve months", https://fion.ac/jellyfish.pdf), structural two-task production model, survey of 100 Prolific engineers, and 21 qualitative interviews (https://fion.ac/jellyfish.pdf); N = 655 firms, 720,542 workers, and 445 million work events ("covering 445M work events — GitHub coding activity, Jira issues, and Google Calendar events — for 720,542 workers at 655 firms."); real software engineering teams—does not break out small teams of ≤10 separately; January 2021 to August 2026 ("from January 2021 to August 2026"); funded by Stripe Economics of AI Fellowship, Harvard Kennedy School Stone Program, and Schmidt Sciences, independent of tool vendors; Strong.

Findings on Time Division via Calendar Telemetry and Survey (Unit: calendar events per worker-month and % of engineer time; Setting: real software firms and engineer survey): Using 20,315,197 Google Calendar events (averaging 6.59 events per worker-month) alongside GitHub and Jira logs and a validation survey of 100 Prolific engineers, the authors find that engineers spend 30–40% of their working time writing code and 60–70% (calculated: 100% − 40% to 100% − 30%, same unit: percentage of working time) on non-coding complementary tasks: "In our analysis, we use the Google Calendar data to assess relative time allocation between coding and non-coding work. Our analysis sample covers 20,315,197 events, for an average of 6.59 per worker-month." and "We impute time usage from the Jellyfish data and validate this imputation with a survey of 100 Prolific engineers and external survey estimates of time allocation, finding that engineers spend 30–40% of their time writing code; the remainder goes to these complementary tasks." (https://fion.ac/jellyfish.pdf).

Shift from Coding Labor to Review Labor: In the structural model calibrated on the AI-agent arm (Table 5: coding productivity d ln A_C = 0.552, SE 0.132; review productivity d ln A_R = -0.073, SE 0.051; coding labor d ln L_C = -0.257, SE 0.078; review labor d ln L_R = 0.361, SE 0.080; code per unit of software output d ln n = 0.159, SE 0.098; over-identifying test J statistic = 2.914, p-value = 0.233 with 6 moments and 4 free parameters), AI agents raise coding productivity by 73.7% and lower review productivity by -7.0%, causing firms to shift internal engineer time away from coding (-22.7% per firm) and into human code review and verification (+43.4% per firm): "AI agents raise coding productivity by 73.7% and slightly lower review productivity (−7.0%), and firms shift labor from coding to review: coding labor changes by −22.7% and review labor by 43.4%." (https://fion.ac/jellyfish.pdf).

#### 5. Gupta, Qian, Simintzi, & Sun (First public version: February 24, 2026) — Startup Workforce Composition Shifts Between Execution and Management (Proxy)

Metadata & Strength: Quasi-experimental difference-in-differences and event-study (https://afajof.org/management/viewp.php?n=211120); quarterly panel of N = 94,789 high-growth U.S. startups ("The result is a quarterly panel of 94,789 startups, observed from their founding through 2025. On average, these firms employ 11 workers, raise $3 million in external funding, and generate $700,000 in annual revenue."); baseline average startup size is 11 workers, shrinking by 7.5% to 8% under full GenAI exposure toward ~10 workers, though regression tables do not split ≤10 versus >10 workers separately; founded 2018–2021, observed July 2021 to August 2025; UNC Kenan-Flagler and Wharton academic authors, no vendor funding; Strong.

Findings on Internal Task Composition (Unit: percentage change relative to sample mean per startup-quarter; Setting: real U.S. startups): Across the sample, pre-ChatGPT mean and median occupational task exposure to GenAI is 31% (SD 10 percentage points, vs. 35% for public firms): "Startups in our sample have both a mean and median Gen AI task exposure score of 31%, with a standard deviation of 10 percentage points. This is slightly lower than the 35% task exposure to AI reported for publicly listed firms by Eisfeldt et al. (2023)." (https://afajof.org/management/viewp.php?n=211120). Fully exposed startups (exposure = 1) reduce headcount by 7.5% (preferred Column 4 coefficient -0.078; also summarized as "an 8% reduction in employment size post-ChatGPT"), while shifting internal roles away from routine execution (-2.2% of the mean execution score) and toward managerial work (+1.6% of the mean managerial score), increasing senior employee share by 3.1% of the mean and median tenure by 8.7% of the mean: "In our preferred specification in Column (4), the coefficient on Gen AI Exposure × Post is –0.078, implying that a fully exposed startup (exposure = 1) experiences about a 7.5% decline in employment after the introduction of ChatGPT.", "Startups that are fully exposed to Gen AI increased the share of senior employees by roughly 3.1% of the mean (Column (2)) and median tenure by 8.7% of the mean of the firm's median tenure (Column (4))", and "The average execution score declined by about 2.2% of the mean (Column (6)), and the average managerial score increased by about 1.6% of the" (https://afajof.org/management/viewp.php?n=211120).

#### 6. Fraser & Sergeyuk / JetBrains Research (First public version: April 15, 2026) — IDE Telemetry and Survey on Coding Time vs. Context Switching (Proxy)

Metadata & Strength: Mixed-methods study combining two-year IDE usage logs with a developer survey and interviews (https://blog.jetbrains.com/research/2026/04/ai-impact-developer-workflows/); N = 800 developers in telemetry ("400 AI users" and "400 AI non-users", "151,904,543" total logged events) and N = 62 surveyed developers ("N = 62 professional developers"); professional developers—does not break out solo founders or teams ≤10; October 2022 to October 2024; funded and run by JetBrains Research, which makes the JetBrains AI Assistant studied; Weak.

Findings on Time Division (Unit: percentage of surveyed developers and IDE activations per developer-month; Setting: real developer IDE logs and survey): In the survey (N = 62), over half of respondents reported that their time spent coding decreased, while about 15% reported that it increased: "Regarding time spent coding, more than half said that their coding time decreased, while about 15% indicated that it increased." (https://blog.jetbrains.com/research/2026/04/ai-impact-developer-workflows/). In the telemetry logs (N = 800), AI users increased context switching (IDE activations) by about 6 activations per month, whereas AI non-users decreased by about 7 per month: "AI users show an increase of about 6 IDE activations per month, while AI non-users show the opposite, a decrease of about 7 per month." (https://blog.jetbrains.com/research/2026/04/ai-impact-developer-workflows/).

## Question 2: Pre-Build Customer Validation, Customer Contact, and Unrequested Feature Building

### Direct Evidence Status

Not found for quantitative counts of pre-build validation activities (number of customer interviews, landing-page tests, waitlists, or pre-sales conducted prior to building) comparing founders before and after adopting AI coding tools or heavy versus light users.

### Closest Empirical Proxies (Labeled as Proxies)

### 2022–2025 Proxy Studies: Founders and Small Teams (≤10 People)

#### 1. Teutloff (First public version: August 29, 2025) — AI as a Psychological Buffer Against Customer Interviews vs. Pre-Orders and Deposits (Proxy)

Metadata & Strength: Qualitative interviews + LLM agent simulation (https://arxiv.org/pdf/2509.02605); N = 15 human early-stage founders and 35 synthetic personas (30 synthetic founders, 5 synthetic investors); early-stage founders (solo/small teams); 2025; Marymount University, independent of vendors; Weak.

Findings on Talking to Customers & Pre-Build Commitment Signals (Setting: real founder interviews and simulation): Human founders explicitly described live customer discovery interviews as stressful and intimidating, and framed AI tools as a psychological coping buffer to avoid direct human rejection: "AI as Psychological Buffer Described interviews as stressful. Explicitly framed AI as coping tool." and "The most intimidating thing is you go out and have to talk to these people." (https://arxiv.org/pdf/2509.02605). Regarding pre-build validation measures, both human founders and synthetic founder personas emphasized that true validation requires behavioral commitments—specifically pre-orders, deposits, or onboarding effort—rather than verbal enthusiasm or AI simulation outputs: "Synthetic founder personas: Emphasized that validation only “counts” when customers show behavioral commitment—pre-orders, deposits, or onboarding effort—not just verbal interest." (https://arxiv.org/pdf/2509.02605). Human founders also noted that skipping live interviews sacrifices early adopter evangelism and financial support ("Not only they will be your first adopters, they’re going to be your evangelists...and even occasionally financially support you.") while facing an epistemic trust barrier ("That is the question of this century. How can I prove that this information is true?", https://arxiv.org/pdf/2509.02605).

### 2022–2025 Proxy Studies: Mixed or Unsplit Samples

#### 2. Li, Hou, Lin, Zhu, Cao, & El Ali (First public version: September 12, 2025) — Vibe Coding Tensions Between Rapid Prototyping and Reflective User Design (Proxy)

Metadata & Strength: Qualitative semi-structured interview study (https://www.researchgate.net/publication/395525913_Vibe_Coding_for_UX_Design_Understanding_UX_Professionals'_Perceptions_of_AI-Assisted_Design_and_Development); N = 20 UX professionals, product managers, engineers, and startup founders ("Drawing on interviews with 20 UX professionals across enterprises, startups, and academia")—includes startup founders, but does not break out teams ≤10 separately; 2025; independent of coding IDE vendors; Weak.

Findings on Prototyping vs. Upfront Design Validation (Setting: qualitative practitioner interviews): Studying how practitioners use vibe coding across a "four-stage workflow of ideation, AI generation, debugging, and review" (while citing prior research noting experienced developers accept "<44% of AI-generated code" and exposed occupations see a "decline of approximately 13% relative to less-exposed occupations"), the authors find that rapid AI prototype generation creates friction between building functional prototypes immediately ("intending the right design") and conducting upfront reflective user research ("designing the right intention"), while some practitioners use LLMs to "generate and simulate personas to aid empathy": "We find tensions between efficiency-driven prototyping (“intending the right design”) and reflection (“designing the right intention”), introducing new asymmetries in trust, responsibility, and social stigma within teams." (https://www.researchgate.net/publication/395525913_Vibe_Coding_for_UX_Design_Understanding_UX_Professionals'_Perceptions_of_AI-Assisted_Design_and_Development).

### 2026 Proxy Studies: Founders and Small Teams (≤10 People) (Listed Separately)

#### 3. Kim, Kang, & Song (First public version: May 11, 2026) — Surge in One-Shot Experimental Launches Without Post-Launch Updates (Proxy)

Metadata & Strength: Quasi-experimental DiD and event study (https://arxiv.org/pdf/2605.10291); N = 160,143 Product Hunt launches; explicitly breaks out solo founders (1 maker) vs. teams (2, 3, 4, 5, 5+ makers); April 2020 to July 2025; SNU Business School authors, independent of vendors; Strong.

Findings on One-Shot Shipping as Public Experimentation (Unit: share of launched ventures with zero updates over 12 months; Setting: real digital launches): Using a 12-month post-launch window based on a 9.6-month mean time to first update ("Given the mean time to first update of 9.6 months, most ventures that update do so within the first year."), the authors show that the share of "one-shot" launches—products shipped once and never updated again in 12 months—rose from around 95% pre-ChatGPT to nearly 97% post-ChatGPT: "Specifically, we test whether ventures launched after November 30, 2022 were more likely to be “one-shot” entries, defined as ventures that exhibit no subsequent updates within 12 months of their initial launch." and "Note that, because this is a tech product based online platform where anyone can post applications, the baseline one-shot rate is already relatively high at around 95%. The fact that ChatGPT-3.5 further increased this figure to nearly 97% represents a substantial effect." (https://arxiv.org/pdf/2605.10291). Rather than validating offline before building, solo founders increasingly ship low-commitment one-off builds directly to the platform: "The rise in one-shot entry suggests that AI-assisted entrepreneurial activity increasingly took the form of short-lived attempts to test ideas rather than sustained efforts to build and refine products." (https://arxiv.org/pdf/2605.10291).

#### 4. Fotaris & Mastoras (First public version: 2026) — Vibe-Coded Prototypes Failing Playtesting and User Alignment (Proxy)

Metadata & Strength: Qualitative multiple case study (https://research.brighton.ac.uk/files/69723762/C01_2026_From_Vibe_Coding_To_Playable_EERs.pdf); N = 4 small student design group submissions ("four student submissions", ≤10 members per team); 2025–2026; University of Brighton, independent of vendors; Weak.

Findings on Unvalidated Features Failing User Testing (Setting: educational prototype lab setting): All 4 small teams adopted vibe coding during prototyping ("Vibe coding was not part of the brief, but all groups adopted it during prototyping."), generating interfaces that looked finished on the surface but failed user playtesting due to broken behavior, ambiguous instructions, and unaligned features: "Generated interfaces could appear complete while containing behavioural errors or inconsistencies.", "Testing revealed ambiguous instructions, valid alternative answers and progression problems.", and "Technically functional interactions did not automatically support the intended learning." (https://research.brighton.ac.uk/files/69723762/C01_2026_From_Vibe_Coding_To_Playable_EERs.pdf).

### 2026 Proxy Studies: Unsplit Startup or Technical Worker Samples (Listed Separately)

#### 5. Cheng & Gao (First public version: January 2026) — Convergence Toward Homogeneous Startup Ideas on Product Hunt (Proxy)

Metadata & Strength: Quasi-experimental exposure-gradient study using an outcome-blind LLM ideation-exposure index (https://www.researchgate.net/publication/410660744_Does_Generative_AI_Make_Startup_Ideas_Alike_Evidence_from_Product_Hunt); N = 291,314 Product Hunt launches; compares first-time vs. experienced founding teams (does not break out ≤10 vs. >10 headcount); January 2018 to April 2026; independent academic authors; Strong.

Findings on Idea Homogenization (Unit: share of distinctive launches per cohort; Setting: real startup product launches): Across 291,314 Product Hunt launches, the share of distinctive product ideas fell by more than a third after ChatGPT's release, from 25% to 16%, with larger similarity increases in categories where general-purpose LLMs more easily assist ideation, holding across both first-time and experienced teams: "We study 291,314 product launches posted to Product Hunt from January 2018 to April 2026. After ChatGPT's release, launches become more concentrated around common category concepts, and the share of distinctive launches falls by more than a third, from 25% to 16%. Using an outcome-blind LLM ideation-exposure index, we find that the post-ChatGPT increase in similarity is larger in categories where general-purpose LLMs can more effectively assist product ideation. First-time teams introduce more distinctive ideas than experienced teams, but similarity rises within both groups, and holding founder composition fixed leaves the exposure gradient essentially unchanged." (https://www.researchgate.net/publication/410660744_Does_Generative_AI_Make_Startup_Ideas_Alike_Evidence_from_Product_Hunt).

#### 6. Becker / METR (First public version: May 11, 2026) — Task Substitution Into Low-Priority Features Nobody Asked For (Proxy)

Metadata & Strength: Cross-sectional survey + public output verification audit (https://metr.org/blog/2026-05-11-ai-usage-survey/); N = 349 technical workers ("349 technical workers", including 48 founders and managers, 87 software engineers, 71 researchers, and 129 academics/PhD students, pooled in main medians); February–April 2026; funded and run by METR, independent of vendors; Weak.

Findings on Building Low-Priority Features (Unit: median self-reported multiplier per worker; Setting: online survey of technical workers): While respondents self-reported a 3x median speed increase, their self-reported value multiplier was only 1.4–2x because cheap AI coding induces workers to build low-priority features (such as unrequested interactive dashboards) that would not otherwise be worth prioritizing: "Participants self-reported a median 1.4–2x change in the value in their work due to AI tools. The median self-reported speed change (which we expect to be higher than value change) is 3x.", "Being inflated by individuals doing additional tasks which AI can do well or quickly but which would otherwise not have been worth prioritizing (substitution).", and "For example, researchers could use AI to quickly build an interactive dashboard for their data, which would have taken significantly longer without AI but isn’t that important for their project." (https://metr.org/blog/2026-05-11-ai-usage-survey/).

## Question 3: Business Outcomes for Startups and Small Teams Adopting AI Coding Tools

Primary studies measure five of the six requested business outcomes: time to first paying customer, revenue, retention, survival, and funding. Quantitative empirical evidence on pivots (comparing pivot rates or outcomes before and after AI coding adoption in small teams) is not found (only a theoretical thesis proxy notes sunk-cost pivot hesitation in data-intensive AI ventures, and Carta's qualitative commentary notes that low solo burn rates allow founders to tinker and pivot before raising pre-seed rounds). Each study is reported separately below, divided between studies that explicitly isolate solo founders and small teams (≤10) and those that do not.

### 2022–2025 Studies Breaking Out Solo Founders and Small Teams (≤10 People)

#### 1. Cai, Gu, Sheng, Xia, Zhao, & Zhu (First public version: December 6, 2025) — Small-Firm Formation and Founding Team Downsizing

Metadata & Strength: Spatial difference-in-differences across 166,156 hexagonal H3 grids (https://arxiv.org/pdf/2512.06506); N = 2,658,496 grid-quarter observations covering over 12 million newly registered firms in China ("We identify over 12 million new firm registrations from 2021–2024, including over 5.5 million small firms (registered capital < 1 million RMB) and over 6.5 million large firms, and classify 340,771 AI-related patents from 2010 to 2019 following the methodology of Fang et al. (2025a)."); explicitly breaks out small firms (registered capital < 1 million RMB, averaging 1.389 shareholders) versus large firms (≥ 1 million RMB); 2021–2024; funded by Tsinghua University grants ("2022Z04W02016" and "2022051002"), independent of vendors; Strong.

All Reported Results on Firm Entry and Team Size (Unit: new firms and shareholders per grid-quarter and nationwide per quarter; Setting: universal Chinese firm registrations):

Table 1 Summary Statistics: Across all grid-quarters, "Num new firms: N = 2,658,496 | Mean = 4.822 | sd = 39.626 | Min = 0 | Median = 0 | Max = 9,678"; "Num small firms: N = 2,658,496 | Mean = 2.082 | sd = 20.536 | Min = 0 | Median = 0 | Max = 9,672"; "Num large firms: N = 2,658,496 | Mean = 2.469 | sd = 22.179 | Min = 0 | Median = 0 | Max = 4,262"; "Tot shareholders: N = 1,002,793 | Mean = 1.502 | sd = 0.852 | Min = 1 | Median = 1.333 | Max = 139"; "Tot shareholders small: N = 670,018 | Mean = 1.389 | sd = 0.693 | Min = 1 | Median = 1.103 | Max = 49"; "Tot shareholders large: N = 743,846 | Mean = 1.624 | sd = 0.991 | Min = 1 | Median = 1.5 | Max = 139"; and "Pct serial entrep: N = 1,041,042 | Mean = 26.743 | sd = 33.560 | Min = 0 | Median = 12.5 | Max = 100" (https://arxiv.org/pdf/2512.06506).

Baseline & Aggregate Entry: High-AI grids recorded roughly 5 additional new firms per grid-quarter after ChatGPT's release (which "reached roughly 1 million users in five days and about 100 million monthly active users within two months", compared to "9 months" for TikTok and "around 2.5 years" for Instagram), totaling ~51,000 additional new firms per quarter nationwide (6.0% of national firm entry), driven entirely by small firms while large-firm entry declined: "The magnitude of this effect is economically meaningful: high-AI grids recorded roughly five additional new firms per grid–quarter relative to low-AI grids. Aggregated across all high-AI grids, this translates into approximately 51,000 additional new firms per quarter, accounting for about 6.0% of total nationwide firm entry after ChatGPT’s release." and "New firms are smaller in capital, shareholder number, and founding team size, especially among small firms." (https://arxiv.org/pdf/2512.06506).

All Alternative Regression Specifications (Section 6.2, Tables 11 & 12): In AI-active grids (Section 6.2.2), the effect is 6.568 total firms per grid-quarter (s.e. = 1.962, p < 0.01), +11.62 small firms (s.e. = 2.815, p < 0.01), and -5.859 large firms (s.e. = 1.942, p < 0.01). Excluding Beijing, Shanghai, and Guangdong (Table 12), Post × HighAI is 3.979 total firms (s.e. = 1.537), +6.288 small firms (s.e. = 1.165), and -2.684 large firms (s.e. = 0.761). Residualizing AI exposure against pre-2019 entry (Table 11, where non-AI patent placebos shrink effects by 80–85%: "The resulting effects shrink by roughly 80–85%"), Post × HighResid is 0.782 total firms (s.e. = 0.173), +1.216 small firms (s.e. = 0.143), and -0.481 large firms (s.e. = 0.0601). Across alternative size thresholds (Section 6.2.3), large-firm coefficients range from -3.096 (s.e. = 0.473) to -2.573 (s.e. = 0.421), and 100 random spatial permutations reassigning 10,183 grids to HighAI = 1 yield a mean coefficient of 0.064 (SD 0.166): "This figure shows the distribution of estimated coefficients for the interaction term Post × HighAI across 100 simulations, in which 10,183 grids are randomly assigned to HighAI = 1. The mean coefficient is 0.064, with a standard deviation of 0.166." (https://arxiv.org/pdf/2512.06506).

#### 2. Carta & Solo Founders (First public version: December 9, 2025) — Solo Founder Share, Cash Raised, Hiring Speed, Equity, and Exits

Metadata & Strength: Cap-table and hiring cohort telemetry + founder interviews (https://carta.com/data/solo-founders-report/, summarizing the 100-page report "The State of Solo Founding"); "tens of thousands of U.S. companies" on Carta; explicitly isolates solo founders (1 founder) vs. multi-founder teams; 2019 to H1 2025; Carta does not sell AI coding tools, while co-author Solo Founders invests $100K in solo founders ("A 3-month residential program in San Francisco for solo founders providing $100K investments") and benefits from solo-founding growth; Weak.

All Reported Results for Solo Founders (Unit: per startup cohort year; Setting: real U.S. startups):

Solo Entry vs. Venture Cash Raised: Solo-founded share rose 13 percentage points (a 53% relative increase from 2019, passing 33%+ in H1 2025 and 30.5% in 2024) from 23.7% in 2019 to 36.3% in H1 2025, but solo-founded startups founded in 2024 represented 30% of new companies while capturing only 14.7% of priced-round cash raised (up from ~10% in 2019): "From 2019 to H1 2025, the share of new startups with a solo founder has risen from 23.7% to 36.3%.", "A 13-point rise in about five years is a big shift.", and "While solo-led companies represented 30% of startups founded in 2024... they received only 14.7% of cash raised in priced equity rounds that year." (https://carta.com/data/solo-founders-report/). Sector breakdown shows solo vs. multi-founder startups at 17.0% vs. 12.0% in Consumer Products & Services and 5.3% vs. 8.6% in Pharma & Biotech.

Time to First Hire: Solo founders hire their first employee 81 days earlier (calculated: 480 − 399 = 81 days, same unit: median days from incorporation to first hire) than multi-founder companies: "For solo founders the median stands at 399 days, while it is 480 for multi-founder companies." (https://carta.com/data/solo-founders-report/).

Ownership and Exits: By Series B, solo founders hold roughly 50% more personal equity than lead CEOs of multi-founder teams, and between 2019 and H1 2025 held 75% greater median founder ownership at exit, contributing to faster M&A exit timelines.

#### 3. Stripe Atlas / Carey (First public version: December 18, 2025; plus February 24, 2026 Stripe Update) — Time to First Paying Customer, Early Revenue, and Fundraising

Metadata & Strength: Incorporation and payment cohort telemetry + founder survey (https://stripe.com/blog/stripe-atlas-startups-in-2025-year-in-review and https://stripe.com/newsroom/news/stripe-2025-update); N = 23,000 startups incorporated on Stripe Atlas in 2025 ("Looking at our data from the 23,000 companies that incorporated in 2025 versus prior years", representing "25% of all Delaware corporations" within Stripe's network of "more than 5 million businesses" generating "$1.9 trillion in total volume, up 34% from 2024, and equivalent to roughly 1.6% of global GDP", with "57%" of the 2025 cohort outside the US); newly incorporated startups (≤10 workers at founding, including small/bootstrapped LLCs); 2017–2025; Stripe does not sell AI coding tools, but sells Atlas incorporation and payment services to AI startups; Weak (descriptive cohort comparison partially affected by a January 2025 Atlas feature allowing immediate pre-EIN payment acceptance, "saving founders outside the US from waiting up to five months for their EIN during tax season").

All Reported Results on Time to First Customer, Revenue, and Funding (Unit: per startup over 30 days, 3 months, or 6 months; Setting: real newly incorporated startups):

AI Adoption Among Incorporations: Atlas founders building AI startups rose from 15% in January 2023 to 33% in 2024 and 42% in 2025; among LLCs, AI share rose from 5% in January 2023 to 22% in 2025; and among AI infrastructure/copilot/agent startups, 44% are building AI agents in 2025 versus 27% in 2024: "In January 2023, just 15% of Atlas founders told us they were building AI startups. By 2024, that rose to 33%. In 2025, it hit 42%.", "In January 2023, 5% of Atlas LLCs identified as AI companies; today, it’s 22%.", and "Among Atlas startups that say they’re building AI infrastructure, copilots, or agents, 44% are building agents in 2025—up from 27% in 2024." (https://stripe.com/blog/stripe-atlas-startups-in-2025-year-in-review).

Time to First Paying Customer: In 2025, 20% of Atlas startups charged their first customer within 30 days of incorporation (up from 8% in 2020), and among startups accepting payments within their first 3 months, median time to first payment fell nearly 11% (by 4 days, calculated: 38 − 34 = 4 days, same unit: median days to first payment) from 38 days in 2024 to 34 days in 2025: "The share of Atlas startups charging their first customer within 30 days hit an all-time high of 20% in 2025, up from 8% in 2020." and "The median time to first payment fell nearly 11% year over year in 2025, from 38 to 34 days—the fastest since 2020." (https://stripe.com/blog/stripe-atlas-startups-in-2025-year-in-review). (Case example quoted: no-code app builder Rork "reached 69 countries in its first month accepting payments on Stripe. The startup generated $100,000 in revenue in 5 days from a viral X post.").

First-6-Month Revenue, Customer Counts, and Time to $100K / $10M ARR: Median first-6-month revenue jumped 39% YoY in 2025 (+18% at the 10th percentile, +52% at the 90th percentile): "The median Atlas startup that incorporated in 2025 generated 39% more revenue in its first 6 months than its 2024 counterpart. But the gains weren't evenly distributed. Startups at the 10th percentile generated 18% more than their 2024 counterparts. At the 90th percentile, the increase was 52%—widening the gap between top and bottom performers." (https://stripe.com/blog/stripe-atlas-startups-in-2025-year-in-review). In their first 6 months, 56% more Atlas startups hit $100,000 in revenue than in 2024, reaching $100,000 nearly 11% faster in 108 days versus 121 days (13 days faster, calculated: 121 − 108 = 13 days, same unit: days to $100,000 revenue), while landing an average of 242 customers (up >50% YoY) across a median of 2 countries (vs. 1 in 2017–2024, and 15 vs. 12 countries at the 90th percentile): "In 2025, more Atlas startups hit $100,000 of revenue in their first 6 months—56% more than in 2024—and they got there nearly 11% faster (108 days versus 121). Atlas startups are also landing more customers: an average of 242 in their first 6 months, up over 50% from the prior year." and "Between 2017 and 2024, the median Atlas startup sold to customers in one country during its first six months. In 2025, that doubled to 2 countries, and at the 90th percentile, startups reached 15 countries—up from 12 last year." (https://stripe.com/blog/stripe-atlas-startups-in-2025-year-in-review). Across all new Stripe businesses, the 2025 cohort grew around 50% faster than the 2024 cohort and twice as many hit $10 million ARR within 3 months of launch: "Businesses in the 2025 cohort grew around 50% faster than the 2024 cohort. The number of companies reaching $10 million ARR within 3 months of launch was double the 2024 count." (https://stripe.com/newsroom/news/stripe-2025-update).

Early Fundraising: Only 2.2% of Atlas startups at least 6 months old in 2025 fundraised within 3 months of incorporation, down from 3.1% in 2024: "Among Atlas startups at least 6 months old in 2025, only 2.2% have fundraised within 3 months of incorporating—down from 3.1% in 2024." (https://stripe.com/blog/stripe-atlas-startups-in-2025-year-in-review).

#### 4. Otis, Clarke, Delecourt, Holtz, & Koning (First public version: December 2023 / January 2024; Management Science July 2026) — Field RCT on Small-Business Revenue and Profit (Proxy)

Metadata & Strength: Randomized field experiment (https://escholarship.org/uc/item/0fb001r8); Kenyan small business owners (≤10 employees, non-software business advisor proxy); 2023–2024; independent academic funding; Moderate.

All Reported Results on Revenue and Performance (Unit: standard deviations and monthly Kenyan shillings / USD per entrepreneur; Setting: real small businesses in a field RCT): Randomizing access to a GPT-4 business assistant produced no statistically significant average treatment effect overall, but the effect for baseline low-performing founders was over 0.20 standard deviations lower than for baseline high performers: low performers suffered a -0.08 SD drop (p < 0.01) and a monthly revenue drop of 3,957 Kenyan shillings ($28), or an 8% revenue decline and nearly 10% worse overall performance, whereas high performers gained over 15%: "While we are unable to reject the null hypothesis of no average treatment effect on firm revenues and profits, we find that the effect for entrepreneurs who were low-performing at baseline is over 0.20 standard deviations lower than for initial high performers. Subsample analyses show that low performers did nearly 10% worse due to the AI assistant, whereas high performers may have benefited by over 15%." and "For low performers, access to the AI assistant reduced average business performance relative to the control group (β “ ´0. 08 s.d., p ă 0. 01" and "monthly revenue index component yields an estimated revenue decline of 3,957 shillings per month ($28) – a 8% drop in revenue." (https://escholarship.org/uc/item/0fb001r8).

### 2022–2025 Studies Not Breaking Out Small Teams (≤10) Separately in Outcome Tables

#### 5. Cao & Bhatia (First public version: November 9, 2025; Version 3 linked) — Venture Entry, 1-Year Survival (Semrush Traffic), and 1-Year VC Funding

Metadata & Strength: Quasi-experimental DiD and event study across Product Hunt product clusters derived via Qwen3-Embedding-4B (https://arxiv.org/html/2511.06545v3); N = 14,042 1-year surviving ventures in Panel B ("Log (New Funding $ Mil Within 1 Year), 0.032, 0.240, 0, 0, 0, 14042."; "Observations, 14,041, 4,961, 9,053" in Table 8); real digital startups launched on Product Hunt between 2021Q1 and 2024Q4 ("first-time venture launches between 2021Q1 and 2024Q4 from Product Hunt, website traffic from Semrush")—controls for founding team size and tests solo founder share in Table A4, but does not break out ≤10 vs. >10 headcount in main outcome tables; independent academic authors; Strong.

All Reported Results by Outcome (Unit: per product category-quarter for entry; per launched venture within 1 year of first launch for survival and VC funding; Setting: real digital startups):

Venture Entry and Founder Composition (Tables 3, 4, and Appendix Table A4): Partial or full exposure to AI coding increases new ventures launched per category-quarter by 21% (p = 0.002), while the share of ventures with software-experienced founders rises by 5.1 percentage points (p = 0.038) over the 34.3% baseline mean: "In Model 1, partial or full AI coding exposure increases the number of new ventures launched after treatment by 21% ( p = 0.002 )." and "Model 1 shows that, in the post-treatment period, the share of ventures with software-experienced founders increases by 5.1 percentage points more (compared to the overall average of 34.3%) in product categories with any exposure (i.e., either partial or full) than in minimally exposed categories ( p = 0.038 )." (https://arxiv.org/html/2511.06545v3). In Appendix Table A4, Model 1 (solo founder share) and Model 2 (serial entrepreneur share) show no differential change; Model 3 shows founders with startup-ecosystem employment experience rose by 4 percentage points over a 32% baseline mean (p = 0.098); Model 4 shows founders with a bachelor's degree from a top engineering university rose by 3 percentage points over a 5.5% baseline mean (p = 0.011); Model 5 shows ventures with female founders declined by 3.6 percentage points over a 17% baseline mean (p = 0.061); and Models 6 and 7 show no differential change in founder age or advanced degrees: "Model 1 shows no differential change in the share of solo-founded ventures relative to team-founded ventures in exposed categories after the treatment, while Model 2 shows no differential change in the share of ventures founded by serial entrepreneurs relative to those founded by first-time entrepreneurs.", "Model 3 shows that, in exposed categories after treatment, the share of ventures founded by individuals with recent employment experience in startup ecosystems 12 increased by 4 percentage points relative to a baseline mean of 32% ( p = 0.098 ). Model 4 shows that the share of ventures founded by individuals with at least a bachelor's degree from a top engineering university 13 MIT, Stanford, ETH Zurich, Oxford, and Cambridge are the top five universities on this list. increased by 3 percentage points relative to a baseline mean of 5.5% ( p = 0.011 ).", and "Model 5 shows that the share of ventures with female founders declined by 3.6 percentage points in exposed product categories after treatment, relative to a baseline mean of 17%, although the estimate is only marginally significant ( p = 0.061 )." (https://arxiv.org/html/2511.06545v3).

1-Year Venture Survival via Semrush Traffic (Tables 1, 5, and 6): Across the full sample (where "Months from Website to First Launch, 9.845, 11.936, 0, 5", https://arxiv.org/html/2511.06545v3), mean 1-year survival is 0.424 ("The outcome Survival 1 Year After Launch has a mean of 0.424."). Post-treatment 1-year survival falls by 3.5% (p = 0.050) in partially exposed categories and 5.8% (p = 0.003) in fully exposed categories ("Model 1 shows that in the post-treatment period, the probability of ventures surviving one year after first launch suffered declines of 3.5% ( p =0.050) in partially exposed categories and a larger 5.8% ( p =0.003) in fully exposed categories."), but in Table 6 Model 1, prior software experience completely offsets the partial-exposure survival decline with a 6.9% triple-interaction coefficient ("In Model 1, founders' software experience completely offsets the negative baseline effect of partial exposure to AI coding, as shown by the coefficient of 6.9% on the triple interaction", https://arxiv.org/html/2511.06545v3).

1-Year VC Financing Among Survivors (Tables 1, 7, and 8): Among 1-year survivors (where 3.8% raised VC within 1 year of launch: "Among ventures that survived for at least one year, 3.8% raised venture financing within the first year after their first launch"), VC financing raised within 1 year increases by 3.6% (p = 0.080) in partially exposed categories and 6.8% (p = 0.001) in fully exposed categories ("Model 1 shows that in the post-treatment period, the amount of VC financing raised by a surviving venture within a year of launch increased by 3.6 percent ( p =0.080) in partially exposed categories and a larger 6.8 percent ( p =0.001) in fully exposed categories."). In Table 8, the interaction with software experience is 9.5% (p = 0.017), and sample splits show that ventures with a software-experienced founder (N = 4,961) achieve increases of 11.0% (p = 0.003) under partial exposure and 14.5% (p < 0.001) under full exposure, whereas ventures without a software-experienced founder (N = 9,053) see zero gain: "Founders' software experience positively moderates the effects of partial and full exposure on venture financing post-treatment with similar magnitudes, as shown by the coefficients of 9.5% ( p =0.017)" and "For ventures with a software-experienced founder, both partial and full exposure are associated with large post-treatment increases of 11.0% ( p =0.003) and 14.5% ( p <0.001) respectively in venture financing raised within one year of launch. By contrast, exposure to AI coding has no effect on venture financing when no founder has prior software experience." (https://arxiv.org/html/2511.06545v3).

#### 6. Impink & Wright (First public version: August 12, 2025) — Venture Capital Fundraising in Open-Source AI Product Development

Metadata & Strength: Matched-sample observational study (https://ideas.repec.org/p/ebg/heccah/1583.html); high-tech software startups on GitHub—does not break out teams ≤10 in abstract; up to 2025; HEC Paris and Columbia Business School, independent of vendors; Weak.

All Reported Results on Funding (Unit: per startup; Setting: real software startups): Startups using open-source generative AI in open product development on GitHub raise about 15% less funding on average, whereas early adopters (within 6 months of release) targeting broad markets raise roughly 30% more funding: "Using a matched sample, we find that startups that use generative AI in open product development raise about 15% less funding, especially in competitive markets with many similar AI adopters. However, startups targeting broad markets raise roughly 30% more funding when adopting generative AI early—within six months of its release—before a dominant design emerges." (https://ideas.repec.org/p/ebg/heccah/1583.html).

### 2026 Studies Breaking Out Solo Founders and Small Teams (≤10 People) (Listed Separately)

#### 7. Carta (First public version: March 12, 2026 & May 4, 2026) — Seed Team Sizes, Solo vs. Duo VC Fundraising, and AI Equity Retention

Metadata & Strength: Platform cap-table and payroll cohort telemetry (https://carta.com/data/founder-ownership-2026/ and https://carta.com/data/startup-compensation-h2-2025/); U.S. startups on Carta; explicitly breaks out solo (1), 2, 3, and 4 founders and reports median seed headcount of 4 employees; 2021 to January 2026; Carta does not sell AI coding tools; Weak.

All Reported Results (Unit: per startup / per funding stage; Setting: real U.S. startups):

Solo Founders vs. Two-Founder Teams in VC Rounds: Solo founders led 36% of startups founded on Carta in 2025, up from 31% in 2024, yet two-person founding teams accounted for 36% of startups closing VC rounds (and 40% in SaaS; equal equity splits rose from 21% to 27.3% for 3-founder teams and from 10.8% to 16.7% for 4-founder teams): "Solo founders are increasingly common: About 36% of startups founded on Carta in 2025 were led by solo founders, a jump from 31% in 2024.", "Last year, 36% of startups that closed rounds on Carta had two founders, a rate that rises to 40% in the SaaS industry.", and "The rate of even equity splits rose to 27.3% last year for three-founder teams, up from 21% the previous year, and to 16.7% for four-founder teams, up from 10.8%." (https://carta.com/data/founder-ownership-2026/).

Seed Team Size (≤10 Workers) & Headcount Trends: At the seed stage, median team size is now 4 employees (while Series B average headcount fell from 53 in 2023 to 45 in 2025, and Series D fell 29% to 131; in January 2026, Carta startups recorded 26,030 hires vs. 20,378 departures, a 1.3x rate or net headcount growth of 5,652 employees): "Smaller teams are proliferating. Average headcount at Series D fell 29% from its 2023 peak to 131 employees in 2025. At Series B, the average dropped from 53 to 45 over the same period. At seed, the median team size is now just four employees." and "Companies on Carta recorded net headcount growth of 5,652 employees during January 2026" and "In January 2026, VC-backed companies on Carta made 26,030 new hires against 20,378 departures, with hires outstripping departures by a rate of 1.3x." (https://carta.com/data/startup-compensation-h2-2025/).

AI Venture Funding Share, Engineer Equity, and Founder Dilution: AI companies captured roughly 40% of every dollar invested on Carta in 2025 and 54% in early 2026; at startups valued at $1 million to $10 million, median initial equity grants to AI/ML engineers rose 64% over the past two years (and 52% at $10M–$25M valuations, while median AI/ML engineer salary rose 9.1%): "In 2025, roughly 40% of every dollar invested in startups on the Carta platform went to an AI company. In early 2026, that figure jumped to 54%." and "At startups valued between $1 million and $10 million, the median size of initial equity grants issued to AI/ML engineers has increased by 64% over the past two years. At startups valued between $10 million and $25 million, initial grant size is up 52%." and "Over that same span, the median salary for AI/ML engineers rose by 9.1%." (https://carta.com/data/startup-compensation-h2-2025/). Across all startups (2021–2025), median founder ownership is ~56% at seed (with a 12.1% employee pool), 36% at Series A (37.5% in digital industries vs. 30.5% in physical industries), 27.3% for AI founding teams vs. 21.8% for non-AI teams at Series B, and 16.1% vs. a 16.8% employee pool at Series C: "By the time a company raises a seed round, the median founding team retains about 56% of their fully diluted equity, based on Carta data on rounds raised from 2021 through 2025. By the time it raises a Series A, median founder ownership declines to 36%.", "Upon raising a Series A, for instance, the founders of the median startup operating in a digital industry retain 37.5% of their total equity. In physical industries, that rate drops to 30.5%.", "At Series B, the median AI founding team maintains 27.3% of their fully diluted equity. The median non-AI founding team, meanwhile, holds a 21.8% stake at that same juncture.", and "At the seed stage, the median founding team still owns more than 50% of their company’s equity, while the median employee pool comprises just 12.1% of equity. Before too long, however, that math flips: At Series C, the median employee equity pool (16.8%) outstrips median founder ownership (16.1%)." (https://carta.com/data/founder-ownership-2026/).

### 2026 Studies Not Breaking Out Small Teams (≤10) Separately in Outcome Tables (Listed Separately)

#### 8. Gupta, Qian, Simintzi, & Sun (First public version: February 24, 2026) — Startup Sales, GitHub Productivity, and VC Financing

Metadata & Strength: Quasi-experimental DiD and event study (https://afajof.org/management/viewp.php?n=211120); quarterly panel of N = 94,789 high-growth U.S. startups ("18,947 startups" matched to GitHub, a "20.0% match rate", paying "$ 105,000-110,000" average employee salary, raising "$3 million" / "$3.1 million" in funding, and generating "$700,000" / "$686,000" in annual sales/revenue); baseline mean size is 11 workers (shrinking 7.5%–8% under full exposure toward ~10 workers, and overall startup size falling 4%, though tables do not split ≤10 vs. >10 separately); founded 2018–2021, observed July 2021 to August 2025; independent academic authors; Strong.

All Reported Results by Outcome (Unit: per startup-quarter or per market-quarter; Setting: real U.S. startups):

GitHub Productivity and Data Axle Sales: Fully exposed startups achieved a 64% increase in GitHub contributions (75% per employee), a 20% higher likelihood of top-quartile overall and per-employee sales, a 25% higher probability of top-quintile overall sales, and a 20% higher probability of top-quintile sales per employee: "Following the introduction of ChatGPT, the number of GitHub contributions for fully exposed firms increased by 64% (Column (2)), while contributions per employee rose by 75% relative to the pre-period mean.", "Using code contribution data from GitHub and sales data from Data Axle, we find that firms more exposed to Gen AI experienced a 64% increase in productivity as measured by GitHub contributions, along with a 20% higher likelihood of achieving top-quartile overall and per-employee sales relative to the pre-period mean.", and "Similarly, the probability of being in the top quintile of sales rose by about 25% (Column (2)), and the likelihood of being in the top quintile of sales per employee increased by roughly 20% relative to the pre-period mean." (https://afajof.org/management/viewp.php?n=211120).

VC Funding and Firm Formation: Exposed startups experienced a 21% increase over the pre-period mean in the probability of receiving VC funding, while VC firms in exposed markets reduced average initial funding size by 12% and increased investment counts by 7%, accompanied by a 6% increase in new startups formed and a 4% reduction in average startup size: "At the same time, startups with greater Gen AI exposure were significantly more likely to achieve additional funding milestones, with a 21% increase over the pre-period mean in the probability of receiving VC funding.", "Following the introduction of ChatGPT, VC firms with higher ex-ante investments in markets (industry-state pairs) more exposed to Gen AI occupations experience a 12% decline in average initial funding size, accompanied by a 7% increase in the number of investments.", and "Markets more exposed to Gen AI experienced a 6% increase in the total number of startups formed following ChatGPT’s release, relative to the pre-period. At the same time, the average size of both newly formed and incumbent startups declined, resulting in an overall 4% reduction in average startup size in the post period." (https://afajof.org/management/viewp.php?n=211120).

#### 9. RevenueCat (First public version: March 14, 2026 / March 19, 2026) — Subscription App Revenue, Retention, and Churn

Metadata & Strength: In-app subscription billing telemetry (https://www.revenuecat.com/state-of-subscription-apps and https://www.revenuecat.com/blog/growth/subscription-app-trends-benchmarks-2026, plus 2025 benchmarks at https://www.revenuecat.com/state-of-subscription-apps-2025); N > 115,000 apps ("Over 115,000 apps, representing more than $16 billion in revenue and over a billion transactions."); includes "indie teams" and small apps, but does not break out ≤10 headcount separately; 2020 to January 2026; RevenueCat does not sell AI coding tools, but sells subscription SDKs and benefits from app monetization growth; Moderate / Weak.

All Reported Results on Revenue vs. Retention/Churn (Unit: per payer or per app over 14 days, 35 days, 60 days, and 12 months; Setting: real subscription apps):

AI Revenue Premium (+41% Year 1 Realized LTV): AI-powered apps generate 41% more revenue per payer ($30.16 median Year 1 realized LTV vs. $21.37 median for non-AI apps, a difference of +$8.79 per payer, calculated: $30.16 − $21.37 = $8.79, same unit: median Year 1 realized LTV in USD per payer): "The AI premium: AI apps sustain a 41% Year 1 realized LTV premium compared to non-AI apps ($30.16 median vs. $21.37 median)" (https://www.revenuecat.com/blog/growth/subscription-app-trends-benchmarks-2026).

AI Customer Churn (30% to 36% Worse Retention): Despite higher initial monetization, AI apps churn 30% faster overall and retain 36% worse over 12 months on monthly plans than non-AI apps (whereas in 2025, 12-month payer retention for AI apps was 9.2% on the App Store and 11.5% on Google Play, comparable to traditional apps): "AI-powered apps generate 41% more revenue per payer, but they churn 30% faster." (https://www.revenuecat.com/state-of-subscription-apps), "The churn problem: Despite the high revenue, AI monthly plans retain 36% worse over 12 months than traditional apps", and "Comparison to 2025: AI apps showed 12-month payer retention of 9.2% (App Store) and 11.5% (Google Play), comparable to traditional apps in respective categories; suggesting 2026’s sharp dip in retention is a problem emerging after AI apps settled into mainstream and users had longer to assess them" (https://www.revenuecat.com/blog/growth/subscription-app-trends-benchmarks-2026).

Overall Subscription App Benchmarks: Across all apps, median YoY MRR growth is 5.3%, top 25% grew 80%+, top 10% grew 306%+, and bottom 25% shrank by 33% ("The top 25% of apps grew 80% year-over-year, while the bottom 25% shrank by 33%." and "Half of all apps grew MRR by at least 5.3% YoY, but the spread is enormous: the top 10% grew 306%+, while the bottom 10% shrank sharply." https://www.revenuecat.com/state-of-subscription-apps, while the top 5% earn 400x more than the bottom 25%, up from 200x in 2024: "(with the top earning 400x more, up from 200x in 2024)", https://www.revenuecat.com/blog/growth/subscription-app-trends-benchmarks-2026). Hard paywalls convert 5x better than freemium by day 35 (10.7% vs. 2.1%, down from 12.1% for hard paywalls in 2025) and generate 8x higher day-60 revenue per install ($3.09 vs. $0.38): "Hard paywalls convert five times better than freemium (10.7% vs 2.1% download-to-paid by day 35)" (https://www.revenuecat.com/state-of-subscription-apps) and "hard paywall apps generate 8x higher RPI at day 60, compared to freemium ($3.09 vs. $0.38) Comparison to 2025: while freemium D35 conversion has remained at 2.1% since 2025, hard paywall conversion has gone down ~2% (12.1% in 2025)" (https://www.revenuecat.com/blog/growth/subscription-app-trends-benchmarks-2026). Trials of 17+ days convert 70% better than trials of ≤4 days (42.5% vs. 25.5%), yet trials of <4 days rose from 42.1% in 2025 to 46.5% in 2026, and 84% of 3-day trial cancellations occur between Day 0 and Day 1 (up ~4% from ~51% on Day 0 in 2025): "Trials of 17+ days convert 70% better than short trials (42.5% vs. 25.5%)" (https://www.revenuecat.com/state-of-subscription-apps), "trials of <4 days rose from 42.1% in 2025 to 46.5% in 2026.", and "an overwhelming 84% of 3-day trial cancellations happen between Day 0 and Day 1. Comparison to 2025: last year, ~51% of 3-day trial cancellations happened on Day 0 (showing a ~4% increase this year)" (https://www.revenuecat.com/blog/growth/subscription-app-trends-benchmarks-2026). Annual subscriber Year 1 cancellations worsened from ~56% in 2025 to ~72% in 2026 ("~56% of annual subscribers cancelled in Year 1 in 2025, while this worsened to ~72% in 2026"), Google Play billing errors rose from 28.2% in 2025 to 31% in 2026 versus 15.1% to 14% on the App Store ("Google Play's billing errors have worsened, from 28.2% in 2025 to 31% this year; meanwhile the App Store's improved, reducing billing errors by 1.1% (15.1% in 2025 vs. 14% in 2026)"), and in the 2025 report nearly 20% of apps reached $1,000 in revenue while 5% reached $10,000 ("Across all categories, nearly 20% reach $1,000 in revenue while 5% reach the $10,000 mark.", https://www.revenuecat.com/state-of-subscription-apps-2025).

## Question 4: Does Faster Building Lead to More Products or Features Launched That Get No Users?

Primary evidence from launch platforms (Product Hunt), app stores (iOS App Store and Google Play via RevenueCat and Appfigures), and repository/engineering telemetry (GitHub, Jira, and SonarQube) shows that faster AI-assisted building has triggered a surge in product launches and intermediate code output that fail to capture user traffic, top-tier user rankings, revenue share, or resolved software features. Primary accelerator cohort data with a published methodology on zero-user launches is not found.

### 2022–2025 Studies (Not Breaking Out Small Teams ≤10 Separately in Outcome Tables)

#### 1. Cao & Bhatia (First public version: November 9, 2025; Version 3 linked) — 57.6% Baseline Zero-Traffic Rate and Post-AI Survival Drop on Product Hunt

Metadata & Strength: Quasi-experimental DiD (https://arxiv.org/html/2511.06545v3); N = 14,042 1-year surviving ventures; 2021Q1–2024Q4; controls for team size and tests solo share in Table A4, but does not split ≤10 vs. >10 in main survival tables; independent academic authors; Strong.

Findings on Launches Getting No Web Traffic (Unit: proportion of launched ventures retaining any observed Semrush web traffic 1 year after launch; Setting: real digital startups): Cao & Bhatia track 1-year survival using Semrush domain traffic, noting that "Semrush's data collection covers nearly all website domains with any observed user traffic at all" (https://arxiv.org/html/2511.06545v3). Because baseline 1-year survival is 0.424 ("The outcome Survival 1 Year After Launch has a mean of 0.424."), 0.576 (57.6%, calculated: 1 − 0.424 = 0.576, same unit: proportion of launched ventures) of Product Hunt launches have zero observed web traffic or inactive domains one year after launch. Post-AI coding exposure further reduces the probability of retaining active user traffic 1 year after launch by 3.5% (p = 0.050) in partially exposed categories and 5.8% (p = 0.003) in fully exposed categories ("Model 1 shows that in the post-treatment period, the probability of ventures surviving one year after first launch suffered declines of 3.5% ( p =0.050) in partially exposed categories and a larger 5.8% ( p =0.003) in fully exposed categories.", https://arxiv.org/html/2511.06545v3).

#### 2. He, Miller, Agarwal, Kästner, & Vasilescu (First public version: November 2025; Version 3 PDF linked) — Transient Velocity Spike vs. Persistent Code Complexity in Cursor Projects (Proxy)

Metadata & Strength: Staggered DiD (Borusyak et al. imputation estimator) + propensity score matching + panel GMM (https://arxiv.org/pdf/2511.04427); N = 806 Cursor-adopting GitHub repositories with ≥10 stars matched to 1,380 never-treated control repositories (2,186 total repositories, calculated: 806 + 1,380 = 2,186 repositories)—does not break out teams ≤10 (Appendix repository metrics at adoption for Treated vs. Control Means and Normalized Differences: Users Involved 1247.79 vs. 414.90, diff 0.137; Commits 2870.82 vs. 564.84, diff 0.147; Forks 196.07 vs. 64.27, diff 0.079; Issues 524.07 vs. 103.95, diff 0.154; Pull Requests 1075.58 vs. 266.03, diff 0.158; Releases 27.51 vs. 25.44, diff 0.006; Stars 1056.65 vs. 334.62, diff 0.130; Total Events 10103.25 vs. 2443.39, diff 0.171; Age in days 496.07 vs. 681.38, diff -0.207); January 2024 to August 2025 (most adoptions August 2024 to March 2025); Carnegie Mellon University authors, independent of Cursor vendor; Strong.

Findings on Transient Code Velocity vs. Complexity Debt (Unit: per repository-month; Setting: real open-source GitHub projects): Adopting Cursor generates a 3-5x surge in lines added in month 1 that dissipates after two months, while SonarQube static analysis warnings rise by 30% and code complexity rises by 41%, which panel GMM models show subsequently slows down future development velocity: "Projects experience 3-5x increases in lines added in the first adoption month, but gains dissipate after two months.", "Static analysis warnings increase by 30% and code complexity increases by 41% post-adoption according to the Borusyak et al. DiD estimator.", and "Panel GMM models reveal that accumulated technical debt subsequently reduces future velocity, creating a self-reinforcing cycle." (https://arxiv.org/pdf/2511.04427).

#### 3. Appfigures (First public version: December 5, 2025) — Surge in Vibe-Coded iOS App Store Releases

Metadata & Strength: App Store release telemetry time series (https://appfigures.com/resources/insights/20251205?f=2); all new iOS App Store releases—discusses indie developers qualitatively, but does not break out ≤10 headcount quantitatively; 2016–2025; Appfigures does not sell AI coding tools, sells ASO/analytics tools; Weak.

Findings on App Store Release Volume (Unit: new iOS apps released per year; Setting: Apple App Store): After peaking at over 1 million new apps in 2016 ("After hitting all-time highs in 2016 with over 1 million new apps, releases began a steady decline."), new iOS app releases hit 491K in 2020, 448K in 2024, and jumped by 109K apps (calculated: 557K − 448K = 109K apps, same unit: thousands of new apps) to 557K in 2025, driven by non-technical founders vibe coding uncompetitive apps: "Releases jumped to 491K in 2020, but the boost was modest and short-lived. ... 2024 saw a modest recovery to 448K new apps, and 2025's jump to 557K represents something I believe is entirely different." and "LLMs like ChatGPT and Claude, and tools like Cursor and Replit have lowered the technical barriers to app development, so non-technical founders can now "vibe code" their way to functional apps in days, not months. It doesn't mean these apps are competitive on features or experience, but they are going into the App Store nevertheless." (https://appfigures.com/resources/insights/20251205?f=2).

#### 4. Cui, Demirer, Jaffe, Musolff, Peng, & Salz (First public version: 2024; February 2025 MIT version linked) — Code Volume vs. Build Failures in Enterprise Teams (Proxy)

Metadata & Strength: Three workplace RCTs (https://economics.mit.edu/sites/default/files/inline-files/draft_copilot_experiments.pdf); N = 4,867 developers across Microsoft (1,746 devs, 616 individually randomized and 1,130 randomized across teams averaging 6.2 developers), Accenture ("only a few hundred developers"), and Anonymous Company (3,054 devs)—studies large enterprises, not small startups; September 2022 to April 2024; funded by MIT GenAI initiative and co-run by Microsoft (Copilot vendor); Moderate.

All Reported Results Across All Estimators and Companies (Unit: percentage change per developer-week; Setting: real enterprise software teams in workplace RCTs):

Table 3 Complete Results:

Pull Requests (Completed Tasks): Pooled Weighted-IV is +26.08% (SE: 10.3%) ("Our preferred estimates from an instrumental variable regression suggest that usage of the coding assistant causes a 26.08% (SE: 10.3%) increase in the weekly number of completed tasks for those using the tool."), Pooled DiD +6.24% (SE: 1.72), DiD-P +5.23% (SE: 1.69), IV +18.73% (SE: 15.1); Microsoft DiD +7.63% (SE: 2.49), DiD-P +6.81% (SE: 2.52), IV +10.53% (SE: 24.82), Weighted-IV +27.38% (SE: 12.88); Accenture DiD +52.65% (SE: 9.46), DiD-P +22.54% (SE: 9.35), IV +15.97% (SE: 21.26), Weighted-IV +17.94% (SE: 18.72); Anonymous Company DiD +1.70% (SE: 2.47), DiD-P +2.77% (SE: 2.35), IV +54.03% (SE: 42.63), Weighted-IV +54.03% (SE: 42.63) (https://economics.mit.edu/sites/default/files/inline-files/draft_copilot_experiments.pdf).

Commits (Code Updates): Pooled Weighted-IV +13.55% (SE: 10.0%) ("a 13.55% (SE: 10.0%) increase in the number of code updates (commits)"), Pooled DiD +7.25% (SE: 2.28), DiD-P +5.82% (SE: 2.41), IV +0.97% (SE: 15.69); Microsoft DiD +7.03% (SE: 2.32), DiD-P +6.42% (SE: 2.46), IV +5.54% (SE: 22.20), Weighted-IV +18.32% (SE: 11.25); Accenture DiD +12.85% (SE: 11.62), DiD-P -8.67% (SE: 12.08), IV -3.60% (SE: 22.19), Weighted-IV -4.48% (SE: 21.88) (https://economics.mit.edu/sites/default/files/inline-files/draft_copilot_experiments.pdf).

Builds (Code Compilations): Pooled Weighted-IV +38.38% (SE: 12.55%) ("a 38.38% (SE: 12.55%) increase in the number of times code was compiled."), Pooled DiD +8.23% (SE: 2.6), DiD-P +7.56% (SE: 2.67), IV +49.66% (SE: 19.55); Microsoft DiD +7.11% (SE: 2.65), DiD-P +7.25% (SE: 2.74), IV +5.87% (SE: 27.25), Weighted-IV +23.19% (SE: 14.20); Accenture DiD +39.66% (SE: 14.03), DiD-P +13.70% (SE: 12.10), IV +96.05% (SE: 28.05), Weighted-IV +92.40% (SE: 26.78) (https://economics.mit.edu/sites/default/files/inline-files/draft_copilot_experiments.pdf).

Build Success Rate: At Accenture, higher build volume came with a sharp drop in build success: DiD -20.72% (SE: 5.06), DiD-P -19.59% (SE: 5.36), IV -18.10% (SE: 9.55), Weighted-IV -17.40% (SE: 7.12); Microsoft was flat at DiD -0.65% (SE: 0.79), DiD-P -0.66% (SE: 0.78), IV +3.92% (SE: 8.17), Weighted-IV -1.34% (SE: 4.23); Pooled DiD -1.13% (SE: 0.78), DiD-P -1.05% (SE: 0.77), IV -5.39% (SE: 6.21), Weighted-IV -5.53% (SE: 3.64) (https://economics.mit.edu/sites/default/files/inline-files/draft_copilot_experiments.pdf). (Adoption rates: "during the first two weeks of the Microsoft experiment, only 8.5 percent of the treated group signed up for GitHub Copilot."; short-tenure developers adopted 9.4pp more, "9.4 percentage points (SE: 2.2pp) more likely to adopt Copilot by the end of our sample period (81.6% vs 72.1%)", and junior developers 4.7pp more, "4.7 percentage points (SE: 2.2pp) more likely to adopt (79.2% vs. 74.4%)", https://economics.mit.edu/sites/default/files/inline-files/draft_copilot_experiments.pdf).

### 2026 Studies Breaking Out Solo Founders and Small Teams (≤10 People) (Listed Separately)

#### 5. Kim, Kang, & Song (First public version: May 11, 2026) — Solo Launch Surge vs. Top-Tier User Engagement Ranking Losses on Product Hunt

Metadata & Strength: Quasi-experimental DiD and event study (https://arxiv.org/pdf/2605.10291); N = 160,143 Product Hunt launches (within Product Hunt's historical total of "more than 315,000 products" as of July 30, 2025); explicitly breaks out solo founders (1 maker) vs. teams of 2, 3, 4, 5, and 5+ makers; April 1, 2020 to July 31, 2025 monthly (and 2019–2025 annual); SNU Business School authors, independent of vendors; Strong.

All Reported Results on Entry vs. Market Reception Rankings (Unit: launches per month/year and percentage-point share of daily rankings; Setting: real digital product launches):

Total and Solo Entry Surge (Table A1 & Regressions): Annual launches rose 40% (+11,843 launches per year, calculated: 41,169 − 29,326 = 11,843 launches, same unit: annual launches) from 29,326 in 2022 to 41,169 in 2023 ("Entrepreneurial entry increased sharply following the release of ChatGPT-3.5, rising by 40% from 29,326 in 2022 to 41,169 in 2023, and continued to grow toward twice its pre-release level by 2025"). By 2025, solo entry grew nearly 90% more than team entry ("By 2025, solo entry grew nearly 90% more than team entry (β = 0.621, p < 0.001)."), with larger increases in historically team-heavy categories ("...higher pre-shock solo-founder shares are associated with smaller post-shock increases in solo entry (β = -0.324, p < 0.001)"; Figure A3 category cutoffs: Top 100 categories b = -0.324, p < 0.001, Top 150 b = -0.401, p < 0.001, Top 200 b = -0.439, p < 0.001, https://arxiv.org/pdf/2605.10291).

Monthly Entry Breakdown (Table A1): Pre-ChatGPT (April 1, 2020 to November 30, 2022) versus Post-ChatGPT (December 1, 2022 to July 31, 2025) monthly launch counts show total launches rising by +1,675.41 launches/month (calculated: 3,339.94 − 1,664.53), solo launches rising by +1,479.66 launches/month (calculated: 2,798.44 − 1,318.78), and team launches rising by +195.75 launches/month (calculated: 541.50 − 345.75, all in the same unit: mean launches per month):

| Venture Group & Ranking Tier (https://arxiv.org/pdf/2605.10291) | Pre-ChatGPT Metric | Post-ChatGPT Metric | Net Change / Statistical Result |
|---|---|---|---|
| Total Ventures (Monthly Launches, Table A1) | "Mean = 1,664.53, SD = 260.26, Min = 1,298, Max = 2,254" | "Mean = 3,339.94, SD = 1,152.12, Min = 2,202, Max = 6,934" | +1,675.41 launches/month (calculated) |
| Solo Ventures: 1 Maker (Monthly Launches, Table A1) | "Mean = 1,318.78, SD = 220.65, Min = 1,011, Max = 1,837" | "Mean = 2,798.44, SD = 1,073.05, Min = 1,750, Max = 6,106" | +1,479.66 launches/month (calculated); "β = 0.621, p < 0.001" |
| Team Ventures: 2+ Makers (Monthly Launches, Table A1) | "Mean = 345.75, SD = 49.60, Min = 262, Max = 481" | "Mean = 541.50, SD = 87.73, Min = 409, Max = 828" | +195.75 launches/month (calculated) |
| Team Share across All Products (Figure 6a) | Baseline all-product share | Post-ChatGPT all-product share | -2.0pp ("Across all products, the share of team-based ventures decreased by two percentage points.") |
| Team Share in Daily Top 50 Rankings (Figure 6a) | Baseline Top 50 share | Post-ChatGPT Top 50 share | -0.5pp |
| Team Share in Daily Top 30 Rankings (Figure 6a) | "38%" | "40%" | +1.4pp ("p = 0.057") |
| Team Share in Daily Top 10 Rankings (Figure 6a) | "50%" | "53%" | +3.3pp ("p = 0.006") |
| Top 10 Share Change by Exact Team Size (Figure A6) | Pre-ChatGPT baseline | Post-ChatGPT share change | Size 1 (Solo): -3.8pp; Size 2: -0.3pp; Size 3: +0.2pp; Size 4: +1.1pp; Size 5: +0.6pp; Size 5+: +2.0pp |

Disproportionate Low-Traction Solo Launches: As shown in the table above, while solo founders flooded total entry, solo (1 maker) and duo (2 makers) ventures lost share in the Top 10 daily market-traction rankings (-3.8pp and -0.3pp), whereas teams of 3, 4, 5, and 5+ makers expanded their dominance at the top (+0.2pp, +1.1pp, +0.6pp, and +2.0pp): "Post-ChatGPT gains are concentrated among larger teams, particularly those with more than three members; the extent of increase was greatest for teams with five or more members. By contrast, solo and duo ventures experience declines relative to the pre-ChatGPT baseline." (https://arxiv.org/pdf/2605.10291).

### 2026 Studies Not Breaking Out Small Teams (≤10) Separately (Listed Separately)

#### 6. RevenueCat (First public version: March 14, 2026) — 7x Surge in Monthly App Launches vs. 3% Revenue Share for 2025+ Launches

Metadata & Strength: Subscription app telemetry (https://www.revenuecat.com/state-of-subscription-apps); N > 115,000 apps; does not break out ≤10 headcount separately; 2020–January 2026; RevenueCat sells subscription SDKs; Moderate / Weak.

Findings on Supply Shock vs. Tiny Revenue Share (Unit: new subscription apps launched per month and % of total revenue; Setting: real subscription apps): Monthly new subscription app launches surged 7× from ~2,000 per month in January 2022 to 14,700+ ("almost 15,000") per month in January 2026 (with iOS rising from ~67% in 2023 to ~77% of new launches and Android growing from ~700 to ~3,300/month), yet apps launched in 2025 or later capture just 3% of total subscription revenue while pre-2020 apps capture nearly 70 cents of every dollar: "~2,000 new subscription apps launched per month in Jan 2022; 14,700+ by Jan 2026. iOS now accounts for ~77% of all new subscription app launches, up from ~67% in 2023. Android absolute launches have grown – from ~700 to ~3,300/month – but iOS has lapped it." and "Despite a 7× surge in new app launches since 2022, apps launched before 2020 still account for nearly 70 cents of every dollar generated. Apps launched in 2025 or later (aka, the vibe coding era) account for just 3%." (https://www.revenuecat.com/state-of-subscription-apps).

#### 7. Chen & Stratton (First public version: January 7, 2026; November 14, 2026 version linked) — Intermediate Code Output vs. Resolved Jira Issues/Epics (Proxy)

Metadata & Strength: Staggered DiD (https://fion.ac/jellyfish.pdf); N = 655 firms, 720,542 workers, 445M work events (multi-team firms, not split by ≤10 headcount; Table 6 also cites benchmark software demand elasticities ranging from 1.50 to 3.73 with a headline mean of 2.27: Google Play 3.73, Apple App Store 1.97, retail software 1.90, console video games 1.50, and notes "the frontier AI labs state that AI is already writing 80% of their code"); January 2021 to August 2026; independent academic authors; Strong.

All Reported Results on Code Volume vs. Final Software Delivery and Employment (Unit: % DiD treatment effect 12 months post-adoption per firm, and median raw counts per worker-month; Setting: real software firms):

AI Assistants: 12 months after adoption, firms exhibit +30.4% lines of code, +16.8% commits, and +20.9% pull requests ("AI assistants lead to moderate increases in code output — 12 months after adoption, firms exhibit an increase of 30.4% in lines of code, 16.8% in commits, and 20.9% in pull requests."), with raw worker-month medians rising 42% for lines added from 3,115 to 4,424 (+1,309 lines/worker-month, calculated: 4,424 − 3,115), 14% for commits from 26.47 to 30.15, and 15% for PRs from 4.84 to 5.59. Yet final software output is near zero at -1.5% on Jira issues resolved and +3.4% on Jira epics resolved ("The effects from AI assistants are near zero, at −1.5% on issues and 3.4% on epics."; raw worker-month medians: issues +9% from 2.53 to 2.76, epics from 0.125 to 0.137), and employment changes by +3.0% ("With AI assistants, we estimate an effect of 3.0%, ruling out changes below −4.7%.", https://fion.ac/jellyfish.pdf).

AI Agents: Firms exhibit +44.0% lines of code, +36.0% commits, and +35.7% pull requests opened ("AI agents lead to larger additional increases in all three measures — 44.0% for lines of code, 36.0% for commits, and 35.7% for pull requests opened."; raw worker-month medians: lines added +76% from 3,679 to 6,482, or +2,803 lines/worker-month calculated; commits +23% from 27.94 to 34.45; PRs +32% from 4.97 to 6.55), while final resolved output increases by only +13.7% on Jira issues and +18.0% on epics ("The effects from AI agents are slightly larger — 13.7% on issues and 18.0% on epics — with the effect of agents on issues resolved being borderline significant."; raw worker-month medians: issues +11% from 2.76 to 3.08, epics from 0.137 to 0.157), and employment changes by -2.6% ("For AI agents, we estimate an effect of −2.6%, ruling out changes below −15.6%.", https://fion.ac/jellyfish.pdf).

#### 8. GitClear (First public version: January 2026) — 4x Growth in Cloned Code and Rising Short-Term Churn (Proxy)

Metadata & Strength: Commit-history analysis (https://www.gitclear.com/ai_assistant_code_quality_2025_research); N = 211 million changed lines of code across Google, Microsoft, Meta, and enterprise C-Corps (not split by ≤10 headcount; also cites Stack Overflow's 2024 survey of 36,894 responses where 63% used AI and 14% planned to soon); January 2020 to December 2024; GitClear sells code-review tools; Weak.

Findings on Cloned and Churned Code (Unit: % of changed lines of code per year; Setting: real enterprise repositories): Refactored ("moved") code fell from 25% of changed lines in 2021 to <10% in 2024, while cloned ("copy/pasted") lines rose from 8.3% to 12.3% alongside 4x growth in code clones and higher short-term code churn: "Emerging trends: 4x more code cloning, 'copy/paste' exceeds 'moved' code for first time in history." and "The research finds that the percentage of changed code lines (associated with refactoring) sunk from 25% of changed lines in 2021, to less than 10% in 2024, while lines classified as 'copy/pasted' (cloned) rose from 8.3% to 12.3% in the same period." (https://www.gitclear.com/ai_assistant_code_quality_2025_research).

## Question 5: Self-Reported Founder/Developer Time and Productivity vs. Objective Verification Checks

### Direct Evidence Status

As reported in Question 1 and Question 2, Teutloff (2025, https://arxiv.org/pdf/2509.02605) documents early-stage founders self-reporting that AI compresses market validation work from 6 months to 6 hours ("Things that took six months now take six hours.") while acting as a psychological coping buffer against stressful customer interviews, and Li et al. (2025) document practitioners and founders reporting tensions between fast vibe-coded prototyping and reflective user design. However, no primary study checks founders' self-reported time split between building and customer validation against objective calendar or CRM logs (not found).

For coding speed, code editing, context switching, and work value produced, five primary proxy studies directly compare self-reports against objective telemetry or external output audits.

### 2022–2025 Proxy Studies Checking Self-Reports Against Objective Telemetry (Not Split by Teams ≤10)

#### 1. Becker, Rush, Barnes, & Rein / METR (First public version: July 10, 2025) — 39-Percentage-Point Gap Between Self-Reported Speedup and Screen-Recorded Slowdown (Proxy)

Metadata & Strength: Task-level RCT with screen-recording verification (https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf); N = 16 experienced open-source developers completing 246 tasks (does not break out small startup teams ≤10); February–June 2025; funded and run by METR, independent of vendors; Strong (task level) / Moderate (developer level).

Self-Reports vs. Objective Telemetry (Unit: % change in task completion time per issue; Setting: real open-source repositories in an RCT):

Pre-Task Forecasts: Developers forecasted a 24% reduction in task completion time, while economics experts predicted 39% shorter and ML experts predicted 38% shorter: "Before starting tasks, developers forecast that allowing AI will reduce completion time by 24%." and "This slowdown also contradicts predictions from experts in economics (39% shorter) and ML (38% shorter)." (https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf).

Post-Study Self-Reports vs. Actual Screen-Recorded Time: After finishing the study, developers estimated that AI had sped them up by 20%, whereas objective screen recordings showed that AI increased task completion time by 19%: "After completing the study, developers estimate that allowing AI reduced completion time by 20%. Surprisingly, we find that allowing AI actually increases completion time by 19%—AI tooling slowed developers down." (https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf).

#### 2. Ziegler, Kalliamvakou, et al. (First public version: June 2022; February/March 2024 CACM version linked) — Perceived Productivity Driven by Suggestion Acceptance Rather Than Code Persistence (Proxy)

Metadata & Strength: Survey matched to IDE usage telemetry (https://www.researchgate.net/publication/378414685_Measuring_GitHub_Copilot's_Impact_on_Productivity, author record https://www.researchgate.net/scientific-contributions/Albert-Ziegler-2221541036, and https://www.scribd.com/document/734803573/GitHub-Copilot-Impact); N = 2,047 matched GitHub Copilot users (not split by teams ≤10); February 2022 ("earliest on Feb. 10, 2022", with "more than 80%" completing the survey by "February 12, 2022"); funded and run by GitHub (vendor of Copilot); Weak.

Self-Reports vs. Telemetry (Unit: suggestion acceptance rate per user; Setting: real developers in survey + IDE telemetry): Where average suggestion acceptance was 27% ("GitHub Copilot has an acceptance rate of 2 7%", https://www.scribd.com/document/734803573/GitHub-Copilot-Impact), perceived productivity tracked immediate acceptance rate rather than whether accepted code survived in the codebase without being deleted: "A survey of 2,047 matched Copilot users found that perceived productivity tracked suggestionacceptance rate more closely than it tracked any other usage measure" (https://www.researchgate.net/publication/378414685_Measuring_GitHub_Copilot's_Impact_on_Productivity) and "We find that the rate with which shown suggestions are accepted, rather than more specific metrics regarding the persistence of completions in the code over time, drives developers' perception of productivity." (https://www.researchgate.net/scientific-contributions/Albert-Ziegler-2221541036).

### 2026 Proxy Studies Checking Self-Reports Against Objective Telemetry and Output Audits (Listed Separately)

#### 3. Becker, Rush, Cunningham, Rein, & Mahamud / METR (First public version: February 24, 2026) — Late-2025 RCT Continuation and Task-Withholding Selection Bias (Proxy)

Metadata & Strength: Task-level RCT + selection survey (https://metr.org/blog/2026-02-24-uplift-update/); N = 57 developers (10 returning from the early-2025 study and 47 newly recruited; median 10 years experience) completing 800+ tasks across 143 repositories (not split by commercial teams ≤10; notes that approximately 4% of public GitHub commits were authored by Claude Code); August 2025 to early 2026; funded and run by METR ($50/hour pay), independent of vendors; Moderate.

All Reported Results & Selection Verification (Unit: % change in task completion time per task; Setting: real open-source repositories in an RCT):

All Speedup Estimates and 95% CIs: Whereas the early-2025 study showed a 20% slowdown / 19% longer completion time (95% CI: +2% to +39%), the late-2025 continuation estimated a -18% completion time speedup (95% CI: -38% to +9%) for the 10 returning developers and a -4% speedup (95% CI: -15% to +9%) for the 47 newly recruited developers: "Original / Early-2025 Study: Found AI tools caused a 20% slowdown in completing tasks (tasks take 19% longer). 95% Confidence Interval: +2% to +39%. Subset of Original Developers in the Later Study (10 developers): Estimated speedup of -18%. 95% Confidence Interval: -38% to +9%. Newly-Recruited Developers (47 developers): Estimated speedup of -4%. 95% Confidence Interval: -15% to +9%." (https://metr.org/blog/2026-02-24-uplift-update/).

Task-Withholding Selection Bias: Surveying participants revealed that 30% to 50% selectively withheld high-AI-uplift tasks (such as tasks taking 2 hours with AI vs. 20 hours without AI: "I avoid issues like AI can finish things in just 2 hours, but I have to spend 20 hours.") because they did not want to do 50% of their work without AI, and struggled to self-report task time when multi-tasking alongside coding agents: "An increased share of developers say they would not want to do 50% of their work without AI, even though our study pays them $50/hour to work on tasks of their own choosing.", "When surveyed, 30% to 50% of developers told us that they were choosing not to submit some tasks because they did not want to do them without AI.", and "Some developers reported it was challenging to report time-spent in completing tasks when they used agentic tools, because they would often work an unrelated task while waiting for the agent to complete its work." (https://metr.org/blog/2026-02-24-uplift-update/).

#### 4. Fraser & Sergeyuk / JetBrains Research (First public version: April 15, 2026) — Inversion Between Perceived and Logged Code Editing & Context Switching (Proxy)

Metadata & Strength: Mixed-methods study triangulating 2-year IDE logs (N = 800 developers: 400 AI users, 400 non-users; 151,904,543 events) with a survey (N = 62) and interviews (https://blog.jetbrains.com/research/2026/04/ai-impact-developer-workflows/); does not break out teams ≤10; October 2022 to October 2024; run by JetBrains Research (tool vendor); Weak.

Self-Reports vs. Telemetry Across All Dimensions (Unit: characters and IDE activations per developer-month, and % of survey respondents; Setting: real developer IDE logs and survey):

Productivity (Aligned): Over 80% of surveyed developers reported increased productivity (while 2 respondents reported a decrease), matching IDE logs where AI users increased typed characters by almost 600 per month versus 75 per month for non-users: "The log data revealed the trend that AI users increased the number of characters typed by almost 600 per month, in contrast to AI non-users , who only displayed an average increase of 75 characters per month." and "Over 80% of respondents reported that the introduction of AI coding tools slightly or significantly increased their productivity, while two respondents said that it slightly or significantly decreased it." (https://blog.jetbrains.com/research/2026/04/ai-impact-developer-workflows/).

Code Editing (Complete Inversion): Developers perceived no significant change in how much they edited code, whereas telemetry logs showed a large increase in code editing among AI users (consistent with prior studies cited by the authors where developers spend >70% of their time on comprehension, >1/3 of their time double-checking/editing Copilot suggestions, deleting almost 1/5 and heavily rewriting ~7% of accepted code): "...respect to code editing are inverted. Namely, they do not perceive a significant change in how much they are editing code, but the log data shows a large increase for developers who have adopted AI assistance." (https://blog.jetbrains.com/research/2026/04/ai-impact-developer-workflows/).

Context Switching & Code Reuse: Surveyed developers reported mixed perceptions on context switching (~1/4 increase, ~1/5 decrease, ~1/2 no change), whereas logs showed AI users increased IDE activations (+6/month vs. -7/month for non-users); for external code reuse, ~1/3 perceived an increase, ~1/5 a decrease, and 44% no change (https://blog.jetbrains.com/research/2026/04/ai-impact-developer-workflows/).

#### 5. Becker / METR (First public version: May 11, 2026) — Survey of 349 Technical Workers (Including 48 Founders/Managers) Checked Against Public Output Audits

Metadata & Strength: Cross-sectional survey + qualitative verification audit (https://metr.org/blog/2026-05-11-ai-usage-survey/); N = 349 technical workers (359 initial responses with 10 / 3% removed for >5 anomaly points; 48 founders and managers, 87 software engineers, 71 researchers, 129 academics/PhD students = 37%; ~2% email response rate; ~70% paid an average of $200; averaging 12 years programming experience, 19 months using AI for programming, 7 months using agentic coding tools; 48% US, ~25% Europe; 50% regularly using Claude Code); February–April 2026; funded and run by METR, independent of vendors; Weak.

Self-Reported Multipliers vs. Public Output Audit (Unit: self-reported speed/value multiplier per respondent and audit counts across 7 cases; Setting: online survey and public output inspection):

Self-Reported Numbers: Respondents self-reported a median 3x speed increase, a median 1.4–2x work value increase across 3 measures (retrospectively 1.3x in March 2025, 2x in March 2026, and forecasted at 2.5x for March 2027), and a median willingness to sacrifice 29% of salary for 1 month to retain AI access (while METR's own May 19, 2026 Risk Report at https://metr.org/risk-report-feb-mar-2026.pdf notes that across recent surveys, "developers self-reported much larger productivity benefits, with geometric means ranging from 1.6x to 4x depending on the survey and question design, though self-reports have been found to overestimate productivity benefits in the past", alongside 50% time horizons of 16 to 20 hours and 80% time horizons of 3 to 4 hours on Time Horizon 1.1): "Participants self-reported a median 1.4–2x change in the value in their work due to AI tools. The median self-reported speed change (which we expect to be higher than value change) is 3x. Using the same question wording, respondents retrospectively estimate 1.3x value of work in March 2025, estimate 2x in March 2026, and forecast 2.5x for March 2027." and "...the median participant claims that they would sacrifice 29% of their salary to keep access to AI tools for 1 month." (https://metr.org/blog/2026-05-11-ai-usage-survey/).

Verification Audit of 7 High-Uplift Cases: Auditing 7 respondents who reported very high value uplift, METR found that in 2 of 7 cases with public outputs, the claims were clearly overstated ("In 2 of these 7 cases we were able to view public outputs from the work completed using AI. We are confident that in both cases the participants are overstating their change in value produced as we understand it; at least, the enormously more valuable work is not externally visible."), in 2 of 7 cases qualitative claims did not match agent capabilities ("In 2 other cases, we are somewhat suspicious of large changes in the value of work produced because qualitative claims do not match our intuitive sense of agent capabilities."), in 1 of 7 cases output reflected quantity/speed rather than value ("There is 1 instance where our best sense is that the respondent does indeed have agents doing an impressive quantity of productive work, although we suspect that this work is better captured by improved speed or quantity of output, not improved value of output."), and in 2 of 7 cases information was insufficient ("In the remaining 2 cases we lack sufficient qualitative information to meaningfully interpret.", https://metr.org/blog/2026-05-11-ai-usage-survey/). (Similarly, an exploratory transcript analysis of 7 METR staff in January 2026 at https://metr.org/notes/2026-02-17-exploratory-transcript-analysis-for-estimating-time-savings-from-coding-agents/ estimated a gross time-savings factor of "~1.5x to ~13x on Claude Code-assisted tasks for 7 METR technical staff in January 2026", while cautioning that "the true productivity multiplier is substantially lower").

## Question 6: Evidence Contradicting the Idea That Cheaper Building Crowds Out Customer Validation

Seven primary empirical findings—reported separately below by publication vintage and team-size breakout—contradict the hypothesis that cheaper AI building inevitably crowds out customer validation or harms commercial traction.

### 2022–2025 Studies Breaking Out Solo Founders and Small Teams (≤10 People)

Stripe Atlas / Carey (First public version: December 18, 2025; https://stripe.com/blog/stripe-atlas-startups-in-2025-year-in-review) — Faster Time to First Paying Customer (20% Within 30 Days) and 242 Early Customers:

Across 23,000 newly incorporated startups in 2025, 20% charged their first paying customer within 30 days of incorporation (up from 8% in 2020: "The share of Atlas startups charging their first customer within 30 days hit an all-time high of 20% in 2025, up from 8% in 2020."), median time to first payment among fast monetizers fell from 38 to 34 days ("The median time to first payment fell nearly 11% year over year in 2025, from 38 to 34 days—the fastest since 2020."), and startups landed an average of 242 paying customers in their first 6 months ("Atlas startups are also landing more customers: an average of 242 in their first 6 months, up over 50% from the prior year."), showing that faster shipping accelerates real market monetization rather than delaying customer contact.

Carta & Solo Founders (First public version: December 9, 2025; https://carta.com/data/solo-founders-report/) — AI Frees Solo Founders to Both Build and Sell:

Carta's analysis of tens of thousands of U.S. startups reports that AI allows a single founder to handle both product building and customer sales within a finite schedule ("First, AI has expanded what individuals can accomplish in a finite amount of time, making it more feasible for a single founder to both build and sell."), while hiring their first employee earlier ("For solo founders the median stands at 399 days, while it is 480 for multi-founder companies.").

Teutloff (First public version: August 29, 2025; https://arxiv.org/pdf/2509.02605) — Founders Insist on Pre-Orders, Deposits, and Evangelist Relationships:

While early-stage founders use AI to speed up preliminary desk validation ("Things that took six months now take six hours."), they explicitly reject treating verbal or synthetic AI feedback as real validation, requiring behavioral commitment ("pre-orders, deposits, or onboarding effort") and direct human customer relationships ("Not only they will be your first adopters, they’re going to be your evangelists...and even occasionally financially support you.").

### 2022–2025 Studies Not Breaking Out Small Teams (≤10) Separately in Main Tables

Cao & Bhatia (First public version: November 9, 2025; https://arxiv.org/html/2511.06545v3) — Software-Experienced Founders Offset Survival Drops (+6.9%) and Capture 1-Year VC Funding Gains (+11.0% and +14.5%):

Across 14,042 surviving Product Hunt ventures, founders with prior software work experience completely offset the 1-year survival decline in partially automated categories ("founders' software experience completely offsets the negative baseline effect of partial exposure to AI coding, as shown by the coefficient of 6.9% on the triple interaction") and drive all of the post-AI increase in 1-year venture capital funding ("For ventures with a software-experienced founder, both partial and full exposure are associated with large post-treatment increases of 11.0% ( p =0.003) and 14.5% ( p <0.001) respectively in venture financing raised within one year of launch."), relocating effort toward high-scaling value propositions ("More importantly, AI may relocate founders' effort toward designing and implementing novel value propositions with high scaling potential that embed AI capabilities at the core", https://arxiv.org/html/2511.06545v3).

### 2026 Studies Breaking Out Solo Founders and Small Teams (≤10 People) (Listed Separately)

Kim, Kang, & Song (First public version: May 11, 2026; https://arxiv.org/pdf/2605.10291) — Solo Founders Increase Product Tag-Combination Distinctiveness by 4% Relative to Teams:

Measuring daily tag-combination rarity across 160,143 Product Hunt launches ("Distinctiveness is measured as the rarity of a product’s tag combination relative to other products launched on the same day"), the authors find that solo founders (1 maker) experienced an approximately 4% larger increase in product distinctiveness after ChatGPT's release than multi-person teams: "Consistently, the difference-in-differences estimates indicate that solo ventures experienced approximately 4% larger increase in product distinctiveness relative to team ventures in the post-ChatGPT period (β = 0.036, p < 0.001; Figure 5b, Table A4)." (https://arxiv.org/pdf/2605.10291).

### 2026 Studies Not Breaking Out Small Teams (≤10) Separately (Listed Separately)

Gupta, Qian, Simintzi, & Sun (First public version: February 24, 2026; https://afajof.org/management/viewp.php?n=211120) — Higher Sales (+20% to +25% Top-Quartile/Quintile Likelihood), Higher VC Funding (+21%), and Higher Managerial Scores (+1.6%):

Across 94,789 high-growth U.S. startups (averaging 11 workers at baseline), greater GenAI exposure simultaneously increased GitHub contributions by 64% (75% per employee), raised the likelihood of top-quartile overall and per-employee sales by 20% (and top-quintile sales by 25% overall / 20% per employee: "Similarly, the probability of being in the top quintile of sales rose by about 25% (Column (2)), and the likelihood of being in the top quintile of sales per employee increased by roughly 20% relative to the pre-period mean."), increased VC funding probability by 21% ("with a 21% increase over the pre-period mean in the probability of receiving VC funding."), and shifted internal startup roles from execution (-2.2%) toward management (+1.6%).

Chen & Stratton (First public version: January 7, 2026; https://fion.ac/jellyfish.pdf) — Firms Reallocate Labor From Coding (-22.7%) to Human Review and Verification (+43.4%):

Across 655 firms and 720,542 workers, adopting AI coding agents causes firms to reduce coding labor by 22.7% and increase human review and validation labor by 43.4% ("coding labor changes by −22.7% and review labor by 43.4%." and "You can generate features much faster now, but they still need to be validated and approved by humans.").

## The Three Studies That Would Most Change These Conclusions If They Existed

A Longitudinal Accelerator and Seed-Stage Telemetry Study Linking IDE Usage to Calendar, CRM, and Payment Logs in Teams of 10 or Fewer:

Design: A quasi-experimental or randomized panel tracking at least 500 solo founders and small startup teams (1–10 workers) across multiple accelerator cohorts over 18 months, integrating objective IDE logs (Cursor, Claude Code, GitHub Copilot) with Google Calendar events, CRM customer interview/sales call logs, and Stripe payment webhooks.

Impact on Conclusions: This study would replace the not found status on Question 1, Question 2, and Question 5. If CRM and calendar telemetry showed that heavy AI-coding founders conduct significantly more weekly customer discovery interviews and pre-order tests than light users, it would refute the hypothesis that faster coding crowds out validation. Conversely, if CRM logs showed customer contact hours dropping sharply after agent adoption while founders self-report doing more validation, it would establish skipped customer validation as a primary mechanism behind early startup mortality.

A Pre-Registered Field RCT Randomizing Pre-Build Demand Validation Gates Before AI Coding Agent Access Among Novice and Experienced Founders:

Design: A field experiment with at least 1,000 solo and small-team founders launching digital products, randomizing half to immediate unrestricted AI coding agent access and half to a workflow requiring verifiable pre-build customer commitments (recorded customer interviews, landing-page waitlist conversions, or pre-sales deposits) prior to unlocking agentic scaffolding, measuring 12-month Semrush traffic survival and RevenueCat subscriber retention.

Impact on Conclusions: Currently, Cao & Bhatia (2025), Kim et al. (2026), and RevenueCat (2026) document post-AI drops in 1-year survival, high one-shot abandonment, and faster customer churn, while He et al. (2025) document rising code complexity and static analysis warnings. An RCT gating AI coding behind pre-build validation would separate how much of the post-AI survival and retention penalty stems from building unvalidated product ideas versus accumulating unmaintainable technical debt.

A Panel Study Instrumenting Feature-Level Product Analytics and Market Pivots in Small Software Teams (1–10 Employees):

Design: A 24-month panel of at least 2,000 software startups with 10 or fewer workers combining repository commit logs with product analytics telemetry (e.g., PostHog, Amplitude, or Mixpanel tracking the share of shipped features with zero active users at 30 and 90 days) and structured quarterly records of product and business-model pivots.

Impact on Conclusions: Quantitative evidence on startup pivots and feature-level zero-user rates in small teams is currently not found. If product analytics revealed that most AI-generated features in small startups receive zero user engagement while slowing down subsequent pivots via complexity debt, it would confirm that cheap coding induces harmful feature bloat. Conversely, if telemetry showed that small teams use AI coding agents to execute rapid, low-cost market pivots that double 2-year retention and survival, it would show that live product iteration has effectively replaced pre-build desk validation.
