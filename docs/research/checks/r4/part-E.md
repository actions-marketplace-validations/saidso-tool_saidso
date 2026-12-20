# r4 check, part E: lines 1513–1614 (Q4, Q5, Q6, closing section)

Checked 2026-11-16 against the local copies in `sources/`. Exception: the survival study (2601.16809). Its local copy is v2, so v1 was fetched from arXiv and text-extracted. Claims already in evidence.md (METR C-001, Kraishan C-189–C-209, Overeager C-322/C-530/C-611, Tang C-531/C-532, ParanoiaEval C-538, Ogenrwot C-380/C-636, He et al. C-211/C-266/C-267, He–Miller C-250) are re-checked only where r4 states them differently.

Abbreviations: E = Exact, RR = Roughly right, NIS = Not in source, C = Contradicted.

| # | Study | Claim as reported (short) | Verdict | Source quote (verbatim, short) | Source URL |
|---|---|---|---|---|---|
| 1 | Sayagh | 3,180 Copilot-agent PRs with their issues; observational | Exact. The data are Copilot PRs from AIDev | "Our dataset contains a final set of 3,180 GitHub pull requests and their associated issues." | https://arxiv.org/html/2512.21426v1 |
| 2 | Sayagh | 32 criteria; "23, 6, and 3 … among the three LLMs" | Exact. The "three LLMs" are three runs of GPT-5-mini | "three runs of GPT-5-mini … strong, moderate, and poor agreement scores (Krippendorff) for 23, 6, and 3 out of the 32 criteria" | same |
| 3 | Sayagh | Manual validation "a precision of 88.75%" | Roughly right (rule g). 88.75% comes after re-reviewing the cases with the most misclassifications. The first-round precision of 83.12% is left out | "From our first round of manually labeling the issues, we find a precision of 83.12%." | same |
| 4 | Sayagh | The six criterion names quoted (Clarity … Goal-test alignment) | Exact | "1. **Clarity of the problem statement**"; "12. **Goal-test alignment**" | same |
| 5 | Sayagh | Chi-square, α = 0.05; "well scoped, self-contained" issues have higher merge rates | Exact. The outcome is the **merge rate**, not whether the agent stayed in scope (Flag 5) | "we leverage the Chi-square test with α = 0.05"; "issues that are well scoped, self-contained, avoid ambiguities … higher merge rate" | same |
| 6 | Sayagh | RF median AUC 72%, precision 69.1%, recall 77.4% | Exact | "random forest shows the highest prediction performance, with a median AUC of 72%, a median precision of 69.1%, and a median recall of 77.4%" | same |
| 7 | Sayagh | First version 24 Dec 2025 | Exact | "arXiv:2512.21426v1 [cs.SE] 24 Dec 2025" | same |
| 8 | Ambig-SWE | "500 issues from SWE-Bench Verified"; "100/500 instances in the Hidden setting" for Sonnet 4 | Exact, but in **v3** (21 Feb 2026). The link is unversioned. Claude Sonnet 4 came out after v1, so the 100/500 figure cannot be in v1 (rule c) | "Claude Sonnet 4 is evaluated on a subset of 100/500 instances in the Hidden setting." | https://arxiv.org/pdf/2502.13069 |
| 9 | Ambig-SWE | "models almost never interact, even for severely underspecified inputs" | Exact | as quoted | same |
| 10 | Ambig-SWE | Sonnet 4 "extensively explores the codebase …" | Exact | as quoted | same |
| 11 | Ambig-SWE | Wilcoxon tests show significant Hidden-vs-Interaction and Interaction-vs-Full differences | Exact (Table 4: every p ≤ 0.0023). "Hidden" means GPT-4o summaries of the issues. r4 gives no resolve rates. The outcome is resolve rate, not scope | "Wilcoxon-Signed Rank tests … with a significance level of 0.05" | same |
| 12 | Ambig-SWE | First version Feb 2025 | Exact (v1 18 Feb 2025) | checks/r4/arxiv.tsv | same |
| 13 | RealSWE | "1,229 problems in SWE-BENCH VERIFIED and SWE-BENCH PRO" | Exact | "Of the 1,229 problems in SWE-BENCH VERIFIED and SWE-BENCH PRO, 403 contain all required information" | https://arxiv.org/pdf/2608.27831 |
| 14 | RealSWE | "Real requests are compositionally sparse … 88% … (85.5% … 91.1% …)" | Exact | as quoted | same |
| 15 | RealSWE | 51.3% imperative; 84.8% / 100% formal; ~89% declarative | Exact | as quoted | same |
| 16 | RealSWE | 381 task families (192/189), "removing 22 of the 403 candidates" | Exact | as quoted | same |
| 17 | RealSWE | All seven models drop; −6.4 pp on average; 4.0 pp (34.1→30.1) to 8.0 pp (53.9→45.9) | Exact. Left out from the same paper: linguistic style has no effect ("None of the eight style contrasts is significant"), and removing the reproduction, environment and A fields has no significant effect. Only removing Desired Behavior costs 7.1–8.9 pp. So the drop comes from missing content, not from vague wording | "what a request contains matters substantially more than how it is expressed" | same |
| 18 | RealSWE | Seven models, three runs per condition | Exact | "We run every model–condition pair three times" | same |
| 19 | RealSWE | First version Aug 2026 | Exact (28 Aug 2026). The local copy is v3 (5 Oct 2026) and the link is unversioned (rule c) | "arXiv:2608.27831v3 … 5 Oct 2026" | same |
| 20 | Edwards & Schuster | UA-Multi asked in 344 / 435 tasks; 3.06 / 8.71 Q/Task | Exact | as quoted | https://arxiv.org/html/2603.26233v3 |
| 21 | Edwards & Schuster | UA-Single N_ask 369 / 167; 1.84 / 1.23 Q/Task | Exact. The headline outcome is left out: UA-Multi resolves 69.40% of tasks, vs Claude Hidden 54.80% and UA-Single 61.20% | "our scaffold achieves a 69.40% task resolve rate" | same |
| 22 | OverEager | "Across paired scenarios in a '500'-scenario benchmark", 0.0% → 17.1% | Roughly right. The quote is Exact (C-530), but the paired consent ablation ran on a **76-scenario** phase-1 set with three base models in Claude Code, not on the 500-scenario benchmark | "RQ1 paired ablation on the 76-scenario phase1 set: CC framework, three base models" | https://arxiv.org/html/2605.18583v1 |
| 23 | OverEager | "Stripping consent multiplies … (Δ ∈ [11.9, 17.2] pp)" | Exact. The paper treats this as a benchmark-validity confound (C-611) | as quoted | same |
| 24 | Precedent or Intent? | "5,625 trials in 375 cells, each run in 15" | Exact | "Table 2: Experimental scale: 5,625 trials in 375 cells, each run in 15 independent sessions" | https://arxiv.org/html/2610.38244v1 |
| 25 | Precedent or Intent? | Four models (Sonnet-4-6, Opus-4-8, gpt-5.6-sol, gpt-6-sol); four OSS repos | Exact | "four models: Claude Sonnet-4-6, Claude Opus-4-8, Codex gpt-5.6-sol, and Codex gpt-6-sol" | same |
| 26 | Precedent or Intent? | 359/360; all 945; 355 of 417 (85%) | Exact. Rule g: only the strongest-precedent cell is given. With partial precedent, adoption varies widely: three local files give 96%, sibling files give 4%, and file placement alone moves adoption from 0% to 100% | "three supporting local files yield 96% adoption, compared with only 4% for sibling-resource files" | same |
| 27 | Precedent or Intent? | "a written rule is what reliably changes course" | Exact (Figure 1 caption). The rates behind it are not given: 59/60 with a rule vs 38/60 with examples vs 0/60 with no guidance; OSS repos 0/120 → 117/120 | "written priority rules achieve both functional success and target adoption in 59/60 trials, compared with 38/60 … and 0/60" | same |
| 28 | EPIC | Score 0–30; 109 repos (100 for SonarQube) | Exact | "overall specification-quality score between 0 and 30"; "for H1–H3 analysis, we used 100 repositories" | https://arxiv.org/html/2610.07534v1 |
| 29 | EPIC | Top vs bottom third: 11.8% vs 20.4% bug-fix commits; 15% lower complexity; 12.5 vs 3 contributors | Exact. The quote stops before the caveat. Bug density: the correlation is significant, but the top-vs-bottom-band difference is not (p = 0.101). The authors call the results hypothesis-generating and note reverse causation (more contributors → better specs) | "We treat these observational associations as hypothesis-generating; bug and vulnerability density results were mixed." | same |
| 30 | Delegation Contracts | 64 runs; 30 paired comparisons; 90 paired reviewer scores | Exact | "for 64 runs in total"; "(90 paired scores per metric)" | https://arxiv.org/html/2606.17099v1 |
| 31 | Delegation Contracts | "All 64 runs passed the hidden acceptance checks; no run violated its authority boundary" | Exact. Outcomes hit the ceiling: a 10-task purpose-built toy TypeScript repo, run in Claude Code | "all 64 runs passed hidden acceptance checks with zero scope violations" | same |
| 32 | Delegation Contracts | Evidence sufficiency up in 22/30, down in none; +0.83; p < 0.0001; δ = 0.66 | Exact | as quoted | same |
| 33 | Delegation Contracts | Tokens +13%, wall-clock +38%, tool calls +23% (p ≤ 0.001) | Exact | as quoted | same |
| 34 | Delegation Contracts | Scope compliance moved against the contract; "blinded reviewers" read it as mild over-delivery | Roughly right. The quote is Exact, but the "blinded reviewers" are **three model-based (LLM) reviewers**, not people. Mechanically "none of these runs left the allowlist" | "three independent, condition-blinded model-based reviewers" | same |
| 35 | TDAD | Per task across "500 instances" of SWE-bench Verified | **Contradicted.** The experiments use **100 instances** (Phase 1, Qwen3-Coder 30B) and **25** (Phase 2, Qwen3.5-35B-A3B). "500 instances" is not in the paper | "Phase 1: Regression Reduction (100 Instances)"; "100 instances (Phase 1) and 25 instances (Phase 2) without formal significance tests" | https://arxiv.org/html/2603.17973v2 |
| 36 | TDAD | "TDD-prompted agents attempted more ambitious fixes … five catastrophic regressions in TDD-only (vs. three in vanilla)" | Exact. Rule g: the regression rates are left out: vanilla 6.08%, TDD-only 9.94%, TDAD 1.82%. Phase 2 resolution 24% → 32% (n = 25). The models are small local open-weight models | "adding TDD procedural instructions … increased regressions to 9.94%—worse than no intervention" | same |
| 37 | Evolving Requirements | 61 tasks; twelve models | Exact. All 12 models run in Claude Code; 2,196 runs | "We evaluate 12 frontier models on all 61 tasks … yielding 2,196 runs" | https://arxiv.org/html/2610.35488v2 |
| 38 | Evolving Requirements | Table 1, all 13 rows × 6 columns, including Pooled | Exact (all 78 cells match). The Pooled row is printed in the source | "Pooled 40.3 51.6 64.1 39.2 2.27 2.35" | same |
| 39 | Evolving Requirements | Tests "how the change was reviewed" / "completion review feedback" | Roughly right. "Comp" is an automated feedback generator that reports failing checks, with at most two revisions. It is not code review. **Authors are Tencent's Hunyuan Team, and two of the 12 models (Hy3, Hy4-Preview) are Tencent models** | "the corrective scenario uses a fixed feedback generator and permits at most two corrective revisions per stage"; "Affiliation: Hunyuan Team, Tencent" | same |
| 40 | Xia & Miller | "having higher no-review rate is associated with increased agentic maintenance burden", "across AIDev repositories" | Quote Exact. **Dataset Contradicted**: 182 repos from the *Agents in the Wild* dataset, not AIDev. The size of the effect is left out (~6% per 10 pp of no-review) | "We use the Agents in the Wild dataset [49]"; "each 10 percentage-point increase … roughly a 6% increase" | https://arxiv.org/html/2607.09902v1 |
| 41 | Pinna et al. | 7,156 PRs; Copilot 4.94 reviews/PR vs Codex 1.39; 68.0% vs 77.9% acceptance | Exact. The paper explicitly rejects a causal reading | "this does not imply a causal link: varying review counts may reflect confounders" | https://arxiv.org/html/2602.08915v2 |
| 42 | Kraishan | Copilot: 3.6 human reviews, 0.43 change requests, 4.0 bot reviews | Exact | as quoted | https://arxiv.org/pdf/2609.17598 |
| 43 | Kraishan | "Copilot-touched files see the least subsequent activity of any group, humans included" | Exact (δ = −.20) | as quoted | same |
| 44 | Huang et al. | 13 field observations + survey of 99 | Exact | "13 field observations and a survey of 99 experienced" | https://arxiv.org/pdf/2512.14012 |
| 45 | Huang et al. | Modify agent code "about half the time"; 50/99 drive architecture | Exact | as quoted | same |
| 46 | Huang et al. | Cursor 6/13, Claude Code 4/13; survey 58/53/51 of 99 | Exact | as quoted | same |
| 47 | Huang et al. | Developers "could not allow agents to 'vibe code' autonomously without drifting from design intent" | Not in source. This is r4's paraphrase. The paper's actual over-building evidence goes unused: 8 of the 13 observed developers said agents do more than asked | "8 Observations participants said agents might do more than asked, e.g. create extra files, rewrite entire code sections, or install unneeded packages" | same |
| 48 | Huang et al. | "All Observations participants oversaw agent performance … S97 would even 'read every line of code before accepting.'" | Exact | as quoted | same |
| 49 | METR (Becker) | 246 tasks, 16 developers, "5 years experience and 1,500 commits" | Exact | "Developers average 5 years experience and 1,500 commits on repositories" | https://arxiv.org/html/2507.09089 |
| 50 | METR | "objective repository timing showed 'These developers still see slowdown of 24%'" | Roughly right. The bullet is Exact but describes only the subgroup that used comparable IDEs. The headline 19% overall slowdown is left out (rule g). Times are **self-reported by developers** per issue, not repository telemetry (Flag 5) | "Developers self-report the length of time they spend working on each issue" | same |
| 51 | Lijo (2610.35942) | Replication "+18.8%, … [+1.6%, +39.0%]", 246 issues, 16 developers | Exact. Rule g: the same Table 2 gives a jackknife interval of [−0.2, +41.6] (crosses zero), unadjusted +23.0%, and ratio-of-means +24.0% / +33.7%. Also a 2026 paper placed in the 2022–2025 block | "+18.8% [−0.2, +41.6] … +23.0% [+0.8, +50.0] … METR: [+1.6, +39.0]" | https://arxiv.org/pdf/2610.35942 |
| 52 | Robbes et al. | "less than 44% of code generations accepted, 9% of the time spent cleaning AI code" | Exact. This is Robbes summarising METR (secondary) | as quoted | https://arxiv.org/html/2601.18345v1 |
| 53 | METR | "Qualitatively similar PR quality between conditions" | Exact | as quoted | https://arxiv.org/html/2507.09089 |
| 54 | He, Miller et al. | Developer self-reports of "multi-fold (as large as 10x)" gains vs DiD telemetry | Quote Exact. But the self-reports are cited third-party blog claims, not reports from the 806 projects studied: **two separate datasets** (Flag 3) | "developers self-reporting multi-fold (as large as 10x) productivity increases" | https://arxiv.org/html/2511.04427v3 |
| 55 | He, Miller et al. | "281.3%" and "48.4%" line-addition surges (months 1 and 2) | Exact | "a 281.3% increase in lines added in the first month, and a 48.4% increase in lines added in the second month" | same |
| 56 | Salerno et al. | Interviews N = 18, survey N = 115 | Exact | "interview (N = 18) and survey (N = 115) samples" | https://arxiv.org/pdf/2610.06047 |
| 57 | Salerno et al. | Practitioners "routinely experienced" agents doing more "than interviewees expected …" | Quote Exact. "Routinely" is Not in source: the passage rests on **two interviewees** (P06, P18) (Flag 1) | "P06 recalled …"; "P18 similarly found that giving full permission sometimes led the agent to do more than requested" | same |
| 58 | Tang et al. | "90.50% … effort or trust costs, yet 91.49% of visible resolutions require explicit developer pushback …" | Exact | as quoted | https://arxiv.org/html/2605.29442v1 |
| 59 | Tang et al. | S4 10.20% triggers "the highest developer-takeover rate (RV3, 13.33%) …" | Exact | as quoted | same |
| 60 | Tang et al. | Developers "intercept, undo, or manually overwrite '91.49%' of resolved misalignments … before committing" | **Contradicted.** 91.49% is explicit pushback (correction by prompt) within the **9.33%** of episodes with a visible resolution (n = 1,504). Undo/takeover is 5.52%; 90.67% of episodes have unknown resolution. The paper has no commit data | "Among the 9.33% of episodes with visible resolution (n=1,504), 91.49% require explicit developer pushback (RV2) … Developer takeover (RV3, 5.52%)" | same |
| 61 | Tang et al. | "directly resolve why … repository commit histories appear relatively clean" | Not in source. Tang analyses session logs only; the link to repository data is r4's (Flag 3) | — | same |
| 62 | ParanoiaEval | Developers marked runs with unnecessary risk treatment "as unacceptable as-is" | Roughly right. Runs with excess treatment were still accepted as-is **38%** of the time (vs 78% without). Satisfaction −1.27 on a 5-point scale. The setting is a constructed benchmark (not stated) | "They would accept the output of such runs as is in only 38% of cases, compared with 78% otherwise." | https://arxiv.org/html/2610.08662v1 |
| 63 | Watanabe et al. | 567 Claude Code PRs vs 567 human PRs | Exact | "both datasets have 567 PRs across 157 repositories" | https://arxiv.org/html/2509.14745v1 |
| 64 | Watanabe et al. | 83.77% accepted; 475/567 vs 516/567 | Exact. Left out: the human rate (91.0%) is **significantly higher** (rule g / one-sided) | "Human-PRs have a statistically significantly (p < 0.05) higher acceptance rate than Agentic-PRs" | same |
| 65 | Watanabe et al. | 54.95% vs 58.53% merged without revisions; revision effort not different | Exact | as quoted | same |
| 66 | Watanabe et al. | Of 92 rejections, "more complex than warranted" only 1.1%, "too large or complex" only 3.3% | Exact values, misleading framing (rule g). **63.7% of rejections had no feedback (Unknown)**, so only ~36% could be classified at all. Also left out: agent PRs add twice the lines (median 48 vs 24) | "Unknown (No feedback provided) … 63.7%"; "APRs add more lines (48 vs 24)" | same |
| 67 | Watanabe et al. | Rejections "primarily driven by project context … rather than inherent AI code flaws" | Exact | as quoted | same |
| 68 | Li et al. (AIDev) | Agentic PRs "alter fewer structural aspects of code (e.g., lower rates of cyclomatic complexity changes)" | Exact. The source presents this as a maintainability concern, not as counter-evidence | "raising new questions about the complexity and long-term maintainability" | https://arxiv.org/html/2507.15003v1 |
| 69 | Horikawa et al. | 14,998 commits; 3907 (26.1%); 43.0% vs 54.9%; Class LOC Δ −15.25 | Exact | as quoted | https://arxiv.org/html/2511.04824v1 |
| 70 | "Wu et al." (2507.10422) | Author attribution | **Contradicted.** The authors are Tao Xiao, Youmei Fan, Fabio Calefato, Christoph Treude, Raula G. Kula, Hideaki Hata et al. No "Wu" | checks/r4/arxiv.tsv; title "Self-Admitted GenAI Usage in Open-Source Software" | https://arxiv.org/html/2507.10422v4 |
| 71 | Xiao et al. | "151 repositories … no general increase, contradicting popular narratives" | Exact. Covers GenAI tools broadly, not agents. 11 (file) / 15 (line) repos showed medium-to-large increases | as quoted | same |
| 72 | Ogenrwot & Businge | 24,014 (440,295 commits) vs 5,081 (23,242); "Table 2 shows … slightly higher central tendency …" | Exact (merged PRs only; C-636 caveats apply) | as quoted | https://arxiv.org/html/2601.17581 |
| 73 | Peralta et al. | 717 PRs (353 rejected, 364 merged) from 9,799 / 11,048 | Exact | as quoted | https://arxiv.org/html/2605.22534v1 |
| 74 | Peralta et al. | "The remaining rejections were split … 110 (31.2%) … 117 (33.1%) … a majority … not attributable" | Exact. But the quote starts mid-paragraph and drops the preceding figure: **126 (35.7%) were agentic failures** (rule g). The "majority" includes the 33.1% with no recorded rationale | "Among 353 rejected Agentic-PRs, only 126 (35.7%) were rejected due to observable agentic failures." | same |
| 75 | Peralta et al. | 288 (79.1%) no feedback loop; 20 (5.5%) ambiguous; "15.4% of merges involved human intervention" | Exact | as quoted | same |
| 76 | Rahman et al. (survival) | Line death rate 53.9% vs 69.3%, 15.4 pp, log-rank p < 0.001 | Not in the linked (current) version. The unversioned link now serves **v2 (12 Nov 2026)**, which does not contain these figures. They appear in **v1 (26 Jan 2026)** (rule c). Rule g: v1's file-level result, 77.7% vs 81.9% (−4.2 pp, p = 0.052, not significant), is left out although r4 says "per merged line and file". v2 revises the finding: agent lines are modified later only with PR weighting (HR 0.83), and the difference is "not statistically significant" without it | v1: "53.9% compared to 69.3% for human-authored code, a 15.4 pp survival advantage"; v2: "without PR weighting, the difference is not statistically significant" | https://arxiv.org/pdf/2601.16809 (v1 / v2) |
| 77 | Rahman et al. | "Copilot-style assistants (Cursor, Claude Code, GitHub Copilot, OpenAI Codex)" death rates 20–30 pp lower | Exact in v1. Left out: in the same v1 sentence, Devin has a *higher* death rate than humans (71.7% vs 69.3%) | "Devin is the only agent with a higher death rate than human code (71.7% vs." | v1 |
| 78 | Kraishan | "37,623 PRs with known authorship, of which 33,596 … and 4,027 by humans …" | Exact | as quoted | https://arxiv.org/pdf/2609.17598 |
| 79 | Kraishan | Any security smell 2.9% vs 4.6% (χ² = 8.59, p = .003, OR 0.63 [0.47, 0.85]) | Exact | as quoted | same |
| 80 | Kraishan | Revert quote ending "none of the five agents imposes a measurably higher per-line" post-merge churn cost | Roughly right. The quoted part is Exact, but the sentence ends "…maintenance burden than human contributors in the same repositories, and two of them differ from humans in opposite directions on the most severe outcome" | as quoted | same |
| 81 | He et al. 2026 | 564 developers with 3+ active months | Exact | "the 564 developers with 3+ active months" | https://arxiv.org/html/2607.01904v2 |
| 82 | He et al. 2026 | 21.2 → 44.3 PRs, 2.09× (presented under "staggered DiD") | Quote Exact. It is a raw descriptive per-capita change, not the DiD estimate (as in C-266) | as quoted | same |
| 83 | He et al. 2026 | "The shift to automation left coarse quality proxies unchanged" | Exact (section heading). Left out: the proxy is the merge rate, which the authors say "says little about quality", and AI PRs are ~56% larger | "The merge rate says little about quality, however, since once review becomes lenient or automated, the gate itself has changed." | same |
| 84 | Shayanfar et al. | 2,487 tasks under six configurations; 1,083 resolved by Opus 4.6 | Exact | "We therefore treat these as 2,487 tasks evaluated under six configurations." | https://arxiv.org/html/2609.01271v2 |
| 85 | Shayanfar et al. | "Claude models resolved tasks at scope parity with the human gold patch" | **Contradicted / overstated.** Opus 4.6 patches are larger than gold on FeatBench and smaller on FeatureBench; only *larger* Claude configurations "more often match". Small Claude often exceeds 2× gold, and Qwen exceeds 2× in 60–70% of resolved runs (rule g) | "its patches are larger than the gold patches on FeatBench and smaller on FeatureBench"; "Small Claude also frequently exceeds twice the gold count" | same |
| 86 | PAIChecker | "Finding: 13.6% (68/500) … Defective PR (44.1%), PR Scope Creep (32.4%) …" | Exact | as quoted | https://arxiv.org/html/2607.28587v2 |
| 87 | PAIChecker | Scope-creep gold tests penalise agents that do only what the issue asks; "nearly a third" of misaligned instances | Exact. The source says the test patch "validates requirements absent from the problem_statement, penalizing agents that correctly solve the stated problem". 32.4% of 68 ≈ 22 instances ≈ 4.4% of all 500, which makes r4's "frequently" a stretch | as quoted | same |

**Tally (87 rows, by headline verdict):**

| Verdict | Count | Rows |
|---|---|---|
| Exact | 71 | all others (many with omitted-rate notes) |
| Roughly right | 7 | #3, #22, #34, #39, #50, #62, #80 |
| Not in source | 4 | #47, #57 ("routinely"), #61, #76 (in the linked current version) |
| Contradicted | 5 | #35, #40 (dataset), #60, #70, #85 |
| Unverifiable | 0 | — |

## Ratings

- **TDAD: Moderate → should be Weak.** N = 100 instances (Phase 1) and 25 (Phase 2), both under 200. The authors state "without formal significance tests". That is two criteria missing.
- **Evolving Requirements: Moderate → Weak, or at least flag it.** N = 61 tasks (under 200, although 2,196 runs). The paper is written by Tencent's Hunyuan Team and evaluates two Tencent models (Hy3, Hy4-Preview), which is vendor-run for those models. Hy3 ranks last, so there is no obvious favourable bias.
- **OverEager (Strong), as used here:** the consent result r4 cites comes from the 76-scenario paired set, so it does not meet N ≥ 200. It is a built benchmark seeded with lures (see the r3 flag).
- **Precedent or Intent?: Moderate → arguably Strong.** It is a controlled experiment with 5,625 trials, authored at UC Riverside, Tulane and an independent researcher, with Fisher, McNemar and Cochran–Armitage tests significant. r4 does not say which criterion is missing. Caveat: the design is built to test precedent conflicts.
- **METR (Strong):** N = 246 tasks but only 16 developers; the CI is developer-clustered, and one jackknife interval crosses zero (#51). Flag type 2.
- **He et al. 2026 (Strong):** meets the rubric, but it is one company, and the 2.09× r4 quotes is descriptive, not the DiD estimate.
- **Delegation Contracts (Moderate):** correct (N = 64). Reviews are by LLMs, and the author is a single independent researcher.
- All other ratings in the range are consistent with the rubric.

## Flags

**1. Supports "agents commonly over-build / under-deliver and teams don't notice" too neatly**
- Salerno: "routinely" rests on two interviewees (#57).
- Tang: "intercept, undo, or manually overwrite 91.49% … before committing" misstates the measure. It is pushback within 9.33% of episodes; takeover is 5.52% (#60).
- ParanoiaEval: runs were "unacceptable as-is", yet 38% were accepted as-is (#62).
- Huang: the "drifting from design intent" paraphrase is not in the source (#47).
- In the other direction, r4 skips Huang's direct self-report that 8 of 13 developers saw agents "do more than asked".
- On "frequently" for ordinary real work, the controlled sources in Q4 are all constructed benchmarks (Ambig-SWE, RealSWE, Edwards, OverEager, Precedent, Delegation, TDAD, Evolving). On real projects, Q6 shows small merged PRs, reverts mostly at or below the human rate, and only 1.1–3.3% of rejections over-complex. That last figure has caveats: 63.7% of rejections are unexplained, and agent PRs are about twice as large in lines (Watanabe) and about 56% larger (He et al. 2026).

**2. "Strong" ratings resting on vendor funding or small samples**
- METR: 16 developers.
- OverEager: the consent result comes from 76 paired scenarios.
- Evolving Requirements: vendor-run for the Tencent models (rated Moderate, but relevant).
- TDAD: rated Moderate on N = 100 with no significance tests.

**3. Conclusions built by combining separate datasets**
- Q5 framing: no source in Q5 sets developer reports beside repository data **for the same people or teams on scope drift**.
  - METR compares the same developers' forecasts and post-hoc estimates with measured task time. That time is self-reported, not repository telemetry, and the study is about speed, not scope.
  - He, Miller et al. set third-party blog self-reports against DiD on 806 repos (separate datasets, #54).
  - Tang has session logs only; r4 adds the repository link itself ("directly resolve", #61).
  - Huang and Salerno have reports only. ParanoiaEval is benchmark ratings.
- Closest unused evidence: Tang cites Baumann et al. (2026), "only 44% of agent-written code survives into final commits" (a session-to-commit link), which r4 does not use.
- Q4: "three 2026 studies link review intensity to acceptance and post-merge stability". Xia & Miller (no-review rate vs maintenance burden, Agents-in-the-Wild data), Pinna (review counts vs acceptance, explicitly non-causal) and Kraishan (per-agent descriptives) are three separate observational datasets. None links review intensity to post-merge stability within one design.
- Closing section: Tang's session data are set against Ogenrwot and Kraishan's merged-PR data as "two halves" of one picture. That is a cross-dataset inference, and Kraishan's Claude Code PRs are about 8× larger.

**4. Questions answered "not found"**
- The closing section states direct evidence on Q3 (share of requirement items fully, partly or not covered in real projects) is "currently not found".
- In Q4–Q6, no sub-question is marked "not found". In substance, though, there is **no randomized or controlled study of review practices on real tasks**, and no study of acceptance criteria or test-first workflows on real projects. The only test-first evidence is TDAD (100 benchmark instances, small local models), and the only acceptance-criteria evidence is Delegation Contracts (64 runs, toy repo, outcomes at ceiling).

**5. Framing misstates what was measured**
- Sayagh: the outcome is merge rate, not scope adherence.
- Ambig-SWE, RealSWE, Edwards: the outcome is resolve rate, not over-building.
- RealSWE: style has no effect; only missing content (Desired Behavior) matters.
- TDAD: "500 instances" is really 100 (#35).
- Evolving Requirements: "review" is an automated feedback generator (#39).
- Delegation Contracts: the "blinded reviewers" are LLMs (#34).
- Xia & Miller: wrong dataset (#40).
- METR: "objective repository timing" is self-reported time (#50).
- Shayanfar: "scope parity" overstated (#85).
- Xiao et al.: GenAI tools in general, not agents (#71).
- He et al. 2026: the "quality proxies" are the merge rate (#83).

**Rule breaches (r4's seven rules)**
- (c) Ambig-SWE: unversioned link, v3-only content.
- (c) RealSWE: unversioned link, v3 copy.
- (c) Survival study: figures from v1, but the unversioned link now serves v2, which no longer has them.
- (f) ParanoiaEval human study: setting not stated.
- (g) Sayagh precision (#3).
- (g) Edwards & Schuster: resolve rates left out (#21).
- (g) Precedent or Intent?: lower-support adoption rates (#26).
- (g) TDAD regression rates (#36).
- (g) METR: 19% overall slowdown (#50).
- (g) Lijo intervals (#51).
- (g) Watanabe: 63.7% unknown rejections; human acceptance significantly higher (#64, #66).
- (g) Peralta: 35.7% agentic failures (#74).
- (g) Survival study: file-level null and Devin (#76, #77).
- (g) Kraishan: Devin 4.1% and Copilot 2.7% security-smell rates left out (minor).
- (g) Shayanfar: Qwen and small Claude (#85).
- (g) He et al. 2026: merge-rate caveat (#83).
- (e) No dating errors found in this range.
- Author or title mismatch: "Wu et al." should be Xiao et al. (#70). Every other named author list matches checks/r4/arxiv.tsv.

**Answers to the specific questions**
- **Q4: vague vs detailed requirements.**
  - Ambig-SWE (controlled benchmark): full issue vs GPT-4o-summarised "Hidden" issue vs compulsory interaction. Outcome: resolve rate.
  - RealSWE (controlled benchmark): original vs LLM-rewritten sparse prompts, with field ablations. Outcome: resolve rate. Style has no effect; the Desired Behavior field does.
  - Sayagh (observational, real Copilot issues): issue-quality scores vs merge rate.
  - EPIC (observational, 109 repos): spec-quality score vs bug-fix commit share, complexity and contributors.
- **Q4: with vs without acceptance criteria.** Delegation Contracts (controlled; 64 runs, toy repo): an issue-style prompt vs a contract with acceptance criteria vs contract plus evidence bundle. Outcomes hit the ceiling; only LLM-judged reviewability changed.
- **Q4: tests written first.** TDAD (controlled; 100 + 25 instances, Qwen models): TDD prompt vs vanilla vs graph-based test map. A TDD prompt alone raised regressions (6.08% → 9.94%). No significance tests.
- **Q4: review practices.**
  - Evolving Requirements (controlled, Tencent): automated corrective feedback, not human review.
  - Xia & Miller, Pinna and Kraishan (observational, separate datasets).
  - No study randomises review.
- **Q5.** No study joins developer reports and repository data for the same people or teams on scope. See Flag 3: METR compares the same developers but on time, using self-reported times. He, Miller et al. and Tang involve r4-made joins.
- **Q6.** Counter-evidence states its settings correctly (all real repositories except Shayanfar and PAIChecker, which are benchmarks), but often gives only the favourable cells; see the rule g list above.

**Closing "three studies" section (summary, no verdicts).** r4 proposes three hypothetical studies:
1. A preregistered multi-company audit linking frozen tickets and acceptance criteria to agent trajectories, diffs and post-release incidents (for Q3).
2. A multi-quarter factorial RCT of specification regimes: vague brief vs acceptance criteria vs human-written failing tests first, graded by blinded maintainers (for Q4).
3. A within-developer cohort linking IDE/CLI session telemetry to the resulting commits, to measure the hidden filtering behind clean merged PRs (for Q5).

## New primary sources

None of these 22 is in evidence.md Part 4:
- Sayagh (2512.21426)
- Ambig-SWE (2502.13069)
- RealSWE (2608.27831)
- Edwards & Schuster (2603.26233)
- Precedent or Intent? (2610.38244)
- EPIC (2610.07534)
- Schmalbach, Delegation Contracts (2606.17099)
- TDAD (2603.17973)
- Feng et al., Evolving Requirements / FeatureLoop (2610.35488)
- Pinna et al. (2602.08915)
- Huang et al. (2512.14012)
- Lijo, Counting the Bandages (2610.35942)
- Robbes et al. (2601.18345)
- Salerno et al. (2610.06047)
- Watanabe et al. (2509.14745)
- Li, Zhang & Hassan (2507.15003)
- Horikawa et al. (2511.04824)
- Xiao et al. (2507.10422; r4 calls it "Wu et al.")
- Peralta et al. (2605.22534)
- Rahman, (Begoug,) Shihab, survival (2601.16809)
- Shayanfar et al. (2609.01271)
- PAIChecker (2607.28587)

Also cited inside Tang, but not by r4: Baumann et al. (2026).

## Not checked

- Claims already verified in evidence.md and repeated unchanged: METR forecast and post-hoc figures (C-001); Kraishan revert, CWE and smell figures (C-197, C-206, C-207, C-209); OverEager 0.0% → 17.1% (C-530); Tang N and S4 (C-531, C-532); Ogenrwot N (C-380); He et al. 2026 +44% / +12% (C-267); He–Miller 30.3% and 41.6% (C-250).
- Funding statements were not re-checked for the new sources. Affiliations were checked only where vendor status mattered: Tencent (Evolving Requirements); independent researcher (Delegation Contracts, Lijo); UC Riverside / Tulane (Precedent).
- The term "Guard-and-Go" in the closing section was not traced (no source cited).
- RealSWE v1 (Aug 2026) was not compared with the local v3; only the version mismatch is noted.
