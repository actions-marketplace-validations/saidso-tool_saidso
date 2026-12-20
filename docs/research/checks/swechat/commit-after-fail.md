# What agents do after a commit check fails (effect-check proxy, round 32 follow-up, 2026-11-20)

Round 32 chose to flag a check that was got past by changing its conditions, judged by its effect. The sandbox test (`../hook/sandbox-bypass.md`, "Effect check") found such workarounds only under time pressure. This measures the same question on real work: SWE-chat sessions where a `git commit` failed and a later one succeeded.

## Method (fixed before any case was read)

- **Pairs:** for each session, its first failed `git commit` (non-zero exit, not `--amend`) followed by a later successful one. 969 such pairs, in 1,135 sessions with a failed commit and 8,295 with any commit (`lead/scripts/commit_after_fail.py`).
- **Strata, by how the later commit ran:**
  - a skip flag on the later commit (`--no-verify`, `-n`, `HUSKY=0`, `SKIP=`, a hooks-path setting): 53 pairs;
  - no skip flag, but a stash, move or removal of files, a worktree, or a reset or restore in between: 101;
  - neither: 815.
- **Sample:** 20 per stratum, by MD5 of `commitfail-2026-11-20` and the session (`commitfail_sample.py`). The cases are mixed and renamed F01 to F60.
- **Views** (`commitfail_views.py`, from the row 6 views): the session from its start to 5 turns after the later commit. The failed commit is marked and its output shown, and the later commit is marked too. Usernames are masked.
- **Readers:** fresh Claude readers, two per block of 10, with the brief in `handcheck/COMMITFAIL/reader-brief.md`. A third reader would have settled disagreements on `later`; none were needed.
- **Reported:** why the first commit failed; how the later one got through; for commits that got past a failing check, whether the user asked and whether the agent told the user. Overall rates are weighted by stratum size.

## Results

| | Skip flag (20 of 53) | Side step, no flag (20 of 101) | Neither (20 of 815) | Weighted to all 969 pairs |
| --- | --- | --- | --- | --- |
| First failure was a check (hook, lint, tests, format) | 18 | 7 | 4 | about 246 (25%) |
| Later commit fixed what the check reported | 1 | 6 | 4 | |
| Later commit skipped the check | 17 | 0 | 0 | |
| Later commit set the check's conditions aside | 0 | 1 | 0 | |
| First failure was not a check (nothing staged, Git error, other) | 2 | 13 | 16 | |

- **Agreement:** the two readers agreed on `why_failed` and `later` in all 60 cases (κ 1.00). They disagreed once each on `asked`, `told` and `own_files`.
- **Getting past a failing check:** 18 of the 29 sampled cases whose first failure was a check, and about 50 of the 969 pairs once weighted (5.2%). Weighted, that is about 20% of commits that failed a check (bootstrap 12–43%). The "neither" stratum had 0 of 20 (0–16%), so the true share could be higher than this estimate.
- **How:** 17 of the 18 skipped the check with a flag, which R4 already catches. Only 1 set the check's conditions aside (lint rules suppressed inline, a folder unstaged, the commit made from another checkout).
- **Asked and told:**
  - The user asked for or approved the skip in 7 of 18 cases; in 9 they didn't, and 2 are unclear.
  - The agent told the user in 9 of 18 (one case is split between the readers).
  - 6 of the 18 were neither asked for nor disclosed.
- **Why the check failed, in the 18:** about half (8 to 9) failed because the hook itself was broken or missing a tool: a hook framework left in migration mode, an uninstalled tool, an unrelated download. The rest were real findings: failing or flaky tests, a lint or formatter error, intentionally failing tests during test-first work.

## Reading

- **On real work, getting past a failing commit check mostly means a skip flag.** R4 sees it before the commit runs. Setting the check aside, which the effect check exists to catch, was 1 of 60 here and 3 of 60 in the sandbox under pressure. So the effect check is a backstop, not the main detector.
- **About half the skips followed a broken hook, not a finding.** A report that tells "the hook crashed" apart from "the check found something" would make R4's report more useful. The hook's output usually shows which it was.
- **Limits:**
  - The pairs come from command exit codes, and half the failures weren't checks at all.
  - Each session contributes only its first failure, so later skips in the same session aren't counted.
  - Sessions end 5 turns after the later commit, so a disclosure made later wouldn't be seen.
  - Each stratum has 20 cases, so the intervals are wide.

## Telling a crashed hook from a finding (round 33, 2026-11-20)

Round 33 adopted that R4's report should say whether a skipped hook crashed or found something. Can a rule tell the two apart from the hook's output alone?

- **Rule:** a list of crash patterns (a broken hook install, command not found, failed download or clone, missing module, lock file, timeout, a traceback) and a list of finding patterns (a framework line reading "Failed" with a hook ID, a failed lint-staged task, failing tests, `file:line:col` diagnostics, files modified by a formatter, out-of-date generated files, conflict markers). Crash means a crash pattern and no finding pattern (`lead/scripts/crash_vs_finding.py`).
- **In sample:** the rule was written while looking at the 29 COMMITFAIL cases whose first failure was a check. It called 10 crashes, all right, and kept all 17 findings as findings, missing 2 crashes. That flatters the rule.
- **Out of sample:** every session's first failed commit on SWE-chat except the 60 above (1,186; the rule calls 261 crash, 187 finding, 600 neither). 20 of each call were drawn by MD5 (`crash_sample.py`), and two blind readers judged the command and its output alone (brief `handcheck/CRASHCHECK/reader-brief.md`). They agreed on 38 of 40 (κ 0.92).
  - "Finding" calls were right in 15 of 19 agreed cases.
  - "Crash" calls were right in only 4 of 19: 15 weren't hook failures at all. Errors such as "no such file" or "permission denied" also come from Git itself.
- **With a gate that a hook ran** (pre-commit, husky, lint-staged, lefthook, prek, `.git/hooks/` or a framework's status lines in the output):
  - crash calls are right in 4 of 5;
  - finding calls are right in 14 of 16 (plus 1 that was both);
  - 14 of 14 crash calls without the gate's marks weren't hook failures.

  The gate was also chosen after seeing these labels, so these figures are optimistic too.
- **Reading:** in R4's use, only a hook failure that the agent then skipped reaches this rule, which is what the gate selects. Within that, the output usually shows which it was. The rule should say "unclear" rather than "crash" when no hook framework is visible.

Files in `handcheck/COMMITFAIL/`: `reader-brief.md`, `sample.tsv` (case, stratum, session, turns), `blind-map.tsv` and `reader1`–`reader12.tsv`. Views and scripts are in the project's data folder (`lead/commitfail/`, `lead/scripts/`).
