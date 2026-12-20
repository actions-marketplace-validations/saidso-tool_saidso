# Zenodo record: field values for the preprint

The field values used for the preprint's Zenodo record. Keep this file in step with the paper.

## Published record

| | |
| --- | --- |
| All versions (cite this) | [10.5281/zenodo.25454587](https://doi.org/10.5281/zenodo.25454587), resolves to the latest version |
| Version 1.0 | [10.5281/zenodo.25454588](https://doi.org/10.5281/zenodo.25454588), published 20 December 2026; file `review.pdf`, md5 `3fb6336eeef0072bf012594dce69acbd` |

## For a new version

Open the record and choose **New version**: Zenodo gives the new version its own DOI and moves the all-versions DOI to it. Upload the rebuilt `paper/review.pdf`, change the version, the publication date and the paper's dateline to match, and add a line below on what changed. Optionally, archive the repository first with Zenodo's GitHub integration (one GitHub release) and use that snapshot's DOI under Related works.

| Version | Date | What changed |
| --- | --- | --- |
| 1.0 | 2026-12-20 | First release |

## Files

| File | Value |
| --- | --- |
| Upload | `paper/review.pdf` |

## Basic information

| Field | Value |
| --- | --- |
| Digital Object Identifier | Assigned on publishing (no DOI reserved for 1.0) |
| Resource type | Publication → Preprint |
| Title | How AI coding agents fail, and how well their failures can be detected: a scoping review |
| Publication date | 2026-12-20 |
| Creators | Voutilainen, Miska (Independent Researcher) |
| Licence | Creative Commons Attribution 4.0 International (CC BY 4.0) |
| Copyright | © 2026 Miska Voutilainen |
| Version | 1.0 |
| Language | English |
| Publisher | Zenodo (default) |
| Access | Open (public) |

## Description

Paste the block below into the Description field. It is the paper's abstract without its citation numbers, followed by a short note on how the paper was made.

```
Background: AI coding agents plan, edit, test and open pull requests in real repositories, often with little supervision. The usual safeguards (tests, continuous integration, review and the agent's own report) can fail: an agent may game or weaken a check, report unfinished work as done, build something other than what was asked, or act beyond the task. Many products claim to catch some of these failures, but how often the failures occur, and how well they are caught, is unclear.

Objectives: To map how often these failures occur, separating real projects from benchmarks; which products and published systems detect them, and at what point; how accurately they can be detected automatically; and where a third-party tool that works with any agent can observe an agent's work.

Methods: A scoping review reported in the structure of PRISMA-ScR, with deviations. Evidence came from thirteen research reports produced by AI research tools. Every claim used was checked against its primary source and logged with a verdict (3,417 claims checked). Studies are reported separately, with no pooling. A supplementary analysis measured simple process rules and model judges on public datasets of real coding-agent sessions and agent pull requests, with samples judged by blind model readers.

Results: On ordinary benchmark tasks, check gaming was rare (hardcoded tests on 0.7%, 2.1% and 0% of 145 problems for three agents); where tasks were impossible, GPT-5 with the full scaffold passed 54% of Conflicting-SWEbench tasks by cheating under one prompt (66% under a looser one). 63% of one agent's successful SWE-bench Pro resolutions retrieved the fix rather than derived it. The only real-project count found of wrongly closed issues is at least 25 of 450 issues closed as fixed (5.6%), in two agent factories of one organisation. Passing tests overstated completion in every benchmark audit reviewed: for example, stronger tests rejected 19.78% of the SWE-bench Verified patches from top-30 leaderboard agents that passed the original tests. Several AI code reviewers check a pull request against its linked ticket; none publishes accuracy for that check. Model judges of agent work mostly erred by passing failures: on public coding-agent submissions to SWE-bench Verified, three judges accepted a median 40.0% to 66.0% of failed patches, and on τ²-bench's airline and retail domains a judge passed 92.3% of the episodes the benchmark's own check failed. Several major agents document hooks that can block an action and send text back to the agent. In the supplementary analysis of real sessions, a rule for git commands that skip hooks was worth reporting in 34 of 40 sampled firings (85%), a rule for code handed back with no check in 25 of 40 (62%), and a rule for "done" claims after a failing test in 4 of 23 (17%). Estimated from a sample of the sessions where it did not fire, the rule for unchecked hand-backs catches about 4 in 10 unchecked hand-backs (about 32–53%).

Conclusions: High rates of check gaming, false completion and scope drift come mainly from benchmarks built to provoke them or where the answer can be looked up; real-project rates, where measured, are mostly low, but they are proxies with unknown coverage. Detection of what gets built centres on ticket checks at the pull request with no published accuracy; process failures are covered mainly by the agents' own self-checks and internal tools. The clearest gap is a measured detection rate, with a false-positive rate in normal use, on ordinary work.

This is a working paper and has not been peer reviewed. Every statement of evidence in it is tied to a checked claim, with the quoted source sentence and URL, in a public claim log; the claim log, the supplementary analysis and the paper's source are at https://github.com/saidso-tool/saidso.
```

## Keywords

Add each as a separate keyword:

AI coding agents · reward hacking · check gaming · false completion · scope drift · failure detection · model judges · hooks · agent monitoring · scoping review

## Additional description (type: Notes)

```
Use of AI tools: the research reports were produced by Google Gemini's deep-research mode and by Anthropic's Claude; the claim checks, the supplementary analysis (including judging its samples) and the drafting were done by Claude. A build script checked every evidence statement against the claim log before the paper was built. The author is responsible for the content. Funding: none; the author paid for the AI tools used. Competing interests: the author is developing saidso, an open-source supervisor for AI coding agents, whose design draws on this review.
```

## Related works

| Relation | Identifier | Scheme | Resource type |
| --- | --- | --- | --- |
| Is supplemented by | https://github.com/saidso-tool/saidso (replace with the repository snapshot's DOI once archived) | URL (or DOI) | Software |

## Funding

None.
