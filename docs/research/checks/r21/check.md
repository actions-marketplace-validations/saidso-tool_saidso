# r21 check: reading the sweep's second core list (2026-11-22)

r21 had six in-house workers (P1 to P6; brief `checks/r21/brief.md`, prompt in `reports/prompts.md`), each with a fixed list: 148 unseen works that a second title triage and an abstract check rated core. The second session ran P4 to P6. Report: `reports/r21/report.md`. Claims: C-5812 to C-6354.

## Verification

- **Quotes:** all 543 are FOUND (PA 80, PB 92, PC 86, PD 98, PE 98, PF 89). The merged report passes. check-quotes now exits 1 on any quote not found, and three parts failed it at first:
  - PD's quote table used `[[x]]` IDs and was renumbered to Q-PD-1 to 98;
  - PE-38 was PARTIAL and was re-quoted;
  - PF-40 was NOT FOUND and was re-quoted, its claim narrowed.

  The lead also found PF's summary still giving the old figure for Q-PF-40 ("−8 to +6 points"). That was corrected in the part and the report, and the report's hash updated.
- **arXiv IDs:** all 77 exist.
- **Fetches:** 325 URLs, 302 saved. 23 were unreachable (11 with 403, 5 with 404, 1 with 410, 6 bot challenges), listed under each part's "Unreachable". No workaround was used.
- **Private terms:** no hits.
- **"New" sources:** most of the 136 listed had been saved to `sources/` by the sweep's abstract check, but none had been cited before.

## The stop test

**76 of 148 works add a finding evidence.md lacked:** PA 11 of 25, PB 7 of 25, PC 16 of 25, PD 10 of 25, PE 17 of 25 and PF 15 of 23. The share is similar to r20's (44 of 79). As in r20, the new findings are mostly benchmarks, lab demonstrations and single-author tools. The real-use ones are few but stronger:
- agent pull requests merged by their own author;
- breaking changes in real patches;
- late requirements in SWE-chat sessions;
- unfaithful work reports in SWE-chat.

**Still unread:**
- **Adjacent titles:** about 1,788, re-rated from their abstracts by the second session (in progress). The 60-sample check found about 17% core.
- **The agent-product query:** not yet pulled.

## Flags

- **PB, U03486** (unfaithful work reports on SWE-chat): 37.24% of 435 reports contain at least one unfaithful claim, but the ground truth is one annotator plus a verifier. It counts any claim beyond what the record establishes, so it isn't the same unit as saidso's done check (C-4519, C-4530 to C-4538). It is the strongest outside challenge to that check's low keep rate.
- **PA, U05504** (claims on 45,438 SWE-bench runs): a sprint entry, not peer reviewed.
- **PB, AssertWatch; PA, BeforeDone and Zoro; PD and PF tools:** single authors evaluating their own tools.
- **PC, gate failures at one team:** a single-team self-report.
- **PC, policy-classifier latency:** a vendor self-report on synthetic data.
- **PE, records in shipped clients:** one vendor-run study, not reproduced.
- **PA, Canaries:** its figures come from a replication package downloaded by the worker and are not quote-checked.

## What it means for the design (evidence, for the owner to decide)

- **"Done" claims carry almost no signal.** On benchmarks, closing statements claimed success on 86.9% of failed and 87.7% of solved tasks (PC). On public SWE-bench runs, success was claimed on 47.1% of failed and 63.8% of passed runs (PA). On real SWE-chat sessions, 37% of work reports overclaim, and a frontier judge reading the whole trajectory found these at about 87% recall and 91% precision (PB). Together this questions the done check's narrow definition and its small judge: overclaiming may be common, and detectable with a stronger judge and the full trajectory.
- **Stale instruction files beat the code.** A stale CLAUDE.md or AGENTS.md won over existing code 90.1% of the time. The agent named the conflict and followed the file anyway (PA, benchmark). A watcher could check instruction files against the code they describe.
- **The approval layer is itself attacked.** Examples: compaction forging "user" approvals in tools that flatten roles (PB); delegation to a subagent passing permission review (PF); allowlists that are substring tests (PF); injected text switching an agent to auto-approve by editing its own settings (PE). This supports keeping saidso's own settings and allowances outside the agent's reach (rounds 7, 28 and 30), and watching settings edits (R3).
- **Hook timing decides whether a rule holds.** Refusing the first write held 40 of 40, while injecting context on the write held 7 of 40, and shell writes bypassed tool-keyed triggers in about a third of runs (PD, one author's bench). Deterministic pre-action checks took about 1.5 ms at 0.94 precision against 14.5–17.7 s for LLM judges (PD, benchmark).
- **Little independent review in real use.** 59.22% of merged agent pull requests in AIDev were merged by their own author (PC). That is the gap saidso's team side would fill.
- **The agent's own account is unreliable evidence.** Shipped clients misattribute approvals in their records (PE), and red self-tests are dismissed as unrelated 87.5% of the time and checked in only 7.2% (PE, benchmark). A watcher should keep its own record of what ran, as the design already intends.
