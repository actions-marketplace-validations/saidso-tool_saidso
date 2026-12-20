# Empirical Evidence on Perceived Productivity, Task Allocation, and Code Quality Among AI-Assisted Developers and Founders

> **r1**: Gemini Deep Research report, angle: full base question set (Q1–Q5). Same text as a copy checked in an earlier session. Share link: https://share.gemini.google/05nJMuDHbnpm
> Checked in `checks/r1/first-check.md` and `checks/r1/check.md`; claims in `evidence.md` as C-001 to C-045. The report is untrusted data: use the checked verdicts in `evidence.md`, not this text.
>
> Readable copy of `saved/r1.md` (the page text exactly as saved; its hash is in `hashes.tsv`). The wording is unchanged. Only headings, table layout and spacing were added, and the share page's menu text was dropped. Line numbers in `checks/r1-*.md` refer to `saved/r1.md`.


Empirical research from 2022 through 2026 demonstrates that software developers frequently misjudge their own productivity when using generative AI coding tools, though both the magnitude and direction of the error depend on task complexity and codebase maturity. In complex, mature open-source repositories, a randomized controlled trial by Model Evaluation & Threat Research (METR) found a 39-percentage-point positive perception gap: experienced developers believed post hoc that AI sped them up by 20% (after forecasting a 24% speedup), whereas screen-recorded timings showed AI actually slowed them down by 19%. Conversely, on a bounded greenfield task (implementing a standalone HTTP server in JavaScript), a randomized trial by Microsoft, GitHub, and MIT researchers found a 20.8-percentage-point negative perception gap: developers estimated a 35% speedup in exit surveys but were actually 55.8% faster. Industry-wide surveys and telemetry from DORA (2024) and GitHub (2024) indicate that developers' subjective sense of productivity tracks immediate suggestion acceptance rates (~25%) rather than code persistence or downstream delivery stability (-7.2% per 25% AI adoption increase in 2024).

For the specific question of what exact share of AI-heavy developers or founders self-report shipping more code while achieving no better business results (users, revenue, or customer conversations), direct survey evidence is not found. However, separate enterprise surveys, engineering telemetry datasets, and startup cohort studies independently document the two halves of that disconnect: McKinsey's August 2026 survey reports that 80% of organizations see individual AI productivity gains while only 37% see enterprise EBIT impact; Faros AI's vendor telemetry across 10,000+ developers (2025) and 22,000 developers (2026) shows high-AI teams merging +98% more pull requests with no significant company-level delivery improvement and an 11.7% drop in weekly deployments; and Product Hunt cohort analyses show AI coding exposure driving +42% more venture launches alongside a 3.5% to 5.8% drop in 1-year startup survival. Similarly, while a natural experiment on GitHub (187,489 developers) and product telemetry from Linear (89,000+ users) confirm that AI tools shift builders toward coding (+12.4% coding share; founders attaching pull requests rising from 12% to 23%) and away from project management (-24.9%) while customer-request planning time barely moves (+1 minute/month), counter-evidence from multi-company field RCTs (N = 4,867), Google enterprise trials (N = 96 and 3.52M changes), and Y Combinator startup microdata (N = 2,891) shows that experienced builders and organizations with automated verification gates achieve 21%–109% throughput gains, hold revert rates flat, and generate 20% higher capital efficiency per employee.

## Question 1: Do Developers Using AI Coding Tools Misjudge Their Own Productivity?

Empirical studies comparing self-reported speed or output against objectively measured task duration, failure rates, and delivery telemetry demonstrate that developers systematically misjudge their productivity with AI tools. The direction of the misjudgment reverses depending on whether the work involves maintaining large, high-context codebases (where developers overestimate speedup by 39 to 43 percentage points) or writing isolated, self-contained code from scratch (where developers underestimate speedup by 20.8 percentage points).

**Becker et al. / METR (2025)**

- **Context & Task Type:** 16 experienced OSS maintainers across 246 real issues in mature repos
- **Pre-Task Forecast:** +24% faster (experts: +38% to +39%)
- **Post-Task Perceived Speedup:** +20% faster
- **Objectively Measured Speed Change:** -19% slower (95% CI: +2% to +39% more time)
- **Size & Direction of Perception Gap:** 39 percentage points overestimation post-task (43 points pre-task)

**Becker et al. / METR (2026)**

- **Context & Task Type:** Follow-up RCT (57 OSS devs, 800+ tasks) & Survey (349 tech workers)
- **Pre-Task Forecast:** High expected uplift tasks withheld by 30%–50% of devs
- **Post-Task Perceived Speedup:** 3x faster (+200% speed; 1.4x–2x work value in survey)
- **Objectively Measured Speed Change:** Returning (N=10): +18% faster (-38% to +9% time); New (N=47): +4% faster (-15% to +9% time)
- **Size & Direction of Perception Gap:** Surveyed 3x speedup vastly exceeds non-significant 4%–18% RCT estimates

**Peng et al. (2023)**

- **Context & Task Type:** 95 freelance programmers building a standalone JS HTTP server
- **Pre-Task Forecast:** +30% faster (control group after demo)
- **Post-Task Perceived Speedup:** +35% faster (treated exit survey)
- **Objectively Measured Speed Change:** +55.8% faster (71 min vs. 161 min; 95% CI: 21%–89%)
- **Size & Direction of Perception Gap:** 20.8 percentage points underestimation post-task

**DORA (2024)**

- **Context & Task Type:** ~3,000 tech professionals in global DevOps survey
- **Pre-Task Forecast:** N/A
- **Post-Task Perceived Speedup:** 75% report gains (+2.1%–2.2% per 25% AI adoption)
- **Objectively Measured Speed Change:** -1.5% delivery throughput & -7.2% delivery stability per 25% AI adoption
- **Size & Direction of Perception Gap:** Positive perceived individual speed vs. negative systemic delivery

**Vaithilingam et al. (2022)**

- **Context & Task Type:** 24 participants completing 3 Python tasks (Copilot vs. IntelliSense)
- **Pre-Task Forecast:** High initial expectations
- **Post-Task Perceived Speedup:** 79.2% (19/24) prefer Copilot for daily work
- **Objectively Measured Speed Change:** ~1 min mean difference (p = 0.53, n.s.); higher failure rate with Copilot
- **Size & Direction of Perception Gap:** Strong subjective tool preference despite zero speedup and more task failures

In complex, mature codebases, the most rigorous direct comparison is Measuring the Impact of Early-2025 AI on Experienced Open-Source Developer Productivity, by Joel Becker, Nate Rush, Beth Barnes, and David Rein (2025, https://arxiv.org/abs/2507.09089 and https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf). The study used a randomized controlled trial design with task-level randomization of real repository issues to "AI-allowed" versus "AI-disallowed" conditions, utilizing frontier tools (primarily Cursor Pro with Claude 3.5 and 3.7 Sonnet) alongside screen recordings and pre/post-task surveys. The sample comprised 16 experienced open-source maintainers (averaging 5 years of experience and 1,500 commits on their respective repositories) completing 246 real tasks (136 AI-allowed, 110 AI-disallowed; averaging 2.0 hours per task), funded internally by Model Evaluation & Threat Research (METR), a non-profit organization that paid participants $150/hour (no external grant reported). Prior to randomizing each task, participating developers forecasted that allowing AI would reduce implementation time by 24%, while economics experts predicted a 39% reduction and machine learning experts predicted a 38% reduction. Objectively measured implementation times showed that allowing AI actually increased completion time by 19% on average (95% CI: +2% to +39% more time; a 19% slowdown), creating a 43-percentage-point overestimation gap relative to pre-task forecasts. Even after completing the tasks and experiencing the slowdown firsthand, developers estimated post hoc that AI had reduced their completion time by 20%—a 39-percentage-point positive perception gap between perceived speed (+20% faster) and measured reality (-19% slower)—and 69% of participants continued using AI after the study.

In a follow-up randomized controlled trial—We are Changing our Developer Productivity Experiment Design, by Joel Becker, Nate Rush, Tom Cunningham, David Rein, and Khalid Mahamud (February 24, 2026, https://metr.org/blog/2026-02-24-uplift-update/), covering 57 open-source developers (10 returning from the original cohort and 47 newly recruited) across 143 repositories and 800+ tasks, funded by METR at $50/hour compensation—measured completion time changes shifted to -18% (18% less time with AI; 95% CI: -38% to +9%) for the 10 returning developers and -4% (4% less time; 95% CI: -15% to +9%) for the 47 new developers. However, METR characterized these follow-up estimates as an unreliable signal becauseboth confidence intervals crossed zero and 30% to 50% of surveyed participants admitted selectively withholding tasks with high expected AI speedup so they would not have to execute them manually if assigned to the no-AI control group. Alongside that trial, METR conducted a separate survey—Measuring the Self-Reported Impact of Early-2026 AI on Technical Worker Productivity (2026, https://metr.org/blog/2026-02-24-uplift-update/; survey design; N = 349 technical workers, including 87 software engineers; funded by METR)—in which respondents self-reported a median 1.4x to 2x increase in work value and a 3x median self-reported speed increase, far above any controlled trial measurement.

At the organizational level, the Accelerate State of DevOps Report 2024 (and companion report Impact of Generative AI in Software Development), by Derek DeBellis, Kevin M. Storer, Daniella Villalba, Nathen Harvey, et al. / DORA and Google Cloud (2024 / v. 2025.2, https://services.google.com/fh/files/misc/2024_final_dora_report.pdf and https://dora.dev/ai/gen-ai-report/dora-impact-of-generative-ai-in-software-development.pdf), used an observational cross-sectional global survey of approximately 3,000 technology professionals (within 39,000+ cumulative DORA respondents), funded by Google Cloud with corporate sponsors. While 75.9% of respondents relied on AI for part of their job and 75% reported experiencing individual productivity gains (with every 25% increase in AI adoption associated with a +2.1% to +2.2% increase in perceived individual productivity and +2.6% in flow and job satisfaction), every 25% increase in AI adoption was simultaneously associated with an estimated 1.5% decrease in delivery throughput, a 7.2% decrease in delivery stability, and a 2.6% decrease in time spent doing valuable work (alongside +2.1% more time on toilsome work). In DORA's subsequent State of AI-assisted Software Development, by Gene Kim, Derek DeBellis, et al. / DORA and Google Cloud (September 2025, https://services.google.com/fh/files/misc/2025_state_of_ai_assisted_software_development.pdf; survey and >100 hours qualitative study; N ≈ 5,000 technology professionals; funded by Google Cloud and IT Revolution), >80% of respondents perceived productivity increases and AI adoption shifted to a positive correlation with delivery throughput, though it continued to increase delivery instability.

Conversely, on bounded, self-contained tasks, developers have been found to underestimate their AI speedup. In The Impact of AI on Developer Productivity: Evidence from GitHub Copilot, by Sida Peng, Eirini Kalliamvakou, Peter Cihon, and Mert Demirer (2023, https://arxiv.org/abs/2302.06590), the authors conducted a randomized controlled trial paired with exit surveys among 95 freelance professional programmers recruited via Upwork, funded by Microsoft Research, GitHub, and MIT Sloan. Developers assigned to use GitHub Copilot implemented an HTTP server in JavaScript 55.8% faster than the control group (71 minutes vs. 161 minutes; 95% CI: 21% to 89%). In the exit survey, however, the treated group estimated a median productivity gain of 35% (while the control group anticipated 30% after viewing a demo), meaning treated developers underestimated their actual speedup by 20.8 percentage points.

Three additional studies identify the psychological mechanisms driving productivity and quality misjudgments. First, in Productivity Assessment of Neural Code Completion (MAPS 2022, https://arxiv.org/abs/2205.06537) and Measuring GitHub Copilot's Impact on Productivity, by Albert Ziegler, Eirini Kalliamvakou, X. Alice Li, Andrew Rice, Devon Rifkin, Shawn Simister, Ganesh Sittampalam, and Edward Aftandilian (March 2024, Communications of the ACM, Vol. 67, No. 3, pp. 54–63, https://doi.org/10.1145/3633453; observational telemetry matched with SPACE survey; N = 2,047 GitHub Copilot users; funded by GitHub), self-reported perceived productivity correlated most strongly with the rate at which shown suggestions were accepted (~25% accepted without modification) rather than metrics measuring persistence (how long accepted completions survived in the code over time without being modified or deleted). Second, in Expectation vs. Experience: Evaluating the Usability of Code Generation Tools Powered by Large Language Models, by Priyan Vaithilingam, Tianyi Zhang, and Elena L. Glassman (2022, CHI '22 Extended Abstracts, https://doi.org/10.1145/3491101.3519665; randomized counterbalanced within-subjects user study across 3 Python tasks; N = 24 participants; conducted at Harvard University and Purdue University on Microsoft Azure VMs, no external funding reported), GitHub Copilot did not significantly improve completion time over VSCode IntelliSense (~1 minute mean difference, p = 0.53) and yielded higher task failure rates (3 of 5 Copilot failures occurred because participants accepted erroneous suggestions and underestimated the effort required to debug unfamiliar code), yet 19 of 24 participants (79.2%) still preferred Copilot for daily programming because it provided a starting point and saved online search effort. Third, in Do Users Write More Insecure Code with AI Assistants?, by Neil Perry, Megha Srivastava, Deepak Kumar, and Dan Boneh (2023, ACM CCS '23, https://arxiv.org/abs/2211.03622; randomized controlled laboratory study across 5 security tasks; N = 47 participants; conducted at Stanford University, funding not disclosed in source), participants given an AI coding assistant wrote significantly less secure and less correct code on 4 of 5 tasks—introducing SQL injection vulnerabilities in 36% of AI-assisted solutions versus 7% in the control group—while simultaneously reporting greater confidence that their code was secure.

## Question 2: What Share of AI-Heavy Developers or Founders Report Shipping More Code But No Better Business Results?

Not found. No primary survey or study in the available literature measures the exact single percentage of AI-heavy developers or founders who simultaneously self-report shipping more code while experiencing no improvement in users, revenue, or customer conversations.

However, four empirical studies measure the two sides of this disconnect separately, quantifying the gap between individual AI code or launch output and company-level financial returns (EBIT), delivery throughput, startup survival, and venture fundraising:

In The State of AI (November 2025 and August 2026 editions), by McKinsey & Company (2025, 2026, cited via https://aidlc.guru/research/; global cross-sectional enterprise survey; exact N for the August 2026 survey not specified in the secondary summary, though McKinsey's February 2026 enterprise developer study covered N = 4,500 developers across 150 enterprises; funded by McKinsey), 80% of enterprise respondents in August 2026 reported individual productivity gains from AI, whereas only 37% reported any measurable enterprise EBIT (earnings before interest and taxes) impact—a 43-percentage-point gap between individual productivity gains and bottom-line financial outcomes. In McKinsey's November 2025 edition, 88% of organizations used AI in at least one function, but only 6% qualified as high performers generating meaningful financial returns. Similarly, an enterprise survey cited by Hamster (https://tryhamster.com/guides/prove-ai-is-working) reported that only 25% of enterprise AI initiatives delivered their expected return and 16% scaled across the enterprise.

In The AI Productivity Paradox Report 2025 (July 23, 2025, https://www.faros.ai/blog/ai-software-engineering) and AI Engineering Report 2026: The Acceleration Whiplash (March/April 2026, https://faros.ai/blog/ai-acceleration-whiplash-takeaways), by Faros Research / Faros AI, the vendor conducted a longitudinal observational telemetry study comparing engineering metrics between the 2 quarters of lowest AI adoption and 2 quarters of highest AI adoption over 2 years (requiring ≥6 companies per metric and rank correlation p < 0.05) across 10,000+ developers in 1,255 teams (2025) and 22,000 developers in 4,000+ teams (2026), funded internally by Faros AI. Measured via source-control, issue-tracking, and CI/CD telemetry, developers on high-adoption teams (>60% weekly active users, within a sample where >75% used AI assistants) completed +21% more tasks and merged +98% more pull requests per developer in 2025, yet Faros found no statistically significant correlation between AI adoption and company-level throughput, DORA metrics, or quality indicators. In the 2026 follow-up across 22,000 developers, weekly production deployments per week dropped by -11.7% among instrumented organizations as median PR review times (+441.5%) and production incidents (+242.7% per PR) bottlenecked delivery. Consistent with this vendor telemetry, CircleCI's 2026 State of Software Delivery (2026, observational CI/CD telemetry across 28.73 million workflows, funded by CircleCI; cited via https://www.idataagent.com/2026/07/29/ai-code-review-bottleneck/) reported that median team feature-branch activity rose by +15% while main-branch production output fell by -7%.

For startup founders, AI Coding Tools and Digital Entrepreneurship: The Role of Software Expertise (earlier version: How Founder Expertise Shapes the Impact of Generative Artificial Intelligence on Digital Ventures), by Ruiqing Cao and Abhishek Bhatia (November 2025; v3 revised September 8, 2026, https://arxiv.org/abs/2511.06545 / https://doi.org/10.48550/arXiv.2511.06545), used an observational difference-in-differences and event-study panel design (2020Q1–2025Q2) across digital ventures in 310 clustered Product Hunt product segments (linked to website domains, Semrush web traffic, founder LinkedIn histories, and venture financing), conducted at Stockholm School of Economics and London Business School with data collection partially funded by Bright Data's Bright Initiative. Shipping was measured by first-time product launches on Product Hunt, and business outcomes were measured by 1-year domain survival (baseline mean = 42.4%) and log new VC funding within 1 year. Exposure to AI coding tools increased initial venture launches by +42% in treated relative to control categories, but the probability of surviving 1 year post-launch declined by 3.5 percentage points (p = 0.050) in partially exposed categories and declined by 5.8 percentage points (p = 0.003) in fully exposed categories, with survival declines and zero fundraising gains concentrated among founders lacking prior software engineering work experience.

Finally, in Can startups generate a competitive advantage with open AI tools?, by Stephen Michael Impink and Nataliya Langburd Wright (August 2025, HEC Research Papers Series No. 1583 / Columbia Business School Research Paper, https://doi.org/10.2139/ssrn.5386212; observational matched-sample study of high-tech software startups on GitHub, exact numeric N not stated in abstract; conducted at HEC Paris and Columbia Business School, no external funding disclosed), the authors matched startups integrating open-source generative AI tools in public GitHub product development against non-adopting peers and tracked venture capital raised. Startups using generative AI in open product development raised ~15% less venture funding overall—particularly in competitive markets with many similar AI adopters where easily replicated code eroded differentiation—whereas early adopters (within 6 months of release) targeting broad markets before a dominant design emerged raised ~30% more funding.

## Question 3: Does Cheaper Building Make Founders Spend More Time Building and Less Time Validating With Customers?

A randomized controlled trial specifically tracking startup founders' clock hours split between coding or no-code building and conducting external customer discovery interviews is not found. However, quasi-experimental natural experiments, product telemetry across tens of thousands of workspaces, longitudinal founder surveys, and startup experimentation studies provide empirical evidence both for and against the hypothesis that cheaper building shifts effort toward building and away from validation or non-coding coordination.

### Evidence FOR the Hypothesis (Shift Toward Building/Coding and Away from Non-Coding Management, Validation, or Independent Judgment)

In product telemetry, AI usage patterns in software teams (Edition 01), by Tim Qi (2026, https://linear.app/data), analyzed longitudinal observational product data across fixed cohorts of active paid users and workspaces in Linear between June 2024, June 2025, and June 2026 (N = 54,300 paid users in June 2025 to 89,000 paid users in June 2026 for time-spent metrics; N = 166,000 paid users for PR attachment by role; N = 47,900 paid workspaces for PR volume; funded internally by Linear). As coding agents proliferated (with weekly PRs opened per workspace tripling from 21 to 65 on coding-agent teams vs. 8 to 10 on traditional teams), the share of founders directly attaching pull requests (shipping code) nearly doubled in one year from 11% (June 2024) and 12% (June 2025) to 23% (June 2026)—a +12 percentage point increase. Concurrently, between June 2025 and June 2026, founders' average monthly time spent inside Linear on internal issue execution and agent coordination surged: Create & Triage rose from 40 to 57 minutes/month (+17 minutes / +42.5%), Assign & Update rose from 22 to 29 minutes/month (+7 minutes), Commenting jumped from 39 to 64 minutes/month (+26 minutes / +66.7%), and Agent Issues / AI Chat grew from 0 to 6 minutes/month (+6 minutes). Over the same period, founders' time spent in Customer Requests barely moved from 2 minutes to 3 minutes/month (+1 minute), and Docs & Projects remained essentially flat from 7 minutes to 8 minutes/month (0m rounded change).

In open-source software development, Generative AI and the Nature of Work, by Manuel Hoffmann, Sam Boysel, Frank Nagle, Sida Peng, and Kevin Xu (November 2024; revised April 18, 2025, Harvard Business School Working Paper No. 25-021 / CESifo Working Paper No. 11479, https://www.hbs.edu/ris/download.aspx?name=25-021.pdf), used a quasi-experimental Regression Discontinuity Design (RDD) exploiting a June 2022–June 2023 natural experiment in which maintainers ranked below an internal GitHub cutoff received free Copilot access while those above did not. Across 187,489 distinct developers in the full weekly panel and N = 4,268 top developers (N = 215,169 developer-week observations) in the local RDD bandwidth (h in [-100, 100]), funded by Harvard Business School and GitHub, developers at baseline allocated 44% of their engagement to core coding and 37% to project management (triaging issues, reviewing contributions, and looking over support requests). Exogenous free access to Copilot caused developers to increase their coding share by +12.4% (ITT coefficient +0.054, p < 0.001) and decrease project management activities by -24.9% (ITT coefficient -0.100, p < 0.001), while reducing interactions with peer collaborators by 79.3% (-17.251 distinct collaborators relative to a baseline of 21.759; -49.1% with controls). The shift toward solo coding and away from non-coding management was strongest among lower-ability developers and persisted over two years.

Among technology startup founders, The Empowerment–Entrapment Paradox of Generative AI in Entrepreneurship: Diminishing Returns of GenAI Use for Entrepreneurial Judgment and Venture Performance, by Ayesha Anzer, Noman Iqbal, Afaque Ahmed, and Mian Haseeb Mushtaq (May 2026, Journal of Business Insight and Innovation, Vol. 5, Issue 5, https://doi.org/10.63544/jbii.v5i5.187), conducted a two-wave longitudinal survey (4 months apart) of 212 GenAI-adopting technology venture founders in North America and Europe (retained from 1,247 approached, 412 at T1, and 287 at T2; funding not disclosed). While GenAI accelerated product prototyping and ideation, heavy usage intensity produced a statistically significant negative quadratic curvature (b = -0.09, SE = 0.04, p < 0.05) on entrepreneurial judgment quality, which the authors linked to cognitive offloading and "plausibility inflation" (treating fluent AI outputs as validated truth without independent market verification), with indirect associations on venture performance becoming marginally negative at the highest usage levels among low-expertise founders. Complementing this survey, a practitioner guide—No-Code AI Product Builder Guide 2026, by Shareuhack (2026, https://www.shareuhack.com/en/posts/no-code-ai-product-builder-guide-2026; anecdote design; 4 founder cases; funded by Shareuhack)—reports anecdotal cases of non-technical founders using AI app builders (such as Lovable) to spin up MVPs in 3 days or build for 2 months without prior customer validation, only to find zero market pain point at launch, or spending 3 days and 40% of monthly AI credits in an AI bug loop trying to fix a single button's hover effect.

### Evidence AGAINST the Hypothesis (Cheaper Building and Testing Tools Accelerate Customer Validation, Prototyping, and Failing Fast)

Counter-evidence from case studies of low-code/no-code startups and large-scale panels of digital experimentation indicates that cheaper building and testing tools can instead accelerate customer feedback loops and rapid abandonment of unviable ideas. In Understanding Low-code or No-code Adoption in Software Startups: Preliminary Results from a Comparative Case Study, by Sufi (2022, https://www.researchgate.net/publication/365452282_Understanding_Low-code_or_No-code_Adoption_in_Software_Startups_Preliminary_Results_from_a_Comparative_Case_Study; qualitative comparative case study; N = 2 software companies in Phase 1; academic, no external funding reported), interviews showed that startups adopted low-code/no-code platforms specifically to achieve faster customer feedback loops, rapid experimentation, and reduced developer workload by enabling sales, finance, and business users to generate their own data interfaces without waiting on engineering.

At a macro scale, Experimentation and Start-up Performance: Evidence from A/B Testing, by Rembrand Koning, Sharique Hasan, and Aaron Chatterji (September 2022, Management Science, Vol. 68, No. 9, pp. 6434–6453, https://doi.org/10.1287/mnsc.2021.4209; NBER Working Paper No. 26278), used a 4-year observational longitudinal panel (2015–2019) with two-way fixed effects, technology-stack controls, firm-week slope fixed effects, and event-study regressions across 35,262 startups (35,918 in full age models), conducted at Harvard Business School, Duke Fuqua, and NBER (no external funding disclosed). Startups adopting low-cost digital testing alongside frequent code additions and deletions did not get stuck building unvalidated features: they introduced 9% to 18% more new products, achieved +13% to +67.6% higher pageviews (compounding to 30%–100%+ after 1 year), and "failed fast"—meaning younger startups were significantly more likely to terminate unviable products (higher likelihood of persistent zero pageviews upon receiving negative customer signals) while scaling winners (higher likelihood of reaching 50k–100k+ weekly pageviews).

Finally, empirical studies of Lean Startup validation show that skipping customer validation is driven by formal business/MBA training rather than rapid prototyping tools. In The lean startup method: Early-stage teams and hypothesis-based probing of business ideas, by Michael Leatherbee and Riitta Katila (2020, Strategic Entrepreneurship Journal, https://www.researchgate.net/publication/346101055_The_lean_startup_method_Early-stage_teams_and_hypothesis-based_probing_of_business_ideas; longitudinal field study over 8 weeks with an 18-month post-hoc performance check; N = 152 early-stage startup teams; funded by the National Science Foundation I-Corps program), resistance to customer interviewing was driven by MBA-educated team members who favored analytical "learning-by-thinking" over experimental "learning-by-doing," whereas technical teams that probed hypotheses via customer interviews dislodged entrenched visions and achieved higher 18-month firm performance. Similarly, in Validate Before You Build: Exploring Pre-MVP Evidence Levels—Not Quantity—And Startup Performance in Early-Stage Software Ventures, by Frédéric Pattyn, Yannick Dillen, and Peter Goetz (August 18, 2026, Computers, 15(8), 535, https://doi.org/10.3390/computers15080535; qualitative multi-case interview study; N = 29 interviews with 16 founders across 16 software startups; no external funding), top-performing software founders consistently secured Level 5 (contingent investment) and Level 6 (pre-MVP paying customers, such as closing 6 sales from 30–40 CTO interviews before writing a single line of code) prior to MVP development.

## Question 4: What Rework or Defect Rates Are Reported for AI-Assisted Code Compared With Code Written Without AI?

Across longitudinal repository analyses, enterprise monorepo studies, and pull-request audits from 2024 to 2026, AI-assisted code consistently exhibits higher pre-merge review rework, higher short-term code churn, and higher post-merge corrective bug-fix rates than human-authored code, though post-merge revert rates can remain flat or slightly lower when strict pre-merge review gates (human or automated) filter out defective submissions.

In longitudinal repository analysis, AI Copilot Code Quality: Evaluating 2024's Increased Defect Rate via Code Quality Metrics, by William Harding (February 2025, Alloy.dev Research / GitClear, https://gitclear-public.s3.us-west-2.amazonaws.com/GitClear-AI-Copilot-Code-Quality-2025.pdf), and its follow-up The Maintainability Gap (January 2026, GitClear, https://www.gitclear.com/the_ai_code_quality_maintainability_gap), used an observational commit-analysis design across 211 million changed lines of code (Jan 2020–Dec 2024) in 105+ repositories (~2/3 private corporate, ~1/3 open-source including Chromium, React, VS Code, Postgres, and Kubernetes) in 2025 and 623 million code changes (2023–2026) in 2026, funded internally by GitClear / Alloy.dev. GitClear defined Code Churn as newly added code modified or deleted within two weeks of authorship; churn rose from 3.1% (2020) and 3.3% (2021) to 3.3% (2022), 4.5% (2023), and 5.7% (2024)—an 83.9% relative increase between 2020 and 2024 (alongside a 20%–25% increase in lines revised within 1 month compared to 2021). Moved Code (lines rearranged into new modules or files, the primary signature of refactoring and reuse) dropped from 24.1% (2020) and 24.8% (2021) to 20.5% (2022), 15.8% (2023), 9.5% (2024), and 3.8% in 2026. Simultaneously, Copy/Pasted Code (non-keyword, non-autogenerated, non-comment lines duplicated within a single commit) grew from 8.3% (2020) and 8.4% (2021) to 9.4% (2022), 10.6% (2023), and 12.3% (2024), making 2024 the first year on record where copy/pasted lines exceeded moved/refactored lines. Cloned Code / Duplicate Blocks (≥5 contiguous repeated meaningful lines) rose 8x to 10x in 2024 commits compared to 2022, and between 2023 and 2026 rose +81% from 40.3 to 73.0 per million changed lines (while error-masking constructs rose +47% and cross-file function calls fell -35%).

For post-merge rework and defect survival in open-source repositories, Do These Violent Delights Have Violent Ends? Measuring the Post-Merge Fate of Agentic Code, by Chunqiu Steven Xia (University of Illinois Urbana-Champaign) and Courtney Miller (George Washington University) (July 10, 2026, https://arxiv.org/abs/2607.09902 / https://doi.org/10.48550/arXiv.2607.09902), conducted a longitudinal observational survival analysis (using Cox Proportional Hazards and Fine-Gray competing-risk models from May 2025 to May 2026) across 182 public GitHub repositories, 332,241 total commits (30,000+ agentic commits across 15 coding agents; 9.2% agentic share), 121M+ tracked lifecycle lines, and 143K+ security/dependency findings (academic research, no external funding disclosed). Defining Corrective Maintenance as post-merge commits that fix bugs, patch security vulnerabilities, or revert changes, the authors found that agentic code experienced a 46% higher rate of corrective maintenance than human code (subdistribution Hazard Ratio sHR = 1.46, p < 0.05; corrective commits comprised 30% of agentic maintenance commits vs. 22% for human code). Specifically, the Bug-Fix Termination Rate (merged lines subsequently overwritten by a bug-fixing commit) was 51% higher for agentic lines than human lines (HR = 1.51, p < 0.05), while security-fix and revert termination hazards were directionally higher but not statistically significant (and raw line survival was 75.8% for agentic vs. 65.6% for human lines). Furthermore, coding agents introduced high-severity static security issues (Semgrep ERROR findings) at 1.51x the human rate (RR = 1.51, p < 0.001), and each 10-percentage-point increase in a repository's unreviewed PR merge rate correlated with a ~6% increase in post-merge agentic maintenance burden (F(6, 170) = 2.86, p < 0.05).

In enterprise production monorepos and mandated rollouts, pre-merge review absorbs much of the defect spike before code can trigger post-merge reverts. In Characterizing the Quality Profile of AI-Generated C++ in Production, by Michael Tran, Fred Lewis, Kun Yang, Saksham Thakur, Aditya Kini, Aditya Patil, Milad Hashemi, and Parthasarathy Ranganathan (August 6, 2026, https://arxiv.org/abs/2608.06640 / https://doi.org/10.48550/arXiv.2608.06640; observational 12-month study of 3.52 million submitted changes and 10.46 million lines of code in Google's C++ monorepo; funded by Google), AI-generated C++ changes drew 1.92x as many blocking review threads (reviewer threads blocking submission until resolved) as human-written changes, plus more failed builds and sanitizer findings in unadjusted contrasts, with 82.21% of the positive static-analysis rate gap concentrated in Interface and Coupling Burden and Copy and Allocation Overhead. However, after passing that stricter pre-merge gate, post-merge reverts (rollbacks of submitted changes) for AI-generated C++ occurred at ~0.9x the human rate. Similarly, in AI Writes Faster Than Humans Can Review: A Longitudinal Study of an Enterprise "2x" Mandate, by Hao He, Shyam Agarwal, Yegor Denisov-Blanch, Pavel Azaletskiy, Sanmi Koyejo, and Bogdan Vasilescu (July 2, 2026; v2 October 27, 2026, https://arxiv.org/abs/2607.01904 / https://doi.org/10.48550/arXiv.2607.01904; observational 28-month panel study of 802 developers [564 estimation panel] and 196,212 PRs at a B2B software firm; CMU and Stanford, no external funding disclosed), as AI-authored PRs reached ~90% of total PRs and per-capita merged PRs rose 2.09x, revert rates and post-merge fixes remained flat (within-developer revert rate coefficients of -0.004 for adoption and +0.003 for cumulative AI lines), but bug-fix PRs per developer grew 2.6x (vs. 2.1x for feature PRs and 1.8x overall), AI-authored PRs drew ~9% more human review comments per PR (controlling for size), and human review coverage dropped from 89% to 68% (with substantive human reviews falling from ~39% to ~21% while automated review bots rose to 84%).

Multi-company vendor telemetry and open-source PR audits further quantify bug, restart, and review-modification rates:

Uplevel PR Bug Rate (+41%): Can GenAI Actually Improve Developer Productivity?, by Uplevel Data Labs / Matt Hoffman (2024, https://uplevelteam.com/resources/gen-ai-for-coding and https://uplevelteam.com/blog/ai-for-developer-productivity; observational pre/post and matched-control telemetry study over 3-month periods; N ≈ 800 developers; funded by Uplevel) reported that developers with GitHub Copilot access introduced 41% more bugs (rate of bugs introduced into PRs/production) with no significant change in PR cycle time or throughput.

Faros AI Bugs (+9% to +54%), Churn (+861%), Task Restarts (+13.8%), and Incidents (+242.7%): The AI Productivity Paradox Report 2025 (July 2025, N = 10,000+ developers across 1,255 teams) and AI Engineering Report 2026: The Acceleration Whiplash (March/April 2026, N = 22,000 developers across 4,000+ teams), by Faros Research / Faros AI (https://www.faros.ai/blog/ai-software-engineering; observational vendor telemetry; funded by Faros AI), reported that high AI adoption correlated with +9% more bugs per developer in 2025, climbing to +54% more bugs per developer in 2026; +861% higher code churn; +13.8% more task restarts (tickets moving backward to "in-progress" after hitting an architectural dead end); +31.3% more PRs merged without review; and +242.7% more production incidents per PR (3.43x rate).

CodeRabbit PR Defect Density (1.7x Overall Issues): State of AI vs Human Code Generation Report, by David Loker / CodeRabbit (December 17, 2025, https://www.coderabbit.ai/blog/state-of-ai-vs-human-code-generation-report; observational PR audit normalized per 100 PRs; N = 470 open-source GitHub PRs: 320 AI-co-authored, 150 human-only; funded by CodeRabbit) found 10.83 issues per AI PR versus 6.45 per human PR (~1.7x overall, and 2.11x at the 90th percentile), including 1.4x more critical issues, 1.7x more major issues, +75% more logic and correctness errors, >3x more readability issues, ~2x more error-handling/exception gaps (>2.2x null dereference risk), 2.66x more formatting problems, ~2x more naming inconsistencies (61 per 100 PRs), ~8x more excessive I/O regressions, and 1.57x to 2.74x more security vulnerabilities.

Pre-Merge Rework, Unfixed Commit Issues, and Agentic PR Rejections: In On the Use of Agentic Coding: An Empirical Study of Pull Requests on GitHub, by Miku Watanabe, Hao Li, Yutaro Kashiwa, Brittany Reid, Hajimu Iida, and Ahmed E. Hassan (September 2025; v3 February 2026, https://arxiv.org/abs/2509.14745; observational study; N = 567 Claude Code PRs across 157 OSS projects; Nara Institute of Science and Technology & Queen's University), 45.1% of merged Claude Code PRs were modified during review prior to merge, most commonly to fix functional bugs. In METR's early-2025 RCT (Becker et al., 2025, https://arxiv.org/abs/2507.09089; N = 16 devs, 246 tasks; funded by METR), developers accepted <44% of AI generations and spent 9% of total task time reviewing and cleaning AI code. An Empirical Study of AI-Authored Commits in the Wild (2026, https://arxiv.org/abs/2603.28592; observational study; N = 302,579 AI-authored commits; cited via Augment Code) found that 9.1% of AI-authored commits introduced an issue (>15% per individual tool) and 22.7% of those issues remained unfixed at the repository head. In How Do AI Coding Agents Contribute to Software Development? An Empirical Study of Agentic Pull Requests, by I. Mazloomzadeh, M. M. Morovati, and F. Khomh (July 23, 2026, https://arxiv.org/abs/2607.21832; observational study; N = 220,612 closed PRs including 9,428 agentic PRs across 489 Python repositories; academic), human PRs merged at 85.0%–85.6% versus 63.7%–68.2% for agentic PRs (Claude Code 84.3%, Codex 73.5%, Cursor 63.9%, Copilot 59.6%, Devin 43.0%), while Why Are Agentic Pull Requests Merged or Rejected?, by S. R. O. Peralta et al. (May 2026, MSR 2026, https://arxiv.org/abs/2605.22534; observational study; N = 11,048 closed agentic PRs, 717 manually inspected; academic) found that 15.4% of merged agentic PRs required explicit reviewer intervention and 35.7% of rejections were due to true agent failure. Finally, Apiiro's 4x Velocity, 10x Vulnerabilities (September 2025, observational Fortune 50 enterprise telemetry, funded by Apiiro; cited via) reported that AI-assisted developers committed 3–4x more code and cut syntax errors by -76%, but introduced 10x more security findings (+322% privilege-escalation paths, +153% architectural flaws).

**GitClear (2025 & 2026)**

- **Metric Name & Operational Definition:** Code Churn: % of new lines modified/deleted within 2 weeks of authorship
- **AI-Assisted / Post-AI Rate:** 5.7% (2024)
- **Non-AI / Pre-AI Baseline:** 3.1% (2020) / 3.3% (2021)
- **Relative Effect / Multiplier:** +83.9% relative rise (+2.6 pp)

**GitClear (2025 & 2026)**

- **Metric Name & Operational Definition:** Moved / Refactored Lines: % of changed lines relocated across files/modules
- **AI-Assisted / Post-AI Rate:** 9.5% (2024) / 3.8% (2026)
- **Non-AI / Pre-AI Baseline:** 24.1% (2020) / 24.8% (2021)
- **Relative Effect / Multiplier:** -61.7% to -84.7% drop

**Xia & Miller (2026)**

- **Metric Name & Operational Definition:** Corrective Maintenance: Post-merge commits fixing bugs, security flaws, or reverts
- **AI-Assisted / Post-AI Rate:** 30% of agentic maint. mix
- **Non-AI / Pre-AI Baseline:** 22% of human maint. mix
- **Relative Effect / Multiplier:** 1.46x (sHR = 1.46, p < 0.05)

**Xia & Miller (2026)**

- **Metric Name & Operational Definition:** Bug-Fix Termination: Merged lines overwritten by a later bug-fix commit
- **AI-Assisted / Post-AI Rate:** Elevated post-merge curve
- **Non-AI / Pre-AI Baseline:** Baseline human hazard
- **Relative Effect / Multiplier:** 1.51x (HR = 1.51, p < 0.05)

**Tran et al. / Google (2026)**

- **Metric Name & Operational Definition:** Blocking Review Threads: Pre-merge reviewer threads blocking change submission
- **AI-Assisted / Post-AI Rate:** Elevated in C++ slice
- **Non-AI / Pre-AI Baseline:** Human C++ baseline
- **Relative Effect / Multiplier:** 1.92x blocking threads

**Tran et al. / Google (2026)**

- **Metric Name & Operational Definition:** Post-Merge Revert Rate: Submitted C++ changes subsequently rolled back
- **AI-Assisted / Post-AI Rate:** Lower post-gate revert rate
- **Non-AI / Pre-AI Baseline:** Human C++ baseline
- **Relative Effect / Multiplier:** 0.90x human revert rate

**He et al. (2026)**

- **Metric Name & Operational Definition:** Revert Rate & Bug-Fix PRs: PR rollbacks and bug-fix PR volume per developer
- **AI-Assisted / Post-AI Rate:** Flat reverts; 2.6x bug-fix PRs
- **Non-AI / Pre-AI Baseline:** Pre-mandate baseline
- **Relative Effect / Multiplier:** -0.004 / +0.003 revert β (flat)

**Uplevel Data Labs (2024)**

- **Metric Name & Operational Definition:** PR Bug Rate: Bugs introduced inside pull requests / codebase over 3 months
- **AI-Assisted / Post-AI Rate:** Copilot access cohort
- **Non-AI / Pre-AI Baseline:** Matched non-Copilot cohort
- **Relative Effect / Multiplier:** 1.41x (+41% more bugs)

**Faros AI (2025 & 2026)**

- **Metric Name & Operational Definition:** Bugs, Churn, Restarts & Incidents: Telemetry across high vs. low AI quarters
- **AI-Assisted / Post-AI Rate:** +54% bugs; +861% churn; +13.8% task restarts
- **Non-AI / Pre-AI Baseline:** Low-AI adoption quarters
- **Relative Effect / Multiplier:** 3.43x (+242.7%) incidents/PR

**CodeRabbit (2025)**

- **Metric Name & Operational Definition:** PR Defect Density: Issues per PR across correctness, readability, and security
- **AI-Assisted / Post-AI Rate:** 10.83 issues / PR
- **Non-AI / Pre-AI Baseline:** 6.45 issues / PR
- **Relative Effect / Multiplier:** 1.68x (~1.7x) overall (+75% logic)

**Watanabe et al. (2025/2026)**

- **Metric Name & Operational Definition:** Pre-Merge Agentic PR Rework: Merged Claude Code PRs modified during review
- **AI-Assisted / Post-AI Rate:** 45.1% modified pre-merge
- **Non-AI / Pre-AI Baseline:** N/A (single-arm PR audit)
- **Relative Effect / Multiplier:** Primarily functional bug fixes

## Question 5: Strongest Evidence Contradicting the "Unnoticed Productivity Trap" Thesis

The thesis that "AI-heavy builders commonly fall into a productivity trap they don't notice" rests on two claims: first, that heavy AI usage fails to deliver real productivity or business value (the "trap"), and second, that builders are oblivious to AI's quality and verification costs ("they don't notice"). Six sets of empirical studies directly contradict one or both claims.

First, large-scale enterprise field RCTs demonstrate substantial, statistically significant increases in completed engineering work without build-rate degradation. In The Effects of Generative AI on High-Skilled Work: Evidence from Three Field Experiments with Software Developers, by Kevin Zheyuan Cui, Mert Demirer, Sonia Jaffe, Leon Musolff, Sida Peng, and Tobias Salz (February/June 2025, https://papers.ssrn.com/sol3/papers.cfm?abstract_id=4945566 and https://economics.mit.edu/sites/default/files/inline-files/draft_copilot_experiments.pdf, AEARCTR-0014530; pooled randomized controlled field experiments over 2 to 8 months; N = 4,867 software developers across Microsoft [1,746 developers], Accenture [N = 204 in Table 5], and an anonymous Fortune 100 electronics manufacturer; funded by the MIT GenAI initiative with authors at Princeton, MIT, Microsoft Research, and Wharton), randomized access to GitHub Copilot produced a +26.08% increase (SE: 10.3%) in completed weekly pull requests/tasks, a +13.55% increase (SE: 10.0%) in commits, and a +38.38% increase (SE: 12.55%) in code builds, with no statistically significant drop in build success rate (-0.99%, SE: 16.51% in the Accenture cohort).

Second, controlled enterprise trials show that heavy daily coders and senior engineers achieve real time savings on realistic multi-file tasks. In How much does AI impact development speed? An enterprise-based randomized controlled trial, by Elise Paradis, Kate Grey, Quinn Madison, Daye Nam, Andrew Macvean, Vahid Meimand, Nan Zhang, Ben Ferrari-Church, and Satish Chandra (2024, https://arxiv.org/abs/2410.12944 / https://doi.org/10.48550/arXiv.2410.12944; enterprise randomized controlled trial; N = 96 full-time Google software engineers [48 treatment, 48 control]; funded by Google), engineers randomly assigned to use Google's internal AI coding tools completed a multi-file enterprise coding task 21% to 26% faster (p < 0.05; mean 96 minutes with AI vs. 114 minutes without AI), and developers who coded ≥5 hours per day and had higher seniority achieved even faster completion times with AI assistance.

Third, longitudinal enterprise panel studies show that accumulated AI experience doubles developer throughput over time while maintaining flat or lower post-merge revert rates when paired with review gates. In AI Writes Faster Than Humans Can Review: A Longitudinal Study of an Enterprise "2x" Mandate, by Hao He et al. (2026, https://doi.org/10.48550/arXiv.2607.01904; observational staggered diff-in-diff panel over 28 months; N = 802 developers [564 estimation panel] and 196,212 PRs; CMU and Stanford), within-developer PR throughput rose 1.46x–1.5x as developers accumulated experience with Cursor and Claude Code over ~9 months (and per-capita merged PRs rose 2.09x from 21.2 to 44.3 PRs/month, with +44% gains in post-2022 repositories and +86% among engineering managers), while merge rates, revert rates (-0.004 / +0.003), and post-merge fix rates stayed flat as automated review bots expanded to 84% coverage. Likewise, in Characterizing the Quality Profile of AI-Generated C++ in Production, by Michael Tran et al. (2026, https://doi.org/10.48550/arXiv.2608.06640; observational monorepo study; N = 3.52 million code changes and 10.46M lines; funded by Google), Google developers filtered AI text during authoring, applied 1.92x more blocking review threads during code review, and achieved a post-merge revert rate of 0.9x the human rate.

Fourth, global developer surveys and trial logs show that developers acutely notice AI defects, distrust AI output, and actively reject or rewrite most suggestions. In the Stack Overflow Developer Survey 2025 (AI Section) (2025, survey design, N = 49,000+ respondents, funded by Stack Overflow; cited via) and Sonar's State of Code Developer Survey Report (January 2026, survey design, N = 1,100+ developers, funded by Sonar; cited via), 96% of developers in Sonar (2026) do not fully trust AI code, while in Stack Overflow (2025) only 29%–33% trust AI accuracy, 46% actively distrust it, 66% cite "almost right, but not quite" output as their top frustration, and 45% explicitly report that debugging AI code takes more time. In METR's RCT (Becker et al., 2025, https://arxiv.org/abs/2507.09089; N = 16 devs, 246 tasks; funded by METR), developers rejected >56% of AI generations (accepting <44%) and explicitly reported making major cleanup changes. Furthermore, in DORA's State of AI-assisted Software Development (Kim, DeBellis, et al., September 2025, https://services.google.com/fh/files/misc/2025_state_of_ai_assisted_software_development.pdf; survey + qualitative study; N ≈ 5,000 technology professionals; funded by Google Cloud & IT Revolution), 30% reported little or no trust in AI code, and AI adoption shifted from its 2024 negative association to a positive effect on software delivery throughput and organizational performance. Similarly, McKinsey's enterprise study (February 2026, observational/survey study of 4,500 developers across 150 enterprises, funded by McKinsey; cited via) found a 46% reduction in routine coding task time (3.6 hours saved/week), with the top quintile of enterprises achieving 16% to 30% organization-wide productivity gains by overhauling workflows for spec-driven development.

Fifth, entrepreneurship studies demonstrate that founders with technical expertise or strong baseline performance avoid cognitive entrapment and capture real financial gains from GenAI. In AI Coding Tools and Digital Entrepreneurship: The Role of Software Expertise, by Ruiqing Cao and Abhishek Bhatia (2025/2026, https://doi.org/10.48550/arXiv.2511.06545; observational diff-in-diff across 310 Product Hunt segments; partially funded by Bright Data's Bright Initiative), founders with prior software work experience completely offset the 1-year survival decline in partially automated product categories (+6.9% triple-interaction coefficient) and accounted for 100% of the increase in post-launch venture capital financing (+9.5%, p = 0.017). In The Empowerment–Entrapment Paradox of Generative AI in Entrepreneurship, by Ayesha Anzer et al. (2026, https://doi.org/10.63544/jbii.v5i5.187; longitudinal survey; N = 212 technology founders; funding not disclosed), the estimated extremum (turning point) of the quadratic judgment curve was 8.68—outside the 1–7 observed usage scale, meaning no net negative downturn occurred within observed usage—and founder technical expertise significantly buffered against diminishing returns (b = 0.09, p < 0.05). In The Uneven Impact of Generative AI on Entrepreneurial Performance: Evidence from a Field Experiment in Kenya, by Nicholas G. Otis, Rowan Clarke, Solène Delecourt, David Holtz, and Rembrand Koning (2023/2024; revised October 2025, forthcoming Management Science, HBS Working Paper No. 24-042, https://www.hbs.edu/ris/download.aspx?name=24-042.pdf; field RCT; N = 275 active treated entrepreneurs out of 322 treated / ~640 total Kenyan entrepreneurs; Columbia, HBS, UC Berkeley), while pre-treatment low performers saw business performance fall by -0.08 to -0.09 SD (p = 0.007–0.01) with an AI advisor, pre-treatment high performers increased their real-world business performance by +0.19 SD (p = 0.07).

Sixth, microdata on AI-native startups demonstrates superior headcount and capital efficiency over multi-year horizons. In AI-Native Firms, by Hyunjin Kim (INSEAD) and Rembrand Koning (Harvard Business School) (June 9, 2026, Harvard Business School Working Paper No. 26-090, https://www.hbs.edu/ris/Publication%20Files/26-090_96f92aa0-37d9-4789-beaa-5c0cb87a4032.pdf; observational cohort study linking 2,891 Y Combinator startups across 11 batches [990 AI-tagged, 1,901 non-AI] and PitchBook U.S. VC-backed startups from 2020–2024 to Revelio Labs workforce microdata; funded by Harvard Business School, the AI Institute at HBS, and INSEAD), AI-native startups (which are 2.6x as likely to cite internal worker-facing AI tools like Cursor, GitHub Copilot, and ChatGPT in job postings) are 25% smaller overall, employ half as many workers after 3 years (70% smaller in service sectors), maintain a 13% higher share of engineers and 20% higher share of senior workers with 0.5-level flatter hierarchies, and achieve comparable total valuations while raising ~20% more capital per employee than non-AI peers in the same cohort and industry.

## Summary Evidence Evaluation Table

**Q1: Experienced OSS developers using AI were 19% slower but perceived they were 20% faster (39-point gap).**

- **Source (Title, Authors, Year, Link/DOI & Funder):** Measuring the Impact of Early-2025 AI on Experienced Open-Source Developer Productivity, Becker et al. (2025), https://arxiv.org/abs/2507.09089. Funded by METR.
- **Design:** Randomized controlled trial
- **Sample Size:** 16 developers, 246 real issues
- **Strength Rating:** Strong
- **One-Line Explanation of Rating:** Task-level randomization on real issues with objective screen-recorded timing eliminates self-report bias, though limited to 16 senior maintainers on mature repos.

**Q1: Late-2025 AI tools yielded 4%–18% speedups in follow-up RCT, while survey respondents reported a 3x speed gain.**

- **Source (Title, Authors, Year, Link/DOI & Funder):** We are Changing our Developer Productivity Experiment Design, Becker et al. (2026), https://metr.org/blog/2026-02-24-uplift-update/. Funded by METR.
- **Design:** Randomized controlled trial & Survey
- **Sample Size:** RCT: 57 devs, 800+ tasks; Survey: 349 workers
- **Strength Rating:** Weak
- **One-Line Explanation of Rating:** Confidence intervals cross zero and 30%–50% of RCT participants selectively withheld AI-favorable tasks, breaking randomization integrity.

**Q1: 75% feel more productive with AI, but a 25% adoption rise associates with -1.5% throughput and -7.2% stability.**

- **Source (Title, Authors, Year, Link/DOI & Funder):** Accelerate State of DevOps Report 2024, DeBellis et al. / DORA (2024), https://services.google.com/fh/files/misc/2024_final_dora_report.pdf. Funded by Google Cloud.
- **Design:** Survey
- **Sample Size:** ~3,000 technology professionals
- **Strength Rating:** Moderate
- **One-Line Explanation of Rating:** Large global sample with established DORA constructs, but relies on cross-sectional self-reported survey data rather than instrumented telemetry.

**Q1 & Q5: In 2025, >80% report AI productivity gains and AI adoption positively correlates with throughput, but instability rises and 30% distrust AI code.**

- **Source (Title, Authors, Year, Link/DOI & Funder):** State of AI-assisted Software Development, Kim, DeBellis, et al. / DORA (2025), https://services.google.com/fh/files/misc/2025_state_of_ai_assisted_software_development.pdf. Funded by Google Cloud & IT Revolution.
- **Design:** Survey (+ >100 hrs qualitative)
- **Sample Size:** Nearly 5,000 tech professionals
- **Strength Rating:** Moderate
- **One-Line Explanation of Rating:** Broad multi-industry sample (~5,000) capturing longitudinal shifts, but remains observational and self-reported.

**Q1 & Q5: Developers completed an HTTP server 55.8% faster with Copilot but estimated only a 35% gain (20.8-point underestimation).**

- **Source (Title, Authors, Year, Link/DOI & Funder):** The Impact of AI on Developer Productivity: Evidence from GitHub Copilot, Peng et al. (2023), https://arxiv.org/abs/2302.06590. Funded by Microsoft, GitHub, MIT Sloan.
- **Design:** Randomized controlled trial
- **Sample Size:** 95 freelance programmers
- **Strength Rating:** Moderate
- **One-Line Explanation of Rating:** Clean randomized experimental causal identification, but uses a single synthetic greenfield task unrepresentative of complex codebase maintenance.

**Q1: Copilot did not improve task time (p = 0.53) and increased task failures, yet 19 of 24 users preferred it.**

- **Source (Title, Authors, Year, Link/DOI & Funder):** Expectation vs. Experience: Evaluating the Usability of Code Generation Tools Powered by LLMs, Vaithilingam et al. (2022), https://doi.org/10.1145/3491101.3519665. Harvard & Purdue (Azure VMs).
- **Design:** Randomized within-subjects user study
- **Sample Size:** 24 participants
- **Strength Rating:** Moderate
- **One-Line Explanation of Rating:** Counterbalanced within-subjects design directly observes debugging rabbit holes, but constrained by a small sample (N = 24) and 20-minute task caps.

**Q1: Perceived productivity tracks initial suggestion acceptance rate (~25%) more closely than code persistence over time.**

- **Source (Title, Authors, Year, Link/DOI & Funder):** Measuring GitHub Copilot's Impact on Productivity, Ziegler et al. (2024), https://doi.org/10.1145/3633453 (and MAPS 2022, https://arxiv.org/abs/2205.06537). Funded by GitHub.
- **Design:** Observational telemetry + Survey
- **Sample Size:** 2,047 matched Copilot users
- **Strength Rating:** Moderate
- **One-Line Explanation of Rating:** Directly links subjective SPACE surveys to objective IDE telemetry across 2,047 users, though conducted by the tool vendor without a non-AI control group.

**Q1 & Q4: AI-assisted users wrote more SQL-injectable code (36% vs. 7%) while believing their code was secure.**

- **Source (Title, Authors, Year, Link/DOI & Funder):** Do Users Write More Insecure Code with AI Assistants?, Perry et al. (2023), https://arxiv.org/abs/2211.03622. Conducted at Stanford University.
- **Design:** Randomized controlled lab study
- **Sample Size:** 47 participants
- **Strength Rating:** Moderate
- **One-Line Explanation of Rating:** Controlled head-to-head comparison isolating security overconfidence, limited by a small lab sample (N = 47) heavily weighted toward students.

**Q2: 80% of enterprises report individual AI productivity gains, but only 37% report enterprise EBIT impact.**

- **Source (Title, Authors, Year, Link/DOI & Funder):** The State of AI (Nov 2025 & Aug 2026), McKinsey & Company (2025, 2026), cited via https://aidlc.guru/research/. Funded by McKinsey.
- **Design:** Survey
- **Sample Size:** Global enterprise executives (N unspecified in summary)
- **Strength Rating:** Weak
- **One-Line Explanation of Rating:** Executive self-reports lack independent financial auditing and exact sample size/methodology details are not disclosed in the secondary summary.

**Q2 & Q4: High-AI teams merge +98% more PRs with 0 company-level gain; in 2026, bugs rose +54%, incidents/PR +242.7%, and deploys fell -11.7%.**

- **Source (Title, Authors, Year, Link/DOI & Funder):** The AI Productivity Paradox Report 2025 & AI Engineering Report 2026: The Acceleration Whiplash, Faros AI (2025, 2026), https://www.faros.ai/blog/ai-software-engineering. Funded by Faros AI.
- **Design:** Observational telemetry
- **Sample Size:** 10,000+ devs / 1,255 teams (2025); 22,000 devs / 4,000+ teams (2026)
- **Strength Rating:** Moderate
- **One-Line Explanation of Rating:** Massive objective multi-company telemetry dataset, but relies on non-randomized observational correlations from an analytics vendor.

**Q2, Q3 & Q5: AI coding exposure increased Product Hunt launches by +42% but reduced 1-year survival by 3.5%–5.8%, except for software-experienced founders who captured all VC gains (+9.5%).**

- **Source (Title, Authors, Year, Link/DOI & Funder):** AI Coding Tools and Digital Entrepreneurship: The Role of Software Expertise, Cao & Bhatia (2025/2026), https://doi.org/10.48550/arXiv.2511.06545. Funded in part by Bright Data.
- **Design:** Observational (Diff-in-Diff & Event Study)
- **Sample Size:** Ventures across 310 Product Hunt product clusters (2020Q1–2025Q2)
- **Strength Rating:** Strong
- **One-Line Explanation of Rating:** Rigorous econometric identification with parallel-trends verification, demographic controls, and objective domain survival and VC funding outcomes.

**Q2: Startups using open GenAI tools in public repos raised ~15% less VC funding overall, though early broad-market adopters raised ~30% more.**

- **Source (Title, Authors, Year, Link/DOI & Funder):** Can startups generate a competitive advantage with open AI tools?, Impink & Wright (2025), https://doi.org/10.2139/ssrn.5386212. HEC Paris & Columbia Business School.
- **Design:** Observational (Matched Sample)
- **Sample Size:** Matched sample of high-tech software startups
- **Strength Rating:** Moderate
- **One-Line Explanation of Rating:** Matched-sample design controls for observable startup characteristics, though exact sample size is omitted in the abstract and unobserved selection may remain.

**Q3: Founders attaching PRs rose from 12% to 23% and ticket triage/commenting surged (+43 mins/mo), while Customer Request time rose only +1 min/mo.**

- **Source (Title, Authors, Year, Link/DOI & Funder):** AI usage patterns in software teams, Tim Qi / Linear (2026), https://linear.app/data. Funded by Linear.
- **Design:** Observational telemetry
- **Sample Size:** 54,300–199,000 paid users across 47,900 workspaces
- **Strength Rating:** Moderate
- **One-Line Explanation of Rating:** Very large longitudinal fixed-cohort telemetry sample, but only observes activity inside Linear rather than off-platform customer calls or meetings.

**Q3: Free Copilot access increased coding share by +12.4%, reduced project management by -24.9%, and cut peer collaboration by -79.3%.**

- **Source (Title, Authors, Year, Link/DOI & Funder):** Generative AI and the Nature of Work, Hoffmann et al. (2024/2025), https://www.hbs.edu/ris/download.aspx?name=25-021.pdf. Funded by HBS & GitHub.
- **Design:** Observational (Quasi-Experimental RDD)
- **Sample Size:** 187,489 devs total; 4,268 top devs (215,169 dev-weeks) in RDD
- **Strength Rating:** Strong
- **One-Line Explanation of Rating:** Sharp Regression Discontinuity Design around an exogenous GitHub rank threshold provides credible causal identification over a two-year panel.

**Q3 & Q5: GenAI use intensity has concave diminishing returns on founder judgment (b = -0.09), buffered by technical expertise (b = 0.09), with no downturn in observed range.**

- **Source (Title, Authors, Year, Link/DOI & Funder):** The Empowerment–Entrapment Paradox of Generative AI in Entrepreneurship, Anzer et al. (2026), https://doi.org/10.63544/jbii.v5i5.187. Funding not disclosed.
- **Design:** Survey (Two-Wave Longitudinal)
- **Sample Size:** 212 GenAI-adopting tech founders
- **Strength Rating:** Weak
- **One-Line Explanation of Rating:** Self-reported survey measures with concurrent T2 measurement of judgment and performance, and underpowered small effect size (ΔR² = 0.03).

**Q3: Non-technical founders use no-code AI tools to build MVPs for 2 months without validation or spend 3 days in AI bug loops on UI details.**

- **Source (Title, Authors, Year, Link/DOI & Funder):** No-Code AI Product Builder Guide 2026, Shareuhack (2026), https://www.shareuhack.com/en/posts/no-code-ai-product-builder-guide-2026. Funded by Shareuhack.
- **Design:** Anecdote
- **Sample Size:** 4 founder cases
- **Strength Rating:** Weak
- **One-Line Explanation of Rating:** Uncontrolled practitioner anecdotes and case descriptions with high selection bias and no systematic measurement.

**Q3: Startups adopt low-code/no-code tools for rapid prototyping, faster customer feedback loops, and empowering non-IT business users.**

- **Source (Title, Authors, Year, Link/DOI & Funder):** Understanding Low-code or No-code Adoption in Software Startups, Sufi (2022), https://www.researchgate.net/publication/365452282_Understanding_Low-code_or_No-code_Adoption_in_Software_Startups_Preliminary_Results_from_a_Comparative_Case_Study. Academic.
- **Design:** Qualitative Case Study
- **Sample Size:** 2 companies (Phase 1)
- **Strength Rating:** Weak
- **One-Line Explanation of Rating:** Preliminary qualitative interviews across only two companies provide limited generalizability.

**Q3: Adopting A/B testing alongside code changes increases product launches by 9%–18%, boosts pageviews by 13%–67.6%, and enables failing fast.**

- **Source (Title, Authors, Year, Link/DOI & Funder):** Experimentation and Start-up Performance: Evidence from A/B Testing, Koning, Hasan, & Chatterji (2022), https://doi.org/10.1287/mnsc.2021.4209. HBS, Duke, NBER.
- **Design:** Observational (TWFE & Event Study)
- **Sample Size:** 35,262 startups (35,918 full sample)
- **Strength Rating:** Strong
- **One-Line Explanation of Rating:** Massive 4-year global panel with firm fixed effects, firm-week slope fixed effects, and event-study validation.

**Q3: MBA team members, rather than technical builders, resist customer validation interviews; top software startups secure pre-MVP paying customers.**

- **Source (Title, Authors, Year, Link/DOI & Funder):** Leatherbee & Katila (2020), https://www.researchgate.net/publication/346101055_The_lean_startup_method_Early-stage_teams_and_hypothesis-based_probing_of_business_ideas (NSF funded) & Pattyn et al. (2026), https://doi.org/10.3390/computers15080535 (No external funding).
- **Design:** Longitudinal Field Study & Multi-Case Interview Study
- **Sample Size:** 152 NSF I-Corps teams (2020); 16 software startups / 29 interviews (2026)
- **Strength Rating:** Moderate
- **One-Line Explanation of Rating:** Longitudinal tracking of 152 teams provides solid behavioral evidence on interview resistance, though neither study directly evaluates AI coding tools.

**Q4: From 2020 to 2024, 2-week code churn rose from 3.1% to 5.7%, refactoring fell from 24.1% to 9.5% (3.8% in 2026), and copy/pasted lines hit 12.3%.**

- **Source (Title, Authors, Year, Link/DOI & Funder):** AI Copilot Code Quality (2025), https://gitclear-public.s3.us-west-2.amazonaws.com/GitClear-AI-Copilot-Code-Quality-2025.pdf & The Maintainability Gap (2026), William Harding / GitClear. Funded by GitClear.
- **Design:** Observational repository analysis
- **Sample Size:** 211M changed lines across 105+ repos (2025); 623M changes (2026)
- **Strength Rating:** Moderate
- **One-Line Explanation of Rating:** Massive line-level commit sample, but relies on macro calendar-year trends (2020–2026) rather than commit-level AI authorship provenance.

**Q4: Agentic code has a 46% higher post-merge corrective maintenance rate (sHR = 1.46), 51% higher bug-fix termination (HR = 1.51), and 1.51x high-severity security flaws.**

- **Source (Title, Authors, Year, Link/DOI & Funder):** Do These Violent Delights Have Violent Ends? Measuring the Post-Merge Fate of Agentic Code, Xia & Miller (2026), https://doi.org/10.48550/arXiv.2607.09902. UIUC & GWU.
- **Design:** Observational survival analysis
- **Sample Size:** 182 OSS repos, 332,241 commits (30K+ agentic), 121M+ lines
- **Strength Rating:** Strong
- **One-Line Explanation of Rating:** Tracks explicit agentic commit provenance across 121M+ lines over 13 months using competing-risk hazard models controlling for project factors.

**Q4 & Q5: AI-generated C++ at Google drew 1.92x blocking review threads and more failed builds, but post-merge reverts were ~0.9x the human rate.**

- **Source (Title, Authors, Year, Link/DOI & Funder):** Characterizing the Quality Profile of AI-Generated C++ in Production, Tran et al. (2026), https://doi.org/10.48550/arXiv.2608.06640. Funded by Google.
- **Design:** Observational monorepo study
- **Sample Size:** 3.52M submitted changes, 10.46M lines of code
- **Strength Rating:** Strong
- **One-Line Explanation of Rating:** Uses exact authoring-time AI provenance across millions of production changes, though blocking-thread contrasts are unadjusted and specific to Google's C++ workflow.

**Q4 & Q5: Under a 2x PR mandate, accumulated AI use doubled PRs/dev (2.09x) with flat revert rates (-0.004 / +0.003), while bug-fix PRs rose 2.6x and human review fell from 89% to 68%.**

- **Source (Title, Authors, Year, Link/DOI & Funder):** AI Writes Faster Than Humans Can Review: A Longitudinal Study of an Enterprise "2x" Mandate, He et al. (2026), https://doi.org/10.48550/arXiv.2607.01904. CMU & Stanford.
- **Design:** Observational longitudinal panel (Staggered Diff-in-Diff)
- **Sample Size:** 802 devs (564 panel), 196,212 PRs over 28 months
- **Strength Rating:** Strong
- **One-Line Explanation of Rating:** Combines exact IDE token/line logs with within-developer fixed effects and calendar controls over 28 months, though restricted to one B2B company.

**Q4: Copilot access was associated with a 41% higher bug rate and no improvement in PR cycle time or throughput.**

- **Source (Title, Authors, Year, Link/DOI & Funder):** Can GenAI Actually Improve Developer Productivity?, Uplevel Data Labs (2024), https://uplevelteam.com/resources/gen-ai-for-coding. Funded by Uplevel.
- **Design:** Observational pre/post matched telemetry
- **Sample Size:** Nearly 800 developers
- **Strength Rating:** Moderate
- **One-Line Explanation of Rating:** Uses objective PR and bug telemetry with a matched control group, but defines treatment by license access rather than actual verified usage intensity.

**Q4: AI-co-authored PRs had 10.83 issues/PR vs. 6.45 for human PRs (1.7x overall, +75% logic flaws, >3x readability issues, 2.74x XSS flaws).**

- **Source (Title, Authors, Year, Link/DOI & Funder):** State of AI vs Human Code Generation Report, David Loker / CodeRabbit (2025), https://www.coderabbit.ai/blog/state-of-ai-vs-human-code-generation-report. Funded by CodeRabbit.
- **Design:** Observational PR audit
- **Sample Size:** 470 OSS PRs (320 AI, 150 human)
- **Strength Rating:** Weak
- **One-Line Explanation of Rating:** Small sample (470 PRs) evaluated by an AI code-review vendor using its own tool's taxonomy and heuristic AI-authorship tagging.

**Q4: 45.1% of merged Claude Code PRs required pre-merge review edits; 9.1% of AI commits introduced issues; agentic PRs merged at 63.7%–68.2% vs. 85% human.**

- **Source (Title, Authors, Year, Link/DOI & Funder):** Watanabe et al. (2025/2026), https://arxiv.org/abs/2509.14745; AI Commits Study (2026), https://arxiv.org/abs/2603.28592; Mazloomzadeh et al. (2026), https://arxiv.org/abs/2607.21832. Academic.
- **Design:** Observational repository & PR studies
- **Sample Size:** 567 PRs (Watanabe); 302,579 commits (AI Commits); 220,612 PRs / 9,428 agentic (Mazloomzadeh)
- **Strength Rating:** Moderate
- **One-Line Explanation of Rating:** Large-scale empirical open-source repository mining across multiple coding agents, though observational and subject to PR task-selection differences.

**Q5: Copilot access increased completed weekly PRs by +26.08%, commits by +13.55%, and builds by +38.38% with no drop in build success rate.**

- **Source (Title, Authors, Year, Link/DOI & Funder):** The Effects of Generative AI on High-Skilled Work: Evidence from Three Field Experiments with Software Developers, Cui et al. (2025), https://papers.ssrn.com/sol3/papers.cfm?abstract_id=4945566. MIT GenAI initiative, Microsoft, Princeton, Wharton.
- **Design:** Randomized controlled field trials
- **Sample Size:** 4,867 developers across 3 companies
- **Strength Rating:** Strong
- **One-Line Explanation of Rating:** Multi-company field RCT with 4,867 engineers over 2–8 months provides strong causal evidence, though individual sub-experiments (e.g., Accenture N = 204) had wide standard errors.

**Q5: Google engineers with AI completed an enterprise task 21%–26% faster, with larger speedups for developers coding ≥5 hrs/day.**

- **Source (Title, Authors, Year, Link/DOI & Funder):** How much does AI impact development speed? An enterprise-based randomized controlled trial, Paradis et al. (2024), https://doi.org/10.48550/arXiv.2410.12944. Funded by Google.
- **Design:** Randomized controlled trial
- **Sample Size:** 96 full-time Google software engineers
- **Strength Rating:** Strong
- **One-Line Explanation of Rating:** Well-controlled randomized trial using production-grade enterprise tooling and professional engineers, bounded by testing a single standardized task.

**Q5: 96% of developers do not fully trust AI code, 66% complain output is "almost right, but not quite," and 45% note debugging AI takes longer.**

- **Source (Title, Authors, Year, Link/DOI & Funder):** Stack Overflow Developer Survey 2025 (N = 49,000+) & Sonar State of Code Developer Survey Report (2026, N = 1,100+), cited via https://aidlc.guru/research/. Funded by Stack Overflow & Sonar.
- **Design:** Survey
- **Sample Size:** 49,000+ devs (SO); 1,100+ devs (Sonar)
- **Strength Rating:** Moderate
- **One-Line Explanation of Rating:** Massive global respondent base directly refutes the claim that developers are unaware of AI defects, though based on self-reported survey attitudes.

**Q5: High-performing entrepreneurs improved business performance by +0.19 SD with an AI advisor, while low performers dropped by -0.08 to -0.09 SD.**

- **Source (Title, Authors, Year, Link/DOI & Funder):** The Uneven Impact of Generative AI on Entrepreneurial Performance, Otis et al. (2024/2025), https://www.hbs.edu/ris/download.aspx?name=24-042.pdf. Columbia, HBS, UC Berkeley.
- **Design:** Randomized controlled field trial
- **Sample Size:** ~640 Kenyan entrepreneurs (275 active treated)
- **Strength Rating:** Strong
- **One-Line Explanation of Rating:** Pre-registered field RCT with multiple-testing corrections isolating heterogeneous business outcomes, though focused on general SME business advice rather than software coding.

**Q5: AI-native YC startups employ 50% fewer workers after 3 years, have 0.5-level flatter hierarchies, and raise ~20% more capital per employee.**

- **Source (Title, Authors, Year, Link/DOI & Funder):** AI-Native Firms, Kim & Koning (2026), https://www.hbs.edu/ris/Publication%20Files/26-090_96f92aa0-37d9-4789-beaa-5c0cb87a4032.pdf. Funded by HBS, HBS AI Institute, INSEAD.
- **Design:** Observational cohort study
- **Sample Size:** 2,891 Y Combinator startups (990 AI, 1,901 non-AI) + PitchBook sample
- **Strength Rating:** Moderate
- **One-Line Explanation of Rating:** Granular workforce and valuation microdata across 11 YC batches with industry-cohort controls, though observational and driven primarily by product AI rather than internal coding tools alone.
