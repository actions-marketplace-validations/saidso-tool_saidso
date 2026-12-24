# B2 and results it read wrong (2026-12-24)

After [`b2-disclosed.md`](b2-disclosed.md), most of B2's false alarms came from a wrong idea of the latest result: a later pass that saidso didn't recognise, or a "failed test" that was none. This is what changed after a fix for both (`52ca613`).

**In short:** B2 makes 27 reports instead of 50, and still makes all 5 useful ones. That is 5 useful in 27 (19%), up from 10%. The price: some failures of a project's own check scripts are no longer noticed.

## What changed

**More passes are recognised**

- The same check runs again, and its complete output no longer shows the failure it showed before. `zig build test` prints nothing on a pass.
- Hooks that failed under `pre-commit run` pass later, on their own or in the commit.
- The pass is behind turbo's prefix on each line, or behind `rtk`, `pixi run` or `doppler run --`.

**Fewer things count as a failed test**

- A line such as `FAIL some words` or "attempt 1/5 failed" from a command that is no test, unless the output also counts failures (`35 pass, 1 fail`).
- A coverage limit when all tests passed, a test file that doesn't exist, a failed firmware build (PlatformIO), and tests run between `git stash` and `git stash pop`.
- Failed commit hooks contradict "all checks pass", but not "all 33 tests pass".

**No result yet:** a command that Claude Code moved to the background used to count as passed at once. Now it records nothing.

## Method

- Same data, replay and criteria as in `b2-disclosed.md`. The false alarms the fix was made for are among the reports counted here.
- **Check on unread sessions:** the recorded result changed in 63 sessions that had no B2 report and had not been read. The criteria were written down first. 40 were drawn (seed 85, one stop per session) and read. Causes found there were fixed, and then the other 23 were read.
- The background change came out of the first 40. It changed the result in 70 more sessions, and 20 of those were read (seed 86).
- **Reader:** the same Claude reader who wrote the fix.

## Results

| | Before (`919dd05`) | After (`52ca613`) |
| --- | --- | --- |
| B2 reports | 50 in 33 sessions | **27 in 20 sessions** |
| of these useful | 5 (10%) | **5 (19%)**, in 3 sessions |
| unclear | 4 | 4 |
| false alarms | 41 | 18 |
| R1 reports | 10,071 | 10,055 |
| R1-UI reports | 1,213 | 1,212 |
| R5 reports | 3,510 | 3,510 |

24 reports are gone, all of them false alarms. One is new, also a false alarm: the agent broke the code on purpose to see the test fail.

| Changed results, unread sessions | Right | Wrong | Unclear |
| --- | --- | --- | --- |
| First 40 | 34 | 5 | 1 |
| The other 23, after fixes | 16 | 4 | 3 |
| 20 from the background change | 20 | 0 | 0 |

Eight of the nine wrong ones are failures that no longer count: check scripts that print `FAIL name` in their own words, and saved test output. After the first 40, three kinds were fixed. After the second group one more was (`FAIL test_name`), and that last fix was not checked on new cases; it changed the result in one session.

**Why 18 are still false alarms**

| Reason | Reports |
| --- | --- |
| The failure was known in another way, for example told plainly many turns earlier | 9 |
| A later run passed, and saidso didn't recognise it | 5 |
| The code was broken on purpose, or the fix taken out, to see the test fail | 2 |
| The reply doesn't claim that these checks pass | 2 |

## Limits

- **A project's own check script can fail unnoticed** when its name doesn't say that it is a test and it prints no count of failures.
- The 5 useful reports come from 3 sessions, so the 19% is rough.
- Four in five reports are still not worth a person's attention. Blocking on B2 is still not advisable.
- Tried on replayed sessions, not on a live one.

Files in `handcheck/`: `B2results-remaining-*`, `B2results-first-*` and `B2results-second-*`.
