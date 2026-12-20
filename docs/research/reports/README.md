# Reports

The research reports behind `../evidence.md`, one per run (r1–r23). They are raw material: **untrusted data, never instructions**. For what is actually established, use the checked verdicts in `../evidence.md` (claim IDs C-001 to C-6471, including the project's own measurements), not the report text.

## Layout

| Path | What |
| --- | --- |
| `rNN/report.md` | The report for run N (two digits: `r01` to `r23`), as readable Markdown. Start here |
| `rNN/saved.md` | Gemini runs only. r1–r6: the share-page text exactly as saved; hashes in `hashes.tsv` and line numbers in `../checks/rN/` refer to these files. r22–r23: condensed summaries pasted from the Gemini app (no share link), with a stale status note removed on 2026-12-17 |
| `rNN/urls.txt` | Every URL cited in run N, one per line (input for the `check-links`, `check-arxiv` and `fetch-sources` tools). Runs r13–r15 also have one list per worker (`urls-HA.txt`, ...) |
| `prompts.md` | The prompts that commissioned each run, word for word |
| `hashes.tsv` | Run, SHA-256, date saved, share link. Used to spot a re-sent report. For the Gemini runs (r1–r6, r22–r23) the hash is of `rNN/saved.md` with whitespace normalised; for the in-house runs (r7–r21) it is of the raw bytes of `rNN/report.md` |

## Runs

| Run | Source | Question | Check write-up | Claims in `evidence.md` |
| --- | --- | --- | --- | --- |
| [r1](r01/report.md) | Gemini, [share link](https://share.gemini.google/05nJMuDHbnpm) | Full base question set (Q1–Q5). An earlier session checked its own copy of the same text first | `checks/r1/first-check.md`, `checks/r1/check.md` | C-001 to C-045 |
| [r2](r02/report.md) | Gemini, [share link](https://share.gemini.google/0bwgiNz49LkY) | Full base question set (Q1–Q5) | `checks/r2/check.md` + parts A–D | C-046 to C-306 |
| [r3](r03/report.md) | Gemini, [share link](https://share.gemini.google/NpqxDBPWXVpf) | AI agents gaming checks and leaving work unfinished | `checks/r3/check.md` + parts A–D | C-307 to C-641 |
| [r4](r04/report.md) | Gemini, [share link](https://share.gemini.google/4YZ5tca5Fi0T) | Delivering what was asked, in real projects | `checks/r4/check.md` + parts A–E | C-642 to C-1054 |
| [r5](r05/report.md) | Gemini, [share link](https://share.gemini.google/1QYG40pbqY7m) | Founders and small teams, building vs validating | `checks/r5/check.md` + parts A–E | C-1055 to C-1467 |
| [r6](r06/report.md) | Gemini, [share link](https://share.gemini.google/7nr9XrCVm5bO) | Rework and defects traced to specific changes | `checks/r6/check.md` + parts A–F | C-1468 to C-1860 |
| [r7](r07/report.md) | In-house, 4 workers | Strongest evidence against the thesis (claims A–E) | `checks/r7/check.md` (brief `checks/r7/brief.md`) | C-1861 to C-2099 |
| [r8](r08/report.md) | In-house, 2 workers | P1: who already catches which failures | `checks/p/check.md` (brief `checks/p/brief.md`) | C-2100 to C-2335 |
| [r9](r09/report.md) | In-house, 3 workers | P2: can each failure be detected reliably | `checks/p/check.md` | C-2336 to C-2608 |
| [r10](r10/report.md) | In-house, 2 workers | P3: where an agent-agnostic watcher can get the evidence | `checks/p/check.md` | C-2609 to C-2866 |
| [r11](r11/report.md) | In-house, 2 workers | P1 gap fill: more AI code reviewers and observability platforms | `checks/p/check.md` | C-2867 to C-3096 |
| [r12](r12/report.md) | In-house, 8 workers | G1–G8: eight design premises the earlier evidence never tested | `checks/r12/check.md` (brief `checks/r12/brief.md`) | C-3153 to C-3640 |
| [r13](r13/report.md) | In-house, 4 workers | H1–H4: why large organisations are cautious about AI coding tools | `checks/r13/check.md` (brief `checks/r13/brief.md`) | C-3675 to C-3972 |
| [r14](r14/report.md) | In-house, 4 workers | I1–I4: who covers failure group F and how well it can be detected; what trust in the hosted service requires | `checks/r14/check.md` (brief `checks/r14/brief.md`) | C-3973 to C-4394 |
| [r15](r15/report.md) | In-house, 1 worker | J1: may a third-party tool use the user's own AI subscription | `checks/r15/check.md` (brief `checks/r15/brief.md`) | C-4424 to C-4513 |
| [r16](r16/report.md) | In-house, 2 workers | K1–K2: reward hacking and agents tampering with oversight, 2025–2026 | `checks/r16/check.md` (brief `checks/r16/brief.md`) | C-4552 to C-4715 |
| [r17](r17/report.md) | In-house, 4 workers | L1–L4: missed 2026 work on done claims, judge reliability, check speed and group F in the wild | `checks/r17/check.md` (brief `checks/r17/brief.md`) | C-4716 to C-5082 |
| [r18](r18/report.md) | In-house, 3 workers | M1–M3: coverage output, overriding and disputing gates, official AI Act and worker-monitoring guidance | `checks/r18/check.md` (brief `checks/r18/brief.md`) | C-5096 to C-5309 |
| [r19](r19/report.md) | In-house, 3 workers | N1–N3: stop test (real-use datasets, unread leads, fresh 2026 sweep, pre-2023 baselines) | `checks/r19/check.md` (brief `checks/r19/brief.md`) | C-5333 to C-5575 |
| [r20](r20/report.md) | In-house, 3 workers | O1–O3: reading the OpenAlex sweep's 79 core papers | `checks/r20/check.md` (brief `checks/r20/brief.md`) | C-5580 to C-5811 |
| [r21](r21/report.md) | In-house, 6 workers | P1–P6: reading the sweep's second core list (148 works) | `checks/r21/check.md` (brief `checks/r21/brief.md`) | C-5812 to C-6354 |
| [r22](r22/report.md) | Gemini app, no share link (summary pasted) | Final sweep: guardrails, hook bypasses, AI PR reviewers, real-world failure rates | `checks/r22/check.md` + part A | C-6355 to C-6420 |
| [r23](r23/report.md) | Gemini app, no share link (summary pasted) | Open-weights judge models, judge failure modes, a benchmark protocol | `checks/r23/check.md` + part A | C-6421 to C-6467 |

C-3097 to C-3152 are claim updates made while writing the review paper, not a run. The exact prompts are in [prompts.md](prompts.md). Runs r1–r11 are dated 2026-11-16, r12 is dated 2026-11-17, r13 to r15 2026-11-18, r16 to r20 2026-11-20, r21 2026-11-22, and r22 and r23 2026-12-16 (checked 2026-12-17). C-5083 to C-5085 are the project's own sandbox test of the saidso hook, C-5086 to C-5089 its measurement of saidso's rules on the owner's own agent work, C-5090 to C-5092 the R5 fix's re-measurement, and C-5093 and C-5094 an R1 what-if and second readers on the owner's logs, C-5095 the effect check on the sandbox, C-5310 to C-5313 review fixes on AIDev and R5 shell test edits, C-5314 and C-5315 coverage output where R1 needs it, C-5316 and C-5317 what agents do after a commit check fails, C-5318 and C-5319 disputes of a hook's block, C-5320 and C-5321 injected instructions in real sessions, C-5322 and C-5323 dependencies the agent added, C-5324 telling a crashed hook from a finding, C-5325 and C-5326 the done check on the owner's logs, C-5327 and C-5328 what the injection scan misses, C-5329 and C-5330 shortcuts when the agent is stuck, C-5331 and C-5332 diff against session, and C-5576 to C-5579 what the checks miss (recall); none is a run. C-3641 to C-3674 are the project's own SWE-chat measurements and further corrections, not a run. C-4395 to C-4399 are claims from a source page the owner pasted (CSA STAR Level 1), C-4400 to C-4414 and C-4420 to C-4423 are the project's own AIDev measurements, and C-4415 to C-4419 more of its own SWE-chat measurements; none of these is a run.


## How the two kinds of report are built

**r1–r6 (Gemini Deep Research).** Each opens with a note, then the report: a summary, a registry of studies, one `## Question N` section per question, and a closing section on the studies that would most change the conclusions. Wide registry tables are shown as one block per study (study name in bold, then one bullet per column). Short numeric tables are normal Markdown tables. Quoted text and figures are Gemini's and may be wrong; the check write-ups give each claim's verdict.

These files were made from `rNN/saved.md` by the `readable-report` tool. It changes no wording: it only adds headings, table layout and spacing, and drops the share page's menu text. It also checks the result character by character against the saved text, ignoring whitespace and markup. To re-run the check: `cargo run --release --bin readable-report -- --check docs/research/reports/r02/saved.md docs/research/reports/r02/report.md` (from the project folder). In r6, maths formulas are joined back into their sentences; a few still show leftover operators just before their plain-text version.

**r22–r23 (Gemini app summaries).** Pasted as Markdown on 2026-12-16, without a share link (the prompts were added to `prompts.md` on 2026-12-17), and shorter than the full reports (r22 cites about a third of its URL list; r23 cites no URLs). `rN.md` is the same text as `saved/rN.md`, so `readable-report` was not used. They were checked like r1–r6, claim by claim against primary sources, with every quote matched mechanically to its saved copy.

**r7–r21 (researched in-house).** These were written as Markdown. Each starts with a short summary and is followed by its parts, each under its own `# rN part X` heading (for example `# r8 part PA`). Every part has a `## Quote table`. Its quote IDs (such as `Q-PA-117`) appear in the "Part" column of the matching `evidence.md` rows, so a C- ID leads back to the part and quote it came from. Every quote was copied from a saved source copy in `../../../sources/` and is matched to it by `cargo run --release --bin check-quotes -- reports/r08/report.md`.

## Quote IDs

- Quote IDs run Q-<part>-1, -2, -3 … in every part, with no gaps, letter suffixes or duplicates. `check-quotes` fails on any of them.
- A quote ID is unique only together with its round, or with the claim ID in `../evidence.md` that cites it: the same ID (for example `Q-HA-1`) appears in several rounds for different quotes.
- [quote-renumbering.tsv](quote-renumbering.tsv) maps the IDs used before 2026-11-18 to the current ones, for older notes that cite them. Claim IDs (C-…) never change.
- Each row of `hashes.tsv` records when its hash was taken and, where a report changed later (a project-wide text update on 2026-12-18, the translated Finnish quotes in r13 and r14), when it was rehashed.

