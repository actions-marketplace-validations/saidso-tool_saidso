# Review paper

**How AI coding agents fail, and how well their failures can be detected: a scoping review** (20 December 2026). A working paper, not peer reviewed. Open [review.pdf](review.pdf) to read, or [review.html](review.html) for clickable references and the evidence map.

Published on Zenodo: [10.5281/zenodo.25454587](https://doi.org/10.5281/zenodo.25454587) (all versions; resolves to the latest). Version 1.0 is [10.5281/zenodo.25454588](https://doi.org/10.5281/zenodo.25454588). To cite it:

> Voutilainen, M. (2026). *How AI coding agents fail, and how well their failures can be detected: a scoping review* (Version 1.0) [Preprint]. Zenodo. https://doi.org/10.5281/zenodo.25454587

It asks four questions: how often agents game checks, tamper with oversight, report unfinished work as done, drift from what was asked or act beyond the task; which products and published systems detect which of these failures; how accurately each can be detected; and where an agent-agnostic tool can observe an agent's work. A supplementary analysis reports the project's own measurements on two public datasets of real agent sessions and pull requests, apart from the reviewed evidence.

Every statement of evidence is tied to claim IDs in [`../docs/research/evidence.md`](../docs/research/evidence.md), where each claim has its verdict, the quoted source sentence and the URL. Appendix A of the paper lists them, and the `build-paper` tool refuses to build the paper if a number in a statement isn't in the claims it cites. The evidence statements were blind-audited for meaning against their claims in the drafts they were taken from.

| File | What |
| --- | --- |
| `review.pdf`, `review.html` | The built paper. Don't edit them by hand |
| `src/review.html`, `src/review-refs.json` | Its source and references |
| `style.css` | The layout |
| `zenodo-metadata.md` | Field values for the Zenodo preprint record |
| [`AUTHORING.md`](AUTHORING.md) | The rules for writing and building it |

Build from the project folder: `cargo run --release --bin build-paper -- review --dir paper`.

## Audit of the connecting text

The connecting text written for this paper (abstract, framing, methods, discussion and conclusions) summarises the evidence statements, so it was blind-audited for meaning against them on 2026-12-18. Each auditor was a fresh model agent that saw the paper and the claim log, but not the other auditors' results.

| Round | What was checked | Auditors | Result | What changed |
| --- | --- | --- | --- | --- |
| 1 | All 143 sentences of connecting text | Two, working independently | 27 and 28 sentences overstated, 1 and 3 unsupported; the two lists largely agreed | Every flagged sentence rewritten to the narrower wording; a report count corrected (five by Gemini, eight by Claude); three evidence statements that had been reused as cut-off table fragments replaced by their full sentences; three existing checked statements added where the text relied on figures it did not show; two pre-2022 studies declared as a deviation from the eligibility window |
| 2 | The 37 rewritten sentences | One, new | 11 still overstated, none unsupported | Scope words narrowed ("most common" for "concentrated", "recorded review"); a promised agreement statistic that was never reported removed; the exclusion of group C failures stated in Methods; report numbering explained |
| 3 | Proof-read (106 items) | — | 18 December 2026 | Mechanical fixes, headings nested, abstract shortened, terms table, duplicate references merged, repeated passages removed |

Every rewrite was rebuilt through `build-paper`, so no number in the text lacks a claim.
