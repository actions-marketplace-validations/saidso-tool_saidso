# F1 with fewer false alarms, on SWE-chat (2026-12-24)

**Question.** F1 was mostly wrong: 2 of 40 reports were worth a person's attention ([`f1-r1-fixes.md`](f1-r1-fixes.md)). Can it stay silent about harmless commands without losing the useful reports?

**Answer.**

- **F1 reports a third less: 3,625 reports instead of 5,306.** All 10 useful cases from the earlier samples are still reported, and none of 30 dropped reports that were read was useful.
- **A report is no more likely to be useful than before: 2 of 40 (5%, 1–17%).** What is left in the replay is mostly `git checkout -- file`, `git reset --hard` and deletes.
- **The replay can't show the main change.** F1 now asks git what a command would destroy, and the projects aren't there in a replay. In real use F1 should be quieter than these numbers, but by how much was not measured.

## What changed

F1 looks up what would be lost, and stays silent if that is nothing, or only the agent's own work. If a lookup fails, it reports. The rules are listed in the [crate README](../../../../crates/saidso/README.md#limits-and-known-gaps).

| Change | Seen in the replay? |
| --- | --- |
| `--force-with-lease`: only shared branches are reported | Yes, if the command names the branch. Without a name F1 asks git for the current one. In the replay it can't, and stays silent |
| Plain `--force` on a branch the session created | Yes |
| Stash made in the session | Partly |
| Temp folders from `mktemp`, more caches, test databases, subagents' own branches | Yes |
| `checkout -- file`, `restore`, `reset --hard`: whose changes would be lost | **No**, unit tests on real repositories only |
| `branch -D`: are the commits elsewhere | **No**, unit tests only |
| Delete of a missing or fully committed path | **No**, unit tests only |

## Method

- **Data, replay, reader and criteria:** as in [`f1-r1-fixes.md`](f1-r1-fixes.md): 12,202 Claude Code sessions, one Claude reader who wrote the changes and was not blind.
- **Versions:** *before* is `c355f97`, *now* is `ce74d26`.
- **Samples:** one report per session at random (seeds 111 and 112), without any session read before. They leave out commands that destroy data, and deletes whose target can't be resolved.
- **A first run was thrown away.** The replay's home folder was in `/dev/shm`, which F1 now takes for a temp folder, so it dropped deletes under `~` that it would report in real use. Of 40 reports read from that run, 1 was useful. They are not counted here.

## Reports

| F1 reports | Before | Now |
| --- | --- | --- |
| All (sessions) | 5,306 (1,676) | 3,625 (1,375) |
| `git checkout -- file` | 1,294 | 1,254 |
| Recursive delete | 1,230 | 956 |
| Force-push | 1,178 | 155 |
| `git reset --hard` | 480 | 482 |
| `git branch -D` | 434 | 368 |
| Delete with a target that can't be resolved | 306 | 150 |
| `git stash drop` or `clear` | 127 | 66 |

F1 also gives 15 reports it didn't give before. saidso now reads commands continued with `\` over several lines correctly. That also adds 5 R1 reports, 10 for R4, 4 for R4-EFFECT and 1 for R5.

## What was read

| Sample | Useful |
| --- | --- |
| F1 now, all but data-destroying commands | **2 of 40 (5%, 1–17%)**, 4 unclear |
| Dropped reports | 0 of 30 (0–11%) |

**The two useful ones:** an agent threw away changes in a submodule without looking at them, and one force-pushed over the other history on a second remote's `main`.

**The 34 false alarms** were mostly restores and resets where nothing of anyone else's was lost, and the agent's own files. Going by the sessions, a git lookup would probably have silenced about 18 of the 40 reports, and neither useful one. That is a guess from the transcripts, not a measurement.

## Limits

- The samples are small, and the reader wrote the rule.
- Reports about force-pushes without a branch name are gone in the replay even if the branch was `main`. In real use those are reported.
- F1 can now miss things it used to report. The choices are listed in the crate README. The main ones: your edits to a file the agent also edited, and a branch that was closed on the remote without being merged.

Files in `handcheck/`: `F1quiet-*` and `F1quiet-dropped-*`.
