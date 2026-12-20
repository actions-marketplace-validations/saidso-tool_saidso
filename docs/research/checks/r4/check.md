# r4 check (Gemini report, share.gemini.google/4YZ5tca5Fi0T), 2026-11-16

Report text: `reports/r04/saved.md` (the line numbers below refer to it; readable copy `reports/r04/report.md`; 120,592 chars). Angle: whether AI coding agents deliver what was asked in real projects, measured against a written requirement (prompt in `reports/prompts.md`, with seven rules including setting per rate and all rates per source). Claim-level detail is in `checks/r4/part-A.md` (lines 1–700: summary and registry, first half), `-B.md` (701–1382: registry, second half), `-C.md` (1383–1450: Q1 over-building), `-D.md` (1451–1512: Q2 missing scope, Q3 traceability), `-E.md` (1513–1614: Q4 requirement wording and review, Q5 reports vs repositories, Q6 counter-evidence, closing). All claims are in `evidence.md` as C-642 to C-1054.

## Duplicate check

SHA-256 (whitespace-normalised) `9c7ebe7c0799cbfa…`: no match with any earlier report.

## Links and IDs

- **Links:** 68 cited URLs; 66 return 200. MIT DSpace (`1721.1/176768`) returned HTTP 429 on every try, so it stays unidentified. ResearchGate blocks "Your Wish Is My Commit"; the same paper is on arXiv as 2610.36346 (added to `reports/r04/urls.txt` for download; not cited by r4 itself).
- **arXiv:** all 65 IDs exist. No mis-titles, but several wrong author labels: "Oukhay et al., ÉTS Montreal" is really Jiang, Sabouri, Haghighi & Chattopadhyay (USC); "Wu et al." is Xiao et al.; "Jie et al." is Gong et al.; "Wang" for AmPermBench is Ji et al. Whitfill et al. (a METR research note) is linked to a different arXiv paper that only cites it.
- **Versions and dates:** the survival study (2601.16809) is quoted from v1 while the link serves v2, which reverses the significance; first-version dates off for Alam et al., Brief, Wang et al. (2608.12355) and OverEager.

## Verdicts (413 claims)

| Exact | Roughly right | Not in source | Contradicted | Unverifiable | Other |
| --- | --- | --- | --- | --- | --- |
| 277 | 71 | 4 | 36 | 4 | 21 (rows recording omitted rates, units or rating notes) |

Counted by one rule (most severe bolded verdict, else the first verdict word); the parts' own tallies differ slightly. Many Exact rows still breach rule (g): the source reports other rates for the same behaviour that r4 leaves out. Spot-checked against the local sources, all held: Takerngsaksiri's human baseline (2.34%, OR 1.62), Instant Software Factories' 25 of 450, Tang's 91.49% (of the 9.33% with a visible resolution), the Socket Inc. affiliation, the LLM judges behind Wang et al.'s "scope creep", the real authors of "Your Wish Is My Commit", Watanabe's 63.7% unexplained rejections, and the survival study's v2 wording.

## Most important errors

1. **Wang et al., "Humans are Missing" (2608.12355):** "scope creep 50–65%" is presented as maintainer evaluations "flagged for rejection"; it is two LLM judges (GPT-5 mini, Claude Haiku 4.5) explaining why SWE-bench patches are longer than gold. r4 added "rejection" to the quoted sentence.
2. **Takerngsaksiri et al. (2609.26847):** numbers right, but r4 leaves the human row blank. The paper's main finding is the comparison: agents 3.68% vs humans 2.34% verified follow-up fixes on a shared window (within-repo OR 1.62 [1.10–2.39]). r4 also merges a per-PR table with a per-fix-pair table.
3. **Tang et al.:** "developers intercept, undo, or overwrite 91.49% before committing" is pushback by prompt within the 9.33% of episodes with a visible resolution; undo or takeover is 5.52%; the paper has no commit data.
4. **Instant Software Factories (2610.36254):** "None was reopened" quoted without the same paragraph's escapes: at least 25 of 450 issues closed as fixed (5.6%) were wrong. Both authors work at Socket Inc., studying their own company's factories; r4 calls it independent.
5. **Survival study (Rahman et al.):** "53.9% vs 69.3%, p < 0.001" is from v1; the linked v2 says the unweighted difference is not significant.
6. **Evolving Requirements (2610.35488):** labelled "not vendor-run"; five of six authors are on Tencent's Hunyuan Team and Tencent models are studied. Its "review" condition is an automated feedback generator.
7. **Horikawa et al.:** 53.9% of refactorings sit in commits stating no refactoring intent; r4 turns this unrequested-refactoring signal into its absence.
8. **RECAP:** a four-system average (+242.14%) set beside medians across 28 approaches (+80.91%).
9. **TDAD:** N is 100 + 25 instances with small models, not 500.
10. **AmPermBench:** its 81% false-negative rate is Anthropic's permission classifier missing actions, not an agent over-building rate; rated Strong on 128 prompts.

## Flags (detail in `evidence.md` Part 6 and the part files)

- **Supports "agents commonly over-build or under-deliver, and teams don't notice" too neatly:** r4's opening says agents "frequently diverge". On real projects its own sources give low or mixed rates (over-complexity 1.1% and size 3.3% of rejected agent PRs, 63.7% unexplained; unwanted feature 4%; message–code mismatch 1.7%; verified follow-up fixes 4.5%). High rates come from provoking benchmarks or gold-patch comparisons. Counter-evidence inside r4 (agents rejected less than humans for non-optimal design, 0.9% vs 5.5%; smaller patches than gold on FeatureBench) is not surfaced.
- **"Strong" ratings and vendor ties:** Ebrahimi (controlled part is 136 attempts), AmPermBench (classifier, 128 prompts), He et al. (Google awards); Tang part-funded by Google; Evolving Requirements (Tencent); Instant Software Factories (Socket). ParanoiaEval Moderate here, Strong in r3.
- **Combining:** Takerngsaksiri's two tables; RECAP's average vs medians; Tang linked to repository outcomes it never measured; three separate observational review studies presented together.
- **Not found:** over-building against the written requirement on ordinary real work; traceability to individual requirement items on real work; developer reports vs repository data for the same people; any randomised test of review.

## What it means for this project (evidence only, not design)

- The signals a repository scan would use have published counterparts: follow-up fixes within 30 days (Takerngsaksiri, with a human baseline) and "closed as fixed but wasn't" (5.6%, one vendor-reported factory). Both are matched by file overlap or hand review, not by citation.
- Over-building against a brief in real projects remains unmeasured. That gap held across r3 and r4.

## New primary sources

54 (listed in `evidence.md` Part 4). Runs in a row with no new primary sources: 0.
