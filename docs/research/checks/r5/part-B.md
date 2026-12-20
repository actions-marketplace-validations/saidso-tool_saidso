# r5 check, part B: lines 761–853 (Q1 time division; Q2 pre-build validation, customer contact, unrequested features)

Checked 2026-11-16 against local copies in `sources/` and, for three missing items, the open web (arXiv only; SSRN and Brighton refused). Claims already in evidence.md are skipped unless r5 states them differently. Where that happens, the row cites the earlier C-number.

**Main finding for the project's two core questions:** none of the 12 cited studies measures how founders or small teams split time between building and customer or market work, or how much validation they do before building. Every study in the range is a proxy. Three of the proxies are misframed in ways that make "cheaper building crowds out customer validation" look better supported than it is: Teutloff's "psychological buffer", Kim, Kang & Song's "rather than validating offline", and the METR survey's "features nobody asked for".

## Claims

| # | Study | Claim as reported (short) | Verdict | Source quote (verbatim, short) | Source URL |
| --- | --- | --- | --- | --- | --- |
| 1 | Teutloff (Synthetic Founders) | Design: "methodological docking" study, human interviews + LLM simulation | Exact | "a comparative validation, or methodological docking experiment, using 35 LLM-driven users" | https://arxiv.org/pdf/2509.02605 |
| 2 | Teutloff | Quote "15 early-stage startup founders interviewed about hopes and concerns regarding AI-powered market validation." | Roughly right. The number is right but the quote is not verbatim (rule a). The interviews were about **AI-powered validation tools**, not AI coding tools | "Fifteen early-stage startup founders were interviewed about their hopes and concerns regarding AI-powered validation" | same |
| 3 | Teutloff | Quote "35 total synthetic personas (30 synthetic founders and 5 synthetic investors)" | Roughly right. The numbers are Exact (C-165) but the wording is not verbatim (rule a) | "15 human founders, 30 synthetic founders, and 5 synthetic investors" | same |
| 4 | Teutloff | Population "solo and small-team, though not split by exact headcount bins" | Not in source. The paper gives no team size or headcount at all | – | same |
| 5 | Teutloff | "Marymount University, no external funder and not a vendor" | Marymount: Exact. "No external funder": Not in source (there is no funding statement). The personas were generated on a commercial platform (C-166) | "1Marymount University"; "generated in July 2025 through SyntheticUsers.com, a commercial platform" | same |
| 6 | Teutloff | First public version 29 Aug 2025 | Exact. r2 said "September" (C-166); r5 corrects it | "arXiv:2509.02605v1 [cs.MA] 29 Aug 2025" | same |
| 7 | Teutloff | "Human founders reported that generative AI compresses market validation **desk research** from 6 months down to 6 hours" | Roughly right. The quote is Exact (C-167), but it is **one** founder's line about AI validation tools. "Desk research" is r5's own word. The unit "hours/months per validation process per founder" is invented (rule d) | "Human founder: 'Things that took six months now take six hours.'" | same |
| 8 | Teutloff | Does not instrument calendars or time logs | Exact. There is no time measurement in the study | – | same |
| 9 | METR 2025 (Becker et al.) | Quote "To directly measure … 16 developers complete 246 tasks (2.0 hours on average) … (23,000 stars on average)" | Exact, in the METR PDF. r5 attributes it to a **ResearchGate** link (rule c) | "having 16 developers complete 246 tasks (2.0 hours on average) on well-known open-source repositories (23,000 stars on average)" | https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf |
| 10 | METR 2025 | Repos: 1,100,000 LOC, 4,900 forks, 20,000 commits, 710 committers | Exact | "23,000 stars, 1,100,000 lines of code, 4,900 forks, 20,000 commits, and 710 committers" | same |
| 11 | METR 2025 | 5 years ("59% of the repository's lifetime"), ~1,500 commits | Exact (extends C-058) | "5 years of experience … representing 59% of that repository's lifetime … 1,500 commits" | same |
| 12 | METR 2025 | 93% prior LLM use, 44% prior Cursor (quote) | Exact (footnote 2) | "While 93% of developers have previously used LLMs, only 44% have prior experience using the Cursor IDE." | same |
| 13 | METR 2025 | Quote "paying them $150 per hour to participate in the study"; "funded by METR" | Roughly right. The amount is right but the wording is not verbatim (rule a). There is no funding statement (C-066) | "We pay developers $150 per hour to participate in the study." | same |
| 14 | METR 2025 | Tools: Cursor Pro and Claude 3.5/3.7 Sonnet; METR does not make them | Exact | "primarily Cursor Pro with Claude 3.5/3.7 Sonnet" | same |
| 15 | METR 2025 | 143 h labelled, 29%, "resolution of ∼ 10 seconds" (quote) | Exact (143 h and 29% are already C-060; the ~10 s is new) | "at a resolution of ∼ 10 seconds" | same |
| 16 | METR 2025 | Unit: "proportion of work hours … across 143 labeled hours / 74 issues" | Roughly right. This pairs two different sets. The time shares come from 74 filtered recordings covering **84 hours**; 143 h is everything labelled (compare C-061) | "This results in 74 recordings representing 84 hours of video for further analysis." | same |
| 17 | METR 2025 | With AI allowed: less active coding and reading/searching; more prompting, waiting, reviewing, idle | Exact. Note these are shares **within coding work**; nothing here is customer work | "spend a smaller proportion of their time actively coding and reading/searching for information" | same |
| 18 | METR 2025 | Quote "…increases completion time by 19%—AI tooling slowed developers down." | Exact (paper abstract) | as quoted | same |
| 19 | Stack Overflow 2025 | 49,000+ responses, 177 countries, 62 questions, 314 technologies (quote) | Exact | "over 49,000+ responses from 177 countries across 62 questions focused on 314 different technologies" | https://survey.stackoverflow.co/2025/ |
| 20 | Stack Overflow 2025 | 84% use or plan to use (76% last year); 51% of professionals daily (quote) | Exact | as quoted | same |
| 21 | Stack Overflow 2025 | 47.1 / 17.7 / 13.7 / 5.3 / 16.2% | Exact | "daily 47.1% … weekly 17.7% … monthly or infrequently 13.7% … plan to soon 5.3% … don't plan to 16.2%" | same |
| 22 | Stack Overflow 2025 | Agents 14.1 / 9 / 7.8 / 17.4 / 13.8 / 37.9%; "52% … 38%" quote | Exact | "A majority of developers (52%) either don't use agents or stick to simpler AI tools" | same |
| 23 | Stack Overflow 2025 | ~70% of agent users say agents cut task time (29.3 / 40.8 / 17.8 / 6.9 / 5.1) | Exact. This is agreement with a statement (perception), not measured time | "29.3% 40.8% 17.8% 6.9% 5.1% AI agents have reduced the time spent on specific development tasks." | same |
| 24 | Stack Overflow 2025 | 69% higher productivity (27.7 / 41 / 20.4 / 6 / 4.9) | Exact | "27.7% 41% 20.4% 6% 4.9% AI agents have increased my productivity." | same |
| 25 | Stack Overflow 2025 | 17% better team collaboration (6.6 / 10.7 / 40.5 / 20 / 22.2) + quote | Exact | "Only 17% of users agree that agents have improved collaboration within their team" | same |
| 26 | Stack Overflow 2025 | 66% "almost right"; debugging 45.2% (45%) (quote) | Exact. This resolves C-039 (earlier Unverifiable because r1 gave no link) | "'Debugging AI-generated code is more time-consuming' (45%)" | same |
| 27 | Stack Overflow 2025 | "run by Stack Overflow, which does not sell AI coding tools" | Not in source. The page says nothing on this. Stack Overflow does have AI products and data licensing (outside knowledge, not checked) | – | same |
| 28 | Stack Overflow 2025 | Does not break out solo founders or teams ≤10 | Exact for the results page. The survey asks company size (§4.2) but gives no AI results by size | "4.2. Company info / Company size" | same |
| 29 | Stack Overflow 2025 | "First public version: 2025" | No date given (rule e) | – | same |
| 30 | Chen & Stratton | Procurement timing "which interviews show takes 'anywhere between six and twelve months'" | Roughly right. This is **one** interviewee. The quote box beside it has another saying approval came "within a day" (rule g) | "the approval will take anywhere between six and twelve months" / "Usually, this happens within a day for us." | https://fion.ac/jellyfish.pdf |
| 31 | Chen & Stratton | Survey of 100 Prolific engineers; 21 qualitative interviews | Exact | "a survey of 100 Prolific engineers"; "qualitative interviews with 21 workers at software companies" | same |
| 32 | Chen & Stratton | Quote "covering 445M work events — GitHub coding activity, Jira issues, and Google Calendar events — for 720,542 workers at 655 firms." | Exact (numbers already C-134) | as quoted | same |
| 33 | Chen & Stratton | 20,315,197 Google Calendar events, 6.59 per worker-month (quote) | Exact. Calendar data covers only a subset of 192 firms (29.3%), see C-245 | "Our analysis sample covers 20,315,197 events, for an average of 6.59 per worker-month." | same |
| 34 | Chen & Stratton | "engineers spend 30–40% of their time writing code"; 60–70% non-coding (calculated) | Exact; the arithmetic is fine. "Non-coding" here means **code review and management** inside large firms, not customer work. The range joins an imputation (40.8%) and a survey (30.8%), see C-141 | "finding that engineers spend 30–40% of their time writing code; the remainder goes to these complementary tasks" | same |
| 35 | Chen & Stratton | Table 5: d ln A_C 0.552 (0.132); A_R −0.073 (0.051); L_C −0.257 (0.078); L_R 0.361 (0.080); n 0.159 (0.098) | Exact (row labels garble in the PDF text, but the numbers and order match) | "0.552∗∗∗ (0.132) -0.073 (0.051) -0.257∗∗∗ (0.078) 0.361∗∗∗ (0.080) 0.159 (0.098)" | same |
| 36 | Chen & Stratton | J = 2.914, p = 0.233; 6 moments, 4 free parameters | Exact | "statistic 2.914 … p-value 0.233"; "four free parameters and two degrees of freedom" | same |
| 37 | Chen & Stratton | +73.7% coding productivity, −7.0% review productivity, −22.7% coding labour, +43.4% review labour (quote) | Exact quote. But these are **model-inferred**, not observed; the paper says it does not observe time-allocation changes. "Per firm" is r5's own addition | "We observe … but not … how workers change their time allocation between coding and review." | same |
| 38 | Chen & Stratton | Real engineering teams; no ≤10 split | Exact. Firms are large: mean 1,676.6 workers, 248.9 active engineers (C-140) | – | same |
| 39 | Gupta, Qian, Simintzi & Sun | 94,789 startups; on average 11 workers, $3M raised, $700k revenue (quote) | Exact | "a quarterly panel of 94,789 startups … On average, these firms employ 11 workers" | https://afajof.org/management/viewp.php?n=211120 |
| 40 | Gupta et al. | "shrinking by 7.5% to 8% under full GenAI exposure toward ~10 workers" | Roughly right. "~10 workers" is r5's own unlabelled calculation (rule b) for a hypothetical startup with exposure = 1. In Table 1 the 90th-percentile exposure is 0.50. At median exposure the paper gives a **3.1%** decline | "for a median-exposure startup (exposure = 0.405), the implied effect is a 3.1% decline" | same |
| 41 | Gupta et al. | "regression tables do not split ≤10 versus >10 workers" | Exact, but incomplete. Table 1 shows **median employment 6** (p90 34), so most of the sample is ≤10. The paper also splits by size at ≤50 (App. Fig. B2) and **by founders' coding experience** (Fig. 3b). r5 mentions neither | "Emp. Size 11.00 12.96 1 6 34"; "(b) by Founder's Coding Experience" | same |
| 42 | Gupta et al. | Founded 2018–2021; observed July 2021 – Aug 2025 | Exact | "firms founded between 2018 and 2021"; "between July 2021 and August 2025" | same |
| 43 | Gupta et al. | "UNC Kenan-Flagler and Wharton academic authors, no vendor funding" | Roughly right. The fourth author is listed as University of Pennsylvania (sas.upenn.edu), not Wharton. There is no funding statement; only seminar thanks | "¶University of Pennsylvania, Email: sunyifan@sas.upenn.edu"; "We are grateful to seminar participants at Purdue University." | same |
| 44 | Gupta et al. | First public version 24 Feb 2026 | Exact for this draft's date. Earlier versions not checked | "February 24, 2026" | same |
| 45 | Gupta et al. | Exposure mean and median 31%, SD 10 pp, vs 35% for public firms (quote) | Exact quote. But the paper's own **Table 1 prints mean 0.39, SD 0.11, p50 0.41**: an internal inconsistency r5 doesn't notice | "Startups in our sample have both a mean and median Gen AI task exposure score of 31%" vs "GenAI Exposure 0.39 0.11 0.25 0.41 0.50" | same |
| 46 | Gupta et al. | Coefficient −0.078, about 7.5% decline (quote) | Exact | "the coefficient on Gen AI Exposure × Post is –0.078, implying … about a 7.5 % decline" | same |
| 47 | Gupta et al. | Quote "an 8% reduction in employment size post-ChatGPT" | Roughly right. The figure is right but the wording is not verbatim (rule a) | "Startups fully exposed to Gen AI experienced an 8% reduction in employment, relative to the pre-treatment level." | same |
| 48 | Gupta et al. | Senior share +3.1% of mean, median tenure +8.7% (quote) | Exact | as quoted | same |
| 49 | Gupta et al. | Execution score −2.2%, managerial score +1.6% of mean (quote) | Exact (the quote is cut mid-sentence). The scores describe **employees' occupations**, predicted by an LLM from job data, not time use | "We predict managerial score using a chat prompt to LLM API" | same |
| 50 | Gupta et al. | Quasi-experimental DiD / event study | Exact. The "treatment" is occupational GenAI exposure × ChatGPT's release, **not use of AI coding tools** | "Exploiting the release of ChatGPT" | same |
| 51 | JetBrains (Sergeyuk et al.) | N = 800 (400 AI users, 400 non-users), 151,904,543 events | Exact | "400 AI users … 400 AI non-users"; "151,904,543 logged events performed by the 800 users" | https://blog.jetbrains.com/research/2026/04/ai-impact-developer-workflows/ |
| 52 | JetBrains | Quote "N = 62 professional developers" | Roughly right. N is right but the quote is not verbatim in the cited blog (rule a) | "In total, 62 developers completed the survey"; arXiv abstract: "a survey of 62 professionals" | same; https://arxiv.org/abs/2601.10258 |
| 53 | JetBrains | October 2022 – October 2024 | Exact | "devices that were active in both October 2022 and October 2024" | blog |
| 54 | JetBrains | "Fraser & Sergeyuk … First public version: April 15, 2026" | Contradicted. The blog post (by Fraser and Sergeyuk) is dated 15 Apr 2026. The study itself, "Evolving with AI: A Longitudinal Analysis of Developer Logs" by Sergeyuk, Huang, Karaeva, Serova, Golubev and Ahmed, was posted as arXiv 2601.10258 **v1 on 15 Jan 2026** (rule e). Fraser is not an author of the paper | blog HTML "2026-04-15"; arXiv v1 "Thu, 15 Jan 2026" | blog; https://arxiv.org/abs/2601.10258v1 |
| 55 | JetBrains | Run by JetBrains, which makes the JetBrains AI Assistant studied; Weak | Exact. AI users are defined by their use of JetBrains AI Assistant | "devices interacted with JetBrains AI Assistant at least once a month" | blog |
| 56 | JetBrains | "more than half said that their coding time decreased … about 15% … increased" (quote) | Exact. This is perception, and all respondents were AI users | as quoted | blog |
| 57 | JetBrains | "+6 IDE activations per month … −7 per month" (quote) | Exact. The unit is a two-year trend in monthly counts. "Context switching" here means returning to the IDE window, not customer work | as quoted | blog |
| 58 | Teutloff (Q2) | "Human founders … framed AI tools as a psychological coping buffer to avoid direct human rejection"; quote "AI as Psychological Buffer Described interviews as stressful. Explicitly framed AI as coping tool." | **Contradicted.** The quote joins two **columns** of Table 1: humans "Described interviews as stressful", while the **synthetic personas** "Explicitly framed AI as coping tool". The abstract assigns the buffer framing to the synthetic personas. "To avoid direct human rejection" is not in the paper | Abstract: "founders worried about … the stress of real customer validation, while synthetic personas … framed AI as a psychological buffer" | https://arxiv.org/pdf/2509.02605 |
| 59 | Teutloff (Q2) | "The most intimidating thing is you go out and have to talk to these people." | Exact (one human founder) | as quoted | same |
| 60 | Teutloff (Q2) | "both human founders and synthetic founder personas emphasized … pre-orders, deposits, or onboarding effort" | Roughly right. That specific list is the synthetic personas'. The human line is about payment | "Human founder: '[Only] if people are paying money, then it's proven.'" | same |
| 61 | Teutloff (Q2) | Synthetic personas: validation only "counts" with commitment (quote) | Exact | as quoted | same |
| 62 | Teutloff (Q2) | "Not only they will be your first adopters … financially support you." | Exact (a human-only theme) | as quoted | same |
| 63 | Teutloff (Q2) | "That is the question of this century. How can I prove that this information is true?" | Exact | as quoted | same |
| 64 | Li, Hou, Lin, Zhu, Cao & El Ali | Qualitative interviews, N = 20 (quote "Drawing on interviews with 20 UX professionals across enterprises, startups, and academia") | Exact, checked on **arXiv 2509.10652v1**. r5 links ResearchGate (rule c). The brief says this paper wasn't found on arXiv; it is there | as quoted (abstract) | https://arxiv.org/abs/2509.10652v1 |
| 65 | Li et al. | Population "UX professionals, product managers, engineers, and startup founders"; no ≤10 split | Roughly right, but it hides the mix. By role: 7 designers, 3 UX researchers, 5 engineers, 2 PMs, 4 founder/hybrid designer-developers. By organisation: 8 at >10,000 employees, 4 at 1,000–10,000, 2 at 500–1,000, **3 at startups <50**, 3 academic. Most come from large organisations (rule h) | Table 1 / Table 2 of v1 (read through WebFetch) | same |
| 66 | Li et al. | First public version 12 Sep 2025 | Exact (v1; v2 6 Feb 2026, v3 1 May 2026) | arXiv history | same |
| 67 | Li et al. | "independent of coding IDE vendors" | Roughly right. Author affiliations include Notion Labs and Collov AI (AI product companies, not IDE vendors); no funding statement seen | – | same |
| 68 | Li et al. | "four-stage workflow of ideation, AI generation, debugging, and review" | Exact | as quoted | same |
| 69 | Li et al. | Cites "<44% of AI-generated code" and "decline of approximately 13% relative to less-exposed occupations" | Exact. Both are **citations of other work** (Becker 2025; Brynjolfsson et al.), as r5 says | "accepting <44% of AI-generated code (Becker et al., 2025)" | same |
| 70 | Li et al. | "some practitioners use LLMs to 'generate and simulate personas to aid empathy'" | **Contradicted (misattributed).** This is a related-work sentence about Shin et al., not something the participants did | "Shin et al. used LLMs to generate and simulate personas to aid empathy." | same |
| 71 | Li et al. | "We find tensions between efficiency-driven prototyping … within teams." | Exact | as quoted | same |
| 72 | Kim, Kang & Song | Breaks out solo (1 maker) vs team sizes 2, 3, 4, 5, 5+ | Exact | "size bins (2, 3, 4, 5, and 5+ members)" | https://arxiv.org/pdf/2605.10291 |
| 73 | Kim, Kang & Song | 12-month window; 9.6-month mean time to first update (quote) | Exact (footnote 2) | "Given a mean time to first update of 9.6 months, most ventures that update do so within the first year." | same |
| 74 | Kim, Kang & Song | Share of one-shot launches rose from ~95% to nearly 97% | Roughly right. Footnote 3 is quoted Exact, but the main text gives this for **solo** ventures (95.1% → 97%). The smaller rise for teams (b = 0.004, p < 0.05) is left out (rule g) | "The one-shot rate among solo ventures rises from 95.1% to 97%" | same |
| 75 | Kim, Kang & Song | "Specifically, we test whether ventures launched after November 30, 2022 were more likely to be 'one-shot'…" | Exact (App. B2). The design for this outcome is a **simple pre–post** comparison with no control group, not DiD | "OneShot = α + βPost + ε" | same |
| 76 | Kim, Kang & Song | "The rise in one-shot entry suggests … short-lived attempts to test ideas…" | Exact | as quoted | same |
| 77 | Kim, Kang & Song | "Rather than validating offline before building, solo founders increasingly ship low-commitment one-off builds"; one-shot = "never updated again" | Not in source. This is r5's inference; the paper measures nothing about validation. "One-shot" means **no follow-up Product Hunt post** within 12 months, not that the product was never updated | "has no follow-up post within 12 months" | same |
| 78 | Kim, Kang & Song | "SNU Business School authors, independent of vendors" | Affiliation: Exact. Funding: no statement (C-154) | "SNU Business School, Seoul National University" | same |
| 79 | Fotaris & Mastoras | N = 4 student submissions, ≤10 per team; Brighton; 2025–2026; all four quotes | Unverifiable. The Brighton PDF returns 403; web search found no other copy. "≤10 members per team" looks like r5's assumption | – | https://research.brighton.ac.uk/files/69723762/C01_2026_From_Vibe_Coding_To_Playable_EERs.pdf |
| 80 | Cheng & Gao | 291,314 launches, Jan 2018 – Apr 2026, distinctive share 25% → 16%, abstract quote, January 2026, independent | Unverifiable. ResearchGate and SSRN 7151418 both return 403, and no open copy was found | – | ResearchGate 410660744 / SSRN 7151418 |
| 81 | METR AI usage survey (May 2026) | "pooled in main medians" | Exact. Subgroups are by AI use, experience, tool, startup work and METR staff; there are no founder-specific value results | "higher perceived uplift among people who … work at startups" | https://metr.org/blog/2026-05-11-ai-usage-survey/ |
| 82 | METR survey | 1.4–2x value, 3x speed (quote) | Exact (the 3x is already C-046) | as quoted | same |
| 83 | METR survey | Value is lower "**because** cheap AI coding induces workers to build low-priority features" (substitution quote) | Roughly right: overstated. The quote is Exact, but it is one of three ways speed "may differ" from value, and METR calls substitution something it "had hypothesized", not a finding | "We had hypothesized … that AI users were substituting into lower-value tasks" | same |
| 84 | METR survey | Dashboard example; heading "Low-Priority Features Nobody Asked For"; "unrequested interactive dashboards" | Roughly right. The quote is Exact, but it is a **hypothetical** ("researchers could…") explaining the value-vs-speed distinction. "Unrequested" and "nobody asked for" are not in the source | "researchers could use AI to quickly build an interactive dashboard for their data" | same |
| 85 | METR survey | Collects respondents' "allocation of work time by activity" (not stated by r5; relevant to Q1) | Exact, but **unpublished**: METR says it lacked capacity to analyse it | "Our dataset is richer than we had capacity to analyze here – containing … participant work time allocation" | same |

Verdict counts (85 rows): Exact 55 · Roughly right 22 · Not in source 4 (#4, #27, #77, plus the funder part of #5) · Contradicted 3 (#54, #58, #70) · Unverifiable 2 rows (#79, #80, covering about 10 separate figures and quotes).

## Ratings

- **METR 2025: "Strong at the task level (N = 246), Moderate at the developer level (N = 16)."** I disagree with "Strong". The 246 tasks are clustered within 16 people, and earlier checks already flagged N = 16. Overall it is Moderate. It also measures OSS maintainers' coding sub-activities, so for Q1 it is only a distant proxy.
- **Chen & Stratton: Strong.** It meets the rubric for its causal code-output estimates. But the numbers r5 uses for time division are a descriptive imputation plus a Prolific survey (30–40%) and model-inferred labour shifts (−22.7% / +43.4%). The paper says it does not observe time allocation. Those numbers should not carry a "Strong" label. The firms are large, and the data partner (Jellyfish) reviewed the paper (C-136).
- **Gupta et al.: Strong.** It meets the rubric as written (continuous-treatment DiD, N = 94,789, academic, significant). But the treatment is occupational GenAI exposure at ChatGPT's release, not AI coding tool use. The 7.5–8% applies to a hypothetical fully exposed firm; at median exposure the effect is 3.1%. There is no funding statement.
- **Kim, Kang & Song: Strong.** The outcome r5 uses here (one-shot entry) is a pre–post comparison with no control group. The solo-vs-team DiD has 128 observations (C-152). For this outcome it should be Moderate at most.
- **Cheng & Gao: Strong.** Unverifiable: I could not see the design or any significance test.
- Agreed: Teutloff Weak, Stack Overflow Weak, JetBrains Weak (observational, vendor-run, survey N = 62), Li et al. Weak, Fotaris Weak, METR survey Weak.

## Flags

### 1. Supports "AI-heavy founders ship more without better results, and cheaper building crowds out customer validation" too neatly
- **Teutloff "psychological buffer"** (#58): r5 has human founders framing AI as a way to avoid talking to customers. In the paper that framing belongs to the **synthetic personas**; the humans only said interviews are stressful. The study is also about AI *validation* tools, not coding tools. If anything, the humans describe AI speeding up validation ("six months → six hours"), not crowding it out.
- **Kim, Kang & Song** (#77): "Rather than validating offline before building" is r5's inference. The paper measures follow-up Product Hunt posts, not validation, and the solo-only 95.1 → 97% is shown without the team result.
- **METR survey** (#83–84): substitution is METR's *hypothesis* and the dashboard a *hypothetical*. r5 turns them into a finding about "features nobody asked for".
- **Chen & Stratton** (#37): the coding-to-review labour shift is inferred from a structural model, not observed.
- **Fotaris** (unverifiable): four student escape-room projects are presented as "unvalidated features failing user testing". The setting is a classroom, not founders.
- Counter-direction left in plain sight: Teutloff's human-only theme is that founders *value* early customer relationships; Stack Overflow and JetBrains users report time savings, but these are perception measures that say nothing about customer work.

### 2. "Strong" ratings resting on vendor funding, vendor-run research or small samples
- METR 2025 "Strong at task level": 16 developers.
- Kim, Kang & Song: a pre–post outcome, and 128 observations in the DiD.
- Gupta et al. and Chen & Stratton: the rubric is met, but the treatment (Gupta) or the time measure (Chen & Stratton) is not what Q1 asks about.
- Cheng & Gao: Strong with an unverifiable source.

### 3. Conclusions built by combining separate datasets or studies
- The Q1 "time division" section sets side by side METR's within-coding activity shares (OSS maintainers), Chen & Stratton's coding vs review/management split (large firms), JetBrains' IDE window activations and Stack Overflow agreement scores. None of them measures customer or market work, and they share no unit.
- Chen & Stratton's 30–40% joins a telemetry imputation and a separate Prolific survey (C-141).

### 4. Questions or sub-questions answered "not found"
- **Q1 (founder or small-team time on building vs customer work): "Not found" is honest.** No cited source measures it. Near-misses r5 doesn't mention:
  - The METR May 2026 survey **collected work-time allocation by activity** from 349 people, including 48 founders and managers, but did not analyse or publish it (#85). This is the closest existing dataset; it would be worth asking METR about.
  - Chen & Stratton have Google Calendar meeting data, but only for large firms and only coding vs non-coding.
  - Gupta et al.'s sample has **median 6 employees** and a split by founders' coding experience, but it measures headcount composition, not time.
- **Q2 (pre-build validation counts): "Not found" is honest.** Teutloff is qualitative and about AI validation tools. Kim, Kang & Song measure post-launch persistence.
- **Q2 sub-questions r5 doesn't declare:**
  - Frequency of customer contact: no measurement anywhere in the range.
  - Unrequested features: no measurement. r5 fills the gap with METR's hypothetical dashboard.
  - Both should be stated as "not found".

### 5. Framing misstates what the study measured
- **Teutloff:** interviews were about AI *market-validation* tools, not AI coding tools; the coping-tool framing is synthetic, not human (#58); "solo and small-team" is not in the paper (#4); the six-months line is one founder (#7).
- **METR 2025:** the time shares are coding sub-activities of OSS maintainers on mature repos, not building vs customer work. They come from 74 recordings / 84 h, not 143 h (#16).
- **Stack Overflow:** filed under "Findings on Time Division" but contains no time-use measure, only agreement items.
- **Gupta et al.:**
  - Exposure is occupational GenAI exposure, not coding-tool adoption.
  - The scores describe employees' occupations, not time use.
  - It sits under "Larger Companies or Samples Not Breaking Out Small Teams" although its median firm has 6 employees (rule h, the wrong way round).
- **JetBrains:** "context switching" means returning to the IDE window; perceived coding-time change comes from AI users only.
- **Li et al.:** mostly large-enterprise UX staff (12 of 20 at organisations with ≥1,000 employees; 3 at startups <50). The persona-simulation detail is a cited prior study (#70). Nothing in it measures validation.
- **Kim, Kang & Song:** "never updated again" is really "no follow-up Product Hunt post within 12 months" (#77).
- **METR survey:** a hypothesis presented as a finding (#83–84).
- **Rule breaches:**
  - (a) Not-verbatim quotes: #2, #3, #13, #47, #52, plus the table splice in #58.
  - (b) "~10 workers" is r5's own figure (#40).
  - (c) Quotes cited to ResearchGate: #9 (METR), Li et al., Cheng & Gao.
  - (e) Dating: JetBrains is dated by its blog post rather than arXiv v1 (#54); Stack Overflow has no date (#29).
  - (g) One-sided reporting: only one of the procurement quotes (#30); the team one-shot result is omitted (#74).
  - (h) Gupta and Li et al. placed in the wrong population group.

## New primary sources (not in evidence.md Part 4)

- Gupta, Qian, Simintzi & Sun, "Generative AI and Entrepreneurship" (AFA 2026 submission, draft 24 Feb 2026): https://afajof.org/management/viewp.php?n=211120
- Sergeyuk, Huang, Karaeva, Serova, Golubev & Ahmed, "Evolving with AI: A Longitudinal Analysis of Developer Logs" (ICSE 2026; arXiv 2601.10258, v1 15 Jan 2026). r5 cites the JetBrains blog post by Fraser & Sergeyuk.
- Li, Hou, Lin, Zhu, Cao & El Ali, "Vibe Coding for UX Design" (arXiv 2509.10652, v1 12 Sep 2025). r5 cites ResearchGate.
- Fotaris & Mastoras, "From Vibe Coding to Playable EERs" (Brighton, 2026; not accessible).
- Cheng & Gao, "Does Generative AI Make Startup Ideas Alike? Evidence from Product Hunt" (SSRN 7151418; not accessible).

Already in Part 4: METR 2025, Stack Overflow 2025, Chen & Stratton, Kim, Kang & Song, Teutloff, METR May 2026 survey.

## Not checked

- **Fotaris & Mastoras:** all claims (#79). The Brighton PDF returns 403 and no open copy was found; no bot-protection workaround was tried.
- **Cheng & Gao:** all claims (#80). ResearchGate and SSRN return 403.
- **Li et al.:** read through WebFetch of arXiv v1 HTML. The tool covered the first 100k of 159k characters, and its summary reported the quotes and Tables 1–2 (roles and organisation sizes). The acknowledgements were cut off, so a funding statement may exist.
- **JetBrains paper:** only the arXiv abstract page was read, not the full paper.
- **Gupta et al.:** earlier public versions, if any, not searched.
- **Stack Overflow's AI products:** not checked against a source (#27).
- **Skipped as already covered:** C-046/047/054/056 (METR survey N, dates, audit), C-058/060/065/066 (METR 2025), C-134/135/136/140/141/245 (Chen & Stratton), C-150/152/154 (Kim, Kang & Song), C-165–168 (Teutloff).
