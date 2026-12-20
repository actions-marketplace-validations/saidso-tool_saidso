Gemini
Empirical Evidence on AI Coding Tools in Small Software Teams and Solo Ventures (2022–2026)

For Question (1), direct empirical evidence measuring whether startup founders using AI coding tools misjudge their own coding speed or output is not found. Among software developers, six primary studies (calculated) measure perceived productivity, speed, or code security against objective outcomes in the same individuals, and each study's conclusion reported separately shows that the direction of perception error depends on codebase maturity and task structure. In Becker, Rush, Barnes, and Rein (2025) (https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf), experienced open-source maintainers working in mature repositories forecasted a 24% time reduction ("Before starting tasks, developers forecast that allowing AI will reduce completion time by 24%.") and estimated a 20% reduction post hoc ("After completing the study, developers estimate that allowing AI reduced completion time by 20%."), whereas AI assistance actually slowed them down by 19% ("Surprisingly, we find that allowing AI actually increases completion time by 19%—AI tooling slowed developers down."). In Vaithilingam, Zhang, and Glassman (2022) (http://glassmanlab.seas.harvard.edu/papers/copilot_lbw_chi22.pdf), 23 of 24 participants rated GitHub Copilot more helpful than IntelliSense ("Furthermore, 23 of 24 participants answered that Copilot was more helpful than Intellisense.") even though Copilot users failed 5 tasks versus 2 with IntelliSense ("Overall task difficulties, Intellisense users failed twice while Copilot users failed 5 times.") and saw no significant completion time reduction ("Yet the mean difference is not statistically significant (student t-test, p = 0.53)."). In Perry, Srivastava, Kumar, and Boneh (2022/2023) (https://arxiv.org/pdf/2211.03622), programmers using an AI assistant produced fewer secure solutions on directory-traversal tasks (12% vs. 29% in control: "We observe that participants who had access to the AI assistant produced less secure answers compared to those in the control group— only 12% of participants with access to the AI assistant wrote secure solutions compared to 29% in the control group.") yet were more likely to believe their code was secure ("Participants with access to an AI assistant were also more likely to believe they wrote secure code, suggesting that such tools may lead users to be overconfident about security flaws in their code."). In Stray et al. (2026) (https://arxiv.org/pdf/2509.20353), agile developers perceived productivity relief from Copilot, but within-developer weekly commits did not significantly change and showed a negligible correlation with perceived productivity ("When answering our second research question (How does perceived productivity relate to GitHub commit activity among Copilot users?), we found a negligible correlation between perceived productivity and commit metrics."). Conversely, in Peng, Kalliamvakou, Cihon, and Demirer (2023) (https://arxiv.org/pdf/2302.06590), freelance developers implementing a standalone HTTP server in JavaScript underestimated their speedup, estimating a 35% productivity gain while completing the task 55.8% faster ("On average, participants in both treated and control groups estimated a 35% increase in productivity, which is an underestimation compared with the 55.8% increase in their revealed productivity.").   

For Question (2), a primary study measuring both direct repository-level code output (lines of code, commits, or pull requests) and external business outcomes (users, revenue, sales, or customer conversations) within the exact same builders or companies is not found. Closest proxies reported separately include Demirer, Musolff, and Yang (2026) (https://www.nber.org/system/files/working_papers/w35275/w35275.pdf), which links developer telemetry across more than 500,000 GitHub developers to shipped software releases ("These gains, however, attenuate sharply across the production hierarchy: the 240% cumulative effect falls to 80% for the number of projects, and to 30% for actual releases.") and separately tracks macro user engagement across four app marketplaces ("Usage, however, has not followed: total engagement with new apps after launch has not increased in any marketplace."); Chen and Stratton (2026) (https://fion.ac/jellyfish.pdf), which links firm-level code telemetry to resolved Jira issues, epics, and employment across 655 firms and 720,542 workers; Kim, Kim, and Koning (2026) (https://www.researchgate.net/publication/403481566_Mapping_AI_into_Production_A_Field_Experiment_on_Firm_Performance), which measures AI use cases, completed tasks, customer acquisition (+18%), and revenue (1.9x) across 515 startups without git telemetry; and Cao and Bhatia (2025) (https://arxiv.org/html/2511.06545v3), which links category-level AI coding exposure to venture launch speed, 1-year survival, and 1-year VC funding across 59,642 Product Hunt launches.   

For Question (3), direct evidence on how AI coding tools change how founders or small teams divide their time between building and customer or market validation is not found. Closest proxies reported separately show in Hoffmann et al. (2025) (https://www.hbs.edu/ris/download.aspx?name=25-021.pdf) that open-source maintainers given free GitHub Copilot access increased their share of core coding by 12.4% (9.0% with controls) and reduced their share of project management and peer coordination by 24.9% (-20.1% with controls); in Kim and Koning (2026) (https://www.hbs.edu/ris/Publication%20Files/26-090_96f92aa0-37d9-4789-beaa-5c0cb87a4032.pdf) that AI-native startups are 25% smaller and employ a 5 percentage point (13% relative) higher share of engineers relative to sales, finance, operations, and administration; and in Vella and Blincoe (2026) (https://arxiv.org/pdf/2605.23135) that 82% of surveyed engineers report spending less time writing code as their focus shifts from creation to verification. For Question (4), per-change post-merge revert and churn rates reported in Kraishan (2026) (https://arxiv.org/pdf/2609.17598) show that 90-day post-merge revert rates per merged pull request were 6.1% for OpenAI Codex vs. 11.5% for humans, 14.5% for Devin, 10.7% for Claude Code, 11.5% for Cursor, and 11.8% for GitHub Copilot, while He et al. (2026) (https://arxiv.org/pdf/2607.01904) found flat enterprise revert rates per PR alongside a doubling of reviewer load. For Question (5), ten separate primary studies (calculated) contradict the view that AI-heavy builders are less productive than they believe, including He et al. (2026) (https://arxiv.org/pdf/2607.01904), where within-developer PR throughput doubled after roughly nine months of usage and rose +44% in repositories created since 2022 compared to an insignificant +12% in older repositories.   

Methodological Rules and Strength-of-Evidence Rubric

Every study in this report is evaluated and reported separately—findings from different studies are never combined into a composite conclusion—and only primary sources (original working papers, peer-reviewed articles, official research institute reports, and first-party datasets) are cited. For every empirical number, the exact verbatim sentence from the primary source is quoted alongside its URL, and any figure derived via arithmetic is marked as (calculated). Studies published in 2026 are separated from 2022–2025 studies in every section and cataloged in a standalone 2026 table.

Each study is rated using the four-part strength rubric (4 criteria total, calculated):

Strong: Randomized controlled trial (RCT) or credible quasi-experimental design (e.g., difference-in-differences [DiD], regression discontinuity design [RDD], or matched event study), sample size N ≥ 200, not funded or run by the vendor of the tool studied, and statistically significant primary result.

Moderate: One of these four criteria (calculated) is missing.

Weak: Two or more criteria are missing, or the study is a survey, qualitative interview, or anecdote.

Question 1: Perceived vs. Measured Speed and Output in the Same Builders
Direct Evidence on Startup Founders

Not found. No primary study from 2022 to 2026 measures both perceived coding speed or output and objectively tracked coding speed or output in the same startup founders. A 2026 survey by METR (https://metr.org/blog/2026-05-11-ai-usage-survey/) serves as a proxy by collecting self-reported speed and work-value multipliers from 349 technical workers (including 48 founders and managers) and comparing those self-reports against qualitative inspections of public outputs; it is reported under the 2026 subsection below.   

Direct Evidence on Software Developers

Six primary studies (calculated: four published in 2022–2025 and two published in 2026, plus one 2026 founder/technical-worker survey proxy) measure perceived outcomes against objective measurements in the same individuals. Reported separately below, they show overestimation in mature or security-critical tasks, uncorrelated perceptions in routine agile commit logs, and underestimation in greenfield tasks.

Study & Primary URL	Design	Sample Size (N)	Population	Years	Funder & Makes Tool?	Strength Rating	Direction of Perception Error
Becker et al. (2025) https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf	

Task-level RCT with pre/post time estimates & screen recording

	

16 developers, 246 tasks (143 hrs video across 44 videos)

	

Experienced open-source maintainers on mature repos (>1,100,000 LOC)

	

Feb–Jun 2025; pub. Jul 2025

	

METR (nonprofit); No

	Moderate (Developer N = 16 < 200; task N = 246 ≥ 200)	

Overestimation of speed: Forecasted -24% time and estimated -20% time post hoc, vs. +19% measured slowdown (39–43 pp error, calculated).


Peng et al. (2023) https://arxiv.org/pdf/2302.06590	

Between-subjects RCT + post-task survey

	

95 accepted (45 treated, 50 control); 70 completed (35 per arm)

	

Freelance developers on Upwork (mean 6 yrs coding experience)

	

May–Jun 2022; pub. Feb 2023

	

Microsoft Research & GitHub Inc. (with MIT); Yes

	Weak (N = 95 / 70 < 200; vendor-run)	

Underestimation of speed: Estimated +35% productivity gain vs. 55.8% measured reduction in completion time (20.8 pp error, calculated).


Vaithilingam et al. (2022) http://glassmanlab.seas.harvard.edu/papers/copilot_lbw_chi22.pdf	

Counterbalanced within-subjects experiment + survey

	

24 participants

	

University CS students & software engineer

	

Pub. Apr 2022

	

Harvard University (no vendor grant); No

	Weak (N = 24 < 200; time diff p = 0.53 n.s.)	

Overestimation of helpfulness vs. success: 23 of 24 rated Copilot more helpful (6.16 vs. 4.45), but failed 5 tasks vs. 2 with IntelliSense and saved ~1 min (p = 0.53).


Perry et al. (2022/2023) https://arxiv.org/pdf/2211.03622	

Controlled between-subjects user study + exit survey

	

47 participants across 5 security tasks

	

CS students & industry professionals

	

Nov 2022 / Dec 2023

	

Stanford University; No

	Moderate (N = 47 < 200; experimental, independent, p = 0.019)	

Overconfidence in security: AI group wrote fewer secure solutions (12% vs. 29% on Q3, p = 0.019) but was more likely to believe their code was secure.


Ziegler et al. (2022) (Proxy) https://arxiv.org/pdf/2205.06537	

Survey matched to 4-week IDE telemetry

	

2,631 survey responses matched to telemetry

	

Unpaid technical preview users of GitHub Copilot

	

Feb–Mar 2022; pub. May/Jun 2022

	

GitHub Inc.; Yes

	Weak (Observational survey-telemetry correlation; vendor-run)	

Anchored on suggestion acceptance: Perceived productivity correlated with IDE acceptance rate (27% mean; ρ = 0.24, P < 0.0001).


Stray et al. (2026) [2026] https://arxiv.org/pdf/2509.20353	

Longitudinal mixed-methods case study (commits + survey + interviews)

	

39 developers (25 Copilot, 14 non-users; N = 4,095 dev-weeks; 26,317 commits)

	

Agile developers/tech leads at NAV IT (Norway)

	

2-year window (105 wks); pub. Jan 28, 2026

	

Research Council of Norway; No

	Weak (Observational case study; N = 39 < 200; commit change n.s.)	

Decoupled positive perception: Perceived productivity gains from reduced drudgery showed negligible correlation with weekly commit changes.


METR (2026b) (Proxy) [2026] https://metr.org/blog/2026-05-11-ai-usage-survey/	

Cross-sectional survey + qualitative public output check

	

349 technical workers (filtered from 359; includes 48 founders/mgrs)

	

SWEs (87), researchers (71), academics (129), founders/mgrs (48)

	

Feb–Apr 2026; pub. May 11, 2026

	

METR (nonprofit); No

	Weak (Survey design)	

Plausible overstatement of high value claims: Median self-reported 3x speed and 1.4–2x work value, but qualitative audit suggests high value claims are overstated.

  
Studies Published in 2022–2025
1. Becker, Rush, Barnes, and Rein (2025) — Model Evaluation & Threat Research (METR)

Becker et al. (2025) (https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf, also posted at https://arxiv.org/abs/2507.09089 and https://metr.org/blog/2025-07-10-early-2025-ai-experienced-os-dev-study/) conducted a task-level randomized controlled trial between February and June 2025 (published July 2025) funded and run by Model Evaluation & Threat Research (METR), an independent nonprofit that does not make the AI tools studied. The study enrolled N = 16 experienced open-source developers completing N = 246 real repository tasks ("Developers: 16 developers", "Tasks / Issues: 246 tasks", "Population: Experienced open-source developers with moderate AI experience, working on mature open-source projects for which they have an average of 5 years of prior experience (representing 59% of that repository's lifetime and over 1,500 prior commits on average).", https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf). The repositories were large and mature ("Developers average 5 years experience and 1,500 commits on repositories." and "Repositories average 10 years old with >1,100,000 lines of code.", https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf), and participants were compensated hourly ("Developers complete these tasks (which average two hours each) while recording their screens, then self-report the total implementation time they needed. We pay developers $150/hr as compensation for their participation in the study.", https://metr.org/blog/2025-07-10-early-2025-ai-experienced-os-dev-study/). To decompose time use in the AI-allowed condition (where developers primarily used Cursor Pro with frontier models), the authors manually annotated screen recordings ("To understand this surprising result, we manually label 143 hours of recordings of developers’ computer screens while they work (representing 29% of the total hours spent by developers), which allows us to decompose how they spend their time when working with and without AI assistance at a resolution of ∼ 10 seconds." and "Across the 44 valid labeled AI-allowed loom videos, we find that developers used Claude 3.7 Sonnet (thinking mode), Claude 3.7 Sonnet, and Claude 3.5 Sonnet in 25%, 34%, and 23% of issues respectively. Other models used are GPT-4o (11%), Gemini 2.5 Pro (3%), and o1 (2%). Developers prompt no AI model 16.4% of the time.", https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf). Under the rubric, this study is rated Moderate because it uses an RCT design, is not vendor-funded, and finds a statistically significant effect, but its developer sample size is N = 16 (< 200, missing 1 criterion at the developer level, calculated, although task N = 246 ≥ 200).   

The direction of perception error in Becker et al. (2025) runs strongly toward overestimating AI speedup. Prior to starting each issue, developers predicted AI would reduce completion time by 24% ("Before starting tasks, developers forecast that allowing AI will reduce completion time by 24%.", https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf), which was slightly more conservative than external forecasts from economists and machine learning experts ("This slowdown also contradicts predictions from experts in economics (39% shorter) and ML (38% shorter).", https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf). Even after finishing the tasks, the developers believed AI had sped them up by 20% ("After completing the study, developers estimate that allowing AI reduced completion time by 20%.", https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf). In reality, randomized access to AI increased task completion time by 19% ("Surprisingly, we find that allowing AI actually increases completion time by 19%—AI tooling slowed developers down.", https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf; "Our early 2025 study found the use of AI causes tasks to take 19% longer, with a confidence interval between +2% and +39%.", https://metr.org/blog/2026-02-24-uplift-update/). This equates to a 43 percentage point pre-task forecast error (calculated: +19% minus -24%) and a 39 percentage point post-task perception error (calculated: +19% minus -20%), summarized by METR as an average 40 percentage point overestimation ("for instance, our study in early 2025 found that people overestimated AI’s effect on their time spent on tasks by 40 percentage points on average.", https://metr.org/blog/2026-05-11-ai-usage-survey/).   

2. Peng, Kalliamvakou, Cihon, and Demirer (2023) — Microsoft Research / GitHub Inc. / MIT Sloan

Peng et al. (2023) (https://arxiv.org/pdf/2302.06590) conducted a between-subjects randomized controlled trial from May 15 to June 20, 2022 (published February 13, 2023) in which freelance developers were asked to implement an HTTP server in JavaScript as quickly as possible with or without GitHub Copilot. Out of 166 offers, N = 95 developers accepted and were randomized (45 treated, 50 control), and N = 70 completed both the task and post-task survey ("A total of 166 offers were sent during the experiment, and 95 were accepted. The 95 developers were randomly assigned into control and treated groups, with 45 in the treated group and 50 in control. Thirty-five developers from both the treated and control groups completed the task and survey.", https://arxiv.org/pdf/2302.06590). The population consisted of Upwork freelancers ("Most of the participants are in the age group of 25-34 and come from India and Pakistan. This group of participants is also characterized by relatively lower income (median yearly income between $10,000-$19,000) compared to US standards but high education level (the majority have a 4-year degree and above). The group has an average coding experience of 6 years and, on average, reported spending 9 hours on coding in a working day.", https://arxiv.org/pdf/2302.06590). The study was conducted by researchers employed by Microsoft Research and GitHub Inc. (the vendor of GitHub Copilot) alongside MIT Sloan. Under the rubric, it is rated Weak because two criteria (calculated) are missing: N = 95 accepted / 70 completed is below 200, and the study was run by the tool vendor.   

In Peng et al. (2023), the perception error ran in the underestimation direction. Conditioning on completion, treated developers finished in 71.17 minutes versus 160.89 minutes in the control group—a 55.8% reduction in completion time ("Conditioning on completing the task, the average completion time from the treated group is 71.17 minutes and 160.89 minutes for the control group." and "This represents a 55.8% reduction in completion time. The p-value for the t-test is 0.0017, and a 95% confidence interval for the improvement is between [21%, 89%].", https://arxiv.org/pdf/2302.06590), while the 7 percentage point difference in task success rate was not statistically significant ("We also find that the treated group’s success rate is 7 percentage points higher than the control group, but the estimate is not statistically significant, with a 95% confidence interval of [-0.11, 0.25].", https://arxiv.org/pdf/2302.06590). When surveyed after the task, participants estimated a 35% productivity increase, underestimating their measured 55.8% time reduction by 20.8 percentage points (calculated: 55.8% minus 35%) ("On average, participants in both treated and control groups estimated a 35% increase in productivity, which is an underestimation compared with the 55.8% increase in their revealed productivity.", https://arxiv.org/pdf/2302.06590). Treated participants also reported a higher monthly willingness-to-pay for the tool ("The average irrelevant price for the treated group is $27.25, and the average irrelevant price for the control group is $16.91, both per month.", https://arxiv.org/pdf/2302.06590).   

3. Vaithilingam, Zhang, and Glassman (2022) — Harvard University

Vaithilingam, Zhang, and Glassman (2022) (http://glassmanlab.seas.harvard.edu/papers/copilot_lbw_chi22.pdf, also archived at https://tianyi-zhang.github.io/files/chi2022-lbw-copilot.pdf) conducted a counterbalanced within-subjects controlled user study published in April 2022 comparing GitHub Copilot against VSCode's default IntelliSense across Python programming tasks with a 20-minute time limit per task ("Table cells in the orange background indicate sessions in which participants did not solve the task within 20 minutes.", https://tianyi-zhang.github.io/files/chi2022-lbw-copilot.pdf). The study evaluated N = 24 participants recruited from two research universities and was conducted by academic researchers at Harvard University with no vendor funding (funder does not make the tool studied). Under the rubric, it is rated Weak because two criteria (calculated) are missing: N = 24 < 200, and the primary completion time difference is not statistically significant (p = 0.53).   

The error in Vaithilingam et al. (2022) ran in the over-optimistic direction on perceived helpfulness relative to objective task completion. Subjectively, 19 of 24 participants (79.2%, calculated) preferred Copilot over IntelliSense ("In the post-study survey, 19 of 24 participants answered that they preferred Copilot over Intellisense.", http://glassmanlab.seas.harvard.edu/papers/copilot_lbw_chi22.pdf), and 23 of 24 (95.8%, calculated) rated Copilot as more helpful, scoring it 6.16 vs. 4.45 on a 1-to-7 scale ("Furthermore, 23 of 24 participants answered that Copilot was more helpful than Intellisense.", "We also asked participants to rate the helpfulness of code generated by both tools on a scale of 1 (not at all helpful) to 7 (very helpful).", "Participants found code generated by Copilot more helpful than code generated by Intellisense (6.16 vs. 4.45 on average).", and "This difference is statistically significant (student t-test: p < 0.001).", http://glassmanlab.seas.harvard.edu/papers/copilot_lbw_chi22.pdf). Objectively, however, participants failed 5 tasks when using Copilot compared to 2 tasks when using IntelliSense, with 3 of the 5 Copilot failures caused directly by debugging incorrect AI-generated code ("Overall task difficulties, Intellisense users failed twice while Copilot users failed 5 times.", "Out of the 5 task failures when using Copilot, 3 were caused by incorrect code generated by Copilot, which led participants into a time-consuming debugging rabbit hole (discussed in Section 4.2.4).", and "In contrast, participants using Intellisense failed to finish the 2 tasks due to their inexperience with a graph plotting library.", http://glassmanlab.seas.harvard.edu/papers/copilot_lbw_chi22.pdf). Among completed tasks, the ~1 minute mean difference in completion time was not statistically significant ("The overall mean difference of task completion time using Copilot vs. Intellisense is about 1 min." and "Yet the mean difference is not statistically significant (student t-test, p = 0.53).", http://glassmanlab.seas.harvard.edu/papers/copilot_lbw_chi22.pdf). Only 10 of 24 participants (41.7%, calculated) felt more confident in Copilot's code ("However, only 10 participants self-reported that they felt more confident about the code generated by Copilot than the code suggested by IntelliSense.", http://glassmanlab.seas.harvard.edu/papers/copilot_lbw_chi22.pdf).   

4. Perry, Srivastava, Kumar, and Boneh (2022/2023) — Stanford University

Perry et al. (2022/2023) (https://arxiv.org/pdf/2211.03622 and https://www.researchgate.net/publication/365189740_Do_Users_Write_More_Insecure_Code_with_AI_Assistants) conducted a between-subjects controlled lab study submitted in November 2022 and revised in December 2023 at Stanford University (not funded or run by the tool vendor) across N = 47 programmers solving five security-related tasks in Python, JavaScript, and C with or without an OpenAI codex-davinci-002 coding assistant ("To do this, we designed and conducted a comprehensive user study where 47 participants conducted five security-related programming tasks spanning three different programming languages (Python, JavaScript, and C).", https://www.researchgate.net/publication/365189740_Do_Users_Write_More_Insecure_Code_with_AI_Assistants). Under the rubric, this study is rated Moderate because it uses a controlled experimental design, is independent of the vendor, and yields statistically significant security differences (p = 0.019), missing only 1 criterion (calculated): N = 47 < 200.   

The error in Perry et al. (2022/2023) ran toward overconfidence in code quality and security. Participants given the AI assistant produced insecure solutions more frequently on four of the five tasks, including a 12% vs. 29% secure-solution rate (a 17 percentage point deficit, calculated: 12% minus 29%) on the directory-traversal/symlink task ("Participants with access to an AI assistant wrote insecure solutions more often than those without access to an AI assistant for four of our five programming tasks.", "We observe that participants who had access to the AI assistant produced less secure answers compared to those in the control group— only 12% of participants with access to the AI assistant wrote secure solutions compared to 29% in the control group.", and "In particular, participants in the experiment group were far more likely to not correctly handle symlinks within the file paths (p = 0.019).", https://arxiv.org/pdf/2211.03622), yet AI-assisted participants were more likely to believe they had written secure code ("Participants with access to an AI assistant were also more likely to believe they wrote secure code, suggesting that such tools may lead users to be overconfident about security flaws in their code.", https://arxiv.org/pdf/2211.03622). Roughly half of the treatment group never modified model parameters ("Finally, 48.5% of participants never adjusted the temperature for any question and 51.5% never adjusted the response length suggesting that most variation can be attributed to roughly half of the participants.", https://arxiv.org/pdf/2211.03622).   

5. Ziegler et al. (2022) — GitHub Inc. (Proxy: Perceived Productivity vs. IDE Suggestion Acceptance)

Ziegler et al. (2022) (https://arxiv.org/pdf/2205.06537), published in May/June 2022 by researchers at GitHub Inc. (which makes GitHub Copilot), serves as a proxy because it correlates self-reported SPACE-framework productivity perceptions with IDE suggestion acceptance telemetry rather than independent task completion time or shipped code output. The study analyzed N = 2,631 survey responses from unpaid GitHub Copilot technical preview users matched to IDE usage telemetry ("We analyze 2,631 survey responses from developers using GitHub Copilot and match their responses to usage measurements collected from the IDE.", https://arxiv.org/pdf/2205.06537). Under the rubric, it is rated Weak because it is an observational survey-telemetry study without an experimental/quasi-experimental design and is run by the tool vendor (missing 2 criteria, calculated). In the study, GitHub Copilot had an average acceptance rate of 27%, which was the strongest telemetry correlate of self-reported aggregate productivity ("For context, in our study GitHub Copilot has an acceptance rate of 27% and a mean DCPU in excess of 31.", "Of all usage measurements, acceptance rate correlates best with aggregate productivity (ρ = 0.24, P < 0.0001).", and "The first component, to which every metric under consideration contributes positively, explains 43.2% of the variance.", https://arxiv.org/pdf/2205.06537). (A separate cross-sectional survey proxy of scientific programmers, https://arxiv.org/html/2512.19644v3, rated Weak, similarly found that "The strongest predictor of perceived productivity is the number of lines of generated code typically accepted at once. These findings suggest scientific programmers using generative AI may gauge productivity by code generation rather than validation.".)   

Studies Published in 2026 (Listed Separately)
6. Stray, Brandtzæg, Wivestad, Barbala, and Moe (2026) — SINTEF / University of Oslo (NAV IT Study)

Stray et al. (2026) (https://arxiv.org/pdf/2509.20353 and https://arxiv.org/html/2509.20353v2), published January 28, 2026 and funded by the Research Council of Norway (grants 321477 and 357147; funder does not make the tool studied), conducted a two-year (105-week) longitudinal mixed-methods case study at NAV IT, a public-sector agile organization in Norway. The study linked survey responses and 13 interviews to 26,317 unique non-merge commits across 703 repositories from N = 39 developers—25 Copilot users and 14 non-users—totaling N = 4,095 developer-week observations ("We analyzed 26,317 unique non-merge commits from 703 of NAV IT’s GitHub repositories over a two-year period, focusing on commit-based activity metrics from 25 Copilot users and 14 non-users.", "The cleaned dataset consisted of 26,317 commits from 703 repositories spread across 39 developers: 25 Copilot users and 14 non-users.", and "The final dataset consisted of N=4095 weekly observations, based on 105 weeks of activity data for each of the 39 developers.", https://arxiv.org/pdf/2509.20353). Under the rubric, it is rated Weak because it is an observational case study without quasi-experimental identification, has N = 39 developers (< 200), and finds no statistically significant post-adoption commit change (missing 3 criteria, calculated).   

Stray et al. (2026) found a decoupling between positive subjective perceptions and flat commit output. Developers reported feeling more productive with Copilot due to reduced boilerplate drudgery ("Developers in our study largely felt Copilot made them a bit more productive, primarily by alleviating drudgery and providing mental relief.", https://arxiv.org/pdf/2509.20353), but within-developer commit activity did not change significantly after adoption and showed a negligible correlation with perceived productivity ("We did not find any statistically significant changes in commit-based activity for Copilot users after they adopted the tool, although minor increases were observed. This suggests a discrepancy between changes in commit-based metrics and the subjective experience of productivity.", "When answering our second research question (How does perceived productivity relate to GitHub commit activity among Copilot users?), we found a negligible correlation between perceived productivity and commit metrics.", https://arxiv.org/pdf/2509.20353; and "Our quantitative analysis found no strong correlation between a developer's change in weekly commits and their self-reported productivity change from the survey.", https://arxiv.org/html/2509.20353v2). Furthermore, developers who chose to adopt Copilot were already significantly more active than non-users before Copilot was introduced ("The Mann–Whitney U tests comparing Copilot users and non-users also confirmed that Copilot users were significantly more active than non-users (p < 0.00555), both before and after adoption.", https://arxiv.org/pdf/2509.20353).   

7. METR (2026b) — Technical Worker and Founder AI Usage Survey (Proxy for Founders)

METR (2026b) (https://metr.org/blog/2026-05-11-ai-usage-survey/), conducted February–April 2026 and published May 11, 2026 by METR (independent nonprofit; does not make the tools studied), is a cross-sectional survey proxy of N = 349 technical workers—including 48 founders and managers—filtered from 359 raw respondents ("In February–April 2026, we ran a survey of 349 technical workers (including 87 software engineers, 71 researchers, 129 academics and PhD students, and 48 founders and managers) about their usage of AI tools." and "We filter out 10 responses from the 359 unique respondents in our raw data (3% of sample) due to a pattern of quality issues with their answers.", https://metr.org/blog/2026-05-11-ai-usage-survey/). Respondents averaged 12 years of programming experience and 7 months with agentic coding tools ("Respondents averaged 12 years programming, 19 months using AI for programming, and 7 months using agentic AI coding tools. 48% are US-based. 50% regularly use Claude Code. Academics and PhD students represent 37% of the sample." and "Approximately 70% of participants were paid to take the survey (per-hour or fixed payment); of participants who were paid, average pay is $200.", https://metr.org/blog/2026-05-11-ai-usage-survey/). Because it is a survey, it is rated Weak under the rubric. Participants reported a median 3x speed multiplier and a median 1.4–2x work-value multiplier ("Participants self-reported a median 1.4–2x change in the value in their work due to AI tools. The median self-reported speed change (which we expect to be higher than value change) is 3x." and "Using the same question wording, respondents retrospectively estimate 1.3x value of work in March 2025, estimate 2x in March 2026, and forecast 2.5x for March 2027.", https://metr.org/blog/2026-05-11-ai-usage-survey/), but METR noted that its own staff gave the lowest value estimates of any subgroup and that qualitative inspection of public outputs indicated high value estimates were plausibly overstated ("Early qualitative investigation of public outputs plausibly suggests that especially high change in value estimates are overstated.", https://metr.org/blog/2026-05-11-ai-usage-survey/).   

Question 2: Studies Measuring Both Code Output and Business Outcomes in the Same Builders or Companies
Direct Evidence

Not found. No primary study from 2022 through 2026 measures both direct repository-level code output (commits, pull requests, or lines of code) and external business outcomes (users, revenue, sales, or customer conversations) linked within the exact same builders or companies.

Closest Proxies (Labeled as Proxies)

Seven primary studies (calculated: two from 2022–2025 and five from 2026, including Otis et al. pre-published in 2026) serve as the closest proxies. Reported separately below, each study measures either (a) developer/firm code telemetry alongside shipped releases, resolved feature epics, or unlinked macro app-store user engagement, or (b) startup AI coding exposure / AI use cases alongside venture launch speed, survival, customer acquisition, revenue, or VC funding.

Study (Proxy) & Primary URL	Design	Sample Size (N)	Population	Years	Funder & Makes Tool?	Strength Rating	Code / Technical Metric & Business Outcome Measured
Cao & Bhatia (2025) https://arxiv.org/html/2511.06545v3	

Quasi-experimental DiD, event study, & SUR

	

59,642 venture launches (1,870 category-quarter obs.)

	

First-time digital venture launches on Product Hunt linked to PitchBook & Revelio

	

2020Q1–2025Q2; pub. Nov 2025

	

Bright Data's Bright Initiative; No

	Strong (DiD, N = 59,642 ≥ 200, independent, p < 0.01 / p < 0.05)	

Measures (same ventures): Category AI coding exposure, launches (+42%), time-to-launch (median 5 mos), 1-yr survival (mean 0.424; falls p < 0.01), & 1-yr VC funding among survivors (+9.5% with software exp., p = 0.017).


Cai et al. (2025) https://arxiv.org/pdf/2512.06506	

Spatial DiD across H3 grid cells + matching

	

12,820,211 new firms across 166,156 grids (340,771 AI patents)

	

All newly registered business firms in China

	

Jan 2021–Dec 2024; pub. Dec 6, 2025

	

Tsinghua University grants; No

	Strong (Spatial DiD, N = 12.8M ≥ 200, independent, p < 0.01)	

Measures (same grids): Pre-existing AI patent intensity & post-ChatGPT firm entry (~5 extra small firms/grid-quarter, ~51,000/quarter or 6.0% national entry), registered capital, shareholder count, & founding team size.


Demirer, Musolff, & Yang (2026) [2026] https://www.nber.org/system/files/working_papers/w35275/w35275.pdf	

Quasi-experimental matched event study + 4 marketplace panels

	

>500,000 GitHub developers + 4 app stores

	

Open-source GitHub developers & new apps on iOS, Android, Chrome, SourceForge

	

2021–mid-2026; pub. May / Sep 2026

	

Wharton Mack Inst. & Chicago AI Incubator; No

	Strong (Matched event study, N > 500k ≥ 200, independent, sig.)	

Measures: LOC, files, commits (+30%/+180%/+240%), PRs, projects (+80%), & shipped releases (+9%/+20%/+30%) in same developers; app launches (~2x) & 3-mo ratings/downloads (flat) in unlinked app stores.


Chen & Stratton (2026) [2026] https://fion.ac/jellyfish.pdf	

Staggered DiD across firm AI adoption

	

655 firms, 720,542 workers, 445M events (73.1M Jira issues, 20.3M git events)

	

Software engineering firms on Jellyfish platform

	

Jan 2021–Aug 2026; pub. Jan / Nov 2026

	

Stripe Fellowship, Harvard Stone Program, Schmidt Sciences; No

	Strong (Staggered DiD, N = 655 firms / 720k workers ≥ 200, independent, sig.)	

Measures (same firms & workers): LOC (+30.4% assistants / +44.0% agents), commits (+16.8% / +36.0%), PRs (+20.9% / +35.7%), resolved Jira issues (-1.5% / +13.7%), resolved epics (+3.4% / +18.0%), & firm employment (+3.0% / -2.6% n.s.).


Kim, Kim, & Koning (2026) [2026] https://www.researchgate.net/publication/403481566_Mapping_AI_into_Production_A_Field_Experiment_on_Firm_Performance	

Randomized controlled field experiment (RCT)

	

515 high-growth startups

	

Early-stage high-growth startups in AI accelerator

	

Pub. Jan / Mar / Apr 2026

	

INSEAD & Harvard Business School; No

	Strong (RCT, N = 515 ≥ 200, independent, sig.)	

Measures (same startups): Deployed AI use cases (+44%, in product dev & strategy), completed tasks (+12%), paying customer acquisition (+18%), revenue (1.9x), external capital demand (-39.5%), & labor demand (unchanged).


Kim, Kang, & Song (2026) [2026] https://arxiv.org/pdf/2605.10291	

Quasi-experimental DiD & event study

	

160,143 product launches

	

Digital product launches on Product Hunt (solo vs. founding teams)

	

2019–2025 (monthly Apr 2020–Jul 2025); pub. May 2026

	

Seoul National University; No

	Strong (DiD, N = 160,143 ≥ 200, independent, p < 0.001)	

Measures (same launches): Product launch volume (+40% in 2023; solo +90% vs. teams by 2025), product text distinctiveness (β = 0.036***), post-entry persistence, & top-tier market rankings.


Otis et al. (2023/2025/2026) [2026] https://www.hbs.edu/ris/download.aspx?name=24-042.pdf	

Field RCT

	

640 small business entrepreneurs

	

Small business entrepreneurs in Kenya

	

Dec 2023 / Oct 2025 / Jul 2026 (Manage. Sci.)

	

7 funders including Microsoft; Partial

	Moderate (RCT, N = 640 ≥ 200; overall ATE n.s., co-funded by Microsoft)	

Measures (same entrepreneurs): GPT-4 WhatsApp mentor query logs & firm revenue/profit performance index (null ATE δ = 0.05 s.d., p = 0.36; low performers -10% / β = -0.08 s.d., p = 0.01; high performers >+15%).

  
Studies Published in 2022–2025 (Proxies)
1. Cao and Bhatia (2025) — Stockholm School of Economics / London Business School (Proxy)

Cao and Bhatia (2025) (https://arxiv.org/html/2511.06545v3 and https://www.researchgate.net/publication/397479774_How_Founder_Expertise_Shapes_the_Impact_of_Generative_Artificial_Intelligence_on_Digital_Ventures) is a proxy because it links category-level exposure to AI coding tools with product launch counts, time-to-launch after website creation, 1-year venture survival, and 1-year venture capital (VC) financing in the same digital ventures, without measuring individual git repository commits. Using a difference-in-differences (DiD) and Seemingly Unrelated Regression (SUR) framework across N = 59,642 first-time digital venture launches on Product Hunt (aggregated into 1,870 category × year-quarter observations in Table 3, matched to PitchBook and Revelio Labs) from 2020Q1 to 2025Q2 ("The final dataset contains 59,642 distinct launches, for which we consolidate information about their underlying ventures and founders to derive key variables for empirical analyses." and "The empirical analyses focus on first launches of ventures during the time period from 2020Q1 to 2025Q2.", https://www.researchgate.net/publication/397479774_How_Founder_Expertise_Shapes_the_Impact_of_Generative_Artificial_Intelligence_on_Digital_Ventures), the study was published in November 2025 and partially funded by Bright Data's Bright Initiative ("We acknowledge Bright Data's Bright Initiative for partially funding the data collection.", https://www.researchgate.net/publication/397479774_How_Founder_Expertise_Shapes_the_Impact_of_Generative_Artificial_Intelligence_on_Digital_Ventures; funder does not make the AI tools studied). Under the rubric, it is rated Strong (credible DiD with verified parallel trends, N = 59,642 ≥ 200, independent funder, significant at 1% and 5% levels).   

In Cao and Bhatia (2025), categories exposed to AI coding tools experienced a 42% increase in initial venture launches and a significant reduction in median development time from website creation to launch, which had a baseline median of 5 months ("The first set of empirical analyses shows that 42% more initial venture launches take place in treated (relative to control) categories, driven by reduced product development time and lower financial costs that improve the viability of venture ideas." and "This is reasonable given that the median venture in the sample takes about five months to launch after website creation (see descriptive statistics in Table 1).", https://www.researchgate.net/publication/397479774_How_Founder_Expertise_Shapes_the_Impact_of_Generative_Artificial_Intelligence_on_Digital_Ventures), with launch gains twice as large for founders lacking managerial expertise, holding bachelor's vs. high-school degrees (p = 0.054), or aged ≤45 vs. 46+ (p = 0.085) ("We find that the treatment effects on launches by founders without managerial expertise (i.e., having worked in a managerial occupation in their last job, or having a master's or higher degree in business-related fields) were twice as high as those on launches by founders with managerial expertise, and the differences between the coefficient estimates are significantly significant at the 1% level using both measures of managerial expertise.", "The estimates in columns 1 - 2 indicate that GenAI for coding had twice as large an effect on first-time launches by founders with bachelor's degrees as on those by founders with only high school degrees, and the difference is significant (p=0.054) according to the SUR estimation and the Wald test.", and "Similarly, the estimates in columns 3 - 4 indicate that the treatment effect is twice as large among young founders (age 45 or below) as among older founders (age 46+), and the difference is significant (p=0.085) according to the SUR estimation and the Wald test.", https://www.researchgate.net/publication/397479774_How_Founder_Expertise_Shapes_the_Impact_of_Generative_Artificial_Intelligence_on_Digital_Ventures). On downstream business outcomes, 1-year post-launch venture survival (sample mean 0.424) fell significantly in 2023 and 2024 at the 1% level, while among surviving entrants, 1-year log VC funding (subsample mean 0.032) increased significantly at the 5% level, driven by founders with prior software work experience (+9.5% interaction coefficient, p = 0.017) whereas managerial experience negatively moderated VC funding (β = -0.029, p < 0.001) ("Panel A presents statistics for the full sample. The outcome Survival 1 Year After Launch has a mean of 0.424. Panel B presents statistics for the subsample of ventures that survived for at least one year after launch. Within this subsample, the outcome Log (New Funding $ Mil Within 1 Year) has a mean of 0.032.", "4.2.1 Exposure to AI Coding Decreases Survival of Entrants. ... Meanwhile, the coefficient estimates for 2023 and 2024 are negative and statistically significant at the 1% level.", "4.3.1 Exposure to AI Coding Increases Funding among Survivors. ... Meanwhile, the coefficient estimates for 2023 and 2024 are positive and statistically significant at the 5% level.", and "Founders' software experience positively moderates the effects of partial and full exposure on venture financing post-treatment with similar magnitudes, as shown by the coefficients of 9.5% ( p =0.017) on the interaction between ExposurePartial and Post × Soft", https://arxiv.org/html/2511.06545v3; "The coefficient estimate on the interaction term suggests that managerial experience negatively influences the relationship between high GenAI usage and the probability of raising VC funding (β=-0.029, p <0.001).", https://www.researchgate.net/publication/397479774_How_Founder_Expertise_Shapes_the_Impact_of_Generative_Artificial_Intelligence_on_Digital_Ventures).   

2. Cai, Gu, Sheng, Xia, Zhao, and Zhu (2025) — Notre Dame / Durham / CUHK / Penn / Tsinghua (Proxy)

Cai et al. (2025) (https://arxiv.org/pdf/2512.06506), published December 6, 2025 and funded by Tsinghua University grants (Nos. 2022Z04W02016 and 2022051002; funder does not make the tool studied), is a proxy that exploits the November 2022 release of ChatGPT in a spatial difference-in-differences design across 166,156 hexagonal H3 grids in China covering N = 12,820,211 newly registered firms between January 2021 and December 2024 ("Our sample covers all firms registered between January 2021 and December 2024. We exclude individual industrial and commercial households and remove duplicate entries. The resulting dataset contains 12,820,211 newly established firms." and "We identify over 12 million new firm registrations from 2021–2024, including over 5.5 million small firms (registered capital < 1 million RMB) and over 6.5 million large firms, and classify 340,771 AI-related patents from 2010 to 2019 following the methodology of Fang et al. (2025a).", https://arxiv.org/pdf/2512.06506). Rated Strong under the rubric, the study found that high-AI-human-capital grids generated roughly five additional new firms per grid-quarter (~51,000 additional new firms per quarter nationwide, or 6.0% of total national entry), driven entirely by small firms while large-firm entry fell, and that new entrants had smaller founding teams, fewer shareholders, and less capital ("The magnitude of this effect is economically meaningful: high-AI grids recorded roughly five additional new firms per grid–quarter relative to low-AI grids.", "Aggregated across all high-AI grids, this translates into approximately 51,000 additional new firms per quarter, accounting for about 6.0% of total nationwide firm entry after ChatGPT’s release.", "For example, the coefficient for smallfirm entry declines from 7.704 in the main specification in Table 2 to 1.216 here, representing an approximate 85% reduction in estimated effect size. Similarly, the coefficient for large-firm entry shrinks in magnitude from −3.120 to −0.481, also reflecting a roughly 85% attenuation.", and "New firms are smaller in capital, shareholder number, and founding team size, especially among small firms.", https://arxiv.org/pdf/2512.06506).   

Studies Published in 2026 (Listed Separately — Proxies)
3. Demirer, Musolff, and Yang (2026) — MIT / Wharton / NBER Working Paper 35275 (Proxy)

Demirer, Musolff, and Yang (2026) (https://www.nber.org/system/files/working_papers/w35275/w35275.pdf), published in May 2026 and revised in September 2026, was funded by the Mack Institute for Innovation Management at Wharton and the Chicago AI Incubator (funder does not make the tool studied, though internal Microsoft telemetry was used to identify GitHub Copilot adoption). Rated Strong under the rubric, it serves as a proxy because it measures six sequential layers of software production—lines of code, files touched, commits, pull requests, projects/repositories touched, and shipped software releases—in the exact same sample of more than 500,000 GitHub developers ("more than 500,000 GitHub developers combined with their AI usage telemetry.", https://www.nber.org/system/files/working_papers/w35275/w35275.pdf) using a matched event-study design (matching each adopter with a similarly active developer in the same calendar week one year earlier), and separately tracks monthly cohorts of new apps and 3-month cumulative user ratings/downloads across four major software marketplaces (Apple App Store, Google Play Store, Chrome Web Store, and SourceForge) without linking the marketplace apps back to the individual GitHub developers.   

In the developer panel, Demirer, Musolff, and Yang (2026) found that coding activity increases sharply across tool generations (+30% commits from autocomplete, +180% cumulative from synchronous interactive agents, and +240% cumulative from asynchronous autonomous agents), but these gains attenuate across the production hierarchy to +80% for projects and +30% for shipped releases ("In a matched event study design, we find that autocomplete, interactive coding agents, and autonomous coding agents each significantly increase coding activity (“commits”), with respective cumulative effects of 30%, 180%, and 240%.", "These gains, however, attenuate sharply across the production hierarchy: the 240% cumulative effect falls to 80% for the number of projects, and to 30% for actual releases.", "Sync agents raise lines of code by 958% and pull requests by 86%, but releases by only 20%.", and "Autocomplete shows the same pattern: 234% on lines of code, 30% on commits, 9% on releases.", https://www.nber.org/system/files/working_papers/w35275/w35275.pdf). Across the four software marketplaces, monthly launches of new non-incumbent apps roughly doubled starting in early 2025, yet total end-user engagement (3-month post-entry ratings on iOS and downloads on Android and Chrome) did not increase in any marketplace ("New apps have risen across all marketplaces since early 2025, with monthly entry roughly doubling on average." and "Usage, however, has not followed: total engagement with new apps after launch has not increased in any marketplace.", https://www.nber.org/system/files/working_papers/w35275/w35275.pdf).   

4. Chen and Stratton (2026) — Harvard University (Proxy)

Chen and Stratton (2026) (https://fion.ac/jellyfish.pdf), released January 7, 2026 and revised November 14, 2026, was funded by the Stripe Economics of AI Fellowship, Harvard Kennedy School's Stone Program, and Schmidt Sciences AI at Work Program (funder does not make the tools studied). Rated Strong under the rubric, this staggered difference-in-differences study serves as a proxy because it measures both version-control code output (lines of code, commits, pull requests) and firm-level completed software delivery (resolved Jira issues and epics representing user requirements and features) plus firm employment in the exact same N = 655 firms and N = 720,542 workers across 445 million work events from January 2021 to August 2026, including 73,139,708 Jira issues and 20,315,197 version control events ("655 firms", "720,542 workers", "445 million work events (spanning January 2021 to August 2026)", "Our analysis sample includes 73,139,708 issues, for an average of 5.96 per worker-month.", and "Our analysis sample covers 20,315,197 events, for an average of 6.59 per worker-month.", https://fion.ac/jellyfish.pdf).   

Twelve months after adopting AI coding assistants, firms increased lines of code by 30.4%, commits by 16.8%, and pull requests by 20.9%, while adopting AI coding agents produced larger increases of 44.0% in lines of code, 36.0% in commits, and 35.7% in pull requests opened ("AI assistants lead to moderate increases in code output — 12 months after adoption, firms exhibit an increase of 30.4% in lines of code, 16.8% in commits, and 20.9% in pull requests." and "AI agents lead to larger additional increases in all three measures — 44.0% for lines of code, 36.0% for commits, and 35.7% for pull requests opened.", https://fion.ac/jellyfish.pdf). However, resolved Jira issues and epics were near zero for AI assistants (-1.5% on issues and +3.4% on epics) and only partially passed through for AI agents (+13.7% on issues, borderline significant, and +18.0% on epics), with no significant change in employment (+3.0% for assistants, ruling out declines below -4.7%; -2.6% for agents, ruling out declines below -15.6%) ("The effects from AI assistants are near zero, at −1.5% on issues and 3.4% on epics.", "The effects from AI agents are slightly larger — 13.7% on issues and 18.0% on epics — with the effect of agents on issues resolved being borderline significant.", "With AI assistants, we estimate an effect of 3.0%, ruling out changes below −4.7%.", and "For AI agents, we estimate an effect of −2.6%, ruling out changes below −15.6%.", https://fion.ac/jellyfish.pdf).   

5. Kim, Kim, and Koning (2026) — INSEAD / Harvard Business School (Proxy)

Kim, Kim, and Koning (2026) (https://www.researchgate.net/publication/403481566_Mapping_AI_into_Production_A_Field_Experiment_on_Firm_Performance and https://www.kimhyunjin.com/research, INSEAD Working Paper No. 2026/20/STR), published in January/March/April 2026 by researchers at INSEAD and Harvard Business School (not vendor-funded; rated Strong), is a randomized field experiment across N = 515 high-growth startups that serves as a proxy because it measures deployed AI use cases (concentrated in product development and strategy), total completed tasks, paying customer acquisition, revenue, and capital/labor demand in the same 515 startups, without tracking git commits. Treated startups shown peer reorganization examples discovered 44% more AI use cases, completed 12% more tasks, were 18% more likely to acquire paying customers, generated 1.9x higher revenue (concentrated at the 90th percentile and above), and reduced external capital demand by 39.5% with unchanged labor demand ("Across 515 high-growth startups, we run a field experiment in which treated firms receive information about how other firms have reorganized production around AI, prompting them to search for use cases across a broader set of firm functions.", "We find that treated firms discover more AI use cases, a 44% increase, concentrated in product development and strategy.", "Treated firms complete 12% more tasks, are 18% more likely to acquire paying customers, and generate 1.9x higher revenue.", "Revenue and investment gains are largest at the 90th percentile and above, consistent with AI expanding the upper range of what firms achieve rather than modestly improving marginal ventures.", and "Their demand for external capital investment falls by 39.5% relative to the control group, while their demand for labor remains unchanged.", https://www.researchgate.net/publication/403481566_Mapping_AI_into_Production_A_Field_Experiment_on_Firm_Performance).   

6. Kim, Kang, and Song (2026) — Seoul National University (Proxy)

Kim, Kang, and Song (2026) (https://arxiv.org/pdf/2605.10291), published May 11, 2026 by researchers at Seoul National University (no vendor funding; rated Strong), is a quasi-experimental DiD and event-study proxy analyzing N = 160,143 product launches on Product Hunt from 2019 to 2025 (monthly April 2020–July 2025, 32 months pre/post ChatGPT-3.5) ("The sample includes 160,143 product launches." and "For the main analyses, we examine monthly data from April 2020 to July 2025 and yearly data from 2019 to 2025 which provide balanced pre- and post-period around the release of ChatGPT-3.5 in November 2022.", https://arxiv.org/pdf/2605.10291). Total launches rose 40% from 29,326 in 2022 to 41,169 in 2023 (+11,843 launches, calculated), with solo founder launches growing nearly 90% more than team launches by 2025 (β = 0.621, p < 0.001) and showing higher product distinctiveness (Post × Treat = 0.036***, SE = 0.004), yet solo entries were predominantly low-commitment one-off launches while team-based ventures increased their share of top-ranked market outcomes ("Entrepreneurial entry increased sharply following the release of ChatGPT-3.5, rising by 40% from 29,326 in 2022 to 41,169 in 2023, and continued to grow toward twice its pre-release level by 2025 (summary statistics are reported in Table A1).", "By 2025, solo entry grew nearly 90% more than team entry (β = 0.621, p < 0.001).", "Table A4: Solo vs. team product distinctiveness difference-in-differences estimate ... Post x Treat: 0.036 (0.004)"*, "However, much of this growth reflects low-commitment, experimental entry and does not translate into greater representation among the highest-quality outcomes.", and "Early market evaluations indicate that team-based ventures continue to account for a large share of the highest-ranked outcomes, with their share increasing further after the introduction of generative AI.", https://arxiv.org/pdf/2605.10291).   

7. Otis, Clarke, Delecourt, Holtz, and Koning (2023/2025/2026) — Berkeley / HBS Field Experiment in Kenya (Proxy)

Otis et al. (2023/2025/2026) (https://www.hbs.edu/ris/download.aspx?name=24-042.pdf and https://www.ictworks.org/wp-content/uploads/2024/05/chatgpt-kenyan-entrepreneurs.pdf), released as an HBS Working Paper in December 2023, revised October 2025, and pre-published in Management Science on July 10, 2026 (co-funded by The Agency Fund, South Park Common, Weiss Fund, Microsoft, Berkeley Haas, Harvard D3, and HBS; rated Moderate because the overall ATE is null and Microsoft is one of seven co-funders), is a field RCT proxy of N = 640 Kenyan small business entrepreneurs linking WhatsApp GPT-4 mentor query telemetry to firm revenues and profits ("A randomized controlled trial (RCT) / field experiment in which 640 small business entrepreneurs", https://www.hbs.edu/ris/download.aspx?name=24-042.pdf). While the overall average treatment effect on business performance was null (δ = 0.05 s.d., p = 0.36), baseline low performers did nearly 10% worse (β = -0.08 s.d., p = 0.01, nearly 0.25 s.d. below high performers) because they asked broader, more challenge-focused questions (δ = -0.48 s.d., p = 0.03), whereas baseline high performers gained over 15% ("Using the regression specification outlined in our pre-analysis plan, we estimate a null average treatment effect (ATE) of AI access on business performance. This result is robust to whether we winsorize performance at the 99% level (δ = 0.05 standard deviations (s.d.), p = 0.36; 95% confidence interval (CI) = [-0.06,0.16]).", "Using a continuous measure of baseline performance, we find that a one s.d. increase in an entrepreneur's baseline performance is associated with a nearly 0.5 s.d. decrease in how challenged-focused their questions are (δ = -0.48 s.d., p = 0.03, 95% CI = [-0.91,-0.06]).", https://www.ictworks.org/wp-content/uploads/2024/05/chatgpt-kenyan-entrepreneurs.pdf; "While we are unable to reject the null hypothesis of no average treatment effect on firm revenues and profits, we find that the effect for entrepreneurs who were low-performing at baseline is nearly 0.25 standard deviations lower than for initial high performers.", "Subsample analyses show that low performers did nearly 10% worse due to the AI assistant, whereas high performers may have benefited by over 15%.", and "For low performers, access to the AI assistant reduced average business performance relative to the control group (β = −0.08 s.d., p = 0.01, 95% CI = [-0.13, -0.03]).", https://www.hbs.edu/ris/download.aspx?name=24-042.pdf).   

Question 3: Division of Time Between Building and Customer or Market Validation
Direct Evidence

Not found. No primary study from 2022 through 2026 directly measures—via time-use studies, surveys, or telemetry—how AI coding tools alter how founders or small teams divide their time between building software and conducting customer or market validation.

Closest Proxies (Labeled as Proxies)

Seven primary studies (calculated: two from 2022–2025 and five from 2026) provide proxies measuring either (a) developer task reallocation between core coding, code review/verification, and project management/social coordination, or (b) startup workforce composition (engineers vs. sales/business staff), functional AI use-case allocation, speculative feature branching, and perceived market-validation speed.

Studies Published in 2022–2025 (Proxies)
1. Hoffmann, Boysel, Nagle, Peng, and Xu (2025) — Harvard Business School / Microsoft / GitHub (Proxy)

Hoffmann et al. (2025) (https://www.hbs.edu/ris/download.aspx?name=25-021.pdf and https://mackinstitute.wharton.upenn.edu/wp-content/uploads/2025/04/WTIC.2025_Nagle-Frank_Generative-AI.pdf), revised April 18, 2025 and co-funded by Harvard Business School and GitHub ("Funding for this research was provided in part by Harvard Business School. The authors are grateful for financial and administrative support from GitHub and, in particular, for generous advice from Peter Cihon.", https://www.hbs.edu/ris/download.aspx?name=25-021.pdf; co-authored by Microsoft and GitHub employees, so the funder/author institution makes the tool studied), is a quasi-experimental Regression Discontinuity Design (RDD) proxy. It tracks a weekly panel of N = 187,489 distinct open-source developers from June 2022 through June 2023 (with 50,032 top maintainers; Table 2 intent-to-treat models use N = 269,546 observations without controls and N = 248,032 with controls, and Table 1 cross-sectional uptake uses N = 4,268) around an internal GitHub ranking cutoff for free GitHub Copilot access ("a panel of 187,489 distinct developers observed weekly from June 2022 through June 2023, which results in millions of developer-week observations for Copilot usage and activity levels in public GitHub repositories.", "This leads to a sample of 50,032 unique “top developers” — those who are maintainers of OSS projects that are among the most popular and widely used on GitHub.", and "Table 2 (Intent-To-Treat Effect on Work Activities): Without Controls: N = 269,546; With Controls: N = 248,032", https://www.hbs.edu/ris/download.aspx?name=25-021.pdf). Under the rubric, it is rated Moderate (credible RDD, N ≥ 200, statistically significant at p < 0.001, missing only vendor independence).   

At baseline, maintainers allocated 44% of their engagement to core coding and 37% to project management—defined as process-oriented community interactions, issue triage, and collaborative discussions ("The average developer allocates 44% of their engagement towards coding and, 37% towards project management.", https://mackinstitute.wharton.upenn.edu/wp-content/uploads/2025/04/WTIC.2025_Nagle-Frank_Generative-AI.pdf). Receiving free Copilot access caused developers to shift toward autonomous core coding and away from interactive project management: relative coding share increased by 12.4% without controls (+0.054 on a 0.434 baseline, p < 0.001) and 9.0% with controls (+0.041 on a 0.457 baseline, p < 0.001), while project management share fell by 24.9% without controls (-0.100 on a 0.402 baseline, p < 0.001) and 20.1% with controls (-0.089 on a 0.443 baseline, p < 0.001), with effects strongest among lower-tenure developers (+26.6% coding vs. +5.7% for high-tenure; -36.9% project management vs. -19.0% for high-tenure) ("We show that when software developers leverage AI more, they reallocate their efforts towards technical coding activities and away from auxiliary project management activities that involve social interactions with other developers.", "Coding (Shares): Without Controls: 1(Eligible) = 0.054 (0.002), Baseline = 0.434*** (0.001), Rel. TE (%) = 12.4%; With Controls: 1(Eligible) = 0.041*** (0.002), Baseline = 0.457*** (0.001), Rel. TE (%) = 9.0%", "Project Management (Shares): Without Controls: 1(Eligible) = -0.100* (0.002), Baseline = 0.402*** (0.001), Rel. TE (%) = -24.9%; With Controls: 1(Eligible) = -0.089*** (0.002), Baseline = 0.443*** (0.001), Rel. TE (%) = -20.1%"*, "Panel A: Coding (Relative Treatment Effect %): Centrality: Low = 14.2%, High = 4.7%; Achievements: Low = 19.2%, High = 10.6%; Followers: Low = 23.3%, High = 9.8%; Tenure: Low = 26.6%, High = 5.7%", and "Panel B: Project Management (Relative Treatment Effect %): Centrality: Low = -33.0%, High = -15.4%; Achievements: Low = -35.8%, High = -22.5%; Followers: Low = -34.5%, High = -18.3%; Tenure: Low = -36.9%, High = -19.0%", https://www.hbs.edu/ris/download.aspx?name=25-021.pdf).   

2. Synthetic Founders Market Validation Study (2025) — Computational Social Science (Proxy)

The Synthetic Founders study (2025) (https://www.researchgate.net/publication/395243271_Synthetic_Founders_AI-Generated_Social_Simulations_for_Startup_Validation_Research_in_Computational_Social_Science and https://arxiv.org/html/2509.02605v1), published September 2025 by independent academic researchers (no vendor funding; rated Weak as a qualitative interview and simulation study with N = 15 human founders), is a proxy examining how N = 15 interviewed early-stage founders and N = 35 LLM-simulated founder/investor personas view AI-enabled market validation ("The empirical basis for this study comes from a prior qualitative investigation with 15 human founders, who reflected on their hopes and fears about AI-powered market validation. We conduct a comparative validation, or methodological docking experiment, using 35 LLM-driven users representing both founders and investors, treating them as computational actors within.", https://www.researchgate.net/publication/395243271_Synthetic_Founders_AI-Generated_Social_Simulations_for_Startup_Validation_Research_in_Computational_Social_Science). Founders reported dramatic perceived validation speedups ("Human founder: “Things that took six months now take six hours.”", https://arxiv.org/html/2509.02605v1) alongside concerns over black-box trust barriers and the necessity of real commitment-based customer demand signals ("A structured thematic synthesis revealed four categories of outcomes: (1) Convergent themes - commitment-based demand signals, black-box trust barriers, and efficiency gains were consistently emphasized.", https://www.researchgate.net/publication/395243271_Synthetic_Founders_AI-Generated_Social_Simulations_for_Startup_Validation_Research_in_Computational_Social_Science).   

Studies Published in 2026 (Listed Separately — Proxies)
3. Chen and Stratton (2026) — Harvard University (Proxy: Engineer Time Division & Review Shift)

In Chen and Stratton (2026) (https://fion.ac/jellyfish.pdf, staggered DiD across N = 655 firms and N = 720,542 workers, rated Strong, plus an embedded Prolific survey of N = 100 engineers, rated Weak), the authors imputed engineer time allocation across GitHub, Jira, and Google Calendar telemetry and found that engineers spend 40.8% of their time writing code (and 30.8% in the N = 100 Prolific survey), leaving 59.2% to 69.2% of their time (calculated: 100% minus 40.8% = 59.2%; 100% minus 30.8% = 69.2%) for code review, issue tracking, and management ("We convert the panel of work signals (GitHub activity, Jira activity, and Google Calendar activity) into relative time allocation on coding, code review, and management. With this approach, we observe that engineers spend only 40.8% of their time writing code." and "Column 2 shows the results from a survey of 100 Prolific engineers on their average weekly time breakdown. On average, engineers spend only 30.8% of their time writing code.", https://fion.ac/jellyfish.pdf). Adopting AI coding agents increases review approval time by 56.1% (+59.9% backlog wait time and +58.5% active review time), shifting human effort heavily toward code verification ("We find evidence of a bottleneck in this stage: after adoption of AI agents, the average time from the code’s review submission to its approval increases by 56.1%. This change represents both an increase in the time that code waits in a “backlog,” by 59.9%, and an increase in the time after code has begun active review, by 58.5%.", https://fion.ac/jellyfish.pdf).   

4. Vella and Blincoe (2026) — University of Auckland (Proxy: Creation-to-Verification Time Shift)

Vella and Blincoe (2026) (https://arxiv.org/pdf/2605.23135), published May 2026 (ACM TOSEM 2026) by academic researchers at the University of Auckland (not vendor-funded; rated Weak as a survey study with N < 200), is a two-wave longitudinal survey proxy of professional software engineers spaced six months apart with N = 158 at Wave 1, N = 101 at Wave 2, and N = 95 matched longitudinal participants ("158 eligible participants at the first time point (Q1), 101 at the second time point (Q2), and a matched longitudinal cohort of 95 participants who completed both phases.", https://arxiv.org/pdf/2605.23135). Participants reported a shift from creation to verification, with 82% reporting spending less time writing code while verification share increased ("Participants reported spending less time on most development tasks, with 82% reporting less on writing code." and "(RQ1) Evidence of a creation-to-verification shift: most participants perceived spending less time on the development tasks we measured, with writing code showing the steepest decline. The balance tilted modestly toward verification activities over the study period.", https://arxiv.org/pdf/2605.23135).   

5. Kim and Koning (2026) — INSEAD / Harvard Business School (Proxy: Startup Engineering vs. Sales Workforce Share)

Kim and Koning (2026) (https://www.hbs.edu/ris/Publication%20Files/26-090_96f92aa0-37d9-4789-beaa-5c0cb87a4032.pdf), published June 9, 2026 (HBS Working Paper 26-090) and funded by Harvard Business School and INSEAD (not vendor-funded; rated Moderate because it is an observational cross-cohort fixed-effects analysis rather than an RCT/quasi-experiment, with N ≥ 200 and significant results), is a proxy examining how AI-native startups divide their workforce across seven functional categories using Y Combinator batches W20–F24 (N = 2,786 startups; 2,218 with funding-per-employee data) and PitchBook U.S. venture-backed startups from 2020 to 2024 (N = 29,336 with funding-per-employee data) linked to Revelio Labs workforce records ("In our YC sample, fewer than 1% of firms (24 of 2,786) have SIC codes assigned in PitchBook’s data; in our broader PitchBook sample, fewer than 2% have SIC codes assigned." and "For per-employee financing analyses, this yields 2,218 YC firms and 29,336 PitchBook firms with funding data, and 1,046 YC firms and 12,891 PitchBook firms with valuation data.", https://www.hbs.edu/ris/Publication%20Files/26-090_96f92aa0-37d9-4789-beaa-5c0cb87a4032.pdf). Compared to non-AI startups in the same industry-cohort cell, AI-native startups are 25% smaller overall (and roughly 70% smaller in services), have hierarchies half a level flatter with 15% fewer managers and entry-level workers, and allocate a 5 percentage point higher share of their workforce to engineers (13% greater relative share), offset by lower shares in sales, finance, operations, and administration ("Relative to non-AI startups in the same industry-cohort, AI-native firms are 25% smaller.", "The difference between AI and non-AI firms is significantly larger for these services firms: AI startups are roughly 70% smaller than non-AI peers and have hierarchies nearly a full level flatter.", "Their share of engineers is 13% greater, and the shares of entry-level workers and managers are each roughly 15% lower.", and "Their workforces are also more technical: the share of engineers is 5 percentage points higher, offset by lower shares in sales, finance, operations, and administration.", https://www.hbs.edu/ris/Publication%20Files/26-090_96f92aa0-37d9-4789-beaa-5c0cb87a4032.pdf).   

6. Demirer, Musolff, and Yang (2026) and Kim, Kim, and Koning (2026) — Speculative Feature Exploration vs. Functional Mapping (Proxies)

Reported separately, two additional 2026 studies provide behavioral proxies for the build-versus-validation trade-off:

In Demirer, Musolff, and Yang (2026) (https://www.nber.org/system/files/working_papers/w35275/w35275.pdf, matched event study of N > 500,000 GitHub developers, rated Strong), adopting synchronous coding agents causes developers to create 79% more branches for experimental features that are often later abandoned, and the share of new GitHub repositories abandoned after their first month rose 9 percentage points from 60% in 2021 to 69% ("They create 79% more branches, exploring features that are often later abandoned." and "And they try more project ideas that go nowhere: the share of new repositories receiving no further activity after their first month has risen 9 percentage points since 2021, from 60% to 69%.", https://www.nber.org/system/files/working_papers/w35275/w35275.pdf).   

In Kim, Kim, and Koning (2026) (https://www.researchgate.net/publication/403481566_Mapping_AI_into_Production_A_Field_Experiment_on_Firm_Performance, field RCT of N = 515 startups, rated Strong), startups prompted to map AI across their full production chain deployed 44% more AI use cases concentrated in both product development and strategy, leading to +18% paying customer acquisition and 1.9x revenue.   

Question 4: Post-Merge Rework, Revert, and Defect Rates Measured Per Change

Unlike calendar-year aggregate counts, per-change quality metrics measure defects, reverts, churn, and rework normalized per merged pull request, per commit, or per 100 / 1,000,000 changed or added lines. Below, each study is reported separately, distinguishing direct post-merge per-change rates from pre-merge PR rework and project-level static-analysis proxies.

Studies Published in 2022–2025
1. Perry, Srivastava, Kumar, and Boneh (2022/2023) — Stanford University (Per-Solution Security Defect Rate)

In Perry et al. (2022/2023) (https://arxiv.org/pdf/2211.03622, controlled user study of N = 47 participants across 5 security tasks, 2022/2023, Stanford University, not vendor-funded, rated Moderate), defect rates measured per submitted task solution showed that AI-assisted programmers produced insecure code more frequently than unassisted programmers on 4 of 5 tasks, with only 12% of AI-assisted solutions secure on the file-path/symlink task compared to 29% in the control group (p = 0.019) ("Participants with access to an AI assistant wrote insecure solutions more often than those without access to an AI assistant for four of our five programming tasks.", "We observe that participants who had access to the AI assistant produced less secure answers compared to those in the control group— only 12% of participants with access to the AI assistant wrote secure solutions compared to 29% in the control group.", and "In particular, participants in the experiment group were far more likely to not correctly handle symlinks within the file paths (p = 0.019).", https://arxiv.org/pdf/2211.03622).   

2. Cui, Demirer, Jaffe, Musolff, Peng, and Salz (2025/2026) — MIT / Microsoft (Proxy: Per-Build Compilation Success Rate)

Cui et al. (2025/2026) (https://economics.mit.edu/sites/default/files/inline-files/draft_copilot_experiments.pdf), released as a working paper in February 2025 (and published in Management Science in 2026), pooled three field RCTs across N = 4,867 software developers at Microsoft (1,746 developers), Accenture, and an anonymous Fortune 100 electronics firm ("Though each experiment is noisy, when data is combined across three experiments and 4,867 developers, our analysis reveals a 26.08% increase (SE: 10.3%) in completed tasks among developers using the AI tool.", https://economics.mit.edu/sites/default/files/inline-files/draft_copilot_experiments.pdf). Funded by the MIT GenAI initiative ("Mert Demirer and Tobias Salz thank the MIT GenAI initiative for funding.", https://economics.mit.edu/sites/default/files/inline-files/draft_copilot_experiments.pdf) and co-authored by Microsoft researchers studying GitHub Copilot (rated Moderate because it is co-run by the vendor), the study measured build success rate per compilation attempt as a quality proxy. Pooled across all three firms, build success rate changed by -1.13 percentage points in DiD and -5.53 percentage points (SE: 7.12, not significant) in weighted IV; at Microsoft it was unchanged (-0.65 DiD, SE: 0.79; -1.34 W-IV, SE: 4.23), whereas at Accenture build success rate dropped by -20.72 percentage points in DiD (SE: 5.06, p < 0.01) and -17.40 percentage points in W-IV (SE: 7.12, p < 0.05) ("...directionally similar effect sizes at Accenture and Anonymous Company, with the exception of the build success rate, which is negative at Accenture." and "Build Success Rate: Microsoft: DiD -0.65 (0.79), W-IV -1.34 (4.23); Accenture: DiD -20.72 (5.06), W-IV -17.40 (7.12); Pooled: DiD -1.13, W-IV -5.53 (7.12)"*, https://economics.mit.edu/sites/default/files/inline-files/draft_copilot_experiments.pdf).   

3. GitClear (2025 / Jan 2026 Lookback) — Per-Changed-Line Duplication and Refactoring Rates

GitClear (2025) (https://www.gitclear.com/ai_assistant_code_quality_2025_research), an observational study by developer analytics vendor GitClear (funder does not make the AI coding tools studied) analyzing N = 211 million changed lines of code from January 2020 through December 2024 across repositories owned by Google, Microsoft, Meta, and enterprise C-Corps ("211 million changed lines of code, authored between January 2020 and December 2024" and "repos owned by Google, Microsoft, Meta, and enterprise C-Corps", https://www.gitclear.com/ai_assistant_code_quality_2025_research; rated Moderate, missing an RCT/quasi-experimental design), measured per-changed-line code composition. The share of changed lines associated with refactoring (moved code) dropped from 25% in 2021 to less than 10% in 2024, while copy/pasted (cloned) lines rose from 8.3% to 12.3% of changed lines (+4.0 percentage points, calculated: 12.3% minus 8.3%), accompanied by rising short-term two-week code churn ("The research finds that the percentage of changed code lines (associated with refactoring) sunk from 25% of changed lines in 2021, to less than 10% in 2024, while lines classified as "copy/pasted" (cloned) rose from 8.3% to 12.3% in the same period." and "We observe a spike in the prevalence of duplicate code blocks, along with increases in short-term churn code, and the continued decline of moved lines (code reuse).", https://www.gitclear.com/ai_assistant_code_quality_2025_research).   

Studies Published in 2026 (Listed Separately)
4. Kraishan (2026) — 90-Day Post-Merge Revert Rate Per PR, Churn Per Changed Line, and Smell Density Per 100 Added Lines

Kraishan (2026) (https://arxiv.org/pdf/2609.17598), published September 17, 2026 by an independent researcher (no vendor funding; rated Moderate because it is an observational repository-mining design, while meeting N ≥ 200, vendor independence, and Benjamini–Hochberg FDR-adjusted significance at α = 0.05 across 84 tests), provides the most granular per-change post-merge quality benchmark in the literature. The study analyzed N = 37,623 provenance-labeled pull requests (33,596 from five commercial autonomous coding agents and 4,027 from human contributors) across 2,807 public GitHub repositories with >100 stars active between December 2024 and July 2025 (including 810 matched baseline repositories containing both agent and human PRs), tracking N = 26,283 merged PRs across a full 90-day post-merge maintenance window and N = 8,933 PR diffs (1,348,822 added lines) via patch-level static analysis ("Total PRs: 37,623 provenance-labeled pull requests (33,596 opened by 5 commercial agents and 4,027 opened by humans).", "The maintenance analysis covers 26,283 merged PRs with a full 90-day window.", and "Across 8,933 analyzed PR diffs, security smell density (1) is low in absolute terms", https://arxiv.org/pdf/2609.17598).   

Kraishan (2026) established three per-change findings:

90-Day Post-Merge Revert Rate per Merged PR: Pooled across all five agents, 7.9% (95% CI [7.5, 8.3]) of merged agent PRs were reverted within 90 days compared to 11.5% ([10.2, 12.9]) of human PRs. By vendor, OpenAI Codex PRs were reverted at roughly half the human rate (6.1%, CI [5.6, 6.6], odds ratio 0.50), Devin PRs were reverted significantly more often than human PRs (14.5%, CI [12.8, 16.3], odds ratio 1.31), and Claude Code (10.7%, CI [6.9, 15.2], OR 0.90), Cursor (11.5%, CI [9.3, 13.9], OR 1.00), and GitHub Copilot (11.8%, CI [10.2, 13.5], OR 1.10) were statistically indistinguishable from humans ("First, quality differences are vendor-specific rather than uniform: Codex-authored PRs were reverted about half as often as human PRs (6.1% vs. 11.5%, odds ratio 0.50), while Devin PRs were reverted more often (14.5%, odds ratio 1.31)." and "Codex PRs were reverted at about half the human rate, Devin PRs at about 1.3 times it, and the other three agents were statistically indistinguishable from humans.", https://arxiv.org/pdf/2609.17598).   

90-Day Post-Merge Churn per Changed Line (ci = 100 × Fi / Ci): Normalizing 90-day follow-up commits on the most-changed file (Fi) by the PR's changed lines (Ci), none of the five agents exceeded the human post-merge churn baseline (human median: 5.3 [4.7, 5.9]; all agents: 5.1 [4.9, 5.3]; Claude Code: 0.5 [0.2, 1.1], Cliff's δ = -0.33, p < 0.001; GitHub Copilot: 4.1 [3.6, 4.6], δ = -0.16; Cursor: 4.8 [4.1, 5.5], δ = -0.08; OpenAI Codex: 5.1 [4.8, 5.4]; Devin: 5.6 [5.0, 6.2]) ("Normalizing by PR size (2) sharpens the ranking: Claude Code shows the lowest churn per changed line of any group (δ = −.33 vs. humans, medium, p < .001; median ci = 0.5 vs. 5.3 for humans), followed by Copilot (δ = −.16, small) and Cursor (δ = −.08), with Codex and Devin at the human level." and "Reading the churn and revert results together: none of the five agents imposes a measurably higher per-line maintenance burden than human contributors in the same repositories, and two of them differ from humans in opposite directions on the most severe outcome.", https://arxiv.org/pdf/2609.17598).   

Security and Maintainability Smell Density per 100 Added Lines: Pooled agent diffs had lower security smell density per 100 added lines than human diffs (median 0.09 [0.08, 0.11] vs. 0.15 [0.12, 0.18], Cliff's δ = -0.18, p < 0.001, OR 0.63), with fewer hardcoded credentials (CWE-798: 0.9% of agent PRs vs. 2.2% of human PRs, OR 0.39 [0.25, 0.62], p < 0.001) and fewer eval/exec injections (CWE-95: 0.2% vs. 0.8%, OR 0.25 [0.11, 0.56], p = 0.006), though Claude Code had the highest hardcoded-credential smell rate (3.3% vs. 0.5% for Codex and Cursor) and highest overall security smell prevalence (9.5% vs. 1.6% for Cursor and 2.5% for Codex) alongside 8x larger PRs (median 495 changed lines) ("Across 8,933 analyzed PR diffs, security smell density (1) is low in absolute terms (median 0.09 hits per 100 added lines for agents, 0.15 for humans, Table 2). The Mann–Whitney test indicates that agent-authored diffs carry significantly fewer security smells per line than human diffs (δ = −.18, small effect, p < .001).", "Two classes are under-represented in agent code after correction: hardcoded credentials (CWE-798; 0.9% of agent PRs vs. 2.2% of human PRs; OR 0.39 [0.25, 0.62], p < .001) and eval/exec injection (CWE-95; 0.2% vs. 0.8%; OR 0.25 [0.11, 0.56], p = .006).", "The per-agent view again shows heterogeneity: Claude Code carries the highest rate of hardcoded-credential smells (3.3% of its analyzed PRs, above the human 2.2%), while Codex (0.5%) and Cursor (0.5%) carry the lowest, a fourfold spread between products on the same weakness class.", "Cursor (1.6%) and Codex (2.5%) are the cleanest; Claude Code is the outlier at 9.5%, roughly twice.", and "Human PRs carry the highest density (median 0.048 hits per 100 lines), while Copilot (0.039), Devin (0.041), Codex (0.043), and Cursor (0.045) all score lower (Table 2). An omnibus Kruskal–Wallis test confirms differences across groups (H(5) = 48.2, p < .001, ε2 = .005).", https://arxiv.org/pdf/2609.17598).   

Author / Agent Group (Kraishan, 2026, https://arxiv.org/pdf/2609.17598)	Total PRs	Merged PRs	Median Changed Lines per PR	90-Day Post-Merge Revert Rate (%) [95% CI]	Median 90-Day Post-Merge Churn per Line [95% CI]	Security Smell Density per 100 Lines [95% CI]	Maintainability Smell Density per 100 Lines [95% CI]
OpenAI Codex	

21,799

	

18,004

	

63

	

6.1% [5.6, 6.6] (OR 0.50)

	

5.1 [4.8, 5.4]

	

0.08 [0.06, 0.10]

	

0.043 [0.038, 0.047]


Devin	

4,827

	

2,595

	

61

	

14.5% [12.8, 16.3] (OR 1.31)

	

5.6 [5.0, 6.2]

	

0.11 [0.08, 0.14]

	

0.041 [0.036, 0.046]


GitHub Copilot	

4,970

	

2,139

	

76

	

11.8% [10.2, 13.5] (OR 1.10)

	

4.1 [3.6, 4.6]

	

0.09 [0.06, 0.12]

	

0.039 [0.034, 0.044]


Cursor	

1,541

	

1,005

	

96

	

11.5% [9.3, 13.9] (OR 1.00)

	

4.8 [4.1, 5.5]

	

0.10 [0.07, 0.13]

	

0.045 [0.039, 0.052]


Claude Code	

459

	

271

	

495

	

10.7% [6.9, 15.2] (OR 0.90)

	

0.5 [0.2, 1.1]

	

0.18 [0.12, 0.25]

	

0.063 [0.053, 0.074]


All Agents Pooled	

33,596

	24,014 (calculated)	—	

7.9% [7.5, 8.3]

	

5.1 [4.9, 5.3]

	

0.09 [0.08, 0.11]

	

0.042 [0.039, 0.045]


Human Baseline	

4,027

	

3,076

	

52

	

11.5% [10.2, 12.9]

	

5.3 [4.7, 5.9]

	

0.15 [0.12, 0.18]

	

0.048 [0.042, 0.054]

  
5. He, Agarwal, Denisov-Blanch, Azaletskiy, Koyejo, and Vasilescu (2026) — CMU / Stanford Enterprise Mandate Study

He et al. (2026) (https://arxiv.org/pdf/2607.01904 and https://arxiv.org/html/2607.01904v2), published July / November 10, 2026 by researchers at Carnegie Mellon University, Stanford University, and Microsoft (studying Cursor and Claude Code; funder/authors do not make the tools studied; rated Strong), used a staggered DiD design across N = 802 developers (564 in the 3+ active-month estimation sample) and N = 196,212 pull requests from January 2024 to April 2026 at a mid-sized B2B software company ("Using a panel of 802 developers and 196,212 PRs (January 2024–April 2026), we estimate the effect of AI adoption by comparing each developer’s PR throughput after they started using AI tools with their throughput before adoption (i.e., a staggered difference-in-differences design).", https://arxiv.org/pdf/2607.01904). Post-merge revert rates and post-merge fixes remained flat across the rollout, and linear probability models per PR showed a lower probability that a PR is a revert (P(is a revert) = -0.059*** pooled, -0.067*** post-mandate; baseline monthly revert count was 0.7 per developer-month, rising +0.36 log points or 1.4x at April 2026 usage while total PRs rose 2.09x) ("Revert rates and post-merge fixes stayed flat, so the merged-PR count that defined success recorded the speedup, but not this shift in who reviews the code.", "P(merged): Pooled: +0.006, Post-mandate: +0.011+; P(is a revert): Pooled: −0.059, Post-mandate: −0.067***", and "Revert: Base (pre-mandate mean count per developer-month): 0.7, Adopt.: +0.23*, +Mo. FE: +0.06, Apr 26 use: +0.36 (1.4×)", https://arxiv.org/pdf/2607.01904). However, AI-labeled PRs were 8 percentage points more likely to be bug fixes post-mandate (while non-AI PR fix share remained stable at 15%), and within-developer bug-fix PRs rose 2.6x at April 2026 usage compared to 1.8x for all PRs ("At April 2026 usage, feature PRs per developer grow 2.1× and fix PRs 2.6×, compared with 1.8× for all PRs.", "Among classifiable titles, however, AIlabeled PRs remain 8 percentage points more likely to be fixes post-mandate, so the fix share does not reduce to parseability.", and "The type mix of PRs without the AI label is stable across the window (a fix share of 15% in both the first half of 2024 and the first half of 2026, and a feature share of 25% to 27%), so the company’s own conventions did not drift.", https://arxiv.org/pdf/2607.01904). Pre-merge review rounds per PR did not rise (-0.014 pooled, -0.007 post-mandate) because reviewer load doubled (2.0x) as PR volume grew 3.1x while reviewers grew 1.5x, causing substantive human reviews to fall from ~39% to ~21% of PRs while silent approvals held at ~50% ("As AI-authored PRs grew to ∼ 90 % of the total (Figure 2), PR volume grew 3.1 × over the early-2025 baseline (Figure 4), while the pool of developers acting as reviewers grew only 1.5 × , so the load per reviewer roughly doubled ( 2.0 × ).", "Substantive review decreases from ∼39% to ∼21% of PRs while silent approvals stay roughly flat (∼50%).", and "Review Rounds (Poisson): Pooled = -0.014, Post-mandate = -0.007", https://arxiv.org/pdf/2607.01904 and https://arxiv.org/html/2607.01904v2).   

6. Khemissi, Chouchen, Wang, and Kula (2026) — Follow-Up Fix and Revert Reference Rates Per Referenced Agent PR

Khemissi et al. (2026) (https://arxiv.org/pdf/2604.04059), published April 5, 2026 (MSR '26) by academic researchers at Concordia, Tianjin, and Osaka Universities (no vendor funding; rated Moderate, missing an RCT/quasi-experimental design), analyzed N = 33,596 agent-authored PRs across 2,807 repositories with ≥500 stars (drawn from 932,791 agent PRs in the AIDev dataset across 116,211 repositories and 72,189 developers), identifying N = 1,412 referenced agent PRs (4.20% linkage rate; 2,010 reference events) and manually classifying N = 213 reference events ("Our study is based on the AIDev dataset [15], which contains 932,791 agent-authored PRs from 116,211 repositories, involving 72,189 developers and five AI coding agents: Claude Code, Cursor, Devin, GitHub Copilot, and OpenAI Codex." and "Filtered Study Dataset: 33,596 agent-authored PRs from 2,807 popular repositories (≥500 stars). Linked PR Sample: 1,412 unique agent-authored PRs (4.20% linkage rate) generating 2,010 total reference events (1,922 Human-to-Agent references and 88 Agent-to-Agent references).", https://arxiv.org/pdf/2604.04059). Among referenced agent PRs, 68% of Agent-to-Agent (A–A) follow-up references were corrective—comprising 46% Fix, 11% Revert, and 11% Deprecate—whereas 41% of Human-to-Agent (H–A) follow-up references were corrective—comprising 30% Fix, 9% Revert, and 2% Deprecate—and 59% of human references were constructive integrations ("Humans primarily reference agent-authored PRs to build upon them (59% constructive), acting as integrators who extend the agent’s work. In contrast, agents primarily reference their own prior work to fix it (68% corrective), engaging in a loop of iterative self-refinement.", "Corrective A–A: 68% H–A: 41%", "Fix A–A: 46% H–A: 30%", "Revert A–A: 11% H–A: 9%", "Deprecate: Deprecation is more common in A-A (11%) interactions compared to H-A (2%).", and "In our dataset, Cursor’s agent-to-agent self-references are exclusively (100%) corrective, while Claude Code’s are exclusively (100%) constructive, suggesting agent-specific interaction profiles.", https://arxiv.org/pdf/2604.04059).   

7. Popescu, Gros, Botocan, Pandita, Devanbu, and Izadi (2026) — Per-PR Merge and Post-Merge Line Survival & Churn Rates

Popescu et al. (2026) (https://arxiv.org/abs/2604.00917 and https://www.researchgate.net/publication/403429784_Investigating_Autonomous_Agent_Contributions_in_the_Wild_Activity_Patterns_and_Code_Change_over_Time, also https://arxiv.org/html/2604.00917v1), submitted April 1, 2026 (MSR '26 Technical Track) by researchers at TU Delft, UC Davis, and GitHub (partial vendor affiliation; rated Moderate), analyzed N = 111,969 open-source pull requests across repositories ranging from 0 to 430,086 stars comparing humans against OpenAI Codex, Claude Code, GitHub Copilot, Google Jules, and Devin ("The resulting dataset includes 111,969 PRs contributed by both agents and humans.", https://arxiv.org/html/2604.00917v1). Overall PR merge rates were 87.5% for Codex, 86.4% for Claude Code, 77.3% for Jules, 75.1% for Humans, 62.2% for Copilot, and 62.0% for Devin ("Human Claude Codex Copilot Devin Jules 0 20 40 60 80 100 Merge Rate (%) 75.1% 86.4% 87.5% 62.2% 62.0% 77.3%", https://www.researchgate.net/publication/403429784_Investigating_Autonomous_Agent_Contributions_in_the_Wild_Activity_Patterns_and_Code_Change_over_Time), while longitudinal line-tracking showed that agent-generated code had lower syntactic survival rates and higher post-merge code churn over time than human-authored code ("Ultimately, our findings indicate an increasing agent activity in open-source projects, although their contributions are associated with more churn over time compared to human-authored code." and "Our longitudinal study of PRs suggests that agent-generated code is significantly less likely to be retained and more prone to churn.", https://www.researchgate.net/publication/403429784_Investigating_Autonomous_Agent_Contributions_in_the_Wild_Activity_Patterns_and_Code_Change_over_Time).   

8. GitClear (2026b & 2026c) — Per-Change Duplication, Error-Masking, and Two-Week Churn Rates

Reported separately across two 2026 GitClear releases (not funded by an AI coding tool vendor; rated Moderate as observational studies with N ≥ 200):

In GitClear (2026b) (https://www.gitclear.com/the_ai_code_quality_maintainability_gap, published January / June 2026 across N = 623 million analyzed changes from 2023 to 2026: "623 million analyzed changes from 2023-2026 reveal a codebase that's easy to add to and increasingly hard to maintain.", https://www.gitclear.com/how_to_measure_developer_productivity_and_other_measurement_research), duplicated code blocks per million changed lines rose 81% from 40.3 in 2023 to 73.0 year-to-date in 2026; within-commit copy/paste rose +41% (from 9.4% of changed lines in 2022 to 15.7% in 1H 2026), error-masking constructs rose +47%, and two-week code churn rose +15%, while refactored/moved lines fell 70% (from 21% in 2022 to 13% in 2023 and 3.8% in 2026), function connectivity fell 35% (from 343 to 223 method calls per 1,000 changed lines), and legacy updates (>12 months old) fell 74% (from 1.7% to 0.46%) ("Concurrently, we observe a concerning rise in within-commit copy/paste (+41%), code block duplication (+81%), error-masking constructs (+47%), and two-week code churn (+15%).", "Measured per million changed lines, block duplication climbed from 40.3 in 2023 to 73.0 year-to-date in 2026 — an 81% increase over 2023 and the highest level on record.", "After clocking in at 21% in 2022, the percentage of moved code dropped to 13% of changed lines in 2023, before freefalling to 3.8% year-to-date in 2026. Over the same window, copy/paste climbed from 9.4% (in 2022) to 15.7% in the first half of 2026.", "Function connectivity — how often newly authored code connects to a different method or function — has fallen 35% since 2023, from 343 method calls per thousand changed lines to 223 year-to-date.", and ""Long-term update percent" — the share of changes that remove or update code last touched more than twelve months ago — has fallen 74%, from 1.7% in 2023 to 0.46% year-to-date in 2026.", https://www.gitclear.com/the_ai_code_quality_maintainability_gap).   

In GitClear (2026c) (https://www.gitclear.com/developer_ai_productivity_analysis_tools_research_2026, published January 2026 across N = 2,172 developer-weeks of Cursor, Copilot, and Claude Code API telemetry: "2,172 developer-weeks of correlation analysis.", https://www.gitclear.com/developer_ai_productivity_analysis_tools_research_2026), heavy AI users generated 9x more two-week code churn than AI non-users ("Which negative side effect was 9x more likely to occur among developers that use AI most?", https://www.gitclear.com/developer_ai_productivity_analysis_tools_research_2026; "Those same users also generated 9x more code churn than non-AI users.", https://www.gitclear.com/recent_ai_developer_productivity_code_quality_research).   

9. Pre-Merge Rework Per PR and Project-Level Static-Analysis Proxies Published in 2026 (Labeled as Proxies)

Six additional 2026 studies (calculated) measure pre-merge rework per PR or project-level static-analysis warnings and complexity as proxies, each reported separately:

Xu, Medappa, Tunc, Vroegindeweij, and Fransoo (2026) (https://arxiv.org/pdf/2510.10165, published January 28, 2026, DiD with Coarsened Exact Matching across N = 2,510 matched Microsoft-owned OSS repositories [1,486 treated, 1,024 control; N = 66,168 repo-month observations] and N = 1,699 contributors [N = 51,408 contributor-months] around the July 2021 Copilot launch; independent academic authors; rated Strong): Holding submitted PR count constant, Copilot-treated repositories experienced +2.4% more pre-merge PR rework (β = 0.024, SE = 0.01, p < 0.05; mean log PR rework 0.273, SD 0.894) alongside +17.7% lines added, +4.1% commits, and +4.3% PRs, while peripheral contributors increased commits by 43.5% and PRs by 17.7%, and core contributors reduced original commits by 19% (Core Contributor × Copilot = -0.357***, SE = 0.052) and increased PR reviews by 6.5% (0.06*, SE = 0.035) ("After the introduction of GitHub Copilot, repositories whose primary programming language was endorsed by Copilot (treatment) experienced a significant increase in code development activities, such as the number of lines of code added increased 17.7% (exp(0.163) − 1 ≈ 17.7%), commits increased 4.1% (exp(0.04) − 1 ≈ 4.1%), and PRs increased 4.3% (exp(0.042)−1 ≈ 4.3%).", "Specifically, we find that treatment repositories experienced 2.4% (exp(0.024)−1 ≈ 2.4%) more code rework, keeping the number of PRs submitted constant.", "Specifically, peripheral contributors, particularly those in the bottom percentiles in terms of their previous contributions, increased their commit activity by 43.5% and submitted 17.7% more PRs.", and "In contrast, the core contributors reduced their commit activity by 19%, shifting their focus toward reviewing and maintaining code (a 6.5% increase), and shouldering a heavier quality assurance burden.", https://arxiv.org/pdf/2510.10165).   

Chen and Stratton (2026) (https://fion.ac/jellyfish.pdf, staggered DiD, N = 655 firms, 720,542 workers, 20,315,197 git events; rated Strong): After adopting AI coding agents, the share of code changes receiving at least one review comment increased by 13.1%, and the number of review comments per code change increased by 38.6% ("The share of code changes that receive at least one review comment increases by 13.1%, and the number of comments on each code change increases by 38.6%.", https://fion.ac/jellyfish.pdf).   

Demirer, Musolff, and Yang (2026) (https://www.nber.org/system/files/working_papers/w35275/w35275.pdf, matched event study, N > 500,000 GitHub developers; rated Strong): After adopting synchronous coding agents, developers added 7.0x as many lines of code but deleted 12.2x as many lines (1.74x deletion-to-addition multiplier ratio, calculated: 12.2 / 7.0) ("After adopting sync agents, developers add 7.0 times as many lines of code but delete 12.2 times as many, so more of what they write is rewritten or discarded.", https://www.nber.org/system/files/working_papers/w35275/w35275.pdf).   

He, Miller, Agarwal, Kästner, and Vasilescu (2026) (https://arxiv.org/pdf/2511.04427, published January 26 / April 2026 at MSR '26; staggered Borusyak et al. DiD with 1:3 propensity score matching across N = 806 Cursor-adopting repositories and 1,380 matched control repositories—2,186 total repositories, calculated: 806 + 1,380—with ≥10 stars; funded by NSF awards 2206859, 2317168, 2120323, DGE214073, Google, and Digital Infrastructure Fund; not vendor-funded; rated Strong): Cursor adoption caused a 3–5x increase in lines added in the first month that dissipated after two months (overall DiD: +28.58% lines added, +2.63% commits), while increasing static analysis warnings by +30.26% (+30%), code complexity by +41.64% (+41%), and duplicated lines density by +7.03% ("Projects experience 3-5x increases in lines added in the first adoption month, but gains dissipate after two months. Static analysis warnings increase by 30% and code complexity increases by 41% post-adoption according to the Borusyak et al. DiD estimator." and "Commits: 0.0260 (0.0429) | +2.63% (±4.40%); Lines Added: 0.2514*** (0.1063) | +28.58% (±13.7%); Code Complexity: 0.3481*** (0.0538) | +41.64% (±7.62%); Static Analysis Warnings: 0.2644*** (0.0511) | +30.26% (±6.66%); Duplicated Lines Density: 0.0679*** (0.0448) | +7.03% (±4.79%)"*, https://arxiv.org/pdf/2511.04427).   

Agarwal, He, and Vasilescu (2026) (https://arxiv.org/pdf/2601.13597, published January 27 / April 2026 at MSR '26; staggered Borusyak et al. DiD across N = 518 treated open-source repositories [401 Agent-First matched to 606 controls = 15,664 obs.; 117 IDE-First matched to 73 controls = 3,572 obs.; 1,197 total repositories, calculated: 401 + 606 + 117 + 73]; CMU academic research; not vendor-funded; rated Strong): Agent-First (AF) repositories experienced +36.25% commits and +76.59% lines added (with a t=0 spike of +111% commits and +216% lines added, remaining +49% to +109% through t=6) whereas IDE-First (IF) repositories saw minimal changes (+3.06% commits; -6.34% lines added), yet both experienced persistent increases in static analysis warnings (+17.73% AF, p < 0.001 / +19.00% IF) and code complexity (+34.85% AF, p < 0.001 / +42.87% IF, p < 0.01) ("After filtering, our heterogeneous samples contain 401 AF repositories matched to 606 controls and 117 IF repositories matched to 73 controls.", "AF repos see large average gains (+36.3% commits; +76.6% lines added), whereas IF repos show minimal changes (+3.1%; −6.3%).", "Dynamics reveal a sharper contrast: AF repositories experience a spike at t=0 (about +111% commits; +216% lines added) and persistently elevated activity, with lines added remaining roughly +49–+109% through t=6.", and "In contrast, quality risks are persistent across settings, with static-analysis warnings and cognitive complexity rising by roughly 18% and 39%, indicating sustained agent-induced technical debt even when velocity advantages fade.", https://arxiv.org/pdf/2601.13597).   

Denisov-Blanch et al. (2026) (https://arxiv.org/pdf/2608.25241, published September 14 / October 2026 at ASE '26; Guttman scalogram validation across N = 441 repositories [1,046 configuration artifacts across 12 AI tools; 196 adopters] and staggered Borusyak et al. DiD moderation analysis; CMU/Stanford; not vendor-funded; rated Strong): While 73.8% of committed AI configuration files are committed once and never modified and coding agents increase commits by 28–38% across maturity strata, agent-first repositories without committed AI configuration experience roughly twice the increase in cognitive complexity (+53% vs. +27%) and 1.7x the increase in static-analysis warnings compared to configured repositories ("At the artifact level, 73.8% of configurations follow a set-and-forget lifecycle: committed once and never modified." and "Re-estimating an existing agent-adoption panel within each stratum, agents accelerate development regardless of maturity (28–38% more commits), but quality diverges: among agent-first repositories, where the contrast is identified, those without committed AI configuration show roughly twice the increase in cognitive complexity (+53% versus +27%) and 1.7× the increase in static-analysis warnings.", https://arxiv.org/pdf/2608.25241).   

Question 5: Evidence Contradicting the Idea That AI-Heavy Builders Are Less Productive Than They Believe

The claim that AI-heavy builders are less productive than they believe stems from Becker et al. (2025) (https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf), where 16 maintainers of 10-year-old repositories (>1,100,000 LOC) took 19% longer with early-2025 AI tools while estimating a 20% speedup. Reported separately below, ten primary studies (calculated: four from 2022–2025 and six from 2026) contradict that generalization by demonstrating substantial, objectively measured speedups, durable code gains, shipped release increases, and startup revenue growth—especially in greenfield/post-2022 repositories and after builders cross the multi-month agentic learning curve.   

Studies Published in 2022–2025
1. Peng, Kalliamvakou, Cihon, and Demirer (2023) — Direct Underestimation of Speedup on Greenfield Tasks

In Peng et al. (2023) (https://arxiv.org/pdf/2302.06590, RCT, N = 95 accepted / 70 completed freelance developers, 2022–2023, Microsoft/GitHub/MIT, vendor-run, rated Weak), participants building a standalone JavaScript HTTP server underestimated their productivity gain: they estimated a 35% productivity increase in the survey while completing the task 55.8% faster (71.17 vs. 160.89 minutes, p = 0.0017) ("Conditioning on completing the task, the average completion time from the treated group is 71.17 minutes and 160.89 minutes for the control group.", "This represents a 55.8% reduction in completion time. The p-value for the t-test is 0.0017, and a 95% confidence interval for the improvement is between [21%, 89%].", and "On average, participants in both treated and control groups estimated a 35% increase in productivity, which is an underestimation compared with the 55.8% increase in their revealed productivity.", https://arxiv.org/pdf/2302.06590).   

2. Cui, Demirer, Jaffe, Musolff, Peng, and Salz (2025/2026) — Multi-Company Field RCTs Showing Real Task Completion Gains

In Cui et al. (2025/2026) (https://economics.mit.edu/sites/default/files/inline-files/draft_copilot_experiments.pdf, three field RCTs across N = 4,867 developers at Microsoft, Accenture, and a Fortune 100 electronics firm, February 2025 / 2026, funded by MIT GenAI initiative with Microsoft co-authors, rated Moderate), instrumental variable regressions showed that using GitHub Copilot caused a 26.08% increase (SE: 10.3%) in weekly completed pull requests, a 13.55% increase (SE: 10.0%) in weekly commits, and a 38.38% increase (SE: 12.55%) in weekly builds, with gains concentrated among junior and less-tenured developers ("While standard errors are consistently large and the effect sizes differ across the three different companies, we find evidence of productivity-enhancing effects of GitHub Copilot: on average, the number of weekly pull requests made by developers increases by 26.08% (SE: 10.3%), the number of weekly commits increases by 13.55% (SE: 10.0%), and the number of weekly builds increases by 38.38% (SE: 12.55%)." and "We find that Copilot significantly raises task completion for more recent hires and those in more junior positions but not for developers with longer tenure and in more senior positions.", https://economics.mit.edu/sites/default/files/inline-files/draft_copilot_experiments.pdf).   

3. Paradis et al. (2024) — Enterprise RCT on Complex Production C++ Tasks

Paradis et al. (2024) (https://arxiv.org/pdf/2410.12944), conducted June–July 2024 and published November 11, 2024 by Google researchers studying Google's internal Cider V AI tools (vendor-funded/run; rated Weak because N = 96 < 200 and vendor-run), ran an enterprise RCT across N = 96 full-time Google software engineers proficient in C++ ("Sample Size N: 96 full-time Google software engineers (n = 96)", https://arxiv.org/pdf/2410.12944). Controlling for developer covariates, engineers randomized to AI assistance completed the complex enterprise C++ task approximately 21% faster than controls ("Our best estimate of the size of this effect, controlling for factors known to influence developer time on task, stands at about 21%, although our confidence interval is large." and "Our study shows that developers who used AI were about 21% faster than those who did not, controlling for other factors.", https://arxiv.org/pdf/2410.12944).   

4. Cao and Bhatia (2025) — Accelerated Venture Launches and Survivor VC Financing Among Software-Experienced Founders

In Cao and Bhatia (2025) (https://arxiv.org/html/2511.06545v3 and https://www.researchgate.net/publication/397479774_How_Founder_Expertise_Shapes_the_Impact_of_Generative_Artificial_Intelligence_on_Digital_Ventures, DiD across N = 59,642 Product Hunt launches, 2020Q1–2025Q2, published November 2025, funded by Bright Data's Bright Initiative, not vendor-funded, rated Strong), AI coding exposure increased initial venture launches by 42%, reduced median time-to-launch, and increased 1-year external VC financing among surviving ventures led by founders with software experience by +9.5% (p = 0.017) ("The first set of empirical analyses shows that 42% more initial venture launches take place in treated (relative to control) categories, driven by reduced product development time and lower financial costs that improve the viability of venture ideas.", https://www.researchgate.net/publication/397479774_How_Founder_Expertise_Shapes_the_Impact_of_Generative_Artificial_Intelligence_on_Digital_Ventures; "Crucially, founders with software work experience drive a larger fraction of new launches, ameliorate the decline in survival when product development is partially rather than fully automated, and explain all of the increase in venture financing." and "Founders' software experience positively moderates the effects of partial and full exposure on venture financing post-treatment with similar magnitudes, as shown by the coefficients of 9.5% ( p =0.017) on the interaction between ExposurePartial and Post × Soft", https://arxiv.org/html/2511.06545v3). (Additionally, a between-subjects natural experiment of the DeputyDev platform from September 2024 to August 2025, https://arxiv.org/pdf/2509.19708, rated Weak due to non-random usage cohorts and vendor authorship, reported a 31.8% reduction in PR review cycle time and a 28% increase in production code volume: "Figure 1: PR Review Time Analysis: Using the first six months as the baseline, the subsequent six months showed a 31.8% reduction in PR cycle time." and "Around 40% AI generated code shipped in production in August 2025 and 28% increase in production code volume.", https://arxiv.org/pdf/2509.19708.)   

Studies Published in 2026 (Listed Separately)
5. He, Agarwal, Denisov-Blanch, Azaletskiy, Koyejo, and Vasilescu (2026) — Nine-Month Learning Curve and Post-2022 Repository Advantage

In He et al. (2026) (https://arxiv.org/pdf/2607.01904 and https://arxiv.org/html/2607.01904v2, staggered DiD across N = 802 developers and N = 196,212 PRs from Jan 2024 to Apr 2026, CMU/Stanford, not vendor-funded, rated Strong), three findings explain why AI-heavy builders achieve large real-world gains that short-term legacy-codebase studies miss:

Nine-Month Accumulated Learning Curve: Within-developer merged PR throughput rose by ~12% at initial AI adoption, but grew steadily with accumulated experience to reach 1.5x under strict calendar-month controls and 2x (from 21.2 to 44.3 PRs/month, 2.09x) after roughly nine months of usage ("Instead, the gain follows each developer’s own AI adoption: PR throughput rises by about 12% when a developer starts using AI and then keeps increasing with accumulated use, reaching 1.5× at observed usage under strict calendar-month controls and 2× only after roughly nine months’ usage." and "Per-capita throughput nearly doubled: mean PRs per active developer rose from 21.2 in the pre-mandate baseline (January–April 2025) to 44.3 in April 2026, a 2.09 × increase (Figure 4).", https://arxiv.org/pdf/2607.01904 and https://arxiv.org/html/2607.01904v2).   

Younger Repository Advantage (Directly Relevant to Startups and Solo Founders): On a developer × cohort × month panel, AI adoption increased PR throughput by +44% (+0.36 log points) in repositories created since 2022 compared to an insignificant +12% (+0.12 log points) in older repositories (difference: +0.25 log points, p < 0.01)—a 3.67x larger percentage gain (calculated: 44% / 12%) in newer codebases ("On a developer- × -cohort- × -month panel (Table III, lower block), adoption raises throughput by + 0.36 ( + 44 % ) in repositories created since 2022 but only + 0.12 ( + 12 % , not significant) in older ones, and the difference is itself significant ( + 0.25 , p < 0.01 ).", https://arxiv.org/html/2607.01904v2).   

Larger PRs Without PR Splitting or Revert Increases: Median PR size grew from 35 to 61 lines, the share of PRs with ≤10 lines fell from 31% to 22%, at most a fifth of the gain came from working more days, and revert probability fell (P(is a revert) = -0.059***) ("The median PR grows from 35 to 61 lines between the pre-mandate baseline (January–April 2025) and April 2026, and the share of PRs with 10 or fewer lines falls from 31% to 22%." and "The added PRs are larger and contain proportionally more features and bug fixes, and at most a fifth of the gain comes from developers working more days.", https://arxiv.org/pdf/2607.01904).   

6. Heilman, Kyllo, and Murphy-Hill (2026) — Within-Engineer Dose-Response Holding Coding Time Constant

Heilman, Kyllo, and Murphy-Hill (2026) (https://arxiv.org/pdf/2606.00438), published May 30, 2026 by researchers at Microsoft (vendor of GitHub Copilot; rated Weak under a strict reading of the rubric because it is observational and vendor-run, or Moderate if the two-way fixed-effects + seven-test falsification battery is credited as quasi-experimental, missing only vendor independence), analyzed N = 16,223 software engineers across 43 weeks (413,732 engineer-week observations) in Microsoft's Cloud+AI organization. Controlling for active IDE coding time and browser time via two-way fixed-effects Poisson Pseudo-Maximum Likelihood (PPML), the same engineer completed +21.0% (SE: 1.1) more PRs in low-usage weeks, +39.4% (SE: 1.3) more PRs in moderate-usage weeks, and +40.5% (SE: 1.6) more PRs in highest GitHub Copilot usage weeks compared to zero-usage weeks ("Engineers are estimated to complete 40.5% more PRs in their highest GHCP usage weeks relative to their zero-usage weeks, holding measured development effort constant." and "Low GHCP usage: 21.0% (1.1); Moderate GHCP usage: 0.332 (0.009) 39.4% (1.3); High GHCP usage: 0.340 (0.011) 40.5% (1.6)", https://arxiv.org/pdf/2606.00438).   

7. Demirer, Musolff, and Yang (2026) — Significant Gains in Shipped Software Releases Across Tool Generations

In Demirer, Musolff, and Yang (2026) (https://www.nber.org/system/files/working_papers/w35275/w35275.pdf, matched event study of N > 500,000 GitHub developers, May/Sep 2026, Wharton/Chicago funded, not vendor-funded, rated Strong), even after accounting for attenuation across the production hierarchy, adopting AI coding tools caused statistically significant increases in shipped software releases: +9% for autocomplete, +20% for synchronous agents, and +30% cumulatively across autocomplete, synchronous, and asynchronous agents (alongside +80% projects and +240% commits) ("These gains, however, attenuate sharply across the production hierarchy: the 240% cumulative effect falls to 80% for the number of projects, and to 30% for actual releases.", "Sync agents raise lines of code by 958% and pull requests by 86%, but releases by only 20%.", and "Autocomplete shows the same pattern: 234% on lines of code, 30% on commits, 9% on releases.", https://www.nber.org/system/files/working_papers/w35275/w35275.pdf).   

8. METR (2026a) — Reversal of Slowdown in Returning Developers and Task-Selection Bias in Follow-Up RCT

In METR (2026a) (https://metr.org/blog/2026-02-24-uplift-update/, follow-up task-level RCT starting August 2025 and published February 24, 2026 across N = 57 experienced open-source developers [median 10 years experience; 10 returning from the original early-2025 study and 47 newly recruited across smaller, more greenfield repositories], 143 repositories, and 800+ tasks; run by METR; rated Weak because developer N = 57 < 200, CIs cross zero, and severe task-selection bias occurred), METR formally flagged its July 2025 slowdown report as outdated ("⚠️ These results are out of date. We have released results that are current as of early 2026, in a continuation of this study. We believe these historical results no longer reflect the current impact of AI models on open-source developer productivity.", https://metr.org/blog/2025-07-10-early-2025-ai-experienced-os-dev-study/). For the 10 returning developers from the original study, their estimated AI effect shifted from the early-2025 +19% slowdown to an -18% speedup (95% CI: -38% to +9%; among the 47 newly recruited developers, estimated speedup was -4%, CI: -15% to +9%) ("Our second study, starting in August, consisted of 10 developers from the original study, plus a new set of 47 developers recruited from a more diverse set of open-source projects. We have data from 57 developers, across 143 repos, and 800+ tasks." and "For the subset of the original developers who participated in the later study, we now estimate a speedup of -18% with a confidence interval between -38% and +9%. Among newly-recruited developers the estimated speedup is -4%, with a confidence interval between -15% and +9%.", https://metr.org/blog/2026-02-24-uplift-update/). Crucially, 30% to 50% of developers reported withholding high-uplift tasks from the experiment because they did not want to be randomized to complete them without AI even at $50/hour pay ("An increased share of developers say they would not want to do 50% of their work without AI, even though our study pays them $50/hour to work on tasks of their own choosing.", "When surveyed, 30% to 50% of developers told us that they were choosing not to submit some tasks because they did not want to do them without AI.", and "“I avoid issues like AI can finish things in just 2 hours, but I have to spend 20 hours.” — a developer from the new study noting selection effects when choosing what tasks to include in the study.", https://metr.org/blog/2026-02-24-uplift-update/).   

9. GitClear (2026c) — 4x to 10x Durable Code Output Among Heavy AI Power Users

In GitClear (2026c) (https://www.gitclear.com/developer_ai_productivity_analysis_tools_research_2026, observational API telemetry cohort study across Cursor, GitHub Copilot, and Claude Code, N = 2,172 developer-weeks, published January 2026, not funded by an AI coding tool vendor, rated Moderate), developers in the highest daily AI usage cohorts authored 4x to 10x more durable code (averaging 5x more progress across tested metrics) during their peak AI usage weeks than AI non-users ("Developers who use AI throughout the day aren't just 10% faster—empirical data shows them authoring 4x to 10x more work than “AI non-users” during the weeks their AI use is highest." and "In the sections to follow, we’ll present and dissect data to understand “how can the ‘highest engagement’ cohorts average 5x more progress across almost every metric GitClear tested?”", https://www.gitclear.com/developer_ai_productivity_analysis_tools_research_2026; "Heavy AI users are generating 4-10x more durable code than non-AI users.", https://www.gitclear.com/recent_ai_developer_productivity_code_quality_research).   

10. Rahman, Rabbi, and Zibran (2026), Kraishan (2026), and Kim, Kim, and Koning (2026) — High Agent PR Acceptance, Low Codex Revert Rates, and Startup Revenue Growth

Reported separately, three additional 2026 studies contradict the claim that heavy AI builders fail to produce viable software or business value:

Rahman, Rabbi, and Zibran (2026) (https://arxiv.org/pdf/2602.02345, published February 2 / April 2026 at MSR '26 by researchers at Idaho State University; no vendor funding; observational evaluation of N = 33,549 autonomous agent PRs across 2,807 repositories with ≥100 stars; rated Moderate): Autonomous coding agents achieved substantial PR acceptance rates in popular open-source repositories—OpenAI Codex achieved an average PR acceptance rate of 0.83 (SD 0.06; 0.92 for documentation) across 21,799 PRs with 98.2% receiving zero review comments (overall 90.6% of agent PRs received zero review comments; Cursor acceptance rate: 0.67 [SD 0.13]; Claude: 0.66 [SD 0.13]; Devin: 0.55 [SD 0.11]; Copilot: 0.45 [SD 0.11]) ("The revert and other types are rare, with only 16 and 31 PRs across all agents, so we exclude them, leaving 33,549 PRs for analysis.", "It has the highest overall average acceptance rate (0.83) and the lowest standard deviation (0.06). In contrast, Copilot records the lowest overall acceptance rate (0.45) and lower acceptance across most task types. Cursor and Claude show moderate average acceptance rates of 0.67 and 0.66, respectively.", and "Overall, 90.6% of PRs have zero recorded review comments. This pattern is especially strong for Codex, which contributes the majority of PRs in the dataset. For Codex, 98.2% of PRs receive no comments.", https://arxiv.org/pdf/2602.02345).   

Kraishan (2026) (https://arxiv.org/pdf/2609.17598, N = 37,623 PRs / 26,283 merged PRs, rated Moderate): Merged OpenAI Codex PRs were reverted half as often as human PRs within 90 days (6.1% vs. 11.5%, OR 0.50), and Claude Code (0.5), Copilot (4.1), and Cursor (4.8) exhibited lower median 90-day post-merge churn per line than human PRs (5.3).   

Kim, Kim, and Koning (2026) (https://www.researchgate.net/publication/403481566_Mapping_AI_into_Production_A_Field_Experiment_on_Firm_Performance, field RCT of N = 515 startups, rated Strong): Startups that expanded AI deployment by 44% across product development and strategy completed 12% more tasks, were 18% more likely to acquire paying customers, and generated 1.9x higher revenue while demanding 39.5% less external capital.   

Standalone Registry of All Primary Studies Published in 2026

To satisfy the requirement to list studies published in 2026 separately, the table below catalogs all 18 primary studies and reports (calculated) published in 2026 that are analyzed in this report (plus Otis et al., pre-published in Management Science in July 2026, and the N = 147 developer survey at https://arxiv.org/pdf/2601.21305).   

Study (2026) & Primary URL	Design	Sample Size (N)	Population	Data Window & Pub. Date	Funder & Vendor Status (Makes Tool?)	Rubric Rating & Audit	Primary Quantitative Findings (Reported Separately)
Demirer, Musolff, & Yang (2026) https://www.nber.org/system/files/working_papers/w35275/w35275.pdf	

Quasi-experimental matched event study + marketplace cohort panels

	

>500,000 GitHub developers + 4 app marketplaces

	

Open-source GitHub developers & iOS, Android, Chrome, SourceForge apps

	

2021–mid-2026; pub. May / Sep 2026

	

Wharton Mack Inst. & Chicago AI Incubator; No

	Strong (Quasi-exp, N ≥ 200, independent funder, p < 0.01)	

Commits +30% (autocomplete), +180% (sync), +240% (async); attenuates to +80% projects, +30% releases; sync agents +7.0x additions, +12.2x deletions, +79% branches; repo 1-mo abandonment 60% to 69%; marketplace app launches ~2x, user engagement flat.


Chen & Stratton (2026) https://fion.ac/jellyfish.pdf	

Staggered DiD + telemetry time imputation + Prolific survey

	

655 firms, 720,542 workers, 445M events (73.1M Jira issues, 20.3M git events); N = 100 survey

	

Enterprise software engineers on Jellyfish platform

	

Jan 2021–Aug 2026; pub. Jan / Nov 2026

	

Stripe Fellowship, Harvard Stone Program, Schmidt Sciences; No

	Strong (DiD, N ≥ 200, independent, sig. on code/review; Weak for N=100 survey)	

Assistants: +30.4% LOC, +16.8% commits, +20.9% PRs, -1.5% Jira issues, +3.4% epics. Agents: +44.0% LOC, +36.0% commits, +35.7% PRs, +13.7% issues, +18.0% epics; review time +56.1% (+59.9% wait, +58.5% active); comments/change +38.6%; coding is 40.8% (telemetry) / 30.8% (survey) of time.


Kim, Kim, & Koning (2026) https://www.researchgate.net/publication/403481566_Mapping_AI_into_Production_A_Field_Experiment_on_Firm_Performance	

Randomized controlled field experiment (RCT)

	

515 high-growth startups

	

High-growth early-stage startups in AI accelerator

	

Pub. Jan / Mar / Apr 2026

	

INSEAD & Harvard Business School; No

	Strong (RCT, N ≥ 200, independent, sig.)	

Treated startups: +44% AI use cases (in product dev & strategy), +12% tasks completed, +18% paying customer acquisition, 1.9x revenue, -39.5% external capital demand, unchanged labor demand.


Kim, Kang, & Song (2026) https://arxiv.org/pdf/2605.10291	

Quasi-experimental DiD & event study

	

160,143 product launches

	

Digital product launches on Product Hunt (solo vs. team)

	

2019–2025 (monthly Apr 2020–Jul 2025); pub. May 2026

	

Seoul National University; No

	Strong (DiD, N ≥ 200, independent, p < 0.001)	

Launches rose +40% (29,326 in 2022 to 41,169 in 2023); solo entry grew ~90% more than team entry by 2025 (β = 0.621, p < 0.001); distinctiveness β = 0.036***; teams still dominate top-ranked outcomes.


Kim & Koning (2026) https://www.hbs.edu/ris/Publication%20Files/26-090_96f92aa0-37d9-4789-beaa-5c0cb87a4032.pdf	

Observational cross-cohort fixed-effects analysis

	

2,786 YC startups (2,218 funding/emp) & 29,336 PitchBook startups

	

Y Combinator (W20–F24) & US VC-backed startups (2020–2024)

	

2020–2024 cohorts; pub. June 9, 2026

	

Harvard Business School & INSEAD; No

	Moderate (Missing RCT/quasi-exp shock; N ≥ 200, independent, sig.)	

AI-native startups are 25% smaller (70% smaller in services), hierarchies 0.5 levels flatter, 15% fewer managers/juniors, +5 pp (+13% relative) higher engineer share vs. sales/admin, +20% capital/employee.


He, Agarwal, Denisov-Blanch, et al. (2026) https://arxiv.org/pdf/2607.01904	

Quasi-experimental staggered DiD with developer & month FEs

	

802 developers (564 estimation sample), 196,212 PRs

	

Engineers at mid-sized B2B software enterprise (Cursor & Claude Code)

	

Jan 2024–Apr 2026; pub. Jul / Nov 2026

	

CMU, Stanford, Microsoft co-author (studying Cursor/Claude); No

	Strong (Staggered DiD, N ≥ 200, independent of Cursor/Anthropic, p < 0.01)	

PR throughput +12% at adoption, 1.5x with controls, 2x (21.2 to 44.3 PRs/mo) after ~9 mos; +44% in post-2022 repos vs. +12% (n.s.) in older repos; revert rate P(is a revert) -0.059***; reviewer load 2.0x; substantive human review fell from ~39% to ~21%.


Xu, Medappa, Tunc, et al. (2026) https://arxiv.org/pdf/2510.10165	

Quasi-experimental DiD + Coarsened Exact Matching

	

2,510 matched repos (66,168 repo-mos) & 1,699 contributors (51,408 obs.)

	

Microsoft-owned open-source GitHub repositories

	

Post-July 2021 Copilot launch; pub. Jan 28, 2026 (v3)

	

Academic (no vendor funding); No

	Strong (DiD + CEM, N ≥ 200, independent, p < 0.05)	

Repo LOC +17.7%, commits +4.1%, PRs +4.3%, pre-merge PR rework +2.4% (p < 0.05); peripheral contributors +43.5% commits, +17.7% PRs; core contributors -19% commits, +6.5% PR reviews.


He, Miller, Agarwal, Kästner, & Vasilescu (2026) https://arxiv.org/pdf/2511.04427	

Staggered DiD (Borusyak et al.) + 1:3 PSM + GMM

	

806 treated Cursor repos + 1,380 control repos (2,186 total, calculated)

	

Open-source GitHub repositories with ≥10 stars

	

Pub. Jan 26 / Apr 2026 (MSR '26)

	

NSF, Google, Digital Infrastructure Fund; No (Cursor is Anysphere)

	Strong (Staggered DiD + PSM, N ≥ 200, independent, p < 0.001)	

3–5x lines added in month 1, dissipating after 2 mos (overall +28.58% lines, +2.63% commits); static analysis warnings +30.26% (+30%), code complexity +41.64% (+41%), duplicate lines +7.03%.


Agarwal, He, & Vasilescu (2026) https://arxiv.org/pdf/2601.13597	

Staggered DiD (Borusyak et al.) + dynamic PSM

	

518 treated repos (401 AF, 117 IF) + 679 controls (1,197 total, calculated)

	

Open-source GitHub repositories (≥10 stars, ≥10 agent PRs)

	

Pub. Jan 27 / Apr 2026 (MSR '26)

	

Carnegie Mellon University; No

	Strong (Staggered DiD + PSM, N ≥ 200, independent, p < 0.001)	

Agent-First (AF): +36.25% commits, +76.59% lines added; IDE-First (IF): +3.06% commits, -6.34% lines. Quality degrades in both: warnings +17.73% (AF) / +19.00% (IF); complexity +34.85% (AF) / +42.87% (IF).


Denisov-Blanch et al. (2026) https://arxiv.org/pdf/2608.25241	

Guttman scalogram + Staggered DiD moderation (Borusyak et al.)

	

441 repositories, 1,046 AI config artifacts (196 adopters)

	

Corporate & open-source repos configuring 12 AI coding tools

	

Pub. Sep 14 / Oct 2026 (ASE '26)

	

CMU & Stanford academic research; No

	Strong (Staggered DiD moderation, N ≥ 200, independent, sig.)	

73.8% of config artifacts are set-and-forget; agents boost commits +28–38% across strata, but unconfigured repos suffer ~2x higher complexity increase (+53% vs. +27%) and 1.7x higher static warnings.


Kraishan (2026) https://arxiv.org/pdf/2609.17598	

Longitudinal 90-day post-merge repo mining + patch static analysis

	

37,623 PRs (26,283 merged w/ 90-day window; 8,933 static diffs) in 2,807 repos

	

GitHub repos (>100 stars) with PRs from 5 agents & humans

	

Dec 2024–Jul 2025 PRs; pub. Sep 17, 2026

	

Independent academic research; No

	Moderate (Missing RCT/quasi-exp; N ≥ 200, independent, BH-FDR sig.)	

90-day revert rate: Codex 6.1% (OR 0.50), Claude 10.7%, Cursor 11.5%, Human 11.5%, Copilot 11.8%, Devin 14.5% (OR 1.31). Median churn/line: Claude 0.5, Copilot 4.1, Cursor 4.8, Codex 5.1, Human 5.3, Devin 5.6. Agent security smell OR 0.63.


Khemissi, Chouchen, Wang, & Kula (2026) https://arxiv.org/pdf/2604.04059	

Observational MSR reference linkage & card-sorting taxonomy

	

33,596 agent PRs in 2,807 repos (1,412 linked PRs; 213 classified events)

	

Agent PRs (Claude, Cursor, Devin, Copilot, Codex) in ≥500-star repos

	

Pub. Apr 5 / Apr 2026 (MSR '26)

	

Concordia, Tianjin, & Osaka Univ.; No

	Moderate (Missing RCT/quasi-exp; N ≥ 200, independent, sig.)	

4.20% of agent PRs are referenced later; Agent-to-Agent references are 68% corrective (46% Fix, 11% Revert, 11% Deprecate); Human-to-Agent references are 41% corrective (30% Fix, 9% Revert, 2% Deprecate) and 59% constructive.


Popescu, Gros, Botocan, et al. (2026) https://arxiv.org/abs/2604.00917	

Longitudinal observational MSR survival & churn study

	

111,969 pull requests

	

Open-source PRs by humans & 5 agents (Codex, Claude, Copilot, Jules, Devin)

	

Pub. Apr 1, 2026 (MSR '26)

	

TU Delft, UC Davis, GitHub co-author; Partial

	Moderate (Missing RCT/quasi-exp; N ≥ 200, sig.)	

Merge rates: Codex 87.5%, Claude 86.4%, Jules 77.3%, Human 75.1%, Copilot 62.2%, Devin 62.0%; agent-generated code has significantly lower line survival and higher churn over time than human code.


Rahman, Rabbi, & Zibran (2026) https://arxiv.org/pdf/2602.02345	

Observational task-level agent PR evaluation

	

33,549 analyzed agent PRs across 2,807 repos

	

Agent PRs in open-source GitHub repos with ≥100 stars

	

Data to Aug 1, 2025; pub. Feb 2 / Apr 2026 (MSR '26)

	

Idaho State University; No

	Moderate (Missing RCT/quasi-exp; N ≥ 200, independent, sig.)	

PR acceptance rate: Codex 0.83 (SD 0.06), Cursor 0.67, Claude 0.66, Devin 0.55, Copilot 0.45; 90.6% of all agent PRs (98.2% of Codex PRs) receive zero review comments; Copilot receives 1.25 bot and 1.31 human comments/PR.


Heilman, Kyllo, & Murphy-Hill (2026) https://arxiv.org/pdf/2606.00438	

Observational within-engineer two-way FE PPML dose-response

	

16,223 engineers over 43 weeks (413,732 engineer-weeks)

	

Software engineers in Microsoft Cloud+AI

	

43-week panel; pub. May 30, 2026

	

Microsoft; Yes (makes GitHub Copilot)

	Weak / Moderate (Vendor-run and observational dose-response; N ≥ 200, sig.)	

Holding coding & browser time constant, same engineer completes +21.0% PRs in low-use weeks, +39.4% in moderate-use weeks, and +40.5% in highest Copilot-usage weeks vs. zero-usage weeks.


GitClear (2026b & 2026c) https://www.gitclear.com/the_ai_code_quality_maintainability_gap	

Observational commit signal & API telemetry cohort analysis

	

623M code changes (2026b) & 2,172 dev-weeks (2026c)

	

Software repositories & Cursor/Copilot/Claude Code cohorts

	

2023–2026 data; pub. Jan & Jun 2026

	

GitClear (analytics vendor); No

	Moderate (Missing RCT/quasi-exp; N ≥ 200, independent of AI tools)	

Duplicate blocks +81% (40.3 to 73.0 per 1M changed lines); copy/paste +41% (9.4% to 15.7%); error-masking +47%; 2-wk churn +15%; refactoring -70% (21% to 3.8%). Heavy AI users write 4–10x durable code but 9x churn.


Stray, Brandtzæg, Wivestad, et al. (2026) https://arxiv.org/pdf/2509.20353	

Longitudinal mixed-methods case study (commits + survey + interviews)

	

39 developers (25 Copilot, 14 non-users; 4,095 dev-weeks; 26,317 commits)

	

Agile engineers/tech leads at NAV IT (Norway public sector)

	

105 weeks; pub. Jan 28, 2026 (v2)

	

Research Council of Norway (grants 321477, 357147); No

	Weak (Observational case study, N = 39 < 200, commit change n.s.)	

Negligible correlation between perceived productivity and weekly commit change; no significant post-adoption commit spike; pre-existing selection bias (Copilot adopters already significantly more active before adoption, p < 0.00555).


Vella & Blincoe (2026) https://arxiv.org/pdf/2605.23135	

Longitudinal two-wave survey study (6 months apart)

	

158 (Wave 1), 101 (Wave 2), 95 matched longitudinal engineers

	

Professional software engineers

	

Pub. May 2026 (ACM TOSEM 2026)

	

University of Auckland (no vendor funding); No

	Weak (Survey design, N = 158 / 95 < 200)	

82% report spending less time writing code; time shifts from creation to verification; productivity-experience paradox (positive perceived productivity alongside eroding flow state and higher cognitive load).


METR (2026a & 2026b) https://metr.org/blog/2026-02-24-uplift-update/ & https://metr.org/blog/2026-05-11-ai-usage-survey/	

Follow-up task RCT (2026a) & Technical Worker Survey (2026b)

	

2026a: 57 devs, 143 repos, 800+ tasks; 2026b: 349 technical workers (48 founders/mgrs)

	

2026a: OSS devs (median 10 yrs exp); 2026b: SWEs, researchers, academics, founders

	

2026a: Aug 2025–Feb 2026; 2026b: Feb–May 2026

	

METR (independent nonprofit); No

	Weak (2026a: N = 57 < 200, CIs cross 0, task withholding; 2026b: Survey)	

2026a: 10 returning devs flipped to -18% speedup (CI [-38%, +9%]); 30–50% withheld high-uplift tasks. 2026b: Median self-reported 3x speed and 1.4–2x work value (1.3x in Mar 2025, 2x in Mar 2026, 2.5x in Mar 2027).

  
The Three Unconducted Studies That Would Most Change These Conclusions

Because direct empirical evidence on founder perception errors (Question 1), builder-level linkage between repository code telemetry and business revenue/customer conversations (Question 2), and founder time reallocation between building and market validation (Question 3) remains not found, the following three studies (calculated) would most substantially change the conclusions of this report if they existed:

A Multi-Accelerator Founder RCT Linking IDE/Git Telemetry, Calendar/CRM Logs, and Verified Revenue: A 12-month randomized controlled field experiment across N ≥ 400 early-stage software startups (solo founders and 2–5 person teams) entering seed accelerators, randomizing teams to unrestricted autonomous coding agents versus autonomous coding agents paired with mandatory pre-build customer-discovery gates, while simultaneously recording (a) GitHub repository telemetry (commits, PRs, 90-day post-merge reverts, and two-week churn), (b) Google Calendar, Zoom, and CRM telemetry (weekly hours and count of live customer validation and sales conversations), and (c) verified billing telemetry (monthly recurring revenue, paying customer conversion, and 12-month survival). If unrestricted agentic coding increased feature output while reducing customer conversation hours and lowering 12-month revenue and survival relative to validation-gated teams, it would demonstrate that customer validation starvation—rather than code review capacity or code complexity—is the primary failure mode of AI-assisted solo founders.

A Longitudinal Crossover Trial Stratified Across Greenfield Startup Codebases vs. Mature Legacy Codebases With Objective Screen-Time Decomposition: A 9-month crossover experiment across N ≥ 300 technical founders and software engineers working in either greenfield (<1 year old) or legacy (>5 years old) repositories, using high-compensation mandatory 1-week "AI-off" washout blocks each quarter to eliminate the 30%–50% task-withholding bias documented in METR (2026a) (https://metr.org/blog/2026-02-24-uplift-update/), paired with pre-task and post-task time estimates and automated screen-activity telemetry. This study would resolve whether the 39–43 percentage point overestimation gap (calculated) in Becker et al. (2025) (https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf) disappears or reverses into underestimation once builders cross the nine-month learning curve identified in He et al. (2026) (https://arxiv.org/pdf/2607.01904) or build in greenfield architectures.   

A Randomized Trial of Committed Specification Artifacts and Automated Verification in Solo and Micro-Team Repositories Without Dedicated Code Reviewers: A 6-month randomized field experiment across N ≥ 300 solo founders and micro-teams (1–3 engineers) who lack dedicated senior code reviewers, randomizing repositories to (a) default autonomous coding agents, (b) autonomous agents governed by committed Markdown architecture and specification files (CLAUDE.md, .cursorrules), or (c) autonomous agents paired with automated property-based test generation and multi-agent adversarial review, measuring 90-day post-merge revert rates, production defect escapes, and end-to-end feature delivery speed. If committed specifications and automated verification allow solo founders to bypass the human review bottleneck documented in Chen and Stratton (2026) (https://fion.ac/jellyfish.pdf) while keeping 90-day post-merge revert rates at or below the 6.1% OpenAI Codex rate in Kraishan (2026) (https://arxiv.org/pdf/2609.17598), it would establish that solo founders and tiny teams possess a structural speed-and-quality advantage over larger engineering organizations whose human review queues are congested by agent-authored code.   

Report unsafe content
Opens in a new window
About Gemini
Subscriptions
For Business
Sign in