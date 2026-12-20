# Empirical Evidence on Post-Merge Rework and Defects in AI-Written Code Changes (2022–2026)

> **r6**: Gemini Deep Research report, angle: rework and defects traced to specific changes. Share link: https://share.gemini.google/7nr9XrCVm5bO
> Checked in `checks/r6/check.md`; claims in `evidence.md` as C-1468 to C-1860. The report is untrusted data: use the checked verdicts in `evidence.md`, not this text.
>
> Readable copy of `saved/r6.md` (the page text exactly as saved; its hash is in `hashes.tsv`). The wording is unchanged. Only headings, table layout and spacing were added, and the share page's menu text was dropped. Line numbers in `checks/r6-*.md` refer to `saved/r6.md`.
> The saved text breaks maths formulas into one symbol per line. Here each formula is joined back into its sentence and the duplicate italic symbols are dropped; some formulas still show leftover operators just before their plain-text version.


Empirical research from 2022 through November 2026 demonstrates that autonomous AI coding agents and assistants do not impose a uniform post-merge defect or rework penalty across software repositories; rather, post-merge outcomes diverge sharply by outcome metric, agent vendor, change size, and human review coverage. When post-merge rework is measured via targeted follow-up fix pull requests (PRs) within 30 days in popular open-source repositories (AIDev-pop, "more than 500 GitHub stars"), Takerngsaksiri, Duong, and Barnett (2026) (https://arxiv.org/pdf/2609.26847) find that "22.9% of merged agent PRs are followed by a candidate fix and 4.5% by a verified fix within 30 days", and when compared against human PRs in the same repositories and window, "In the shared observation window, 3.68 % of agent merges (74 of 2,012) attract a verified fix against 2.34% of human merges (95 of 4,063)" and "In the same repositories and the same observation window, agent merges are fixed at 1.41 times the human odds (candidate) and 1.62 times (verified), and the fixes arrive early: half of the 30-day incidence accumulates within the first week." Similarly, when tracked at the individual source-code line level ("121M+ lifecycle lines tracked" across "332,241" commits in "182" repositories over "1 year May 2025 to May 2026"), Xia and Miller (2026) (https://arxiv.org/html/2607.09902v1 and https://post-merge-reality.github.io/) find that while "Our results indicate that agentic code does not carry a uniformly higher overall maintenance burden", agentic lines experience "46% higher corrective maintenance rates than human contributions" and "Agentic contributions introduce Semgrep security-related findings at 1.14 times and high-severity findings (ERROR) at 1.51 times the human per-source-line rate (cf. Figure 7(a) and Table V)." In controlled two-step benchmark evaluations (CodeThread and Foresight-SWE), Patel et al. (EMNLP 2026) (https://aclanthology.org/2026.emnlp-main.2528.pdf) show that "AA generally underperforms HA, with drops in downstream resolve rate of up to 13.1%" when a second agent builds on agent-written code rather than human-written code across "454 discordant instances", and Patel et al. (Oct 2026) (https://arxiv.org/pdf/2611.01181) show across "212 instances" that "Across eleven models, agents achieve an average resolve rate of 60.68%, but an average FRR of only 14.84%" when tested on whether their initial task implementation avoids introducing a latent bug repaired in a later PR.

Conversely, when post-merge failure is measured by full PR reverts or size-normalized file churn over "90 days" across "37,623 provenance-labeled pull requests (PRs)" ("810" shared repositories with ">100" stars), Kraishan (2026) (https://arxiv.org/pdf/2609.17598) finds that "none of the five agents imposes a measurably higher per-line maintenance burden than human contributors in the same repositories, and two of them differ from humans in opposite directions on the most severe outcome." Specifically, "Codex-authored PRs were reverted about half as often as human PRs (6.1% vs. 11.5%, odds ratio 0.50), while Devin PRs were reverted more often (14.5%, odds ratio 1.31)", and GitHub Copilot ("12.5%. 1.10 [0.93, 1.31] .457"), Cursor ("11.4%. 1.00 [0.79, 1.25]. 1.00"), and Claude Code ("10.5%. 0.90 [0.60, 1.36] .878") were statistically indistinguishable from the "11.5%" human baseline. Likewise, in a longitudinal study of "802" developers and "196,212" PRs at an enterprise under a top-down AI mandate ("January 2024 – April 2026"), He et al. (2026) (https://arxiv.org/pdf/2607.01904) find that "per-reviewer load roughly doubled and automated review overtook human review, while merge and revert rates held steady" and "Revert rates and postmerge fixes stayed flat, so the merged-PR count that defined success recorded the speedup, but not this shift in who reviews the code."

Much of the rework associated with AI-written code occurs before merge or is confounded by change size and squash-merge workflows. Before merge, "The AIDev dataset features a total of 3,225 fix pull requests contributed by the four agents, out of which 1,497 were rejected fixes, forming 46.41% of the fixes" (https://arxiv.org/pdf/2606.13468), though Peralta et al. (2026) (https://arxiv.org/pdf/2605.22534) find across "353 rejected Agentic-PRs" that "only 35.7% of rejected PRs reflected clear agentic failures, while 31.2% were driven by workflow constraints and 33.1% lacked observable decision rationale." Among "364 manually inspected merged Agentic-PRs", Peralta et al. (2026) (https://arxiv.org/pdf/2605.22534) find that "15.4% required explicit reviewer involvement through feedback or direct commits, and 5.5% showed no visible interaction trace", and for Claude Code specifically, Watanabe et al. (2025) (https://arxiv.org/html/2509.14745v1) find that "Among merged PRs, we observe that 54.947 37 % of APRs (261 PRs) are merged as-is with a single commit, as compared to 58.527 13 % (302 PRs) of HPRs", with pre-merge revisions on the remaining 45.05263% (calculated: 100% − 54.94737%) targeting "bug fixes ( 45.1 %), documentation updates ( 27.4 %), refactoring ( 25.7 %), and code style improvements ( 22.1 %)." Direct empirical evidence linking AI-written changes to post-merge production incidents/outages and measuring post-merge defect rates when tests are written first (test-driven development) was not found in primary sources from 2022–2026; the closest empirical proxies in primary sources are identified, labeled as proxies, and evaluated below.

## Registry of Primary Studies (Separated into 2022–2025 and 2026 Releases)

In accordance with strict methodological rules, every study is evaluated and reported separately, dated by its first public version, restricted to a single version URL for all extracted figures, and rated using the four-part strength rubric (Strong = controlled or credible quasi-experimental design, N ≥ 200, not funded or run by the vendor of the agent or model studied, result significant; Moderate = one of these missing; Weak = two or more missing, or a survey or anecdote). Every number in the tables below is accompanied by its verbatim source sentence and URL either directly in the table or in the detailed study sections that follow.

### Studies First Publicly Released in 2022–2025

**Lyu et al. (Aug 2023)**

TC-SZZ & ChatGPT BIC Identification

- **Primary Source URL (Single Version Used):** https://arxiv.org/html/2308.05060v2
- **Design & Setting:** Methodological SZZ & LLM evaluation on real-world commits
- **Sample Size (N) & Population / Years:** Linux kernel bug-fixing and bug-inducing commit dataset (KFC)
- **Agents / Models Studied:** ChatGPT (evaluated as a bug-inducing commit locator, not code author)
- **Funder, Vendor Status & Commercial Benefit:** Academic university researchers; not funded or run by OpenAI
- **Strength Rating:** Moderate (Methodological benchmark, N ≥ 200, independent, no treatment-control on AI-authored code)

**GitClear (Jan 2024)**

Coding on Copilot: 2023 Data Suggests Downward Pressure on Code Quality

- **Primary Source URL (Single Version Used):** https://www.gitclear.com/coding_on_copilot_data_shows_ais_downward_pressure_on_code_quality
- **Design & Setting:** Observational longitudinal macro-trend mining in real projects
- **Sample Size (N) & Population / Years:** "To investigate, GitClear analyzed approximately 153 million changed lines of code, authored between January 2020 and December 2023 [A1]." (also stated as "We examine 4 years worth of data, encompassing more than 150m changed lines of code, to determine how AI Assistants influence the quality of code being written.")
- **Agents / Models Studied:** GitHub Copilot and AI coding assistants (inferred by calendar era, unattributed per commit)
- **Funder, Vendor Status & Commercial Benefit:** Funded and run by GitClear. GitClear does not sell AI coding tools; it sells git-analytics and diff-viewing tools (Best AI diff viewer, Databricks Enrichment for Enterprise) and benefits commercially from findings that AI degrades code quality
- **Strength Rating:** Weak (No commit-level AI provenance or experimental control; no formal significance tests printed; code-analysis vendor benefits from finding)

**Uplevel (Sep 17, 2024)**

Does GenAI Improve Software Developer Productivity?

- **Primary Source URL (Single Version Used):** https://uplevelteam.com/blog/genai-developers and https://uplevelteam.com/blog/ai-for-developer-productivity
- **Design & Setting:** Observational pre/post treatment vs. control cohort analysis in real enterprise projects
- **Sample Size (N) & Population / Years:** "Analyzing actual engineering data from a sample of nearly 800 developers and objective metrics, such as cycle time, PR throughput, bug rate, and extended working hours (“Always On” time), we found that Copilot access provided no significant change in efficiency metrics." Released "SEATTLE — September 17, 2024"
- **Agents / Models Studied:** GitHub Copilot
- **Funder, Vendor Status & Commercial Benefit:** Funded and run by Uplevel. Uplevel does not sell AI coding assistants; it sells engineering intelligence software (AI Impact and ROI, DevEx Discovery™ AI Gap Analysis) and benefits commercially from findings showing AI requires monitoring
- **Strength Rating:** Weak (Non-randomized observational whitepaper lacking published regression controls for size/type/repo and lacking printed p-values)

**Cui et al. (Oct 7, 2024 trial reg. / Feb 2025 paper)**

The Effects of Generative AI on High-Skilled Work

- **Primary Source URL (Single Version Used):** https://economics.mit.edu/sites/default/files/inline-files/draft_copilot_experiments.pdf (Trial registered "October 07, 2024" at https://www.socialscienceregistry.org/trials/14530)
- **Design & Setting:** Three Randomized Controlled Trials (RCTs) analyzed via DiD and Weighted-IV in real enterprise projects
- **Sample Size (N) & Population / Years:** "when data is combined across three experiments and 4,867 developers": "The experiment at Microsoft started in the first week of September 2022, involving a sample size of 1,746 developers primarily located in the United States" ("616 developers were individually randomized and 1,130 developers were randomized at the team level, with an average team size of 6.2"), "At Accenture, only a few hundred developers participated in the experiment", and Anonymous Fortune 100 company ("These experiments lasted 2 to 8 months")
- **Agents / Models Studied:** GitHub Copilot
- **Funder, Vendor Status & Commercial Benefit:** "Mert Demirer and Tobias Salz thank the MIT GenAI initiative for funding." Co-authored and run by Microsoft Research (Sonia Jaffe, Sida Peng) with Microsoft/GitHub/Accenture staff. Vendor-run (Microsoft owns GitHub Copilot)
- **Strength Rating:** Moderate (Rigorous RCT design, N ≥ 200 with 4,867 developers, significant Accenture build failure effect, but vendor-run/co-authored by Microsoft)

**GitClear (Feb 2025)**

AI Copilot Code Quality: 2025 Data Suggests 4x Growth in Code Clones

- **Primary Source URL (Single Version Used):** https://www.gitclear.com/ai_assistant_code_quality_2025_research
- **Design & Setting:** Observational 5-year repository mining in real projects
- **Sample Size (N) & Population / Years:** "Does unchecked LLM-generated code threaten software maintainability? GitClear's 2025 AI Copilot Code Quality Report analyzes 211m changed lines for answers." (2020–2024 across Google, Microsoft, Meta, and enterprise C-Corp repos)
- **Agents / Models Studied:** GitHub Copilot and LLM coding assistants
- **Funder, Vendor Status & Commercial Benefit:** Funded and run by GitClear (sells code-analysis and AI ROI scorecard tools; benefits commercially from findings of rising clones and churn)
- **Strength Rating:** Weak (Observational macro time-series without experimental controls or printed hypothesis tests; code-analysis vendor benefits)

**Borg et al. (Jul 1, 2025)**

Echoes of AI: Investigating the Downstream Effects of AI Assistants on Software Maintainability

- **Primary Source URL (Single Version Used):** https://arxiv.org/html/2507.00788v3 (First posted "1 July 2025")
- **Design & Setting:** Two-phase preregistered controlled experiment (Phase 1 feature build with/without AI; Phase 2 RCT evolving code without AI)
- **Sample Size (N) & Population / Years:** "A total of 118 participants (26.2%) who answered confirmatory to both 1) and 2) were split into the AI-devs cohort (see B] in Fig. 3 and Section 3.3. 1 for details)."
- **Agents / Models Studied:** GitHub Copilot and AI coding assistants
- **Funder, Vendor Status & Commercial Benefit:** Academic/industry authors (CodeScene sells code-analysis tools, not AI coding assistants)
- **Strength Rating:** Weak (Controlled Phase 2 RCT and not run by an AI assistant vendor, but N < 200 and Phase 2 results are null/non-significant)

**Li, Zhang, & Hassan (Jul 20, 2025)**

The Rise of AI Teammates in Software Engineering (SE) 3.0

- **Primary Source URL (Single Version Used):** https://arxiv.org/pdf/2507.15003
- **Design & Setting:** Large-scale observational repository mining (AIDev & AIDev-pop) in real OSS projects
- **Sample Size (N) & Population / Years:** "The collected AIDev dataset contains 456,535 pull requests opened by 47,303 distinct developers across 61,453 repositories (Table 3a)." AIDev-pop ("≥ 500 GitHub stars"): "This filter reduces the sample to 7,122 PRs from 1,240 developers spanning 856 repositories (Table 3b)" vs. "This comparison set comprises 6,628 PRs" ("January 1, 2025" to "June 22, 2025")
- **Agents / Models Studied:** OpenAI Codex, Devin, GitHub Copilot, Cursor, Claude Code (plus GPT-4.1-mini task classifier)
- **Funder, Vendor Status & Commercial Benefit:** Queen's University, Canada; independent academic study, not funded or run by agent vendors
- **Strength Rating:** Moderate (N ≥ 200 with 456,535 PRs, independent of vendors, significant differences, but descriptive observational design)

**Watanabe et al. (Sep 18, 2025)**

On the Use of Agentic Coding: An Empirical Study of Pull Requests on GitHub

- **Primary Source URL (Single Version Used):** https://arxiv.org/html/2509.14745v1
- **Design & Setting:** Matched-pair observational study (matched by author, repository, and timeframe) in real OSS projects
- **Sample Size (N) & Population / Years:** "Among merged PRs, we observe that 54.947 37 % of APRs (261 PRs) are merged as-is with a single commit, as compared to 58.527 13 % (302 PRs) of HPRs" (out of "83.774 25 %" accepted APRs and "91.005 29 %" accepted HPRs in 2025)
- **Agents / Models Studied:** Claude Code
- **Funder, Vendor Status & Commercial Benefit:** Nara Institute of Science and Technology & Queen's University ("Major funding support from. Simons Foundation"); independent academic study, not funded or run by Anthropic
- **Strength Rating:** Strong (Matched within-repo, within-author design, N ≥ 200 with 261 merged APRs and 302 merged HPRs, independent of vendor, statistically significant merge rate difference)

**Horikawa et al. (Nov 6, 2025)**

Agentic Refactoring: An Empirical Study of AI Coding Agents

- **Primary Source URL (Single Version Used):** https://arxiv.org/html/2511.04824v2 (v1 submitted "6 Nov 2025")
- **Design & Setting:** Observational pre/post commit analysis in real OSS Java projects (RefactoringMiner + DesigniteJava)
- **Sample Size (N) & Population / Years:** "We identify 51 412 refactoring instances across 12 256 pull requests and 14 998 commits in Java generated by agentic coding tools" (filtered from "932,791 pull requests (PRs) created by five coding agents from over 61,000 repositories" in AIDev, 2025)
- **Agents / Models Studied:** OpenAI Codex, Claude Code, Cursor, Devin, GitHub Copilot
- **Funder, Vendor Status & Commercial Benefit:** NAIST & Queen's University; independent academic study, not funded or run by agent vendors
- **Strength Rating:** Moderate (N ≥ 200 with 14,998 commits, independent of vendors, significant structural changes, observational design)

### Studies Published / First Publicly Released in 2026 (Listed Separately)

**GitClear (Jan 2026 & Jun 2026)**

AI Coding Tools Attract Top Performers & The Maintainability Gap: AI Code Quality in 2026

- **Primary Source URL (Single Version Used):** https://www.gitclear.com/the_ai_code_quality_maintainability_gap and https://www.gitclear.com/recent_ai_developer_productivity_code_quality_research
- **Design & Setting:** Observational repository mining & within-developer pre/post AI cohort tracking in real projects
- **Sample Size (N) & Population / Years:** "623 million analyzed changes from 2023-2026, tracking eight quality signals as AI authorship reaches record volume" ("600M+ analyzed commits", compared against "2022" and "2023" baselines)
- **Agents / Models Studied:** Claude, GPT, Gemini, Copilot, Cursor, Codex, Augment
- **Funder, Vendor Status & Commercial Benefit:** Funded and run by GitClear (sells git-analytics and AI attribution scorecards; benefits commercially from findings of elevated AI churn and duplication)
- **Strength Rating:** Weak (Observational industry report lacking published econometric tables or p-values in report text; code-analysis vendor benefits)

**Ogenrwot & Businge (Jan 2026)**

How AI Coding Agents Modify Code: A Large-Scale Study of GitHub Pull Requests

- **Primary Source URL (Single Version Used):** https://arxiv.org/html/2601.17581 (and PDF https://arxiv.org/pdf/2601.17581)
- **Design & Setting:** Observational comparative study of merged PRs in real OSS projects
- **Sample Size (N) & Population / Years:** "After filtering, the analysis set contains 24,014 Agentic PRs (440,295 commits with valid patches) and 5,081 Human PRs (23,242 commits with valid patches)." Filtered from "932,791 Agentic PRs and 6,618 Human PRs across 116,211 repositories" ("retrieved November 1, 2025")
- **Agents / Models Studied:** GitHub Copilot, OpenAI Codex, Claude Code, Cursor, Devin
- **Funder, Vendor Status & Commercial Benefit:** University of Nevada Las Vegas; independent academic study, not funded or run by agent vendors
- **Strength Rating:** Moderate (N ≥ 200 with 24,014 Agentic PRs and 5,081 Human PRs, independent of vendors, significant "p ≤ 0.001", observational design without regression controls)

**Cynthia, Muttakin, & Roy (Jan 27, 2026)**

Beyond Bug Fixes: An Empirical Investigation of Post-Merge Code Quality Issues in Agent-Generated Pull Requests

- **Primary Source URL (Single Version Used):** https://arxiv.org/pdf/2601.20109
- **Design & Setting:** Differential before/after commit static analysis (SonarQube) in real OSS Python projects
- **Sample Size (N) & Population / Years:** "In this study, we analyzed 1,210 merged agentic bug-fix PRs from 206 Python repositories in the AIDev dataset (Li et al., 2025)." Table 1: "# of total fix-type agentic PRs 8,106", "# of merged PRs (Python repositories) 1,210", "# of OpenAI Codex PRs 949", "# of Copilot PRs 106", "# of Devin PRs 100", "# of Cursor PRs 40", "# of Claude Code PRs 15"
- **Agents / Models Studied:** OpenAI Codex, GitHub Copilot, Devin, Cursor, Claude Code
- **Funder, Vendor Status & Commercial Benefit:** University of Saskatchewan; "This research is supported in part by the Natural Sciences and Engineering Research Council of Canada (NSERC) Discovery Grants program, the Canada Foundation for Innovation’s John R. Evans Leaders Fund (CFI-JELF), and by the industry-stream NSERC CREATE in Software Analytics Research (SOAR)." Not funded or run by agent vendors
- **Strength Rating:** Moderate (N ≥ 200 with 1,210 PRs, independent public funding, differential before/after design with KLOC size normalization, but no human baseline and non-significant Kruskal-Wallis KLOC test)

**Zhong, Noei, Zou, & Adams (Mar 16, 2026)**

Human-AI Synergy in Agentic Code Review

- **Primary Source URL (Single Version Used):** https://arxiv.org/html/2603.15911v1
- **Design & Setting:** Observational review sequence modeling and pre/post suggestion adoption analysis in real OSS projects
- **Sample Size (N) & Population / Years:** Projects with ≥100 stars and ≥100 AI-reviewed PRs (2022–Nov 2025); "although AI agents generate more code suggestions (88,011 vs. 25,673), human reviewers achieve significantly higher adoption rates (56.5% vs. 16.6%)."
- **Agents / Models Studied:** GitHub Copilot, CodeRabbit, Claude Code, Greptile, Cursor, Gemini Code Assist
- **Funder, Vendor Status & Commercial Benefit:** Queen's University, Canada; independent academic study, not funded or run by agent vendors
- **Strength Rating:** Moderate (N ≥ 200 with 88,011 AI and 25,673 human code suggestions, independent of vendors, significant differences, observational design)

**Risse & Böhme (Mar 2026)**

SZZ-Agent & Simple-SZZ-Agent

- **Primary Source URL (Single Version Used):** https://arxiv.org/html/2603.29378v2
- **Design & Setting:** Experimental evaluation of agentic bug-introducing commit identification
- **Sample Size (N) & Population / Years:** "outperforming all previous approaches by at least 9 percentage points in F1-score on four popular datasets. We conduct five ablation studies to understand why it works."
- **Agents / Models Studied:** Claude Code (SZZ-Agent and Simple-SZZ-Agent) as BIC locator
- **Funder, Vendor Status & Commercial Benefit:** Academic researchers; not funded or run by Anthropic
- **Strength Rating:** Moderate (Methodological BIC-linking study rather than AI-authored defect rate study)

**Peralta et al. (Apr 13, 2026 MSR / May 21, 2026 arXiv)**

Why Are Agentic Pull Requests Merged or Rejected? An Empirical Study

- **Primary Source URL (Single Version Used):** https://arxiv.org/pdf/2605.22534
- **Design & Setting:** Stratified manual dual-annotator coding of PR interaction artifacts in real OSS projects
- **Sample Size (N) & Population / Years:** "To test this, we conducted a decision-oriented analysis of 11,048 closed Agentic Pull Requests, refined to 9,799 human-reviewed PRs, and manually inspected 717 representative cases to recover decision rationale from interaction artifacts" ("353 rejected and 364 merged" in "at least 500 stars" repos)
- **Agents / Models Studied:** Claude Code, GitHub Copilot, Cursor, Devin, OpenAI Codex
- **Funder, Vendor Status & Commercial Benefit:** Waseda U., U. of Osaka, Ritsumeikan U., Kyushu U., NAIST (Japan); independent academic study, not funded or run by agent vendors
- **Strength Rating:** Moderate (N ≥ 200 with 717 manually inspected and 9,799 refined PRs, independent of vendors, high inter-rater agreement, descriptive observational design without human baseline)

**Abujadallah, Arabat, & Sayagh (Apr 13, 2026 MSR / Jun 11, 2026 arXiv)**

Understanding the Rejection of Fixes Generated by Agentic Pull Requests

- **Primary Source URL (Single Version Used):** https://arxiv.org/pdf/2606.13468
- **Design & Setting:** Mixed-methods qualitative/quantitative study of rejected agentic bug fixes in real OSS projects
- **Sample Size (N) & Population / Years:** "The AIDev dataset features a total of 3,225 fix pull requests contributed by the four agents, out of which 1,497 were rejected fixes, forming 46.41% of the fixes." "This results in 1,497 rejected AI-agentic fixes, from which we select a representative random sample (confidence level = 95% and margin of error = 5%) of 306 pull requests to study."
- **Agents / Models Studied:** GitHub Copilot, Devin, Cursor, Claude Code
- **Funder, Vendor Status & Commercial Benefit:** École de Technologie Supérieure (Canada); independent academic study, not funded or run by agent vendors
- **Strength Rating:** Moderate (N ≥ 200 with 306 sampled / 3,225 total PRs, independent of vendors, observational design without human baseline)

**Patel et al. (Jun 19, 2026 arXiv / Oct 24, 2026 EMNLP)**

Is Agent Code Less Maintainable Than Human Code?

- **Primary Source URL (Single Version Used):** https://aclanthology.org/2026.emnlp-main.2528.pdf
- **Design & Setting:** Controlled two-step experimental benchmark (CodeThread: HA vs. AA PR chains) and logistic regression
- **Sample Size (N) & Population / Years:** "Across all four models and benchmarks, there are 454 discordant instances. 64.3% of these are HA wins (HA passes while AA fails), while 35.7% are AA wins (AA passes while HA fails). After excluding instances with incomplete features, our analysis includes 405 instances (64.7% HA wins, 35.3% AA wins)."
- **Agents / Models Studied:** Claude 4.5 Sonnet, GPT-5, GLM 4.7, MiniMax M2.5 (in SWE-Agent; judged by DeepSeek-V4 Pro & Kimi K2.6)
- **Funder, Vendor Status & Commercial Benefit:** NYU & CMU; "This work was supported by NSF IIS-2340345, NSF CAREER Award 2145542, Coefficient Giving (formerly Open Philanthropy), and in part by the NYU IT High Performance Computing resources, services, and staff expertise." Not funded or run by model vendors
- **Strength Rating:** Strong (Controlled experimental design isolating PR1 authorship, N ≥ 200 with 454 discordant instances, independent funding, significant "p = 0.007")

**He et al. (Jul 2, 2026)**

AI Writes Faster Than Humans Can Review: A Longitudinal Study of an Enterprise "2x" Mandate

- **Primary Source URL (Single Version Used):** https://arxiv.org/pdf/2607.01904 (v1 submitted "2 Jul 2026")
- **Design & Setting:** Quasi-experimental staggered Difference-in-Differences with developer & month fixed effects in real enterprise production
- **Sample Size (N) & Population / Years:** "802" developers and "196,212" pull requests ("564 developers, of whom 451 adopt an AI tool and 113 never" in the 3+ active-month estimation panel; "30.2% of them carrying the created-by-ai label"), Jan 2024–Apr 2026
- **Agents / Models Studied:** Cursor and Claude Code (including Opus 4.5 and Opus 4.6)
- **Funder, Vendor Status & Commercial Benefit:** CMU & Stanford University; independent academic researchers granted telemetry access by anonymized enterprise, not funded or run by AI tool vendors
- **Strength Rating:** Strong (Credible staggered DiD quasi-experimental design with developer and month fixed effects, N ≥ 200 with 802 developers and 196,212 PRs, independent of vendors, significant results)

**Xia & Miller (Jul 10, 2026)**

Do These Violent Delights Have Violent Ends? Measuring the Post-Merge Fate of Agentic Code

- **Primary Source URL (Single Version Used):** https://arxiv.org/html/2607.09902v1 and companion portal https://post-merge-reality.github.io/
- **Design & Setting:** Longitudinal survival & competing-risks study (Cox PH, Fine-Gray, Poisson GLMM, lagged panel) in real OSS projects
- **Sample Size (N) & Population / Years:** "Repositories. 182. Commits. 332,241. Agentic commit share. 9.2% Tracked line survival. 65.8%", "30K+ agentic commits", "121M+ lifecycle lines tracked", "143K+ security & dependency findings", "We conduct our longitudinal analysis over an observation window from May 1st 2025 to May 31st 2026."
- **Agents / Models Studied:** Autonomous coding agents in open-source GitHub repositories
- **Funder, Vendor Status & Commercial Benefit:** UIUC & George Washington University; independent academic study, not funded or run by agent vendors
- **Strength Rating:** Strong (Longitudinal survival/competing-risks & lagged panel design with repo clustering/random intercepts, N ≥ 200 with 332,241 commits, independent of vendors, significant results)

**Kraishan (Sep 12, 2026)**

Not All Agents Are Equal: Code Quality and Post-Merge Maintenance Across Five Autonomous Coding Agents in the Wild

- **Primary Source URL (Single Version Used):** https://arxiv.org/pdf/2609.17598
- **Design & Setting:** Matched-repository observational field study with size normalization & size-bucket stratification in real OSS projects
- **Sample Size (N) & Population / Years:** "This paper studies 37,623 provenance-labeled pull requests (PRs) from five commercial agents (OpenAI Codex, Devin, GitHub Copilot, Cursor, and Claude Code)" ("33,596" agent + "4,027" human across "2,807" repos, "810" shared repos; "The maintenance analysis covers 26,283 merged PRs with a full 90-day window"; "8,933 PRs and 1,348,822 added lines" static analysis), Dec 2024–Jul 2025
- **Agents / Models Studied:** OpenAI Codex, Devin, GitHub Copilot, Cursor, Claude Code
- **Funder, Vendor Status & Commercial Benefit:** Texas Tech University; independent academic researcher, not funded or run by agent vendors
- **Strength Rating:** Strong (Matched within-repository, same-window comparison with line normalization & size-stratified checks, N ≥ 200 with 37,623 PRs, independent of vendors, BH-adjusted significant results)

**Takerngsaksiri, Duong, & Barnett (Sep 22, 2026)**

Who Finishes the Job? A Study of Follow-Up Fixes and Commit Authorship on AI Coding Agent Pull Requests

- **Primary Source URL (Single Version Used):** https://arxiv.org/pdf/2609.26847 (v1 submitted "22 Sep 2026")
- **Design & Setting:** Same-repository, shared-window cohort comparison & conditional logistic regression in real OSS projects
- **Sample Size (N) & Population / Years:** "In this paper, we follow 6,774 merged agent PRs across five AI coding agents" across "891" repositories ("4,505" full 30d window; "2,012" shared window) vs. "5,044" human PRs ("4,063" shared window) in ≥500-star repos (2025 data)
- **Agents / Models Studied:** OpenAI Codex, Devin, GitHub Copilot, Cursor, Claude Code (plus Claude Opus 4.8 LLM judge)
- **Funder, Vendor Status & Commercial Benefit:** Deakin University (Applied AI Initiatives); "The review and acquisition of funding was done by Scott Barnett." Independent of agent vendors
- **Strength Rating:** Strong (Same-repository, shared-window cohort design with within-repo conditional logistic regression controlling for size/files, N ≥ 200 with 6,774 agent and 5,044 human PRs, independent of vendors, significant results)

**Qi et al. (Sep 29, 2026)**

Merged, Not Measured: An Empirical Study of Performance Issues Fixed by Coding Agents

- **Primary Source URL (Single Version Used):** https://arxiv.org/pdf/2609.37985
- **Design & Setting:** Mixed-methods repository mining (matched within-repo regression) & experimental re-execution in real OSS projects
- **Sample Size (N) & Population / Years:** "From the 71,677 agent PRs of AIDev v4, a text filter and codebook coding by language models and by the authors select 1,262 performance issues fixed by six agents in 582 repositories." "Of 30 re-executed merged fixes" and "23 re-executed rejected claims"
- **Agents / Models Studied:** GitHub Copilot, OpenAI Codex, Devin, Cursor, Claude Code, Google Jules
- **Funder, Vendor Status & Commercial Benefit:** U. of Arizona, Wuhan U., CAS, CSU Long Beach, RIT ("The authors declare no conflict of interest."). Independent of agent vendors
- **Strength Rating:** Strong (Within-repository regression holding author association, size, and repo fixed + experimental benchmark re-execution, N ≥ 200 with 1,262 PRs, independent of vendors, significant results)

**Hill (Oct 5, 2026)**

Specification Artifacts in Open-Source Pull Request Workflows Do Not Reduce Defects

- **Primary Source URL (Single Version Used):** https://drops.dagstuhl.de/entities/document/10.4230/LIPIcs.ESEM.2026.84
- **Design & Setting:** Quasi-experimental within-author fixed effects & propensity score matching on JIT risk profiles in real OSS projects
- **Sample Size (N) & Population / Years:** "We test five hypotheses derived from SDD vendor claims against 88,052 pull requests across 119 open-source repositories." "We score 25,209 artifacts on the same quality dimensions SDD tools prescribe"
- **Agents / Models Studied:** AI-tagged PRs vs. non-AI repositories in open-source GitHub workflows
- **Funder, Vendor Status & Commercial Benefit:** Brenn Hill (independent researcher); not funded or run by SDD or AI coding tool vendors
- **Strength Rating:** Moderate (Credible within-author fixed effects and propensity score matching design, N ≥ 200 with 88,052 PRs, independent of vendors, but primary matched defect/rework results are null)

**De Michele & Tantithamthavorn (Oct 19, 2026)**

Documentation Drift in AI-Generated Pull Requests

- **Primary Source URL (Single Version Used):** https://arxiv.org/pdf/2610.27381
- **Design & Setting:** Exposure-controlled file-level cohort study with repo fixed-effects and clustered logistic regression in real OSS projects
- **Sample Size (N) & Population / Years:** "We present the first large-scale study of documentation co- change in AI-generated pull requests. Across 29,669 PRs from 2,585 repositories, 63.2% modify code without co-updating documentation." (19,881 merged PRs across 1,513 repos with 177,743 code-file changes and 4,526 bug-fix PRs, Dec 24, 2024–Aug 4, 2025)
- **Agents / Models Studied:** Claude Code, Cursor, Devin, GitHub Copilot, OpenAI Codex
- **Funder, Vendor Status & Commercial Benefit:** Monash University, Australia; independent academic study, not funded or run by agent vendors
- **Strength Rating:** Strong (Exposure-controlled file-level design with line-change binning, repo clustering, and repo fixed effects, N ≥ 200 with 29,669 PRs, independent of vendors, significant results)

**Patel, Liao, Henderson, He, & Chen (Oct 31, 2026)**

Do Coding Agents Catch Their Own Bugs? (They Don't.)

- **Primary Source URL (Single Version Used):** https://arxiv.org/pdf/2611.01181
- **Design & Setting:** Controlled experimental benchmark (Foresight-SWE) constructed from real PR1 to PR2 defect chains with prompt/review ablations
- **Sample Size (N) & Population / Years:** "Among the 212 instances, 124 are classified as major, 83 as minor, and 5 as critical" (filtered from "The initial pool identified by this process had 11,609 candidates across 35 repositories and four programming languages"; SZZ tested on "Our dataset contains 376 instances across 46 repositories and 4 programming languages, representing 2.8% of all mined instances")
- **Agents / Models Studied:** 11 models (including Qwen3.8 Flash Next, DeepSeek-V4 Flash, GPT-5.6 Sol, Claude Sonnet 5, Claude Opus 5) in Codex & Claude Code harnesses
- **Funder, Vendor Status & Commercial Benefit:** NYU, Princeton University, & Stanford University; independent academic researchers, not funded or run by model/agent vendors
- **Strength Rating:** Strong (Controlled experimental design with held-out ground-truth defect tests and intervention ablations, N ≥ 200 with 212 instances across 11 models, independent of vendors, large consistent effects)

## Question (1): Post-Merge Defect, Corrective Fix, Revert, and Incident Rates and Time Windows

Every empirical rate below is reported separately by study, stating its unit, time window, setting (real projects/production vs. constructed benchmark/experiment), and human baseline from the same study and repositories.

### Post-Merge Corrective Fix Rates

Takerngsaksiri, Duong, and Barnett (2026) (https://arxiv.org/pdf/2609.26847) — Setting: Real open-source projects on GitHub (AIDev-pop, ≥500 stars). Unit: Per merged pull request. Time Window: 30 days after merge (with early accumulation noted at 1 week).

Full Agent Cohort Rates (No Human Baseline for Uncensored Full Agent Window): Across the full agent cohort with a complete 30-day follow-up window, "22.9% of merged agent PRs are followed by a candidate fix and 4.5% by a verified fix within 30 days", and "Specifically, 203 of the 4,505 PRs carry a verified fix, including 189 judge- verified and 14 human-verified consensus on the gold pairs." Table 1 prints the candidate, verified, and precision-adjusted rates as "22.9. 4.5. 4.1 (3.7–4.3)." Regarding timing within that 30-day window, "In the same repositories and the same observation window, agent merges are fixed at 1.41 times the human odds (candidate) and 1.62 times (verified), and the fixes arrive early: half of the 30-day incidence accumulates within the first week."

Shared-Window Rates (With Contemporaneous Human Baseline in the Same Repositories): When restricted to the shared observation window ("Table 2 (RQ1) The cross-cohort comparison on the shared observation window (both co- horts cut at June 28, 2025)"), "Agent merges attract verified fixes at 1.62 times the human odds. In the shared observation window, 3.68 % of agent merges (74 of 2,012) attract a verified fix against 2.34% of human merges (95 of 4,063)."

De Michele and Tantithamthavorn (2026) (https://arxiv.org/pdf/2610.27381) — Setting: Real open-source projects on GitHub (AIDev dataset). Units: Per merged pull request (Table II) and per individual changed code file (Table III). Time Windows: "within 30-, 60-, and 90-day windows" post-merge. Human Baseline: None ("Lacking a human baseline, we do not claim this rate is specific to agents" and "The human PR data lacks file-level detail, precluding a human baseline for the 63.2% rate").

PR-Level Subsequent Same-File Fix Rates (30-Day Window): "Table II shows that, at the PR level, documented (co-changed) PRs are surprisingly followed by 79% more file-attributed fixes within a 30-day window (mean 3.78 vs. 2.11, p < 0.001; 60% vs. 40% followed by at least one such fix)." Table II (Subsequent Same-File Fixes per PR (30-Day File-Level Attribution)) also reports "Median fixes 1.0 | 0.0", "Files changed 24.83 | 6.43 | +286%", "Code files 16.34 | 4.17 | +292%", and "Fixes / file 0.85 | 1.06 | -20%" for Co-changed vs. Drifted PRs.

File-Level Subsequent Same-File Fix Rates (30-, 60-, and 90-Day Windows): Moving the unit of analysis to individual changed code files, "RQ2) Is drift associated with merge time or with subsequent same-file fixes? Yes. Undocumented files are followed by a same-file fix 8.6–11.7% (relative) more often than documented ones across 30–90 day windows, and documented changes merge faster despite being larger." Specifically, in Table III and Figure 4 ("at 90 (relative; 1.2–1.7 percentage points; Table III)" and "16.5%. +11.3%. 90 days. 14.9%. 16.6%. +11.7%."), the file-level probability of a subsequent same-file fix is 14.1% (Documented) vs. 15.3% (Drifted, +8.6% relative excess, 1.2 percentage points) at 30 days; "14.8%" vs. "16.5%" ("+11.3%" relative excess, 1.7 percentage points) at 60 days; and "14.9%" vs. "16.6%" ("+11.7%" relative excess, 1.7 percentage points) at 90 days. Furthermore, "The gap is not an artefact of a few large files: within every per-file line-change bin below 50 lines (covering the large majority of changes) drifted files are followed by a fix more often (e.g. 15.6% vs. 11.9% for 1–5 line changes)."

Xia and Miller (2026) (https://arxiv.org/html/2607.09902v1, https://arxiv.org/abs/2607.09902, and https://post-merge-reality.github.io/) — Setting: Real open-source projects on GitHub ("We study 182 repositories with sustained agentic contributions, tracking what happens to agentic and human contributions over time."). Unit: Per tracked source-code line ("121M+ lifecycle lines tracked" across "Commits. 332,241." with "Agentic commit share. 9.2%" and "30K+ agentic commits"). Time Window: 1-year longitudinal observation window ("We conduct our longitudinal analysis over an observation window from May 1st 2025 to May 31st 2026"), with cumulative incidence function (CIF) curves evaluated at "Dots represent time points of 10/30/90/180 days since merge." Human Baseline: Human-authored lines in the same 182 repositories.

Corrective Maintenance & Line Survival Rates: Across the 1-year window, overall "Tracked line survival. 65.8%" is reported on the project portal. For RQ1a ("Does agentic code require more maintenance? (RQ1a)"), "Our results indicate that agentic code does not carry a uniformly higher overall maintenance burden." However, for RQ1b ("Does agentic code require different types of maintenance? (RQ1b)"), "We find that the composition of maintenance does differ significantly" and "The Fine-Gray models confirm this difference appears in risk as well: agentic lines have a significantly higher risk of experiencing corrective maintenance and lower risk of management maintenance (cf. Table IV)." Specifically, the companion portal reports "46% higher corrective maintenance rates than human contributions", and for terminated lines ("Line-Level Termination Maintenance Class Proportion"), the breakdown is "Agentic Corrective 16% Adaptive 16% Perfective 34% Preventive 31% Human Adaptive 18% Perfective 38% Preventive 27%".

He, Agarwal, Denisov-Blanch, Azaletskiy, Koyejo, and Vasilescu (2026) (https://arxiv.org/pdf/2607.01904) — Setting: Real enterprise production repositories ("802" developers, "196,212" PRs). Unit: Per pull request / developer-month panel. Time Window: January 2024 to April 2026. Human Baseline: Pre-adoption developer baseline and non-AI PRs in the same enterprise.

Post-Merge Fix Rate: "Revert rates and postmerge fixes stayed flat, so the merged-PR count that defined success recorded the speedup, but not this shift in who reviews the code."

### Post-Merge Revert Rates

Kraishan (2026) (https://arxiv.org/pdf/2609.17598) — Setting: Real open-source projects on GitHub (AIDev dataset, >100 stars, "810" shared repositories). Unit: Per merged pull request ("The maintenance analysis covers 26,283 merged PRs with a full 90-day window.") and per changed line for post-merge churn ("For merged PR i with C_i changed lines and F_i follow-up commits on its most-changed file within 90 days, churn is c_i = 100 F_i / C_i."). Time Window: "within 90 days of merge". Human Baseline: "Table 2: Revert outcomes within 90 days of merge, each agent vs. the human baseline (11.5%). OR < 1 means the agent's PRs were reverted less often. p values are BH-adjusted."

All Reported 90-Day PR Revert Rates by Agent vs. Human Baseline:

OpenAI Codex & Devin: "Codex-authored PRs were reverted about half as often as human PRs (6.1% vs. 11.5%, odds ratio 0.50), while Devin PRs were reverted more often (14.5%, odds ratio 1.31)."

GitHub Copilot, Cursor, & Claude Code: Table 2 prints "12.5%. 1.10 [0.93, 1.31] .457. Cursor. 946. 11.4%. 1.00 [0.79, 1.25]. 1.00. Claude Code. 267. 10.5%. 0.90 [0.60, 1.36] .878", and the text summarizes: "Codex PRs were reverted at about half the human rate, Devin PRs at about 1.3 times it, and the other three agents were statistically indistinguishable from humans."

He et al. (2026) (https://arxiv.org/pdf/2607.01904) — Setting: Real enterprise production use ("802" developers, "196,212" PRs). Unit: Per merged PR / monthly rate. Human Baseline: Pre-adoption and non-AI PRs in the same company.

Revert Rate: "Adoption also restructured code review around automation: per-reviewer load roughly doubled and automated review overtook human review, while merge and revert rates held steady."

GitClear (2024, 2025, 2026) (https://www.gitclear.com/coding_on_copilot_data_shows_ais_downward_pressure_on_code_quality, https://www.gitclear.com/the_ai_code_quality_maintainability_gap, https://www.gitclear.com/recent_ai_developer_productivity_code_quality_research) — Setting: Real commercial and open-source repositories. Unit: Per authored line of code. Time Window: "less than two weeks after being authored". Human Baseline: Pre-AI 2021/2022 baseline or non-AI user cohort.

2024 Report Rate: "Code churn -- the percentage of lines that are reverted or updated less than two weeks after being authored -- is projected to double in 2024 compared to its 2021, pre-AI baseline."

January 2026 Report Rate: "Heavy AI users are generating 4-10x more durable code than non-AI users. Those same users also generated 9x more code churn than non-AI users."

June 2026 Report Rate: Across "623 million analyzed changes from 2023-2026, tracking eight quality signals as AI authorship reaches record volume", "Concurrently, we observe a concerning rise in within-commit copy/paste (+41%), code block duplication (+81%), error-masking constructs (+47%), and two-week code churn (+15%)."

### Post-Merge Defect and Bug Introduction Rates

Cynthia, Muttakin, and Roy (2026) (https://arxiv.org/pdf/2601.20109) — Setting: Real open-source Python projects ("1,210 merged agent-generated bug-fix PRs" across "206 Python repositories" in AIDev). Unit: Per merged PR and per thousand lines of modified code ("density as issues per thousand lines of code (KLOC)"). Time Window: Immediately upon merge ("To measure the code quality issues introduced by each PR, we use SonarQube [19] on the 1,210 PRs from our dataset and perform a differential analysis that contrasts the repository state before and after the PR is merged."). Human Baseline: None exists in this study.

Per-Agent Share of Merged PRs Introducing Post-Merge Quality Issues (Table 2: Statistical Analysis of Issues by AI Coding Agent):

Claude Code: "Claude | 53.3% (8/15) | 69 | 4.6 | 1.0 | 9.6 | 35 | 8.9" (Agent | % w/ Issues | Total Issues | Mean | Median | Std. Dev | Max | Total Debt (Hr)).

GitHub Copilot: "Copilot | 20.8% (22/106) | 235 | 2.2 | 0.0 | 10.1 | 94 | 45.8".

Cursor: "Cursor | 22.5% (9/40) | 331 | 8.3 | 0.0 | 38.2 | 233 | 39.5".

Devin: "Devin | 26.0% (26/100) | 99 | 1.0 | 0.0 | 2.8 | 22 | 9.9".

OpenAI Codex: "Codex | 13.2% (125/949) | 456 | 0.5 | 0.00 | 2.6 | 30 | 41.2".

Breakdown by Defect Type and Severity (Table 3: Distribution of Issues by Type, Severity, and Agent):

Bugs: "BLOCKER | 16 | 4 | 0 | 1 | 20 | 41" and "MAJOR | 1 | 0 | 0 | 2 | 4 | 7", with "Total | 17 | 4 | 0 | 3 | 24 | 48" across Claude Code | Copilot | Cursor | Devin | OpenAI Codex | Total.

Code Smells: "BLOCKER | 0 | 0 | 2 | 0 | 1 | 3", "CRITICAL | 28 | 166 | 129 | 45 | 162 | 530", "INFO | 2 | 16 | 8 | 3 | 66 | 95", "MAJOR | 12 | 31 | 124 | 10 | 98 | 275", "MINOR | 3 | 7 | 66 | 21 | 59 | 156", and "Total | 45 | 220 | 329 | 79 | 386 | 1059".

Security Hotspots & Vulnerabilities: "HIGH | 1 | 0 | 1 | 0 | 5 | 7", "LOW | 6 | 10 | 0 | 17 | 26 | 59", "MEDIUM | 0 | 1 | 1 | 0 | 15 | 17", and "Total | 7 | 11 | 2 | 17 | 46 | 83", while "No Vulnerability issues are detected, and Duplicate LOC remains below 3% across all agents."

Patel, Liao, Henderson, He, and Chen (Oct 2026) (https://arxiv.org/pdf/2611.01181) — Setting: Constructed executable benchmark (Foresight-SWE) built from "212 instances" of real-world PR1 to PR2 defect chains across "35 repositories and four programming languages" (motivated by Django's Trac tracker where "Django's issue tracker 1. shows 4,225 tickets opened between August 2021 and August 2026, of which 1,988 (47.05%) were classified as bugs. Of these, 947 were resolved as fixed, amounting to roughly one fixed bug every other day."). Unit: Per PR1 task implementation instance. Time Window: Immediate evaluation against held-out tests from the subsequent bug-fixing PR2. Human Baseline: All 212 instances are historical PRs where the original human developer's PR1 introduced the defect that PR2 later repaired.

Latent Defect Avoidance vs. Introduction Rate: "Across eleven models, agents achieve an average resolve rate of 60.68%, but an average FRR of only 14.84%. Their average anticipation score is 26.39%, indicating that agents often capture only part of the behavior required to avoid the later defect." (Also rounded in prose as "Across the 11 models, the average resolve rate is 60.7%, while the average FRR is only 14.8% (Table 1)." and "However, the best-performing frontier model achieves an FRR of only 24.53%.") Among instances where the average model resolves the stated PR1 task ("60.68%"), it still introduces the latent PR2 defect on 45.84% of all benchmark instances (calculated: 60.68% − 14.84%).

Qi et al. (2026) (https://arxiv.org/pdf/2609.37985) — Setting: Experimental re-execution of "30" real-world merged agent performance-fix PRs containing test modifications (selected from "1,262 performance issues fixed by six agents in 582 repositories"). Unit: Per merged performance-fix PR. Time Window: Post-merge state re-executed in isolated benchmark harnesses. Human Baseline: None for the 30-PR re-execution experiment.

Post-Merge Regressions and Behavioral Defects: "Of 30 re-executed merged fixes, 18 met our delivery criterion, 3 improved below the claim, 9 showed no significant gain or regressed, and 14 change behavior on untested inputs." Thus, 30.0% (calculated: 9 / 30) of re-executed merged agent performance fixes showed no significant gain or regressed, and 46.7% (calculated: 14 / 30) altered software behavior on untested inputs.

Kraishan (2026) (https://arxiv.org/pdf/2609.17598) — Setting: Real open-source projects on GitHub ("We analyze the three most common languages in the corpus, namely Python, JavaScript, and TypeScript, which yields 8,933 PRs and 1,348,822 added lines (Table 1, Anal.)."). Unit: Per analyzed PR and per 100 added lines. Time Window: At merge (diff analysis of added lines). Human Baseline: "1,225" analyzed human PRs in the same repositories.

Security Defect-Prone Pattern Rates: Pooled agent PRs have lower security-smell prevalence than human PRs ("odds ratio 0.63 , 95% CI [ 0.47 , 0.85 ]"), but rates vary across agents: "Fig. 2 breaks the rate out by group. Cursor (1.6%) and Codex (2.5%) are the cleanest; Claude Code is the outlier at 9.5%, roughly twice the human rate; we return to this point in RQ4 and Section 5." For specific CWE classes, "Two classes are under-represented in agent code after correction: hardcoded credentials (CWE-798; 0.9% of agent PRs vs. 2.2% of human PRs; OR 0.39 [0.25, 0.62], p < .001) and eval/exec injection (CWE-95; 0.2% vs. 0.8%; OR 0.25 [0.11, 0.56], p = .006). No class is over-represented in the pooled agent code; the classes that lean that way (weak crypto, XSS) do not survive correction and rest on small counts. The per-agent view again shows heterogeneity: Claude Code carries the highest rate of hardcoded-credential smells (3.3% of its analyzed PRs, above the human 2.2%), while Codex (0.5%) and Cursor (0.5%) carry the lowest, a fourfold spread between products on the same weakness class."

Uplevel (2024) (https://uplevelteam.com/blog/ai-for-developer-productivity) — Setting: Real enterprise projects ("nearly 800 developers"). Unit: Per developer cohort over the study period. Human Baseline: Developers without GitHub Copilot access in the same study.

Bug Rate Increase: "The group using Copilot introduced 41% more bugs, suggesting copilot might affect code quality, given it didn't affect PR throughput."

### Post-Merge Production Incident Rates: Not Found & Closest Proxies

Direct empirical evidence measuring the share of AI-written pull requests or commits that cause a post-merge production incident or outage (traced from incident management systems such as PagerDuty or Jira SEV tickets back to the specific AI-authored commit/PR) was not found in primary sources from 2022–2026. The closest empirical proxies in primary sources are:

Proxy — Post-Merge 90-Day PR Reverts (Kraishan 2026, https://arxiv.org/pdf/2609.17598, and He et al. 2026, https://arxiv.org/pdf/2607.01904): Treating a full post-merge revert as a proxy for a breaking production or integration failure, Kraishan (2026) finds 90-day revert rates of "6.1%" for OpenAI Codex, "10.5%" for Claude Code, "11.4%" for Cursor, "12.5%" for GitHub Copilot, and "14.5%" for Devin against "11.5%" for humans, while He et al. (2026) find enterprise "merge and revert rates held steady".

Proxy — Newly Introduced BLOCKER Bugs and High-Severity (ERROR) Static Security Findings (Cynthia et al. 2026, https://arxiv.org/pdf/2601.20109, and Xia & Miller 2026, https://arxiv.org/html/2607.09902v1): Cynthia et al. (2026) find "41" newly introduced BLOCKER-severity functional bugs across "1,210" merged Python bug-fix PRs, and Xia and Miller (2026) find that "Agentic contributions introduce Semgrep security-related findings at 1.14 times and high-severity findings (ERROR) at 1.51 times the human per-source-line rate (cf. Figure 7(a) and Table V)."

Proxy — Critical and Major Latent Defects in Foresight-SWE (Patel et al. Oct 2026, https://arxiv.org/pdf/2611.01181): Among "212 instances" of real-world latent defects introduced by PR1 and fixed by PR2, "Major defects silently produce incorrect behavior for majority of users. Minor defects are explicit, narrowly triggered, low reach, easily worked around, or cosmetic. We use LLM-as-a-judge to annotate each instance. Among the 212 instances, 124 are classified as major, 83 as minor, and 5 as critical", and across 11 models the average Foresight Resolve Rate is only "14.84%".

## Question (2): Comparison with Human-Written Changes and Controls for Size, Type, and Repository

Whether AI-written changes exhibit higher or lower post-merge rework than human-written changes depends heavily on whether the comparison controls for repository, change size, and task type. Across the literature, raw PR-level comparisons are strongly confounded by exposure surface—the number of files or lines touched by a PR.

### Takerngsaksiri, Duong, and Barnett (2026) (https://arxiv.org/pdf/2609.26847)

In the shared observation window ("both co- horts cut at June 28, 2025"), "In the shared observation window, 3.68 % of agent merges (74 of 2,012) attract a verified fix against 2.34% of human merges (95 of 4,063)", representing "1.41 times the human odds (candidate) and 1.62 times (verified)".

Repository Control: Controlled by sampling human PRs from the exact same AIDev-pop (≥500-star) repositories over the same calendar window ("We conduct an empirical study on the authorship of follow-up fixes of merged agent PRs at scale, evaluating against a human baseline in the same repositories over the same period of time.") and fitting a within-repository conditional logistic regression with repository fixed effects.

Change Size Control: In RQ4 (Section 4.4.1), the within-repository conditional logistic regression explicitly controls for log-transformed PR size (sri) and changed files (fri): logit (=1)=+log⁡10(1+)+log⁡10(1+)logit P(Yri=1)=αr+βlog10(1+sri)+γlog10(1+fri).   Task Type Control: Candidate follow-up PRs Q are filtered to fix task types via Conventional Commit tags, while index merges P span all merged task types.

### Kraishan (2026) (https://arxiv.org/pdf/2609.17598)

On 90-day reverts, "Codex-authored PRs were reverted about half as often as human PRs (6.1% vs. 11.5%, odds ratio 0.50), while Devin PRs were reverted more often (14.5%, odds ratio 1.31)", with Copilot ("12.5%"), Cursor ("11.4%"), and Claude Code ("10.5%") statistically indistinguishable from humans ("11.5%"). On raw 90-day follow-up commits to the most-changed file, "On raw follow-up commits, Copilot- touched files see the least subsequent activity of any group, humans included (δ = -. 20 vs. humans, small, p<. 001); Cursor and Claude Code are also below the human level (both negligible), and Codex slightly above it (δ = +. 03, p = . 020)." When normalized by PR changed lines (=100/ci=100Fi/Ci), "Normalizing by PR size (2) sharpens the ranking: Claude Code shows the lowest churn per changed line of any group (δ = -. 33 vs. humans, medium, p<. 001; median ci = 0.5 vs." human baseline) and "Reading the churn and revert results together: none of the five agents imposes a measurably higher per-line maintenance burden than human contributors in the same repositories, and two of them differ from humans in opposite directions on the most severe outcome."

Repository Control: Controlled by constructing a matched human baseline from the exact same "810" shared repositories during the same December 2024–July 2025 activity window.

Change Size Control: Table 1 (Corpus composition) documents large PR size differences across groups: "OpenAI Codex | 21,799 | 18,004 | 17,761 | 4,570 | 63", "Devin | 4,827 | 2,595 | 2,186 | 1,224 | 61", "GitHub Copilot | 4,970 | 2,139 | 3,459 | 1,102 | 76", "Cursor | 1,541 | 1,005 | 946 | 571 | 96", "Claude Code | 459 | 271 | 456 | 241 | 495", and "Human | 4,027 | 3,076 | 3,038 | 1,225 | 52" (where the last column Med. is median changed lines). Kraishan controls for change size by normalizing smell densities per 100 added lines (=100/,=100/si=100Si/Li,mi=100Mi/Li), normalizing post-merge churn per 100 changed lines (=100/ci=100Fi/Ci), excluding auto-generated diffs ("Diffs above 5,000 added lines are excluded as auto-generated"), and running a size-stratified sensitivity check ("A size-stratified sensitivity check found the pooled agent–human difference in security density concentrated in the largest PRs (XL bucket, δ = -. 08, p = . 025), with no difference in the four smaller buckets.").

Task Type Control: Not stratified by task type in the primary revert/churn tables.

### Xia and Miller (2026) (https://arxiv.org/html/2607.09902v1 and https://post-merge-reality.github.io/)

Overall post-merge line survival does not uniformly differ between agentic and human code ("Our results indicate that agentic code does not carry a uniformly higher overall maintenance burden"), but competing-risks survival analysis shows agentic lines experience "46% higher corrective maintenance rates than human contributions", and static analysis shows "Agentic contributions introduce Semgrep security-related findings at 1.14 times and high-severity findings (ERROR) at 1.51 times the human per-source-line rate (cf. Figure 7(a) and Table V)."

Repository Control: Controlled by tracking agentic and human commits within the same "182" repositories and accounting for within-repository correlation: "Within-repository correlation additionally threatens the independence-of-observations assumption. We address this by clustering standard errors by repository in the survival models, applying the Rao-Scott correction in the chi-square tests, and including the random intercept in the GLMMs."

Change Size Control: Controlled by tracking survival at the individual source-code line level ("121M+ lifecycle lines tracked") and normalizing Semgrep findings "per-source-line".

Task Type Control: Commits are classified into "12 maintenance operational intents" and 5 high-level maintenance classes (Corrective, Adaptive, Perfective, Preventive, Management).

### De Michele and Tantithamthavorn (2026) (https://arxiv.org/pdf/2610.27381)

Although this study compares undocumented (drifted) vs. documented (co-changed) AI PRs rather than AI vs. human PRs, it provides a direct demonstration of why raw PR-level rework comparisons mislead when size exposure is not controlled: "Table II shows that, at the PR level, documented (co-changed) PRs are surprisingly followed by 79% more file-attributed fixes within a 30-day window (mean 3.78 vs. 2.11, p < 0.001 ; 60% vs. 40% followed by at least one such fix). But co-changed PRs are also 3.9 × larger (24.83 vs. 6.43 files, p < 0.0001 ), with 66% of the size gap in code files (16.34 vs. 4.17), and a larger PR simply offers more files for later fixes to attach to. The gap therefore largely reflects exposure to change size rather than documentation; and, as we now show, it inverts once exposure is removed." Once the unit of analysis is moved to the individual changed code file ("holding exposure fixed at one file") and binned by per-file line changes below 50 lines, "At this granularity the signal reverses: an undocumented (drifted) code file is followed by a same-file fix more often than a documented one, by 8.6% at 30 days, 11.3% at 60, and 11.7% at 90 (relative; 1.2–1.7 percentage points; Table III)."

### He et al. (2026) (https://arxiv.org/pdf/2607.01904)

Using staggered difference-in-differences ("making each developer their own control, comparing their monthly output after they start using AI to their output in" pre-adoption months) across "802" developers ("564 developers, of whom 451 adopt an AI tool and 113 never" in the 3+ active-month estimation panel), the authors find a "1.5× gain for a given developer, robust to absorbing every organization- wide monthly shock and reaching 2× by nine months on tool" while "Revert rates and postmerge fixes stayed flat".

### Patel et al. (EMNLP 2026) (https://aclanthology.org/2026.emnlp-main.2528.pdf)

In CodeThread, the exact same repository, function signature, downstream PR2 issue, test suite, and downstream coding agent are held constant while varying only whether PR1 was written by a human (HA) or an agent (AA). Across "454 discordant instances", "64.3% of these are HA wins (HA passes while AA fails), while 35.7% are AA wins (AA passes while HA fails)", with downstream resolve rate drops of "up to 13.1%". Logistic regression on "405 instances" controls for static complexity/size (ΔLLOC_PR1, ΔLLOC_PR2, ΔCogC, ΔHV), task difficulty (Inst. resolve rate), and task type (BF, FI, RF).

### Hill (2026) (https://drops.dagstuhl.de/entities/document/10.4230/LIPIcs.ESEM.2026.84)

Across "88,052 pull requests across 119 open-source repositories", Hill uses within-author fixed effects ("compare each developer’s spec'd PRs to their own unspec'd PRs"), propensity score matching on just-in-time (JIT) risk profiles, complexity stratification, and AI/human subgroup analysis: "After propensity score matching on just-in-time risk profiles, spec'd and unspec'd PRs are indistinguishable in defect introduction (-0.6 percentage points (pp), p = 0.133). Rework shows no protective effect either (+1.2pp, p = 0.001 within-author; +0.5pp, p = 0.146 matched)."

## Question (3): Defect-to-Change Attribution Methods, Precision, Recall, and Manual Validation

Empirical studies between 2022 and 2026 use six distinct mechanisms to link a post-merge defect or rework event back to the specific PR or commit that introduced it. Only two primary studies on AI coding agents (Takerngsaksiri et al. 2026 and Patel et al. Oct 2026) measure and print explicit precision, contamination/yield, and manual validation counts for their post-merge defect-linking pipelines.

### Heuristic File Co-Edit + Task Tag + Human Annotators + Validated LLM Judge (Takerngsaksiri et al. 2026)

Primary URL: https://arxiv.org/pdf/2609.26847.

Linking Method: "Given PR P as a merged PR and PR Q as a follow-up fix PR, we find the relationship between P−→Q by defining candidate and verified fix. First, we find the candidate fixes according to the heuristic criteria. Then, we perform human validation and LLM judge to confirm the pairs as verified fixes." Specifically, Q is extracted as a candidate fix if it (1) merges in the same repository strictly after P within "30 days", (2) is tagged as a fix PR by AIDev's Conventional Commits task classifier, (3) co-edits at least one file present in P's net base-to-merge diff, and (4) co-edits at least one non-boilerplate file (excluding lockfiles, changelogs, and generated artifacts). Every candidate pair in the population ("date population: 2,510 agent-merge pairs and 2,206 human-merge pairs (the 50." human-validated pairs excluded) is then evaluated by an LLM judge (Claude Opus 4.8 at temperature = 0) that outputs a binary label (Direct fix vs. Non-fix).

Measured Precision, Recall, Agreement, and Hand-Checked Links:

Links Checked by Hand: Two human annotators independently labeled an initial gold sample of 50 candidate pairs (n = 50) into Direct fix, Related touch, or Unrelated, achieving 90% agreement (45 of 50 pairs) and "a human–human κ = 0.77" (compared to three-way κ = 0.60). After running the Claude Opus 4.8 judge across the full dataset, the second author manually relabeled 100 additional pairs (n = 50 newly sampled agent-merge pairs and n = 50 human-merge pairs), for a total of 150 candidate links checked by hand (calculated: 50 + 50 + 50 candidate pairs).

Precision & Kappa: "We link each merge to its candidate fixes, verify every candidate with human annotators and an LLM judge that matches human-level agreement (binary Cohen’s κ = 0.78 against a human–human κ = 0.77, Direct-fix precision 90 %)". Specifically, Direct-fix precision of the LLM judge is 27/30 = 90% on both the agent-merge and human-merge validation cohorts individually (pooled 54/60 = 90%, Wilson 95% CI 80–95%).

Recall: Numerical recall of the heuristic candidate filter or LLM judge is not found (not printed in the source).

### Explicit Maintainer Issue/PR Testimony + SZZ Algorithm + LLM-Judge Panel + Containerized Test Verification (Patel et al. Oct 2026)

Primary URL: https://arxiv.org/pdf/2611.01181.

Linking Method: To link a bug-fixing PR2 back to the defect-introducing PR1 across "The initial pool identified by this process had 11,609 candidates across 35 repositories and four programming languages", the authors use two linking channels:

"First, we use explicit author testimony, such as “introduced in PR1,” “broken by PR1,” or “follow-up to PR1.”"

"Since many repositories do not contain explicit references, we also identify candidate pairs using changelogs, Trac tickets (for Django), and CVE/GHSA advisories, and subsequently use SZZ (Sliwerski et al., 2005) to infer PR1. SZZ traces the lines deleted or rewritten by PR2 back to the commits that introduced them. It then maps these commits to PRs and selects the PR responsible for introducing the largest number of affected lines as the candidate PR1."

LLM-Judge & Executable Test Filtering: "We first judge whether PR2 repairs an anticipatable defect associated with PR1 (Badertdinov et al., 2026). We then judge only SZZ-inferred pairs and verify that the inferred PR1 is indeed the PR responsible for introducing the defect." Finally, in Step 3 (Construct and validate executable instances), isolated containers verify that PR1 and PR2 tests fail at base and pass at head, and that PR2's fail-to-pass test fails at PR1 head.

Measured SZZ Precision/Contamination, Recall/Yield, and Hand-Checked Links:

SZZ Evaluation on Maintainer-Verified Ground Truth: In Appendix A, the authors evaluate SZZ and their LLM-judge panel on "Our dataset contains 376 instances across 46 repositories and 4 programming languages, representing 2.8% of all mined instances." "We run the SZZ algorithm on the 376 instances in our dataset. Of 376 chains it abstains on 114 and proposes a PR1 for 262, of which 172 match the maintainer and 90 do not: a contamination rate of 34.4% before running LLM-judge panel." (Thus, raw SZZ precision on proposed chains is 65.6%, calculated as 100% − 34.4% or 172 / 262, and raw SZZ recall across all 376 chains is 45.7%, calculated as 172 / 376).

Post-LLM-Judge Precision and Recall/Yield: "The LLM-judge panel rejects 85.6% of the incorrect PR1s (77 of 90) while discarding 10.5% of the correct ones (18 of 172). Contamination among retained chains falls from 34.4% to 7.8% (95% CI [4.6, 12.9]), at a yield of 89.5%". (A "7.8%" contamination rate corresponds to a retained precision of 92.2%, calculated as 100% − 7.8%, and a conditional recall/yield on SZZ-matched chains of "89.5%"). Across the full pipeline, "...of the 252 SZZ-derived candidates considered in this analysis, only 28 survive the subsequent stages of our data-curation pipeline."

Links Checked by Hand: "Further, validate the entire Foresight-SWE construction pipeline end-to-end by sampling 10% of all instances and ask a co-author who was not involved in the benchmark construction process whether each instance has a PR2 that fixes a bug introduced by PR1. The co-author found that 90.9% of validated instances contained such PR2s and the 9% that didn’t were debatably so."

### SZZ Defect Attribution in Open-Source PR Workflows (Hill 2026)

Primary URL: https://drops.dagstuhl.de/entities/document/10.4230/LIPIcs.ESEM.2026.84.

Linking Method: Across "88,052 pull requests across 119 open-source repositories", Hill links defects to PRs using the SZZ algorithm ("We score 25,209 artifacts on the same quality dimensions SDD tools prescribe, measure rework from subsequent pull request activity, trace defects via the SZZ algorithm, and compare each developer’s spec'd PRs to their own unspec'd PRs.").

Precision, Recall, and Hand-Checked Links: Explicit precision, recall, and manual validation counts for SZZ in Hill (2026) are not found in the available publication record.

### Line-Level git blame Survival Tracking + Commit Intent Classification (Xia & Miller 2026)

Primary URL: https://arxiv.org/html/2607.09902v1.

Linking Method: Tracks "121M+ lifecycle lines tracked" across "332,241" commits in "182" repositories by running full-file git blame verification across commit diffs ("To make this tractable at scale, we cache blame results, batch full-file blame calls, and parallelize blame verification across threads."). When a later commit modifies or deletes a tracked line, the terminating commit's purpose is classified into one of "12 maintenance operational intents" ("Finally, we obtain a score distribution over all operational intents and determine a primary intent by selecting the intent with the highest score.").

Precision, Recall, and Hand-Checked Links: Explicit precision, recall, and manual validation counts for the commit intent classifier in Xia and Miller (2026) are not found in the available text.

### Revert Commit Message Matching & Most-Changed File Overlap (Kraishan 2026) and Same-File Path Matching (De Michele & Tantithamthavorn 2026)

Kraishan (2026) (https://arxiv.org/pdf/2609.17598): "For every PR we queried the GitHub REST API for the list of changed files and, for merged PRs, for commits touching the PR’s most-changed file during the 90 days after merge. The follow-up query also flags revert-style commits by message." Precision, recall, and manual link-checking counts are not found (not reported); the author notes as limitations that "revert detection by commit message misses silent rewrites" and "Churn on the most-changed file is a proxy for whole-PR churn chosen to keep API cost linear".

De Michele and Tantithamthavorn (2026) (https://arxiv.org/pdf/2610.27381): Links a changed code file to a subsequent fix strictly via repository + exact file-path overlap with a later merged fix-tagged PR within 30, 60, or 90 days: "We count subsequent bug-fix PRs that touch the files a PR changed, within 30-, 60-, and 90-day windows. From merged bug-fix PRs (task type fix) we derive fix events, one per (repository, file, merge time). For a code file changed in a PR, a subsequent fix is a fix event on the same repository and file path whose merge time falls strictly after the PR’s, within the window (a PR never attributes a fix to itself)." Precision, recall, and manual validation counts for file-path matching are not found.

## Methodological Context from Dedicated SZZ-Benchmark Studies (2023–2026)

Dedicated SZZ studies from 2023–2026 document the structural recall and precision limits of standard git blame-based SZZ and evaluate LLM/agentic SZZ replacements:

Lyu et al. (2023) (https://arxiv.org/html/2308.05060v2) show that SZZ fails on "ghost commits" (when a bug-fixing commit adds lines without deleting lines, or when a bug-inducing commit only removes lines) and on "Function-Log Detection, Within-File Detection, and Cross-File Detection".

Risse and Böhme (2026) (https://arxiv.org/html/2603.29378v2), Xiao et al. (2026) (https://arxiv.org/html/2604.24398v1), and Kondo et al. (2026) (https://arxiv.org/pdf/2610.14462) show that augmenting SZZ with agentic repository exploration (SZZ-Agent, Simple-SZZ-Agent, MAS-SZZ, and Claude Code) improves F1-scores: "SZZ-Agent: An agentic workflow that uses binary search over source code versions to identify bug-introducing commits, outperforming all previous approaches by at least 9 percentage points in F1-score on four popular datasets" (https://arxiv.org/html/2603.29378v2), and "Extensive experiments show that MAS-SZZ outperforms the state-of-the-art baselines across datasets and programming languages, achieving F1-score gains of up to 65.22% over the best-performing SZZ algorithm" (https://arxiv.org/html/2604.24398v1).

## Question (4): Repository Visibility vs. Pre-Merge and Out-of-Sight Rework

Post-merge repository history captures only a fraction of total AI-related rework. Substantial rework occurs before merge—through outright PR rejection, multi-commit review revisions, direct human reviewer commits, and local compile-and-fix loops—or is erased from the main branch by squash and rebase merges.

### Out-of-Sight Rework & Trace Loss Before Merge (Squashing, Rebasing, Amending, and Local Builds)

Trace Loss via Squash/Rebase Merges and Disabled Agent Telemetry (arXiv:2601.18341v1 and Takerngsaksiri et al. 2026):

In https://arxiv.org/html/2601.18341v1, the authors document that "Some settings influence the presence of absence of other traces, hindering the detection of agents. For instance, Claude Code's . claude/settings. json has an option to disable traces left in commits, while Codex can change the default prefix it uses to create branches" and that when linking main-branch commits to PRs, "For each main branch commit, we check whether it appears in at least one AI-assisted PR, and was labelled as AI-assisted there. We take in account the merge type (commits merge with rebase or squash will have distinct commit hashes (Bird et al., 2009) )." When a multi-commit PR is squash-merged into the default branch, all intermediate pre-merge rework commits are collapsed unless PR-level intermediate commit histories are separately mined ("... churn across all intermediate commits to preserve the total rework volume", https://arxiv.org/html/2610.12849v1).

Similarly, Takerngsaksiri et al. (2026) (https://arxiv.org/pdf/2609.26847) report that OpenAI Codex commits do not carry commit-level signatures (<2% carry markers), preventing commit-level author splits inside Codex PRs.

Pre-PR Local Compile/Build Trial-and-Error Rework (Cui et al. 2024/2025):

In https://economics.mit.edu/sites/default/files/inline-files/draft_copilot_experiments.pdf, across "4,867 developers" in three RCTs, "While standard errors are consistently large and the effect sizes differ across the three different companies, we find evidence of productivity-enhancing effects of GitHub Copilot: on average, the number of weekly pull requests made by developers increases by 26.08% (SE: 10.3%), the number of weekly commits increases by 13.55% (SE: 10.0%), and the number of weekly builds increases by 38.38% (SE: 12.55%)." In Table 2 (Outcome Microsoft Accenture Anon. Comp. Pooled), weekly builds increased by "Builds 7.11*** 23.19 39.66*** 92.40*** - - 8.23*** 38.38***", while "Build Success Rate -0.65 -1.34 -20.72*** -17.40** - - -1.13 -5.53" with standard errors "(0.79) (4.23) (5.06) (7.12)" (from pre-treatment Table 1 control/treatment means of "Build Success Rate 0.72 0.30 0.75 0.29 0.02 0.33" at Microsoft and "Build Success Rate 0.51 0.37 0.54 0.38 0.03 0.40" at Accenture). The authors note: "A less optimistic interpretation of the increase in builds is that developers may engage in more trial-and-error coding, accepting Copilot’s suggestions and then compiling the project to check for errors. However, our results on build success rate only (weakly) support such an interpretation for the Accenture experiment."

### Quantitative Measures of Pre-Merge Rework in the Repository (In-PR Commits, Review Loops, and Rejections)

Watanabe et al. (2025) (https://arxiv.org/html/2509.14745v1) — Claude Code vs. Matched Human PRs:

Pre-Merge Rejection Rate: "The study reveals that 83.774 25 % of Agentic-PRs are accepted, though this rate is lower than Human-PRs ( 91.005 29 %), with rejections primarily driven by project context, such as alternative solutions or PR size, rather than inherent AI code flaws." (Thus, 16.22575% of Claude Code PRs vs. 8.99471% of Human PRs are rejected before merge, calculated: 100% − 83.77425% and 100% − 91.00529%).

Single-Commit (Merged As-Is) vs. Multi-Commit Pre-Merge Revision Rate: "Among merged PRs, we observe that 54.947 37 % of APRs (261 PRs) are merged as-is with a single commit, as compared to 58.527 13 % (302 PRs) of HPRs." Consequently, 45.05263% of merged Claude Code PRs (calculated: 100% − 54.94737%) and 41.47287% of merged Human PRs (calculated: 100% − 58.52713%) undergo visible pre-merge revision commits before integration.

Extent and Nature of Pre-Merge Revisions: "Results show a similar proportion of Agentic-PR ( 54.947 37 %) and Human-PR ( 58.527 13 %) are accepted without revisions, and when revisions are required, the effort in terms of commits, lines of code, and files modified is not statistically different between the two groups." Qualitative coding of the pre-merge revisions on Agentic-PRs shows that "The majority of revisions to Agentic-PRs target bug fixes ( 45.1 %), documentation updates ( 27.4 %), refactoring ( 25.7 %), and code style improvements ( 22.1 %)."

Peralta et al. (2026) (https://arxiv.org/pdf/2605.22534) — Pre-Merge Rejections (N = 353) and Pre-Merge Review Interventions on Merged Agent PRs (N = 364):

Pre-Merge Rejection Breakdown: In a manually coded stratified sample of "353 rejected Agentic-PRs" (drawn from "After this filtering step, the dataset contains 11,048 Agentic-PRs, including 6,774 merged and 4,274 rejected submissions" and "This step removes 1,249 PRs and yields a final dataset of 9,799 human-reviewed Agentic-PRs across multiple agents and repositories" where "6,179" merged and "3,620" were rejected in Table 1), "Table 2 reports the distribution of rejection categories in the manually inspected sample of 353 rejected Agentic-PRs. Of these, 126 (35.7%) were categorized as agentic failures (AF), 110 (31.2%) as nonagentic failures (Non-AF), and 117 (33.1%) as unknown." By agent in Table 2, observable agentic failures (AF—failing tests, failing checks, or reviewer comments indicating broken code) accounted for "For OpenAI Codex, 54 of 113 rejected PRs (47.8%) were categorized as AF, 19 (16.8%) as Non-AF, and 40 (35.4%) as Unknown", "For Devin, 37 of 153 rejected PRs (24.2%) were categorized as AF, 69 (45.1%) as Non-AF, and 47 (30.7%) as Unknown", "Copilot | 19 | 17 | 21 | 57" (33.3% AF, calculated: 19 / 57), "Cursor | 15 | 1 | 6 | 22" (68.2% AF, calculated: 15 / 22), and "Claude Code | 1 | 4 | 3 | 8" (12.5% AF, calculated: 1 / 8).

Pre-Merge Human Intervention on Merged Agent PRs: Across "364 manually inspected merged Agentic-PRs", "Human involvement in successful Agentic-PRs was observed in 56 of 364 merged PRs (15.4%), split evenly between feedback loops (28 PRs, 7.7%) and reviewer-applied commits (28 PRs, 7.7%). Most merged PRs (288 PRs, 79.1%) were merged with no observed feedback loop, and 20 PRs (5.5%) had ambiguous or insufficient interaction evidence." Pre-merge human rework varied sharply by agent: "Copilot accounted for 29 of 49 merged PRs (59.2%) with either FL or HI (13 FL; 16 HI), and Devin accounted for 25 of 107 (23.4%) with either FL or HI (14 FL; 11 HI). OpenAI Codex showed 1 of 167 merged PRs (0.6%) categorized as HI and 0 categorized as FL. Cursor showed 1 of 33 merged PRs (3.0%) categorized as FL and 0 categorized as HI. Claude Code showed 0 cases categorized as FL or HI in the inspected sample."

Abujadallah, Arabat, and Sayagh (2026) (https://arxiv.org/pdf/2606.13468) — Wasted Pre-Merge Churn in Rejected Agentic Bug Fixes (N = 306 sampled from 1,497 rejected fixes):

Pre-Merge Rejection Rate & Churn: "The AIDev dataset features a total of 3,225 fix pull requests contributed by the four agents, out of which 1,497 were rejected fixes, forming 46.41% of the fixes." Across the "306" sampled rejected fixes ("Note that we were unable to label 151 agentic-PRs since they have no clear reason for rejection"), "Results: Rejected PRs have a large code churn with a median that ranges from 81 to 293, as shown in Figure 1a", and "The implementation issue can also introduce an important waste as developers need to review a large amount of changes (a median of 103 lines) to find out that the generated fix is inadequate." Furthermore, "In fact, the median number of comments is between one and 4.5, as depicted in Figure 1b. The merged fixes have a median of two comments (Q1 and Q3 of one and 4)."

Takerngsaksiri, Duong, and Barnett (2026) (https://arxiv.org/pdf/2609.26847) — Link Between Pre-Merge In-PR Rework Signals and Post-Merge Fixes (N = 6,774 merged agent PRs):

Pre-Merge Signals Predicting Post-Merge Rework: The authors measure four pre-merge signals on merged agent PRs: "time under review, commits per PR, post-first-push churn, and review items". While pooled across-repository distributions look similar, within-repository conditional logistic regression controlling for PR size and file count reveals that pre-merge commit iteration strongly predicts post-merge defect fixes: "However, within repositories, the number of commits to complete a PR could mark a follow- up fix. Specifically, a merge with ten times the commits carries 6.1 times the odds of a verified fix."

Pre-Merge Commit Authorship Inside Post-Merge Fix PRs: When an agent opens a follow-up fix PR Q, "The commits added to verified-fix agent PRs between first push and merge are, on average, 87.4% agent-authored per PR, and 76.4% of those PRs are agent-authored throughout all commits." Thus, in 23.6% (calculated: 100% − 76.4%) of agent-opened verified fix PRs, a human or automation bot pushes at least one pre-merge commit inside the agent's PR before it merges. In Table 4 (RQ3): Commit author-class inside the verified fix PRs, aggregated per PR, the breakdown (PR Q Author | PRs (n) | Commits median (n) | Avg Agent Share per PR (%) | PR/w All Commits by Agent (%)) is: "GitHub Copilot | 40 | 3.0 | 86.6% | 70.0%", "Devin | 59 | 1.0 | 92.0% | 84.7%", "Cursor | 23 | 1.0 | 79.1% | 69.6%", "Claude Code | 1 | 8.0 | — | —", "OpenAI Codex | 103 | 1.0 | — | —", "All (excl. Codex) | 123 | 2.0 | 87.4% | 76.4%", and "Human | 124 | 2.0 | 0.8% | 0.8%".

Zhong, Noei, Zou, and Adams (2026) (https://arxiv.org/html/2603.15911v1) — Pre-Merge Review Discussion Rounds and Suggestion Adoption:

"Our analysis shows that human reviewers exchange 11.8% more rounds when reviewing AI-generated code than human-written code, while 85–87% of AI agent-initiated reviews end after the first comment without follow-up discussions. Conversations ending at AI agent responses show consistently higher rejection rates (7.1%-25.8%) than conversations ending at human responses (0.9%-7.8%), suggesting that AI agents struggle to incorporate reviewer feedback effectively without human involvement."

## Question (5): Heterogeneity by Agent/Model, Task Type, Review Depth, and Test-First Workflows

### Differences by Agent and Model

90-Day Revert Rates and Security Smells Across 5 Commercial Agents (Kraishan 2026, https://arxiv.org/pdf/2609.17598):

"Vendor identity is the variable that matters." On 90-day post-merge reverts vs. the "11.5%" human baseline, "Codex-authored PRs were reverted about half as often as human PRs (6.1% vs. 11.5%, odds ratio 0.50), while Devin PRs were reverted more often (14.5%, odds ratio 1.31)", while GitHub Copilot ("12.5%. 1.10 [0.93, 1.31] .457"), Cursor ("11.4%. 1.00 [0.79, 1.25]. 1.00"), and Claude Code ("10.5%. 0.90 [0.60, 1.36] .878") sit at the human level.

On security-smell prevalence per PR, "Cursor (1.6%) and Codex (2.5%) are the cleanest; Claude Code is the outlier at 9.5%, roughly twice the human rate", and for hardcoded credentials (CWE-798), "Claude Code carries the highest rate of hardcoded-credential smells (3.3% of its analyzed PRs, above the human 2.2%), while Codex (0.5%) and Cursor (0.5%) carry the lowest, a fourfold spread between products on the same weakness class." However, Kraishan notes that "Claude Code’s higher smell prevalence, heavier structure, and slower first review all co-occur with PRs about eight times the median size of the other groups" ("495" median changed lines vs. "52" for humans and "61" to "96" for other agents), and once normalized per changed line, "Claude Code shows the lowest churn per changed line of any group (δ = -. 33 vs. humans, medium, p<. 001; median ci = 0.5 vs." human baseline).

Who Fixes Post-Merge Defects Across Agents (Takerngsaksiri et al. 2026, https://arxiv.org/pdf/2609.26847):

Across "69.6 % of the verified fixes on agent merges come from the same agent, while 89% of the verified fixes on human merges also come from humans" (Table 3: "69.6. 27.4. 3.0. Human. 110. —. 89.1. 10.9."), "Codex is the agent whose merges humans most often fix (38.4%), while" Copilot self-fixes about 95% of its merges.

Post-Merge SonarQube Issues Across 5 Agents (Cynthia et al. 2026, https://arxiv.org/pdf/2601.20109):

"In absolute terms, OpenAI Codex contributes the most issues (456), while Claude Code contributes the fewest (69)." "For example, Copilot and Devin contribute a similar number of fix PRs (106 and 100, respectively), yet Copilot is associated with more than twice the total number of issues (235 vs. 99) and a higher mean issue count per PR (2.2 vs. 1.0)." "Cursor exhibits a more pronounced imbalance: despite contributing only 40 fix PRs, it accounts for the second-highest total number of issues (331), along with the highest average issues per PR (mean = 8.3) and substantial dispersion (std = 38.2, max = 233)." Yet when normalized for PR size, "As shown in Fig. 1, median issue density measured as issues per KLOC is broadly similar across most agents, and a Kruskal–Wallis test indicates no statistically significant differences. This suggests that the apparent disparity in cumulative issue counts is driven by larger code changes rather than systematically poorer code quality." Specific rule violations still cluster by agent in Table 4 (Top 3 Most Violated SonarQube Rules per Issue Type with Agent Distribution): "The most frequently violated rule, python:S930 (incorrect number of function arguments), accounts for nearly half of all detected bug issues, with the majority of these violations originating from Claude-generated code" (S930: "23 | 16 | 0 | 0 | 0 | 7" across Total | Claude | Copilot | Cursor | Devin | Codex).

Latent Defect Foresight Across 11 Models (Patel et al. Oct 2026, https://arxiv.org/pdf/2611.01181):

Across 11 models on Foresight-SWE, "Across the 11 models, the average resolve rate is 60.7%, while the average FRR is only 14.8% (Table 1). Even among stronger task-solving agents, foresight is much weaker. For example, Qwen3. 8 Flash Next achieves the highest resolve rate at 92.0%, but an FRR of only 20.8%. Claude Opus 5 attains the highest FRR at 24.5%, meaning that no model both resolves the original task and avoids the later defect on more than a quarter of instances. Recall that 59% of PR2 tasks are easy (Figure 3), and yet we still see low FRR."

In Table 2 (Defect Specified vs. Defect Unspecified, Model | Defect Specified: Resolve Rate (↑) | Defect Unspecified: Anticipation Score (↑) | Defect Unspecified: FRR (↑)), the five tested frontier models score: "Qwen3.8 Flash | 97.64% | 22.88% | 20.75%", "DeepSeekV4 Flash | 85.85% | 31.76% | 18.87%", "GPT-5.6 Sol | 94.81% | 23.98% | 18.40%", "Claude Sonnet 5 | 86.32% | 28.76% | 16.98%", "Claude Opus 5 | 91.51% | 30.57% | 24.53%", and "Averages | 91.23% | 27.59% | 19.91%". This confirms that "These results suggest that the primary bottleneck is identifying the latent defect rather than implementing its repair once identified."

Downstream Maintainability Across 4 Frontier Models (Patel et al. EMNLP 2026, https://aclanthology.org/2026.emnlp-main.2528.pdf):

In Table 2 (Comparing HA and AA PR2 resolve rate, Benchmark | Claude HA | Claude AA | Claude ∆ | GPT HA | GPT AA | GPT ∆ | GLM HA | GLM AA | GLM ∆ | MiniMax HA | MiniMax AA | MiniMax ∆), all values are printed as:

SWE-Bench Verified: "71.7 | 66.7 | −5.1 | 62.6 | 61.6 | −1.0 | 65.7 | 62.6 | −3.0 | 74.7 | 68.7 | −6.1".

SWE-Bench Multilingual: "53.1 | 50.0 | −3.1 | 46.9 | 50.0 | +3.1 | 62.5 | 59.4 | −3.1 | 65.6 | 62.5 | −3.1".

SWE-Bench Pro: "46.3 | 38.6 | −7.7 | 39.0 | 39.8 | +0.8 | 45.2 | 32.0 | −13.1 | 43.6 | 36.7 | −6.9".

FeatBench: "50.0 | 56.2 | +6.2 | 56.2 | 43.8 | −12.5 | 62.5 | 56.2 | −6.2 | 56.2 | 56.2 | 0.0".

As the authors summarize: "GLM shows the largest and most consistent effect of PR1 authorship, with AA underperforming HA on all benchmarks and dropping by 13.1% on SWE-Bench Pro." "Claude and MiniMax also drop by around 3-8% across SWE-Bench variants, though FeatBench shows mixed results." "GPT-5 has the smallest gaps on SWE-Bench variants, however, we see a 12.5% drop on FeatBench, suggesting that maintainability costs may be more visible on feature implementation tasks."

### Differences by Task Type

Downstream Maintainability Drop by Task Type (Patel et al. EMNLP 2026, https://aclanthology.org/2026.emnlp-main.2528.pdf):

Breaking down CodeThread PR chains into Bug-Fix (BF, N = 210), Feature Implementation (FI, N = 104), and Refactoring (RF, N = 70) tasks in Table 3, "Table 3 shows that refactoring tasks have the largest average drop across models of 8.21%. Feature implementation and combined FI+RF tasks also show notable average drops of 6.25 and 6.82%, respectively. Bug-fix tasks show the smallest average drop, with an average 4.05%." Specifically, in Table 3 (Task | N | Claude HA | Claude AA | Claude ∆ | GPT HA | GPT AA | GPT ∆ | GLM HA | GLM AA | GLM ∆ | MiniMax HA | MiniMax AA | MiniMax ∆ | Avg. ∆), the rows print "BF | 210 | 59.05 | 51.43 | −7.62 | 49.52 | 50.00 | +0.48 | 56.19 | 52.38 | −3.81 | 61.43 | 56.19 | −5.24 | −4.05", "FI | 104 | 44.23 | 41.35 | −2.88 | 41.35 | 38.46 | −2.88 | 46.15 | 30.77 | −15.38 | 42.31 | 38.46 | −3.85 | −6.25", and for RF: "RF | 70 | 57.14 | 50.00 | −7.14".

Furthermore, in Table 4 (Effect of PR1 and PR2 features on HA-to-AA Odds Ratio (OR)), "When agent PR1 alters input-validation or error-handling behavior, the odds of HA winning are 1.83× that of AA, and when AA’s PR2 adds more lines than HA’s, HA is 1.88× more likely to win over AA" (IEC: "1.83 (1.15, 2.92) | 0.011", ΔLLOC_PR2: "1.88 (1.02, 3.46) | 0.042", Inst. resolve rate: "1.42 (1.12, 1.78) | 0.003").

Documentation Drift and Subsequent Fixes by Task Type (De Michele & Tantithamthavorn 2026, https://arxiv.org/pdf/2610.27381):

"63.2% of AI-generated PRs change code without co-updating documentation, and this rate varies sharply by task type (feature 55.2% vs. refactor 77.5%); every agent drifts in 48–73% of its PRs" ("Of the 29,669 AI-generated PRs analysed, 18,751 (63.2%) do not include a documentation co-change alongside their code modifications, while 10,918 (36.8%) do co-change documentation"), and "agents document additive work more than corrective or restructuring work." Undocumented code files then require subsequent same-file fixes "8.6–11.7%" more often across 30–90 day windows.

Agentic Refactoring Smell Persistence (Horikawa et al. 2025, https://arxiv.org/html/2511.04824v2):

Across "14 998 commits in Java", Table 4 prints "Agentic Refactoring. 3907 (26.1%) 32 611 (63.4%) Other Agentic Commits. 11 091 (73.9%) 18 801 (36.6%) Total. 14 998 (100%) 51 412 (100%)", and "Our analysis reveals that, although high-level refactorings remain the largest abstraction-level category (52.4%), agentic refactoring has a slightly larger share of low-level, consistency-oriented edits than human refactoring (27.6% vs. 24.4%)." Crucially, "The results show that agentic refactoring yields small but significant improvements in structural metrics like code size and complexity, yet it currently fails to consistently reduce the overall count of known design and implementation smells."

### Differences by Review Depth and Reviewer Type

Repository No-Review Rate Increases Post-Merge Agentic Maintenance Burden (Xia & Miller 2026, https://arxiv.org/html/2607.09902v1 and https://arxiv.org/abs/2607.09902):

Across 182 repositories, meta-regression of repository characteristics shows that "Key Insight: Agentic maintenance burden is associated with project characteristics and particularly, having higher no-review rate is associated with increased agentic maintenance burden." Specifically, "In particular, each 10 percentage-point increase in a project's no-review rate is associated with roughly a 6% increase in agentic maintenance burden on average".

Review Scrutiny Differences Across Agents (Kraishan 2026, https://arxiv.org/pdf/2609.17598, and Li et al. 2025, https://arxiv.org/pdf/2507.15003):

Kraishan (2026) finds that "Review records cover agent PRs only (Section 3.4), with coverage from 5.4% (Codex) to 51.2% (Copilot) of each group’s PRs, so this question compares agents with one another. All five measures differ across agents (each p < .001): hours to first human review (H(4) = 88.9, ε 2 = .014), human reviews per PR (H(4) = 700.6, ε 2 = .116), change requests (H(4) = 293.0, ε 2 = .048), issue comments (H(4) = 243.0, ε 2 = .049), and bot reviews (H(4) = 541.0, ε 2 = .119)." Furthermore, "Copilot PRs attract the deepest scrutiny, with 3.6 human reviews and 0.43 change requests per PR on average plus the most bot reviews (4.0), which fits its position as the agent most tightly integrated into the platform’s review surface. Claude Code PRs wait longest for a first human review (median 12.6 hours vs. 1–4 hours elsewhere), plausibly because its PRs are an order of magnitude larger. Devin and Codex PRs are typically dispatched with one to two quick human reviews." Li et al. (2025) further document closed provider review loops: "For example, PRs from GitHub Copilot are often reviewed by copilot-pull-request-reviewer[bot], responsible for 91.0% of bot reviews on GitHub Copilot PRs. Similarly, cursor[bot] is responsible for reviewing 13.5% (53.8% of bot reviews) of PRs submitted through Cursor."

Code Review Agents (CRAs) Without Human Oversight (arXiv:2604.03196v1) and Agent Self-Review (Patel et al. Oct 2026, https://arxiv.org/pdf/2611.01181):

In https://arxiv.org/html/2604.03196v1, "Answer to RQ1: CRA-only reviewed PRs achieve a 45.20% merge rate, 23.17 percentage points lower than human-only PRs (68.37%), with significantly higher abandonment (34.88% vs 21.60%). This difference is statistically significant ( χ 2 = 83.0319 , p < 0.001 )."

In Patel et al. (Oct 2026) (https://arxiv.org/pdf/2611.01181, Table 3), "For a subset of models, we compare the baseline against proactive prompting, self-review, and their combination. The FRR improves, but the resolve rate drops steadily across different techniques." Specifically, in Table 3 (Model | Intervention Setting | Resolve Rate (↑) | Anticipation Score (↑) | FRR (↑)):

GPT-5.6 Sol: "Baseline | 84.43% | 23.98% | 18.40%", "+ Proactive Prompt | 82.55% | 39.77% | 31.60%", "+ Self-Review | 69.81% | 34.10% | 24.06%", "+ Proactive & Self-Review | 70.28% | 44.90% | 32.55%".

Claude Opus 5: "Baseline | 77.83% | 30.57% | 24.53%", "+ Proactive Prompt | 75.47% | 44.00% | 32.55%", "+ Self-Review | 68.40% | 46.38% | 35.85%", "+ Proactive & Self-Review | 64.62% | 52.97% | 35.85%".

Claude Sonnet 5: "Baseline | 59.91% | 28.76% | 16.98%", "+ Proactive Prompt | 44.81% | 31.87% | 13.68%", "+ Self-Review | 57.08% | 30.47% | 18.40%", "+ Proactive & Self-Review | 42.45% | 32.81% | 14.15%".

### Whether Tests Were Written First (Test-Driven Development): Not Found & Closest Proxies

Direct empirical evidence measuring whether writing tests first (Test-Driven Development / TDD) reduces post-merge rework, reverts, or defects in AI-written commits or pull requests was not found in primary sources from 2022–2026. The four closest empirical proxies in primary sources are:

Proxy — Writing Specifications Before Implementation (Hill 2026, https://drops.dagstuhl.de/entities/document/10.4230/LIPIcs.ESEM.2026.84): Testing Spec-Driven Development (SDD) claims across "88,052 pull requests across 119 open-source repositories" ("25,209 artifacts"), Hill finds that "After propensity score matching on just-in-time risk profiles, spec'd and unspec'd PRs are indistinguishable in defect introduction (-0.6 percentage points (pp), p = 0.133). Rework shows no protective effect either (+1.2pp, p = 0.001 within-author; +0.5pp, p = 0.146 matched). Specification quality predicts neither defects (p = 0.164) nor rework (p = 0.860), and specifications do not constrain the scope of AI-tagged changes (p = 0.997)."

Proxy — Test Co-Change in Merged Agent Performance Fixes (Qi et al. 2026, https://arxiv.org/pdf/2609.37985): Across "1,262 performance issues fixed by six agents in 582 repositories", "Agents change tests in 37% of fixes and 11% carry a performance test or benchmark; of the 30 merged fixes, 18 met our delivery criterion, 3 fell short of the claim, 9 showed no significant gain or regressed, and 14 change behavior on untested inputs." Even when selecting only merged fixes that modified tests (N = 30), 46.7% (calculated: 14 / 30) still changed behavior on untested inputs.

Proxy — Upfront Defect Specification vs. Proactive Edge-Case Prompting (Patel et al. Oct 2026, https://arxiv.org/pdf/2611.01181): When the exact defect requirement is specified upfront in Table 2, the 5-model average resolve rate is "91.23%" vs. "19.91%" FRR when unspecified. Adding a proactive prompt instructing the agent to anticipate edge cases (Table 3) raises FRR from "18.40%" to "31.60%" for GPT-5.6 Sol and from "24.53%" to "32.55%" for Claude Opus 5, but lowers FRR from "16.98%" to "13.68%" for Claude Sonnet 5.

Proxy — Documentation Co-Change at PR Submission (De Michele & Tantithamthavorn 2026, https://arxiv.org/pdf/2610.27381): Co-updating documentation alongside code in the same PR is associated with a lower file-level probability of a subsequent same-file fix (14.1% vs. 15.3% at 30 days, "14.8%" vs. "16.5%" at 60 days, and "14.9%" vs. "16.6%" at 90 days) and faster merge resolution ("Table I shows, co-changed PRs (which we later establish are 3.9 × larger) nonetheless clear faster: a lower median time to merge (40s vs. 184s) and a higher share merged within five minutes (67.3% vs. 55.9%).").

## Question (6): Counter-Evidence Contradicting the Idea That AI-Written Changes Cause More Post-Merge Rework or Defects

Six primary studies (each reported separately below) provide empirical counter-evidence against the claim that AI-written code changes uniformly cause more post-merge rework or defects than human-written changes:

### Kraishan (2026) (https://arxiv.org/pdf/2609.17598, Rated Strong)

Lower or Equal 90-Day Revert Rates for 4 of 5 Agents: Across "The maintenance analysis covers 26,283 merged PRs with a full 90-day window", "Codex-authored PRs were reverted about half as often as human PRs (6.1% vs. 11.5%, odds ratio 0.50)", while Claude Code ("10.5%. 0.90 [0.60, 1.36] .878"), Cursor ("11.4%. 1.00 [0.79, 1.25]. 1.00"), and GitHub Copilot ("12.5%. 1.10 [0.93, 1.31] .457") were statistically indistinguishable from the "11.5%" human baseline in the exact same 810 repositories.

Lower or Equal 90-Day Per-Line Post-Merge Churn Across All 5 Agents: "On raw follow-up commits, Copilot- touched files see the least subsequent activity of any group, humans included (δ = -. 20 vs. humans, small, p<. 001); Cursor and Claude Code are also below the human level (both negligible), and Codex slightly above it (δ = +. 03, p = . 020)." When normalized by changed lines, "Normalizing by PR size (2) sharpens the ranking: Claude Code shows the lowest churn per changed line of any group (δ = -. 33 vs. humans, medium, p<. 001; median ci = 0.5 vs." human baseline), leading to the conclusion that "Reading the churn and revert results together: none of the five agents imposes a measurably higher per-line maintenance burden than human contributors in the same repositories, and two of them differ from humans in opposite directions on the most severe outcome" and "the outcome visible in the repositories is not the churn explosion that early commentary predicted, at least not within 90 days of merge in >100-star projects."

Fewer Security Smells in Pooled Agent Code: Pooled agent PRs are significantly less likely than human PRs to introduce security smells ("odds ratio 0.63 , 95% CI [ 0.47 , 0.85 ]"), specifically "Two classes are under-represented in agent code after correction: hardcoded credentials (CWE-798; 0.9% of agent PRs vs. 2.2% of human PRs; OR 0.39 [0.25, 0.62], p < .001) and eval/exec injection (CWE-95; 0.2% vs. 0.8%; OR 0.25 [0.11, 0.56], p = .006)."

### He et al. (2026) (https://arxiv.org/pdf/2607.01904, Rated Strong)

Flat Enterprise Revert and Post-Merge Fix Rates Despite Doubled PR Throughput: Tracking "802" developers and "196,212" PRs from January 2024 to April 2026 as per-capita developer throughput roughly doubled ("together a 1.5× gain for a given developer, robust to absorbing every organization- wide monthly shock and reaching 2× by nine months on tool"), "Each reviewer handled about twice as many PRs, automated review exceeded human review in coverage soon after the mandate, and the human review that remained was increasingly approval without comment. Revert rates and postmerge fixes stayed flat, so the merged-PR count that defined success recorded the speedup, but not this shift in who reviews the code."

### Xia and Miller (2026) (https://arxiv.org/html/2607.09902v1, Rated Strong)

No Uniform Increase in Overall Line-Level Maintenance Rate: Tracking "121M+ lifecycle lines tracked" across "182" repositories over a full year, Cox proportional hazards modeling of overall line modification/deletion shows that "Our results indicate that agentic code does not carry a uniformly higher overall maintenance burden. Key Insight: Agentic contributions do not carry a uniform post-merge maintenance burden. Their termination behavior varies substantially across repositories, making project context critical for interpreting post-merge maintenance."

### Watanabe et al. (2025) (https://arxiv.org/html/2509.14745v1, Rated Strong)

No Significant Difference in Pre-Merge Revision Rate or Revision Effort: Comparing Claude Code PRs to matched Human PRs by the same authors in the same repositories, "Results show a similar proportion of Agentic-PR ( 54.947 37 %) and Human-PR ( 58.527 13 %) are accepted without revisions, and when revisions are required, the effort in terms of commits, lines of code, and files modified is not statistically different between the two groups."

### Cui et al. (2024/2025) (https://economics.mit.edu/sites/default/files/inline-files/draft_copilot_experiments.pdf, Rated Moderate)

No Build Success Degradation at Microsoft or in Pooled RCT Estimates: In the Microsoft RCT ("The experiment at Microsoft started in the first week of September 2022, involving a sample size of 1,746 developers primarily located in the United States"), GitHub Copilot access had no statistically significant negative effect on the build success rate ("Build Success Rate -0.65 -1.34 -20.72*** -17.40** - - -1.13 -5.53" with standard errors "(0.79) (4.23) (5.06) (7.12)" across Microsoft DiD, Microsoft W-IV, Accenture DiD, Accenture W-IV, and Pooled DiD / W-IV): "We find no negative effect on the build success rate, which would be negatively affected if Copilot was writing code that does not compile and these mistakes are not caught by developers."

### Borg et al. (2025) (https://arxiv.org/html/2507.00788v3, Rated Weak)

No Warning Signs of Degraded Code-Level Maintainability in Controlled Downstream Evolution: When professional developers evolved a Java web application originally modified with vs. without AI assistants ("A total of 118 participants (26.2%) who answered confirmatory to both 1) and 2) were split into the AI-devs cohort"), the authors conclude: "Within the scope of our tasks and measures, we observed no consistent warning signs of degraded code-level maintainability."

## Three Non-Existent Studies That Would Most Change These Conclusions

If the following three studies existed, they would resolve the most critical blind spots in the 2022–2026 empirical record and potentially overturn current conclusions:

A Multi-Enterprise Telemetry + Incident-Linked Field RCT With Line-Level AI Provenance and Pre-Squash Commit Capture:

Why It Would Change Conclusions: Existing open-source studies (Kraishan 2026, Takerngsaksiri et al. 2026, Xia & Miller 2026) rely on public GitHub commits where squash merges erase pre-merge rework, IDE-level AI completions (such as inline Copilot or Cursor completions without bot commit signatures) contaminate the human baseline, and production incident trackers (PagerDuty, Datadog, or Jira SEV tickets) are inaccessible. Conversely, enterprise studies (Cui et al. 2024/2025, He et al. 2026) lack line-level SZZ attribution to production incidents. A randomized rollout across multiple enterprises combining IDE telemetry (exact lines generated by each model/agent, including chat/local rewrites before git commit), pre-squash branch histories, and automated + manual SZZ linking to production SEV-1/SEV-2 incidents over a 180-day window would establish whether AI-written lines cause higher production incident rates and whether clean post-merge git histories are an artifact of heavy pre-commit or pre-squash human filtering.

A Randomized Controlled Trial of Test-First (TDD) and Executable-Contract Workflows vs. Standard Prompting for Autonomous Coding Agents:

Why It Would Change Conclusions: Currently, no primary study tests whether writing failing unit or property tests first (TDD) reduces post-merge defects or rework in AI-authored PRs, while observational specification-artifact studies (Hill 2026) show null results ("-0.6 percentage points (pp), p = 0.133") and benchmark studies (Patel et al. Oct 2026, Patel et al. EMNLP 2026) show that agents struggle with unstated edge cases ("14.84%" average FRR) and input/error contract (IEC) drift ("1.83 (1.15, 2.92) | 0.011"). A controlled field experiment randomizing real-world agent PRs across three workflows—(a) standard issue prompt, (b) human-written failing test suite provided before agent code generation (TDD), and (c) agent-generated tests reviewed and frozen before implementation—followed for 90 days post-merge would determine whether test-first gates eliminate the "1.62 times" verified follow-up fix gap (Takerngsaksiri et al. 2026) and the "46% higher corrective maintenance rates" (Xia & Miller 2026).

A Longitudinal Multi-Cycle Audit of Agent "Self-Fix" Chains (P to Q to R) With Dynamic Execution Verification:

Why It Would Change Conclusions: Takerngsaksiri et al. (2026) show that "69.6% of the verified fixes on agent merges come from the same agent" (and about 95% for GitHub Copilot), while Qi et al. (2026) show that "Of 30 re-executed merged fixes, 18 met our delivery criterion, 3 improved below the claim, 9 showed no significant gain or regressed, and 14 change behavior on untested inputs." However, no study tracks whether an agent's post-merge self-fix Q actually resolves the defect introduced by P or merely silences the symptom while triggering a third fix R or behavioral regression. A study combining SZZ-Agent (Risse & Böhme 2026) and containerized dynamic re-execution across verified agent self-fix chains (→P→Q) over 180 days would reveal whether high agent self-fix rates represent genuine autonomous remediation or compounding rework loops.
