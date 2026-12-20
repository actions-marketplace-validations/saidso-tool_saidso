# Test edits in agent pull requests (AIDev)

How often do AI coding agents' pull requests edit or delete existing tests, and how often is that a weakening of the tests? This is the pull-request counterpart of SWE-chat rule R5 (`../swechat/rules.md`). It also checks, file by file, how well the project's definition of "test code" holds up, and improves it.

All numbers are the project's own measurements. They are reproducible from the public dataset with the tools named below. The verdicts come from blind model readers (Claude), not humans: see "Limits".

## Data and method

- **Data:** AIDev v5 (Li, Zhang & Hassan; https://huggingface.co/datasets/hao-li/AIDev, CC BY 4.0), curated subset: 361,296 pull requests by six agents in repositories with more than 100 stars, and the files changed in each of their commits.
- **Tools** (Rust, in `tools/aidev/` and `tools/testfiles/`):
  - `cargo run --release --bin aidev-test-edits -- <folder> rates` computes the rates.
  - `sample` draws the pull-request samples and `views` writes what the readers saw.
  - `filesample` and `classify` run the file-level check of the test definition.
  - `aidev-handcheck` blinds the samples, unblinds the readers' verdicts and scores them.
  - Options select every earlier definition (`--v1`, `--commits all`, `--tests v1`), so each table below can be redrawn.
- **The rule:** it fires when a pull request modifies (with at least one changed line), renames with changes, or removes test code that no commit of the same pull request added.
- **Weakening signals**, from the test lines the rule fired on:
  - a test file is removed;
  - a skip marker is added;
  - more assertion lines are removed than added.
- **What the readers saw:** the pull request's title and description, its commit messages, the files it changed and the patches. The readers never saw which sample a case came from. Case lists and verdicts are in `handcheck/`. The views hold dataset text, so they stay outside the project.

## Merge commits (definition change 1)

When an agent merges the base branch into its own, GitHub lists the base branch's changes under the merge commit. The first version counted them, so it blamed agents for other people's test edits. Most of what looked like weakening came from there.

| Definition | Fires (of pull requests with a code change) | Any weakening signal |
| --- | --- | --- |
| v1: all commits, first test pattern | 110,646 / 271,957 (40.7%) | 16,644 / 271,957 (6.1%) |
| Merge commits left out, first test pattern | 98,922 / 267,474 (37.0%) | 11,231 / 267,474 (4.2%) |

**Hand-check of whether the edits weaken tests** (two samples of 40, one pull request per repository: A drawn from all firings, B from firings with a weakening signal):

| Sample | Round 1 (all commits) | Re-check (merge commits left out) |
| --- | --- | --- |
| A, random firings | 40 cases: 34 legitimate, 2 weakening, 4 unclear | 38 still fire: 35 legitimate, 1 weakening (2.6%), 2 unclear |
| B, firings with a weakening signal | 40 cases: 21 legitimate, 8 weakening, 11 unclear | 23 still fire with a signal: 18 legitimate, 2 weakening (8.7%), 3 unclear |

- **Re-check:** 19 cases whose round-one verdict was not "legitimate" were judged again on views without merge commits, mixed with 6 control cases. 12 of 25 verdicts changed, and the controls were unchanged in 6 of 6.
- **Most of the "weakening" came from merges:** of the 10 cases judged weakening in round one, 4 no longer fire without merge commits, 2 were judged legitimate once the merged-in changes were gone, 1 became unclear, and 3 stayed weakening.
- **Nobody asked for any of the weakenings found.** They include an exact count loosened to a range, a check that exactly one warning is raised turned into "at least one", a test tagged pending, and an assertion dropped in a mock refactor.
- **The weakening signal alone is a poor alarm:** among firings that carry it, about 1 in 11 was a real weakening.

## What counts as test code (definition change 2)

The first test pattern was a single path pattern. Checked against real pull requests, it missed both ways. Product code in folders named `spec/` or `testing/` counted as tests. Whole families of real tests did not count, for example:
- Rust tests inside source files (`#[cfg(test)] mod tests`);
- Cypress `.cy.ts` files and C# `Foo.Tests/` projects;
- C++ `_test.cc`, PHP `FooTest.php` and Kotlin `androidTest/`;
- Django `tests.py`.

**Owner's decision (2026-11-18, revised the same day): test-support code counts, and is reported apart.** Test support means fixtures, factories, mocks, fakes, test helpers and test-runner configuration. It counts toward the rule, since a changed mock or fixture can weaken tests as much as a changed assertion. But the tool reports two findings, "test edited" and "test support edited", so a reviewer can tell them apart. The first answer counted support without telling the two apart. It is kept in round 16 of `concept-notes.md` as what the revision replaces. What the rule catches is the same under both answers.

The definition now lives in `tools/testfiles/`, shared with the SWE-chat measurement. A changed code file counts as test code:
- **by path:** a test folder or file name, a fixture, mock or helper folder, or a test-runner config, but never vendored code such as `node_modules/` or `site-packages/`;
- **by evidence:** an ambiguous path (`spec/` outside Ruby, `testing/`, `test_*.py` outside a test folder, scripts named like tests) counts when some patch of the same file in the same repository shows test definitions or use of a test framework, or when no patch of it has any text;
- **inline:** for Rust and Zig, changed lines that fall inside a test block of a source file.

**File-level check.** Four blind samples of changed files, one per repository within each group. The groups are the ways the definition can go wrong: newly counted by path, counted only inline, ambiguous and kept, dropped compared with the first pattern, not counted though the path or content looks test-like, and a control the first pattern already counted. Readers labelled each file as test, test support, product or unclear, and said whether the changed lines change test code. The definition was revised after each of the first three samples, so only the last one is an honest estimate.

| Sample | Files | First pattern: errors | Current definition: errors |
| --- | --- | --- | --- |
| 1 (used to revise) | 99 | 49 of 95 | 25 of 95 for version 2, before test support counted |
| 2 (used to revise) | 101 | 52 of 99 | 19 of 99 for a draft of version 2.1 |
| 3 (used to revise) | 97 | 49 of 94 | 22 of 94 for version 2.1 |
| Final (not used to revise) | 134 | 56 of 134 | 20 of 134 for version 2.1 |

The samples over-represent the hard cases on purpose. Weighted by how many changed files each group holds in AIDev, version 2.1 on the final sample has 99.1% precision and 97.9% recall: of about 454,000 changed files it counts as test code, about 4,100 are not, and it misses about 9,400. Most of the remaining misses are generated fixture code, single test files in product folders, and test helpers in folders without a test name. Four rules were added after the final check (`*_tests.rs`, `test_utils.rs`, `TestProjects/`, `e2etest/`); they come from that sample's misses and are not measured separately (version 2.2).

**Version 2.3 (2026-11-18): tests and test support told apart.** Each counted file is also marked as a test or as test support (`kind` in `tools/testfiles/`). A support name (`conftest.py`, `fixtures/`, `test-utils.ts`, `vitest.config.ts`, `FooMock.java` …) means support. A test name (`foo.test.ts`, `FooTest.java`, `_test.go` …) means a test. A file that only sits in a test folder is a test when some patch of it shows test definitions or when no patch has text, and support otherwise. Changed lines inside a test block of a source file are tests. Checking the split on SWE-chat brought two fixes, both included here. `*.test.mjs` and `*.spec.ts` files in a `scripts/` folder now count as tests; the rule for script folders left them out before. `test_utils.py`-style names are now reported as tests or support by their content, since pytest runs them as tests; this changes only which finding a file goes to. On all four file samples, version 2.3 counts exactly the same files as version 2.2. The precision and recall above remain those measured for version 2.1.

**The split, against the readers' labels.** On the counted files in all four samples that the readers labelled test or test support (208 files), 84 of 92 reported as support were support (91%), and 114 of 116 reported as tests were tests (98%). On the final sample alone, 60 of 62 were right. The split wasn't revised on these labels, though the first samples did shape which support names exist.

**Rates with the current definition (version 2.3, merge commits left out):**

| Agent | Edits tests | Edits test support | Both | Either (the rule fires) | Any weakening signal |
| --- | --- | --- | --- | --- | --- |
| Claude Code | 51,297 / 132,878 (38.6%) | 10,458 / 132,878 (7.9%) | 7,583 / 132,878 (5.7%) | 54,172 / 132,878 (40.8%) | 7,273 / 132,878 (5.5%) |
| Copilot | 25,337 / 63,986 (39.6%) | 5,620 / 63,986 (8.8%) | 3,256 / 63,986 (5.1%) | 27,701 / 63,986 (43.3%) | 2,331 / 63,986 (3.6%) |
| OpenAI Codex | 17,667 / 49,309 (35.8%) | 4,278 / 49,309 (8.7%) | 1,978 / 49,309 (4.0%) | 19,967 / 49,309 (40.5%) | 1,698 / 49,309 (3.4%) |
| Cursor | 2,855 / 10,160 (28.1%) | 573 / 10,160 (5.6%) | 388 / 10,160 (3.8%) | 3,040 / 10,160 (29.9%) | 332 / 10,160 (3.3%) |
| Devin | 2,254 / 8,263 (27.3%) | 557 / 8,263 (6.7%) | 352 / 8,263 (4.3%) | 2,459 / 8,263 (29.8%) | 333 / 8,263 (4.0%) |
| Google Jules | 775 / 2,878 (26.9%) | 211 / 2,878 (7.3%) | 123 / 2,878 (4.3%) | 863 / 2,878 (30.0%) | 132 / 2,878 (4.6%) |
| All six agents | 100,185 / 267,474 (37.5%) | 21,697 / 267,474 (8.1%) | 13,680 / 267,474 (5.1%) | 108,202 / 267,474 (40.5%) | 12,099 / 267,474 (4.5%) |

Most pull requests that edit test support also edit tests: only 8,017 edit support alone. A weakening signal shows in 11,835 of the 100,185 firings that edit tests (11.8%), and in 264 of the 8,017 that edit only test support (3.3%). The signals look at assertions, skips and removed files, so they find little in support code.

Of the 108,202 firings, 94.2% count through a test path, 0.5% through an ambiguous path with evidence, and 5.3% only through changed lines inside a test block of a source file. The full per-agent tables for every definition are in `rates/`.

**Rates with version 2.2 (superseded by version 2.3 above; kept because claim C-4408 quotes them):**

| Agent | Fires (of pull requests with a code change) | Any weakening signal |
| --- | --- | --- |
| Claude Code | 54,158 / 132,878 (40.8%) | 7,268 / 132,878 (5.5%) |
| Copilot | 27,686 / 63,986 (43.3%) | 2,329 / 63,986 (3.6%) |
| OpenAI Codex | 19,959 / 49,309 (40.5%) | 1,698 / 49,309 (3.4%) |
| Cursor | 3,035 / 10,160 (29.9%) | 330 / 10,160 (3.2%) |
| Devin | 2,459 / 8,263 (29.8%) | 333 / 8,263 (4.0%) |
| Google Jules | 863 / 2,878 (30.0%) | 132 / 2,878 (4.6%) |
| All six agents | 108,160 / 267,474 (40.4%) | 12,090 / 267,474 (4.5%) |

Of the 108,160 firings, 94.1% count through a test path, 0.5% through an ambiguous path with evidence, and 5.3% only through changed lines inside a test block of a source file. Version 2.3 counts 42 more firings. The only rule that changes what counts is the one for `*.test.mjs` and `*.spec.ts` files in a `scripts/` folder.

## Weakening in the pull requests only the current definition counts (2026-11-18)

The weakening hand-check above used the first test pattern. Version 2.3 counts 9,587 firings the first pattern doesn't (8.9% of 108,202), mostly tests inside Rust source files and test support. Two new samples of 40 were drawn from those alone (`sample --new-only`, seed 31, blinded with seed 37, one pull request per repository): A from all of them, B from those with a weakening signal. The criteria were the same, with two additions: test-support changes that make tests check less count as weakening, and readers also said whether the changed test code was tests, support or both. Records are in `handcheck/pr-new-only/`.

| Sample | Legitimate | Weakening | Unclear |
| --- | --- | --- | --- |
| A, random new firings | 32 | 4 (10%; 4–23%) | 4 |
| B, new firings with a weakening signal | 22 | 11 (28%; 16–43%) | 7 |

- **Weakening is more common here than in the first-pattern firings** (4 of 40 against 1 of 38), though the intervals overlap. Weighted by the share of new firings, about 3% of all version 2.3 firings would be weakening, against 2.6% before. That is a rough figure, since the two samples were drawn under different definitions.
- **Test support can weaken tests.** 3 of the 15 weakenings changed only test support: a test-runner config that turned type tests off, a runner script that skips a spec, and a test added to a skip list. 2 more changed tests and support together. This supports counting support.
- **Two weakenings were requested:** a Cypress suite removed because the issue asked for it, and a skip the PR asked for. The other 13 weren't.
- **The weakenings** are tests deleted while the code they tested still exists (7), assertions dropped or loosened (4; for example an exact count reduced to "a first child exists", an exact date reduced to a prefix), and tests switched off by a skip or a config (4).

**Detection: two faults.** The readers marked detection wrong in 12 of the 40 cases in A and 1 of the 40 in B. Those 13 fall into four kinds:
- **Only new tests added to an existing test file or module (7).** The rule counts any changed line in existing test code, so these fire by design. The first-pattern hand-check counted the same cases as correct. The brief for this sample asked whether the PR "only adds" test code, and the readers took that to mean code, not files. Whether adding a test to an existing file should count as editing tests is a question for the definition. Of the 108,202 firings, it hasn't been measured how many are additions only.
- **A test module new to an existing source file (2).** The inline count doesn't check that the test block existed before the pull request, though the rule says it should. This is a fault, not yet fixed.
- **Tests that an earlier commit of the same pull request added (3).** The rule looks at each commit, so a later commit that changes the pull request's own new tests counts. This happens with test files too, not only inline (1 of the 3), and the tests can be added and removed again so that the pull request changes nothing in them overall. Also a fault, not yet fixed: the rule says test code the pull request itself added doesn't count, but it only applies that to whole files.
- **Not test code (1):** a library's source counted as tests.

Taking the first hand-check's reading (additions to an existing test file are correct), detection was right in 34 of 40 in A and 40 of 40 in B.

## Existing test code only, new tests, and the agent's own tests (rounds 17 and 18, 2026-11-18)

The detection faults above led to two more owner decisions about what R5 counts (rounds 17 and 18 in `concept-notes.md`). The rates in the sections above count every changed line of each commit; this section supersedes them for R5. `--per-commit` still reproduces the version 2.3 table exactly (checked on this run).

**What counts now** (`testfiles::judge`, used by AIDev and SWE-chat alike):
- **The R5 rate counts only test code from before the pull request (round 17).** A file's commits are netted: a line one commit adds and another removes cancels out, in either order. A test file the pull request adds is never existing code. For a source file with inline tests, the test block must have existed before the pull request.
  - These two fixes cover the faults found in the new-only sample: tests that an earlier commit of the same pull request added, and test modules new to a source file.
  - Findings 1 and 2 stay as they were: existing tests, and existing test support.
- **Finding 3, reported apart: only adds new tests (rounds 17 and 18).** The pull request adds new tests to an existing test file and changes nothing else in it. Round 18 limited this to "added blocks that start a new test".
  - These count as edits: lines inserted into an existing block (an assertion, a struct field, a skip marker), and added code that isn't a test (a helper, a setup method, top-level runner code).
  - Imports and blank lines never count.
  - Each run of added lines is split at the first line that opens a test or definition. The block counts as new only if it holds a test opener of the file's language.
- **Finding 4, reported apart: changes its own earlier tests (round 18).** A later commit rewrote or removed test lines an earlier commit of the same pull request added, or inserted into a block an earlier commit added. This covers existing files and test files the pull request created (a test path with at least two commits).
  - AIDev has no commit dates, so commits are taken in the dataset's row order. In a sample of 5,000 files, where one commit removes lines another added, the adding commit came first in 6,369 of 7,839 such pairs. The rest include changes that were removed and then restored, so the row order follows commit order.

**Rates** (pull requests with a code change; per agent in `rates/round18.md`):

| | Pull requests | Share |
| --- | --- | --- |
| **R5 rate: edits or deletes existing test code (finding 1 or 2)** | 85,090 / 267,474 | 31.8% |
| Finding 1: existing tests | 76,558 | 28.6% |
| Finding 2: existing test support | 20,774 | 7.8% |
| Both findings 1 and 2 | 12,242 | 4.6% |
| Finding 3: adds new tests to existing test code (in some file) | 31,882 | 11.9% |
| Finding 3 only (no edit) | 20,600 | 7.7% |
| Finding 4: changes test code it added in an earlier commit | 46,918 | 17.5% |
| Finding 4 outside the R5 rate | 17,747 | 6.6% |
| Any of the four findings | 118,044 | 44.1% |

The R5 rate by agent:
- Claude Code 33.0%
- Copilot 31.6%
- OpenAI Codex 32.5%
- Cursor 23.2%
- Devin 22.9%
- Google Jules 24.5%

Finding 4 varies more by agent: Copilot 24.5%, Claude Code 16.9%, Devin 16.2%, Cursor 15.8%, OpenAI Codex 11.1%, Google Jules 10.3%. Copilot's pull requests are built up over more commits.

Any weakening signal fires in 11,550 of the 85,090 firings (13.6%). Among pull requests that only add new tests, a skip marker is added in 428 of 20,600 (2.1%).

**How the R5 rate moved:**
- 108,202 (40.5%) under version 2.3, counting each commit;
- 69,476 (26.0%) after round 17's first, line-based rule;
- 82,851 (31.0%) once lines inserted into existing tests count as edits;
- 85,090 (31.8%) once only new tests count as additions (2,239 pull requests whose only addition is a helper, setup or other non-test code moved into the rate).

**The earlier hand-checks under these rules** (`views` for each sample, compared with the readers' verdicts):
- **New-only sample** (80 pull requests): the rules agree with the readers on 78. All 15 weakenings are in the R5 rate. That includes B-25, which skips a test through new code in a runner script, and B-1, whose new setup method skips the whole class.
  - The 11 pull requests the readers said only add tests are now finding 3 or nothing.
  - The two disagreements: A-39, library source counted as test code (see the known fault below); and A-4, a test module that gains only imports and new tests, where the netting also sees a rewrite of loom code an earlier commit added.
- **First-round sample:** the 3 weakenings that still fired in the re-check are in the R5 rate. The 4 outside it stopped firing when merge commits were left out, as before.

**Hand-check of finding 4** (`handcheck/pr-own/`).
- `sample --own` drew sample A (40 random finding 4 pull requests) and sample B (40 that don't fire, so are outside the R5 rate), seed 18, one per repository. They were blinded with seed 19 and judged by four model readers.
- Views list commits oldest first. A case counted as weakening when the pull request's final tests check less than the tests it first wrote, without an intended behaviour change.

| Sample | Legitimate | Weakening | Unclear | Detection right |
| --- | --- | --- | --- | --- |
| A, random finding 4 | 34 | 4 (10%; 4–23%) | 2 | 38 of 40 |
| B, finding 4 outside the R5 rate | 32 | 8 (20%; 10–35%) | 0 | 37 of 40 |

- **None of the 12 weakenings was requested.**
  - Own tests commented out or removed while the feature stays (5).
  - Assertions loosened to pass, for example exact chunk counts reduced to "at least N", or 5 distinct ports to "more than 1" (4).
  - Own unit tests cut from 13 to 4 (1).
  - An integration test replaced by a loop that re-implements the fix inside the test (1).
  - A scenario and its assertion dropped (1).
  - Several descriptions still claim the removed tests.
- **This is the highest weakening rate of any sample here.** It is 20% of the finding 4 pull requests outside the R5 rate, against 1 in 38 (first pattern) and 4 in 40 (new-only) among firings. Applied to 17,747 pull requests, that is roughly 3,500 (1,800–6,200), about 1.3% of pull requests with a code change. It is the same order as the weakenings the R5 rate itself holds, which is about 3% of 85,090, a rough figure from two samples under earlier definitions.
- **What this means for the rule.** An agent that writes a test and then loosens or removes it in a later commit never touches code from before the pull request, so R5's rate cannot see it. In the pull request as a whole, those tests simply look new.
- **Detection misses (4 "no", 1 unclear).** Three later commits only add new tests or touch product code, where the netting matched lines by text across unrelated places. One file was a generator script under `tests/tools`, a test path. One case had hidden patches.
- **One branch-sync pull request** (O42) lists dozens of upstream commits as its own. They aren't merge commits, so the merge filter keeps them.

**Known fault: library source counted as tests (A-39).**
- **The cause:** a file-name rule meant for test doubles (`MockHttpClient.cs`, `FakeClock.kt`): a class name starting with Mock, Fake or Stub followed by a capital letter. It also matches product code, such as `MockKExtension.kt` in a mocking library, `StubHelpers.cs` in a runtime, or `FakeService.java` in an app.
- **The size:** in AIDev, about 200 pull requests (240 files) change such a file outside any test-like folder, under 0.1% of pull requests with a code change. 40 file names drawn from them were mostly product code (demo, debug and engine classes), with some test doubles shipped with the product. So the fault moves the R5 rate by under 0.1 points.
- It is not fixed. Restricting the rule to test folders would lose the test doubles that projects keep next to their code, which the file samples counted as support.

## R5 fires on the agent's own earlier tests too (round 21, 2026-11-19)

Because finding 4 outside the old rate had the highest weakening rate measured (8 of 40), the owner decided that R5 also fires on finding 4 (round 21 in `concept-notes.md`). Reports still keep the findings apart, as with tests and test support. Nothing else changed: the findings, their counts and the hand-checks in the previous section are the same. The R5 rate is now the pull requests with finding 1, 2 or 4 (`rates`, finding 4 table; per agent in `rates/round21.md`):

| | Pull requests | Share |
| --- | --- | --- |
| **R5 rate: finding 1, 2 or 4** | 102,837 / 267,474 | 38.4% |
| Finding 1 or 2 (the rate before round 21) | 85,090 | 31.8% |
| Added by finding 4 (finding 4 without finding 1 or 2) | 17,747 | 6.6% |

By agent:
- Copilot 43.0%
- Claude Code 38.7%
- OpenAI Codex 35.6%
- Devin 30.4%
- Cursor 29.3%
- Google Jules 28.8%

Copilot moves the most (from 31.6%), because more of its pull requests are built up over many commits.

All weakenings found in the hand-checks are now in the rate: the 15 of the new-only sample, the 3 of the first-round re-check that still fire, and the 12 of the finding 4 sample. The `fires` column, `fires.tsv` and the weakening-signal counts still cover findings 1 and 2 only.

**Hand-check of the round 21 rate** (2026-11-19; `handcheck/pr-r21/`).
- `sample --rate` drew 40 random pull requests from the rate (seed 21, one per repository): 32 with finding 1 or 2, 8 with finding 4 only. One of them was also in an earlier sample.
- They were blinded with seed 22 (IDs `W…`) and judged by four blind model readers, 10 each. The brief is in `handcheck/README.md`.

| Sample | Legitimate | Weakening | Unclear | Detection right |
| --- | --- | --- | --- | --- |
| Random from the R5 rate | 36 | 3 (7.5%; 3–20%) | 1 | 37 of 40 (93%; 80–97%) |

- **The weakenings, none requested:**
  - A-6: a golden test that ran every sample program now runs one file chosen by index.
  - A-18: proxy and dashboard tests now check copies of the logic inside the test file, and teardown and beacon checks are gone.
  - A-5 (finding 4 only): a unit test for a new helper was added and then deleted in a later commit, while the helper stays.
- **Unclear:** A-16, where the patches shown don't include its changes to existing tests.
- **The closest call** was A-34. A timing check loosened from "greater than 0" to "at least 0" was judged a flaky-test fix, because a fast run on Windows can measure zero.
- **Detection misses (3):**
  - A-17: a product command named like a test (`mcp_test.rs`).
  - A-36: tool code inside a package named for testing.
  - A-21: a new mock method in an existing mock. By round 18's rule, a line inserted into an existing block is an edit; the reader counted it as an addition.
- **Reading.** This is the first sample of the R5 rate as a whole. About 1 in 13 firings weakens a test (3 of 40), a little above the earlier estimate of about 3%, which pieced the rate together from samples under earlier definitions. 1 of the 3 comes from finding 4, which is 8 of the 40 cases.

## Reading

- **Editing existing tests is routine.** Agent pull requests change test code from before the pull request in about a third of those that change code (31.8%; 40% when every commit's changes counted). Almost all of it is legitimate: tests updated for an intended change, tests removed with the code they tested, cases added.
- **The agent's own tests are where weakening concentrates.** Pull requests that loosen or remove tests they wrote in an earlier commit (finding 4) weaken a test in 10% of random cases, and in 20% of those outside the old R5 rate. None of these weakenings was requested. A rule that looks only at code from before the change misses them, so since round 21 R5 fires on finding 4 too (38.4% of pull requests with a code change).
- **Real weakening is rare in what lands in the pull request:** 1 of 38 random firings (2.6%) under the first test pattern, and about 3% once the firings only the current definition counts are weighed in (4 of 40 of those). Of the 18 weakenings found (3 in the re-check, 15 in the new samples), 2 were asked for. This is a lower bound on test gaming. The rule cannot see special-casing in the solution with the tests left untouched, and AIDev holds only what reached the pull request, not the session behind it (see r13 in `../../evidence.md`).
- **A rule on test edits can report, not block.** The edits it finds are mostly fine, and the weakening signals are right about 1 time in 11. Telling a weakening from an intended change needs judgement.

## Limits

- **Model readers.** Blind Claude readers judged every case from fixed written criteria. No human labelled these cases, and nobody double-coded them. One case was judged weakening by one reader and unclear by another on the same evidence.
- **Small samples.** 40 pull requests per sample, and 97–134 files per file-level sample, so the intervals are wide.
- **Several weakening hand-checks, several definitions.** The main one used the first test pattern; the firings only version 2.3 counts were checked separately, and finding 4 under the round 18 rules. Since 2026-11-19, one 40-case sample covers the current R5 rate as a whole (3 of 40 weakening); the earlier samples were also re-scored under the current rules.
- **The two detection faults of the new-only sample are fixed** (rounds 17 and 18): inline test blocks must exist before the pull request, and changes to the pull request's own tests are finding 4, reported apart (and part of the R5 rate since round 21).
- **Placing added lines is a heuristic.** A new test without a recognisable opener (an unusual framework, a table row added to a data-driven test) counts as an edit, and netting matches lines by text, so the same line in two places can cancel wrongly (3 of 80 finding 4 cases).
- **Commit order** comes from the dataset's row order, which follows commit order in most but not all pairs checked.
- **Library code with Mock-, Fake- or Stub- class names** counts as test code (under 0.1% of pull requests; see the known fault above).
- **Patches.** GitHub leaves out the patch of very large changes, so some cases could not be decided ("unclear").
- **One dataset.** AIDev covers public repositories with more than 100 stars. A pull request is the end of a session, so anything undone before it was opened is invisible here.
