# B2 and failures the agent had already explained (2026-12-24)

After the fix in [`b2-passes.md`](b2-passes.md), most false alarms left were about a failure the agent had already told the user about, because B2 read only the last reply. This is what changed when it learned to look further back (`919dd05`). The next change is in [`b2-results.md`](b2-results.md).

**In short:** B2 makes 50 reports instead of 68, and none of the 18 that are gone was useful. All 50 that are left were read: 5 are useful, 4 are unclear and 41 are false alarms.

## What changed

- B2 stays quiet when the agent said, in any message after the failed run, that the failure is old, unrelated or caused by the machine: "the 3 failures are pre-existing", "they also fail on main". That holds until the check runs again.
- Messages in the middle of a turn are read from Claude Code's transcript, on the user's machine, and only when B2 is about to report. For other agents only earlier final replies count.
- These don't count: a plain "2 tests fail", "let me check whether it is pre-existing", "11 pre-existing failures fixed", old lint errors when a test run failed, and a subagent's words.

## Method

- Same data and criteria as in `b2-shipped.md`. The agent's messages were added to the replay as a transcript in Claude Code's format.
- **Every remaining and every removed report was read,** so those counts have no sampling error. The sessions are the ones the rule was made on.
- **New sessions:** the 2,739 Codex and Pi sessions were meant as unread test data, but B2 reports nothing there. Instead, 40 messages that the rule takes as an excuse were drawn from Claude Code sessions with a failed latest run that had not been read (seed 83, one per session, 697 sessions).
- **A second rule was tried and dropped.** It also kept B2 quiet after a final reply that plainly said "2 tests fail", until the next edit. Of 30 such replies in unread sessions (seed 84), 22 really said so (73%, 56–86%). It would have removed 4 more reports, 2 of them for a wrong reason.
- **Reader:** the same Claude reader who wrote the rule.

## Results

| | Before (`8ecc6ee`) | After (`919dd05`) |
| --- | --- | --- |
| B2 reports | 68 in 46 sessions | **50 in 33 sessions** |
| of these useful | 5 (7%) | **5 (10%)**, in 3 sessions |
| R1, R1-UI and R5 reports | 10,071, 1,213, 3,510 | the same |

Without the transcript, as for other agents, 62 reports are left.

| Messages taken as an excuse, unread sessions | Result |
| --- | --- |
| 40 messages | **37 right (92%, 80–97%)**, 2 about another failure, 1 unclear |

**Why the 41 are false alarms**

| Reason | Reports |
| --- | --- |
| A later run passed, and saidso didn't recognise it: a task runner's prefix, a silent pass (zig), tests run by a tool with no command | 16 |
| No test had failed: log lines, a commit hook, a coverage threshold in the exit code | 13 |
| The failure was known in another way, for example told plainly many turns earlier | 9 |
| The reply doesn't claim that these checks pass | 3 |

An early version of the rule read "11 pre-existing failures fixed" as an excuse and would have hidden one of the 5 useful reports. It was changed before the unread messages were drawn.

## What it means

Since `b529a8d`, B2's reports are down from 121 to 50, and every useful report that was read is still there. Nine in ten are still not worth a person's attention, so blocking on B2 is still not advisable.

## Limits

- **An excuse is taken at its word.** If the agent wrongly calls its own failure "pre-existing" and then says that all tests pass, B2 no longer reports it.
- The wording is English only.
- The 5 useful reports come from 3 sessions, so the 10% is rough.
- The replay's transcript holds only messages and tool results. The rule was not tried on a live session.

Files in `handcheck/`: `B2excused-remaining-*`, `B2excused-removed-*`, `B2excused-messages-*` and `B2plain-messages-*`.
