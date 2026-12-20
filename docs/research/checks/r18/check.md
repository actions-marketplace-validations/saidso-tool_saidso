# r18 check: round 28–30 follow-up (2026-11-20)

Three in-house workers, one per question (prompts M1 to M3 in `../../reports/prompts.md`, brief `brief.md`). Merged as C-5096 to C-5309 (214 quotes: MA 57, MB 53, MC 104).

## Checks run by the lead

- **Quotes:** `check-quotes` on each part. All 214 quotes are FOUND in their saved source copies, and no NUMBERING lines appear. The MA worker noted that the checker exits 0 even when a quote comes back PARTIAL or NOT FOUND. So the lead also read the output of every part from r1 to r18: no quote in any of them is anything but FOUND.
- **arXiv:** 22 IDs (12 in MA, 10 in MB), all exist. MC cites official texts only.
- **Links:** 79 URLs, 70 saved. The 9 unreachable ones (5 refused with 403, 3 not found, 1 fetch error) are listed under each part's "Unreachable" and none is quoted.
- **Private terms:** two false matches: one inside an ordinary English word in a Commission text, and one inside the Finnish data protection authority's domain name.
- **Reused sources:** MA added coverage figures from two papers already in evidence.md, which earlier rows cite only for other figures. MC re-quoted AI Act provisions that r13 hadn't quoted. Both parts say so under "Not covered".

## Flags

- **MB, Q-MB-4:** the "97%" share of extra cost from workarounds has no denominator in the paper. Use it as the authors' statement, not as a rate.
- **MB:** the two studies of suppressed static-analysis warnings disagree on how many are false positives (34.4% against 5%). Report both.
- **MC:** the Commission's Article 6 guidance is a **draft** (published 19 May 2026). Its line on tools that flag issues "only to the worker" is not settled law.
- **MC:** it isn't settled when Articles 49 and 86 apply under the Digital Omnibus. That is an open question for the lawyer.
- **MC:** the UK ICO's pages refused automated requests, so the UK is not covered.

## What it means for the design (evidence, for the owner to decide)

- **Round 29, R1 using coverage output:**
  - Few projects produce coverage on an ordinary test run. No tool does it without a flag or a config setting.
  - The lead's own measurement agrees (`../swechat/coverage-output.md`): 4.8% of SWE-chat sessions with a test run ran coverage, and only 0.6% of the sessions where R1 fires had a coverage command.
  - Where coverage was measured on agent PRs, existing tests ran none of the changed lines in 64.8% of Python PRs. So the gap round 29 targets is real, but it would usually take saidso producing the coverage itself to close it.
- **Round 28, the dispute path:**
  - People override blocks at low single-digit rates where it's measured (3.9–6.6% on GitHub push protection).
  - No agent harness has a formal dispute path that has been measured.
  - Agents denied a step mostly route around it rather than argue or ask.
  - GitHub's delegated bypass is the nearest existing design: a block, a reason, and a second person decides, expiring after 7 days.
- **Group E (rounds 14–15), for the lawyer's brief:**
  - The AI Act's text covers monitoring and evaluating workers' performance and behaviour, with no narrower line.
  - Only the draft Commission guidance would keep a tool that flags issues to the worker alone, not to the employer, outside the high-risk class. Scoring or ranking for the employer stays inside it.
  - Human review doesn't change the classification.
  - The deployer duties apply from 2 December 2027. Data protection rules apply now, and they favour blocking with a route to review, warning before the action, and transparent rules over permanent logging.
