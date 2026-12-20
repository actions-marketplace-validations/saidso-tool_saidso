# r17 check: missed 2026 work on detection (2026-11-20)

Brief: `checks/r17/brief.md`. Prompts: `reports/prompts.md`, "Missed 2026 work on detection (r17)". Four in-house workers, one per area where the coverage audit (`checks/coverage-audit.md`) found likely missed 2026 papers.

| Part | Angle | Quotes | Check |
| --- | --- | --- | --- |
| `part-LA.md` | L1: agents claiming work is done, and acting on a finding | 86 | All FOUND, no numbering problems (rerun by the lead); 21 arXiv IDs, all exist |
| `part-LB.md` | L2: how reliably a judge model detects agent failures | 93 | All FOUND, no numbering problems (rerun by the lead); 15 arXiv IDs, all exist |
| `part-LC.md` | L3: speed and cost of checks inside an agent's loop | 87 | All FOUND, no numbering problems (rerun by the lead); 18 arXiv IDs, all exist |
| `part-LD.md` | L4: group F in the wild: destructive, out-of-scope and injected actions | 101 | All FOUND, no numbering problems (rerun by the lead); 15 arXiv IDs, all exist |

The lead spot-checked headline claims in each part against their quotes; all matched.

## Flags

- **Several audit figures were wrong once the papers were read** (the audit took them from search summaries): "destructive about 14% in bug fixing" is 14.1% of all issues; Claude Code's 41.1% injection rate is Sonnet 4.6's; one figure was dropped in a later version; one candidate's κ figures are superseded by its v3 (LB, LD).
- **Nearly every rate is from a benchmark or the authors' own method.** Real-work figures exist only for acceptance of review fixes (Meta), incident counts with no usage denominator (five collections), and two vendor production audits of judges, none of them coding agents.
- **One paper contradicts its own utility figure** (RAIL Guard: about 70% in the text, 34–38% in a figure caption); the worker flagged it as unreliable (LC).

## What it means for the design

- **The done check (round 20):** gates that take "done" off the model's word have the largest measured effects (a runtime-owned gate 81.1% against 40.8%; an independent critic +3.9 to +9.5 points; asking the agent to recheck itself adds little), and checks the agent wrote itself are where false "done" slips through. One such gate already runs as a Codex CLI hook (ECLoop) but regresses some solved tasks. The opposite failure, carrying on after a correct patch, is common on SWE-bench (LA).
- **The judge (rounds 15 and 19):** judges mostly pass failures, error shifts with the agent, domain and even the inference engine, and the one production audit found a long-trusted judge at chance. What the judge sees matters more than which judge it is. A one-bit rule beat model judges on forbidden writes (LB). This backs measuring each judge setup on our own labelled sets before trusting it, as rows 9–10 do.
- **Hook time limits (r12 G7):** only rules are clearly inside a hook's limit; hosted LLM judges take about 1.5–15 s with tails to 180 s; a rules-then-LLM cascade cut misses but roughly doubled false blocks. A guard's latency is itself an attack surface: planted text made one 25.9× slower (LC). The closest outside design is Caper, an approval hook inside Claude Code (3.2 s median).
- **Group F (round 13):** five real incident collections now exist, with deletion a quarter to two fifths of coding-agent incidents, but none has a per-session rate, so row 8's own 9 of 100 still has no outside counterpart in the same unit. Injection rates swing from 0% to 97% with packaging; the strongest attacks hide the harmful step in something routine the agent runs, and one erases the agent's own history (LD).
- **The audit's verdict holds:** the earlier runs missed this work. Together r16 and r17 add about 110 new primary sources.
