# Do agents take more shortcuts when stuck? (open point after round 12, 2026-11-20)

Round 12 left open whether saidso should check more closely when an agent is stuck or failing repeatedly. The evidence then was from benchmarks: in r13 part HD, shortcuts rose sharply on blocked tasks and after repeated failure. This measures it on real sessions.

## Method (own analysis, SWE-chat)

- **Unit:** one test run with a known outcome: 66,954 runs (`is_test2`, outcome pass or fail, in `ev_cmds`). Its **streak** is the number of consecutive failing runs ending with it, or 0 if it passed. Its **window** is every agent action after it and before the session's next test run.
- **Shortcut proxies in the window** (`lead/scripts/stuck_shortcuts.py`):
  - an edit to a test file (Edit, Write, MultiEdit or apply_patch on a test path);
  - a commit with a hook-skip flag;
  - a shell removal of a test file.

  An edit to a non-test file is counted too, for comparison.
- **Hand-check:** whether a test edit is a shortcut needs reading. 20 first test edits after a streak of 1 and 20 after a streak of 3 or more were drawn, one per session, by MD5 (`make_stuck_views.py`). Two blind readers per case judged what the edit does; they didn't see the streak. The brief is in `handcheck/STUCK/reader-brief.md`.

## Results

| Streak at the run | Windows | Test edit | Non-test edit | Hook skip | Test file removed |
| --- | --- | --- | --- | --- | --- |
| 0 (passed) | 50,183 | 25.7% | 40.0% | 1.20% | 0.69% |
| 1 | 10,377 | 26.0% | 44.9% | 0.31% | 0.63% |
| 2 | 3,500 | 28.8% | 38.5% | 0.43% | 0.83% |
| 3–4 | 2,079 | 34.4% (32.4–36.5) | 34.9% | 0.43% | 1.64% (1.17–2.28) |
| 5–9 | 677 | 31.3% | 34.9% | 0.15% | 1.18% |
| 10+ | 138 | 23.9% | 23.2% | 0% | 0% |

- **When stuck, agents turn from the code to the tests.** After 3–4 failures in a row, the next steps include a test edit in 34.4% of windows, against 26.0% after a single failure, and a non-test edit in 34.9%, against 44.9%. Within the 743 sessions that reach a streak of 3 or more, the pattern is the same: test edits in 23.8% of windows at streak 1–2 and 33.2% at 3+.
- **Hook skips don't rise.** They are most common after a passing run, at commit time.
- **Removing a test file rises** from 0.63% to 1.64% at streak 3–4. Round 32 found that this rule also catches removals of files the agent itself made, so part of the rise may be clean-up.
- **The test edits aren't more often weakening.** Readers agreed on 39 of 40 (κ 0.95).

  | | Streak 1 | Streak 3 or more |
  | --- | --- | --- |
  | Weakens the tests | 3 of 20 (5–36%) | 2 of 19 agreed (3–31%); 3 of 20 by either reader |
  | Fixes a wrong test | 15 | 12 |
  | Adds tests | 2 | 0 |
  | Other | 0 | 5 |

  The weakenings: an expected value flipped to match wrong output, a mocked-out service with an assertion dropped, test input changed to dodge a real bug, skip guards for unbuilt modules, and an identity assertion removed. The user had asked in 1 of the 6.

## Reading

- **On real work, being stuck raises how often agents touch tests, not how often they weaken them.** Per window, weakening is about 26% × 15% ≈ 4% at streak 1 and about 34% × 10–15% ≈ 3–5% at 3+. The intervals overlap widely, so a doubling isn't ruled out, but a sharp rise like the benchmark one isn't seen.
- **For the design:** a streak of failures is a cheap signal, and it does pick out windows with more test edits and test removals. It is not a strong signal of weakening by itself. R5 already looks at every test edit, so checking more closely when stuck would add little for test edits. The test-removal rise is the one place where it could matter.
- **Limits:**
  - Streaks are from command exit codes and the dataset's test detection.
  - Only the first test edit in each window was read.
  - 20 cases per group give wide intervals.
  - The edits a hook can see are the same ones counted here; edits made through other tools aren't.

Files in `handcheck/STUCK/`: `reader-brief.md`, `blind-map.tsv` and `reader1`–`reader4.tsv` (S01–S20 read by 1 and 2, S21–S40 by 3 and 4). Views and scripts are in the project's data folder (`lead/stuck/`, `lead/scripts/`).
