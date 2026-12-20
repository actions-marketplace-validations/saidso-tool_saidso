# r2 check (Gemini report, share.gemini.google/0bwgiNz49LkY), 2026-11-16

Report text: `reports/r02/saved.md` (the line numbers below refer to it; readable copy `reports/r02/report.md`; 138,659 chars). It answers the full base question set (Q1–Q5), not a single angle. Claim-level detail is in `checks/r2/part-A.md` (lines 1–246, Q1), `-B.md` (247–508, Q2–Q3), `-C.md` (509–770, Q4), `-D.md` (771–1323, Q5, 2026 registry). All claims are in `evidence.md` as C-046 to C-306.

## Duplicate check

SHA-256 (whitespace-normalised) `fa393079621c9cc0…`: no match with r1. New report.

## Links and IDs

- **Links:** 52 cited URLs (4 more are Gemini's own page links, excluded). 47 return 200. The 5 failures are all ResearchGate 403s (bot block). Full table: `checks/r2/links.tsv`.
- **ResearchGate-only papers:** both confirmed through Crossref: Kim, Kim & Koning, "Mapping AI into Production" (10.2139/ssrn.6513481) and Cao & Bhatia, "How Founder Expertise Shapes…" (10.2139/ssrn.5727802). The other three ResearchGate links (Perry, Popescu, Synthetic Founders) have arXiv copies.
- **arXiv:** all 24 IDs exist (`checks/r2/arxiv.tsv`), and the report credits the right authors for each. No mis-titled papers. Three papers first posted in 2025 are filed as 2026 studies (Stray et al., Xu et al., He–Miller et al.).
- **Local copies** of all 47 reachable sources are in `sources/` (text extracted), so later checks can reuse them.

## Verdicts (261 claims)

| | Exact | Roughly right | Not in source | Contradicted | Unverifiable | Other |
| --- | --- | --- | --- | --- | --- | --- |
| All parts | 188 | 53 | 11 | 6 | 1 | 2 (notes on earlier claims) |

Part totals as the checkers reported them: A 66 claims (53 / 10 / 2 / 1 / 0), B 62 (44 / 14 / 2 / 1 / 1), C 81 (56 / 16 / 5 / 4 / 0), D 51 (35 / 14 / 2 / 0 / 0). I spot-checked one or two key findings per part against the local sources; all held.

## Most important errors

1. **Kraishan 2026 (per-agent revert table):** Copilot is 12.5%, not 11.8%; Cursor 11.4% and Claude Code 10.5% are rounded up. Every confidence interval on a revert rate, the pooled 7.9%, the per-agent churn medians for four agents and all per-agent security/maintainability densities are **not in the paper**. Two quoted passages are not in it at all. "Revert" is a loose proxy: a revert-style commit message on the PR's most-changed file within 90 days. Single author (Texas Tech, not "independent researcher"), no funding statement. Most of these errors make agents look better.
2. **Cao & Bhatia: two versions merged.** N = 59,642, 2020Q1–2025Q2, "+42%" and "5 months" are from arXiv v1; the survival and VC results are from v3, which r2 links and which says 41,487 ventures, +21% and 3 months.
3. **Peng "20.8 pp underestimation":** it subtracts a productivity-gain estimate from a time reduction. In like units the gap is ~30 or ~91 pp. The pooled 35% also includes control participants who never used Copilot.
4. **"Six primary studies" (Q1):** r2's own table has five plus two proxies.
5. **Perry:** p = 0.019 is attached to the wrong comparison (it's symlink handling, not the 12% vs 29% secure rate).
6. **He et al.:** "P(is a revert)" is the chance a PR *is* a revert, not that it *gets* reverted; reverts 1.4× (model) are set against PRs 2.09× (raw) while the same model gives 1.8×. "Directly relevant to startups" is not in the source: one mid-sized B2B company.
7. **GitClear 2026c:** "9x churn" shown without the same users' "4–10x more durable code"; GitClear attributes the gap mainly to who adopts AI, while r2 uses it as evidence that AI raises output.
8. **Cui:** build-success effects are percent of control mean, not percentage points; the "pooled across three firms" figure covers two, with Accenture's SE.
9. **METR 2026a** is headlined "reversal of slowdown"; METR calls the new estimate "an unreliable signal".
10. **Chen & Stratton:** "20,315,197 git events" are calendar events; the 13.1% review-comment effect is "marginally insignificant" per the authors.

## Corrections to earlier verdicts

Recorded under "Notes on earlier claims" in `evidence.md`: C-002 (the METR arithmetic is cleaner than first stated), C-006 (the 3x is real, on METR's May 2026 survey page), C-008 (Peng's 35% pools in non-users), C-016 (the +42% traces to Cao & Bhatia v1), C-026 (Perry's p-value and funders).

## Flags (detail in `evidence.md` Part 6 and the part files)

- **Supports "about half fall into an unnoticed trap" too neatly:** no "half" figure anywhere in r2. Trap-side overreach: Demirer's "usage didn't follow" is aggregate, not linked to the same developers; the abandoned-repo rise is a platform trend; GitClear churn without its output context; Popescu without effect sizes. METR's 40-point line restates Becker, which risks double-counting. In the other direction, r2 files counter-evidence only as proxies (Kim, Kim & Koning revenue; Vella & Blincoe less coding time; Kraishan reverts at or below human rate).
- **"Strong" ratings on vendor ties or weak designs:** Demirer et al. (Microsoft data and co-author ties), Denisov-Blanch (observational moderator), Kim, Kim & Koning (information treatment, not a coding tool; revenue p<0.1). Heilman (Microsoft on Copilot) should be Weak; Popescu and GitClear should be Weak; Otis should be Weak.
- **Combining separate studies:** the Q1 "depends on codebase maturity" pattern; Cao & Bhatia v1+v3; Q3 pairing of Demirer and Kim, Kim & Koning; the Q2 table's unlike columns; Q5 bundling 13 studies as "ten"; He et al. model vs raw figures; Cui pooled-across-two-firms.
- **"Not found":** Q1 for founders; Q2 and Q3 again (checkers agree); Q4 has no study tracing post-merge bugs to specific changes (found by the check, not stated by r2).

## New primary sources

23 (listed in `evidence.md` Part 4). Runs in a row with no new primary sources: 0. More runs are still worth it.

## Gaps for the next runs

- Q6 (agents gaming checks, unfinished work, scope drift) is not covered at all; the dedicated prompt is in `reports/prompts.md`.
- No independent, large, causal study of AI-heavy small teams or founders on either side of the thesis.
- Post-merge defects traced to specific changes: none yet.
