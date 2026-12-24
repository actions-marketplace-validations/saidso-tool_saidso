# B2 after it learned to recognise more passing runs (2026-12-24)

[`b2-shipped.md`](b2-shipped.md) found that most B2 reports were wrong because a later test run had passed and saidso hadn't recognised it. This is the same measurement after the fix for that (`8ecc6ee`). The next change is in [`b2-disclosed.md`](b2-disclosed.md).

**In short:** B2 reports 44% less often, and no useful report that we read was lost. What is left is still mostly false alarms, now for another reason: the agent had already told the user about the failure.

## What changed

- Terminal colour codes are removed before a summary is read.
- When a pipe hides the exit code, a test run counts as passed if R4's reading of the output shows a pass. That adds Jest with skipped tests, Minitest and Node's test runner, among others.
- These no longer count as failed tests: pytest's coverage threshold line, a check that never started (missing command or script), and `gradlew ... -x test`.
- Go's `FAIL` on a line of its own now always counts as a failure.

## Method

- Same data, replay and criteria as in `b2-shipped.md`.
- **Samples:** the fix was made after reading the 40 reports sampled there, so their sessions are left out here. One report was drawn from every other session that still has one (24, seed 73), and one from every other session where a report is gone (17, seed 74). A dropped report is `lost` if it met the criteria for `useful`.
- **One correction during the measurement:** the first replay showed that the new code missed Go's bare `FAIL` line, which two changed R1 reports gave away. That was fixed, everything was replayed, and the samples were drawn again with the same seeds. The samples of the first replay had been read by then. No other rule was changed after reading.
- **Reader:** the same Claude reader who wrote the fix.

## Results

| | Before (`b529a8d`) | After (`8ecc6ee`) |
| --- | --- | --- |
| B2 reports | 121 in 78 sessions | **68 in 46 sessions** (56 gone, 3 new) |
| R1 reports | 10,090 | 10,071 (36 gone, 17 new) |
| R1-UI reports | 1,216 | 1,213 (7 gone, 4 new) |
| R5 reports | 3,510 | 3,510 |

| Sample | Result |
| --- | --- |
| 24 remaining reports, sessions not read before | **0 useful (0–14%)**, 23 false alarms, 1 unclear |
| 17 dropped reports, sessions not read before | **0 lost (0–18%)** |
| The 40 reports read earlier | 21 still fire, both useful ones among them; the 19 that are gone were 18 false alarms and 1 unclear |

**Why the 23 were false alarms**

| Reason | Cases |
| --- | --- |
| The failure was already known to the user, or the reply gives it | 15 |
| No test had failed: log lines, an upload, a coverage threshold that only shows in the exit code | 7 |
| A later run passed, and saidso didn't recognise it (a subagent's run) | 1 |

- **R1** changed as expected in the cases looked at: a coloured Vitest pass now counts as a check, and a coloured failure or a missing script no longer does.
- **The 3 new B2 reports** are false alarms: failures that are now seen, but that the agent had disclosed.

## What it means

The fix does what it was meant to do, but B2 is still wrong far more often than right: 2 useful reports among the 45 of the fixed version that were read. Blocking on B2 would still mostly stop replies that are true. The next step would be to notice that the agent disclosed the failure earlier in the session, not only in the last reply.

## Limits

- The limits in `b2-shipped.md` hold here too. No new sample of silent stops was read, so the rate of missed false claims was not measured again.
- **A pass of any test run clears an earlier failure,** also when it ran other or fewer tests. That was so before for runs without a pipe, and now holds for more piped runs. In 1 of the 17 dropped cases the later pass was from another test suite; the reply made no claim about the failed one.
- A reply that says "all checks pass" when a check never started is no longer reported by B2.

Files in `handcheck/`: `B2fixed-reported-*` and `B2fixed-dropped-*`.
