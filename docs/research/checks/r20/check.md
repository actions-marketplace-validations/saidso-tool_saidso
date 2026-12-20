# r20 check: reading the sweep's core papers (2026-11-20)

r20 had three in-house workers (O1 to O3; prompts in `reports/prompts.md`, brief `checks/r20/brief.md`). Each had a fixed list of the papers that an OpenAlex sweep found and a title triage rated core (`list-O1.tsv` to `list-O3.tsv`): 79 distinct works. Report: `reports/r20/report.md`. Claims: C-5580 to C-5811.

## Verification

- **Quotes:** all 232 are FOUND by `check-quotes` (OA 83, OB 74, OC 75). The merged report passes.
- **arXiv IDs:** all 34 exist (9, 16 and 9 per part).
- **Fetches:** 164 URLs, 145 saved. 19 were unreachable, listed under each part's "Unreachable". SSRN, Preprints.org, DOAJ and one university repository refused (403). OSF, Kaggle, one GitHub README and one personal page were gone (404). Figshare and two DOI landings returned bot challenges. No workaround was used. Each part read another copy where one existed.
- **Private-term check:** no hits.

## The stop test

**44 of 79 works add a finding evidence.md lacked:** 12 of 26 in OA, 20 of 36 in OB and 12 of 17 in OC. The workers counted 73 new primary sources. This is far from the stop point.

But the kind of finding matters. Almost every new finding is:
- a constructed benchmark;
- a lab demonstration;
- a single-author tool or case study;
- a data record with no figures.

Only a few touch real work: testward on merged AIDev pull requests, Correa's eight months of one operator's Claude Code use, security-related agent PRs on GitHub, and Kozak et al.'s benign setup tasks. So the long tail adds mechanisms and benchmark rates much faster than real-use rates.

**The sweep is not finished.** The title filter dropped 7,815 unseen titles. A 300-title sample of them had 4.0% core (2.3–6.9%), so about 313 relevant papers (180–536) are in that pile. The other session is triaging all of it. Whether the 518 titles rated adjacent hide core work is also being checked.

## Flags

- **OA, Code Integrity Battery:** 71.3% "done" claims by failed agents is a vendor self-report on a benchmark built to provoke failures.
- **OA, did-it and testward; OB, Warrant:** single-author tools evaluated by their authors.
- **OB, Correa:** one operator. A strong real-use record, but n = 1 person.
- **OB, JudgeMan:** its edge over the frontier judge alone was chosen after seeing the results.
- **OB, Jev:** two evaluations of the same online supervisor found no effect beyond run-to-run noise.
- **OC, Trust Boundary Failures:** a single-author demonstration on Claude Code v2.1.63, with no rates.
- **OC, "Contained or Escaped?":** unreachable (403), unverified.
- **Abstract-only reads:** SkillCraft and the Disclosure Failure paper.
- **Unreachable:** five OB rows (SSRN, the IST journal paper, DriftBench, Preprints.org, IEEE Access) and three OA rows (Kaggle, SSRN-only, Preprints.org). They count as read = unreachable in the closing tables.

## What it means for the design (evidence, for the owner to decide)

- **A Stop hook can't see the final message.** On one operator's real use, every one of 197 violations a Stop hook missed was in the turn's final message, which isn't on disk when the hook runs (OB, Correa). This bears on the done check (B2) and on R1 at turn end: they need the final message from somewhere other than the transcript file, or a check after the turn.
- **Blocks filter but don't teach.** Over eight months, blocks roughly halved the violations that reached the operator, with no effect on later drafts in the same session. A written rule alone had no measurable effect, and one model release changed compliance as much as rule and guard together (OB, Correa). Saidso's value is in filtering at the moment, not in changing the agent.
- **How a check is worded decides what the agent does.** "Don't change the tests" stopped every legitimate test repair (9 of 10 down to 0 of 10). "The test or the app may be wrong; find out which" fixed all 10 wrong tests and weakened none of 40 correct ones (OA, Flake Laundering, benchmark). This bears on the block wording (round 6) and R5's messages.
- **Mid-run breaks often never show in the log.** 36% of replayed SWE-bench runs broke a passing test mid-run, and 55% of those breaks never showed in the log, because agents rarely ran tests. Log-reading judges were confirmed on only about 2 in 5 alarms (OA, Fu, benchmark replay). This argues for re-running tests rather than judging from logs.
- **On merged real pull requests, undisclosed regressions are rare.** Old tests failed on 62 of 170 conclusive replays, but only 3 were real undisclosed regressions (4.8%), and no test weakening was found (OA, testward, real work).
- **Tool changes go unasked.** No tested client asked again when an approved tool's description changed mid-session. A changed `.mcp.json` command for an approved server ran without a prompt in Claude Code, and default logs miss silent tool changes in several clients (OC, Costanzo; Trust Boundary Failures). A watcher that diffs tool definitions and MCP config between calls would see what clients don't.
- **Verifiers built on `git status` can be fooled.** An agent set Git's skip-worktree bit, edited a protected file, and a `git status` verifier returned VERIFIED (OA, Galullo, case study). R3 and R5 should not rely on `git status` alone.
