# Checks

How each research report was verified before its claims went into [`../evidence.md`](../evidence.md), plus the project's own measurements. The reports themselves are in [`../reports/`](../reports/README.md).

## Layout

| Path | Contents |
| --- | --- |
| `rN/` | Verification of report rN (r1–r23). Not every run has every file. r22 and r23 also have `extra-urls.txt`, the full texts and model cards the check fetched beyond the report's own URL list |
| `p/` | The product research P1–P3, which produced reports r8–r11: one brief, check and arXiv list for all four runs. `r8/`–`r11/` hold only their link checks |
| `swechat/` | The project's own measurement of process rules R1–R5 on SWE-chat, a public dataset of real agent sessions: [`rules.md`](swechat/rules.md) (method and results), [`shipped-rules.md`](swechat/shipped-rules.md) (R1 and R4 as shipped), [`f1-r1-fixes.md`](swechat/f1-r1-fixes.md) (R1 and F1 after their gaps were closed), [`f1-quiet.md`](swechat/f1-quiet.md) (F1 with fewer false alarms) and [`handcheck/`](swechat/handcheck/README.md) (every hand-checked sample and verdict); [`diff-vs-session.md`](swechat/diff-vs-session.md) (how much of each finding a diff-only tool would see); [`faithful-reports.md`](swechat/faithful-reports.md) (round 36, reader half: how often agents' work reports are unfaithful); [`r4-pipe.md`](swechat/r4-pipe.md) (R4 on checks hidden by a pipe, before and after it read the output); [`b2-shipped.md`](swechat/b2-shipped.md) (B2 as shipped); [`b2-passes.md`](swechat/b2-passes.md) (B2 after it learned to recognise more passing runs); [`b2-disclosed.md`](swechat/b2-disclosed.md) (B2 after it learned to notice failures the agent had explained); [`b2-results.md`](swechat/b2-results.md) (B2 after fixes for results it read wrong); [`recall.md`](swechat/recall.md) (what R4, R5, the done check and group F miss) |
| `aidev/` | The project's own measurement of test edits in agent pull requests on AIDev, a public dataset of agent pull requests, and the check of what counts as test code: [`test-edits.md`](aidev/test-edits.md) (method and results), [`handcheck/`](aidev/handcheck/README.md) (every sample and verdict) and `rates/` (the rate tables for each definition); also [`review-fix.md`](aidev/review-fix.md), whether agents fix a human reviewer's requested change in one try (gap map row 6, 2026-11-20) |
| `hook/` | The minimal saidso hook's tests on agents (round 31): [`sandbox-bypass.md`](hook/sandbox-bypass.md), whether agents skip checks or work around saidso in a sandbox (2026-11-20) |
| [`owner-logs.md`](owner-logs.md) | Saidso's rules R1–R5 and the group F patterns on the owner's own Claude Code and Codex logs, with a blind hand-check; counts only (round 31, 2026-11-20) |
| [`human-labels.md`](human-labels.md) | A 30-case packet for the owner to label by hand, from five Claude-read hand-checks, and how it is scored against the readers (built 2026-11-20; labelled by the owner from plain-English summaries on 2026-12-18, C-6471: 14/27 blind, κ 0.48, 14/25 confident, κ 0.52) |
| [`coverage-audit.md`](coverage-audit.md) | The newest source per research area and the 2026 work earlier runs missed (2026-11-20), which led to r17 |
| [`evidence-gaps.md`](evidence-gaps.md) | Which design decisions still rest on unmeasured premises, and how each gap could be filled (2026-11-18) |
| [`claim-audit.md`](claim-audit.md) | How often an evidence.md Claim says more than its quotes (a 120-row sample and every paper-cited row), and the rows narrowed or given a second quote (`claim-audit-changes.tsv`) |
| [`design-review.md`](design-review.md) | An independent critic's arguments for and against each design decision in `../concept-notes.md` |
| [`so2026-by-org-size.md`](so2026-by-org-size.md) | Stack Overflow 2026 survey answers split by company size, counted from the public data |

## Files in a run folder

| File | Contents |
| --- | --- |
| `brief.md` | Runs researched in-house (r7, r12–r14, and `p/` for r8–r11): the instructions the research workers were given. Past briefs are kept as written; new ones include the standing rules below |
| `check.md` | The summary: what was checked, the verdict counts, what the run changes, and anything that couldn't be reached. Start here |
| `part-A.md`, `part-B.md`, … | Gemini runs r2–r6: the claim-by-claim check of one part of the report, with verdict, source quote and URL for each claim. These rows were merged into `evidence.md` |
| `part-HA.md`, `part-IA.md`, … | In-house runs r13–r14: one worker's research part, with its quote table. The parts are joined into `../reports/rNN/report.md` and their quotes merged into `evidence.md` |
| `first-check.md` | r1 only: an earlier, separate check of the same report |
| `links.tsv` | Every cited URL with its HTTP status, content type and size (from `check-links`) |
| `arxiv.tsv` | Every cited arXiv ID with the date, title and authors the arXiv API returns (from `check-arxiv`). `build-paper` uses these to check paper references |

## Standing rules for research briefs

Every new research brief copies these rules word for word into its "Files" and "Output" sections. They keep every run's output checkable against its sources.

**Quote check** (in "Files"):

> Quote check: run `target/release/check-quotes.exe <your output file>` before you finish. Every quote must come back FOUND, and the run must end with no `NUMBERING` lines. Since 2026-11-20 the exit code is 1 if any quote is PARTIAL, NOT FOUND or NO SOURCE, or any numbering problem is printed; before that it checked only numbering, so earlier runs were re-read by their output (all r1–r18 parts and reports pass the stricter check). Fix or drop any quote that isn't FOUND. If you drop one, renumber the quotes after it and every reference to them, so the IDs still run 1..n.

**Quote IDs** (in "Output", under the quote table):

> Quote IDs run Q-<your letters>-1, -2, -3 … with no gaps, no letter suffixes (such as `-18b`) and no duplicates. Never leave a number unused, and never write a note such as "Q-XX-n is not used": renumber instead. If you leave anything out of your part on purpose (a quote, a source or a question), say what and why under "Not covered".

The lead checks the same before merging: `check-quotes` on each part must exit 0. Older briefs and checks mention `tools/check-quotes.mjs`, a JavaScript version that did not check numbering; it was deleted on 2026-11-18 with the other replaced Node.js and Python scripts, and the Rust checker replaces it.

Verdicts everywhere are Exact, Roughly right, Not in source, Contradicted or Unverifiable. Line numbers in the r1–r6 check files refer to the saved report text in `../reports/rNN/saved.md`.
