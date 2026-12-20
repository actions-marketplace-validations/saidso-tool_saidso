# r7 check (counter-evidence run, researched in-house), 2026-11-16

Gemini Argon could not complete the "strongest evidence against the thesis" prompt (`reports/prompts.md`), so four workers researched it here under the same rules (`checks/r7/brief.md`). One rule was added: every quote had to be copied from a saved text copy in `sources/`. Report: `reports/r07/report.md` (179,336 chars; the Question 7 summary table, then parts A–D). The quotes are in `evidence.md` as C-1861 to C-2099.

| Part | Claim and questions | Quotes | URLs fetched |
| --- | --- | --- | --- |
| A | A (misjudged productivity); Q1, Q6 for METR 2025 and Peng 2023, Q7 | 54 | 22 |
| B | B and C (business results; validation crowded out); Q2, Q3, Q6 for Faros, Q7 | 54 | 22 |
| C | D (post-merge rework and defects); Q4, Q6 for GitClear, Uplevel, Kraishan, Takerngsaksiri, Xia & Miller, Q7 | 62 | 26 |
| D | E (over-building, unfinished work, gamed checks unnoticed); Q5, Q7 | 69 | 28 |

## Duplicate check

SHA-256 (whitespace-normalised) `61514ab90eb9bb05…`: no match.

## What was checked

- **Quotes:** `tools/check-quotes.mjs` matched all 239 quotes to their cited local copies (after normalising whitespace, hyphenation and punctuation). An ellipsis inside a quote is checked piece by piece. In part D's two-column PDFs an ellipsis can mark a column break rather than omitted words; the part says so.
- **Links:** 96 URLs; 91 return 200. The other 5 were not fetched by any workaround: ACM ×2 and SSRN ×2 (403), and one forum mirror (522; the original EA Forum post was used instead).
- **arXiv:** 49 IDs, all exist (`checks/r7/arxiv.tsv`). One title difference: Fang et al. 2510.12049 is cited by its v1 title ("…Firm Productivity…"); later versions say "…Sales Productivity…". The local v1 copy confirms the v1 title.
- **Hand-checked against the sources, all held:**
  - Dear Diary's table columns (DiD −89.9, p 0.5, power 0.06);
  - Pereira et al. is the ICSE-SEIP 2025 Globo paper (23% JIRA cycle-time cut);
  - METR's forecast-vs-actual r = 0.64;
  - Peng's 35% vs 55.8%;
  - Kim, Kim & Koning's external-task coefficient 0.076 (SE 0.636), control mean 8.739, and pivoting coefficient;
  - Faros 2026's −11.7% deployments;
  - Rahman v2's HR 0.83 [0.75, 0.93] and unweighted 0.91 [0.69, 1.20], and v2's date (12 Nov 2026);
  - Repowise's 0.57 / 0.79 [0.68, 1.01];
  - Duma's 30.12% vs 30.83% and 84.0%;
  - Gao's 79.0%;
  - Milanese's 4.8% vs 0.9%;
  - OpenAI's definition of "Common" as under 1% of traffic.
- **Not independently re-checked:** the workers' strength ratings and framings beyond the points above. These are their judgements; the flags below note where I disagree or where they're borderline.

## Question 7: strongest counter-evidence per claim

| Claim | Strongest counter-evidence | Weakest point |
| --- | --- | --- |
| A | Peng 2023: 35% estimated vs 55.8% measured (underestimate); runner-up Pereira et al. (perception matches a 23% cycle-time cut) | Peng is not same-person and is vendor-run; Pereira has no control. The claim itself rests on METR 2025 alone (16 developers) |
| B | Kim, Kim & Koning RCT (515 startups, median team 4): 18% more likely to win paying customers | AI-use information, not AI coding; self-reported; revenue p < 0.1. AI-coding studies with delivery outcomes still support B |
| C | Same RCT: building +22%, customer and investor tasks unchanged, pivoting unchanged | Accelerator equalised customer access; tasks not hours; no printed interval |
| D | Rahman v2: agent lines modified later than human lines within repositories, HR 0.83 | Any modification, not defects; unweighted result doesn't rule out more rework |
| E | Duma et al.: human review participation 30.12% (agent) vs 30.83% (human), same repositories | Review presence, not detection; 84.0% of agent PRs in popular repos have no recorded human review |

## Flags (detail in `evidence.md` Part 6 and the part files)

- **Counter-evidence too neat:**
  - Kim, Kim & Koning against claim C, despite equalised customer access.
  - Rahman v2's result holds only with each PR weighted equally.
  - Duma's "parity" counts "lgtm" and commands to the agent.
  - Faros's "reversal" compares different cohorts and methods.
- **Supports the thesis too neatly:** Gao's 79.0% applies to developer-opened agent PRs only.
- **"Strong" ratings:**
  - Kim, Kim & Koning: not AI coding.
  - Rahman v2: observational, and its classifier is unvalidated.
  - Fang et al.: AI in the product, not AI coding.
  - Vendor-run studies on both sides: OpenAI, Anthropic, Microsoft and Atlassian studied their own tools; Repowise, Jellyfish and Faros sell analytics.
- **Combining:**
  - About ten studies share the AIDev dataset, and Gao and Duma draw opposite pictures from it.
  - Jellyfish's blog and Chen & Stratton use the same data but get opposite epic trends.
- **Not found:**
  - Founders' estimates against measured output.
  - A re-measurement of METR's perception gap.
  - A/B-test volume or pivot speed tied to AI coding.
  - A defect study controlling size, task and repository together.
  - Detection rates by review, CI, specs or bots for these behaviours.
  - Peer-reviewed replications of METR 2025, Peng, Uplevel or Faros.

## Corrections to earlier entries

- **C-012:** the Faros −11.7% figure is in the full 2026 PDF, measured on about 10% of the dataset. It was missing only from the blog page checked earlier.
- **Rahman et al.:** v2 (12 Nov 2026) supersedes the v1 figures in C-650, C-651, C-696 and C-1043.

## What it means for this project (evidence only, not design)

- **Claim A** is narrower than stated: the evidence is about misjudging the AI effect, not misjudging work in general, and it rests on one 16-person study.
- **Claims B and C:**
  - The best counter-evidence is about AI use across a startup, not AI coding.
  - The one direct measure of crowd-out finds none, in a setting that damps it.
  - Both claims remain unproven either way for AI coding specifically.
- **Claim D** is a small, measure-dependent gap, not an established effect.
- **Claim E:** "commonly" is not supported on real work. "Doesn't notice" is better supported. No study measures how often existing practices catch these behaviours before merge; this is the clearest open gap.

## New primary sources and whether more runs are worth it

37 new sources are listed in `evidence.md` Part 4: 3 blog reanalyses, 5 company posts, 2 abstract-only conference items, and the rest papers and lab reports. The "no new primary sources" counter stays at 0, so the stopping rule (two or three empty runs in a row) is not met.

Still, the last three runs (r5–r7) each targeted a gap directly. Each produced new sources from neighbouring literatures (AIDev mining, linking methods, review bots), but none produced a new independent study that settles B, C or the detection question. The gaps now stand as "not found after targeted searches", not "not yet searched". **My judgement: another research run is unlikely to change the conclusions above.** Closing the evidence phase is a reasonable call; it's yours to make.
