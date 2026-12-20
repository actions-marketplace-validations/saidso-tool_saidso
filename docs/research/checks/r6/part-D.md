# r6 check, part D: lines 866–1158 (Q2 comparison with human changes and controls; Q3 how defects were linked to changes)

Checked 2026-11-16 against local copies in `sources/`. Broken-up formula lines were skipped, but each formula the report states was checked. Claims already in evidence.md are marked "(= C-xxx)" and were only checked for differences.

| # | Study | Claim as reported (short) | Verdict | Source quote (verbatim, short) | Source URL |
| --- | --- | --- | --- | --- | --- |
| D-1 | Q2 intro | "Across the literature", raw PR-level comparisons are strongly confounded by exposure surface | Roughly right. Only De Michele & Tantithamthavorn show this, and their comparison is AI vs AI (documented vs drifted PRs). Kraishan normalises by size, but his revert comparison is not size-adjusted. This generalises from one study | "a larger PR simply offers more files for later fixes to attach to" | https://arxiv.org/pdf/2610.27381 |
| D-2 | Takerngsaksiri et al. | Authors Takerngsaksiri, Duong, Barnett; 2026 | Exact (tsv: v1 22 Sep 2026; 2 versions; the cited PDF is v2 of 24 Sep 2026, and the numbers match v1) | "arXiv:2609.26847v2 [cs.SE] 24 Sep 2026" | https://arxiv.org/pdf/2609.26847 |
| D-3 | Takerngsaksiri et al. | "both co- horts cut at June 28, 2025"; 3.68% (74/2,012) vs 2.34% (95/4,063); "1.41 times … (candidate) and 1.62 times (verified)" | Exact (= C-922) | "agent merges are fixed at 1.41 times the human odds (candidate) and 1.62 times (verified)" | same |
| D-4 | Takerngsaksiri et al. | Human PRs from the same ≥500-star AIDev-pop repos and window; quote "We conduct an empirical study …" | Exact | "evaluating against a human baseline in the same repositories over the same period of time" | same |
| D-5 | Takerngsaksiri et al. | Repository control by "a within-repository conditional logistic regression with repository fixed effects" | Roughly right. The agent-vs-human odds ratio comes from a Mantel–Haenszel estimate stratified over 218 repositories. The conditional logistic regression is RQ4, which compares agent merges with and without a fix and has no human cohort | "the Mantel–Haenszel odds ratio … stratified over the 218 repositories where both cohorts appear, is 1.62" | same |
| D-6 | Takerngsaksiri et al. | Change-size control: the RQ4 regression "explicitly controls for log-transformed PR size (s_ri) and changed files (f_ri)" | **Contradicted.** The formula itself is right, but s_ri is the merge-time signal under test (time under review, commits, churn, review items), not size. Only f_ri is a size control. The model covers agent merges only, so the headline agent-vs-human OR 1.62 has **no size control** | "sri is the merge-time signal; fri is the number of non-boilerplate files shipped (i.e., PR size control)" | same |
| D-7 | Takerngsaksiri et al. | Task-type control: candidate Q filtered to fix via Conventional Commit tags; P spans all task types | Roughly right. Q must carry AIDev's "fix" task-type tag. This defines what counts as a fix; it does not control for the task type of P | "Q is classified as fix type by the task-type tag in the AIDev dataset" | same |
| D-8 | Kraishan | Codex 6.1% vs 11.5% (OR 0.50); Devin 14.5% (OR 1.31) | Exact (= C-197) | "Codex-authored PRs were reverted about half as often as human PRs (6.1% vs. 11.5%, odds ratio 0.50)" | https://arxiv.org/pdf/2609.17598 |
| D-9 | Kraishan | Copilot 12.5%, Cursor 11.4%, Claude Code 10.5% statistically indistinguishable from humans 11.5% | Exact (Table 2; corrects r2's C-198/C-199 values) | "the other three agents were statistically indistinguishable from humans" | same |
| D-10 | Kraishan | Raw follow-up quote incl. "Codex slightly above it (δ = +.03, p = .020)" | Exact (extends C-1010) | "Cursor and Claude Code are also below the human level (both negligible), and Codex slightly above it (δ = +.03, p = .020)" | same |
| D-11 | Kraishan | c_i = 100F_i/C_i; "Normalizing by PR size (2) sharpens the ranking … median ci = 0.5 vs." | Exact (= C-202). The quote stops before "5.3 for humans" and paraphrases the human figure as "human baseline" | "ci = 100 Fi / Ci" | same |
| D-12 | Kraishan | "Reading the churn and revert results together: none of the five agents …" (full sentence) | Exact (= C-1047; this time the sentence is complete) | as quoted | same |
| D-13 | Kraishan | Repository control: matched human baseline from the same "810" repositories, Dec 2024–Jul 2025 | Roughly right. Human PRs are limited to the 810 repos (= C-190), but the agent groups in the revert and churn tests include agent PRs from all 2,807 repos: only 9,750 agent PRs are in the 810, yet Codex alone has n = 17,756 in Table 2. No repository fixed effects; plain χ²/Fisher tests | "4,027 human PRs alongside 9,750 agent PRs in the same 810 repositories, with the remaining agent PRs providing additional within-agent power" | same |
| D-14 | Kraishan | Table 1 rows (Codex … Human); last column "Med." = median changed lines | Exact (= C-195; column legend matches) | "Med. = median changed lines" | same |
| D-15 | Kraishan | Smell densities per 100 added lines (s_i = 100S_i/L_i, m_i = 100M_i/L_i) | Exact | "si = 100 Si / Li , mi = 100 Mi / Li" | same |
| D-16 | Kraishan | "Diffs above 5,000 added lines are excluded as auto-generated" | Exact (applies to the static analysis only) | as quoted | same |
| D-17 | Kraishan | Size-stratified check quote (XL bucket δ = −.08, p = .025) | Exact. But it covers security-smell density only, not reverts or churn | as quoted | same |
| D-18 | Kraishan | Task type not stratified in the revert/churn tables | Exact. The paper says task mix is a confound | "group differences mix code quality with task mix" | same |
| D-19 | Xia & Miller | "Our results indicate that agentic code does not carry a uniformly higher overall maintenance burden" | Exact | as quoted | https://arxiv.org/html/2607.09902v1 |
| D-20 | Xia & Miller | "46% higher corrective maintenance rates than human contributions" | Exact on the project page. The paper's wording is "46% higher corrective maintenance rate" (Fine-Gray sHR 1.46 [1.02, 2.08], C-013); RQ2's Cox model gives 49% | "46% higher corrective maintenance rates than human contributions" | https://post-merge-reality.github.io/ |
| D-21 | Xia & Miller | Semgrep 1.14× and ERROR 1.51× per source line (quote) | Exact | as quoted | https://arxiv.org/html/2607.09902v1 |
| D-22 | Xia & Miller | Same "182" repositories; within-repository correlation quote | Exact | "clustering standard errors by repository in the survival models, applying the Rao-Scott correction" | same |
| D-23 | Xia & Miller | "121M+ lifecycle lines tracked"; findings normalised "per-source-line" | Exact (project page; paper) | "121M+ lifecycle lines tracked" | https://post-merge-reality.github.io/ |
| D-24 | Xia & Miller | "12 maintenance operational intents"; five classes (Corrective, Adaptive, Perfective, Preventive, Management) | Exact on the project page. Note: the paper's Table III lists 13 intents (3+1+4+3+2) | "12 maintenance operational intents" | same |
| D-25 | Xia & Miller | Task-type control = commits classified into intents and classes | Roughly right (framing). The intent label goes on the later commit that modifies a line, and it defines the outcome (corrective vs other). It is not a control for the type of the original change | "We classify the maintenance intent of each commit at two levels" | https://arxiv.org/html/2607.09902v1 |
| D-26 | De Michele & Tantithamthavorn | Drifted vs documented AI PRs, not AI vs human; long Table II quote (79%, 3.78 vs 2.11, 3.9×, 24.83 vs 6.43, 16.34 vs 4.17) | Exact | "documented (co-changed) PRs are surprisingly followed by 79% more file-attributed fixes within a 30-day window" | https://arxiv.org/pdf/2610.27381 |
| D-27 | De Michele & Tantithamthavorn | File-level unit "binned by per-file line changes below 50 lines", then 8.6% / 11.3% / 11.7% | Roughly right. The 8.6–11.7% relative excess is over all 177,743 file changes. The below-50-line bins are a separate robustness check (e.g. 15.6% vs 11.9% for 1–5 lines) | "within every per-file line-change bin below 50 lines … drifted files are followed by a fix more often" | same |
| D-28 | He et al. 2607.01904 | Quote: "making each developer their own control, comparing their monthly output after they start using AI to their output in" | Roughly right. Not verbatim in the v3 PDF or the v2 HTML; the v1 abstract doesn't have it either. Breaches rule (a) | "we make each developer their own control, comparing their monthly PR throughput after they start using AI with their throughput in the months before" | https://arxiv.org/pdf/2607.01904 |
| D-29 | He et al. | "802" developers | Exact | "a panel of 802 developers and 196,212 PRs" | same |
| D-30 | He et al. | Quote: "564 developers, of whom 451 adopt an AI tool and 113 never" | Roughly right. The numbers are right (= C-211), but the wording isn't in the source | "keeps the 564 developers with at least three active months (451 adopters and 113 never-adopters)" | same |
| D-31 | He et al. | Quote: "1.5× gain for a given developer, robust to absorbing every organization- wide monthly shock and reaching 2× by nine months on tool" | Roughly right. Stitched from separate sentences and put in quotation marks. Breaches rule (a) | "within-developer gain of roughly 1.5× at observed usage under strict calendar-month controls and 2× by nine months on tool" | same |
| D-32 | He et al. | "Revert rates and postmerge fixes stayed flat" | Exact (= C-212). But these are company-wide shares, not traced to AI-written changes and not compared with human-written ones | "Revert rates and post-merge fixes stayed flat" | same |
| D-33 | Patel et al. (EMNLP, CodeThread) | Same repo, PR2 task, tests and downstream agent held fixed; only PR1 authorship (HA vs AA) varies | Exact | "holding the downstream task author and test-based evaluation fixed" | https://aclanthology.org/2026.emnlp-main.2528.pdf |
| D-34 | CodeThread | "454 discordant instances"; 64.3% HA wins, 35.7% AA wins | Exact | "there are 454 discordant instances. 64.3% of these are HA wins" | same |
| D-35 | CodeThread | Downstream resolve-rate drops "up to 13.1%" | Exact. But it is percentage points of benchmark resolve rate, and it is the largest of 16 model–benchmark pairs (one model on SWE-Bench Pro, 45.2 → 32.0). It is a constructed benchmark experiment, not post-merge defects (rules d, f, g) | "with task resolve rate drops of up to 13.1%" | same |
| D-36 | CodeThread | Logistic regression on "405 instances" controls for size (ΔLLOC, ΔCogC, ΔHV), difficulty and task type (BF, FI, RF) | Roughly right. 405 and the static and difficulty features are Exact. **Task type is not a regressor**: the model uses twelve features plus benchmark and model fixed effects. BF/FI/RF appear only in the descriptive Table 3 | "Given these twelve features, together with benchmark and model fixed effects, we fit a logistic regression" | same |
| D-37 | Hill | "88,052 pull requests across 119 open-source repositories" | Exact | as quoted | https://drops.dagstuhl.de/entities/document/10.4230/LIPIcs.ESEM.2026.84 |
| D-38 | Hill | Within-author FE quote; PSM on JIT risk; complexity stratification; AI/human subgroup | Exact. Note: the comparison is PRs with and without specs, not AI vs human. The AI tag has 24.2% recall | "compare each developer's spec'd PRs to their own unspec'd PRs" | same |
| D-39 | Hill | "After propensity score matching … (−0.6 pp, p = 0.133). Rework … (+1.2pp, p = 0.001 within-author; +0.5pp, p = 0.146 matched)" | Exact | as quoted | same |
| D-40 | Q3 intro | Studies "between 2022 and 2026" use "six distinct mechanisms" | Roughly right. The count is r6's own grouping of the six studies; none of the cited studies is from 2022 (earliest: Lyu et al., v1 Aug 2023) | — | — |
| D-41 | Q3 intro | "Only two primary studies on AI coding agents (Takerngsaksiri; Patel Oct 2026)" print precision and hand-checks for defect linking | **Contradicted.** (1) Xia & Miller hand-validate the classifier that decides a later change is "corrective" (100 commits, κ = 0.94). (2) Patel et al. 2611.01181 (Foresight-SWE) links mined open-source PR pairs to build a benchmark; it does not study defects in AI-written changes | "one author manually labeled a random sample of 100 commits … Cohen's kappa of 0.94" | https://arxiv.org/html/2607.09902v1 |
| D-42 | Takerngsaksiri et al. | Linking quote "Given PR P as a merged PR and PR Q as a follow-up fix PR …" | Exact | as quoted | https://arxiv.org/pdf/2609.26847 |
| D-43 | Takerngsaksiri et al. | Four candidate filters (same repo within 30 days; fix tag; shared file in net diff; ≥1 non-boilerplate file) | Exact (= C-918) | "files such as lockfiles, changelogs, and generated artifacts churn in nearly every PR" | same |
| D-44 | Takerngsaksiri et al. | "date population: 2,510 agent-merge pairs and 2,206 human-merge pairs (the 50."; Claude Opus 4.8, temperature 0, binary label | Exact. The quote is cut off mid-sentence. These counts are pairs, not PRs | "LLM judge (Claude Opus 4.8, temperature=0)" | same |
| D-45 | Takerngsaksiri et al. | Two annotators, 50 pairs, three labels; 45/50 = 90%; binary κ 0.77 vs three-way 0.60 | Exact. Omitted: judge–human three-way κ is only 0.46 | "human–human κ=0.77 binary vs. 0.60 three-way; judge–human 0.78 vs. 0.46" | same |
| D-46 | Takerngsaksiri et al. | Second author relabelled 50 agent + 50 human pairs; 150 links checked by hand (calculated) | Exact (arithmetic right) | "newly sampled pairs of agent PRs (n=50) and human PRs (n=50)" | same |
| D-47 | Takerngsaksiri et al. | Quote "binary Cohen's κ = 0.78 against a human–human κ = 0.77, Direct-fix precision 90 %" | Exact. Judge κ 0.78 is measured on agent pairs only | "matches the human at κ = 0.78 in agent pairs" | same |
| D-48 | Takerngsaksiri et al. | Precision 27/30 per cohort; pooled 54/60; Wilson 80–95% | Exact | "27/30 = 90 % on both cohorts (pooled 54/60 = 90 %, Wilson 95 % CI = 80–95 %)" | same |
| D-49 | Takerngsaksiri et al. | Recall "not found (not printed)" | Exact. No recall is printed; the authors call verified rates floors and list what the linking misses | "it can miss cross-file fixes, fixes slower than 30 days, and fixes folded into non-fix-typed PRs" | same |
| D-50 | Patel et al. 2611.01181 (Foresight-SWE) | "11,609 candidates across 35 repositories and four programming languages" | Exact (v1, 31 Oct 2026; only version) | as quoted | https://arxiv.org/pdf/2611.01181 |
| D-51 | Foresight-SWE | Author-testimony quote ("introduced in PR1" …) | Exact | as quoted | same |
| D-52 | Foresight-SWE | SZZ quote (changelogs, Trac, CVE/GHSA; largest number of affected lines) | Exact | as quoted | same |
| D-53 | Foresight-SWE | LLM-judge quotes ("We first judge … We then judge only SZZ-inferred pairs …") | Exact | as quoted | same |
| D-54 | Foresight-SWE | Step 3: containers; tests fail at base, pass at head; PR2 test fails at PR1 head | Exact (paraphrase) | "The PR2's test must also fail at PR1 head" | same |
| D-55 | Foresight-SWE | Appendix A: 376 instances, 46 repos, 4 languages, 2.8% of mined | Exact | as quoted | same |
| D-56 | Foresight-SWE | SZZ abstains 114, proposes 262, 172 match, 90 don't; 34.4% contamination | Exact | as quoted | same |
| D-57 | Foresight-SWE | Raw SZZ precision 65.6% (172/262) and "recall" 45.7% (172/376), calculated | Arithmetic right. "Recall" is r6's label (correct share including abstentions), measured on the 2.8% subset that has maintainer attributions | — | same |
| D-58 | Foresight-SWE | Panel rejects 85.6% (77/90), discards 10.5% (18/172); 7.8% [4.6, 12.9]; yield 89.5% | Exact for Appendix A. But the main text (§3.2) prints **7.3% [4.2, 12.4]** for the same contamination estimate; the source contradicts itself and r6 shows only one figure | "We estimate a contamination rate of 7.3% (95% CI [4.2, 12.4])" | same |
| D-59 | Foresight-SWE | Retained precision 92.2%; conditional recall 89.5% (calculated) | Arithmetic right (154/167 = 92.2%; 154/172 = 89.5%) | — | same |
| D-60 | Foresight-SWE | "… of the 252 SZZ-derived candidates … only 28 survive …" | Exact | as quoted | same |
| D-61 | Foresight-SWE | 10% sample checked by an uninvolved co-author: 90.9% valid, "9% … debatably so" | Exact. The number of instances checked isn't printed (10% of 212 or of 492 is unclear), so rule (i)'s hand-checked count is missing | "sampling 10% of all instances" | same |
| D-62 | Hill | Defects linked to PRs by SZZ (quote "We score 25,209 artifacts …") | Exact. But r6 leaves out that rework, Hill's **primary** outcome, is linked differently: a later PR within 30 days that touches overlapping files and has fix/revert words in its title or description | "classified as reworked if a subsequent PR within 30 days by any author modifies overlapping files and has a title or description indicating correction" | Hill PDF (drops.dagstuhl.de/storage/…ESEM.2026.84.pdf) |
| D-63 | Hill | SZZ precision, recall and hand-check counts "not found" | Roughly right. Hill doesn't validate its own SZZ run, but it prints da Costa et al.'s 46–71% misattribution rate and bounds its estimates with it. It also prints 98.8% precision / 24.2% recall (537 PRs) for its AI-use classifier and a 38-PR human check of spec scoring | "da Costa et al. [7] report that basic SZZ misattributes 46–71% of bug-introducing changes" | same |
| D-64 | Xia & Miller | Line tracking: "121M+", "182", blame-caching quote, primary-intent quote | Exact | "we cache blame results, batch full-file blame calls, and parallelize blame verification across threads" | https://arxiv.org/html/2607.09902v1 |
| D-65 | Xia & Miller | "332,241" commits (in quotation marks) | **Not in source.** Not in the HTML v1, the abs page or the project page. Table I gives a mean of 2,273.5 commits × 182 repos ≈ 413,800 | — | same |
| D-66 | Xia & Miller | Precision, recall and hand-check counts for the intent classifier "not found" | **Contradicted** (wrong "not found") | "one author manually labeled a random sample of 100 commits … yielding a Cohen's kappa of 0.94" | same |
| D-67 | Kraishan | Enrichment quote; limitation quotes ("misses silent rewrites", "proxy for whole-PR churn"); no precision or recall reported | Exact. Note: a "revert" is any revert-style commit message among commits that touch the PR's most-changed file | "The follow-up query also flags revert-style commits by message" | https://arxiv.org/pdf/2609.17598 |
| D-68 | De Michele & Tantithamthavorn | File-path linking quote; no precision, recall or manual validation | Exact. Manual validation is listed as future work, and the authors call the attribution "temporal, not causal" | "This attribution is temporal, not causal" | https://arxiv.org/pdf/2610.27381 |
| D-69 | Lyu et al. (2023) | Ghost commits (fix with no removed lines; inducing commit with no added lines); "Function-Log Detection, Within-File Detection, and Cross-File Detection" | Exact (Linux kernel data; v1 Aug 2023, cited v2 dated 7 Jun 2024) | "it is intrinsically unable to provide results for bug-fixing commits that have no removed lines" | https://arxiv.org/html/2308.05060v2 |
| D-70 | Risse & Böhme | SZZ-Agent quote ("at least 9 percentage points in F1-score on four popular datasets") | Exact | as quoted | https://arxiv.org/html/2603.29378v2 |
| D-71 | "Xiao et al. (2026)" 2604.24398 | MAS-SZZ quote ("F1-score gains of up to 65.22%") | Quote Exact; **author label Contradicted**: the first author is Sicong Cao (Fu Xiao is the last author). The paper is about vulnerability-inducing commits | "Sicong Cao † , Jinxuan Xu † , Le Yu † ♣ … Fu Xiao †" | https://arxiv.org/html/2604.24398v1 |
| D-72 | Kondo et al. (2026) | Claude Code-based SZZ search improves F1 | Exact (F1 0.771 vs next best 0.696; 0.938 after label corrections; 79 bug-fixing commits) | "Claude Code achieves an F1 score of 0.771, significantly outperforming all ten evaluated" | https://arxiv.org/pdf/2610.14462 |

Verdict counts (72 rows): **Exact 54 · Roughly right 13 · Contradicted 4 · Not in source 1 · Unverifiable 0.**

## Ratings

This range gives no strength ratings, so there is nothing to dispute here. (Xia & Miller is rated "Strong" at line 585, outside this range. Under the rubric, observational repository mining without a quasi-experimental design is not "controlled", so that rating deserves a look by whoever checks that part.)

## Flags

**1. Too neat, either way**
- *For "AI worse":* Takerngsaksiri's OR 1.62 appears beside a regression that r6 says controls for size, but that model has no human cohort, and its s_ri is not size (D-5, D-6). So the AI-vs-human gap has no size control. CodeThread's "up to 13.1%" is the largest of 16 model–benchmark drops (D-35). Foresight-SWE's linking pipeline is presented as evidence about AI-agent defects, but it concerns mined human PR pairs (D-41).
- *For "AI not worse":* Kraishan's "none of the five agents imposes a measurably higher per-line maintenance burden" rests on a revert proxy (revert-style commits touching the most-changed file) and a human baseline restricted to 810 repos, set against agent PRs from all 2,807 repos (D-13, D-67). He et al.'s "stayed flat" is a company-wide share, not AI-written vs human-written changes (D-32). Hill's null result compares PRs with and without specs, not AI with human (D-38).

**2. "Strong" resting on vendor funding or small samples:** none in this range. CodeThread is NSF / Coefficient Giving funded. Takerngsaksiri's judge is an Anthropic model scoring PRs that include Claude Code (as C-923 notes).

**3. Conclusions built by combining studies**
- The Q2 opener generalises De Michele's AI-vs-AI exposure result to "the literature" (D-1).
- The Q3 opener's "only two primary studies" is a cross-study claim that is wrong (D-41).
- The SZZ-benchmark paragraph puts Linux-kernel SZZ results, vulnerability-inducing commit results (MAS-SZZ) and Claude-Code-as-SZZ results side by side as context for AI-agent defect linking, although none of them measures defects in AI-written code.

**4. "Not found" answers**
- Takerngsaksiri recall: correctly not found (D-49).
- Kraishan and De Michele precision and recall: correctly not found (D-67, D-68).
- **Xia & Miller: wrong.** The paper prints a 100-commit manual check, κ = 0.94 (D-66).
- **Hill: partly wrong.** It prints the 46–71% SZZ misattribution rate (from da Costa) with sensitivity bounds, plus 98.8% / 24.2% precision and recall for the AI-use classifier (D-63).

**5. Framing that misstates what was measured**
- **Foresight-SWE (Patel et al. 2611.01181)** builds a benchmark from human-written PR1→PR2 pairs to test whether agents *anticipate* defects. Its linking precision says nothing about defects in AI-written changes, yet r6 lists it as one of "two primary studies on AI coding agents" with post-merge defect linking (D-41).
- **SZZ-agent studies** (Risse & Böhme, MAS-SZZ, Kondo et al.) show AI *locating* bug-introducing commits. That is legitimate method context, but the reader should know these are not evidence about AI-written bugs.
- **Kraishan:** "reverted" means a revert-style commit message among commits touching the PR's most-changed file within 90 days (D-67).
- **Xia & Miller:** "corrective maintenance" means a line later modified by a commit the classifier labels as a fix, not a bug traced to that line (D-25).
- **De Michele:** same-file fix within a window; the authors say "temporal, not causal" (D-68).
- **He et al.:** measures developers adopting AI, not authorship of individual changes (D-32).
- **CodeThread:** downstream benchmark resolve rate in a constructed experiment, not post-merge defects in real projects (D-35).
- **Hill:** the rework outcome uses file overlap plus fix keywords, which r6 omits (D-62).

**Rule breaches (r6 rules)**
- (a) He et al.: three passages in quotation marks are paraphrased or stitched together (D-28, D-30, D-31). Xia & Miller: "332,241" is in quotation marks but not in the source (D-65).
- (c) He et al. is cited as the unversioned PDF (v3 of 3), and its quoted wording is in neither v2 nor v3. Takerngsaksiri is the PDF v2; its numbers match v1.
- (d), (f), (g) CodeThread "13.1%": percentage points, constructed benchmark, maximum value only (D-35). Takerngsaksiri: judge–human three-way κ 0.46 omitted (D-45).
- (h) He et al. and Hill give no AI-vs-human baseline, and r6 doesn't say so. Foresight-SWE has no AI/human contrast at all. (De Michele's lack of a human baseline is stated correctly.)
- (i) Foresight-SWE's hand-checked count is not printed (D-61). The intent classifier κ (Xia & Miller) and Hill's rework linking are missing (D-66, D-62).
- Author label: "Xiao et al." should be Cao et al. (D-71).

## New primary sources

Not in evidence.md Part 4:
- Hill, ESEM 2026 (LIPIcs.ESEM.2026.84)
- Patel, Li Hou et al., "Is Agent Code Less Maintainable Than Human Code?" (CodeThread, EMNLP 2026)
- Patel, Liao, Henderson, He & Chen, "Do Coding Agents Catch Their Own Bugs?" (Foresight-SWE, arXiv 2611.01181)
- Lyu et al., SZZ on the Linux kernel (arXiv 2308.05060)
- Risse & Böhme, SZZ-Agent (arXiv 2603.29378)
- Cao et al., MAS-SZZ (arXiv 2604.24398; r6 calls it "Xiao et al.")
- Kondo et al., "Rethinking SZZ Search Strategies: Lessons from Claude Code" (arXiv 2610.14462)

## Not checked

- Broken-up formula lines (one symbol per line) were skipped. The formulas they encode (Takerngsaksiri Eq. 1; Kraishan Eqs. 1–2) were checked (D-6, D-11, D-15).
- He et al. v1 full text: only the v1 abstract was fetched. The quoted wording in D-28, D-30 and D-31 might appear in the v1 body, but r6 cites the unversioned PDF (v3).
- Kondo et al.: only the abstract and introduction were read; r6 quotes nothing from it.
- Xia & Miller "332,241": not searched beyond the cited pages. The project page's interactive visualisation was not opened, so the number may come from there.
