# Claim-row meaning audit of evidence.md (2026-11-20)

The papers rest on the Claim column of `../evidence.md`. C-5316 showed that a Claim can say more than its quote. This audit measures how often that happens and fixes the rows it finds. No quote was edited. Fixes either narrow the Claim, or append a second quote from the same saved source or write-up.

## Method (fixed before any reader verdict)

- **Population:** claim rows with the standard 8 cells whose verdict asserts support: Exact, bold or not, or Own measurement.
  - Rows whose verdict already records a gap (Roughly, Contradicted, Unverifiable, Not ...) are left out, since their gap is on record.
  - 1,999 rows from r1–r9, 2,531 from r10–r18, and 114 own measurements.
- **Sample:** 40 rows per stratum by the MD5 of `claimaudit-2026-11-20` and the claim ID, mixed and renamed `A001` to `A120`.
  - Each case shows only the Study, Claim and Source quote cells, not the verdict.
  - Two blind Claude readers per block of 20 answered `yes`, `partly` or `no`, with the smallest fix for partly and no. The brief is in the local data folder.
- **Sorting the flags:** each row flagged by at least one reader was sorted by an agent with the saved source or write-up, and then read by hand:
  - **(a)** the claim says more than the source: narrow the Claim;
  - **(b)** the detail is in the source but not in the quote: append a quote that carries it. Every added quote was checked with `check-quotes`, or for write-ups by matching the text, and all are found.
  - Where the detail is only in the original checker's verdict note, the row counts as (a) and is narrowed.
- **Paper-cited rows:** after the sample, every other row cited in `papers/src/*.html` (the `c="..."` attributes) with the same verdicts was read for (a) only. That is 1,470 rows, one reader per batch of 60. Each flag got a second reader with the saved source, as above.
  - That reader was told not to flag a number, name or date the quotes don't show, since the original checker confirmed those against the source.
  - The 79 cited rows with other verdicts were not read.

## Results: the sample

Readers agreed on 112 of 120 (93%), κ 0.87.

| Stratum | Flagged by both readers | Flagged by at least one | **(a) Claim says more than the source** | (b) Detail in the source, not in the quote |
|---|---|---|---|---|
| r1–r9 | 17 of 40 | 18 | **5 of 40 (12%, 5–26%)** | 13 |
| r10–r18, in-house | 5 of 40 | 7 | **3 of 40 (8%, 3–20%)** | 4 |
| Own measurements | 21 of 40 | 25 | **4 of 40 (10%, 4–23%)** | 21 |
| All | 43 of 120 | 50 | **12 of 120 (10%, 6–17%)** | 38 (32%) |

- **About 1 claim in 10 says more than its source, in every stratum.** The kinds:
  - a hedge turned into a fact ("suggests struggle more" became "miss own errors");
  - one of two reasons stated as the only one;
  - a dropped condition (the 1% audit budget);
  - a subset stated as the whole (Responses API traffic as all traffic);
  - a sample read as a rate over all matches;
  - "may explain" stated as the cause;
  - a "perhaps" dropped;
  - a quoted phrase that isn't in the source;
  - two figures that appear only in the checker's note.
- **A third of claims carry a true detail their quote doesn't show.** This is most common in own measurements (21 of 40), where the quotes were chosen as a minimum and the claim summarised the write-up. These now carry a second quote.

## Results: paper-cited rows

- **First pass:** one reader per 60 rows flagged 89 of 1,470 cited rows (6.1%, 4.9–7.4%) as saying something stronger than their quotes.
- **Second pass:** a reader with the saved source confirmed 77 as (a) (5.2%, 4.2–6.5%) and found 12 to be (b). None was cleared. The 77 narrowings were read by hand before they were applied.
- **The kinds:**
  - a dropped hedge ("likely", "about", "can", "tend to", "may occasionally");
  - a dropped condition ("by default", "at a 1% budget", "for the ~10% subset that instruments it", "with hacking rates of at least 1%");
  - a subset or a single model stated as the whole;
  - "no significant difference" stated as "no difference";
  - a belief or concern stated as a finding;
  - a per-task reading of an average.
- **Lower than the sample, for two reasons.**
  - This pass left out the detail-type flags.
  - One reader per row misses some that two would catch: in the sample, 7 of 50 flagged rows were flagged by only one of two readers.
  - So 5% is a floor for the cited rows, against 10% in the sample.

## Changes

- **Rows changed:**
  - **Sample:** 50 rows. 12 were narrowed (7 of them also with an added quote) and 38 got an added quote.
  - **Cited pass:** 89 rows. 77 were narrowed (31 also with an added quote) and 12 got an added quote.
- **Every change checked:**
  - No quote was edited: each changed line's quote cell only grew, and every cell count is unchanged.
  - Every added quote is found in its saved source by `check-quotes`, or for write-ups by matching the text.
- **The list:** `claim-audit-changes.tsv`, beside this file, holds every changed row with its pass, kind, old Claim, new Claim and added quotes.
- **Paper statements to re-check:** 80 of the narrowed rows are cited in the papers (3 from the sample, 77 from the cited pass). 28 rows that only got an added quote are cited too, but those need no paper change.

## Limits

- Readers and the sorting agents are Claude models, and the (a)/(b) line takes judgement. A narrowing is a reading of the source, not a second check of it.
- Rows with other verdicts (79 cited, and all such rows elsewhere) were not read.
- The cited pass reads strength only, not missing details. Its rate isn't comparable to the sample's flag rate.
