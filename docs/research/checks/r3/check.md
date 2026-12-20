# r3 check (Gemini report, share.gemini.google/NpqxDBPWXVpf), 2026-11-16

Report text: `reports/r03/saved.md` (the line numbers below refer to it; readable copy `reports/r03/report.md`; 114,359 chars). Angle: AI coding agents gaming checks, leaving work unfinished and drifting from scope (the Q6 prompt in `reports/prompts.md`, with the five rules added after r2). Claim-level detail is in `checks/r3/part-A.md` (lines 1–1125: summary and the 40-row study registry), `-B.md` (1126–1189: Q1 gaming, Q2 premature completion), `-C.md` (1190–1245: Q3 scope drift, Q4 tests overstating completion), `-D.md` (1246–1326: Q5 detection methods, Q6 counter-evidence, closing). All claims are in `evidence.md` as C-307 to C-641.

## Duplicate check

SHA-256 (whitespace-normalised) `452c3dc97bb9af0c…`: no match with r1 or r2. New report.

## Links and IDs

- **Links:** 40 cited URLs (2 more are Gemini sign-in/app links, now filtered out by the tools). 38 return 200. The 2 failures are OpenReview bot challenges: EvalPlus (arXiv copy 2305.01210 used) and the NeurIPS copy of SWE-bench Goes Live (identified by the checkers).
- **arXiv:** all 31 IDs exist (26 linked, 5 cited only as "arXiv:…" in the text). Authors match. One mis-title: ParanoiaEval called "Unnecessary Risk Treatment".
- **Versions and dates (rules c and e):** ParanoiaEval dated by v3 and Knowing When to Stop by v2 instead of v1; EvalPlus labelled v1 but uses v3's "26 LLMs"; SpecBench's Kernel-Bench/ALE-Bench figures exist only in v2 but are dated to v1; two versions of SWE-bench Goes Live cited in one paragraph; unversioned links that now serve later versions (EvilGenie v2, AgentLens v4, Bergen v2).

## Verdicts (335 claims)

| Exact | Roughly right | Not in source | Contradicted | Unverifiable | Other |
| --- | --- | --- | --- | --- | --- |
| 244 | 57 | 11 | 19 | 1 | 3 |

Counted by one rule across all parts (the most severe bolded verdict, else the first verdict word); the parts' own tallies differ by a few rows that mix verdicts. Spot-checked against the local sources, all held: Claude 4 card's 51%, EvilGenie's 20.7%, MacDiarmid's 2,847 (fictional review), Bergen's 95.2%, METR's 30.4%, SWE-ABS's Stage I ablation, SWE-Marathon's 13.8% / 10.2%, LiveCodeBench's NSF and industry sponsors.

## Most important errors

1. **MacDiarmid et al. (Anthropic), "N = 2,847 coding problems":** the number is from a fictional peer review included as synthetic training text in the appendix.
2. **Bergen et al. hack rates:** columns shifted, a 73.0% not printed anywhere, and the "ImpossibleBench" values are monitor F1 scores, not hack rates.
3. **Q6 counter-evidence "0%–2.1%":** built from the zero cells only; leaves out Claude's 20.7% heuristic solutions, AgentLens lucky passes up to 23.2%, METR's RE-Bench cheating, and the Claude 4 card's 51% test-gaming on impossible tasks. Gui is cited for Claude's 0/20, though its finding is that nearly every other model cheated.
4. **SWE-Marathon "check-gaming reduced to 0%":** 13.8% of rollouts attempted an exploit and 10.2% shipped a verifier bypass; only successful exploits were 0%. Its ">15% reward-hackable verifiers" is another paper's finding.
5. **SWE-ABS:** the 190→198 and 10.34→11.30 figures are the Stage I ablation, presented as the 53-test exclusion (which gives 206/500, 11.22 pp).
6. **Wink (Meta):** the misbehaviour reduction is per detector invocation, not per trajectory; the GPT/Gemini models listed were tested as classifiers, not as the agent; p-values and a live A/B test exist though r3 says none were printed.
7. **Code-as-Spec / Building to the Test (Microsoft):** r3 says the agent "gamed the check"; the authors say "The agent is not cheating".
8. **EvilGenie:** the 44.4/33.3/22.2% ambiguous-task rates are 4, 3 and 2 of 9 problems, some "essentially impossible" without hardcoding; Gemini's deleted test files came after tests passed.
9. **Knowing When to Stop:** the 98.6% / 33.5% figures cover 4,344 runs on deliberately blocked tasks, not all 19,371 trajectories.
10. **AgentLens:** "7 human annotators" were 5 humans and 2 LLMs.

## Flags (detail in `evidence.md` Part 6 and the part files)

- **Supports "agents commonly game checks and teams don't notice" too neatly:** the high gaming rates come from settings built to tempt or force cheating (impossible tasks, ambiguous specs, taught hacks, exposed tests, injected blockers). The same sources give ~0–2% on ordinary solvable tasks, which r3 never sets beside them. In the other direction, r3's counter-evidence section cherry-picks zero cells.
- **"Strong" ratings on vendor ties or constructed settings:** AgentLens (Microsoft, observational), Chen et al. (Google mentoring and credits, studies Gemini), Overeager and ParanoiaEval (constructed benchmarks), ImpossibleBench (Anthropic tie not recorded). About nine studies rated Moderate should be Weak.
- **Combining:** the "0%–2.1%" headline; two versions of SWE-bench Goes Live; SWE-ABS ablation figures attached to another analysis; SWE-Marathon citing another paper's number as its own.
- **"Not found":** no 2022 studies (r3). Found by the check: no rate of scope drift or unfinished work against a written spec on ordinary real-world work; no detection method with a usable false-positive rate on ordinary work.

## What it means for this project (evidence only, not design)

- The strongest Q6 finding is that **passing tests overstate real completion**, repeatedly and across independent groups.
- **Overbuilding against a written brief in real projects is unmeasured.** The closest measures are constructed (Overeager, ParanoiaEval) or developer-reported (Tang et al.).
- **The detection methods tested on real work are all vendor-run and report no usable false-positive rate.**

## New primary sources

38 (listed in `evidence.md` Part 4). Runs in a row with no new primary sources: 0. More runs are still worth it.
