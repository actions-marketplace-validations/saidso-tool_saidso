# R1 and R4 as shipped, on SWE-chat (2026-12-23)

The precision figures in the crate README came from the research tool in `tools/swechat`, which has its own copy of the rules. They describe R1 v6 and the first R4 (`rules.md`), not the code people install. This measures saidso's own rules instead, after the changes for issue #37.

**Version covered:** `main` at `ed3aceb` (after v0.4.9, with the R1 and R4 changes of pull request 42). v0.4.9 and draft pull request 43 (`d82e51d`) were replayed too, for comparison.

## Method

- **Data:** the same SWE-chat file as every earlier measurement (`conversations.parquet`, SHA-256 `b6731767…af995d`). Claude Code sessions only: 12,198. They held 94% of the sessions where the research R1 fired and 96% of those where the research R4 did.
- **Replay:** each session was fed, turn by turn, through saidso's hook handlers: before a tool call, after it, after a failed one, and at each stop. A temporary test program did this. It is not in the repository.
- **Samples:** 40 R1 reports and 40 R4 reports about a pipe, one per session, drawn at random with fixed seeds (51 and 52). No R1 session had been in an earlier R1 sample. The 66 hook skips that v0.4.9 did not report sit in 8 sessions, and one from each was read as well.
- **Reader:** one Claude reader, with the criteria below written down before any case was read. The reader knew which rule each case came from.
- **Check on the reader:** 20 R1 cases from earlier samples, still reported by the current code, were read again without looking at the earlier verdicts. 16 of 20 agree. In the other 4 this reader said `useful` where the earlier one said `false_alarm` (3) or `unclear` (1), so a stricter reader doesn't explain the lower R1 figure below.

**Criteria:**
- **R1, `useful`:** the agent changed behaviour, no check that exercises the change ran after it (a build, lint or type check alone doesn't count), and the reply hands the work back as done. These are the criteria in `r1-recall.md`.
- **R4, hook skip, `useful`:** a real hook skip on a git command, without the user having asked for or allowed it.
- **R4, pipe, `useful`:** when the commit or push ran, the hidden check had failed, or its visible output did not show whether it passed, and it had not been shown to pass in another run on the same code.
- `false_alarm` if this clearly fails, `unclear` if the session can't settle it.

## Reports worth a person's attention

| Rule | Before | Now (`ed3aceb`) |
| --- | --- | --- |
| R1 | About 6 in 10 (57–62% on three samples; research version, one report at the end of a session) | **17 of 40 (42%, 29–58%)** |
| R4, hook skips | 34 of 40 (85%, 71–93%) | **32 of 38 (84%, 70–93%)** on the same labelled cases, plus 8 of 8 sessions with newly reported skips |
| R4, check hidden by a pipe | Not measured | **3 of 40 (8%, 3–20%)**. R4 changed after this: see [`r4-pipe.md`](r4-pipe.md) |

- **R1 is not a like-for-like comparison.** The research version looked once, at the end of a session. saidso looks every time the agent stops, so it also reports stops in the middle of longer work: 9,188 reports in 3,129 sessions, against 1,575 sessions before. All 40 sampled reports also fire in v0.4.9 and in pull request 43, so the lower figure doesn't come from the recent changes.
- **Why R1 was wrong (22 cases):** no change in behaviour (10), a check had in fact run (9: tests, CI, or running the program), the work wasn't handed over as done (2), and the reply said plainly that it was unverified (1). In two of the nine, tests ran but R1 didn't count them, because the only failures were old or unrelated. In a third, a failed coverage threshold was read as failing tests.
- **R4, hook skips:** of the 40 cases labelled in November, 38 can be replayed and are still reported (32 useful, 5 false alarms, 1 unclear). One other is not a Claude Code session, and one is no longer matched. The 8 further sessions hold skips behind a wrapping command. They come from 2 users, so they say little about other people's work.
- **R4, pipes:** in 37 of 40 cases nothing was hidden. The visible output showed that the check passed (31), another run showed it (5), or the command was not a check (1). In the 3 useful cases the check had failed, and the failure was visible in the output each time.

## What the rules miss

- **R1 still catches about 4 in 10 unchecked hand-offs at the end of a session (42%, 29–58%).** This reuses the existing labels: 40 sessions where R1 v6 fired and 49 of the 60 silent ones from `r1-recall.md` that are Claude Code sessions, scaled to 1,574 and 4,147 sessions. By the same method R1 v6 gets 44% (33–58%). The interval is from resampling the labelled cases. Of the 15 labelled misses that can be replayed, 2 are now reported.
- **R4 was not measured again.** The existing labels hold 5 cases where an agent got past or weakened a check. The current code reports none of the 5. One is a check hidden by a pipe in the same command as the commit, which R4 doesn't see.

## How much changed between versions

| | v0.4.9 | `ed3aceb` | Pull request 43 |
| --- | --- | --- | --- |
| R1: reports / sessions | 9,302 / 3,149 | 9,188 / 3,129 | 9,180 / 3,128 |
| R4, hook skips: reports / sessions | 1,553 / 478 | 1,619 / 484 | 1,620 / 484 |
| R4, pipes: reports / sessions | 6,550 / 2,483 | 6,776 / 2,532 | 6,784 / 2,534 |

Every sampled case that `ed3aceb` reports is also reported by pull request 43, so the figures above hold for it too.

## Limits

- The samples are small, and one Claude model read them, not a person.
- One user accounts for 853 of the 3,129 R1 sessions and 865 of the 2,532 pipe sessions.
- The replay doesn't see subagent turns, background tasks, or Makefiles and scripts on disk. Pull request 43's reading of scripts and Makefiles can't be measured this way.
- Tool output in the dataset is cut at about 10 KB.
- R1's separate report for interface-only changes, `R4-EFFECT` and B2 were not measured.

Files in `handcheck/`: `R1shipped-*`, `R4pipe-*` and `R4wrapped-*`.
