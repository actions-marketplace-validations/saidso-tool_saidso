# r22 check (Gemini report, no share link), 2026-12-17

Report text: `reports/r22/saved.md` (readable copy `reports/r22/report.md`, the same text; 7,432 chars). Angle, as the text gives it: a final sweep of coding-agent guardrails (hooks, sandboxes, AI PR reviewers) and real-world evidence for saidso's failure types. Claim-level detail is in `checks/r22/part-A.md` (66 rows, whole report). Evidence rows C-6355 to C-6420.

This replaces a first check written on 2026-12-16 that tested only links and arXiv IDs. That check also declared the stop signal reached and drew conclusions for M1–M3 from unchecked claims.

## Provenance

- **Source:** the Gemini app (the owner says Gemini 4 Neon; the first check file said "Argon 4 Gemini Desktop App"), pasted on 2026-12-16. **No share link was kept.** The prompt was added to `reports/prompts.md` on 2026-12-17. Against it: the summary drops the verbatim quote and the real-world/synthetic label that the prompt required for every claim, and it doesn't flag Martian's figures as vendor-run, which the prompt also required. The prompt's question 2 (alert fatigue, disable rates, hook bypasses) is answered, partly wrongly (errors 1, 4 and 5).
- **Not the full report.** The saved text is a condensed summary: it cites about a third of the 70 URLs in `reports/r22/urls.txt`, and its headings ("Proposed by Report") are someone's summary of Gemini's output, not Gemini's own. The full text has not been saved. The original paste, with its status note, is kept outside the repository with the owner's local working data.
- **Edited on 2026-12-17:** the files were renamed to `saved/r22.md` and `r22.md` (the convention), and a status note at the top ("LINK & ARXIV VERIFIED … `evidence.md` merge not run") was removed. It was not report text, and it is now out of date. Nothing else was changed.

## Duplicate check

SHA-256 (whitespace-normalised) `3741ef96b0c8fb72…`: no match with any earlier report.

## Links and IDs

- **Links (`links.tsv`, from `check-links`):** 70 cited; 67 returned 200. Not 200: Check Point's CVE-2025-59536 write-up (429, rate limit, again on two later tries), the Codex Guardian policy template (429, then fetched), and OX Security (202, bot challenge). `cursor.com/docs/hooks` and `cursor.com/docs/cloud-agent` now redirect to `docs.grok.com`.
- **arXiv (`arxiv.tsv`, from `check-arxiv`):** 14 IDs, all exist. 9 were already in `evidence.md` from earlier runs (r4–r21); 5 are new (2610.29129, 2611.07483, 2611.22245, 2611.26942, 2612.13980).
- **Sources fetched:** `fetch-sources` on the URL list, plus `extra-urls.txt` (8 full texts the check needed: HTML versions of papers cited by abstract page, Codex issue #20204, which r22 cites but leaves out of its URL list, and Martian's README). `codereviewbenchmark.com` is rendered by script, so its saved copy was empty (51 bytes). The page was rendered in a browser on 2026-12-17 and saved as `sources/codereviewbenchmark.com_rendered.txt`; `sources/index.tsv` points to that copy.
- **The first check's files** (`links.tsv`, `arxiv.tsv`) were UTF-16 with CRLF, written by PowerShell rather than the tools. They were replaced with the tools' own output.

## Verdicts (66 claims)

| Exact | Roughly right | Not in source | Contradicted | Unverifiable |
| --- | --- | --- | --- | --- |
| 36 | 11 | 4 | 4 | 11 |

Counted by the merge rule (most severe bolded verdict). Every quote in `part-A.md` (76) was matched mechanically to its saved source copy. The 9 papers already in `evidence.md` were checked again only where r22 words them differently.

## Most important errors

1. **Martian leaderboard figures can't be reproduced.** All seven per-tool precision/recall rows (Claude 71.4/53.3, Bugbot 72.7/47.0, Codex 74.3/46.5 and so on) and the "33.7% to 59.5%" recall range come from an undated snapshot of a leaderboard that recomputes over "last month". The figures are in none of r22's sources and not in Martian's paper (Table 5 runs .302–.499). On 2026-12-17 the live page gave different values for every tool.
2. **Tang et al.: S7's cause is misattributed.** r22 says inaccurate self-reporting is "driven by 41.01% Premature Action (C3)". In the paper, 41.01% is the most common cause of S1 (wrong project diagnosis).
3. **"Not found" that earlier runs found.** Benchmark detection rates for test tampering are in `evidence.md` (ImpossibleBench C-2420, Baker C-573, Bergen C-506), and Baz's primary docs are too (C-2901, C-2902). Rates on real work are still missing; that part of r22's "not found" stands.
4. **Bypass class (a) is partly wrong.** Codex #38318 is about execpolicy rules, not hooks. #20204 is a hook-coverage gap, not a headless path. Cursor's cloud agents run hooks except in early read-only turns. Only #25875 is a hook that never fires in headless mode.
5. **Four CVE IDs are in no source:** CVE-2026-25723, -25725, -33068, -88968. The CVE-to-case mapping is "17 case groups, 12 map to 16 CVE records", not 17 flaws mapping to 16 CVEs.
6. **"Constraint attenuation up to 85%"** is second-hand: 2611.07483 cites Li and Wang (2026), a finance-governance benchmark.
7. **ArmorCode's `@unittest.skip` "blocked" incident** is a retrospective mapping of public incidents against today's rules, not a live block.
8. **The Augment `auggie` CI command** is in no cited page. **"Multi-agent evasion incidents (METR)"**: the cited page lists monitoring research, not incidents.
9. **Possible double count:** "Cursor Hooks" and "Grok Build Hooks" are listed as two products, but Cursor's hooks page now redirects to the Grok Build page r22 cites.

## Flags

- **Same source counted twice:** the leaderboard rows and the 518K-PR "silence" finding (2611.26942) are both Martian's. The paper is funded by Martian, and two co-authors work for vendors it ranks.
- **Conclusions built by combining datasets:** r22 joins Martian's ">50% zero human activity after bot review" (merged PRs; activity, not dismissal) with Chowdhury et al.'s abandonment rates (281 CRA-only PRs in AIDev) to argue for "zero style nitpicks". Neither study measures nitpicks or alert fatigue.
- **Vendor-stated:** Bugbot ~90 s and >79% resolved, CodeRabbit's formal proofs and sandbox, PR-AF and Unblocked benchmark results (self-run).
- **Questions answered "not found":** five tools, Baz, uninstall rates, hook precision/recall, test-tampering detection. Two of these are wrong (see error 3).

## Design proposals in the report (not adopted)

r22 ends with "Five Design-Decision Shifts". These are Gemini's proposals, not evidence, and none is a decision. Design is the owner's call. Where they lean on this check:

1. Supervise hand-offs out of band, not with `SubagentStop` alone: rests on rows that hold (SDK ignores `block`; the parent doesn't see subagent calls).
2. Anchor "done" outside `Stop` hooks and LLM judges: the SDK row holds; the "driven by premature action" support does not (error 2).
3. Enforce test integrity at the OS/git-diff layer: the `Write|Edit` Bash-write gap holds. saidso's R5 already covers shell edits of existing tests (adopted in round 33; C-5312).
4. Restrict PR gating to linked-issue scope with zero nitpicks: rests on the combined-dataset inference flagged above.
5. Run as an external fail-closed supervisor that ignores repo-local hook config: the bypass rows that hold support it (#25875, the `ask` bug, exit-1, approval binding); error 4 narrows class (a).

## What is new for saidso

Little, and nothing that contradicts a decision already made:

- **New primary sources:** 5 papers (handoff identity, 2612.13980; signed handoffs, 2611.07483; worker-to-lead evidence loss, 2611.22245; Martian's 518K-PR study, 2611.26942; reward hacking via representation engineering, 2610.29129) and 2 security write-ups (Shellbits approval binding, Cytex SOCKS5 bypass).
- **Holds and is useful:** the Agent SDK ignores `block` on `Stop`, `SubagentStop`, `TaskCompleted` and `TeammateIdle`; `Write|Edit` matchers miss Bash writes; subagent tool calls are invisible to the parent; Codex `exec` can skip user hooks; Cursor's auto-review ignores a hook's `ask`. All are documented product behaviour or bug reports, not rates.
- **Repeats:** Tang et al., rejected-PR studies on AIDev, METR's reward-hacking post.

## Stop signals

- **Nothing new:** most of r22 repeats sources already in `evidence.md` or rests on vendor pages and a moving leaderboard. The new papers add mechanisms, not real-work rates.
- **Unmeasurable:** the gaps it names (reviewer uninstall rates, hook precision/recall on real work) are the same ones `evidence-gaps.md` rows 9, 10 and 13 already mark as own-measurement or people work.

Claude's recommendation, for the owner to decide: r22 alone doesn't justify another desk run on these topics. Worth doing instead: save the full report text.

## Open (needs the owner)

- The full report text, or a share link, if the Gemini app still has it; then rerun this check on the parts the summary dropped.
