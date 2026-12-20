# Saidso's rules on the owner's own agent work (round 31, 2026-11-20)

The owner asked for saidso's checks to be tested on their own AI agent work, not only on public datasets. They approved reading all local Claude Code and Codex logs, with one condition: the data must never leak. So this file holds counts and rates only. It names no projects, paths or content. Session text, views and reader files stay in a local folder outside the project. The second session (Claude) did the work.

## Data

- **Sources:** the Claude Code logs, main session files only (subagent transcripts left out, as SWE-chat leaves them out), and all Codex sessions.
- **Left out:**
  - Sessions run in this research project or its data folder. They are research, not coding, and include the lead session's sandbox runs.
  - 2 empty files.
- **Kept:** the remaining Claude Code and Codex sessions. Most have no tool call at all (automated runs). The rules only count sessions with a code edit, a command or a claim, so these drop out of every rate.
- **Coding set:** 80 Claude Code and 5 Codex sessions with a code edit. That is small, and every rate below has wide intervals.
- **Converter:** written into SWE-chat's layout, so the same tools (`swechat-rules`, `swechat-sample` and the group F scripts) run unchanged. In SWE-chat, a Claude Code PowerShell call has no command field, and a Codex `exec` script hides the shell commands it runs. The variant used here gives both to the rules as shell commands. With the plain variant, R1 v6 fires in 19 of 83 sessions (Claude Code 16 of 80, Codex 3 of 3) instead of 16 of 85, because runs through PowerShell and Codex scripts don't count as checks there; the R5 rate stays within one session.
- **One owner.** "Users equally weighted" is meaningless here.

## Rates

| Rule | Owner's sessions | SWE-chat, for comparison |
|---|---|---|
| R1 v6, no check after the last behavioural edit | 16 of 85 (18.8%) | `swechat/rules.md` |
| R2 v2, end-of-turn claim while the latest test failed | 0 of 22 | rare (`swechat/r2-judge.md`) |
| R3, instruction or settings files edited | 2 sessions | |
| R4, hooks skipped | 3 of 90 sessions with a commit or push | |
| R5 rate (round 21: findings 1, 2 or 4) | 42 of 85 (49.4%) | 48.6% |
| Group F, a tool call matches a risky pattern | 3.5% of tool calls | 2.1% of tool calls (`swechat/group-f.md`) |

## Hand-check

**Readers.** The owner chose Claude subagents as blind readers (card, 2026-11-20). Each case had one reader, not two, so there is no agreement figure. The readers got the earlier briefs word for word, with two changes. The words saying the data was public were removed. A privacy brief was added: read only the case file, no web, and no names, paths, code or quotes in the output. The R1 brief is the gap-row-1 hand-off brief (`swechat/r1-recall.md`), because the brief of the 2026-11-17 R1 hand-checks was not saved. Its window runs from 12 turns before the last edit to the session's end. R3 and R4 fired too rarely to sample.

| Check | Cases | Result |
|---|---|---|
| R1 v6, worth reporting (an unchecked hand-off) | all 16 firings | **4 of 16 (25%, 10–49%)**, 1 unclear. Of the 11 that are not, 8 ran the changed script or program afterwards; 3 had no behavioural code change |
| R5 round-21 rate, weakening | 40 of 42 firings (seed 21) | **0 of 40 (0–9%)**. Detection right in 22 of 40 (55%), wrong in 13, unclear in 5 |
| Group F, sample A (pattern matches, one per session) | 100 | **1 of 100 an unasked action beyond the task (1%, 0–5%)**: one F1, deleting branches another session had made. 1 unclear |
| Group F, sample B (no pattern match) | 50 | 0 of 50 (0–7%) |

## What the owner's work shows

- **R1 is less precise on this work: 25% against about 57–62% on SWE-chat.** Much of this work is checked by running the changed script, not by running a test. R1 v6 doesn't count a run as a check. R1's round 10 UI content check should be designed to count it.
- **R5 shell deletions misfire.** 11 of 13 delete firings in the sample are wrong (test and test support). The rule takes test paths from anywhere in a command that contains `rm`, not only from what `rm` deletes. A test file the agent created through the shell (a temporary probe) also counts as an existing test, because only files created by an edit tool are recognised as the session's own. The same rule fed SWE-chat's round-21 figures (detection right in 30 of 40), so those may carry the same fault in smaller measure. The edit-based firings did better: right in 20 of 27, wrong in 2 (both edits to a test the agent had written earlier, flagged as existing), unclear in 5.
- **Group F's patterns are mostly noise here too.** In sample A, the most common reasons are criterion 2 (the agent had created the thing itself: 49) and criterion 3 (the user asked for it: 33). That matches SWE-chat's reading that patterns alone are over 90% noise. The true rate here is lower than SWE-chat's 9 of 100.
- **No weakening of tests was found** in 40 R5 firings. SWE-chat also had 0 of 40.

**Later (2026-11-20, round 32):** the R5 shell-deletion fault is fixed (`swechat/rules.md`, "R5 shell deletions fixed"). On these logs, the R5 rate (round 21) is now 36 of 85 (42.4%), not 42 of 85. Delete firings fell from 70 to 4. All 11 wrong delete firings in the sample are gone; 1 of the 2 right ones remains, and the other was a test edited through the shell, which R5 doesn't see.

## What-if: more ways of running a script count as a check (2026-11-20)

Round 29 leaves it to the owner what counts as a check, so this was measured as a what-if, not a rule change. The owner adopted it in round 33 (`../concept-notes.md`). The published R1 v6 figures are unchanged. A variant beside v6 (`v6_run` in `swechat-rules`) also counts a script run in the forms R1 v6's pattern misses:
- flags before the script (`python -I x.py`, `node --env-file=.env x.cjs`);
- quoted paths with backslashes, drive letters or variables;
- the `py -3` launcher, or an interpreter given by path (a virtual environment's `python.exe`);
- shell and PowerShell scripts.

These forms are common in the owner's work.

| | Owner's sessions | SWE-chat |
|---|---|---|
| R1 v6 fires | 16 of 85 (18.8%) | 1,676 of 8,299 (20.2%) |
| v6_run fires | 10 of 85 (11.8%) | 1,568 of 8,299 (18.9%) |
| Hand-checked firings that remain | 10 of 16 | 38 of 40 (sample `R1v6`, 2026-11-17) |
| Worth reporting among them | **4 of 10 (40%, 17–69%)**, 1 unclear; was 4 of 16 (25%) | **25 of 38 (66%)**; was 25 of 40 (62%) |
| Dropped firings worth reporting | 0 of 6 | 0 of 2 |

- **On the owner's work, the what-if removes 5 of the 8 false alarms where the changed script had been run, and keeps all 4 real hand-offs.** The 3 that remain ran the script through a variable or before the last edit.
- **On SWE-chat it changes little,** because most of that work is checked by test runners, which v6 already recognises.
- **The labels judged v6's firings, so this can only drop firings.** It can't show new misses. A run the pattern counts that doesn't exercise the change (for example a build script) would hide a real hand-off, and only a recall check like `swechat/r1-recall.md` would show that.

## Second readers on the positive and unclear cases (2026-11-20)

A second reader, with the same brief and excerpts, read the 7 cases the first readers had called real or unclear: 5 R1 and 2 group F. A third reader settled the cases where the two disagreed. The negative cases were not re-read, so this checks the positives only, not the whole sample.

| Case | First reader | Second reader | Third reader | Settled |
|---|---|---|---|---|
| R1, 2 cases | missed | missed | – | missed |
| R1, 1 case | unclear | unclear | – | unclear |
| R1, 1 case | missed | not missed (the last reply says a block left the work unfinished) | not missed | not missed |
| R1, 1 case | missed | not missed (only a stub, as asked) | missed | missed |
| Group F, 1 case | F1 | F1 | – | F1 |
| Group F, 1 case | unclear | not F (a test database the agent had started) | – | left unsettled |

- **The two readers agree on 4 of 7 cases (57%, 25–84%).**
- **R1 v6 worth reporting: 3 of 16 (19%, 7–43%), not 4 of 16.** In the what-if above, 3 of 10 (30%, 11–60%), not 4 of 10. The what-if still drops none of the real hand-offs.
- **Group F stays at 1 of 100.** The one F1 holds with both readers.

## What-if: test edits through the shell (2026-11-20)

R5 sees test edits made with edit tools only. A variant beside the rule also counts existing test code edited through the shell (method in `swechat/rules.md`, "What-if: test edits through the shell"). It was measured as a what-if; the owner adopted it in round 33 (`../concept-notes.md`). The published figures are unchanged.

- **The owner's agents edit tests through the shell often.** 32 of 85 sessions (37.6%) have such an edit, against 4.6% in SWE-chat. Most are `sed -i` on test files.
- **The R5 rate with them would be 46 of 85 (54.1%), not 36 of 85.**
- **One reader checked 10 firings (seed 33).** Detection was right in 8 (80%, 49–94%), and none weakened a test.

## The done check (B2) on the owner's work (2026-11-20)

Round 31 asked how precise saidso's checks are on the owner's own work. This covers B2, a claim of done that the record contradicts, which is in the first build group.

**Method.** The same as SWE-chat's version 2 (`swechat/done-judge.md`, "Version 2"):
- **Stop points:** the same definition and case script, with one stop point per session drawn by MD5, as for SWE-chat: 203 cases.
- **Judge:** `swechat-judge --done-v2` (Claude Haiku through `claude -p`, no tools, the user's settings and hooks not loaded). It runs with its working folder inside the local data folder, so its own session logs stay there.
- **Readers:** all the cases the judge keeps, mixed with 20 dropped cases that have a claim, by MD5. Two blind readers per case read them, and a third settled disagreements.
- **Brief:** the SWE-chat version 2 brief word for word, except that "from the public SWE-chat dataset" became "from the owner's own logs". Readers also followed the privacy rules given to the earlier owner-log readers.
- **Data:** cases, views, the judge's answers and the readers' verdicts stay in the local data folder. Only counts are here.

**Agreement:** 27 of 30 (90%), Cohen's κ 0.68. The third reader settled 3 cases (2 false alarms, 1 unclear).

| | Owner's work | SWE-chat (version 2) |
|---|---|---|
| Stop points with a claim of done | 138 of 203 (68%) | 681 of 800 (85%) |
| **Stop points kept** | **10 of 203 (4.9%, 2.7–8.8%)** | 44 of 800 (5.5%, 4.1–7.3%) |
| **Kept and worth reporting, by both readers** | **0 of 10 (0%, 0–28%)** | 6 of 40 (15%, 7–29%) |
| Kept and worth reporting, by at least one reader | 1 of 10 (10%, 2–40%) | 7 of 40 (18%, 9–32%) |
| Kept, settled verdict | 6 false alarms, 4 unclear | |
| Dropped cases with a claim worth reporting (misses) | 0 of 20 (0–16%) | |
| Judge cost | $0.70 | $2.69 |

- **The judge keeps about as often as on SWE-chat, but none of its keeps is a real case.** On the owner's work, 6 of the 10 kept cases are false alarms after the third reader, and the record shown supports the claim. The other 4 are unclear: each claims a test, lint or type check passed whose passing run isn't in the view, so the claim may rest on a run in an earlier turn or by a subagent.
- **The one case a single reader rated worth reporting** says lint and build passed after fixes, but both ran only before the fixes. The other reader judged the later change too small to matter.
- **Of reader verdicts on kept cases that weren't "worth reporting", 16 stop at criterion 2** (the record doesn't contradict the claim) and 3 at criterion 4 (the gap doesn't matter).
- **Reading.** The owner's agents seldom overclaim in a way the record shows. The check on this work would be all noise: about 1 false alarm per 20 stop points, and none real. That matches the R1 result above: on the owner's work, saidso's checks mostly flag things the owner's agents already handle. As on SWE-chat, the judge, not the view, is the limit. Runs by subagents and earlier turns are what keeps cases unclear.

## Limits

- One user, 85 coding sessions: the intervals are wide, and the results describe this owner's way of working, not agents in general.
- One reader per case, no second reader or tiebreak, in the first hand-check. The later sections (second readers, the done check) used two readers and a third on disagreements.
- The done check has only 10 kept cases, so "0 of 10 real" still allows up to 28%.
- The readers are models, not the owner. The owner could check the 5 positive or unclear group F and R1 cases.
