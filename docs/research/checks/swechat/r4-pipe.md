# R4, checks hidden by a pipe: reporting only what the output leaves open

**Question.** R4 reported every commit or push after a check whose exit code was hidden by a pipe (`pytest | tail`). In a sample of 40 of those reports ([`shipped-rules.md`](shipped-rules.md)), 3 were worth a person's attention. Can it report less without losing those?

**Change.** R4 now reads the output that is left. It reports the commit only if that output shows a failure, or doesn't show whether the check passed. A later run that shows a pass settles an earlier one, unless it ran only a few chosen tests.

**Method**
- **Data:** the same 12,198 Claude Code sessions from SWE-chat as the other checks here, replayed through saidso's own hook code. "Before" is pull request 43 at `d82e51d`, which this change builds on.
- **Tuning:** the 40 judged reports and other sessions were read while the patterns were written. The samples below leave out every session read by then, and the rule was not changed after they were drawn.
- **Samples:** 40 reports that remain and 40 that are gone, one per session, drawn at random (seeds 61 and 62).
- **Criterion, unchanged:** a report is `useful` if, when the commit or push ran, the hidden check had failed or its visible output did not show whether it passed, and it had not been shown to pass in another run on the same code.
- **Reader:** one Claude reader, the same one that wrote the rule. The reader knew which sample each case came from.

## Results

| | Before | After |
| --- | --- | --- |
| Reports | 6,784 | **1,572** |
| Sessions with a report | 2,534 | **831** |
| Worth reporting | 3 of 40 (8%, 3–20%) | **21 of 40 (52%, 37–67%)** |

- **What was dropped:** 2 of 40 dropped reports were useful (5%, 1–17%). In both, the failures were ones the agent had already called old or caused by the machine.
- **13 of the 21 useful reports are about known failures:** the check had failed, but the agent had called the failure old, blamed the machine's setup, or said so in the commit message. Counting only the other 8, the figure is 20% (10–35%). A person may not want to hear about the 13, but R4 can't tell them apart from a new failure.
- **Why the 18 false alarms remain:** the output showed a pass in a form saidso doesn't count (8), another run showed the pass (6), the tool printed no problems (3), or the command was not a check (1).
- **R1 and R4's hook-skip reports don't change:** all 9,180 R1 and 1,620 hook-skip reports are the same as before.
- **145 of the 1,572 reports are new:** the old rule did not report that commit. 108 of them are in sessions it did report on elsewhere. They were not sampled separately.

## Limits

- The samples are small, and a model read them, not a person.
- Of the 1,572 reports, 694 say that the output shows a failure and 878 that it doesn't show the result.
- R4 still doesn't see a check and a commit in the same command (`pytest | tail && git commit`).
- The replay doesn't see subagent turns or background tasks, and tool output in the dataset is cut at about 10 KB.

Files in `handcheck/`: `R4pipe2-reported-*` and `R4pipe2-dropped-*`.
