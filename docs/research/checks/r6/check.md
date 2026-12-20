# r6 check (Gemini report, share.gemini.google/7nr9XrCVm5bO), 2026-11-16

Report text: `reports/r06/saved.md` (the line numbers below refer to it; readable copy `reports/r06/report.md`; 103,305 chars). Angle: post-merge rework and defects traced to the specific change, with a human baseline per AI rate and the linking method's precision and recall (prompt in `reports/prompts.md`). Claim-level detail is in `checks/r6/part-A.md` (lines 1–285: summary and 2022–2025 registry), `-B.md` (286–767: 2026 registry), `-C.md` (768–865: Q1 rates), `-D.md` (866–1158: Q2 human comparison, Q3 linking methods), `-E.md` (1159–1259: Q4 rework before merge, Q5 by agent and task type), `-F.md` (1260–1356: Q5 review and test-first, Q6 counter-evidence, closing). All claims are in `evidence.md` as C-1468 to C-1860.

## Duplicate check

SHA-256 (whitespace-normalised) `de039666394d907e…`: no match with any earlier report.

## Links and IDs

- **Links:** 36 cited; all 36 return 200. No blocks. Hill's ESEM paper was read from the publisher's PDF linked on the cited Dagstuhl page.
- **arXiv:** 23 IDs, all exist (checked via abs pages; the API was rate-limited). One wrong author label: "Xiao et al." for MAS-SZZ (2604.24398) is Cao et al. CodeThread (EMNLP 2026) is also arXiv 2606.21804 (19 Jun 2026).
- **Versions:** He et al. and Takerngsaksiri are linked as `/pdf/` (serves v3 and v2) while quoting v1 wording; Horikawa's numbers come from v2 (counts several times v1's) while the study is dated by v1.

## Verdicts (393 claims)

| Exact | Roughly right | Not in source | Contradicted | Unverifiable | Other |
| --- | --- | --- | --- | --- | --- |
| 300 | 63 | 9 | 5 | 4 | 12 (count and consistency rows) |

Counted by the merge rule (most severe bolded verdict, else the first verdict word); the parts' own tallies differ slightly. Spot-checked against the local sources, all held: the He et al. quote is not verbatim in v2 or v3; Borg's experiment had 151 participants (449 pre-screened); Xia & Miller's meta-regression covers 177 projects and their classifier was hand-checked (κ = 0.94); Hill prints 98.8% / 24.2% classifier precision and recall and da Costa's 46–71%; Takerngsaksiri's within-repo OR is Mantel–Haenszel, funded by the Australian Composites Manufacturing CRC; Cynthia's Table 3 has no total column; Xia & Miller's revert HR is 1.42 [0.57, 3.54]; Watanabe is funded by JSPS KAKENHI and JST; Soualhi's 68.62% squash-merge rate; Horikawa v1 7,127 vs v2 32,611; CodeThread's p = 0.007 is a regression's overall fit.

## Most important errors

1. **Takerngsaksiri "size control":** the agent-vs-human OR 1.62 has no size adjustment. It is a Mantel–Haenszel estimate across 218 repositories; the size-term regression covers agent PRs only.
2. **Cynthia et al.:** r6 adds a "Total" column (41 BLOCKER bugs, 1059 smells) in quotation marks that the paper doesn't print; these are SonarQube findings in the PR's own diff, not later defects.
3. **Foresight-SWE (Patel et al. 2611.01181):** presented as evidence about AI-written defects and as one of "only two" studies with validated linking. Its PR1s are human-written; it tests whether models avoid a human's latent defect.
4. **Kraishan:** "matched within-repository" and "full PR reverts" are both wrong. Agent PRs come from all 2,807 repos, human PRs from 810; a revert is any revert-style commit on the PR's most-changed file.
5. **Wrong "not found":** Xia & Miller hand-validate their intent classifier (100 commits, κ = 0.94); Hill prints SZZ error bounds and classifier precision and recall.
6. **Hill** framed as "writing specs before implementation": it measures PRs that reference spec artifacts or tickets, mostly human-written; its main rework outcome is linked by file overlap plus fix keywords, which r6 leaves out.
7. **Xia & Miller "332,241 commits"** is in no cited source.
8. **Watanabe's funder** given as the Simons Foundation (arXiv's site footer).
9. **Borg et al.** N given as 118 (a pre-screening subgroup); the experiment had 151.
10. **CodeThread "up to 13.1%"** is the largest of 16 model–benchmark drops on constructed chains; "454 discordant instances" pools four models.

## Flags (detail in `evidence.md` Part 6 and the part files)

- **Supports "AI changes cause more post-merge defects" too neatly:** Cynthia's invented totals; Foresight-SWE and CodeThread (constructed benchmarks) as evidence of real post-merge defects; De Michele's relative 8.6–11.7% (1.2–1.7 pp) on a same-file proxy.
- **Supports the opposite too neatly (Q6):** Kraishan's "4 of 5 agents" without Devin (14.5%, OR 1.31); Xia & Miller's null without its 46% higher corrective rate; Cui's heading hides Accenture's negative build-success effect; He et al.'s "flat" reverts without "short-horizon proxies".
- **"Strong" ratings:** Kraishan, Xia & Miller, Watanabe, He et al. (revert claim), CodeThread, Foresight-SWE, Qi, De Michele. Mostly observational designs or null results; none vendor-run.
- **Combining:** SZZ method papers (Linux kernel, vulnerabilities, Claude Code as locator) set beside AI-agent defect linking; "trace loss" heading over three studies that don't measure erased rework; about eight registry rows share the AIDev dataset.
- **Not found (confirmed):** production incidents traced to an AI change; recall of any real-project link; test-first effect on post-merge defects (TDAD, C-1003, is pre-merge only).

## What it means for this project (evidence only, not design)

- **The repo-scan question has an answer of sorts:** the field links later fixes to changes by file overlap (same files within N days), and the authors call these rates floors or "temporal, not causal". Only one study prints a precision for that link (Takerngsaksiri, 90% after an LLM judge on file-overlap candidates); none prints recall.
- **SZZ error is measured:** raw SZZ is wrong about a third of the time where maintainers confirmed the link (Foresight-SWE 34.4%), and an LLM panel cut that to 7.3–7.8% while keeping only 2.8% of mined pairs.
- **Hill is the first large test of specs against defects** (88,052 PRs): no fewer defects with spec artifacts. It measures having a spec, not checking work against one, and mostly human PRs.

## New primary sources

13 (listed in `evidence.md` Part 4), down from 15 in r5. Runs in a row with no new primary sources: 0. Most of the 13 are linking-method or benchmark papers; the post-merge rate studies (Takerngsaksiri, Xia & Miller, Kraishan, He et al., Cynthia, De Michele, Qi) were all already known.
