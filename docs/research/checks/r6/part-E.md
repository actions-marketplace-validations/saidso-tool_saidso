# r6 check, part E: lines 1159–1259 (Q4 rework before merge and out of sight; Q5 differences by agent/model and by task type)

Checked 2026-11-16 against local copies in `sources/`. Claims already in evidence.md are marked "(= C-nnn)" and were only re-checked where r6 words them differently.

| # | Study | Claim as reported (short) | Verdict | Source quote (verbatim, short) | Source URL |
|---|---|---|---|---|---|
| E-1 | Robbes et al. "Agentic Much?" (2601.18341; r6 doesn't name the authors) | Quote: Claude Code settings can disable commit traces; Codex can change its branch prefix | Exact | "Claude Code’s .claude/settings.json has an option to disable traces left in commits, while Codex can change the default prefix" | https://arxiv.org/html/2601.18341v1 |
| E-2 | Robbes et al. | Quote about linking main-branch commits to PRs, accounting for merge type (Bird et al., 2009) | Exact. In context, the authors' concern is the opposite of r6's: squash merges make them **over-estimate** the AI share. Lost rework isn't their point | "This may lead us to over-estimate the size of the AI contributions when the proportion of AI-assisted commits in the PR is small." | same |
| E-3 | Soualhi & Suleiman (2610.12849) | Squash merges collapse intermediate rework commits unless PR histories are mined; quote "...churn across all intermediate commits to preserve the total rework volume" | Quote Exact. **Rule (g):** r6 leaves out the figure the paper prints for this exact point: 68.62% of AIDev v5 PRs and 42.00% of MOSAIC-3M PRs are squash-merged. The authors drop commit-based rework metrics for that reason | "68.62% of AIDev v5 PRs and 42.00% of MOSAIC-3M PRs undergo squash-merging into single-commit merges, systematically obscuring intermediate revision histories" | https://arxiv.org/html/2610.12849v1 |
| E-4 | Takerngsaksiri et al. | Codex commits carry no commit-level signature; <2% carry markers; no commit-level split for Codex | Exact (v2 PDF; same wording in v1) | "OpenAI Codex does not sign its commits (only PR-level). In fact, they are authored under the developer’s GitHub login, and fewer than 2 % carry any marker." | https://arxiv.org/pdf/2609.26847 |
| E-5 | Cui et al. | "4,867 developers"; the pooled quote with 26.08% / 13.55% / 38.38% | Exact (numbers = C-257, C-1384). Caveat: only Microsoft and Accenture have commit and build data, so the 4,867 doesn't apply to builds | "we find evidence of productivity-enhancing effects of GitHub Copilot: on average, the number of weekly pull requests made by developers increases by 26.08% (SE: 10.3%)" | https://economics.mit.edu/sites/default/files/inline-files/draft_copilot_experiments.pdf |
| E-6 | Cui et al. | Table 2 Builds row "7.11*** 23.19 39.66*** 92.40*** - - 8.23*** 38.38***" | Exact (= C-1382, now cited from Table 2) | "Builds 7.11*** 23.19 92.40*** - - 8.23*** 38.38***" … "39.66***" (cell shifted in extraction) | same |
| E-7 | Cui et al. | Build Success Rate row and SEs "(0.79) (4.23) (5.06) (7.12)" | Exact values. **Rule (d):** no unit given. Entries are % of the control mean, not pp (C-183). The pooled SEs (0.78) and (3.64) are dropped, which leaves 7.12 sitting next to the pooled −5.53 (the C-184 mix-up is invited again) | "Build Success … -0.65 -1.34 … -17.40** … -1.13 -5.53 / (0.79) (4.23) … (7.12) … (0.78) (3.64) … -20.72*** (5.06)" | same |
| E-8 | Cui et al. | Table 1 Microsoft "Build Success Rate 0.72 0.30 0.75 0.29 0.02 0.33" | Exact once the jumbled extraction is realigned (control mean/SD, treatment mean/SD, difference, p). Labelled a "Balance Table" in the source | "0.72 0.30 0.75 0.29" … "0.02 0.33" | same |
| E-9 | Cui et al. | Table 1 Accenture "Build Success Rate 0.51 0.37 0.54 0.38 0.03 0.40" | Exact (same realignment). So Accenture's −20.72% of the control mean ≈ −10.6 pp on a 0.51 base (calculated) | "0.51 0.37 0.54 0.38" … "0.03 0.40" | same |
| E-10 | Cui et al. | Quote "A less optimistic interpretation … check for errors. However, our results on build success rate only (weakly) support…" | Roughly right (**rule a**): a full sentence is cut from the middle with no ellipsis | omitted: "Such a change in coding style could lead to lower-quality code in the long run and undermine efficiency gains in the quantity of code." | same |
| E-11 | Watanabe et al. | 83.77425% vs 91.00529% accepted (quote); rejected 16.22575% vs 8.99471% (calculated) | Exact quote (= C-1031). Arithmetic correct (475/567, 516/567). Five-decimal precision is spurious | "83.774 25 % of Agentic-PRs are accepted, though this rate is lower than Human-PRs ( 91.005 29 %)" | https://arxiv.org/html/2509.14745v1 |
| E-12 | Watanabe et al. | 54.947% (261) vs 58.527% (302) merged as-is with a single commit; 45.05% vs 41.47% revised (calculated) | Exact quote. Arithmetic correct (261/475, 302/516). Left out: the difference is **not significant** (χ², p > 0.05). The 45.1% matches the paper's "214 … (45.1%)" | "the chi-squared test revealed no statistically significant difference between the two groups (p > 0.05)" | same |
| E-13 | Watanabe et al. | "similar proportion … not statistically different"; revisions 45.1 / 27.4 / 25.7 / 22.1% | Exact (= C-822, C-1032) | as quoted | same |
| E-14 | Peralta et al. | 11,048 (6,774 merged / 4,274 rejected); 1,249 removed → 9,799; Table 1: 6,179 merged / 3,620 rejected; "stratified sample" | Exact | "This step removes 1,249 PRs and yields a final dataset of 9,799 human-reviewed Agentic-PRs"; "Total 9,799 100.0 6,179 3,620" | https://arxiv.org/pdf/2605.22534 |
| E-15 | Peralta et al. | 353 rejected: 126 AF (35.7%), 110 Non-AF (31.2%), 117 Unknown (33.1%) | Exact (= C-653). The AF definition (failing checks/tests, reviewer says it doesn't work) is also Exact | "Of these, 126 (35.7%) were categorized as agentic failures (AF), 110 (31.2%) as non-agentic failures (Non-AF), and 117 (33.1%) as unknown." | same |
| E-16 | Peralta et al. | Codex 54/113 AF (47.8%), 19 (16.8%), 40 (35.4%) | Exact | "For OpenAI Codex, 54 of 113 rejected PRs (47.8%) were categorized as AF" | same |
| E-17 | Peralta et al. | Devin 37/153 AF (24.2%), 69 (45.1%), 47 (30.7%) | Exact | "For Devin, 37 of 153 rejected PRs (24.2%) were categorized as AF" | same |
| E-18 | Peralta et al. | Table 2 rows Copilot 19/17/21/57 (33.3%), Cursor 15/1/6/22 (68.2%), Claude Code 1/4/3/8 (12.5%) | Exact. Columns sum to 126/110/117/353. Calculations correct. The per-agent cells are tiny (Claude 8, Cursor 22) and r6 doesn't say so | "Claude Code 1 4 3 8"; "Copilot 19 17 21 57"; "Cursor 15 1 6 22" | same |
| E-19 | Peralta et al. | 56/364 (15.4%) human involvement; 28 FL / 28 HI; 288 (79.1%); 20 (5.5%) | Exact (= C-1042) | "Human involvement in successful Agentic-PRs was observed in 56 of 364 merged PRs (15.4%)" | same |
| E-20 | Peralta et al. | Per-agent FL/HI on merged PRs: Copilot 29/49, Devin 25/107, Codex 1/167, Cursor 1/33, Claude 0 | Exact. Claude Code n = 8 merged | "Copilot accounted for 29 of 49 merged PRs (59.2%) with either FL or HI (13 FL; 16 HI)" | same |
| E-21 | Abujadallah et al. | 3,225 fix PRs, 1,497 rejected (46.41%); 306 sampled; 151 unlabelled | Exact (= C-944) | as quoted | https://arxiv.org/pdf/2606.13468 |
| E-22 | Abujadallah et al. | Rejected-PR churn median 81 to 293 (Fig. 1a) | Exact. It's a median per rejection category; the Provider category has median 0 and is outside the range | "Rejected PRs have a large code churn with a median that ranges from 81 to 293, as shown in Figure 1a." | same |
| E-23 | Abujadallah et al. | Implementation issues: median 103 lines reviewed | Exact | "(a median of 103 lines) to find out that the generated fix is inadequate" | same |
| E-24 | Abujadallah et al. | Comments median 1–4.5; merged fixes median 2 (Q1 1, Q3 4) | Exact. **Rule (g):** the sentence between these two quotes is left out. It says rejected and merged fixes **do not differ** in comment count | "However, this number is not different from that of the merged fixes." | same |
| E-25 | Takerngsaksiri et al. | Header "N = 6,774 merged agent PRs" for the RQ4 signals analysis | Roughly right. 6,774 is the full cohort; verified-fix outcomes need a full 30-day window (4,505 PRs, C-919) | "Among the 4,505 merged agent PRs with a fully observed 30-day window" | https://arxiv.org/pdf/2609.26847 |
| E-26 | Takerngsaksiri et al. | Four signals quote | Exact | "time under review, commits per PR, post-first-push churn, and review items" | same |
| E-27 | Takerngsaksiri et al. | "pooled across-repository distributions look similar" | Roughly right. Pooled, PRs with a verified fix had significantly **less** review time (δ −0.221) and **fewer** review items (δ −0.239), both small effects | "the merged agent PRs with a follow-up fix yield slightly shorter review time and fewer review items" | same |
| E-28 | Takerngsaksiri et al. | Conditional logit "controlling for PR size and file count" | Roughly right. There is one size control, the number of non-boilerplate files shipped, plus repository strata | "fri is the number of non-boilerplate files shipped (i.e., PR size control)" | same |
| E-29 | Takerngsaksiri et al. | 10× commits → 6.1× odds of a verified fix (quote); "strongly predicts" | Quote Exact. **Rule (g):** r6 leaves out the other signals on the same scale: review items 2.4× (p = 0.022), churn 1.3× (p < 0.001), time under review n.s. (p = 0.18). This is an association, not a prediction model | "review items carry 2.4 times ( p = 0.022 ), churn carry 1.3 times ( p < 0.001 ), and time under review shows no significant effect" | same |
| E-30 | Takerngsaksiri et al. | Takeaway quote 87.4% / 76.4% | Exact | "The commits added to verified-fix agent PRs between first push and merge are, on average, 87.4 % agent-authored per PR, and 76.4 % of those PRs are agent-authored throughout all commits." | same |
| E-31 | Takerngsaksiri et al. | 23.6% (calculated) of agent-opened verified-fix PRs get a pre-merge human/bot commit | Arithmetic correct. Framing is Roughly right: the base is the 123 non-Codex PRs (103 Codex fix PRs excluded). Unmarked agent commits count as human, so 23.6% is an **upper bound** on human/bot involvement | "an agent commit that lacks both marker and agent login is counted as human, the agent-authored share in this work can be considered a conservative lower bound" | same |
| E-32 | Takerngsaksiri et al. | Table 4 rows (Copilot 40/3.0/86.6/70.0 … Human 124/2.0/0.8/0.8) | Exact, all seven rows, headers matched correctly | "All (excl. Codex) 123 2.0 87.4 76.4"; "Human 124 2.0 0.8 0.8" | same |
| E-33 | Zhong et al. (2603.15911) | 11.8% more rounds; 85–87% of AI-initiated reviews end after first comment; rejection 7.1–25.8% vs 0.9–7.8% | Exact (abstract). **Rules (d/f) missing:** the unit is the inline review conversation (278,790 conversations, 300 projects, 2022–2025). "Rejection" is the PR's merge outcome copied onto every conversation in it, not rework | "Since inline conversations do not have individual outcomes recorded by GitHub, we use PR merge status as the outcome for all conversations." | https://arxiv.org/html/2603.15911v1 |
| E-34 | Kraishan | "Vendor identity is the variable that matters." | Exact | as quoted | https://arxiv.org/pdf/2609.17598 |
| E-35 | Kraishan | Codex 6.1% vs 11.5% (OR 0.50); Devin 14.5% (OR 1.31); Copilot 12.5%, Cursor 11.4%, Claude 10.5% "sit at the human level" | Exact (= C-197–C-199). "Human level" is fair (ORs n.s., p = .457 / 1.00 / .878). **Rule (i) missing:** a "revert" is a revert-style commit **message** among commits touching the PR's most-changed file within 90 days. It isn't shown to revert that PR, and "misses silent rewrites". **Rule (h) caveat:** agent revert n's (23,248) come from all repos, while the human baseline is from the 810 matched repos | "for merged PRs, for commits touching the PR’s most-changed file during the 90 days after merge. The follow-up query also flags revert-style commits by message." | same |
| E-36 | Kraishan | Smell prevalence Cursor 1.6%, Codex 2.5%, Claude 9.5% "roughly twice the human rate"; CWE-798 3.3% vs 2.2%, fourfold spread | Exact (= C-207) | "Claude Code is the outlier at 9.5%, roughly twice the human rate" | same |
| E-37 | Kraishan | Size confound quote; 495 vs 52 vs 61–96 median lines | Exact (= C-195, C-208) | "Claude Code’s higher smell prevalence, heavier structure, and slower first review all co-occur with PRs about eight times the median size of the other groups." | same |
| E-38 | Kraishan | Claude Code lowest churn per changed line (δ −.33) | Exact (= C-202). Churn is measured on the most-changed file only | "Churn on the most-changed file is a proxy for whole-PR churn" | same |
| E-39 | Takerngsaksiri et al. | 69.6% self-fix vs 89% human-on-human; Table 3 overall/human cells | Exact (= C-921) | "69.6 % of the verified fixes on agent merges come from the same agent, while 89 % of the verified fixes on human merges also come from humans." | https://arxiv.org/pdf/2609.26847 |
| E-40 | Takerngsaksiri et al. | Codex merges most often fixed by humans (38.4%); Copilot self-fixes ~95% | Exact. Unit is fix **pairs** (Codex 125, Copilot 40). Claude Code's human share is 50.0%, but from only 2 pairs | "Claude Code 2 0.0 50.0 50.0" | same |
| E-41 | Cynthia et al. | Codex most issues (456), Claude fewest (69) | Exact. Unit: Python **bug-fix** PRs only (Codex 949, Claude 15) | "OpenAI Codex contributes the most issues (456), while Claude Code contributes the fewest (69)." | https://arxiv.org/pdf/2601.20109 |
| E-42 | Cynthia et al. | Copilot vs Devin (106/100 PRs; 235 vs 99; mean 2.2 vs 1.0) | Exact | as quoted | same |
| E-43 | Cynthia et al. | Cursor 40 PRs, 331 issues, mean 8.3, std 38.2, max 233 | Exact | as quoted | same |
| E-44 | Cynthia et al. | Density "broadly similar … no statistically significant differences" | Exact. **Rule (g):** the next sentence is left out: Cursor stays higher even after normalizing | "Cursor remains a partial exception, exhibiting a higher median issue density even after normalization" | same |
| E-45 | Cynthia et al. | S930 nearly half of bug issues, mostly Claude; Table 4 "23 / 16 / 0 / 0 / 0 / 7" | Exact. Claude's 16 come from at most 15 PRs | "S930 Function calls should use the correct number of arguments 23 16 0 0 0 7" | same |
| E-46 | Cynthia et al. | Framed as "Post-Merge SonarQube Issues" | Roughly right (framing, Flag 5). These are static-analysis issues **introduced by the PR's own diff** (SonarQube on the parent vs the merged commit), not defects found or fixed after merge. No human baseline, and r6 doesn't say so (rule h) | "we check out the base (parent) commit … and run SonarQube analysis. We then check out the merged commit and rerun SonarQube" | same |
| E-47 | Patel et al., Foresight-SWE (2611.01181) | Oct 2026; 11 models; quote 60.7% / 14.8% / Qwen3.8 Flash Next 92.0% / 20.8% / Opus 5 24.5% / 59% easy | Exact (v1 31 Oct 2026; only version) | "Across the 11 models, the average resolve rate is 60.7%, while the average FRR is only 14.8% (Table 1)." | https://arxiv.org/pdf/2611.01181 |
| E-48 | Patel et al., Foresight-SWE | Table 2 rows for 5 models | Exact, all five rows, headers matched correctly | "Claude Opus 5 91.51 30.57 24.53" | same |
| E-49 | Patel et al., Foresight-SWE | Row "Averages \| 91.23% \| 27.59% \| 19.91%" | Roughly right (**rules a/b**). The values are printed in the caption and text, not as a table row. My recalculation matches (91.23, 27.59, 19.91) | "resolve 91.23% of instances on average … average FRR of only 19.91%"; "Foresight Score of 27.59%" | same |
| E-50 | Patel et al., Foresight-SWE | "the five tested frontier models" | Roughly right. Two are open-weight models; three are frontier closed-weight | "we select the two open-weight models with the highest FRR in the main evaluation together with three frontier closed-weight models" | same |
| E-51 | Patel et al., Foresight-SWE | "primary bottleneck is identifying the latent defect" quote | Exact | as quoted | same |
| E-52 | Patel et al., EMNLP (CodeThread) | 4 frontier models; Table 2 all 4 rows × 12 cells | Exact (Claude 4.5 Sonnet, GPT-5, GLM 4.7, MiniMax M2.5) | "SWE-Bench Pro 46.3 38.6 −7.7 39.0 39.8 +0.8 45.2 32.0 −13.1 43.6 36.7 −6.9" | https://aclanthology.org/2026.emnlp-main.2528.pdf |
| E-53 | Patel et al., EMNLP | GLM / Claude & MiniMax / GPT-5 summary quotes | Exact. **Rule (g):** the paper's own caveat is left out. FeatBench overlap is only 16 instances, so GPT's −12.5 pp is 2 instances (calculated). Unit: percentage points of PR2 resolve rate on constructed benchmark chains | "occurs on our smallest overlap set of 16 instances, where a small number of cases can substantially shift the observed gap" | same |
| E-54 | Patel et al., EMNLP | Task N's BF 210 / FI 104 / RF 70; average drops 8.21 / 6.25 / 6.82 / 4.05 (quote) | Exact. The averages are means of pp changes across models | "refactoring tasks have the largest average drop across models of 8.21%" | same |
| E-55 | Patel et al., EMNLP | Table 3 BF and FI rows | Exact | "BF 210 59.05 51.43 −7.62 49.52 50.00 +0.48 56.19 52.38 −3.81 61.43 56.19 −5.24 −4.05" | same |
| E-56 | Patel et al., EMNLP | RF row "70 \| 57.14 \| 50.00 \| −7.14" | Exact but truncated. It drops GPT +2.86, GLM −15.71, MiniMax −12.86 and the Avg −8.21. The FI+RF row (N = 22) is quoted in the text but not shown | "RF 70 57.14 50.00 −7.14 48.57 51.43 +2.86 55.71 40.00 −15.71 54.29 41.43 −12.86 −8.21" | same |
| E-57 | Patel et al., EMNLP | Table 4: IEC 1.83 (1.15, 2.92) p 0.011; ΔLLOC_PR2 1.88 (1.02, 3.46) p 0.042; Inst. resolve 1.42 (1.12, 1.78) p 0.003; quote | Exact. Feature-to-value alignment confirmed via Table A6. IEC labels come from an LLM judge (DeepSeek-V4 Pro); results hold with Kimi K2.6 | "When agent PR1 alters input-validation or error-handling behavior, the odds of HA winning are 1.83× that of AA" | same |
| E-58 | De Michele & Tantithamthavorn | 63.2% / feature 55.2% vs refactor 77.5% / 48–73% per agent; 18,751 vs 10,918 | Exact (= C-947) | "18,751 (63.2%) do not include a documentation co-change" | https://arxiv.org/pdf/2610.27381 |
| E-59 | De Michele & Tantithamthavorn | "agents document additive work more than corrective or restructuring work" | Exact | as quoted | same |
| E-60 | De Michele & Tantithamthavorn | Undocumented files "require subsequent same-file fixes 8.6–11.7% more often" | Roughly right. The excess is **relative** (1.2–1.7 pp; e.g. 14.1% vs 15.3% at 30 days), per changed code file (177,743 file-changes), and only an association. The PR-level comparison goes the **other way**. The authors say the fixes may "address older or unrelated defects". There is no human baseline, and the paper says so | "(relative; 1.2–1.7 percentage points; Table III)"; "nor rule out that the later fixes address older or unrelated defects" | same |
| E-61 | Horikawa et al. | 2025; "14 998 commits in Java" | Exact (v1 6 Nov 2025; r6 links v2) | as quoted | https://arxiv.org/html/2511.04824v2 |
| E-62 | Horikawa et al. | Table 4 "3907 (26.1%) 32 611 (63.4%) … 11 091 (73.9%) 18 801 (36.6%) … 51 412" | Exact **for v2**. v1 printed different counts (7,127 instances in refactoring commits, 8,324 elsewhere; C-825/C-826). r6 uses v2 consistently here | "Agentic Refactoring 3907 (26.1%) 32 611 (63.4%)" | same |
| E-63 | Horikawa et al. | 52.4% high-level; low-level 27.6% vs 24.4% human | Exact (v2; v1 said 43.0% / 35.8%). **Rule (h):** the human figure comes from a **different, earlier study** (Horikawa et al. 2025), not the same repositories | "we compare our results with human refactoring patterns reported in prior work ( Horikawa et al., 2025 )" | same |
| E-64 | Horikawa et al. | "small but significant improvements … fails to consistently reduce … smells" | Exact (v2 wording; v1 said "fails to reduce") | as quoted | same |

## Ratings

r6 gives no strength ratings in lines 1159–1259, so there was nothing to check. (Earlier: Takerngsaksiri Moderate agreed in C-923.)

## Flags

**1. Too neat for "AI changes cause more post-merge rework":**
- Takerngsaksiri RQ4 (E-27–E-29): "pre-merge commit iteration strongly predicts post-merge defect fixes". This is a within-repo association. The pooled view shows the opposite on review time and review items, and r6 leaves out the other signals' ORs.
- De Michele (E-60): "require subsequent fixes 8.6–11.7% more often". The excess is relative (1.2–1.7 pp), uses a same-file proxy, reverses at PR level, and has no human baseline.
- Zhong (E-33): "AI agents struggle to incorporate reviewer feedback". These are conversation-level rates that inherit the PR outcome.
- Patel EMNLP (E-53): GPT-5's −12.5 on FeatBench is 2 of 16 instances.

**Too neat the other way:**
- Cynthia (E-44): "no statistically significant differences" without the Cursor exception.
- Kraishan (E-35): "sit at the human level" rests on a loose revert proxy, with a human baseline from a subset of repos.
- Watanabe: "rejections primarily driven by project context" (= C-1033: 63.7% of rejections had no feedback at all).

**2. "Strong" ratings on vendor funding or small samples:** none in this range.

**3. Conclusions built by combining separate studies or datasets:**
- The "Trace Loss" subsection puts Robbes et al. (squash merges mislabel AI provenance), Soualhi & Suleiman (squash rates) and Takerngsaksiri (Codex unsigned commits) under one heading about erased rework. None of them measures erased rework.
- Cui et al. (Copilot code completion, 2022–2024 RCTs) sits under the same Q4 heading as agent-PR mining studies. Different tool, different period.
- Horikawa's agent-vs-human comparison joins two separate datasets (E-63).

**4. "Not found" answers:** none in this range.

**5. Framing that misstates what was measured:**
- Cui (E-7–E-10): build counts are presented as "pre-PR local compile/build trial-and-error rework". The authors offer that only as a "less optimistic interpretation", supported only weakly and only at Accenture. r6 also cuts a sentence from their quote.
- Cynthia (E-46): "post-merge SonarQube issues" are static issues in the PR's own diff, not later defects or rework.
- Kraishan (E-35): "90-day post-merge reverts" are commit messages that look like reverts on the PR's most-changed file. The paper never shows they revert the PR.
- De Michele (E-60): "same file touched by a later fix" is presented as undocumented code "requiring" fixes.
- Foresight-SWE (E-47–E-51): PR1 in each pair is a **human-written** real PR whose defect a later human PR fixed. The benchmark measures whether a model avoids a human's latent defect when it redoes PR1. It doesn't measure defects written by AI in real repos. Setting: constructed benchmark (rule f), no human baseline.
- Patel EMNLP (E-52–E-57): constructed benchmark chains (CodeThread over SWE-Bench variants and FeatBench). The outcome is a downstream agent's resolve rate, not real post-merge rework.
- Robbes et al. (E-2): their squash caveat is about over-counting AI, not hiding rework.
- Takerngsaksiri (E-31): 23.6% is an upper bound on human involvement, not a measured share.

**Rule breaches (r6 extra rules):**
- (a): E-10 (spliced quote with no ellipsis); E-49 (averages shown as a table row).
- (b): E-49.
- (d): E-7 (no unit for % of control mean); E-33 (no unit).
- (g): E-3, E-12, E-24, E-29, E-44, E-53, E-56, E-60.
- (h): no human baseline, and no statement that none exists, for Peralta, Abujadallah, Cynthia, De Michele (the paper itself says none exists), Foresight-SWE. Human baseline from a different study: Horikawa (E-63). Partly different repos: Kraishan (E-35).
- (i): no defect-linking method or precision is given in this range for Kraishan's reverts, De Michele's fixes or Takerngsaksiri's verified fixes. For the record, Takerngsaksiri uses file overlap plus an LLM judge: κ = 0.78, precision 27/30.
- (c): no version mixing found. Takerngsaksiri is cited as /pdf/ (v2) throughout, and the v1 numbers match. Horikawa is cited as v2 here, and v2 numbers differ from v1 (E-62, E-63).

## New primary sources

Not in evidence.md Part 4:
- Robbes, Matricon, Degueule, Hora et al., "Agentic Much? Adoption of Coding Agents on GitHub", arXiv 2601.18341 (2 versions; v1 cited). Not the same paper as Robbes et al. 2601.18345 already in Part 4.
- Soualhi & Suleiman, "Co-Modifying Application Code and Deployment Infrastructure: A Causal Study of AI Agent Pull Requests", arXiv 2610.12849 (v1, 9 Oct 2026).
- Zhong, Noei, Zou & Adams, "Human-AI Synergy in Agentic Code Review", arXiv 2603.15911 (3 versions; v1 cited).
- Patel, Liao, Henderson, He & Chen, "Do Coding Agents Catch Their Own Bugs? (They Don't.)", Foresight-SWE, arXiv 2611.01181 (v1, 31 Oct 2026). NYU / Princeton / Stanford; no funding statement found.
- Patel, Li Hou, Purohit, Xu, Pan, He & Chen, "Is Agent Code Less Maintainable Than Human Code?", CodeThread, EMNLP 2026, aclanthology 2026.emnlp-main.2528.

## Not checked

- Line 1200–1201 (the broken-up "Q" symbol): skipped as formula debris.
- Cui first-public-version date ("2024/2025"): the cited draft is dated February 2025. An earlier version is unverifiable locally (= C-1110).
- Zhong et al.: the funding line in the HTML is arXiv's own footer. No paper-specific funding statement was checked.
- Lines 1260–1264 (Xia & Miller): outside the assigned range.
