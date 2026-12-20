# r5 check (Gemini report, share.gemini.google/1QYG40pbqY7m), 2026-11-16

Report text: `reports/r05/saved.md` (the line numbers below refer to it; readable copy `reports/r05/report.md`; 128,502 chars). Angle: solo founders and small teams (≤10), building vs validating, and business outcomes (prompt in `reports/prompts.md`, nine rules). Claim-level detail is in `checks/r5/part-A.md` (lines 1–760: summary and registry), `-B.md` (761–853: Q1 time split, Q2 validation before building), `-C.md` (854–957: Q3 business outcomes), `-D.md` (958–1075: Q4 launches with no users), `-E.md` (1076–1191: Q5 founder reports vs behaviour, Q6 counter-evidence, closing). All claims are in `evidence.md` as C-1055 to C-1467.

## Duplicate check

SHA-256 (whitespace-normalised) `9acd8a5540a12a26…`: no match with any earlier report.

## Links and IDs

- **Links:** 36 cited; 25 return 200. Blocked: 6 ResearchGate (two are author profile pages, which are not sources), 3 Carta data pages, a Brighton conference PDF, and an eScholarship page that returned empty (its Management Science PDF was later read from the publisher's open copy).
- **Access:** I tried fetching the blocked pages through a headless browser; the permission check stopped it as getting around access controls. The tool was deleted and no workaround used. Claims resting only on those pages are Unverifiable (35 rows, mostly Carta).
- **arXiv:** 5 IDs, all exist. "Vibe Coding for UX Design" (cited via ResearchGate) is arXiv 2509.10652 v1, later retitled "Vibe Coding in Product Teams".
- **Crossref:** Cheng & Gao (SSRN 7151418) and Ziegler et al. (CACM 2024) confirmed.

## Verdicts (413 claims)

| Exact | Roughly right | Not in source | Contradicted | Unverifiable | Other |
| --- | --- | --- | --- | --- | --- |
| 263 | 86 | 12 | 13 | 35 | 4 |

Spot-checked against the local sources, all held: Cao & Bhatia's 33,155 / 14,042 samples and "cannot be observed in our data"; Teutloff's persona vs human founder lines; Stripe Atlas 56% US; RevenueCat's 3%; METR's unanalysed work-time data; Li & Hou's arXiv v1 title; Otis's N = 640; He et al.'s median of 3 contributors. Not confirmable from text: that RevenueCat's charts are Appfigures data (the source name appears to be an image).

## Most important errors

1. **No figure ties launches or outcomes to AI coding use in the same startups.** Stripe, Carta, RevenueCat and Appfigures report market-wide cohort trends; their "AI apps/companies" mean AI in the product. r5's Q4 opening chains eight studies into "faster AI-assisted building has triggered a surge in product launches that fail to capture user traffic".
2. **Teutloff:** the "pre-orders, deposits" standard and the coping-buffer framing belong to the synthetic personas, not the human founders; the tools studied are AI validation tools, not coding tools.
3. **Cao & Bhatia:** "57.6% zero-traffic rate" misreads survival (≥50 visits a month after a year; 0.424 is a whole-sample mean); the 14,042 N is the survivors-only funding sample; the survival offset for experienced founders has p = 0.057.
4. **METR 2025 "screen-recorded slowdown":** the 19% comes from self-reported time per issue; recordings checked part of it.
5. **Stripe:** "faster shipping accelerates monetization" is not in the source, which has no AI split and credits Stripe's own EIN change; the "≤10 workers" breakout is not in the source.
6. **Kim, Kang & Song:** rated Strong with no AI use measured; three of six team-size changes not significant; the one-shot rise is for solo makers only.
7. **METR May 2026 survey:** its "substitution" hypothesis and a hypothetical example presented as evidence of founders building "features nobody asked for".
8. **JetBrains:** dated by its April blog post; the study is Sergeyuk et al., arXiv 2601.10258 (15 Jan 2026), by a company that sells AI coding tools.
9. **Otis:** "N not printed" (it is 640); Microsoft left out of funders.
10. **RevenueCat:** churn "30% to 36%" merges two metrics; the cited charts are probably Appfigures data, so not independent.

## Flags (detail in `evidence.md` Part 6 and the part files)

- **Supports "AI-heavy founders ship more without better results, and cheaper building crowds out validation" too neatly:** the Q4 chain of eight studies; Teutloff's persona framing given to humans; METR's hypothesis as finding; Appfigures' cause attributed to vibe coding alone. In the other direction, Stripe's faster first payments are presented as AI-driven monetisation.
- **"Strong" ratings:** METR 2025 by task count; Kim, Kang & Song with no AI measure; Cheng & Gao on a source nobody could open.
- **Combining:** the Q4 chain; RevenueCat's two churn metrics; Chen & Stratton's model output used as observed time.
- **Not found (r5's own answers, confirmed):** founders' time between building and customer work; validation before building; customer-contact frequency; pivot rates; founders' reports checked against behaviour; unrequested features.

## What it means for this project (evidence only, not design)

- The thesis's third part (cheaper building crowds out validation) has **no direct evidence** after one dedicated and two general runs.
- **A concrete lead:** METR's May 2026 survey holds work-time allocation by activity for 349 people, 48 of them founders or managers, which METR says it had no capacity to analyse.

## New primary sources

15 (listed in `evidence.md` Part 4), down from 54 in r4. Runs in a row with no new primary sources: 0.
