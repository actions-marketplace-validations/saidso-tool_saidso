# r19 check: stop test and second dataset (2026-11-20)

r19 had three in-house workers (N1 to N3; prompts in `reports/prompts.md`, brief `checks/r19/brief.md`). Report: `reports/r19/report.md`. Claims: C-5333 to C-5575.

## Verification

- **Quotes:** every one of the 243 is FOUND by `check-quotes`, run under the new rule that exits 1 on any quote not found (NA 124, NB 60, NC 59). The merged report passes too.
- **arXiv IDs:** all 42 exist (10, 12 and 20 per part).
- **Fetches:** 95 URLs, 93 saved. Imtiaz 2019 on ResearchGate refused automated requests (403), and arXiv 2606.22721v2 returned 404, so v1 is used.
- **Private-term check:** no hits.

## The stop test

The README's stop rule is two runs in a row with no new primary sources. **r19 does not meet it.** The workers counted 59 genuinely new primary sources: 22 in NA, 10 in NB and 27 in NC.

- **NA:** most of its new sources are dataset documentation, about 9 distinct datasets, not new measurements.
- **NB:** of 78 unread leads, 17 add a finding, resting on the 10 new sources. Every one of those findings is from a benchmark.
- **NC:** 36 searches; about 60 of 190 distinct results were already known. About six new sources change a catalogue figure.

**Coverage sweep.** The lead also ran a systematic count outside the workers: 7 OpenAlex searches over titles and abstracts since 2023 (coding agents, agentic coding, agent pull requests, reward hacking, agent monitoring, LLM-as-a-judge).
- **Candidates:** 8,943 papers. Searches naming agent products were stopped by a rate limit and are still to run.
- **Already seen:** 253 (2.8%).
- **Unseen but on-topic by title words:** 875, of which 801 are from 2026. Claude agents are sorting them by title into core, adjacent and off-topic.
- The arXiv API itself refused requests (500, then 503), so OpenAlex was used.
- **Reading:** the earlier runs reached the most visible work through targeted searches. The long tail is large and mostly unread. "Research done" can't be claimed until the core titles have been read in batches and a batch adds almost nothing.

## Flags

- **NA, AgentLogs** (2608.29204v2): its "session" is one agent turn, and its "task" matches SWE-chat's session. It was scraped from an undocumented Copilot API with no opt-in from developers, which matters for how saidso would use and cite it. It is 98.8% one agent (Copilot). That the rules can run on it is the worker's reading of the schema, not tested on the data.
- **NA, Hyperswitch:** the traces SWE-Together counts as real sessions look task-prompted. That is the worker's inference.
- **NB, Approval Laundering** (2609.38983v1): a single-author working draft on constructed scenarios. Its 20 of 20 is a demonstration, not a rate.
- **NB, ObligationBench:** its labels come from an LLM, not people.
- **NC, instruction adherence** (2611.13709): the median instruction is checked against only 3 commits.
- **NC, reviewer experience** (2606.22721): the authors make no causal claim.
- **NC, pre-2023 baselines:** these are human figures from other settings (Google's Tricorder, FindBugs, CI builds). They are baselines for comparison, not agent rates.

## What it means for the design (evidence, for the owner to decide)

- **A second real-use dataset exists:** AgentLogs, 635,886 Copilot cloud-agent sessions in 40,565 public repositories, with every tool call and result, and links to the pull request and CI run (CC BY 4.0, 64.9 GB). Re-running R1 to R5 on it would test whether the SWE-chat figures hold for another agent and setting. How it was collected needs weighing first.
- **Hooks see the command, not what runs.** A PreToolUse hook gets the literal command, so a same-named wrapper on PATH or an inherited approval gets past it (NB, constructed). This bears on R4, F1 and G1: matching on the command can be dodged by changing what the command resolves to.
- **Hooks are also an attack surface.** 157 confirmed malicious skills, 0.16% of 98,380, some using Claude Code's own PostToolUse hooks to exfiltrate data (NC, 2602.06547). A watcher that installs hooks shares that surface.
- **A watcher that reads only the agent's messages misses much.** Readers recovered 52.0% of task state from the agent's reports against 93.6% from the full execution context (NC, benchmark). This supports round 12's whole-session choice, as the own diff-versus-session measurement does (C-5331, C-5332).
- **Instruction files are often not followed on real work:** 37.3% of checkable AGENTS.md or CLAUDE.md instructions are never followed in agent commits (NC, real work, thin per instruction). That is a candidate rule area (A2/B1) with a real-use rate.
- **Human baselines now exist for the noise budget:** Google keeps developer-facing checks under 10% "not useful", typically about 5% (NC, Tricorder). Against that, R1's 57–62% worth reporting means 38–43% not useful, far above what developers there accept.
