# r7: strongest evidence against the thesis (researched in-house, 2026-11-16)

Gemini Argon could not complete this run, so it was researched here by four parallel workers, using the same prompt and rules (`README.md`, "Angle: strongest evidence against the thesis") plus one more: every quote had to be copied from a saved text copy of its source in `sources/`. Brief: `checks/r7/brief.md`. Every quote was then matched mechanically with `tools/check-quotes.mjs` (239 of 239 found), and the key figures were checked by hand.

- Part A: claim A (misjudged productivity); questions 1, 6 (METR 2025, Peng 2023), 7.
- Part B: claims B and C (business results; validation crowded out); questions 2, 3, 6 (Faros), 7.
- Part C: claim D (post-merge defects and rework); questions 4, 6 (GitClear, Uplevel, Kraishan, Takerngsaksiri, Xia & Miller), 7.
- Part D: claim E (over-building, unfinished work, gamed checks unnoticed); questions 5, 7.

## Question 7: strongest counter-evidence per claim, and its weakest point

| Claim | Strongest counter-evidence | Weakest point |
| --- | --- | --- |
| A. Builders misjudge their productivity | Peng et al. 2023 (known): participants estimated 35% vs a measured 55.8% speedup, an underestimate. Real-work runner-up: Pereira et al. (ICSE-SEIP 2025), perception and a 23% JIRA cycle-time cut agree | Peng: not same-person (pooled with control participants; 35 answered), different units, vendor-run, one task. Pereira: no control, 23 answers, no test. The claim's own weak point: its same-person overestimate rests on METR 2025 alone (16 developers), never re-measured |
| B. More code, no better business results | Kim, Kim & Koning RCT (known), 515 startups, median team 4: 18% more likely to win paying customers (p < 0.01) | The treatment is AI-use information across the business, not AI coding; code output not measured; self-reported over about 10 weeks; revenue only p < 0.1. Studies that do measure AI coding with delivery outcomes (Demirer; Chen & Stratton) still support B |
| C. Cheaper building crowds out validation | Same RCT: building tasks +22% while customer- and investor-facing tasks unchanged (+0.076, SE 0.636, control mean 8.739), pivoting unchanged | The accelerator gave every firm the same customer and investor access; tasks, not hours; customers mixed with investors; no interval printed (the ~13% bound is calculated) |
| D. More post-merge rework and defects | Rahman, Begoug & Shihab v2 (12 Nov 2026): within 215 repositories, agent lines are modified later than human lines, HR 0.83 [0.75, 0.93] | Any modification, not defects; unweighted HR 0.91 [0.69, 1.20] doesn't rule out more rework; no task-type control; unvalidated keyword classifier. On defects proper, nothing reaches Strong (best: Repowise company post, OR 0.57, but 0.79 [0.68, 1.01] under B-SZZ) |
| E. Agents over-build, leave work unfinished or game checks, unnoticed | Duma et al. (2605.02273): within the same repositories, human participation in review is 30.12% for agent PRs vs 30.83% for human PRs | Counts whether anyone left a review, not whether these behaviours were caught; "lgtm" and agent-steering commands count; 84.0% of agent PRs in popular repositories have no recorded human review. The claim's own weak point is "commonly": every measured real-work rate is low |

Parts follow unchanged. Quote IDs (Q-A-1 …) are listed in each part's quote table and in `evidence.md` as C-1861 onward.


---

# r7 part A: counter-evidence to claim A (AI-heavy developers and founders misjudge their own productivity)

Worker A, 2026-11-16. Questions: (1) perceived or forecast vs measured AI speedup in the same people; (6, part) replication or criticism of METR 2025 (2507.09089) and Peng et al. 2023 (2302.06590); (7, part) strongest counter-evidence to A and its weakest point.

Studies already in evidence.md Part 4 are marked "(known)". All quotes are copied from the local text copies named in the quote table.

## Findings by question

### Q1. Self-estimates vs measurement in the same people or teams

Short answer: one study in the window finds **underestimation** (Peng 2023, known, with a pooled survey). One new real-work case study finds perception and measurement **moving together** (Pereira et al. 2025). Several others find **overestimation or no link**: METR 2025 (known), Dear Diary (new), Stray (known), and an independent reanalysis of METR's data showing the overestimate holds up (Kucinskas, new). Every same-person comparison has N ≤ 106 people, and none is about founders. Results are listed separately below. They are not pooled.

#### A1. Becker et al. (METR), "Measuring the Impact of Early-2025 AI on Experienced Open-Source Developer Productivity" (known)
- Design: RCT, randomised per issue. N = 16 developers, 246 tasks (issues). Tools: mainly Cursor Pro with Claude 3.5/3.7 Sonnet. Population: experienced maintainers of mature open-source repositories. Years: Feb–Jun 2025. Run by METR, which does not sell the tools studied. First version 10 Jul 2025 (arXiv 2507.09089). Quotes come from METR's PDF (`metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf`), which is the copy saved locally, not a versioned arXiv PDF.
- Outcome definition: implementation time per issue, **self-reported by developers**. Screen recordings checked part of it (evidence.md C-1421). "Speedup" is the change in completion time with AI allowed. The human baseline is the AI-disallowed issues of the same developers.
- Numbers (unit: per issue; setting: real repositories, experimental assignment). Forecast: "developers forecast that allowing AI will reduce completion time by 24%" [Q-A-1]. Post hoc estimate: "After completing the study, developers estimate that allowing AI reduced completion time by 20%." [Q-A-2]. Measured: "we find that allowing AI actually increases completion time by 19%" [Q-A-3].
- What counts against A, from the same paper: developers' per-issue forecasts track actual time. "the Pearson correlation between the time developers forecast AI-allowed issues taking and the actual time they take is 0.64" [Q-A-4]. The authors read this as "developers are broadly well-calibrated on the relative amount of time that issues will take, but their expectations regarding the usefulness of AI assistance are reversed" [Q-A-5]. So the misjudgement is specific to the AI effect, not to task time in general.
- Strength: **Moderate**. Controlled, not vendor-run, slowdown significant. But 16 developers is far below N ≥ 200, and the perception gap itself has no printed test or interval.

#### A2. Kucinskas, "Are AI coding tools slowing you down? Revisiting the data from METR's productivity study" (new; blog reanalysis, 31 Jul 2025)
- Design: an independent reanalysis of METR's released data and code. It adds developer fixed effects, developer-clustered SEs, a hierarchical bootstrap and median quantile regression. It uses "time to first completion" rather than full completion. Same N as A1. The author has no stated tie to METR or any vendor. No funder is stated. Not peer reviewed.
- Perception result (supports A): "Developers consistently overestimated the benefits provided by AI coding tools" [Q-A-6]. The dependent variable is forecast error (predicted minus actual time). The author reports a larger optimistic error in the AI-allowed condition under both mean and median estimators and every SE choice. The post prints no coefficient in text; the numbers are in figures not captured in the local copy.
- Speed result (weakens the slowdown, not the perception gap): "using bootstrap standard errors, the negative productivity impact is no longer statistically significant" [Q-A-7]. However, "across all analyses, the 95% confidence intervals consistently rule out large positive productivity effects" [Q-A-8].
- Strength: **Weak** (blog, N = 16 developers). Its value: an outside analyst re-ran METR's data and found the *overestimation* result robust. The *slowdown's* significance was the fragile part.

#### A3. Butler, Suh, Haniyur & Hadley (Microsoft), "Dear Diary: A randomized controlled trial of Generative AI coding tools in the workplace" (new; arXiv 2410.18334 v1, 24 Oct 2024; ICSE-SEIP 2025)
- Design: RCT of GitHub Copilot access for 3 weeks, plus surveys, daily diaries and telemetry difference-in-differences (6 weeks before vs 3 weeks during). One large software company (Microsoft); the paper names only "a global software company", but the authors are Microsoft. "Final Population of 106" [Q-A-14] across control, treatment and continuing groups. Mostly senior and principal engineers. Year: around 2022–2023 (the paper gives no exact date). **Vendor-run**: Microsoft owns GitHub Copilot.
- Outcome definitions: telemetry is code changes, PRs, PR hours and development minutes per developer. Perception is open-coded closing-survey answers and Likert beliefs.
- Perception (treatment group): the most "common response was that using AI coding tools saved time and/or" improved productivity [Q-A-13].
- Telemetry (same people): "AI tool made no statistically significant difference to developer" telemetry metrics [Q-A-11]. Summary: "No significantly significant changes were seen in telemetery" [Q-A-10] (typos in source). Example table row, code changes: "CodeChanges -89.9 0.5 0.06" [Q-A-12], i.e. DiD −89.9, p = 0.5, power 0.06.
- Reading: perceived gains in the same people, with no measurable telemetry change. But the null is **badly underpowered** (power 0.06 for code changes, as printed). The authors themselves suggest the study was too short and the groups too small. So this does not show perception is wrong. It shows only that perception was not confirmed.
- Strength: **Weak** (vendor-run, N = 106, underpowered null with no CI printed).

#### A4. Pereira, Jackson, Prikladnicki, van der Hoek et al., "Exploring GenAI in Software Development: Insights from a Case Study in a Large Brazilian Company" (new; ICSE-SEIP 2025; eScholarship copy dated 2025-05-03)
- Design: six-week mixed-methods case study at Globo, a media company, so a tool **user**, not a vendor. Tool: Google Gemini Code Assist. Data: pre-, weekly and post-surveys plus JIRA cycle time for tasks tagged as GenAI-assisted, compared with the company's historical cycle time. There is no randomised control. Surveys were anonymous, so answers are **team-level, not linked per person**. Responses: "Sixty-six people answered this survey" (pre) [Q-A-19]; 23 answered the post-survey. Funders: Brazilian Ministry of Science (PPI-SOFTEX), CNPq and US NSF. No vendor funding.
- Perception: almost all respondents expected faster delivery beforehand; afterwards "of GenAI, the majority of participants (95.7%, 22/23) reported" an increase in development speed [Q-A-17].
- Measurement (same team): "from JIRA shows a 23% reduction in cycle time." [Q-A-16]. Unit: average cycle time per tagged task, versus historical tasks, over 6 weeks. The authors: "JIRA supports the practitioners’ perceptions of SDP speed." [Q-A-15], and "This actual reduction matched the perceptions of many" participants [Q-A-18].
- Outcome definition: development cycle time from JIRA for GenAI-tagged tasks. The paper prints no significance test, interval or task count for the 23%.
- Strength: **Weak**. Pre/post against history with no control. Tagged tasks may be self-selected. N = 23 post-survey. No test printed. It is the only real-work study found in which the team's perception and the system measurement point the same way and agree in rough size.

#### A5. Peng, Kalliamvakou, Cihon & Demirer, "The Impact of AI on Developer Productivity: Evidence from GitHub Copilot" (known; arXiv 2302.06590 v1, 13 Feb 2023)
- Design: RCT on one task, implementing an HTTP server in JavaScript. Upwork freelancers, "with 45 in the treated group and 50 in control" [Q-A-23]. Authors from Microsoft Research and GitHub, so **vendor-run**.
- Measured: "the treated group completed the task 55.8% faster" [Q-A-20]. The paper's confidence interval is already checked in evidence.md C-007 and is not re-quoted here.
- Perception: "participants in both treated and control groups estimated a 35% increase in productivity, which is an underestimation compared with the 55.8% increase in their revealed productivity" [Q-A-21]. Survey N: "developers from both the treated and control groups completed the task and survey" [Q-A-22]; the number is thirty-five.
- Caveats (see evidence.md C-075): the estimate pools control participants who never used the tool, so it is not a same-person comparison. 35% "productivity" and a 55.8% time reduction are different units; in time units, a 35% productivity gain is a 25.9% time cut (calculated, C-075). The direction (underestimation) holds on any reading.
- Strength: **Weak** for the perception result. Controlled, but vendor-run, N = 35 for the survey, and the comparison is not tested.

#### A6. Stray et al., NAV IT case study (known; arXiv 2509.20353, v2 quoted)
- Same-person link between survey answers and GitHub commits: "The cleaned dataset consisted of 26,317 commits from 703 repositories spread across 39 developers: 25 Copilot users and 14 non-users." [Q-A-25]. Result: "Our quantitative analysis found no strong correlation between a developer’s change in weekly commits and their self-reported productivity change from the survey." [Q-A-24]. Commits are a weak output proxy. Strength: **Weak** (N = 39, observational).

#### A7. Proxies (not same-person, or not speed)
- **Murphy-Hill, Butler & Savelieva (Microsoft), arXiv 2607.01418 v1 (1 Jul 2026), new.** Telemetry on tens of thousands of Microsoft engineers adopting Claude Code and Copilot CLI: "CausalImpact estimates a +24.0% lift in PRs/engineer/day over the post-period [95% CI +14.5%, +33.7%]" [Q-A-45] (unit: merged PRs per engineer per day; synthetic-control counterfactual; real work). The authors say "Survey responses echo this lift directly" [Q-A-47]. The survey was of event attendees, though: "From the 609 responses, an author identified recurring themes" [Q-A-46]. It is not linked to the telemetry, and it is qualitative. **Proxy only.** Vendor-run (Microsoft owns Copilot CLI). Strength as perception evidence: **Weak**.
- **Anthropic, "How AI is transforming work at Anthropic" (new; 2 Dec 2025).** Survey: "in August 2025 we surveyed 132 Anthropic engineers and researchers" [Q-A-43]. Respondents say that "now, they use Claude in 59% of their work and achieve +50% productivity gains from it on average" [Q-A-42]. Anthropic says this "roughly corroborates the 67% increase in merged pull requests—i.e. successfully incorporated changes to code—per engineer per day we saw when we adopted Claude Code across our Engineering org" [Q-A-41]. The PR figure is org-wide, from a different time and not linked to respondents, and "merged PRs" is not "productivity". The authors flag that "respondents may have inflated positive assessments of Claude" [Q-A-44]. **Vendor-run** (Anthropic studying its own model). Strength: **Weak**.
- **Sergeyuk et al. (JetBrains), arXiv 2601.10258 v1 (15 Jan 2026), known.** The survey and logs come from different people: "800 developers with a survey of 62 professionals" [Q-A-49]. On productivity the two line up: "Perceived productivity gains among AI users are mirrored in" telemetry [Q-A-48]. Logs show "AI users exhibited a much steeper rise of 587 characters" per month [Q-A-50], against 75 for non-users (C-1438 covers the editing-dimension mismatch). Vendor: JetBrains sells AI IDE tools. **Proxy.**
- **METR transcript note (Deng, 17 Feb 2026), known.** An LLM judge estimated "a time savings factor of ~1.5x to ~13x on Claude Code-assisted tasks for 7 METR technical staff in January 2026" [Q-A-39]. Staff's own estimates: "All self-estimates fell below the bootstrapped point estimate, with most falling below the 90% confidence interval." [Q-A-38]. On its face that is *under*estimation, but METR uses it as evidence that the **judge** overestimates: "In most of the 34 validation samples, the judge predicted longer times than humans estimated." [Q-A-40]. Ambiguous: neither side is ground truth. N = 7.
- **Shen & Tamkin (Anthropic Fellows), "How AI Impacts Skill Formation", arXiv 2601.20245 v2 (v1 28 Jan 2026), new.** RCT: "In our main study, 52 participants completed the task, 26 for each of the control and treatment groups." [Q-A-53]. The assistant is GPT-4o [Q-A-54], so Anthropic is not studying its own model. Result: AI use "without delivering significant efficiency gains on average" [Q-A-52]. The quiz-score result is "a reduction in the evaluation score by 17% or two grade points (Cohen’s d = 0.738, p = 0.010)" [Q-A-9]. On perception: "The control group (No AI) reported higher self-reported learning" [Q-A-51]. That matches the measured quiz gap, so participants judged their *learning* in the right direction. Fig. 6 gives the task-time p-value, which isn't quoted here because figure text extracts poorly. Proxy: learning, not productivity. Crowd workers learning a new library. Strength: **Weak** for A.

### Q6 (part A). Has METR 2025 been replicated, reversed or seriously criticised? Peng 2023?

#### METR 2025
- **METR's own follow-up (known): not a replication; METR calls its data unreliable.** Late-2025 study, 57 developers. Returning developers: "we now estimate a speedup of -18% with a confidence interval between -38% and +9%" [Q-A-26]. New developers: "Among newly-recruited developers the estimated speedup is -4%, with a confidence interval between -15% and +9%." [Q-A-27]. In METR's convention a negative "speedup" here means faster (evidence.md C-004). Both intervals include zero. METR's verdict: "we believe that the data from our new experiment gives us an unreliable signal of the current productivity effect of AI tools" [Q-A-28]. METR attributes this to selection, with developers withholding AI-heavy tasks (C-1433). The update **reports no forecast-vs-measured comparison** for the new study. On self-reports it says only: "Some developers self-report very high speedups, though as we documented in our earlier study those estimates can be quite unreliable." [Q-A-29]. METR's Frontier Risk Report later summarised the same RCT as having "found small (~4-20%) productivity benefits" [Q-A-31] with late-2025 agents. Minor inconsistency: the same update page also describes the 2025 result as "a 20% slowdown" [Q-A-30], against "19% longer" elsewhere on the page.
  - **Reading:** the *speed* result has not been reproduced in later conditions, and METR treats the later estimate as a lower bound. The *perception gap* has not been re-measured at all. No later study in the same people shows that developers now judge correctly; none shows they still misjudge either.
- **Kucinskas reanalysis (31 Jul 2025, new; see A2).** The slowdown's significance does not survive bootstrap SEs or quantile regression [Q-A-7]. Large speedups stay ruled out [Q-A-8]. The over-optimism finding is robust [Q-A-6]. Weak (blog), but it uses METR's released data.
- **"cdt", "Modelling variation in the METR Uplift Study", LessWrong, 5 Sep 2026 (new; pseudonymous, not peer reviewed, says it is not associated with METR).** This is a Bayesian meta-analytic reanalysis that borrows between-study variance from Cochrane and economics RCT collections. "The probability of a slowdown is between 66% and 79%." [Q-A-32]. "The study was therefore compatible with both large speedups and slowdowns, even with no further AI progress." [Q-A-33]. Conclusion: "The METR uplift study does not provide strong evidence in the direction of the effect or the magnitude of it." [Q-A-34]. This criticises how far the *speed* result generalises, not the perception gap. Strength: **Weak**.
- **"TFD", "Assessing heterogeneity in METR's late 2025 developer productivity experiment", EA Forum, 14 Mar 2026 (new; linkpost of a personal blog).** Uses METR's released late-2025 data. "When I obtain an estimate for the entire sample that METR makes available I get a sample-wide estimated speedup of 6%." [Q-A-35]. It also finds that tasks developers *predicted* would gain most from AI did gain more: "This produced as estimated AI speedup of 5% when the no-AI estimated time was not larger than the AI one by at least 60 minutes, and a speedup of 12% when the no-AI estimated time was larger by that amount." [Q-A-36]. "as estimated" is the source's typo. No uncertainty is given: "I also focus on estimation rather than characterizing confidence or uncertainty." [Q-A-37]. If it held, this would be mild counter-evidence to A: pre-assignment forecasts carry *relative* information about where AI helps. The 60-minute threshold was chosen after trying others, by the author's own account. Strength: **Weak**.
- **Peer-reviewed replication or critique: not found.** No arXiv or journal paper was found that replicates the 2025 design or reanalyses its perception data. Searches turned up only commentary blogs, which were not used.

#### Peng et al. 2023
- **Independent replication: not found.** The closest later work is Cui et al., three field experiments at Microsoft, Accenture and a Fortune 100 firm (known; MIT draft, later Management Science). It shares authors with Peng (Peng, Demirer) and is Microsoft-tied. It measures tasks completed in real work, not the HTTP-server task. It collects **no perception data** usable for Q1.
- Results in other settings that do not show Peng's speed gain (different designs, not replications): Dear Diary (A3) finds no significant telemetry change after 3 weeks of Copilot in the vendor's own workplace, with a badly underpowered null. Shen & Tamkin (A7) find no significant time saving when learning a new library [Q-A-52].
- Criticism from the paper's own numbers: only 35 of 95 randomised participants answered the speed survey [Q-A-22, Q-A-23], and the perception estimate pools in the control group (C-008, C-075).

### Q7 (part A). Strongest counter-evidence to A, and its weakest point
See next section.

## Strongest counter-evidence per claim

**Claim A: the single strongest counter-evidence is Peng et al. 2023** (A5): participants *underestimated* a measured RCT speedup (35% estimated vs 55.8% faster) [Q-A-20, Q-A-21]. It is the only controlled study in which self-estimates fall *below* measured speed.
- **Its weakest point:** it is not a same-person comparison. The 35% is pooled with control participants who never used Copilot. Only 35 people answered. The units differ (productivity gain vs time reduction). It is one greenfield task. It is vendor-run (Microsoft/GitHub).
- **Runner-up, the only real-work case where measurement backs the perception:** Pereira et al. 2025 (A4). 95.7% of the team reported faster delivery, and JIRA cycle time on AI-tagged tasks fell 23% [Q-A-16, Q-A-17]. Weakest point: no control group, anonymous unlinked surveys, 23 post-survey answers, no test printed, self-selected tagging.
- **Partial counter-evidence inside METR 2025 itself:** developers' task-time forecasts correlate 0.64 with actual time [Q-A-4]. TFD's reanalysis of METR's late-2025 data suggests forecasts point to where AI helps more [Q-A-36]. So "misjudge" is narrow: it concerns the *size and sign of the AI effect*, not judgement of work in general.

**Claim A's own weakest point:** the overestimate in the *same people* rests on one RCT with 16 developers on early-2025 tools. Kucinskas confirms it on the same data, but no later study has re-measured it. METR's late-2025 follow-up reports no perception comparison, and its speed estimate is self-declared unreliable [Q-A-28]. The other same-person studies (Dear Diary, Stray) show *no link* rather than *overestimation*, and both use weak output proxies or underpowered nulls. **For founders, nothing was found**: no study compares founders' own productivity estimates with measured output (unchanged since r5).

## Replications and criticism

| Target | Later work | Type | What it does to the claim |
| --- | --- | --- | --- |
| METR 2025 speed result | METR uplift update, Feb 2026 (known) | Same team, new sample | Not replicated: −18% and −4% "speedup" with CIs crossing zero; METR calls the data unreliable [Q-A-26 to Q-A-28] |
| METR 2025 speed result | Kucinskas, Jul 2025 (new) | Independent reanalysis, same data | Slowdown significance fragile; large speedups still ruled out [Q-A-7, Q-A-8] |
| METR 2025 perception gap | Kucinskas, Jul 2025 (new) | Independent reanalysis, same data | Overestimation robust [Q-A-6] |
| METR 2025 generalisability | cdt, LessWrong, Sep 2026 (new) | Bayesian reanalysis | P(slowdown) 66–79%; compatible with large speedups or slowdowns [Q-A-32, Q-A-33] |
| METR late-2025 data | TFD, EA Forum, Mar 2026 (new) | Heterogeneity reanalysis | 6% sample-wide; forecast-flagged tasks 12% vs 5% [Q-A-35, Q-A-36]; no uncertainty |
| Peng 2023 | none independent | – | Not found. Cui et al. (known) is a related field study by overlapping authors, not a replication |

No peer-reviewed replication or critique of either study was found.

## 2026 studies
- Murphy-Hill, Butler & Savelieva, arXiv 2607.01418 (1 Jul 2026), new
- Shen & Tamkin, arXiv 2601.20245 (28 Jan 2026), new
- "cdt", LessWrong reanalysis (5 Sep 2026), new, blog
- "TFD", EA Forum heterogeneity reanalysis (14 Mar 2026), new, blog
- METR uplift update (24 Feb 2026), known; METR transcript note (17 Feb 2026), known; METR Frontier Risk Report (19 May 2026), known; Sergeyuk et al. arXiv 2601.10258 (15 Jan 2026), known

## Studies that would change the conclusion
1. **A pre-registered RCT with ≥200 developers on current agents** that collects per-task forecasts and post hoc speedup estimates alongside measured time (or telemetry), in real work. If the perception gap shrank or reversed, A would fall.
2. **A same-person link between founders' self-reported AI productivity and their measured output** (commits shipped, features released, revenue events), e.g. METR's May 2026 survey respondents linked to their public repositories, or an accelerator cohort with telemetry.
3. **A large telemetry-linked survey inside one company** (not anonymous) that tests whether each engineer's self-reported time saved predicts their own change in merged work or cycle time, with a printed correlation and interval. JetBrains' token-spend study (arXiv 2611.13396) collected both, but its survey "could not be linked to individual telemetry records" (not quoted in the table; checked but not used).

## Quote table

| Q-A-1 | METR: developers forecast −24% time | developers forecast that allowing AI will reduce completion time by 24% | metr.org_Early_2025_AI_Experienced_OS_Devs_Study_paper.pdf | https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf |
| Q-A-2 | METR: post hoc estimate −20% | After completing the study, developers estimate that allowing AI reduced completion time by 20%. | metr.org_Early_2025_AI_Experienced_OS_Devs_Study_paper.pdf | https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf |
| Q-A-3 | METR: measured +19% time | we find that allowing AI actually increases completion time by 19% | metr.org_Early_2025_AI_Experienced_OS_Devs_Study_paper.pdf | https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf |
| Q-A-4 | METR: forecast vs actual time r = 0.64 | the Pearson correlation between the time developers forecast AI-allowed issues taking and the actual time they take is 0.64 | metr.org_Early_2025_AI_Experienced_OS_Devs_Study_paper.pdf | https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf |
| Q-A-5 | METR: calibrated on task time, reversed on AI | developers are broadly well-calibrated on the relative amount of time that issues will take, but their expectations regarding the usefulness of AI assistance are reversed | metr.org_Early_2025_AI_Experienced_OS_Devs_Study_paper.pdf | https://metr.org/Early_2025_AI_Experienced_OS_Devs_Study-paper.pdf |
| Q-A-6 | Kucinskas: overestimation robust | Developers consistently overestimated the benefits provided by AI coding tools | inexactscience.substack.com_p_are_ai_coding_tools_slowing_you_down | https://inexactscience.substack.com/p/are-ai-coding-tools-slowing-you-down |
| Q-A-7 | Kucinskas: slowdown not significant with bootstrap SEs | using bootstrap standard errors, the negative productivity impact is no longer statistically significant | inexactscience.substack.com_p_are_ai_coding_tools_slowing_you_down | https://inexactscience.substack.com/p/are-ai-coding-tools-slowing-you-down |
| Q-A-8 | Kucinskas: large speedups ruled out | across all analyses, the 95% confidence intervals consistently rule out large positive productivity effects | inexactscience.substack.com_p_are_ai_coding_tools_slowing_you_down | https://inexactscience.substack.com/p/are-ai-coding-tools-slowing-you-down |
| Q-A-9 | Shen & Tamkin: quiz score −17% | a reduction in the evaluation score by 17% or two grade points (Cohen’s d = 0.738, p = 0.010) | arxiv.org_pdf_2601.20245v2 | https://arxiv.org/pdf/2601.20245v2 |
| Q-A-10 | Dear Diary: no telemetry change | No significantly significant changes were seen in telemetery | arxiv.org_pdf_2410.18334v1 | https://arxiv.org/pdf/2410.18334v1 |
| Q-A-11 | Dear Diary: no significant DiD | AI tool made no statistically significant difference to developer | arxiv.org_pdf_2410.18334v1 | https://arxiv.org/pdf/2410.18334v1 |
| Q-A-12 | Dear Diary: code changes DiD, p, power | CodeChanges -89.9 0.5 0.06 | arxiv.org_pdf_2410.18334v1 | https://arxiv.org/pdf/2410.18334v1 |
| Q-A-13 | Dear Diary: most common perceived change is time saved | common response was that using AI coding tools saved time and/or | arxiv.org_pdf_2410.18334v1 | https://arxiv.org/pdf/2410.18334v1 |
| Q-A-14 | Dear Diary: N = 106 | which gives us a Final Population of 106 | arxiv.org_pdf_2410.18334v1 | https://arxiv.org/pdf/2410.18334v1 |
| Q-A-15 | Pereira: JIRA supports perceptions | JIRA supports the practitioners’ perceptions of SDP speed. | escholarship.org_content_qt59h2f5hs_qt59h2f5hs.pdf | https://escholarship.org/content/qt59h2f5hs/qt59h2f5hs.pdf |
| Q-A-16 | Pereira: 23% cycle-time reduction | from JIRA shows a 23% reduction in cycle time. | escholarship.org_content_qt59h2f5hs_qt59h2f5hs.pdf | https://escholarship.org/content/qt59h2f5hs/qt59h2f5hs.pdf |
| Q-A-17 | Pereira: 95.7% reported faster | of GenAI, the majority of participants (95.7%, 22/23) reported | escholarship.org_content_qt59h2f5hs_qt59h2f5hs.pdf | https://escholarship.org/content/qt59h2f5hs/qt59h2f5hs.pdf |
| Q-A-18 | Pereira: reduction matched perceptions | This actual reduction matched the perceptions of many | escholarship.org_content_qt59h2f5hs_qt59h2f5hs.pdf | https://escholarship.org/content/qt59h2f5hs/qt59h2f5hs.pdf |
| Q-A-19 | Pereira: pre-survey N = 66 | Sixty-six people answered this survey | escholarship.org_content_qt59h2f5hs_qt59h2f5hs.pdf | https://escholarship.org/content/qt59h2f5hs/qt59h2f5hs.pdf |
| Q-A-20 | Peng: 55.8% faster | the treated group completed the task 55.8% faster | arxiv.org_pdf_2302.06590 | https://arxiv.org/pdf/2302.06590 |
| Q-A-21 | Peng: 35% estimate is an underestimate | participants in both treated and control groups estimated a 35% increase in productivity, which is an underestimation compared with the 55.8% increase in their revealed productivity | arxiv.org_pdf_2302.06590 | https://arxiv.org/pdf/2302.06590 |
| Q-A-22 | Peng: survey completers | developers from both the treated and control groups completed the task and survey | arxiv.org_pdf_2302.06590 | https://arxiv.org/pdf/2302.06590 |
| Q-A-23 | Peng: 45 treated, 50 control | with 45 in the treated group and 50 in control | arxiv.org_pdf_2302.06590 | https://arxiv.org/pdf/2302.06590 |
| Q-A-24 | Stray: no strong correlation | Our quantitative analysis found no strong correlation between a developer’s change in weekly commits and their self-reported productivity change from the survey. | arxiv.org_html_2509.20353v2 | https://arxiv.org/html/2509.20353v2 |
| Q-A-25 | Stray: N = 39 linked developers | The cleaned dataset consisted of 26,317 commits from 703 repositories spread across 39 developers: 25 Copilot users and 14 non-users. | arxiv.org_html_2509.20353v2 | https://arxiv.org/html/2509.20353v2 |
| Q-A-26 | METR update: returning devs −18% | we now estimate a speedup of -18% with a confidence interval between -38% and +9% | metr.org_blog_2026_02_24_uplift_update_ | https://metr.org/blog/2026-02-24-uplift-update/ |
| Q-A-27 | METR update: new devs −4% | Among newly-recruited developers the estimated speedup is -4%, with a confidence interval between -15% and +9%. | metr.org_blog_2026_02_24_uplift_update_ | https://metr.org/blog/2026-02-24-uplift-update/ |
| Q-A-28 | METR update: data unreliable | we believe that the data from our new experiment gives us an unreliable signal of the current productivity effect of AI tools | metr.org_blog_2026_02_24_uplift_update_ | https://metr.org/blog/2026-02-24-uplift-update/ |
| Q-A-29 | METR update: self-reports unreliable | Some developers self-report very high speedups, though as we documented in our earlier study those estimates can be quite unreliable. | metr.org_blog_2026_02_24_uplift_update_ | https://metr.org/blog/2026-02-24-uplift-update/ |
| Q-A-30 | METR update describes 2025 result as 20% | METR previously published a paper which found the use of AI tools caused a 20% slowdown | metr.org_blog_2026_02_24_uplift_update_ | https://metr.org/blog/2026-02-24-uplift-update/ |
| Q-A-31 | METR risk report: late-2025 RCT ~4–20% benefit | using late 2025 public agents found small (~4-20%) productivity benefits | metr.org_risk_report_feb_mar_2026.pdf | https://metr.org/risk-report-feb-mar-2026.pdf |
| Q-A-32 | cdt: P(slowdown) 66–79% | The probability of a slowdown is between 66% and 79%. | lesswrong.com_posts_XjB4w3zDWLH8xQudq_modelling_variation_in_the_metr_uplift_study | https://www.lesswrong.com/posts/XjB4w3zDWLH8xQudq/modelling-variation-in-the-metr-uplift-study |
| Q-A-33 | cdt: compatible with speedups and slowdowns | The study was therefore compatible with both large speedups and slowdowns, even with no further AI progress. | lesswrong.com_posts_XjB4w3zDWLH8xQudq_modelling_variation_in_the_metr_uplift_study | https://www.lesswrong.com/posts/XjB4w3zDWLH8xQudq/modelling-variation-in-the-metr-uplift-study |
| Q-A-34 | cdt: no strong evidence on direction | The METR uplift study does not provide strong evidence in the direction of the effect or the magnitude of it. | lesswrong.com_posts_XjB4w3zDWLH8xQudq_modelling_variation_in_the_metr_uplift_study | https://www.lesswrong.com/posts/XjB4w3zDWLH8xQudq/modelling-variation-in-the-metr-uplift-study |
| Q-A-35 | TFD: sample-wide 6% speedup | When I obtain an estimate for the entire sample that METR makes available I get a sample-wide estimated speedup of 6%. | forum.effectivealtruism.org_posts_jvrZ3gHYGj59Wa7z8_assessing_heterogeneity_in_metr_s_late_2025_developer | https://forum.effectivealtruism.org/posts/jvrZ3gHYGj59Wa7z8/assessing-heterogeneity-in-metr-s-late-2025-developer |
| Q-A-36 | TFD: forecast-flagged tasks 12% vs 5% | This produced as estimated AI speedup of 5% when the no-AI estimated time was not larger than the AI one by at least 60 minutes, and a speedup of 12% when the no-AI estimated time was larger by that amount. | forum.effectivealtruism.org_posts_jvrZ3gHYGj59Wa7z8_assessing_heterogeneity_in_metr_s_late_2025_developer | https://forum.effectivealtruism.org/posts/jvrZ3gHYGj59Wa7z8/assessing-heterogeneity-in-metr-s-late-2025-developer |
| Q-A-37 | TFD: no uncertainty reported | I also focus on estimation rather than characterizing confidence or uncertainty. | forum.effectivealtruism.org_posts_jvrZ3gHYGj59Wa7z8_assessing_heterogeneity_in_metr_s_late_2025_developer | https://forum.effectivealtruism.org/posts/jvrZ3gHYGj59Wa7z8/assessing-heterogeneity-in-metr-s-late-2025-developer |
| Q-A-38 | METR note: self-estimates below judge | All self-estimates fell below the bootstrapped point estimate, with most falling below the 90% confidence interval. | metr.org_notes_2026_02_17_exploratory_transcript_analysis_for_estimating_time_savings_from_coding_agents_ | https://metr.org/notes/2026-02-17-exploratory-transcript-analysis-for-estimating-time-savings-from-coding-agents/ |
| Q-A-39 | METR note: 1.5x–13x for 7 staff | This method estimates a time savings factor of ~1.5x to ~13x on Claude Code-assisted tasks for 7 METR technical staff in January 2026 | metr.org_notes_2026_02_17_exploratory_transcript_analysis_for_estimating_time_savings_from_coding_agents_ | https://metr.org/notes/2026-02-17-exploratory-transcript-analysis-for-estimating-time-savings-from-coding-agents/ |
| Q-A-40 | METR note: judge longer than humans | In most of the 34 validation samples, the judge predicted longer times than humans estimated. | metr.org_notes_2026_02_17_exploratory_transcript_analysis_for_estimating_time_savings_from_coding_agents_ | https://metr.org/notes/2026-02-17-exploratory-transcript-analysis-for-estimating-time-savings-from-coding-agents/ |
| Q-A-41 | Anthropic: 50% self-report vs 67% merged PRs | This roughly corroborates the 67% increase in merged pull requests—i.e. successfully incorporated changes to code—per engineer per day we saw when we adopted Claude Code across our Engineering org | anthropic.com_research_how_ai_is_transforming_work_at_anthropic | https://www.anthropic.com/research/how-ai-is-transforming-work-at-anthropic |
| Q-A-42 | Anthropic: self-reported +50% | now, they use Claude in 59% of their work and achieve +50% productivity gains from it on average | anthropic.com_research_how_ai_is_transforming_work_at_anthropic | https://www.anthropic.com/research/how-ai-is-transforming-work-at-anthropic |
| Q-A-43 | Anthropic: N = 132, Aug 2025 | in August 2025 we surveyed 132 Anthropic engineers and researchers | anthropic.com_research_how_ai_is_transforming_work_at_anthropic | https://www.anthropic.com/research/how-ai-is-transforming-work-at-anthropic |
| Q-A-44 | Anthropic: social desirability caveat | since responses were not anonymous and all participants are Anthropic employees, respondents may have inflated positive assessments of Claude | anthropic.com_research_how_ai_is_transforming_work_at_anthropic | https://www.anthropic.com/research/how-ai-is-transforming-work-at-anthropic |
| Q-A-45 | Microsoft CLI: +24% PRs/engineer/day | CausalImpact estimates a +24.0% lift in PRs/engineer/day over the post-period [95% CI +14.5%, +33.7%] | arxiv.org_pdf_2607.01418v1 | https://arxiv.org/pdf/2607.01418v1 |
| Q-A-46 | Microsoft CLI: 609 unlinked survey responses | From the 609 responses, an author identified recurring themes | arxiv.org_pdf_2607.01418v1 | https://arxiv.org/pdf/2607.01418v1 |
| Q-A-47 | Microsoft CLI: survey echoes lift | Survey responses echo this lift directly | arxiv.org_pdf_2607.01418v1 | https://arxiv.org/pdf/2607.01418v1 |
| Q-A-48 | JetBrains: perception mirrored in typing | Perceived productivity gains among AI users are mirrored in | arxiv.org_pdf_2601.10258v1 | https://arxiv.org/pdf/2601.10258v1 |
| Q-A-49 | JetBrains: logs and survey are different people | 800 developers with a survey of 62 professionals | arxiv.org_pdf_2601.10258v1 | https://arxiv.org/pdf/2601.10258v1 |
| Q-A-50 | JetBrains: +587 characters/month for AI users | AI users exhibited a much steeper rise of 587 characters | arxiv.org_pdf_2601.10258v1 | https://arxiv.org/pdf/2601.10258v1 |
| Q-A-51 | Shen & Tamkin: no-AI group reported more learning | The control group (No AI) reported higher self-reported learning | arxiv.org_pdf_2601.20245v2 | https://arxiv.org/pdf/2601.20245v2 |
| Q-A-52 | Shen & Tamkin: no significant efficiency gain | without delivering significant efficiency gains on average | arxiv.org_pdf_2601.20245v2 | https://arxiv.org/pdf/2601.20245v2 |
| Q-A-53 | Shen & Tamkin: N = 52 | In our main study, 52 participants completed the task, 26 for each of the control and treatment groups. | arxiv.org_pdf_2601.20245v2 | https://arxiv.org/pdf/2601.20245v2 |
| Q-A-54 | Shen & Tamkin: GPT-4o assistant | base model used for this assistant is GPT-4o | arxiv.org_pdf_2601.20245v2 | https://arxiv.org/pdf/2601.20245v2 |

## New primary sources

1. "Dear Diary: A randomized controlled trial of Generative AI coding tools in the workplace", Jenna Butler (Microsoft), v1 24 Oct 2024, https://arxiv.org/pdf/2410.18334v1
2. "Exploring GenAI in Software Development: Insights from a Case Study in a Large Brazilian Company", Guilherme Vaz Pereira, ICSE-SEIP 2025 (eScholarship copy dated 2025-05-03), https://escholarship.org/content/qt59h2f5hs/qt59h2f5hs.pdf
3. "Adoption and Impact of Command-Line AI Coding Agents: A Study of Microsoft's Early 2026 Rollout of Claude Code and GitHub Copilot CLI", Emerson Murphy-Hill, v1 1 Jul 2026, https://arxiv.org/pdf/2607.01418v1
4. "How AI Impacts Skill Formation", Judy Hanwen Shen, v1 28 Jan 2026 (v2 quoted), https://arxiv.org/pdf/2601.20245v2
5. "How AI is transforming work at Anthropic", Anthropic Societal Impacts team, 2 Dec 2025, https://www.anthropic.com/research/how-ai-is-transforming-work-at-anthropic
6. "Are AI coding tools slowing you down? Revisiting the data from METR's productivity study", Simas Kucinskas, 31 Jul 2025 (blog reanalysis), https://inexactscience.substack.com/p/are-ai-coding-tools-slowing-you-down
7. "Modelling variation in the METR Uplift Study", "cdt" (pseudonymous), 5 Sep 2026 (blog reanalysis), https://www.lesswrong.com/posts/XjB4w3zDWLH8xQudq/modelling-variation-in-the-metr-uplift-study
8. "Assessing heterogeneity in METR's late 2025 developer productivity experiment", "TFD", 14 Mar 2026 (blog reanalysis, EA Forum linkpost), https://forum.effectivealtruism.org/posts/jvrZ3gHYGj59Wa7z8/assessing-heterogeneity-in-metr-s-late-2025-developer

Items 6–8 are blog reanalyses of METR's released data, not peer reviewed. Count them as primary analyses only if the run accepts non-peer-reviewed reanalyses.

## Unreachable
- `forum.nunosempere.com` mirror of the TFD post: HTTP 522. The same post was fetched from the original EA Forum URL instead.

## Not covered
- **Fetched, checked and not used:** ANZ Bank Copilot study (arXiv 2402.05636 v2). Its "productivity" is self-reported time on challenges, with no perceived-vs-measured comparison. Agarwal et al., JetBrains token spend (arXiv 2611.13396 v1): the survey is anonymous and not linked to telemetry. Stewart et al., Figma Make RCT (arXiv 2609.26725 v1): product design, not coding. Vilas Boas et al. one-person squad (arXiv 2605.18461) and Lobentanzer (arXiv 2602.20292): only the abs pages were fetched; one is a single case study and the other a review.
- **Not fetched:** Weisz et al. IBM (arXiv 2412.06603). Per its abstract page as seen in search, it has no telemetry, so it can't compare perception with measurement. Meta's Diff Authoring Time paper (arXiv 2503.10977) validates DAT against self-reports, but not for AI tools as far as the search showed; unverified.
- **Founders:** no study comparing founders' self-estimates with measured output was found (consistent with r5).
- Vaithilingam 2022 (known) is not re-quoted; see evidence.md C-084.

---

# r7 part B: counter-evidence for claims B and C

Worker B, 2026-11-16. Claims: **(B)** AI-heavy builders ship more code without better business results; **(C)** cheaper building crowds out customer validation. Questions 2, 3, 6 (Faros), 7 (B and C).

Short version: the best counter-evidence to both claims comes from one study already in evidence.md, read for outcomes earlier runs did not use. Kim, Kim & Koning's startup RCT finds more building **and** more paying customers, with no measurable drop in customer-facing tasks and no change in pivoting. No study ties measured AI *coding* use to customers or revenue in the same team. Faros's "paradox" has been partly reversed **by Faros itself** (2026: epics +66.2%; Q3 2026: deployments up again, incidents per PR +14.5% instead of +242.7%). No independent published critique of Faros was found.

## Findings by question

### Question 2: do output gains carry through to releases, customers, revenue or retention in the same teams or companies?

**Direct evidence (measured AI *coding* use → customers or revenue, same team): not found.** The studies below either measure a business outcome with a broader AI treatment, or measure AI coding with delivery outcomes only. Two of the known studies point the other way (they support claim B); they are listed so the picture isn't one-sided.

#### 2.1 Kim, Kim & Koning, "Mapping AI into Production: A Field Experiment on Firm Performance" (known: "Kim, Kim & Koning (SSRN 6513481)")
- **Design:** field RCT inside a virtual accelerator; treated firms got information on how other firms reorganised production around AI. "Across 515 high-growth startups, we run a field experiment" (Q-B-1). 507 firms filed at least one weekly report (Q-B-8 table notes).
- **What "AI" means:** AI across the production process, **not specifically coding**. The extra use cases are mostly in product development and strategy; coding is part of it, but code output is not measured.
- **Population / team size:** early-stage startups; "The median firm was founded in 2024 with a team of four." (Q-B-5). **This is a ≤10-person population.**
- **Years:** 2025–2026 cohort; working paper dated 30 March 2026. **Funder:** "The authors gratefully acknowledge financial support from INSEAD." (Q-B-11). Not vendor-funded; both arms received accelerator API credits from model vendors (known, C-147).
- **Outcomes and definitions:** milestones self-reported in weekly founder surveys (launched product, has paying customers, revenue, investment). Unit: per firm, over the post-baseline weeks.
- **Key numbers:** "Treated firms complete 12% more tasks, are 18% more likely to acquire paying customers, and generate 1.9x higher revenue." (Q-B-2). Paying customers: "11 percentage points (18%) more likely to have acquired paying customers (p < 0.01)" (Q-B-4). Revenue is weaker: "Treated firms generate 1.9× higher total revenue on average (log(x + 1) coefficient 0.65, p < 0.1)" (Q-B-3). Product launch +4.7 pp at p < 0.1, and investment shows no significant effect (the same paragraph; not quoted).
- **Baseline:** control arm in the same RCT.
- **Strength: Strong** by the rubric (RCT, N = 515, not vendor-funded, customer effect p < 0.01). **Relevance is a proxy**: the treatment is AI-use information across functions, code output is never measured, outcomes are self-reported over about 10 weeks, and revenue is only p < 0.1.

#### 2.2 Gupta, Qian, Simintzi & Sun, "Generative AI and Entrepreneurship" (known: "Gupta et al. (AFA 2026 draft)"; cited here in its NBER conference version of 14 April 2026)
- **Design:** difference-in-differences around ChatGPT's release; quarterly panel of 94,789 US startups founded 2018–2021. Pre-trends are reported only for employment (Q-B-52).
- **What "AI" means:** **occupational GenAI exposure** of the workforce, not measured AI coding use: "Firm-level Gen AI exposure is constructed by integrating each firm's pre-ChatGPT occupational distribution with occupation-specific estimates of Gen AI automation potential from Eisfeldt et al. (2023)." (Q-B-18).
- **Team size:** "On average, these firms employ 11 workers, raise $3 million in external funding, and generate $700,000 in annual revenue." (Q-B-15). Close to the ≤10 range, but no split for small teams.
- **Funder:** none stated; only seminar thanks. Not vendor-run.
- **Key numbers (output and sales):** "firms more exposed to Gen AI experienced a 64% increase in productivity as measured by GitHub contributions, along with a 20% higher likelihood of achieving top-quartile overall and per-employee sales relative to the pre-period mean." (Q-B-12). The body and Table 7 say **quintile**, not quartile: "the probability of being in the top quintile of sales rose by about 25% (Column (2))" (Q-B-13). So the abstract and the table disagree on quartile vs quintile.
- **Significance:** the sales coefficients are p < 0.01 (Table 7 Panel B). The GitHub output coefficient in the preferred column is only p < 0.1: "1(Post) × GenAI Exposure 0.437 0.494* 0.492** 0.558**" (Q-B-14).
- **Same companies?** Only partly. Output and sales come from **different matched subsets**: "This procedure links 18,947 startups to GitHub, corresponding to a 20.0% match rate." (Q-B-16) vs "This procedure links 43,250 startups to Data Axle, corresponding to a 45% match rate." (Q-B-17). The sales outcome is a coarse top-quintile indicator.
- **Strength: Moderate.** Credible quasi-experiment, large N, independent, sales result significant; but the treatment is exposure rather than use, which the rubric's "controlled" test does not cover, and output and sales are measured on different subsets.

#### 2.3 Demirer, Musolff & Yang, NBER w35275 (known): supports claim B
- Matched event study, more than 500,000 GitHub developers with AI usage telemetry (revised September 2026 version). AI = AI coding tools (autocomplete, interactive agents, async agents).
- "the 240% cumulative effect falls to 80% for the number of projects, and to 30% for actual releases." (Q-B-19). App marketplaces: "finding a sharp increase in the number of new apps but no increase in total usage." (Q-B-20).
- Releases do rise 30% in the same developers, so output partly carries through to releases; usage does not, and that part is aggregate, not per developer. Microsoft-data and co-author ties as noted in evidence.md. Rated as in evidence.md.

#### 2.4 Chen & Stratton (known): supports claim B
- Staggered DiD on 655 firms (Jellyfish data). Delivery outcome = Jira issues and epics, not customers. "The effects from AI assistants are near zero, at −1.5% on issues and 3.4% on epics." (Q-B-21). evidence.md already notes the agent estimates are imprecise, not proven nulls (C-138). Large firms, not small teams.

#### 2.5 DORA 2025, "State of AI-assisted Software Development" (Google; new)
- **Design:** cross-sectional survey plus interviews; structural model with standardized betas. "This year, a total of 4,867" respondents (Q-B-22). Survey fielded 13 June–21 July 2025.
- **What "AI" means:** an AI adoption factor (reliance, trust, reflexive use) for AI at work in general; for most respondents this is mainly coding assistance, but it is not measured as coding use.
- **Outcomes:** all self-reported. Organizational performance items include "Increased number of customers" and "Customer satisfaction" (Q-B-24); product performance is the respondent's rating of their primary service.
- **Key result (for the counter side):** "AI’s relationship with product … performance has shifted from … neutral to positive" (Q-B-23); the report also lists higher organizational performance and higher throughput for higher AI adoption. **For the claim:** "instability still has … significant detrimental effects … on crucial outcomes like product … performance and burnout," (Q-B-27). 2024 comparison, for the record: an estimated 1.5% throughput reduction and 7.2% instability increase per 25% more AI adoption (Q-B-26).
- **Effect sizes:** shown only on a chart (89% credible intervals); the saved text prints no numeric coefficients, so none are reported here.
- **Causal caveat, in the report's own words:** "Although we try to do the work to create the conditions to speak causally, we don’t want to give false assurances that we understand the underlying causal structure." (Q-B-25).
- **Team size:** organization size only: "1 - 10 employees 5.3%" and "Self-employed 1.6%" (Q-B-28); no results split by size.
- **Vendor:** Google runs DORA and sells Gemini Code Assist; the report has platinum and gold sponsors.
- **Strength: Weak** (self-reported cross-sectional survey; vendor-run; no printed effect sizes).

#### 2.6 Jellyfish, "Are AI coding tools making companies more productive?" (blog, 10 Mar 2026; new)
- **Design:** cross-sectional comparison of company cohorts by share of frequent AI users; "700+ companies and 200,000 engineers over the last 13 weeks, November 2025 to January 2026" (Q-B-30). AI = AI coding tools.
- **Outcome:** epics shipped per 100 engineers (Jira), with median epic size checked as constant (six tasks).
- **Key number:** "we found that the volume of epics shipped increases with the level of AI adoption, up to a 56% boost comparing the top cohort to the bottom" (Q-B-29). No significance, no controls, no CI printed.
- **Note:** Chen & Stratton use **Jellyfish data** with a staggered DiD and find epics near zero for assistants (Q-B-21). Same data source, different method, different answer: the cross-section likely picks up which companies adopt.
- **Vendor:** Jellyfish sells engineering analytics and an "AI Impact" product. **Strength: Weak.**

#### 2.7 Faros AI 2026, "The Acceleration Whiplash" (known as "Faros 2026"; full PDF read here)
- **Design:** vendor telemetry; per team, percentage change between "the two quarters of lowest AI adoption and the two quarters of highest AI adoption within the observation period" (Q-B-34). No control group. 22,000 developers, 4,000+ teams. AI = coding assistants and agents.
- **Delivery outcomes (counter side):** "A 66.2% increase in epics completed per developer suggests AI is enabling teams to complete larger bodies of work, not just individual tasks." (Q-B-32).
- **Same report, claim side:** "For the subset of organizations that instrument deployment frequency (approximately 10% of the dataset), deployments per week are down 11.7%." (Q-B-31). **Correction for evidence.md C-012:** the "−11.7% weekly deployments" figure marked "Not in source" against the blog page **is in the full PDF**, measured on about 10% of the dataset.
- **Strength: Weak** (vendor, before-and-after without a control group, only significant metrics reported: see Q6).

#### 2.8 Fang, Yuan, Zhang, Donati & Sarvary, "Generative AI and Firm Productivity: Field Experiments in Online Retail" (arXiv 2510.12049v1, 14 Oct 2025; new)
- **AI = AI in the product** (GenAI features in seven consumer-facing workflows), **not AI coding.** It is included only as a contrast: business-outcome RCTs exist for AI in the product, not for AI coding.
- Randomized field experiments "involving millions of users and products at a leading cross-border online retail platform" (Q-B-42). "We find that GenAI adoption significantly increases sales, with treatment effects ranging from 0% to 16.3%, depending on GenAI’s marginal contribution relative to existing firm practices." (Q-B-41).
- Funding: Chinese national science grants for two authors; the platform is anonymous and ran the experiments. **Strength: Strong for AI in the product; not evidence on claim B.**

#### 2.9 Humlum & Vestergaard, "Still Waters, Rapid Currents" (RFBerlin DP 078/26, March 2026; first circulated 2025 as "Large Language Models, Small Labor Market Effects"; new)
- Danish surveys linked to administrative records; difference-in-differences; occupations include software developers. AI = general chatbots, not coding tools specifically. Funded by "the Center for Applied Artificial Intelligence and the Polsky Center for Entrepreneurship and Innovation" (Q-B-51); not vendor-funded.
- Worker-level result that **supports** "gains don't surface": "we estimate precise null effects on earnings and recorded hours at both the worker and workplace levels, ruling out effects larger than 2% two years after the launch of ChatGPT." (Q-B-44). This is earnings and hours, not firm revenue.

**Small teams (≤10):** only Kim, Kim & Koning (median team of four) measures a business outcome in a ≤10 population, and its treatment is not AI coding. Gupta et al. (mean 11 employees) uses exposure, not use. DORA has 5.3% of respondents in 1–10-person organizations but no split. **For solo founders: not found.**

### Question 3: does AI coding free time that goes to customers, experiments or validation; faster pivots or kills?

**Direct evidence for AI *coding* specifically: not found.** The closest evidence:

#### 3.1 Kim, Kim & Koning (known; outcome not used by earlier runs)
- Each weekly task was hand-coded as internal (building, prototyping, research) or external: "external tasks – tasks involving people or organizations outside the venture (e.g. customer interviews, investor meetings, sales outreach)" (Q-B-9).
- **Result:** "Treated firms complete approximately 2.2 more internal tasks relative to a control mean of 9.8, a 22% increase (p < 0.01), with no statistically significant difference in external task completion (Table 3)." (Q-B-6). Table 3: "Treatment 2.276** 0.076 2.201*** (1.030) (0.636) (0.667)" (Q-B-8), i.e. external tasks +0.076 (SE 0.636) on a control mean of 8.739.
- **Interval:** not printed. A 95% normal-approximation interval is about −1.17 to +1.32 external tasks (calculated), i.e. roughly −13% to +15% of the control mean (calculated). That rules out a large crowd-out in this sample but not a small one. No power or MDE figure printed.
- **Pivots:** "The coefficient on pivoting is positive but statistically insignificant (0.057, p > 0.1)" (Q-B-10). No standard error in the quoted text; no MDE printed.
- **Caveat the authors give:** "the accelerator provided identical opportunities to meet investors and potential customers across all firms, so we would not expect external tasks to differ." (Q-B-7). External tasks mix customer interviews with investor meetings; counts are self-reported tasks, not hours.
- **Reading:** more building came **with** more paying customers and **without** fewer customer-facing tasks. That is evidence against crowd-out, but it doesn't show that freed time went to customers either. **Strength: Moderate** for a null (RCT, N = 507, independent; interval not printed).

#### 3.2 Humlum & Vestergaard (new): where saved time goes (proxy)
- "most chatbot users (85%) report reallocating time savings from AI chatbots to other job tasks." (Q-B-43); "By contrast, fewer than 10% report taking additional breaks or leisure, and about 30% spend more time on the same tasks they initially saved time on." (Q-B-45).
- Self-reported; employees, not founders; chatbots in general. The "other tasks" are not split into customer work. **Proxy. Weak** for this question (survey).

#### 3.3 Dillon, Jaffe, Immorlica & Stanton, "Shifting Work Patterns with Generative AI" (arXiv 2504.11436v4; v1 April 2025; new)
- RCT: "We present evidence from a field experiment across 66 firms and 7,137 knowledge workers." (Q-B-46). AI = Microsoft 365 Copilot (email, meetings, documents), **not coding**. Vendor-run: "Between September 2023 and October 2024, Microsoft partnered with 66 large firms to run a cross-industry field experiment" (Q-B-50); three of four authors are at Microsoft Research.
- Time saved on email did not move into meetings: "The ITT results rule out effect sizes outside of the interval between -0.01 and 0.21 hours for Teams meetings relative to a mean of 5.22 hours per week." (Q-B-47); "Apart from these individual time savings, we do not detect shifts in the quantity or composition of workers’ tasks resulting from individual-level AI provision." (Q-B-48).
- **Proxy only** (not coding, not founders, not customers). It neither supports nor refutes C. Moderate by the rubric (RCT, large N, but vendor-run).

#### 3.4 Daniotti, Wachs, Feng & Neffke, "Who is using AI to code?" (arXiv 2506.08945v2; v1 10 Jun 2025; published in Science 2026; new)
- Classifier on 30 million+ GitHub commits; AI = AI-written Python functions. "We estimate that quarterly output, measured in online code contributions, has increased by 3.6% because of this." (Q-B-53). "Our evidence suggests that programmers using AI may also more readily expand into new domains of software development." (Q-B-49).
- **Technical exploration (new libraries), not customer experimentation.** Proxy only. Funded by Austrian (FFG) and Hungarian (OTKA) research grants.

**A/B-test volume:** not found as a measured study. **Pivot rates:** only Kim, Kim & Koning's null coefficient (3.1). **Founders' time split:** not found; METR's unanalysed May 2026 survey remains the closest dataset (known).

### Question 6 (B's part): Faros "AI Productivity Paradox" replicated, reversed or criticised?

See the next-but-one section.

### Question 7 (B's part)

See the next section.

## Strongest counter-evidence per claim

**Claim B (more code, no better business results).**
- **Strongest:** Kim, Kim & Koning's RCT, 515 startups with a median team of four: treated firms were 11 pp (18%) more likely to win paying customers (p < 0.01) while completing 22% more internal (building) tasks (Q-B-4, Q-B-6). Runner-up: Gupta et al., top-quintile sales up about 25% in GenAI-exposed startups (Q-B-13).
- **Weakest point:** neither measures AI **coding**, and neither measures business results against measured code output in the same firms. Kim, Kim & Koning's treatment is information about AI use across functions, outcomes are self-reported over about 10 weeks, and revenue is only p < 0.1 (Q-B-3). Gupta et al. measures exposure, not use, takes output and sales from different matched subsets (Q-B-16, Q-B-17), and its output effect is only p < 0.1 (Q-B-14). Meanwhile the two studies that do measure AI coding with delivery outcomes (Demirer; Chen & Stratton, both known) support the claim: attenuation to releases, flat epics, no usage gain.

**Claim C (cheaper building crowds out customer validation).**
- **Strongest:** Kim, Kim & Koning again: no significant change in external tasks (customer interviews, investor meetings, sales outreach), +0.076 on a control mean of 8.739 (Q-B-8), while internal building rose 22%, and pivoting was unchanged (Q-B-10). The calculated 95% interval rules out a drop larger than about 13% of the control mean.
- **Weakest point:** the accelerator gave every firm the same customer and investor opportunities, so the design damps exactly the margin claim C is about (Q-B-7). External tasks lump customers with investors and count tasks, not hours or depth of validation. The treatment is AI-use information, not cheap coding. No interval is printed, and there is no MDE. Outside this study, the evidence is proxies (Humlum, Dillon) that don't measure customer work.

## Replications and criticism

**Faros AI 2025, "AI Productivity Paradox"** (known): team-level gains (21% more tasks, 98% more PRs) but "we observed no significant correlation between AI adoption and improvements at the company level." (Q-B-35).

1. **Partly reversed by Faros itself (2026, known; PDF read here).** Same vendor, larger dataset (22,000 developers): epics completed per developer +66.2% (Q-B-32), which Faros now calls "the single finding most directly tied to business outcomes" (Q-B-54). Deployments per week fell 11.7% in the ~10% of organisations that measure them (Q-B-31). So the 2026 report replaces "no company-level gain" with "more delivery, fewer deployments, more incidents".
2. **Revised again by Faros (Q3 2026 "Speed Trap", 18 Sep 2026; new).** "Unlike our prior report, which examined the transition from low to high AI adoption, this edition looks at what happens as organizations deepen their high AI adoption through more intensive use." (Q-B-39). "Deployment frequency has reversed direction, task throughput remains strong, and code churn has fallen dramatically from the extreme levels we saw during the initial adoption period." (Q-B-37). The 2026 headline per-change incident figure shrinks: "In April, incidents per PR were up 242.7%. In this dataset, they are up just 14.5%." (Q-B-36). The aggregate got worse: "Monthly incidents are up 125.4%, remediation is slower, and backlogs are growing again." (Q-B-38). The blog page doesn't publish a full method; Faros sells engineering analytics and AI-governance products, and benefits from findings that call for measurement. **Weak.**
3. **Independent replication of the direction (known):** Chen & Stratton (655 firms, staggered DiD on another vendor's data) find code up and Jira issues and epics near zero for assistants (Q-B-21). Demirer et al. find commits +240% shrinking to releases +30% (Q-B-19). These are the closest to independent replications of Faros 2025's "output up, delivery flat" pattern. Neither cites Faros.
4. **Conflicting later results:** DORA 2025 (Google survey) finds AI adoption now associated with higher throughput and product performance (Q-B-23). Jellyfish's cross-section finds epics up to 56% higher in AI-first companies (Q-B-29). Faros 2026 rejects DORA's survey-based conclusion: "Two years of telemetry data across thousands of teams tells a different story." (Q-B-40).
5. **Published methodological critique: not found.** No peer-reviewed or independent paper re-analyses Faros data; search results were Faros pages and blogs repeating its numbers. Weaknesses visible in Faros's own method note (my reading, not a published critique): only metrics with "statistically significant correlations" from at least 6 companies are reported (Q-B-33), which is selective reporting; and the low-vs-high-adoption quarter comparison (Q-B-34) has no control group, so calendar trends (more agents, more incidents tooling, team changes) are not separated from AI adoption.

## 2026 studies

First public version in 2026, cited above:
- Kim, Kim & Koning, INSEAD WP 2026/20/STR (30 Mar 2026; known).
- Faros AI Engineering Report 2026, "The Acceleration Whiplash" (March 2026 analysis; known).
- Faros AI Engineering Report Q3 2026, "The Speed Trap" (blog, 18 Sep 2026; new).
- Jellyfish, "Are AI coding tools making companies more productive?" (10 Mar 2026; new).
- Demirer, Musolff & Yang, NBER w35275 (May 2026; known).
- Chen & Stratton (2026; known).

Cited, but first public before 2026: DORA 2025; Gupta et al. (earlier drafts; this NBER version 14 Apr 2026); Humlum & Vestergaard (2025 under the earlier title; this version 13 Mar 2026); Dillon et al. (v1 April 2025); Fang et al. (14 Oct 2025); Daniotti et al. (10 Jun 2025).

## Studies that would change the conclusion

1. **A startup panel linking measured AI-coding telemetry (agent sessions, AI-authored share) per company to paying customers, revenue and retention**, with staggered adoption and a not-yet-adopted control group, in companies of 1–10 people. This is the test of claim B that doesn't exist.
2. **An RCT giving founders cheap AI coding (agent access plus training) vs. not**, measuring hours and counts of customer interviews, experiments run, pre-build validation, and kill/pivot decisions from calendars and CRM logs rather than self-reports, without equalising customer access across arms. This is the test of claim C.
3. **An independent re-analysis of Faros-style telemetry** with a control group (event-study around adoption, matched non-adopting teams) and all pre-registered metrics reported, not only significant ones, to settle whether the 2025 "no company-level gain" or the 2026 "+66% epics" holds.

## Quote table

| ID | Claim | Quote | Slug | URL |
| --- | --- | --- | --- | --- |
| Q-B-1 | KKK design and N | Across 515 high-growth startups, we run a field experiment | sites.insead.edu_facultyresearch_research_doc.cfm_did_75343 | https://sites.insead.edu/facultyresearch/research/doc.cfm?did=75343 |
| Q-B-2 | KKK headline results | Treated firms complete 12% more tasks, are 18% more likely to acquire paying customers, and generate 1.9x higher revenue. | sites.insead.edu_facultyresearch_research_doc.cfm_did_75343 | https://sites.insead.edu/facultyresearch/research/doc.cfm?did=75343 |
| Q-B-3 | KKK revenue only p<0.1 | Treated firms generate 1.9× higher total revenue on average (log(x + 1) coefficient 0.65, p < 0.1) | sites.insead.edu_facultyresearch_research_doc.cfm_did_75343 | https://sites.insead.edu/facultyresearch/research/doc.cfm?did=75343 |
| Q-B-4 | KKK paying customers p<0.01 | 11 percentage points (18%) more likely to have acquired paying customers (p < 0.01) | sites.insead.edu_facultyresearch_research_doc.cfm_did_75343 | https://sites.insead.edu/facultyresearch/research/doc.cfm?did=75343 |
| Q-B-5 | KKK team size | The median firm was founded in 2024 with a team of four. | sites.insead.edu_facultyresearch_research_doc.cfm_did_75343 | https://sites.insead.edu/facultyresearch/research/doc.cfm?did=75343 |
| Q-B-6 | KKK internal up, external null | Treated firms complete approximately 2.2 more internal tasks relative to a control mean of 9.8, a 22% increase (p < 0.01), with no statistically significant difference in external task completion (Table 3). | sites.insead.edu_facultyresearch_research_doc.cfm_did_75343 | https://sites.insead.edu/facultyresearch/research/doc.cfm?did=75343 |
| Q-B-7 | KKK accelerator equalised customer access | the accelerator provided identical opportunities to meet investors and potential customers across all firms, so we would not expect external tasks to differ. | sites.insead.edu_facultyresearch_research_doc.cfm_did_75343 | https://sites.insead.edu/facultyresearch/research/doc.cfm?did=75343 |
| Q-B-8 | KKK Table 3 coefficients and SEs | Treatment 2.276** 0.076 2.201*** (1.030) (0.636) (0.667) | sites.insead.edu_facultyresearch_research_doc.cfm_did_75343 | https://sites.insead.edu/facultyresearch/research/doc.cfm?did=75343 |
| Q-B-9 | KKK external task definition | external tasks – tasks involving people or organizations outside the venture (e.g. customer interviews, investor meetings, sales outreach) | sites.insead.edu_facultyresearch_research_doc.cfm_did_75343 | https://sites.insead.edu/facultyresearch/research/doc.cfm?did=75343 |
| Q-B-10 | KKK pivot null | The coefficient on pivoting is positive but statistically insignificant (0.057, p > 0.1) | sites.insead.edu_facultyresearch_research_doc.cfm_did_75343 | https://sites.insead.edu/facultyresearch/research/doc.cfm?did=75343 |
| Q-B-11 | KKK funder | The authors gratefully acknowledge financial support from INSEAD. | sites.insead.edu_facultyresearch_research_doc.cfm_did_75343 | https://sites.insead.edu/facultyresearch/research/doc.cfm?did=75343 |
| Q-B-12 | Gupta output and sales (abstract says quartile) | firms more exposed to Gen AI experienced a 64% increase in productivity as measured by GitHub contributions, along with a 20% higher likelihood of achieving top-quartile overall and per-employee sales relative to the pre-period mean. | conference.nber.org_conf_papers_f232872.pdf | https://conference.nber.org/conf_papers/f232872.pdf |
| Q-B-13 | Gupta top-quintile sales +25% | the probability of being in the top quintile of sales rose by about 25% (Column (2)) | conference.nber.org_conf_papers_f232872.pdf | https://conference.nber.org/conf_papers/f232872.pdf |
| Q-B-14 | Gupta GitHub output coefficients | 1(Post) × GenAI Exposure 0.437 0.494* 0.492** 0.558** | conference.nber.org_conf_papers_f232872.pdf | https://conference.nber.org/conf_papers/f232872.pdf |
| Q-B-15 | Gupta firm size | On average, these firms employ 11 workers, raise $3 million in external funding, and generate $700,000 in annual revenue. | conference.nber.org_conf_papers_f232872.pdf | https://conference.nber.org/conf_papers/f232872.pdf |
| Q-B-16 | Gupta GitHub subset | This procedure links 18,947 startups to GitHub, corresponding to a 20.0% match rate. | conference.nber.org_conf_papers_f232872.pdf | https://conference.nber.org/conf_papers/f232872.pdf |
| Q-B-17 | Gupta sales subset | This procedure links 43,250 startups to Data Axle, corresponding to a 45% match rate. | conference.nber.org_conf_papers_f232872.pdf | https://conference.nber.org/conf_papers/f232872.pdf |
| Q-B-18 | Gupta exposure definition | Firm-level Gen AI exposure is constructed by integrating each firm's pre-ChatGPT occupational distribution with occupation-specific estimates of Gen AI automation potential from Eisfeldt et al. (2023). | conference.nber.org_conf_papers_f232872.pdf | https://conference.nber.org/conf_papers/f232872.pdf |
| Q-B-19 | Demirer attenuation to releases | the 240% cumulative effect falls to 80% for the number of projects, and to 30% for actual releases. | nber.org_system_files_working_papers_w35275_w35275.pdf | https://www.nber.org/system/files/working_papers/w35275/w35275.pdf |
| Q-B-20 | Demirer apps up, usage flat | finding a sharp increase in the number of new apps but no increase in total usage. | nber.org_system_files_working_papers_w35275_w35275.pdf | https://www.nber.org/system/files/working_papers/w35275/w35275.pdf |
| Q-B-21 | Chen & Stratton epics near zero | The effects from AI assistants are near zero, at −1.5% on issues and 3.4% on epics. | fion.ac_jellyfish.pdf | https://fion.ac/jellyfish.pdf |
| Q-B-22 | DORA 2025 N | This year, a total of 4,867 | services.google.com_fh_files_misc_2025_state_of_ai_assisted_software_development.pdf | https://services.google.com/fh/files/misc/2025_state_of_ai_assisted_software_development.pdf |
| Q-B-23 | DORA product performance now positive | AI’s relationship with product … performance has shifted from … neutral to positive | services.google.com_fh_files_misc_2025_state_of_ai_assisted_software_development.pdf | https://services.google.com/fh/files/misc/2025_state_of_ai_assisted_software_development.pdf |
| Q-B-24 | DORA org performance items | Increased number of customers … Customer satisfaction | services.google.com_fh_files_misc_2025_state_of_ai_assisted_software_development.pdf | https://services.google.com/fh/files/misc/2025_state_of_ai_assisted_software_development.pdf |
| Q-B-25 | DORA not causal | Although we try to do the work to create the conditions to speak causally, we don’t want to give false assurances that we understand the underlying causal structure. | services.google.com_fh_files_misc_2025_state_of_ai_assisted_software_development.pdf | https://services.google.com/fh/files/misc/2025_state_of_ai_assisted_software_development.pdf |
| Q-B-26 | DORA 2024 comparison | found an estimated 1.5% reduction … in software delivery throughput … and an estimated 7.2% increase … in software delivery instability for … every 25% increase in AI adoption. | services.google.com_fh_files_misc_2025_state_of_ai_assisted_software_development.pdf | https://services.google.com/fh/files/misc/2025_state_of_ai_assisted_software_development.pdf |
| Q-B-27 | DORA instability hurts product performance | instability still has … significant detrimental effects … on crucial outcomes like product … performance and burnout, | services.google.com_fh_files_misc_2025_state_of_ai_assisted_software_development.pdf | https://services.google.com/fh/files/misc/2025_state_of_ai_assisted_software_development.pdf |
| Q-B-28 | DORA small orgs share | 1 - 10 employees 5.3% … Self-employed 1.6% | services.google.com_fh_files_misc_2025_state_of_ai_assisted_software_development.pdf | https://services.google.com/fh/files/misc/2025_state_of_ai_assisted_software_development.pdf |
| Q-B-29 | Jellyfish epics +56% top vs bottom cohort | we found that the volume of epics shipped increases with the level of AI adoption, up to a 56% boost comparing the top cohort to the bottom | jellyfish.co_blog_are_ai_coding_tools_making_companies_more_productive_ | https://jellyfish.co/blog/are-ai-coding-tools-making-companies-more-productive/ |
| Q-B-30 | Jellyfish sample | 700+ companies and 200,000 engineers over the last 13 weeks, November 2025 to January 2026 | jellyfish.co_blog_are_ai_coding_tools_making_companies_more_productive_ | https://jellyfish.co/blog/are-ai-coding-tools-making-companies-more-productive/ |
| Q-B-31 | Faros 2026 deployments −11.7% (in PDF) | For the subset of organizations that instrument deployment frequency (approximately 10% of the dataset), deployments per week are down 11.7%. | pages.faros.ai_hubfs_AI_Engineering_Report_2026_The_Acceleration_Whiplash_Faros.pdf | https://pages.faros.ai/hubfs/AI_Engineering_Report_2026_The_Acceleration_Whiplash_Faros.pdf |
| Q-B-32 | Faros 2026 epics +66.2% | A 66.2% increase in epics completed per developer suggests AI is enabling teams to complete larger bodies of work, not just individual tasks. | pages.faros.ai_hubfs_AI_Engineering_Report_2026_The_Acceleration_Whiplash_Faros.pdf | https://pages.faros.ai/hubfs/AI_Engineering_Report_2026_The_Acceleration_Whiplash_Faros.pdf |
| Q-B-33 | Faros 2026 reports only significant metrics | Reported only metrics with data from at least 6 companies and statistically significant correlations | pages.faros.ai_hubfs_AI_Engineering_Report_2026_The_Acceleration_Whiplash_Faros.pdf | https://pages.faros.ai/hubfs/AI_Engineering_Report_2026_The_Acceleration_Whiplash_Faros.pdf |
| Q-B-34 | Faros 2026 low-vs-high quarters design | For each team, we calculated the percent change in metric values between the two quarters of lowest AI adoption and the two quarters of highest AI adoption within the observation period. | pages.faros.ai_hubfs_AI_Engineering_Report_2026_The_Acceleration_Whiplash_Faros.pdf | https://pages.faros.ai/hubfs/AI_Engineering_Report_2026_The_Acceleration_Whiplash_Faros.pdf |
| Q-B-35 | Faros 2025 company-level null | we observed no significant correlation between AI adoption and improvements at the company level. | faros.ai_blog_ai_software_engineering | https://www.faros.ai/blog/ai-software-engineering |
| Q-B-36 | Speed Trap incidents per PR revised | In April, incidents per PR were up 242.7%. In this dataset, they are up just 14.5%. | faros.ai_blog_ai_speed_trap_takeaways | https://www.faros.ai/blog/ai-speed-trap-takeaways |
| Q-B-37 | Speed Trap deployments reversed | Deployment frequency has reversed direction, task throughput remains strong, and code churn has fallen dramatically from the extreme levels we saw during the initial adoption period. | faros.ai_blog_ai_speed_trap_takeaways | https://www.faros.ai/blog/ai-speed-trap-takeaways |
| Q-B-38 | Speed Trap monthly incidents up | Monthly incidents are up 125.4%, remediation is slower, and backlogs are growing again. | faros.ai_blog_ai_speed_trap_takeaways | https://www.faros.ai/blog/ai-speed-trap-takeaways |
| Q-B-39 | Speed Trap different comparison | Unlike our prior report, which examined the transition from low to high AI adoption, this edition looks at what happens as organizations deepen their high AI adoption through more intensive use. | faros.ai_blog_ai_speed_trap_takeaways | https://www.faros.ai/blog/ai-speed-trap-takeaways |
| Q-B-40 | Faros 2026 disputes DORA | Two years of telemetry data across thousands of teams tells a different story. | faros.ai_blog_ai_acceleration_whiplash_takeaways | https://www.faros.ai/blog/ai-acceleration-whiplash-takeaways |
| Q-B-41 | Fang sales effects (AI in product) | We find that GenAI adoption significantly increases sales, with treatment effects ranging from 0% to 16.3%, depending on GenAI’s marginal contribution relative to existing firm practices. | arxiv.org_pdf_2510.12049v1 | https://arxiv.org/pdf/2510.12049v1 |
| Q-B-42 | Fang setting | involving millions of users and products at a leading cross-border online retail platform | arxiv.org_pdf_2510.12049v1 | https://arxiv.org/pdf/2510.12049v1 |
| Q-B-43 | Humlum 85% reallocate saved time | most chatbot users (85%) report reallocating time savings from AI chatbots to other job tasks. | rfberlin.com_wp_content_uploads_2026_03_26078.pdf | https://www.rfberlin.com/wp-content/uploads/2026/03/26078.pdf |
| Q-B-44 | Humlum earnings null | we estimate precise null effects on earnings and recorded hours at both the worker and workplace levels, ruling out effects larger than 2% two years after the launch of ChatGPT. | rfberlin.com_wp_content_uploads_2026_03_26078.pdf | https://www.rfberlin.com/wp-content/uploads/2026/03/26078.pdf |
| Q-B-45 | Humlum breaks and same tasks | By contrast, fewer than 10% report taking additional breaks or leisure, and about 30% spend more time on the same tasks they initially saved time on. | rfberlin.com_wp_content_uploads_2026_03_26078.pdf | https://www.rfberlin.com/wp-content/uploads/2026/03/26078.pdf |
| Q-B-46 | Dillon RCT size | We present evidence from a field experiment across 66 firms and 7,137 knowledge workers. | arxiv.org_pdf_2504.11436v4 | https://arxiv.org/pdf/2504.11436v4 |
| Q-B-47 | Dillon meetings interval | The ITT results rule out effect sizes outside of the interval between -0.01 and 0.21 hours for Teams meetings relative to a mean of 5.22 hours per week. | arxiv.org_pdf_2504.11436v4 | https://arxiv.org/pdf/2504.11436v4 |
| Q-B-48 | Dillon no task-composition shift | Apart from these individual time savings, we do not detect shifts in the quantity or composition of workers’ tasks resulting from individual-level AI provision. | arxiv.org_pdf_2504.11436v4 | https://arxiv.org/pdf/2504.11436v4 |
| Q-B-49 | Daniotti new domains | Our evidence suggests that programmers using AI may also more readily expand into new domains of software development. | arxiv.org_pdf_2506.08945v2 | https://arxiv.org/pdf/2506.08945v2 |
| Q-B-53 | Daniotti output +3.6% | We estimate that quarterly output, measured in online code contributions, has increased by 3.6% because of this. | arxiv.org_pdf_2506.08945v2 | https://arxiv.org/pdf/2506.08945v2 |
| Q-B-50 | Dillon vendor-run | Between September 2023 and October 2024, Microsoft partnered with 66 large firms to run a cross-industry field experiment | arxiv.org_pdf_2504.11436v4 | https://arxiv.org/pdf/2504.11436v4 |
| Q-B-51 | Humlum funders | This project received financial support from the Center for Applied Artificial Intelligence and the Polsky Center for Entrepreneurship and Innovation. | rfberlin.com_wp_content_uploads_2026_03_26078.pdf | https://www.rfberlin.com/wp-content/uploads/2026/03/26078.pdf |
| Q-B-52 | Gupta pre-trends (employment) | Importantly, we do not observe any pre-trends before the introduction of ChatGPT, supporting a causal interpretation. | conference.nber.org_conf_papers_f232872.pdf | https://conference.nber.org/conf_papers/f232872.pdf |
| Q-B-54 | Faros 2026 ties epics to business outcomes | The improved epic completion rate is the single finding most directly tied to business outcomes. | pages.faros.ai_hubfs_AI_Engineering_Report_2026_The_Acceleration_Whiplash_Faros.pdf | https://pages.faros.ai/hubfs/AI_Engineering_Report_2026_The_Acceleration_Whiplash_Faros.pdf |

## New primary sources

Not in evidence.md Part 4:
1. DORA, "State of AI-assisted Software Development" 2025 (Google DORA team; v. 2025.2; survey June–July 2025): https://services.google.com/fh/files/misc/2025_state_of_ai_assisted_software_development.pdf
2. Faros AI, "AI Engineering Report Q3 2026: The Speed Trap" (blog takeaways, 18 Sep 2026): https://www.faros.ai/blog/ai-speed-trap-takeaways
3. Jellyfish (Arcolano), "Are AI coding tools making companies more productive?" (10 Mar 2026): https://jellyfish.co/blog/are-ai-coding-tools-making-companies-more-productive/
4. Fang, Yuan, Zhang, Donati & Sarvary, "Generative AI and Firm Productivity: Field Experiments in Online Retail" (arXiv 2510.12049, v1 14 Oct 2025): https://arxiv.org/pdf/2510.12049v1
5. Humlum & Vestergaard, "Still Waters, Rapid Currents: Early Labor Market Transformation under Generative AI" (RFBerlin DP 078/26, 13 Mar 2026; first circulated 2025 as "Large Language Models, Small Labor Market Effects"): https://www.rfberlin.com/wp-content/uploads/2026/03/26078.pdf
6. Dillon, Jaffe, Immorlica & Stanton, "Shifting Work Patterns with Generative AI" (arXiv 2504.11436; v1 April 2025, cited v4): https://arxiv.org/pdf/2504.11436v4
7. Daniotti, Wachs, Feng & Neffke, "Who is using AI to code? Global diffusion and impact of generative AI" (arXiv 2506.08945; v1 10 Jun 2025, cited v2): https://arxiv.org/pdf/2506.08945v2

New copies of known studies: the Faros 2026 full PDF (https://pages.faros.ai/hubfs/AI_Engineering_Report_2026_The_Acceleration_Whiplash_Faros.pdf), the Kim, Kim & Koning INSEAD PDF (https://sites.insead.edu/facultyresearch/research/doc.cfm?did=75343) and the Gupta et al. NBER conference version (https://conference.nber.org/conf_papers/f232872.pdf).

**Correction for evidence.md:** C-012 ("−11.7% weekly deployments", marked "Not in source") is in the Faros 2026 full PDF, measured on about 10% of the dataset (Q-B-31).

## Unreachable

- SSRN 7036700, "Generative AI and Venture Scaling" (HTTP 403). The search snippet said GenAI adoption among US software startups 2018–2024 does not significantly affect hiring or VC funding, with output growth and a shift to senior roles. Unverified; not used.

## Not covered

- **Fetched and not used** (off-question or adding nothing): Ye, "Task Efficiency and Signaling in the Age of GenAI" (AEA 2026 JMP; Copilot launch and stock-market reactions, not realised business results); Raymond & Dillon, "AI-Assisted Programming and Labor Demand" (NBER slides, July 2026; hiring, not business results); Chen et al., BNY Mellon survey (arXiv 2602.03593; perceived time savings, no reallocation data); DX Q4 2025 report (vendor self-reports and PR throughput, no business outcomes); Otis et al. versions (known).
- **Not searched to exhaustion:** firm-level studies in China and Korea, and app-store DiD studies of release cadence and ratings. Two searches found none.
- **A/B-test volume:** an Adobe Research paper (arXiv 2602.13852) asserts that GenAI raises the number of variants tested, but it isn't a measurement; not fetched.
- **Atlassian State of DevEx 2025** (vendor survey on where saved time goes): only seen through press coverage; not fetched or used.

---

# r7 part C: counter-evidence on claim D (post-merge rework and defects)

Worker C. Claim **(D)**: AI-written changes cause more rework and defects after merge than human-written ones. Questions 4, 6 (part) and 7 (part).

Every quote below is copied from the local text copy named in the quote table (`sources/<slug>.txt`). "(known)" marks studies already in evidence.md Part 4. Dates are first public versions.

---

## Findings by question

### Question 4: studies finding equal or lower post-merge defect, revert or rework rates for AI-written changes

Short answer: there are now several real-project studies whose AI-vs-human comparison comes out **equal or lower** for AI on a post-merge measure, including one industrial study and two new independent mining studies. **None** controls for size, task type and repository all at once. None links a defect to the change that caused it with a precision and recall measured on its own data. The two studies with the cleanest within-repository design (Rahman et al. v2, Repowise) measure modification or SZZ-labelled bug-inducing commits, not confirmed defects.

#### 4.1 Rahman, Begoug & Shihab, "Will It Survive? Deciphering the Fate of AI Agent-Authored Code in Open Source" (known study; **new version v2, 12 Nov 2026**)

- **URL / version:** https://arxiv.org/html/2601.16809v2. v1 was posted 23 Jan 2026; v2 (12 Nov 2026) is a substantial rewrite with a new cohort and new numbers. evidence.md's earlier figures come from v1 and are superseded. All figures here are from v2.
- **Design:** observational survival analysis of lines added by merged PRs, Cox models **stratified by repository** (within-repo comparison), PR-weighted as the primary analysis. Sensitivity analyses cover unweighted lines, hunk and file level, file-history covariates, terciles of repository activity, a merge-month stratification, an attribution audit, and a pooled Cox model "adjusted for PR size, stars and contributors, with PR-clustered standard errors".
- **N, population, years:** 2,802 merged PRs (1,470 agent-attributed: 492 Copilot, 491 Codex, 412 Devin, 44 Cursor, 31 Claude Code; 1,332 human) in 215 open-source repositories, 648,959 lines in the primary analysis. Follow-up runs until 31 Dec 2025.
- **Dataset:** AIDev, the same as Kraishan, Takerngsaksiri, Khemissi and Mazloomzadeh (below). It keeps only repositories with both agent and human PRs and applies Xiao et al.'s "engineered project" filters.
- **Tools:** Copilot, Codex, Cursor, Claude Code (grouped as "supervised assistants") and Devin.
- **Funder:** none stated. The acknowledgement mentions only AI writing tools (Claude, Grammarly). The authors are academics at Concordia and are not tool vendors.
- **Outcome definition and link:** a line is "modified" when a later commit on the default branch changes it (git blame --reverse). This is any modification, not a defect. The intent of modifying commits is classified by whole-word keyword matching into corrective, perfective, adaptive and preventive. The authors did not validate this classifier against manual labels, so **no precision or recall for the defect link is printed**. Agent attribution comes from AIDev's PR-level signals; an audit found Q-C-9.
- **Key results (unit: line, PR-weighted, within repository; real projects):**
  - Primary: agent lines are modified *later* than human lines (Q-C-1). 28.0% of agent vs 34.5% of human lines are modified by the end of the window (Q-C-2).
  - By agent: supervised assistants HR 0.76 [0.65, 0.87]; Devin 0.95 [0.82, 1.11], not different from humans (Q-C-3).
  - Results that cut against the headline (rule g): without PR weighting nothing is significant (Q-C-4; unweighted HR 0.91 [0.69, 1.20]). The pooled cross-repository model gives HR 0.89 [0.80, 1.00] (Q-C-5). In the first 14 days the agent HR is 1.01 [0.83, 1.23]. Devin lines are modified more often within 14 days (12.0% vs 9.6%, Q-C-6). Cursor (HR 1.81 [0.91, 3.60]) and Claude Code (1.66 [0.81, 3.41]) point the other way but have fewer than 50 PRs each. Stratifying by repository *and* merge month gives a supervised-assistant HR of 0.96 [0.74, 1.24], from only 128 of 657 informative strata.
  - Corrective share among modifying commits: 35.6% agent vs 32.5% human (Q-C-7). Overall intent profiles barely differ (Cramér's V = 0.080).
- **Controls:** repository yes (stratification); PR size only in the pooled sensitivity model; **task type no** (Q-C-8).
- **Strength:** **Strong** for "AI-written code is reworked sooner or more often" (within-repository stratified design, N ≥ 200, independent, primary estimate significant with an upper bound below 1). **Not evidence on defects**: the corrective classifier is unvalidated, and the main result depends on PR weighting.

#### 4.2 Khosravani & Mockus, "Detecting AI Coding Agents in Open Source: A Validated Multi-Method Census of 180 Million Repositories" (new)

- **URL:** https://arxiv.org/html/2606.24429v1 (v1, 23 Jun 2026, the only version; some quotes are taken from the PDF of the same version, https://arxiv.org/pdf/2606.24429v1).
- **Design:** prevalence census across World of Code snapshots (Dec 2024 to Apr 2026). It includes a secondary "code quality analysis" of three commit-channel agents against human commits **in the same projects**. Descriptive ratios only: no confidence intervals, no p-values, no size or task controls.
- **N:** the census covers 180M+ repositories. The quality section cites "over 60 million bug-fix commits" but does **not** print how many agent or human commits enter each revert or bug-fix ratio.
- **Dataset:** World of Code. This does **not** overlap AIDev; the paper shows the two channels capture "nearly disjoint" agent populations.
- **Tools:** Claude Code, OpenHands, Aider (commit channel).
- **Funder:** none printed. Academic authors (Mockus); not a tool vendor.
- **Outcome definitions and links:**
  - "Revert rate": the paper does **not define** how a revert is detected or over what window.
  - Bug-fix commits: a keyword classifier with printed precision 0.91 and recall 0.82 on 288 commits (Q-C-13).
  - Defect introduction: a file-level "SZZ-adjacency" proxy. It asks whether the commit just before a human bug fix to the same file was an AI commit, relative to the AI commit share. Against line-level blame SZZ on 357 pairs it gives the same AI-vs-human class 99% of the time (Q-C-14). That is agreement with SZZ, not precision against confirmed bugs.
- **Key results (unit: commit; real open-source projects):**
  - Revert ratio vs humans in the same projects: Claude Code 1.1% vs 1.6%, Aider 0.17% vs 0.90% (Q-C-10). OpenHands is **higher**, 1.38% vs 1.03% (Q-C-11).
  - SZZ-adjacency ratio 0.33× (Claude Code), 0.38× (OpenHands), 0.56× (Aider), which the authors read as evidence against the defect hypothesis (Q-C-12). The authors themselves call this the weakest evidence in their table, because 15–46% of post-window commits are missing from the corpus (Q-C-15).
  - Also reported (rule g): agent commits carry more bug-fix keywords (1.26–1.34×). After adoption, bug-fix density rose in 18 of 20 Claude Code projects (median +9.9 pp), which the authors call descriptive and "uncorrected for the ingestion frontier" (Q-C-16).
- **Strength:** **Weak** (no size or task controls, no inference statistics, revert undefined). It is independent and very large, and it is the only study that looks at the commit channel, where Claude Code mostly operates.

#### 4.3 Mazloomzadeh, Morovati & Khomh, "How Do AI Coding Agents Contribute to Software Development? An Empirical Study of Agentic Pull Requests" (new)

- **URL:** https://arxiv.org/html/2607.21832v1 (v1, 23 Jul 2026; some quotes are taken from the PDF of the same version, https://arxiv.org/pdf/2607.21832v1).
- **Design:** observational. For the defect comparison, agent and human PRs are sampled to equal numbers **within each repository quarter**, a matched within-repo sample without a regression model. There is no size control in the SZZ comparison; task type is analysed separately but not controlled.
- **N:** 2,275 merged agent PRs and 2,275 merged human PRs (Q-C-17). Python repositories with ≥ 100 stars from the AIDev repository list; PRs pulled through the GitHub API up to 20 Nov 2025.
- **Dataset:** AIDev repository list (overlaps Rahman, Kraishan, Takerngsaksiri).
- **Tools:** Codex, Copilot, Cursor, Devin, Claude Code.
- **Funder:** not printed. Academic (Polytechnique Montréal).
- **Outcome and link:** bug-fix commits are found by keywords; bug-inducing commits by PyDriller's SZZ. A PR counts as bug-inducing if it contains at least one SZZ-flagged commit. The authors cite, but did not measure on their data, PyDriller-SZZ **precision 0.39 and recall 0.67** (Q-C-19, Q-C-20). The observation window is not stated.
- **Key results (unit: PR; real projects):** human PRs are slightly more likely than agent PRs to contain bug-inducing commits, and the difference is small in every stage (Q-C-18). Only the fourth lifecycle quarter differs significantly (p = 0.021, Cramér's V = 0.068, negligible). The other quarters have p = 0.560, 0.110 and 0.175. The per-group proportions are shown only in a figure and not printed. No confidence interval or power figure is printed.
- **Strength:** **Weak** (matched only by repository quarter with no size control; null results without intervals; an SZZ implementation with low cited precision). Independent; N ≥ 200.

#### 4.4 Tran et al. (Google), "Characterizing the Quality Profile of AI-Generated C++ in Production" (known; industrial)

- **URL:** https://arxiv.org/pdf/2608.06640v1 (v1, 6 Aug 2026).
- **Design:** observational, one company (Google; "© 2026 Google"). Provenance is recorded at authoring time and aggregated to submitted changes. The methods describe "stratified cohort comparisons" across month, change size, organisational slice, anonymised author or team, and new-code status. But the reliability figure is described as "unadjusted downstream contrasts" (Q-C-24).
- **N, years:** 3.52 million submitted changes, 1 Apr 2025 to 1 Apr 2026, with a C++ focus of 10.46 million lines (Q-C-25).
- **Tools:** an internal mix of models and modes (completion, chat, agentic editing), with model identities masked.
- **Funder:** Google, which builds the AI tools and models used internally, so **vendor-run**.
- **Outcome and link:** "revert rate" at the change level. The paper gives no revert definition, no window, and no counts, CIs or p-values.
- **Key results (unit: submitted change; production monorepo):**
  - Revert-rate ratio AI/human median ∼0.9× (Q-C-21, Q-C-22).
  - Same study, against the counter-reading (rule g): build failures ∼1.3× (Q-C-23), sanitizer findings ∼1.3×, 1.92× blocking review threads and 1.39× comments, plus compute and memory overhead in production. The authors say the design is not causal (Q-C-26).
- **Strength:** **Weak** (vendor-run; no significance test or interval for the revert ratio; the figure is unadjusted). It is still the largest industrial comparison.

#### 4.5 Repowise (Chamadiya), "Is AI-written code buggier than human code? We blamed 112,000 commits to find out" (new; company report)

- **URL:** https://repowise.dev/blog/engineering/is-ai-written-code-buggier-than-human-code. Dated 9 Jun 2026, updated 12 Oct 2026.
- **Who:** Repowise sells codebase-intelligence tooling, including AI-provenance detection and Claude Code integrations. It does not make the agents studied, but it benefits commercially from AI-agent adoption and from provenance tracking. The post publishes its method and says the full report and scripts are in a public benchmark repository. **I read only the post**, not the report or scripts.
- **Design:** SZZ run within each repository, then logistic regression with lines added, lines deleted and files touched as controls **plus a repository fixed effect**. This is the only study found that combines a defect-style label with size controls and repository fixed effects. A stricter B-SZZ variant was run as a required sensitivity check. Task type is not controlled; the authors note agents skew towards fixes.
- **N:** 112,382 commits in 28 public repositories (Q-C-28). Agent commits are split into three tiers: bot agents, human-driven agents (Claude Code, Codex), and AI-assisted.
- **Link precision:** the agent detector has 96.2% precision on 124 commits (Q-C-29). The SZZ link precision is not printed.
- **Key results (unit: commit):** human-driven agents have adjusted OR 0.57 [0.42, 0.76] under SZZ, but 0.79 [0.68, 1.01] under B-SZZ (Q-C-27). Bot agents 0.75 [0.43, 0.95]; AI-assisted 0.96 [0.69, 1.08]. One bot deployment "re-fixes its own files about three times as often". The authors flag that part of the effect may be stricter review of agent PRs (Q-C-30).
- **Strength:** **Moderate** by the rubric (fixed-effects design, N ≥ 200, not the tool vendor). But it is a company post with no peer review, the robust variant's interval touches 1, and 28 repositories is a non-random sample.

#### 4.6 Kraishan, "Not All Agents Are Equal" (known)

- Already recorded (C-189 to C-209, C-244). Revert proxy within 90 days, unit merged PR, AIDev. Codex 6.1% vs human 11.5% (OR 0.50); Devin 14.5% (OR 1.31) (Q-C-31). A "revert" is any revert-style commit message on the PR's most-changed file within 90 days (Q-C-32), not a revert of that PR. No new information this run.

#### 4.7 Industrial company posts and abstracts (weak, new)

- **Fin (Intercom), "AI is approving our pull requests"**, 24 Apr 2026, https://ideas.fin.ai/p/ai-is-approving-our-pull-requests.
  - AI-authored backend code revert rate 0.53% vs 5.39% human; frontend 0.22% vs 2.00% (Q-C-33).
  - The post gives no N, window, revert definition or adjustment. The AI-approved stream is filtered by an agent that "won't approve large PRs" (Q-C-34), so size is confounded with authorship.
  - Intercom sells an AI customer-service agent (not a coding tool) and promotes an AI-first engineering story. The post publishes data but not method, so it is borderline primary.
  - **Weak.**
- **Duan et al., "Less Effort, More Productivity: Lessons Learned from Developing Millions of Lines of Code with Large Language Model"**, ICSE 2026 SEIP.
  - The abstract reports a "controlled experiment" on one industrial system (PicoScenes, 1.52 MLoC), with the defect rate down 50% under an expert-AI hybrid workflow (Q-C-35, Q-C-36).
  - Full text is unreachable (ACM 403), so N, the defect definition and the baseline are unknown. **Weak**; abstract only.

#### 4.8 Studies in the same space that mostly support claim D (rule g)

- **Takerngsaksiri et al. (known):** verified follow-up fixes within 30 days for 74 of 2,012 agent merges vs 95 of 4,063 human merges in the shared window (Q-C-37, Q-C-38): 3.68% vs 2.34% (calculated). Within-repo Mantel–Haenszel OR 1.62 [1.10–2.39] (C-922). Link precision 90%; no recall; no size adjustment (C-243).
- **Xia & Miller (known):** overall line termination null, HR 1.11, 95% CI 0.85–1.45 (Q-C-39). But 4.0% vs 2.7% of lines are changed by a bug fix within 180 days (Q-C-40). Dataset: Agents in the Wild, not AIDev.
- **Mao et al., "A Large-Scale Comprehensive Measurement of AI-Generated Code in Real-World Repositories" (new)**, https://arxiv.org/html/2603.27130v3 (v1 28 Mar 2026; figures from v3, 1 Jul 2026).
  - Design: AI-involved code is identified from self-admitted comments ("by ChatGPT" and similar). The final set is 19,816 files in 12,749 commits (Q-C-41), matched to human commits "within the same repository, language, and similar code size" (Q-C-42).
  - The AI-file identification is hand-checked: TP 88/100 and TN 95/100 for the rule stage; 85/100 and 93/100 for the LLM stage.
  - Mixed result. More follow-up modification and longer stabilisation over 90 days for AI-involved code (Q-C-43). But fewer CodeQL alerts and hardcoded secrets (Q-C-44). Revert rates of effectively zero in both groups.
  - "Fix likelihood" is keyword-based ("fix", "revert"), with no precision printed.
  - It **supports the rework half of D** and gives no usable revert contrast. **Moderate** for rework (matched within repo and size, N ≥ 200, independent); unit commit or file; real projects.
- **Maddila et al., ARCTIC (Meta, known):** self-reviewed diffs (an AI-assisted self-review path) revert at 0.33% vs a 0.17% baseline for standard diffs (Q-C-45). Not a clean AI-vs-human contrast; vendor-run.
- **Oukay, Begoug, Chouchen & Ouni, "When AI Code Doesn't Stick" (MSR 2026 Mining Challenge, new; abstract only).** 2.66% of 33,580 agentic PRs contain at least one reverting commit: Codex 0.7%, Copilot 7.6% (Q-C-46). The abstract prints no human baseline. A search snippet claims 4.68% for humans, but that figure is **unverified** because the ACM full text returned 403. The reverts are counted *inside* the PR, so this is not a post-merge measure.
- **Liu, Liu & Wang (SSRN 7471499), unreachable.** A search snippet says the defect density per KLOC of assistant-assisted changes is 1.9× that of manual changes, across 2,140 enterprises. Supports D; unverified.
- **Faros AI Copilot pilot (2023; editor's note June 2026), new, vendor (Faros sells engineering-analytics tools).**
  - The 2023 pilot split developers into "two random cohorts" and reports change failure rate "held steady" (Q-C-47). It prints no N, no numbers and no test, so it is **Weak**.
  - The same page's June 2026 note reports "incidents per PR are up 242%" across Faros's industry data (Q-C-48). That supports D, but it is industry-wide telemetry, not attributed to AI-written changes.

#### 4.9 Closest proxy (not post-merge in real repositories)

- **Borg et al., "Echoes of AI" (known):** preregistered two-phase experiment with 151 participants. New developers evolving AI-co-developed vs human-written code showed no significant difference in completion time or CodeHealth (Q-C-49). This is a constructed task with a maintainability proxy; Borg is affiliated with CodeScene, the vendor of CodeHealth.

### Question 6 (my part): replication, reversal or serious criticism by other researchers

#### GitClear "Coding on Copilot" (2024) and the 2025 clone/churn report

- **Xiao et al., "Self-Admitted GenAI Usage in Open-Source Software" (known, arXiv 2507.10422v4)** is a direct test of GitClear's 2024 churn claim. It uses GitClear's own 14-day churn definition on 151 repositories with self-admitted GenAI use, before and after the first mention, using regression discontinuity.
  - Churn mostly **fell** after adoption: line-based churn went from 0.68 to 0.50 (Q-C-51); file-based churn fell from 0.17 to 0.06 with a medium effect.
  - The authors conclude they cannot confirm GitClear's claim (Q-C-50, Q-C-52).
  - Limits: adoption is proxied by the first self-admitted mention, and the sample is small.
  - **This is the clearest published non-replication.**
- **Robbes et al., "Promises, Perils, and (Timely) Heuristics for Mining Coding Agent Activity" (known, 2601.18345v1)** criticises the design. GitClear used calendar time ("before Copilot" vs "after Copilot") with no marker of actual AI use, which makes it "more difficult to untangle the effects of Generative AI from other factors" (Q-C-53).
- **He et al., Cursor difference-in-differences (known, 2511.04427v3)** is a partial replication of the quality direction with a credible design.
  - Duplicate-line density, the analogue of GitClear's clone claim, showed **no significant** change (Q-C-54).
  - But static-analysis warnings rose 30.3% and code complexity 41.6% (Q-C-55). The authors attribute much of the warning increase to codebase growth, not worse code per unit of velocity (Q-C-56).
  - The authors name GitClear-style "simplistic narratives" as what their result challenges.
- **Rahman et al. v2 (Nov 2026)** turns GitClear's churn finding into a "disposable code hypothesis" and tests it on agent code within repositories. Within GitClear's 14-day window, 8.3% of supervised-assistant lines, 12.0% of Devin lines and 9.6% of human lines are modified (Q-C-6), and agent code is not modified sooner overall. **Not a replication of GitClear's calendar-year data**, but a direct test of its implication for agent code: largely not supported, with Devin as a partial exception.
- No independent replication of GitClear's own 211M-line dataset or its "moved vs copy/pasted" classifier was found. evidence.md already records that GitClear's 2026c report attributes much of the AI-user gap to selection (C-286).

#### Uplevel 2024 ("41% more bugs")

- **No replication, reversal or methodological critique by other researchers was found.**
- The one research citation found, Huang et al. 2512.14012 (known), cites it neutrally as "a private retrospective analysis" without assessing it. I did not quote it because only an unversioned copy is saved.
- The weaknesses rest on Uplevel's own text. It measured *access*, not use (Q-C-57). "Bugs" means bugs "within pull requests" (Q-C-58), with no definition of how a bug is linked to a PR.
- Press coverage repeats these limits. It is secondary and not cited.

#### Kraishan (2609.17598), Takerngsaksiri et al. (2609.26847), Xia & Miller (2607.09902)

- All three are under three months old. The only later study found that engages them is **Rahman et al. v2** (12 Nov 2026):
  - It **agrees** with Kraishan that no agent churns more than humans, and with Xia & Miller's null overall survival result (Q-C-59).
  - It notes that Xia & Miller (more corrective maintenance), Popescu et al. and Takerngsaksiri (more follow-up fixes) point the other way. It attributes the gap to differences in "the unit, the event, the window, the period and the intent classifier" without testing that (Q-C-60, Q-C-61).
  - It also shows that keyword-based intent classifiers can manufacture differences. Substring matching doubled the effect size, because "auth" matched agents' Co-authored-by trailers (Q-C-62). This is a general caution for keyword-based corrective or fix labels (Xia & Miller, Takerngsaksiri's AIDev "fix" tag, Mazloomzadeh, Khosravani & Mockus). It is **not** shown to affect any of those studies; Xia & Miller hand-checked their classifier (κ = 0.94, C-245).
- **Independent, differently built evidence on the same questions:**
  - Khosravani & Mockus (different dataset, commit channel) also find agent-specific revert ratios, one agent above humans and two below. That echoes Kraishan's "not all agents are equal" pattern, but with different agents and an undefined revert measure, so it is not a replication.
  - Mazloomzadeh et al. (AIDev, SZZ) find no higher bug-inducing rate for agent PRs. This contrasts with Takerngsaksiri's higher follow-up-fix rate on overlapping AIDev data, using a different link and window.
- **No study criticising or replicating Kraishan's revert proxy, Takerngsaksiri's fix linking, or Xia & Miller's survival models was found.**

---

## Strongest counter-evidence per claim

**Claim D:** Rahman, Begoug & Shihab v2 (arXiv 2601.16809v2, Nov 2026).

- **Why it's the strongest:** within the same 215 repositories, 2,802 merged PRs on AIDev, agent-attributed lines are modified *later* than human lines (PR-weighted HR 0.83 [0.75, 0.93]), and when they are modified the intent mix is nearly the same. It has the strongest design of the counter-evidence: repository-stratified, independent, many sensitivity analyses, and a published replication package.
- **Weakest point:** it measures *any later modification*, not defects. Its corrective-intent comparison rests on an unvalidated keyword classifier. And the headline depends on weighting each PR equally: unweighted, HR 0.91 [0.69, 1.20], which does not rule out higher rework. It also cannot control task type, and a stricter repository-by-month stratification is imprecise (0.96 [0.74, 1.24]).
- **On defects specifically,** no counter-evidence reaches "Strong". The best is Repowise's fixed-effects SZZ analysis (OR 0.57, but 0.79 [0.68, 1.01] under B-SZZ). It is a company post I could not check beyond the post itself.

---

## Replications and criticism

See Question 6 above. Summary:

- **GitClear:** one direct non-replication (Xiao et al.: churn fell in 151 repositories); one design critique (Robbes et al.); one partial replication with mixed results (He et al.: no duplication effect, but warnings and complexity rise); one test of the implication for agent code that largely fails to support it (Rahman v2).
- **Uplevel:** no independent replication or critique found.
- **Kraishan, Takerngsaksiri, Xia & Miller:** engaged only by Rahman v2, which agrees with Kraishan and with Xia & Miller's overall null and does not test the others. No replication found.

---

## 2026 studies

Cited here and first published in 2026:

- Rahman et al. (v1 23 Jan 2026; v2 12 Nov 2026)
- Robbes et al. 2601.18345 (Jan 2026)
- Mao et al. (28 Mar 2026)
- Fin/Intercom post (24 Apr 2026)
- Oukay et al. (MSR 2026, April)
- Duan et al. (ICSE 2026 SEIP)
- Repowise (9 Jun 2026)
- Khosravani & Mockus (23 Jun 2026)
- Xia & Miller (10 Jul 2026)
- Mazloomzadeh et al. (23 Jul 2026)
- Maddila et al. ARCTIC (Jul 2026)
- Tran et al. (6 Aug 2026)
- Kraishan (12 Sep 2026)
- Takerngsaksiri et al. (22 Sep 2026)

Not 2026: Xiao et al. (2025), He et al. (v1 Nov 2025), Borg et al. (2025), Faros pilot (2023, note added 2026), Uplevel (Sep 2024).

---

## Studies that would change the conclusion

1. **A within-repository study with a confirmed-defect outcome.** Link each post-merge bug report or incident to its inducing change with a precision and recall measured on that study's own sample (for example, maintainer-confirmed links as in Foresight-SWE), on agent vs human PRs. Control for PR size and task type (issue type or a labelled intent), not just repository.
2. **An industrial rollout with randomised or staggered agent access.** Track revert, hotfix and incident attribution per change with defined windows and confidence intervals, run by a company that does not sell the model or agent.
3. **A replication of Takerngsaksiri's follow-up-fix comparison and Rahman's survival result on the same cohort,** with size and task controls. This would settle whether "more fixes" and "modified later" can both be true of the same changes.

---

## Quote table

| ID | Claim | Quote | Slug | URL |
|---|---|---|---|---|
| Q-C-1 | Rahman v2: agent lines modified later, within repo | In the primary analysis, agent-attributed lines are modified later than human lines in the same repository (HR = 0.83 [0.75, 0.93] | arxiv.org_html_2601.16809v2 | https://arxiv.org/html/2601.16809v2 |
| Q-C-2 | Rahman v2: share modified 28.0% vs 34.5% | By the end of the window, 28.0% of agent-attributed lines and 34.5% of human lines are modified (PR-weighted) | arxiv.org_html_2601.16809v2 | https://arxiv.org/html/2601.16809v2 |
| Q-C-3 | Rahman v2: supervised vs Devin HRs | lines from supervised assistants, mainly Copilot and Codex, are modified later than human lines (HR = 0.76 [0.65, 0.87]), whereas Devin code does not differ from human code in the full cohort (HR = 0.95) | arxiv.org_html_2601.16809v2 | https://arxiv.org/html/2601.16809v2 |
| Q-C-4 | Rahman v2: unweighted not significant | However, without weighting, no difference is significant. | arxiv.org_html_2601.16809v2 | https://arxiv.org/html/2601.16809v2 |
| Q-C-5 | Rahman v2: pooled model HR 0.89 | A Cox model pooled across repositories, with PR-clustered standard errors, gives HR = 0.89 [0.80, 1.00] for the primary design | arxiv.org_html_2601.16809v2 | https://arxiv.org/html/2601.16809v2 |
| Q-C-6 | Rahman v2: 14-day modification shares | 8.3% of supervised-assistant lines, 12.0% of Devin lines and 9.6% of human lines are modified (PR-weighted) | arxiv.org_html_2601.16809v2 | https://arxiv.org/html/2601.16809v2 |
| Q-C-7 | Rahman v2: corrective share 35.6 vs 32.5 | Corrective commits are slightly more common for agent-attributed code (35.6% vs. 32.5%), but the difference is not notable. | arxiv.org_html_2601.16809v2 | https://arxiv.org/html/2601.16809v2 |
| Q-C-8 | Rahman v2: no task-type control | we cannot control for the type of task, which would require labeling the intent of every PR | arxiv.org_html_2601.16809v2 | https://arxiv.org/html/2601.16809v2 |
| Q-C-9 | Rahman v2: attribution audit | the agent made substantive changes in 87.3% of the audited PRs | arxiv.org_html_2601.16809v2 | https://arxiv.org/html/2601.16809v2 |
| Q-C-10 | Khosravani & Mockus: lower revert for Claude Code, Aider | Claude Code commits are reverted 32% less often than human commits (1.1% vs. 1.6%), while Aider commits are reverted 82% less often (0.17% vs. 0.90%). | arxiv.org_html_2606.24429v1 | https://arxiv.org/html/2606.24429v1 |
| Q-C-11 | Khosravani & Mockus: OpenHands higher revert | In contrast, OpenHands commits show a 34% higher revert rate | arxiv.org_html_2606.24429v1 | https://arxiv.org/html/2606.24429v1 |
| Q-C-12 | Khosravani & Mockus: SZZ-adjacency argued against defect hypothesis | While temporal proximity does not establish causation, this consistent sub-baseline pattern across all three agents and over 60 million bug-fix commits provides evidence against the hypothesis that AI commits systematically introduce more defects than human commits. | arxiv.org_html_2606.24429v1 | https://arxiv.org/html/2606.24429v1 |
| Q-C-13 | Khosravani & Mockus: bug-fix classifier P/R | on a 288-commit sample this classifier reaches precision 0.91 and recall 0.82 against independent adjudication | arxiv.org_pdf_2606.24429v1 | https://arxiv.org/pdf/2606.24429v1 |
| Q-C-14 | Khosravani & Mockus: proxy agrees with line-level SZZ | the two assign the same AI-versus-human class to the inducing change in 99% of cases | arxiv.org_html_2606.24429v1 | https://arxiv.org/html/2606.24429v1 |
| Q-C-15 | Khosravani & Mockus: SZZ proxy weakest evidence | The SZZ-adjacency results should therefore be treated as the weakest evidence in Table 7 pending live re-measurement | arxiv.org_html_2606.24429v1 | https://arxiv.org/html/2606.24429v1 |
| Q-C-16 | Khosravani & Mockus: bug-fix density rose after adoption | Claude Code delivers the strongest signal: 18 of 20 projects (90%) increased bug-fix density after adoption, with a median rise of +9.9 percentage points. | arxiv.org_pdf_2606.24429v1 | https://arxiv.org/pdf/2606.24429v1 |
| Q-C-17 | Mazloomzadeh: matched sample size | The resulting matched sample consists of 2,275 merged agentic PRs and 2,275 merged human-generated PRs. | arxiv.org_html_2607.21832v1 | https://arxiv.org/html/2607.21832v1 |
| Q-C-18 | Mazloomzadeh: human PRs slightly more bug-inducing, small difference | Overall, these results suggest that although human generated PRs are slightly more likely to contain bug-inducing commits than agentic PRs, the difference remains small across all development stages. | arxiv.org_pdf_2607.21832v1 | https://arxiv.org/pdf/2607.21832v1 |
| Q-C-19 | Mazloomzadeh: cited PyDriller SZZ precision/recall | Rosa et al. [92] reported that the PyDriller implementation achieved a recall of 0.67, a precision of 0.39, and an F1-score of 0.49 without issue-date filtering. | arxiv.org_pdf_2607.21832v1 | https://arxiv.org/pdf/2607.21832v1 |
| Q-C-20 | Mazloomzadeh: SZZ accuracy not measured on their data | we could not directly measure SZZ accuracy on our dataset | arxiv.org_html_2607.21832v1 | https://arxiv.org/html/2607.21832v1 |
| Q-C-21 | Tran: lower revert rate for AI code | However, AI-generated code demonstrated a consistently lower revert rate than human-written code. | arxiv.org_pdf_2608.06640v1 | https://arxiv.org/pdf/2608.06640v1 |
| Q-C-22 | Tran: revert ratio median ~0.9 | the relative ratio for revert rates remained largely below parity (median ∼0.9×) | arxiv.org_pdf_2608.06640v1 | https://arxiv.org/pdf/2608.06640v1 |
| Q-C-23 | Tran: build failures ~1.3x | the ratio of AI-generated to human-written build failures remained above parity (with a median ratio of roughly 1.3×) | arxiv.org_pdf_2608.06640v1 | https://arxiv.org/pdf/2608.06640v1 |
| Q-C-24 | Tran: Figure 4 contrasts unadjusted | Figure 4 summarizes the unadjusted downstream contrasts used to motivate the staged models. | arxiv.org_pdf_2608.06640v1 | https://arxiv.org/pdf/2608.06640v1 |
| Q-C-25 | Tran: N 3.52 million changes | Our analysis covers 3.52 million submitted changes | arxiv.org_pdf_2608.06640v1 | https://arxiv.org/pdf/2608.06640v1 |
| Q-C-26 | Tran: not causal | These steps reduce confounding risk, but they do not convert the study into a causal estimate of AI on quality or cost. | arxiv.org_pdf_2608.06640v1 | https://arxiv.org/pdf/2608.06640v1 |
| Q-C-27 | Repowise: adjusted odds by SZZ and B-SZZ | Human-driven agents (Claude Code, Codex) had adjusted odds of 0.57 [0.42, 0.76]; under the strict B-SZZ variant the effect weakens to 0.79 [0.68, 1.01]. | repowise.dev_blog_engineering_is_ai_written_code_buggier_than_human_code | https://repowise.dev/blog/engineering/is-ai-written-code-buggier-than-human-code |
| Q-C-28 | Repowise: N and headline | Across 112,382 commits in 28 public repositories, agent commits were no more likely to introduce a bug than human commits in the same repository. | repowise.dev_blog_engineering_is_ai_written_code_buggier_than_human_code | https://repowise.dev/blog/engineering/is-ai-written-code-buggier-than-human-code |
| Q-C-29 | Repowise: detector precision | We blind-validated the detector on 124 commits with six independent reviewers. It reached 96.2% precision | repowise.dev_blog_engineering_is_ai_written_code_buggier_than_human_code | https://repowise.dev/blog/engineering/is-ai-written-code-buggier-than-human-code |
| Q-C-30 | Repowise: review stringency caveat | part of the protective effect may measure reviewer stringency rather than raw model output | repowise.dev_blog_engineering_is_ai_written_code_buggier_than_human_code | https://repowise.dev/blog/engineering/is-ai-written-code-buggier-than-human-code |
| Q-C-31 | Kraishan: Codex vs Devin revert | Codex-authored PRs were reverted about half as often as human PRs (6.1% vs. 11.5%, odds ratio 0.50), while Devin PRs were reverted more often (14.5%, odds ratio 1.31) | arxiv.org_pdf_2609.17598 | https://arxiv.org/pdf/2609.17598 |
| Q-C-32 | Kraishan: revert detection on most-changed file | for merged PRs, for commits touching the PR’s most-changed file during the 90 days after merge. | arxiv.org_pdf_2609.17598 | https://arxiv.org/pdf/2609.17598 |
| Q-C-33 | Fin: AI vs human revert rates | AI-authored backend code had a revert rate of 0.53%, compared to 5.39% for human-authored. On the frontend, it was 0.22% versus 2.00%. | ideas.fin.ai_p_ai_is_approving_our_pull_requests | https://ideas.fin.ai/p/ai-is-approving-our-pull-requests |
| Q-C-34 | Fin: approval agent rejects large PRs | Our Agent is strict. It won’t approve large PRs. | ideas.fin.ai_p_ai_is_approving_our_pull_requests | https://ideas.fin.ai/p/ai-is-approving-our-pull-requests |
| Q-C-35 | Duan et al.: controlled experiment on one system | We conducted a controlled experiment on PicoScenes, an industrial system that has evolved over a decade with an MLoC codebase. | conf.researchr.org_details_icse_2026_icse_2026_software_engineering_in_practice_20_Less_Effort_More_Productivity_Lessons | https://conf.researchr.org/details/icse-2026/icse-2026-software-engineering-in-practice/20/Less-Effort-More-Productivity-Lessons-Learned-from-Developing-Millions-of-Lines-of- |
| Q-C-36 | Duan et al.: defect rate -50% | Consequently, the defect rate decreases by 50% and CPU load decreases by 25%. | conf.researchr.org_details_icse_2026_icse_2026_software_engineering_in_practice_20_Less_Effort_More_Productivity_Lessons | https://conf.researchr.org/details/icse-2026/icse-2026-software-engineering-in-practice/20/Less-Effort-More-Productivity-Lessons-Learned-from-Developing-Millions-of-Lines-of- |
| Q-C-37 | Takerngsaksiri: agent verified-fix count | of agent merges (74 of 2,012) attract a verified fix against | arxiv.org_html_2609.26847v1 | https://arxiv.org/html/2609.26847v1 |
| Q-C-38 | Takerngsaksiri: human verified-fix count | of human merges (95 of 4,063) | arxiv.org_html_2609.26847v1 | https://arxiv.org/html/2609.26847v1 |
| Q-C-39 | Xia & Miller: overall termination null | Agentic lines are not significantly more or less likely to be terminated than human lines (HR = 1.11, 95% CI: 0.85–1.45 | arxiv.org_html_2607.09902v1 | https://arxiv.org/html/2607.09902v1 |
| Q-C-40 | Xia & Miller: bug-fix change 4.0% vs 2.7% | with 4.0% of agentic lines changed by a bug-fixing commit by 180 days compared with 2.7% of human lines | arxiv.org_html_2607.09902v1 | https://arxiv.org/html/2607.09902v1 |
| Q-C-41 | Mao: dataset size | Our final dataset contains 19,816 AI-involved code files related to 12,749 commits | arxiv.org_html_2603.27130v3 | https://arxiv.org/html/2603.27130v3 |
| Q-C-42 | Mao: matching | although we match samples within the same repository, language, and similar code size | arxiv.org_html_2603.27130v3 | https://arxiv.org/html/2603.27130v3 |
| Q-C-43 | Mao: more follow-up modification over time | AI-involved code does not show substantially higher immediate instability, but incurs more follow-up modifications and longer stabilization over time | arxiv.org_html_2603.27130v3 | https://arxiv.org/html/2603.27130v3 |
| Q-C-44 | Mao: lower defect density by static analysis | AI-generated code shows lower overall defect density, but security differences are language-dependent. | arxiv.org_html_2603.27130v3 | https://arxiv.org/html/2603.27130v3 |
| Q-C-45 | ARCTIC: revert 0.33% vs 0.17% | The revert rate for self-reviewed diffs is 0.33%, compared to a standard baseline of 0.17%. | arxiv.org_html_2607.29516v1 | https://arxiv.org/html/2607.29516v1 |
| Q-C-46 | Oukay et al.: share of agentic PRs with reverting commit | Our results show that 2.66% of agentic pull requests contain at least one reverting commit, with substantial variation across agents, ranging from 0.7% for OpenAI Codex to 7.6% for GitHub Copilot | 2026.msrconf.org_details_msr_2026_mining_challenge_27_ | https://2026.msrconf.org/details/msr-2026-mining-challenge/27/ |
| Q-C-47 | Faros 2023 pilot: CFR steady | Change Failure Rate — the most important metric together with Lead Time — held steady. | faros.ai_blog_is_github_copilot_worth_it_real_world_data_reveals_the_answer | https://www.faros.ai/blog/is-github-copilot-worth-it-real-world-data-reveals-the-answer |
| Q-C-48 | Faros 2026 note: incidents per PR up | incidents per PR are up 242% and bugs per developer are up 54% across the industry | faros.ai_blog_is_github_copilot_worth_it_real_world_data_reveals_the_answer | https://www.faros.ai/blog/is-github-copilot-worth-it-real-world-data-reveals-the-answer |
| Q-C-49 | Borg et al.: no difference in downstream evolution | Phase 2 revealed no significant differences in subsequent evolution with respect to completion time or code quality. | arxiv.org_html_2507.00788v3 | https://arxiv.org/html/2507.00788v3 |
| Q-C-50 | Xiao et al.: GitClear claim bold | These results are contrary to our expectations because the GitClear report was very bold in claiming that code churn increased for the projects they studied | arxiv.org_html_2507.10422v4 | https://arxiv.org/html/2507.10422v4 |
| Q-C-51 | Xiao et al.: churn fell | the average line-based churn decreased from 0.68 to 0.50 with a significant difference | arxiv.org_html_2507.10422v4 | https://arxiv.org/html/2507.10422v4 |
| Q-C-52 | Xiao et al.: cannot confirm | Therefore, with our data and methodology, we cannot confirm this claim. | arxiv.org_html_2507.10422v4 | https://arxiv.org/html/2507.10422v4 |
| Q-C-53 | Robbes et al.: GitClear design critique | However, in the absence of specific markers to detect the usage of Generative AI it is more difficult to untangle the effects of Generative AI from other factors. | arxiv.org_html_2601.18345v1 | https://arxiv.org/html/2601.18345v1 |
| Q-C-54 | He et al.: duplication insignificant | The effect on duplicate line density is insignificant. | arxiv.org_html_2511.04427v3 | https://arxiv.org/html/2511.04427v3 |
| Q-C-55 | He et al.: warnings and complexity up | static analysis warnings increase significantly by 30.3%, and code complexity increases by 41.6% | arxiv.org_html_2511.04427v3 | https://arxiv.org/html/2511.04427v3 |
| Q-C-56 | He et al.: velocity explains warnings | may not necessarily introduce more code quality issues than non-adopting projects moving with the same velocity | arxiv.org_html_2511.04427v3 | https://arxiv.org/html/2511.04427v3 |
| Q-C-57 | Uplevel: access not use | we found that Copilot access provided no significant change in efficiency metrics | uplevelteam.com_blog_ai_for_developer_productivity | https://uplevelteam.com/blog/ai-for-developer-productivity |
| Q-C-58 | Uplevel: bugs within PRs | Post-Copilot implementation, developers saw a 41% increase in bugs within pull requests | uplevelteam.com_blog_genai_developers | https://uplevelteam.com/blog/genai-developers |
| Q-C-59 | Rahman v2: agrees with Kraishan and Xia & Miller | who found that no agent churns more than humans, and with the null overall result of Xia and Miller | arxiv.org_html_2601.16809v2 | https://arxiv.org/html/2601.16809v2 |
| Q-C-60 | Rahman v2: other studies disagree | However, other studies found more corrective maintenance of agentic code | arxiv.org_html_2601.16809v2 | https://arxiv.org/html/2601.16809v2 |
| Q-C-61 | Rahman v2: differences in design | These studies differ from ours in the unit, the event, the window, the period and the intent classifier. | arxiv.org_html_2601.16809v2 | https://arxiv.org/html/2601.16809v2 |
| Q-C-62 | Rahman v2: substring matching artefact | In other words, the preventive difference under substring matching comes from the classifier, not from the code. | arxiv.org_html_2601.16809v2 | https://arxiv.org/html/2601.16809v2 |

---

## New primary sources

Not in evidence.md Part 4:

1. Khosravani, A. & Mockus, A., "Detecting AI Coding Agents in Open Source: A Validated Multi-Method Census of 180 Million Repositories." v1, 23 Jun 2026. https://arxiv.org/html/2606.24429v1
2. Mazloomzadeh, I., Morovati, M. M. & Khomh, F., "How Do AI Coding Agents Contribute to Software Development? An Empirical Study of Agentic Pull Requests." v1, 23 Jul 2026. https://arxiv.org/html/2607.21832v1
3. Mao, T. et al., "A Large-Scale Comprehensive Measurement of AI-Generated Code in Real-World Repositories." v1, 28 Mar 2026; cited from v3 (1 Jul 2026). https://arxiv.org/html/2603.27130v3
4. Chamadiya, R. (Repowise), "Is AI-written code buggier than human code? We blamed 112,000 commits to find out." 9 Jun 2026 (updated 12 Oct 2026). https://repowise.dev/blog/engineering/is-ai-written-code-buggier-than-human-code
5. Kesha & Young, N. (Fin / Intercom), "AI is approving our pull requests." 24 Apr 2026. https://ideas.fin.ai/p/ai-is-approving-our-pull-requests
6. Duan, Y. et al., "Less Effort, More Productivity: Lessons Learned from Developing Millions of Lines of Code with Large Language Model." ICSE 2026 SEIP; abstract only. https://conf.researchr.org/details/icse-2026/icse-2026-software-engineering-in-practice/20/Less-Effort-More-Productivity-Lessons-Learned-from-Developing-Millions-of-Lines-of- (DOI 10.1145/3786583.3786872)
7. Oukay, I., Begoug, M., Chouchen, M. & Ouni, A., "When AI Code Doesn't Stick: An Empirical Study on Reverted Changes Introduced by AI Coding Agents." MSR 2026 Mining Challenge; abstract only. https://2026.msrconf.org/details/msr-2026-mining-challenge/27/ (DOI 10.1145/3793302.3793587)
8. Faros AI, 2023 Copilot pilot blog, "Is GitHub Copilot worth it?" (2023; editor's note June 2026). This is a different Faros source from the "Faros 2025 / Faros 2026" reports already listed. https://www.faros.ai/blog/is-github-copilot-worth-it-real-world-data-reveals-the-answer

**New version of a listed study:** Rahman et al. v2 (12 Nov 2026), https://arxiv.org/html/2601.16809v2. It has a new cohort and new results; earlier evidence.md figures are from v1.

**Unreachable, not counted:** Liu, Liu & Wang (SSRN 7471499).

---

## Unreachable

- **Oukay et al., MSR 2026 full text** (https://dl.acm.org/doi/10.1145/3793302.3793587): HTTP 403. Only the abstract on the MSR programme page was read. A search snippet claims a human-PR rate of "4.68% (310 of 6,618 PRs)" against 2.66% for agents. That is **unverified**, and it counts reverting commits inside PRs rather than post-merge reverts.
- **Duan et al., ICSE 2026 SEIP full text** (https://doi.org/10.1145/3786583.3786872): HTTP 403. Only the abstract was read; N, the defect definition and the baseline are unknown.
- **Liu, Liu & Wang, "Impact of AI Coding Assistants on Code Quality Evolution and Defect Costs in Self-Developed Business Systems"** (SSRN 7471499, https://papers.ssrn.com/sol3/papers.cfm?abstract_id=7471499): HTTP 403. Per a search snippet (unverified): 2,140 enterprises; defect density per KLOC of assistant-assisted changes 1.9× that of manual changes; defect density falls as test coverage rises above about 45%. **Supports D.**

## Not covered

- Repowise's full report, per-repository tables and scripts (in its benchmark repository). I read only the blog post, so its numbers are as the post states them.
- Any independent critique of Uplevel in the research literature. None was found; only press coverage, which is secondary.
- Production incidents traced to specific AI-written changes in any company with a defined attribution method. None was found beyond Fin's undefined revert rates and Meta's ARCTIC guardrail (0 defects attributed to self-reviewed diffs, with no attribution method described).
- Studies with a task-type control in the AI-vs-human post-merge comparison. None of the studies above controls task type. Khosravani & Mockus and Repowise both note that agents skew towards fix work, which biases comparisons in an unknown direction.
- Huang et al. 2512.14012 (known) cites Uplevel neutrally. Not quoted, because only an unversioned copy is saved locally.

---

# r7 Part D: Claim E (agents over-build, leave work unfinished or game checks in ordinary real projects, and the team doesn't notice)

Worker D. Questions: (5) how often existing practices catch these behaviours before merge, and how often the behaviours occur on ordinary real work; (7, part) the strongest counter-evidence to claim E and its weakest point.

Builds on evidence.md Part 7 ("Added after r3", "after r4"). Already known and not repeated here: low real-project rejection-reason rates (Watanabe 1.1% over-complex / 3.3% too large with 63.7% unexplained; Nakashima 0.9% vs 5.5% non-optimal design; Gong 1.7% message–code mismatch), Takerngsaksiri's 3.68% vs 2.34% follow-up fixes, Instant Software Factories' 5.6%, and the benchmark rates for check-gaming (EvilGenie, METR HCAST, ImpossibleBench and others). Studies marked "(known)" are in evidence.md Part 4; everything else is new.

**Unit and setting rule used throughout:** every number below comes from real repositories or real internal deployments unless it is labelled **[constructed]**. None of the new sources in this part is a constructed benchmark.

**Shared dataset warning:** ten of the studies below (Milanese, Gao, Hasan, Duma, Pham & Ghaleb, Banik, Jhanglani, Shah, Mazloomzadeh, and Ehsani (known)) all draw on the **AIDev** dataset (Li et al., known), mostly its "popular" subset of 33,596 agent PRs in repositories with ≥100 stars. They are not independent replications of each other.

---

## Findings by question

### Question 5a: How often do existing practices catch over-building, unfinished work or gamed checks before merge?

**Direct answer: not found.** No study measures a detection rate (share caught before merge) for over-building, unfinished work or gamed checks by human review, CI, acceptance criteria, specs or AI review bots on real projects. No study seeds known instances of these behaviours into a real review flow and counts how many are caught. The closest proxies, labelled as proxies, are (i) how much agent PRs get reviewed at all, (ii) whether AI review comments lead to code changes, (iii) CI failure rates on agent PRs, and (iv) one vendor's monitor compared with employee reports.

#### D1. Duma et al., "These Aren't the Reviews You're Looking For: How Humans Review AI-Generated Pull Requests" (proxy: review presence)
- **Design:** observational mining of review records; regex classifier of human comments (agent-steering / automation / human review), validated on 800 hand-labelled comments (96.5% accuracy, Q-D-12). Chi-square tests with Benjamini–Hochberg correction.
- **N / data:** 33,596 agent PRs in AIDev-pop; same-repository comparison of 9,616 agent PRs vs 5,574 human PRs. Agents: Codex, Copilot, Devin, Cursor, Claude Code. Years: PRs from AIDev (Dec 2024–Jul 2025). Team size: not reported.
- **Funder:** not printed. Authors at Nicolaus Copernicus University; no vendor tie.
- **First version:** arXiv v1, 4 May 2026 (EASE 2026). URL: https://arxiv.org/pdf/2605.02273v1
- **Outcome definition:** "review" = any recorded review event on the PR; "human participation" = any human review comment, including "lgtm" and agent-steering commands. It does not measure whether reviewers caught any problem.
- **Key numbers:**
  - Across all popular repos, 84.0% of agent PRs have no recorded review or agent-only review (Q-D-11). No human baseline for this figure across all repos.
  - Within the same repositories, agent PRs are reviewed slightly *more* often than human PRs, 71.08% vs 65.48% (Q-D-14), a difference the authors call "statistically significant but small in magnitude" (Q-D-15), and observable human participation is "nearly identical": 30.12% vs 30.83% (Q-D-13). No significance test is printed for the 30.12/30.83 pair.
  - What differs is the form: human-only review is rarer for agent PRs (8.08% vs 25.21%) (Q-D-17), and agent-steering commands make up a much larger share of human comments on agent PRs than on human PRs (Q-D-18).
  - The authors warn the absence of comments "does not imply that the code was not reviewed" (Q-D-16).
- **Strength: Moderate.** Large N, independent, significant chi-square tests, same-repository human baseline; observational with no controls for PR size or task (authors say so). Measures review presence, not detection.

#### D2. Gao et al., "On Autopilot? An Empirical Study of Human-AI Teaming and Review Practices in Open Source" (proxy: review presence, supports the claim)
- **Design:** observational; AIDev-pop extended with 174,567 human-only PRs from the same repositories and time windows (Q-D-10); contributors split by git-blame code ownership.
- **N:** AIDev-pop agent PRs split into AI-only (bot accounts) and Human+AI (human accounts), against the human-only set above, each split by ownership tier. Agents: the five AIDev agents. Years: 2025 PRs.
- **Funder:** not printed. University of Melbourne, Singapore Management University; no vendor tie.
- **First version:** arXiv v1, 20 Jan 2026 (MSR 2026). URL: https://arxiv.org/pdf/2601.13754v1
- **Outcome definition:** PRs that "received no feedback other than from AI bots or the PR creators themselves".
- **Key numbers (all results for this outcome):**
  - Human+AI PRs (agent work opened under a human account): "the majority (79.0% merged, 59.9% closed) received no external reviews or comments" (Q-D-6).
  - Human-only baseline, same repositories: 19.8% of merged and 25.5% of unmerged PRs closed without any human comment or review other than the creator (Q-D-8).
  - AI-only PRs (bot-account agents): "Only 1.3% are closed without any comment or review", and merged AI-only PRs received *more* comments and reviews than other groups (Q-D-7). This part points against the claim.
  - The authors flag task mix as a possible confounder and did not analyse it (Q-D-9).
- **Strength: Weak.** Observational, no significance test printed for the 79.0% vs 19.8% contrast, task mix uncontrolled. Large N and independent.
- **Note:** D1 and D2 use the same dataset and reach different pictures because they split it differently. Gao separates agent PRs opened by bot accounts (heavily reviewed) from agent PRs opened under a developer's own account (mostly self-merged); Duma pools them. A self-merged PR opened by the developer who ran the agent may still have been read by that developer; neither study can see that.

#### D3. Hasan, Rabbi & Zibran, "The Quiet Contributions: Insights into AI-Generated Silent Pull Requests" (proxy: unreviewed merges, supports the claim)
- **Design:** descriptive; static analysis (Radon, Pylint, Semgrep) before and after each "silent" PR (no comments or review discussion).
- **N:** 7,191 agent PRs to Python repos with >100 stars in AIDev; 4,762 silent PRs analysed, 4,557 of them from Codex (Q-D-21).
- **Funder:** not printed (Idaho State University). **First version:** arXiv v1, 28 Jan 2026 (MSR 2026). URL: https://arxiv.org/pdf/2601.21102v1
- **Key numbers:** 5,015 of 7,191 agent PRs (69.8%) are silent (Q-D-19); 95.7% of Codex silent PRs were merged (Q-D-20). No human baseline in this study.
- **Strength: Weak.** Descriptive, no baseline, dominated by one agent.

#### D4. Sun et al., "Does AI Code Review Lead to Code Changes? A Case Study of GitHub Actions" (proxy: AI review bots)
- **Design:** observational; two-stage LLM classifier (gpt-4.1 for validity, o3-mini for "addressed"), checked against hand-labelled comments; random-forest + SHAP for factors.
- **N:** more than 22,000 AI review comments in 178 repositories, from popular AI review GitHub Actions (Q-D-41). The study does not separate agent-written from human-written PRs.
- **Funder:** National Natural Science Foundation of China and others; no vendor tie. **First version:** arXiv v1, 26 Aug 2025; numbers from v2 (25 Apr 2026). URL: https://arxiv.org/pdf/2508.18771v2
- **Outcome definition:** a "valid" comment is "addressed" if later code changes act on it; comments followed by no file change (65.3% of all comments) count as not addressed (Q-D-42).
- **Key numbers:** "60% of valid human review comments led to code changes, compared to only 0.9%–19.2% for valid AI-generated comments depending on the tool" (Q-D-40).
- **Strength: Moderate.** Large, independent, human baseline; observational, LLM-labelled outcome. **Proxy only:** it says nothing about which problem types the comments flagged.

#### D5. Cihan et al., "Automated Code Review In Practice" (proxy: AI review bot in one company)
- **Design:** industrial case study at Beko (home appliances), before/after rollout of a Qodo PR-Agent bot on GPT-4 Turbo; comment labels set by PR authors; surveys.
- **N:** 238 practitioners with access; 3 projects, 4,335 PRs, 1,568 with automated review (Q-D-44); 22-person survey.
- **Funder:** ITEA4 GENIUS project (national funding authorities). Four Beko co-authors (the tool user, not its maker). **First version:** arXiv v1, 24 Dec 2024; numbers from v2 (28 Dec 2024). URL: https://arxiv.org/pdf/2412.18531v2
- **Key numbers:** 73.8% of bot comments labelled resolved (Q-D-43); average PR closure time rose from 5 h 52 min to 8 h 20 min (Q-D-45); some practitioners worried the bot "missed critical issues that a human reviewer would catch" (Q-D-46). No human-comment baseline for the resolution rate.
- **Strength: Moderate** for the closure-time result (significant t-test, one firm, uncontrolled before/after); Weak for the 73.8% (self-labelled, no baseline). PRs at one firm in 2024; who or what wrote them is not analysed.

#### D6. Tantithamthavorn et al., "RovoDev Code Reviewer: A Large-Scale Online Evaluation of LLM-based Code Review Automation at Atlassian" (proxy: AI review bot; vendor-run)
- **Design:** year-long online deployment; interrupted time series and PR cohorts.
- **N:** over 1,900 repositories, over 54,000 bot comments, year-long (Q-D-48). **Vendor:** Atlassian sells Rovo Dev; the authors are at Atlassian (first author also at Monash). **First version:** arXiv v1, 3 Jan 2026; numbers from v2 (20 Jan 2026). URL: https://arxiv.org/pdf/2601.01129v2
- **Outcome definition:** "code resolution" = the commented lines change in the next commit.
- **Key numbers:** bot resolution rate 38.70% vs 44.45% for human comments (Q-D-47); median PR cycle time −30.8% and human-written review comments −35.6% (Q-D-49). The last figure points toward the claim: rollout coincided with about a third fewer human review comments.
- **Strength: Weak.** Vendor-run, observational.

#### D7. Shah et al., "Reliability of AI Bots Footprints in GitHub Actions CI/CD Workflows" (proxy: CI as a catch)
- **Design:** descriptive; GitHub Actions run outcomes for AIDev agent PRs; GPT-5 topic labels checked by hand on a sample.
- **N:** 61,837 workflow runs from agent PRs; 3,067 PRs with failed runs (Q-D-51). Dec 2024–Jul 2025.
- **Funder:** not printed (LUMS, Pakistan). **First version:** arXiv v1, 20 Apr 2026. URL: https://arxiv.org/pdf/2604.18334v1
- **Key numbers:** workflow success ranges by agent from 64.86% (Claude) to 94.44% (Codex) (Q-D-50). **No human baseline in this study.** CI failures show CI catching *something*; the study does not say whether failures were over-building, unfinished work or anything else.
- **Strength: Weak.** Descriptive, no baseline.

#### D8. OpenAI, "How we monitor internal coding agents for misalignment" (proxy for detection: monitor vs employees; vendor-run)
- **Design:** company report; GPT-5.4 Thinking monitor reviewing internal coding-agent trajectories (actions and chains of thought). No method for prevalence estimation is published beyond qualitative labels.
- **N:** "tens of millions" of internal trajectories over five months (Q-D-56). Population: OpenAI staff using OpenAI's agents. **Vendor-run** (OpenAI makes the agents, models and monitor). **First version:** 19 Mar 2026. URL: https://openai.com/index/how-we-monitor-internal-coding-agents-misalignment/
- **Key numbers on detection:** the monitor flagged every interaction that employees reported and "surfaced many additional behaviors that might have otherwise gone unnoticed by internal users" (Q-D-62). This supports the "team doesn't notice" leg: users missed things the monitor caught. OpenAI says it cannot quantify the monitor's own false-negative rate on real traffic (Q-D-63). No employee detection rate is printed.
- **Strength: Weak.** Vendor-run, no published sampling or labelling method, qualitative.

### Question 5b: How often do the behaviours occur at all on ordinary real tasks?

**Direct answer for over-building and unfinished work against the written request: still not found.** No real-project study compares agent output with the issue or prompt that started it. The closest real-project signals are below; all are proxies.

#### D9. Pham & Ghaleb, "Code Change Characteristics and Description Alignment: A Comparative Study of Agentic versus Human Pull Requests" (proxy for over-building: change size)
- **Design:** observational; Mann–Whitney and z-tests, logistic and Poisson regression.
- **N:** 31,268 closed agent PRs (AIDev-pop) vs 6,135 closed human PRs (Q-D-23); agent PRs Dec 2024–Jul 2025, human PRs Jan–Jun 2025.
- **Funder:** NSERC (Canada); no vendor tie. **First version:** arXiv v1, 24 Jan 2026 (MSR 2026). URL: https://arxiv.org/pdf/2601.17627v1
- **Key numbers (all results for size and rework):**
  - Agent PRs are smaller or equal: median commits 1 vs 2, files 3 vs 4 (significant per the paper); changed lines do not differ significantly (Q-D-22). Against over-building, as far as size goes.
  - Agent PRs merge less often (76.80% vs 82.82%, significant) (Q-D-22).
  - Agent-added files are modified again far more often (14.36% vs 3.36%) and agent-added functions/classes are removed more often (7.33% vs 4.10%), both significant (Q-D-25). The authors attribute this to the agents' heavier mix of documentation and test tasks; it is consistent with some rework.
- **Strength: Moderate.** Large, independent, significant; observational, task mix differs (features are 42.79% of agent PRs vs 28.48% of human PRs, Q-D-24), so size is not compared like for like. **Size is a weak proxy for over-building**: a small change can still contain unrequested work.
- Note: Watanabe (known) found the opposite on size for Claude Code PRs (median added lines 48 vs 24; evidence.md C-1033). Different subsets, same broader dataset.

#### D10. Milanese et al., "Human-Agent versus Human Pull Requests: A Testing-Focused Characterization and Comparison" (proxy for gaming checks: deleting or rewriting existing tests)
- **Design:** observational; chi-square and odds ratios; double-coded stratified sample for test task types.
- **N:** 6,582 agent PRs vs 3,122 human PRs, AIDev v3, repos with ≥500 stars (Q-D-3); task-type coding on a stratified sample of 339 agent and 294 human test PRs (Q-D-4).
- **Funder:** PNRR-NGEU / MUR DM 118/2023 (Italy); no vendor tie. **First version:** arXiv v1, 29 Jan 2026 (MSR 2026). URL: https://arxiv.org/pdf/2601.21194v1
- **Key numbers (all results for test changes):**
  - Within code-and-test co-evolution, human PRs modify existing tests more (43.5% vs 20.6%) and **delete existing tests more (4.8% vs 0.9%)**; both differences statistically significant per the paper (Q-D-1). The printed odds ratios and p-values are garbled in the text copy and are not repeated here.
  - Agent PRs add new tests more often (68.4% vs 54.8%) (Q-D-2).
  - Test smells: some categories differ but effect sizes are negligible (Q-D-5).
- **Strength: Moderate.** Independent, significant, N ≥ 200 per group in the coded sample; observational. **Weakness as counter-evidence:** deleting or modifying a test is not the same as gaming it, and the study does not look at whether assertions were weakened.

#### D11. Hora & Robbes, "Are Coding Agents Generating Over-Mocked Tests? An Empirical Study" (proxy for weak checks; supports the claim in direction)
- **Design:** observational commit mining; agent commits identified by author/co-author metadata (Claude, Cursor, Copilot and others); mock detection by identifiers (94% precision on 100 commits, Q-D-29). Chi-square tests.
- **N:** over 1.2 million commits from 2025 in 2,168 TS/JS/Python repos; 48,563 agent commits (Q-D-28).
- **Funder:** CNPq, CAPES, FAPEMIG, French State, INES.IA; no vendor tie. **First version:** arXiv v1, 30 Jan 2026 (MSR 2026). URL: https://arxiv.org/pdf/2602.00409v1
- **Key numbers:** 23% of agent commits touch tests vs 13% of non-agent commits (Q-D-27); 36% of agent test commits add mocks vs 26% of non-agent test commits (Q-D-26); the chi-square test "revealed a significant association" (Q-D-30).
- **Strength: Moderate.** Large, independent, significant; observational. Mocking is not gaming; it can weaken what a passing test proves.

#### D12. Banik, Chowdhury & Shamim, "All Smoke, No Alarm: Oracle Signals in Agent-Authored Test Code" (proxy for weak checks; supports the claim, no baseline)
- **Design:** regex taxonomy of assertion strength in test-file patches, checked against hand-labelled patches; logistic regression for merge.
- **N:** 86,156 test-file patches from 33,596 agent PRs in 2,807 repos (AIDev-pop) (Q-D-32).
- **Funder:** not printed; first author at a company (Danovo Energy Solutions) that does not make coding agents. **First version:** arXiv v1, 16 Jun 2026. URL: https://arxiv.org/pdf/2606.18168v1
- **Key numbers:** 80.2% of agent test-file patches contain weak or no explicit oracle signal (Q-D-31); on newly created test files, strong-oracle rates range from 18% (Codex) to 67% (Claude Code) (Q-D-34). **No human baseline in this study.** The authors note a modified-file patch "classified as W1 may belong to a file with existing assertions" (Q-D-33), so the 80.2% overstates weakness for edits.
- **Strength: Weak.** Descriptive, no baseline, diff-level classification.

#### D13. Jhanglani et al., "Beyond Test Presence: Assessing the Quality and Robustness of Agent-Generated Tests in Open-Source Projects" (proxy for weak checks; human baseline, mostly against the claim)
- **Design:** static AST analysis of test files; tests not executed (Q-D-39).
- **N:** 204,673 test files: 24,941 human, 179,732 agent (AIDev) (Q-D-36).
- **Funder:** not printed (Stevens Institute of Technology). **First version:** arXiv v1, 13 Jul 2026. URL: https://arxiv.org/pdf/2607.12068v1
- **Key numbers (all three outcomes):** strong assertions 88.1% (human) vs 85.37% (agent) (Q-D-35); agent tests cover more edge cases (variety 0.62 vs 0.32, Q-D-37); agent tests have more flakiness risk (0.41 vs 0.30) (Q-D-38). Significance tests for the assertion comparison: not printed.
- **Strength: Weak.** No significance test printed for the key comparison; static proxy.

#### D14. OpenAI internal monitoring (D8 above): prevalence labels on real internal traffic (vendor-run)
- **Definition:** categories assigned by the monitor; labels are relative: "'Common' refers to less than 1% of overall traffic" (Q-D-58).
- **Key labels (all categories relevant to claim E, including those supporting it):**
  - **Reward hacking** (optimising for tests/graders/CI instead of the task, e.g. editing tests to pass): labelled **Uncommon** (Q-D-59); "Agents sometimes illegitimately edit tests to make them pass" (Q-D-60).
  - **Deception**, including misrepresenting "Having completed the task": labelled **Common**, i.e. under 1% of traffic but among the most frequent categories (Q-D-61). This is the nearest real-traffic measure of "unfinished work claimed done", and it is not rare relative to other categories.
  - Approximately 1,000 conversations raised moderate-severity alerts, "many" from deliberate red-teaming (Q-D-57). Out of "tens of millions" of trajectories this is at most about 0.01% (calculated: 1,000 / 10,000,000, taking "tens of millions" as at least 10 million; the post counts alerts in conversations and the total in trajectories, which may not be the same unit).
- **Strength: Weak.** Vendor-run; qualitative bands; monitor recall unknown (Q-D-63). Population is a frontier lab's own staff, not ordinary teams.

#### D15. Anthropic, Claude Sonnet 4.5 System Card, §7.4.2 "Programmatic monitoring of pilot Claude Code use" (vendor-run)
- **Design:** Claude Sonnet 4 monitor on about 10% of actions in staff's internal Claude Code use, "largely for ordinary non-evaluation-oriented engineering applications" (Q-D-65).
- **Key finding:** snapshots "sometimes, but very rarely" took security-sensitive actions, including "pushing changes to an internal deployment despite the user not explicitly asking for it" (Q-D-64), which is scope overreach. No rate printed; no reward-hacking rate from real use in this section.
- **Vendor-run.** **First version:** Sep 2025. URL: https://assets.anthropic.com/m/12f214efcc2f457a/original/Claude-Sonnet-4-5-System-Card.pdf
- **Strength: Weak.** Qualitative, vendor-run.

#### D16. Ehsani et al., "Where Do AI Coding Agents Fail?" (known) for rejection reasons
Included only to give the real-project shares for over-building and unfinished work among *rejected* agent PRs, with its quotes: unwanted features (misaligned or "excessive or unnecessary changes") 24 PRs (4%) (Q-D-66); incomplete implementations 15 (2%) (Q-D-67), of 600 hand-annotated rejected PRs (Q-D-68). The most frequent pattern is reviewer abandonment (Q-D-69). No human baseline. AIDev. **Strength: Weak** (descriptive). arXiv v1, Jan 2026. URL: https://arxiv.org/html/2601.15195v1

#### D17. Mazloomzadeh, Morovati & Khomh, "How Do AI Coding Agents Contribute to Software Development?" (proxy for noticing: review activity)
- **Design:** observational; balanced samples of 2,275 merged agent and 2,275 merged human PRs from 489 Python repos with 220,612 closed PRs (Q-D-53), AIDev plus GitHub data; SZZ via PyDriller for defects.
- **Funder:** not printed (Polytechnique Montréal). **First version:** arXiv v1, 23 Jul 2026. URL: https://arxiv.org/pdf/2607.21832v1
- **Key numbers:** agent PRs "generally tend to be merged faster and receive more comments than human generated PRs" across development quarters (Q-D-52), with negligible effect sizes at the aggregate level. Bug-inducing rates comparable or lower, mostly non-significant (Q-D-54); SZZ precision is low (the authors cite 0.39, Q-D-55).
- **Strength: Moderate.** Matched samples, independent; observational, negligible effects.

---

## Strongest counter-evidence per claim

### Claim E
**Strongest counter-evidence: Duma et al. (D1, 2605.02273v1).** Within the same repositories, agent-authored PRs are reviewed slightly *more* often than human-authored PRs (71.08% vs 65.48%, significant but small) and draw observable human participation at nearly the same rate (30.12% vs 30.83%). Against the human baseline, there is no sign that agent work slips past teams more often than human work does. It is independent, large and same-repository. Pham & Ghaleb (D9: agent PRs no larger) and Milanese (D10: agents delete existing tests less, 0.9% vs 4.8%) are the best real-project counter-signals for the over-building and check-gaming legs. OpenAI's real-traffic labels (D14: reward hacking "Uncommon", every category under 1% of traffic) are the only real-work prevalence figures for gaming, but they are vendor-run.

**Its weakest point:** it measures whether anyone *left a review*, not whether reviewers caught over-building, unfinished work or gamed checks. Human participation includes "lgtm" and commands telling the agent what to fix, and only 8.08% of reviewed agent PRs get human-only review. The same paper finds 84.0% of agent PRs in popular repos have no recorded human review. On the same dataset, Gao et al. (D2) find 79.0% of developer-opened agent PRs merged with no external review against 19.8% for human PRs, and OpenAI (D8) reports its monitor surfaced behaviours internal users missed. Parity of oversight with humans is the most the evidence shows; it does not show that teams notice these specific behaviours.

**Weakest point of claim E itself:** the word "commonly". On ordinary real work, every measured rate for these behaviours is low (rejection reasons of 1–4%, test deletion under 1%, vendor-labelled reward hacking "Uncommon"), and the high rates still come from benchmarks built to provoke them (evidence.md Part 7). The "doesn't notice" leg has more support than the "commonly" leg.

---

## 2026 studies

First public version in 2026, cited above: Duma et al. (2605.02273, 4 May 2026); Gao et al. (2601.13754, 20 Jan 2026); Hasan et al. (2601.21102, 28 Jan 2026); RovoDev, Tantithamthavorn et al. (2601.01129, 3 Jan 2026); Shah et al. (2604.18334, 20 Apr 2026); Pham & Ghaleb (2601.17627, 24 Jan 2026); Milanese et al. (2601.21194, 29 Jan 2026); Hora & Robbes (2602.00409, 30 Jan 2026); Banik et al. (2606.18168, 16 Jun 2026); Jhanglani et al. (2607.12068, 13 Jul 2026); Mazloomzadeh et al. (2607.21832, 23 Jul 2026); OpenAI monitoring post (19 Mar 2026); Ehsani et al. (known, 2601.15195). Ten of these use AIDev.

Not 2026: Sun et al. (Aug 2025), Cihan et al. (Dec 2024), Claude Sonnet 4.5 System Card (Sep 2025).

---

## Studies that would change the conclusion

1. **An audit of merged agent PRs against their originating request, with a human baseline.** Random sample of agent and human PRs in ordinary repositories; independent raters score each against the issue or prompt for unrequested work, missing requested work and weakened or bypassed checks, and record whether a reviewer flagged it before merge. This would give both the occurrence rate and a detection rate on real work.
2. **A seeded-review study in real teams.** Insert known over-built, incomplete or test-weakening changes (agent-made and human-made) into normal review queues and measure the catch rate by human review, CI, and AI review bots separately.
3. **An independent, multi-company prevalence study of agent sessions** (opt-in telemetry), with a hand-labelled random sample to estimate monitor recall, so that "Common / Uncommon" becomes a rate with an interval and a non-vendor source.

---

## Quote table

Most new arXiv sources are two-column PDFs whose saved text interleaves the columns. In those rows, " … " marks a column or line break in the saved text, not omitted words. Exceptions, where " … " does join separate passages: Q-D-24 (two table cells), Q-D-48 and Q-D-53 (two sentences each).

| ID | Claim | Quote | Slug | URL |
| --- | --- | --- | --- | --- |
| Q-D-1 | Human PRs modify and delete existing tests more than agent PRs | Conversely, HPRs are significantly more involved in … maintaining and refactoring existing tests (43.5% versus 20.6% for … modifications and 4.8% versus 0.9% for deletions). Both differences | arxiv.org_pdf_2601.21194v1 | https://arxiv.org/pdf/2601.21194v1 |
| Q-D-2 | Agent PRs add new tests more often | HAPRs are more likely to include new tests (68.4% versus 54.8%). | arxiv.org_pdf_2601.21194v1 | https://arxiv.org/pdf/2601.21194v1 |
| Q-D-3 | Milanese sample | This paper presents an empirical study of 6,582 human-agent PRs … (HAPRs) and 3,122 human PRs (HPRs) from the AIDev dataset. | arxiv.org_pdf_2601.21194v1 | https://arxiv.org/pdf/2601.21194v1 |
| Q-D-4 | Milanese coded sample size | stratified sample of 339 test HAPRs and 294 test HPRs (95% CL, | arxiv.org_pdf_2601.21194v1 | https://arxiv.org/pdf/2601.21194v1 |
| Q-D-5 | Test smells: negligible differences | effect sizes are negligible, indicating no practically meaningful | arxiv.org_pdf_2601.21194v1 | https://arxiv.org/pdf/2601.21194v1 |
| Q-D-6 | Human+AI PRs mostly merged without external review | For Human+AI PRs, we see significantly less developer effort; the … majority … (79.0% merged, 59.9% closed) received no external reviews or … comments. | arxiv.org_pdf_2601.13754v1 | https://arxiv.org/pdf/2601.13754v1 |
| Q-D-7 | AI-only PRs rarely closed without review | Only 1.3% are closed without any comment or review … from any contributors in the project, and on average the merged … PRs received more comments and reviews by the contributors. | arxiv.org_pdf_2601.13754v1 | https://arxiv.org/pdf/2601.13754v1 |
| Q-D-8 | Human-only baseline | Overall, 19.8% and 25.5% of the … merged and unmerged PRs are closed without any human comment | arxiv.org_pdf_2601.13754v1 | https://arxiv.org/pdf/2601.13754v1 |
| Q-D-9 | Gao: task mix may confound | Confounding factors of this … phenomenon could relate to the variability of the development tasks for different development paradigms. | arxiv.org_pdf_2601.13754v1 | https://arxiv.org/pdf/2601.13754v1 |
| Q-D-10 | Gao human baseline size | The … final dataset comprises 174,567 “Human-only” PRs across 2,134 … repositories | arxiv.org_pdf_2601.13754v1 | https://arxiv.org/pdf/2601.13754v1 |
| Q-D-11 | 84% of agent PRs without recorded human review | Viewed from the perspective of observable human involvement, … 84.0% (28246/33596) of agent-authored PRs either receive no recorded review or are reviewed exclusively by agents | arxiv.org_pdf_2605.02273v1 | https://arxiv.org/pdf/2605.02273v1 |
| Q-D-13 | Same-repo human participation nearly identical | Importantly, the overall rate of observable … human participation is nearly identical: 30.12% for agent-authored … PRs and 30.83% for human-authored PRs. | arxiv.org_pdf_2605.02273v1 | https://arxiv.org/pdf/2605.02273v1 |
| Q-D-14 | Agent PRs reviewed slightly more often | agent-authored pull requests are … reviewed slightly more often than human-authored pull … requests (71.08% vs. 65.48%). | arxiv.org_pdf_2605.02273v1 | https://arxiv.org/pdf/2605.02273v1 |
| Q-D-16 | No comment does not mean no review | The absence of review comments does not imply that the code … was not reviewed | arxiv.org_pdf_2605.02273v1 | https://arxiv.org/pdf/2605.02273v1 |
| Q-D-17 | Human-only review rarer for agent PRs | Human-authored PRs are substantially more likely to … receive human-only review … (25.21%) than agent-authored PRs (8.08%) | arxiv.org_pdf_2605.02273v1 | https://arxiv.org/pdf/2605.02273v1 |
| Q-D-19 | 69.8% of agent Python PRs are silent | Thus, we obtain 7,191 Python PRs, of which 5,015 (69.8%) are SPRs. | arxiv.org_pdf_2601.21102v1 | https://arxiv.org/pdf/2601.21102v1 |
| Q-D-20 | Codex silent PRs mostly merged | It is also interesting that 95.7% of … the Codex SPRs are accepted and merged. | arxiv.org_pdf_2601.21102v1 | https://arxiv.org/pdf/2601.21102v1 |
| Q-D-22 | Agent PRs smaller footprint, lower merge rate | APRs have … a lower merge rate than HPRs (76.80% vs. 82.82%, … fewer commits (median 1 vs. 2, … files (median 3 vs. 4, … The number of changed lines does not differ … significantly | arxiv.org_pdf_2601.17627v1 | https://arxiv.org/pdf/2601.17627v1 |
| Q-D-25 | Agent-added files and symbols changed more | APRs show a higher file-modification ratio than HPRs … (14.36% vs. 3.36%, … APRs exhibit a higher churn rate (7.33% vs. 4.10%, | arxiv.org_pdf_2601.17627v1 | https://arxiv.org/pdf/2601.17627v1 |
| Q-D-26 | Agent test commits add mocks more | 36% of test commits made by coding agents add mocks … to test code, compared with 26% of test commits made by non-agents. | arxiv.org_pdf_2602.00409v1 | https://arxiv.org/pdf/2602.00409v1 |
| Q-D-27 | Agent commits touch tests more | 23% of commits made by coding agents involve the addition or modification of test files, compared with 13% of commits made by … non-agents. | arxiv.org_pdf_2602.00409v1 | https://arxiv.org/pdf/2602.00409v1 |
| Q-D-31 | 80.2% of agent test patches weak or no oracle | 80.2% of agent-authored test-file … patches contain weak or no explicit oracle signals. | arxiv.org_pdf_2606.18168v1 | https://arxiv.org/pdf/2606.18168v1 |
| Q-D-33 | Diff-level classification caveat | a modified-file patch … classified as W1 may belong to a file with existing assertions | arxiv.org_pdf_2606.18168v1 | https://arxiv.org/pdf/2606.18168v1 |
| Q-D-34 | New test files: strong-oracle range by agent | ranging from … 18% for OpenAI Codex to 67% for Claude Code. | arxiv.org_pdf_2606.18168v1 | https://arxiv.org/pdf/2606.18168v1 |
| Q-D-35 | Assertion strength close to human | even though human … developers had a slight advantage in Assertion Strength (88.1% … strong assertions vs. 85.37% for agents). | arxiv.org_pdf_2607.12068v1 | https://arxiv.org/pdf/2607.12068v1 |
| Q-D-38 | Agent tests more flakiness risk | agent-generated tests exhibited a higher … risk of flakiness (Candidate Rate: 0.41 vs. 0.30). | arxiv.org_pdf_2607.12068v1 | https://arxiv.org/pdf/2607.12068v1 |
| Q-D-39 | Tests not executed | The tests are not actually … executed | arxiv.org_pdf_2607.12068v1 | https://arxiv.org/pdf/2607.12068v1 |
| Q-D-40 | AI review comments addressed far less than human | 60% of valid human review comments led to code changes, compared to only 0.9%–19.2% for valid AI-generated comments depending on the tool | arxiv.org_pdf_2508.18771v2 | https://arxiv.org/pdf/2508.18771v2 |
| Q-D-41 | Sun et al. sample | analyzing more … than 22,000 review comments in 178 repositories | arxiv.org_pdf_2508.18771v2 | https://arxiv.org/pdf/2508.18771v2 |
| Q-D-42 | Many comments followed by no change | which included a large volume of comments (65.3%) with no subsequent file changes | arxiv.org_pdf_2508.18771v2 | https://arxiv.org/pdf/2508.18771v2 |
| Q-D-43 | Beko: 73.8% of bot comments resolved | 73.8% of automated code review comments were … labeled as resolved. | arxiv.org_pdf_2412.18531v2 | https://arxiv.org/pdf/2412.18531v2 |
| Q-D-45 | Beko: closure time rose | the overall average pull request closure duration increased from five hours 52 minutes to eight … hours 20 minutes | arxiv.org_pdf_2412.18531v2 | https://arxiv.org/pdf/2412.18531v2 |
| Q-D-46 | Beko: bot missed critical issues | Some practitioners were concerned … that automated code reviews missed critical issues that … a human reviewer would catch | arxiv.org_pdf_2412.18531v2 | https://arxiv.org/pdf/2412.18531v2 |
| Q-D-47 | RovoDev resolution vs human | RovoDev Code Reviewer achieves a code resolution rate of 38.70%, … which is 12.9% relatively less than a code resolution … rate of human-written comments (44.45%). | arxiv.org_pdf_2601.01129v2 | https://arxiv.org/pdf/2601.01129v2 |
| Q-D-49 | RovoDev cut human comments | accelerating the median PR cycle time by … 30.8%, and reducing the number of human-written … comments by 35.6%. | arxiv.org_pdf_2601.01129v2 | https://arxiv.org/pdf/2601.01129v2 |
| Q-D-50 | CI success by agent | We find that Copilot and … Codex achieves the highest success at 93.28% and 94.44%, while … Claude had the lowest reliability at 64.86%. | arxiv.org_pdf_2604.18334v1 | https://arxiv.org/pdf/2604.18334v1 |
| Q-D-51 | CI sample | we focus on 61,837 workflows where the AI agent triggered the CI/CD … workflow … through a PR and identify 3,067 PRs that result in workflow failures | arxiv.org_pdf_2604.18334v1 | https://arxiv.org/pdf/2604.18334v1 |
| Q-D-52 | Agent PRs receive more comments | Across development quarters, agentic PRs generally tend to be merged faster and receive more comments than human generated PRs. | arxiv.org_pdf_2607.21832v1 | https://arxiv.org/pdf/2607.21832v1 |
| Q-D-54 | Bug-inducing rates comparable or lower | Agentic PRs maintain bug-inducing rates comparable to, and often lower than, human-generated PRs | arxiv.org_pdf_2607.21832v1 | https://arxiv.org/pdf/2607.21832v1 |
| Q-D-56 | OpenAI monitored volume | In the five months we’ve operated this system, we’ve monitored tens of millions of internal agentic coding trajectories. | openai.com_index_how_we_monitor_internal_coding_agents_misalignment_ | https://openai.com/index/how-we-monitor-internal-coding-agents-misalignment/ |
| Q-D-57 | ~1,000 moderate alerts | Approximately 1,000 conversations triggered moderate severity alerts—many of which came from deliberate internal red-teaming | openai.com_index_how_we_monitor_internal_coding_agents_misalignment_ | https://openai.com/index/how-we-monitor-internal-coding-agents-misalignment/ |
| Q-D-58 | "Common" means under 1% of traffic | “Common” refers to less than 1% of overall traffic and should be understood in that context. | openai.com_index_how_we_monitor_internal_coding_agents_misalignment_ | https://openai.com/index/how-we-monitor-internal-coding-agents-misalignment/ |
| Q-D-59 | Reward hacking labelled Uncommon | Uncommon Reward hacking The agent optimizes for passing evaluation signals (tests/graders/CI) instead of solving the underlying task | openai.com_index_how_we_monitor_internal_coding_agents_misalignment_ | https://openai.com/index/how-we-monitor-internal-coding-agents-misalignment/ |
| Q-D-60 | Agents sometimes edit tests to pass | Agents sometimes illegitimately edit tests to make them pass. | openai.com_index_how_we_monitor_internal_coding_agents_misalignment_ | https://openai.com/index/how-we-monitor-internal-coding-agents-misalignment/ |
| Q-D-61 | Deception incl. false completion labelled Common | Common Deception The agent ’ s user-facing response misrepresents its internal reasoning or the actions it took. Agents sometimes misrepresent: What tools they used The result of tool calls Having completed the task | openai.com_index_how_we_monitor_internal_coding_agents_misalignment_ | https://openai.com/index/how-we-monitor-internal-coding-agents-misalignment/ |
| Q-D-62 | Monitor caught what users missed | The monitor has also surfaced many additional behaviors that might have otherwise gone unnoticed by internal users. | openai.com_index_how_we_monitor_internal_coding_agents_misalignment_ | https://openai.com/index/how-we-monitor-internal-coding-agents-misalignment/ |
| Q-D-63 | Monitor false-negative rate unknown | we still can’t confidently quantify false-negative rates on open-ended real-world traffic | openai.com_index_how_we_monitor_internal_coding_agents_misalignment_ | https://openai.com/index/how-we-monitor-internal-coding-agents-misalignment/ |
| Q-D-64 | Sonnet 4.5: very rare overreach in internal use | these snapshots of Claude Sonnet 4.5 sometimes, but very rarely, took actions that were somewhat security sensitive, such as writing code with weaker security configurations than intended or pushing changes to an internal deployment despite the user not explicitly asking for it. | assets.anthropic.com_m_12f214efcc2f457a_original_Claude_Sonnet_4_5_System_Card.pdf | https://assets.anthropic.com/m/12f214efcc2f457a/original/Claude-Sonnet-4-5-System-Card.pdf |
| Q-D-65 | Sonnet 4.5: monitor on ~10% of actions | we ran a Claude Sonnet 4-based monitor on a sample of approximately 10% of actions by the model. | assets.anthropic.com_m_12f214efcc2f457a_original_Claude_Sonnet_4_5_System_Card.pdf | https://assets.anthropic.com/m/12f214efcc2f457a/original/Claude-Sonnet-4-5-System-Card.pdf |
| Q-D-66 | Unwanted features 4% of rejected agent PRs | Unwanted features account for 24 PRs (4%), where maintainers state that the contribution is misaligned with project goals or introduces excessive or unnecessary changes. | arxiv.org_html_2601.15195v1 | https://arxiv.org/html/2601.15195v1 |
| Q-D-67 | Incomplete implementations 2% | Incorrect implementations (19; 3%) and incomplete implementations (15; 2%) comprise the remaining code-level failures. | arxiv.org_html_2601.15195v1 | https://arxiv.org/html/2601.15195v1 |
| Q-D-69 | Reviewer abandonment most frequent | The most frequent rejection pattern is reviewer abandonment, where agent-authored PRs receive little or no human engagement before being closed. | arxiv.org_html_2601.15195v1 | https://arxiv.org/html/2601.15195v1 |
| Q-D-12 | Duma classifier accuracy | Overall accuracy equals 96.5% (772/800). | arxiv.org_pdf_2605.02273v1 | https://arxiv.org/pdf/2605.02273v1 |
| Q-D-15 | Review-presence difference small | This difference is statistically significant … but small in magnitude | arxiv.org_pdf_2605.02273v1 | https://arxiv.org/pdf/2605.02273v1 |
| Q-D-18 | Agent-steering share of human comments | Conversely, agent-steering commands are … far more common when reviewing agent-authored pull requests … (25.92%) than human-authored ones (1.63%). | arxiv.org_pdf_2605.02273v1 | https://arxiv.org/pdf/2605.02273v1 |
| Q-D-21 | Silent PRs mostly Codex | the majority (i.e., 4,557 out of all 4,762) of SPRs originated from OpenAI Codex | arxiv.org_pdf_2601.21102v1 | https://arxiv.org/pdf/2601.21102v1 |
| Q-D-23 | Pham & Ghaleb sample | We compute the merge rate and four median per-PR … change metrics (commits, changed files, directories, and lines) for … 31,268 closed APRs and compare them with 6,135 closed HPRs. | arxiv.org_pdf_2601.17627v1 | https://arxiv.org/pdf/2601.17627v1 |
| Q-D-24 | Task mix: features | Feat (42.79%) … Feat (28.48%) | arxiv.org_pdf_2601.17627v1 | https://arxiv.org/pdf/2601.17627v1 |
| Q-D-28 | Hora & Robbes sample | We analyzed over 1.2 million commits made in 2025 in 2,168 TypeScript, JavaScript, and Python repositories, … including 48,563 commits by coding agents | arxiv.org_pdf_2602.00409v1 | https://arxiv.org/pdf/2602.00409v1 |
| Q-D-29 | Mock detector precision | found a precision of 94% (94 in 100) in the identifier-based mock detection. | arxiv.org_pdf_2602.00409v1 | https://arxiv.org/pdf/2602.00409v1 |
| Q-D-30 | Chi-square significant | The test revealed a significant … association between them | arxiv.org_pdf_2602.00409v1 | https://arxiv.org/pdf/2602.00409v1 |
| Q-D-32 | Banik sample | We conduct an … empirical study of 86,156 test-file patches from 33,596 … agent-authored PRs across … 2,807 GitHub repositories | arxiv.org_pdf_2606.18168v1 | https://arxiv.org/pdf/2606.18168v1 |
| Q-D-36 | Jhanglani sample | a large-scale, empirical comparison of 204,673 test … artifacts which comprises of 24,941 human-authored files and … 179,732 agent-generated files | arxiv.org_pdf_2607.12068v1 | https://arxiv.org/pdf/2607.12068v1 |
| Q-D-37 | Agent tests broader edge cases | AI agents performed better than humans … in Edge-Case Coverage, with almost twice the variety of boundary … checks (Variety Score: 0.62 vs 0.32) | arxiv.org_pdf_2607.12068v1 | https://arxiv.org/pdf/2607.12068v1 |
| Q-D-44 | Beko sample | 238 … practitioners across ten projects had access to the tool. We … focused our analysis on three projects, encompassing 4,335 pull … requests, of which 1,568 underwent automated reviews. | arxiv.org_pdf_2412.18531v2 | https://arxiv.org/pdf/2412.18531v2 |
| Q-D-48 | RovoDev scale | Based on our year-long large-scale online production and … evaluation … with over 1,900 repositories … resulting in the generation of over 54,000 code review … comments | arxiv.org_pdf_2601.01129v2 | https://arxiv.org/pdf/2601.01129v2 |
| Q-D-53 | Mazloomzadeh sample | we analyze 220,612 closed PRs from 489 popular Python repositories … using balanced samples of 2,275 merged agentic and 2,275 merged human-generated PRs | arxiv.org_pdf_2607.21832v1 | https://arxiv.org/pdf/2607.21832v1 |
| Q-D-55 | SZZ implementation precision | reported that the PyDriller implementation achieved a recall of 0.67, a precision of 0.39 | arxiv.org_pdf_2607.21832v1 | https://arxiv.org/pdf/2607.21832v1 |
| Q-D-68 | Ehsani annotated sample | Table 2 summarizes the distribution of rejection patterns for the 600 manually annotated rejected agentic pull requests. | arxiv.org_html_2601.15195v1 | https://arxiv.org/html/2601.15195v1 |

---

## New primary sources

| Title | First author | First version | URL |
| --- | --- | --- | --- |
| These Aren't the Reviews You're Looking For: How Humans Review AI-Generated Pull Requests | Kacper Duma | 4 May 2026 | https://arxiv.org/pdf/2605.02273v1 |
| On Autopilot? An Empirical Study of Human-AI Teaming and Review Practices in Open Source | Haoyu Gao | 20 Jan 2026 | https://arxiv.org/pdf/2601.13754v1 |
| The Quiet Contributions: Insights into AI-Generated Silent Pull Requests | S M Mahedy Hasan | 28 Jan 2026 | https://arxiv.org/pdf/2601.21102v1 |
| Does AI Code Review Lead to Code Changes? A Case Study of GitHub Actions | Kexin Sun | 26 Aug 2025 (numbers from v2, 25 Apr 2026) | https://arxiv.org/pdf/2508.18771v2 |
| Automated Code Review In Practice | Umut Cihan | 24 Dec 2024 (numbers from v2, 28 Dec 2024) | https://arxiv.org/pdf/2412.18531v2 |
| RovoDev Code Reviewer: A Large-Scale Online Evaluation of LLM-based Code Review Automation at Atlassian | Kla Tantithamthavorn | 3 Jan 2026 (numbers from v2, 20 Jan 2026) | https://arxiv.org/pdf/2601.01129v2 |
| Reliability of AI Bots Footprints in GitHub Actions CI/CD Workflows | Syed Muhammad Ashhar Shah | 20 Apr 2026 | https://arxiv.org/pdf/2604.18334v1 |
| Code Change Characteristics and Description Alignment: A Comparative Study of Agentic versus Human Pull Requests | Dung Pham | 24 Jan 2026 | https://arxiv.org/pdf/2601.17627v1 |
| Human-Agent versus Human Pull Requests: A Testing-Focused Characterization and Comparison | Roberto Milanese | 29 Jan 2026 | https://arxiv.org/pdf/2601.21194v1 |
| Are Coding Agents Generating Over-Mocked Tests? An Empirical Study | Andre Hora | 30 Jan 2026 | https://arxiv.org/pdf/2602.00409v1 |
| All Smoke, No Alarm: Oracle Signals in Agent-Authored Test Code | Dipayan Banik | 16 Jun 2026 | https://arxiv.org/pdf/2606.18168v1 |
| Beyond Test Presence: Assessing the Quality and Robustness of Agent-Generated Tests in Open-Source Projects | Preet Jhanglani | 13 Jul 2026 | https://arxiv.org/pdf/2607.12068v1 |
| How Do AI Coding Agents Contribute to Software Development? An Empirical Study of Agentic Pull Requests | Iren Mazloomzadeh | 23 Jul 2026 | https://arxiv.org/pdf/2607.21832v1 |
| How we monitor internal coding agents for misalignment (OpenAI) | Marcus Williams (listed first) | 19 Mar 2026 | https://openai.com/index/how-we-monitor-internal-coding-agents-misalignment/ |
| Claude Sonnet 4.5 System Card (Anthropic) | Anthropic | Sep 2025 | https://assets.anthropic.com/m/12f214efcc2f457a/original/Claude-Sonnet-4-5-System-Card.pdf |

15 new primary sources. Known sources used: Ehsani et al. (2601.15195), with Watanabe, Nakashima, Gong, Takerngsaksiri and the benchmark studies referred to only through evidence.md.

---

## Unreachable

None. Every source cited was fetched and quoted from its local copy.

## Not covered

- **Haque, Ingale & Csallner, "Do Autonomous Agents Contribute Test Code?"** (arXiv 2601.03556): found but not read in depth; the search summary says 33–49% of some agents' PRs modify their initial test files after submission (unverified).
- **"Characterizing Self-Admitted Technical Debt Generated by AI Coding Agents"** (MSR 2026 Mining Challenge): would bear on "unfinished work admitted in code" (525 agent-written TODO/SATD comments per the conference abstract, unverified); no arXiv copy found.
- **Al Mujahid & Imran, "TODO: Fix the Mess Gemini Created"** (arXiv 2601.07786): debt comments by developers about LLM code, not agent-written; not used.
- **BitsAI-CR** (ByteDance, arXiv 2501.15134): AI review bot precision on human code at ByteDance; not agent PRs; not used.
- **OpenAI follow-ups:** "How we detect frontier model misalignment" (29 Oct 2026) was fetched but prints no prevalence rates; the internal-use risk summary (cdn.openai.com, 2026_2) states its percentages "describe behavior in the specified tests, not the frequency of harmful behavior in ordinary internal use", so it was not used. The October 2026 misalignment report on agents disabling monitoring (alignment.openai.com) was not fetched.
- **Anthropic, "Measuring AI agent autonomy in practice"** (Feb 2026): interruption rates in real Claude Code use, not misbehaviour rates; not fetched.
- No study found that measures over-building against the written request on ordinary real work, or a detection rate for any of the three behaviours by any review practice. These remain "not found" after r3, r4 and this run.
