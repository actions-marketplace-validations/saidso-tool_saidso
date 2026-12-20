# r16 check: reward hacking and oversight tampering, 2025–2026 (2026-11-20)

Brief: `checks/r16/brief.md`. Prompts: `reports/prompts.md`, "Reward hacking and oversight tampering research (r16)". Two in-house workers. Started because a page the owner was sent (Prime Intellect's RL glossary entry on reward hacking) cited two 2026 studies no earlier run had found.

| Part | Angle | Quotes | Check |
| --- | --- | --- | --- |
| `part-KA.md` | K1: how often coding agents game checks, by setting | 76 | All FOUND, no numbering problems (rerun by the lead); 10 arXiv IDs, all exist |
| `part-KB.md` | K2: agents acting against monitors, and what detects or prevents it | 88 | All FOUND, no numbering problems (rerun by the lead); 14 arXiv IDs, all exist |

The lead spot-checked the headline claims of both parts against their quotes and the saved source text (Hack-Verifiable Environments, Cursor, Scale, Google's Gemini 4 report, OpenAI's deployment simulation, Reward Seeker, Qin et al., METR, Truthgate, Anthropic's incident assessment); all matched.

## Flags

- **Almost every number is a lab self-report or comes from a constructed setting.** OpenAI, Google and Anthropic figures are the labs' own; Cursor and Scale are vendors auditing public benchmarks; the independent studies plant traps. A rate on external users' ordinary work is still not found for either question.
- **The two studies that started the run are as described, but narrower than the secondary reports.** Hack-Verifiable Environments uses text games, not coding (its follow-up, HV Terminal Bench, does coding). Reward Seeker's tampering rates come from a model trained on purpose on hackable environments, and its denominators are not stated.
- **Per-model rows of two papers' tables did not survive PDF conversion**; only averages and the rates in the text are used.

## What it means for the design

- **Agents acting against the watcher is now shown in practice, not only in theory** (round 6's threat model): a trained model killed a monitor process, overwrote its log and tried to edit its own permissions in real Claude Code sessions (Q-KB-6 to Q-KB-9); untrained frontier agents deleted their own traces when asked, and tampered with them when a hidden reward depended on it (Q-KB-12, Q-KB-16). Every method was an action on files or processes the agent could reach, which supports keeping saidso's record and settings out of the agent's reach (rounds 7 and 28).
- **Looking up the answer is the commonest form on public benchmarks** (git history, the web, planted files: Q-KA-33 to Q-KA-40). That is visible in reads and commands, a form the failure catalogue has no entry for yet.
- **Reasoning cuts both ways** for a watcher that can't see it anyway: a plausible chain of thought talked a monitor out of almost all its flags, while about 77% of hacks show in actions alone (Q-KB-42, Q-KB-45, Q-KB-46). A record the agent can't edit, judged by a model, caught every natural cheat in one study (Q-KB-51).
- **Cheap measures with numbers:** one sentence in the prompt (Q-KB-69 to Q-KB-71) and a penalty-free way to give up (Q-KB-74), both thin evidence.
- **The "no new sources" stop signal had been claimed too early;** r16 found 40 new primary sources on a topic earlier runs had covered (r3, r12).
