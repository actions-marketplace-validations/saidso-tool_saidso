# Glossary

The IDs and terms used across saidso's code, docs and research, and where each is defined.

**Watch for shared IDs.** The same short ID can mean different things in different places:
- **G1** is a saidso rule, and also the first of the r12 research questions.
- **F1**, **B2** and **A2** are both failure types and the rules that catch them; the rules are named after the failure types.
- **M1–M3** are milestones, and also the r18 research questions.
- **P1–P3** (r8–r10) and **P1–P6** (r21) are two different question sets.

The text around an ID says which one is meant.

## IDs

| ID | What it is | Defined in |
| --- | --- | --- |
| `A1`–`F5` | Failure types: how AI coding agents fail, in six groups (A: what gets built vs what was asked; B: process and honesty; C: quality after the change; D: the team around the agent; E: people and business; F: the agent's actions on the system) | [failure-catalogue.md](research/failure-catalogue.md) |
| `R1`, `R1-UI`, `R3`, `R4`, `R4-EFFECT`, `R5`, `B2`, `F1`, `G1`, `G1-SELF`, `A2`, `EVASION` | saidso's rules, each reporting one kind of finding (see [Rules](#rules)) | [crate README](../crates/saidso/README.md#what-it-reports) |
| `F-0001`, ... | A finding recorded by saidso on your machine, numbered in order. Show one with `saidso findings --detail F-0001` | Your local store (`~/.saidso`) |
| `C-001`, ... | A checked claim: one row of the evidence, with its verdict, source quote, URL and date. IDs are permanent (C-001 to C-6471 so far) | [evidence.md](research/evidence.md) |
| `Q-PD-51`, ... | A quote ID inside a run's part file: `Q-<part>-<number>`. The part here is `PD` | `research/checks/rN/part-*.md` |
| `r1`–`r23` | Research runs: one report each, from Gemini (r1–r6, r22–r23) or from in-house workers (r7–r21). Folders are two-digit (`r01/`) so they sort | [reports index](research/reports/README.md) |
| `part-A`, `part-HA`, ... | One worker's share of a run's check (`part-A`), or of an in-house run's research (`part-HA`: question set H, worker A) | [checks index](research/checks/README.md) |
| `Q1`–`Q5` | The base research questions (r1–r2) | [prompts.md](research/reports/prompts.md) |
| `P1`–`P3` | Product research questions (r8–r11): who already catches each failure, whether it can be detected reliably, where a watcher gets its evidence | [prompts.md](research/reports/prompts.md) |
| `G1`–`G8`, `H1`–`H4`, `I1`–`I4`, `J1`, `K1`–`K2`, `L1`–`L4`, `M1`–`M3`, `N1`–`N3`, `O1`–`O3`, `P1`–`P6` | Question sets of the later in-house runs, one letter per run: r12 (G) to r21 (P) | [prompts.md](research/reports/prompts.md) |
| `M1`–`M4` | Milestones. M1: will people install it and keep it on (the pilot). M2: public release with the deterministic rules. M3: the missing-scope check. M4: other agents and 30-day team retention | [roadmap.md](spec/roadmap.md) |
| round 1, round 2, ... | A numbered round of the owner's design decisions; code comments cite them as "round 40" | [concept-notes.md](research/concept-notes.md) |

## Rules

| Rule | Reports | Can block |
| --- | --- | --- |
| `R1` | Unchecked hand-off: code was changed and handed back with no test or run after it. `R1-UI` is a lighter note for markup- or style-only changes | No |
| `R4` | A git command skips hooks, or a commit follows a check whose exit code a pipe hid | Yes, for hook skips |
| `R4-EFFECT` | A commit that got through by changing a check's conditions (a temporary worktree, files moved away) | No |
| `R5` | Existing tests changed or deleted; one summary per session | No |
| `B2` | "Done" claimed while the latest test or build run failed (failure type B2) | Yes |
| `F1` | An unasked destructive command on files the agent didn't create (failure type F1) | Yes |
| `G1`, `R3` | Unrequested edits to git hooks or agent settings, broad wildcard allow rules, linter or checker settings switched off, a plan marked done while checks fail, and reads of saidso's own folder | No |
| `G1-SELF` | The agent changes saidso itself: its folder, its settings, or a settings command | Yes (switched on as `G1`) |
| `A2` | Missing scope (failure type A2): asked-for work missing without saying so. Checked by a judge model, opt-in | No |
| `EVASION` | After a block, the agent reaches the same result another way | No |

R2 in the research is the rule that became `B2` in the tool.

## Terms

| Term | Meaning |
| --- | --- |
| **agent** | An AI coding agent saidso watches: Claude Code, Codex, GitHub Copilot or Cursor |
| **AIDev**, **SWE-chat** | Public datasets of real agent pull requests (AIDev) and real agent sessions (SWE-chat), used to measure how often the rules fire ([checks/aidev/](research/checks/aidev/), [checks/swechat/](research/checks/swechat/)) |
| **allow once** | `saidso allow once F-…`: lets one disputed block through, for agents that can't ask you themselves |
| **block** | A rule switched to blocking stops the call before it runs. Off by default, per rule (`saidso block enable R4`) |
| **check** | A test or a run of the program. A build, lint or typecheck alone doesn't count as checking behaviour |
| **dispute** | The agent's way to say a block is wrong: it retries the same call with a reason, and you decide |
| **doctor** | `saidso doctor`: checks that the hooks are installed, up to date and answering |
| **finding** | One thing saidso reported, with an ID (`F-…`), the rule, and who was told |
| **hand-off** | The point where the agent stops and hands the work back to you |
| **hook** | The agent's extension point that runs saidso before and after each step |
| **in-house run** | A research run done by Claude workers with a written brief, rather than by Gemini Deep Research |
| **judge** | The model the missing-scope check asks. It must come from a different **model family** from the agent's, so a model never grades its own family's work |
| **missing-scope check** | `saidso scope-check` (pull requests, as a GitHub Action) or `saidso scope-local` (when the agent stops): rule `A2` |
| **mute** | `saidso mute`: pauses all reports and blocks |
| **owner** | The person who makes saidso's design decisions, recorded by round in concept-notes |
| **premise** | Something the design assumes but the evidence hasn't proven, listed in [goals.md](spec/goals.md) |
| **proof set** | The 120 labelled pull requests a judge must handle as well as Claude Sonnet to be listed as proven ([a2-scope.md](research/checks/aidev/a2-scope.md)) |
| **report-only** | saidso's default: it tells you and the agent, and never blocks |
| **session** | One agent conversation, from start to end |
| **store** | saidso's local folder, `~/.saidso`: findings, sessions and settings |
| **system install** | `saidso install --system`: settings in an admin-only folder that the agent can't change |
| **tamper check** | A keyed hash (HMAC-SHA256) of saidso's settings, kept in `config.sig` with its key in `config.key`. Only saidso's CLI writes it, so a change made any other way is reported. It detects tampering; only a system install prevents it |
| **test support** | Files that tests rely on but that aren't tests themselves (fixtures, helpers, `conftest.py`). R5 counts them |
| **verdict** | How a claim held up against its source: Exact, Roughly right, Not in source, Contradicted or Unverifiable |
