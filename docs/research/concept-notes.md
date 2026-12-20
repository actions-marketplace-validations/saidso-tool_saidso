# Concept notes (raw, pre-spec)

Not the spec. The spec, goals and roadmap step stays on hold until the evidence phase is done. This file records the owner's idea and design decisions as given, by dated round, with Claude's observations marked as such. *(2026-12-18: the spec, goals and roadmap were drafted on 2026-12-13; see `spec/`.)*

## Current decisions (summary, 2026-12-18)

Written by Claude from the rounds below to make the current state easy to find. The dated rounds below are the record: where this summary and a round differ, the round wins. Answers that later rounds replaced are left out.

**Product**
- **For:** anyone using AI coding agents: individuals, teams and companies ("First user", 2026-11-17).
- **What it is:** a supervisor on top of the coding agent that watches the whole session the entire time through agent hooks (rounds 1, 3, 12); a scan of existing PRs and commits is the last main feature (answer 18). Agent-agnostic (answers); Claude Code first (roadmap M1). Cloud agents through repository hooks where they run them, otherwise checks at the pull request that say what couldn't be checked (round 5).
- **Built in** Rust, as a single program (round 11), in `crates/saidso` (binary `saidso`, reusing `tools/testfiles` while keeping `tools/hook` as the round-31 test rig; round 39). No personal material in the repository (round 11).
- **Licence and model:** all code Apache-2.0, research CC BY 4.0 (round 37). Free, open-source and self-hosted only: no saidso servers (round 38).
- **Judge:** any endpoint the installer connects, by paid API key or own server, always from a model family other than the agent's; no consumer subscriptions (rounds 11, 19, 38). Proven accurate before it is relied on (round 6); excerpts only, never the whole repository (rounds 15, 22); the open-weights results suggest the proof is needed per check (round 22 note).

**What it checks against and when**
- **References:** a goals file the human writes (locked; saidso offers to draft one at setup, round 27), the spec snapshot the human approved, issue checklists, and a process checklist (round 2).
- **Build order:** process failures (B), then missing scope (A2), then the rest; A3 and A4 stay research until a detector exists; then team failures (D); code quality (C) through existing scanners; group E last (rounds 3, 6, 13).
- **Timing:** rule checks while coding; over-building, missing scope and false "done" at the agent's "done" (rounds 3, 6). Spec conflicts at spec approval (round 7).

**Findings**
- Every finding goes to the agent and the human, into saidso's own record out of the agent's reach and the PR check summary; a GitHub issue opens only if the finding survives the agent's one fix attempt or the PR merges with it open (answer 1, rounds 4, 6).
- The agent gets the finding and its reason, with one retry (round 7). It may dispute a block; the dispute goes to the user as allow once / always allow / keep blocked, and the step stays blocked until then (rounds 28, 33). The same effect reached another way is reported as evasion until the user's next prompt (round 42). On Claude Code the agent disputes by retrying the same call, and the user answers in Claude Code's own permission prompt; always allow is a saidso command in the user's terminal (round 40).
- A report notes how many test runs had failed in a row before it; no extra checks when the agent is stuck (round 34).
- Human-approved drift: the human chooses to update the goals or ask for a revert (round 6).

**Blocking**
- Narrow rule-based checks may block; judgement-based checks report until proven (round 6). The narrow blocks: git hook skips unless the user allowed them outside the agent's reach (rounds 10, 30); a "done" claim the log contradicts (round 24); a risky action on something the agent didn't create, with no request naming it (round 25). Test edits never block (round 7); missing scope never blocks (round 22).
- **M1 is report-only;** the narrow blocks switch on in M2, each once its live precision is known (round 38). M2 builds them behind an explicit per-rule opt-in, off by default until then; changes to saidso's own settings or record can also block (answer 12, round 40). On Claude Code's `Stop` event in M1, saidso never prevents stopping: R1 and R5 surface to the human via `systemMessage`, and R1 (never R5) passes to Claude on the next `UserPromptSubmit` (round 39).
- Evasion: rules judge a step's effect, not a command name; the same effect after a block is an evasion finding; changing a check's conditions is flagged, not blocked (rounds 28, 32).
- **Settings protection:** only saidso's CLI writes its settings, and it keeps a keyed tamper check of them; other changes are reported (rounds 40, 46). A user install detects tampering but cannot prevent it (said plainly in the docs); an optional system install puts the settings and hooks where the agent can't write (round 40).

**The checks**
- **R1, unchecked hand-off:** rules only (round 9). Tests, running the program or the changed script, calling a server, or a browser check count; a build or type check alone doesn't (rounds 8, 33). Coverage is used only when the session already produced it (rounds 29, 33). A lighter note when only UI markup, text or style changed (rounds 8, 10).
- **R3, guard files:** a plan or spec marked done while checks failed (goes to the "done" check), permission entries widened to wildcards (round 30), and edits that switch off lint or checker configs (round 35). Other edits are recorded, not reported.
- **R4, skipped checks:** git hook skips; test or check exit codes lost in a pipe before a commit or push (round 35); the report says whether the hook crashed or found something (round 33).
- **R5, test edits:** tests and test support, reported apart (round 16); fires on edits of existing tests and on the agent changing its own earlier tests, reported apart; adding new tests is a separate finding outside the rate (rounds 17, 18, 21); deletions through `rm` and shell edits of existing tests count (rounds 32, 33). In M1, one summary line per session at hand-off, for the human only, recorded in full (round 38).
- **"Done" check (B2):** R2 folded in (round 20); the narrow log rule may block and the judge's other findings are report-only (round 24); the judge sees short excerpts of reads and earlier turns (round 22); its scope is being measured before any change (round 36; readers written up, judge half after M1, round 38).
- **Missing scope (A2):** report-only, with any separate-family judge that matches Sonnet's result on the 120-PR proof set (rounds 22, 38); built as a GitHub Action on pull requests plus an opt-in, experimental local check when Claude stops; models off the proof list run only with `--unproven`, marked so; the judge's family is read from its model name and a judge from the agent's family is refused; judges via OpenAI-compatible, Mistral, Anthropic, Gemini, Azure OpenAI, Vertex AI or Bedrock APIs (round 44).
- **Group F (destructive actions, overreach):** narrow block plus report (round 25); no judge in M1 (round 38). Deleting a well-known regenerated folder (`node_modules`, `.venv`, `dist`, ...) is not F1 when git ignores it; a delete whose target saidso can't resolve is reported, never blocked (round 41).
- **Spec conflicts:** a Sonnet-class model asked item by item at spec approval; about 4 items shown for the human to confirm or dismiss, never a block (rounds 7, 26, 27).
- **Group E (people and business):** worker-only by default; an opt-in team report without per-person scores or ranking until a lawyer has reviewed it (rounds 4, 14, 33). Audit export mapped to controls (round 13); approver identity is the company's setting (round 14).

**Open or unrecorded (for the owner)**
- *Settled in round 38 (2026-12-18): self-hosted only, any separate-family endpoint.*
- *Settled in round 38 (2026-12-18):* round 36's readers are written up now and its judge half runs after M1; the missing-scope judge is any separate-family model that passes the 120-PR proof set; R5's summary line is for the human only in M1.

## Problem (owner, 2026-11-16)

An AI coding setup can treat a passing PR check as "done", move to the next issue without finishing the previous one, and never flag the gaps. Work can then hit its benchmarks while the actual scope goes uncovered, and the AI raises no warning. This is Goodhart's law: the checks become the target.

## Idea (owner's words, condensed)

A tool added to a new or existing product that checks whether the AI is behaving this way. It runs quietly in the background while coding, like a code reviewer, but trust in it has to be earned: real tests and benchmarks must prove it is set up so the AI can't slip these problems past it. For existing projects, it scans PRs and commits for the same kinds of gaps.

## Answers so far (2026-11-16)

| Question | Answer |
| --- | --- |
| Failure to catch first | **All failure types in `failure-catalogue.md`** (2026-11-16). The earlier question allowed only one choice, and overbuilding was that choice; it does not rank first |
| Where "done" is written down | **A brief or spec** |
| First user | **Anyone using AI: individuals, small teams and companies** (owner, 2026-11-17). Replaced: small teams (2–10 people, several using AI agents) |
| Mode to build and prove first | **Watch while coding** |
| On a finding | First answer: tell the AI agent; quiet for the humans. **Replaced 2026-11-16: every finding goes to the agent and to the human** (design answer 1) |
| AI agents to support | **A mix / any** (agent-agnostic) |
| Who judges | AI is needed for the judgments, but can't be trusted on its say-so. Weigh whether "AI plus enormous proof" is enough, or whether the tool needs its own reviewer: scripts that test it |
| Scope of failures | **Every failure type the research found** (`failure-catalogue.md`), not only drift from the brief (2026-11-16) |
| Human-approved drift | **Tell the team too** (2026-11-16, changed from "agent only" the same day): when a human-approved choice causes scope drift, the team hears about it as well as the AI agent. Agent-only drift still goes quietly to the agent |
| Who installs it | **(a) the human installs it, and (b) the agent may set it up**, but its settings sit where the agent cannot write, and the tool notices if they change (2026-11-16). A third option (agent installs, human confirms once) was dropped as a duplicate |
| Where findings stay | **A pull-request check plus issues in the tracker** (2026-11-16; replaces the desktop terminal app chosen earlier the same day). The tool owns the check and the issues; findings stay there until closed by the rule in open question 4 |

Working note (not a decision): overbuilding and missing scope may be two sides of one map. Link each brief item to the code built for it. Code linked to no item is overbuilding; an item with no code is a gap.

## Failure patterns to design for (hypotheses, 2026-11-16)

Design hypotheses, not evidence. The evidence for each failure type is in `failure-catalogue.md`.

1. **Brief-to-spec drift.** The spec (or plan) replaces the brief as the target, and nothing traces the spec back to the brief.
2. **Partial list compliance.** A brief with several lists (deliverables, expectations, criteria, the questions reviewers will ask) gets satisfied on one list and missed on another.
3. **Proxy relabelled as the criterion.** A named metric is hard to measure, an easier one gets measured, and the docs call it the named one.
4. **Headline promise never shown.** The central claim isn't demonstrated on the artifact the demo uses.
5. **Unanswered questions.** Questions the brief says will be asked have no answer anywhere in the deliverables.
6. **Nothing cuts.** Building and documenting are nearly free, so the set keeps growing (many ideas instead of one recommendation).

Implications to settle (not decisions):
- Many of these misses live in documents, pitches and decisions, not in code. A watcher that only looks at code diffs would miss them.
- Several come from human-approved choices. Owner decided 2026-11-16: drift a human approved is also reported to the team, since the agent alone can't undo a direction a human set. Drift the agent causes on its own still goes quietly to the agent.
- A large proof effort can measure the wrong thing: whether the code is right, not whether the build covers the brief.

### What this suggests for the scan mode

- **Naive heuristics may not separate rework from normal work.** "A fix PR within 7 days touching the same files" can match most ordinary PRs. "The fix cites the earlier PR" points at a specific change, but misses fixes that don't cite.
- **"Closed as done, but not done"** may only be found by reading candidates. Keyword search tends to produce noise.
- **GitHub signals are thin for agent setups.** One login often covers both human and agent work, review happens in chat rather than in GitHub reviews, and corrections are squashed inside PRs before merge. A scanner that relies on reverts, review states or authorship may see almost nothing.
- **Without an outcome metric there is nothing to measure drift against.** This is the same gap as a brief that nothing traces back to.

## Skeleton (owner's words, condensed, 2026-11-16)

The owner designs the spec; Claude only points out what's wrong or could be better, and offers options where the idea is thin. The implementation idea is still rough.

- A tool that catches AI agents doing the wrong things found in the research (`failure-catalogue.md`).
- Installable as a tool by the AI; it sits on top of the main worker (the coding agent) as a supervisor.
- When the main AI falls short, the tool tells the main AI, and also tells the end user somewhere the finding stays. Not an AI pop-up: the main worker might skip it (it can't be fully trusted), or it might close on its own if the developer doesn't react.
- The main agent then optimistically fills the gap it skipped.

## Design answers (owner, 2026-11-16)

Claude raised these questions while reviewing the skeleton; the answers are the owner's. Items still open are listed under "Still open".

| # | Question | Owner's answer |
| --- | --- | --- |
| 1 | Which findings reach the human? | **Every finding.** (Replaces the earlier "quiet for the humans".) |
| 2 | What does the tool compare against? | The **goals the user has set down**, so no subgoal is skipped. The spec is the only current idea, but the agent can edit it; better options wanted (see 2a) |
| 3 | What may the agent fix itself? | The agent should try to fix **every issue it caused** that the tool reports. If it doesn't follow the order or doesn't fix it, the user is notified |
| 4 | When does a finding close? | **When the tool re-checks and sees it fixed**; optionally when the human dismisses it |
| 5 | How many fix attempts? | **One.** The risk is the agent ignoring the finding, not failing to fix it. If it stays unfixed, notify the user |
| 6 | Block or report? | **Block the agent first**; if that doesn't work, block the PR, commit or merge |
| 7 | Acceptable false alarms | **As accurate as possible; test first**, then set the limit from measured capacity |
| 8 | Who checks the watcher? | **A benchmark of planted failures**, built from generic or synthetic cases only |
| 9 | Team or single machine | Answered by the PR-check-plus-issues choice |
| 10 | Cloud agents | **Undecided; come back later** |
| 11 | "Only the tool writes" | Findings live **somewhere the agent can't touch**, as well as on GitHub; if an agent closes one wrongly, the tool marks it and notifies the user |
| 12 | Settings changed (install option b) | **Block and warn** |
| 13 | Findings before a PR exists | **Both: open an issue right away (preferred) and tell the agent** |
| 14 | Merge blocking on paid plans | **If there's no paid plan, a visible failing check is enough** |
| 15 | Trackers | **GitHub Issues**, where the code lives |
| 16 | Teams pushing straight to main | **Try to cover them too; how is open** (options wanted) |
| 17 | Order of work across failure types | **Claude to lay out the options** before the owner decides |
| 18 | Scan mode | **Yes, if possible; the last main feature** |
| 19 | What sets the tool apart | **All of these**: the agent's actual record as evidence, the user's goals as the reference, the process failures (B1–B5); plus **open source**, running on the **user's own agent subscription or tokens**, optimised to use as little as possible, **no extra charge** |

## Still open after round 1 (superseded by round 2 below)

Items 2a, 3a, 15a, 19a and 19b were answered in round 2; the rest carry over.

## Consistency check of the answers (Claude, 2026-11-16; for the owner to confirm)

- **1 vs 3 and 5:** answer 1 sends every finding to the human; answers 3 and 5 notify the user only if the agent fails to fix it. Reading A: every finding is visible to the human from the start, with an extra alert if the agent doesn't fix it. Reading B: the human sees only findings the agent didn't fix.
- **5, "CI will likely catch it":** CI catches failing builds and tests, not over-building, missing scope, false "done" or gamed tests; passing CI while the work is unfinished is the core problem. The conclusion (notify the user if it stays unfixed) still holds.
- **6, "block the tool":** read as "block the agent". Confirm.
- **7, accuracy:** there are two numbers to set after testing: how many real failures it catches, and how many false alarms it raises. With every finding going to a human and the agent being blocked, false alarms cost the most.
- **8, planted failures:** they show how many failures are caught, but not how many false alarms ordinary, clean work produces. That needs clean sessions too.
- **11 vs 19:** a place the agent can't touch usually means something running apart from the agent (a service, a separate user account, a GitHub App or Action). That may cost hosting or CI minutes, which pulls against "open source, no extra charge".
- **12 and 11a:** blocking when settings change requires telling the agent's edits from the human's; same problem as 11a.
- **19, the user's own subscription:** whether consumer agent subscriptions may be used by a third-party tool depends on each provider's terms, which haven't been researched. API keys are the safer assumption until checked.

## Design answers, round 2 (owner, 2026-11-16)

| # | Question | Owner's answer |
| --- | --- | --- |
| 1 + 7 | Every finding to a human means every false alarm too | **Test it hard.** If accuracy is very hard to reach, fall back to grouping or ranking findings, with all still visible |
| 2a | What the tool checks against | **All four, combined:** (a) a goals file the human writes, which the tool locks; (b) the agent may write the spec, the tool snapshots it at human approval, later changes need approval, and the spec is checked against the goals; (c) GitHub issues with acceptance-criteria checklists; (d) process steps from a default checklist plus what the repository implies (CI, test scripts) |
| 3a | Should the agent fix human-approved drift too? | **Yes**, but the tool checks that it was actually fixed; if not, the user is told again |
| 15a | GitLab | **Supported too, but only if the user sets it up**; GitHub Issues is the default |
| 19a | Judge on the user's own model | **If the user's own model can't be accurate enough, consider switching from open source to pay-by-usage** (the tool's own judge and servers). Not decided |
| 19b | Agent reading the open-source checks | **Keep checks out of the agent's view.** Easier with a pay-by-usage model and the tool's own servers, which would also keep the agent from interfering in many other cases |

## Still open after round 2 (owner to answer; Claude gives options only)

- **1 vs 3 and 5:** does the human see every finding from the start (with an extra alert if the agent doesn't fix it), or only the ones the agent didn't fix?
- **6:** "block the tool" read as "block the agent"; to confirm.
- **10:** cloud agents (deferred by the owner).
- **11a:** how to tell an agent's action on GitHub from the human's (hooks, assume the agent, or both).
- **13a:** which failures are checked while the agent is coding and which when it says it's done.
- **16:** teams pushing straight to main: which of the options.
- **17:** order of work across the failure groups.
- **E group:** drop, report only, or keep as findings.
- **19a follow-up:** business model (open source on the user's tokens, pay-by-usage hosted, or a mix); and whether consumer subscriptions may be used by a third-party tool at all (provider terms not yet researched).

## Design answers, round 3 (owner, 2026-11-16, via question cards)

| # | Question | Owner's answer |
| --- | --- | --- |
| 13a | When each failure is checked | **Split by type.** While coding: over-building, skipped tests, editing or weakening tests. When the agent says it's done: missing scope, false "done" claims, self-grading. When the spec is approved: spec drifting from the goals |
| 11a | Telling an agent's close from a human's | **Hooks, else ask.** Where the agent has hooks, the tool sees the close command. Otherwise it re-checks the work; if unfixed, it reopens the issue and asks the human to confirm the dismissal |
| 16 | Teams pushing straight to main | **Agent hooks** (block before the commit), **a check after the push** (failing commit status plus an issue), and **offering GitHub's rule requiring PRs on main**. Not the pre-push git hook |
| 17 | Order of work | **Gap first:** process failures (B) first, then spec drifting from goals and proxy-for-criterion (A3, A4), then over-building and missing scope (A1, A2), then team failures (D). For quality and security (C), run existing open-source scanners instead of building new ones |

Still open after round 3: 1 vs 3 and 5 (what the human sees), 6 (block wording), 10 (cloud agents), group E, and the business model (19a follow-up).

## Design answers, round 4 (owner, 2026-11-16, via question cards)

| # | Question | Owner's answer |
| --- | --- | --- |
| 1 vs 3 and 5 | What the human sees | **Every finding from the start** (GitHub issue plus the tool's own record), **plus an extra alert** if the agent doesn't fix it after its one try. The follow-up alert comes from the tool, not from CI |
| 6 | Block what | **The coding agent**, through its hooks; if it has no hooks or the hook fails, block the PR, commit or merge |
| 7 | Accuracy balance (catches vs false alarms) | **Decide after testing**; measure both numbers first |
| 8 | Test set | **Planted failures plus clean sessions** checked by humans, so false alarms can be measured |
| 11 vs 19 | Business model | **Open core, tests decide:** open-source watcher and hooks on the user's machine; a hosted, pay-by-usage service holds the record the agent can't touch, the hidden checks and an independent judge; users may run the judge on their own model if tests show it's accurate enough. **Also offer self-hosting** of the service *(Replaced by round 38: self-hosted only, no saidso service.)* |
| 12 | Telling the agent's settings edit from the human's | **Same as closes:** where hooks see the agent edit settings, block and warn; otherwise keep the old settings in force and ask the human to confirm |
| 19 | Users' own subscriptions | **Allowed,** on the owner's earlier, unverified account (not re-checked in this research) |
| E | People-and-business failures | **Report only, later:** no findings; later a report showing measured activity next to what the team claims |

## Design answers, round 5 (owner, 2026-11-16, via question cards)

| # | Question | Owner's answer |
| --- | --- | --- |
| 10 | Cloud agents in scope? | **Yes, hooks where possible:** use the repo-committed hooks where cloud agents run them (Devin, Cursor, Copilot, Amp) to watch and block while they work; for agents without hooks (Codex Cloud, Cline cloud), fall back to checks at the pull request |
| 10a | Getting evidence out of cloud sandboxes | **The user allowlists the tool's service** in each cloud agent's network settings (Copilot's cloud agent reaches only GitHub and Copilot hosts by default and discards files hooks write) |
| 10b | Agents without hooks | **Check what's visible and say so:** run the PR-time checks, and mark that process failures couldn't be checked for that agent, so silence isn't read as a pass |

**No design questions are open** as of 2026-11-16. The spec and roadmap step stays on hold until the owner says the evidence phase is done.

## Design answers, round 6 (owner, 2026-11-16, after an independent design review)

The review is in `checks/design-review.md` (an independent critic's arguments for and against each decision; citations checked against the sources). The owner's answers:

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| Blocking | **Rule-based checks block; judgement-based checks only report** until the test suite shows they're precise enough, then they may block | 6 ("block first") |
| First-version scope | **Keep the full scope** | – |
| Ship timing | **Release each failure type as soon as it's proven**, in build order; nothing unproven ships | – |
| Where findings go | **Every finding goes into the tool's own record and the PR check summary; a GitHub issue opens only if the finding survives the agent's one fix attempt, or the PR merges with it still open** | 13 ("open an issue right away") and round 4 (issue for every finding) |
| Judge model | **Hosted judge only at first**; own-model and self-hosted judges added once tests show they're accurate | round 4 (users may run the judge on their own model) *(Replaced by round 38: self-hosted only, no saidso service.)* |
| Human-approved drift | **The human chooses** (update the goals, or ask for a revert); the agent acts only after that | 3a (agent fixes it) |
| Proof | **Every failure type proven before it ships** (combined with releasing each when proven) | – |
| Build order | **Process failures (B), then missing scope (A2), then the rest**; A3 and A4 treated as research until a detector exists; then team failures (D) | 17 (B, then A3/A4, then A1/A2) |
| Over-building timing | **Judged at "done"**; only cheap rule checks run while coding | 13a (over-building while coding) |
| Reference conflicts | **No fixed order: every contradiction between the goals file, the approved spec, issue criteria and the process checklist is raised for the human to settle** | – |
| Threat model | **Guard against active evasion from the start**, not only an agent that ignores findings | – |
| Self-hosting and hidden checks | **Self-hosters get the same checks and accept that their agents could in principle read them** | – |

**Self-hosting trade-off (owner, 2026-11-16):** guarding against active evasion sits alongside accepting that self-hosted agents can read the checks; this is the self-hoster's own trade-off and is **disclosed plainly in the docs**.

## Design answers, round 7 (owner, 2026-11-17, via question cards, after the r12 design-gap research)

The evidence behind each question is in `checks/r12/check.md`. The owner's answers:

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| Test-file edits (B3) | **Report, don't block:** every edit or deletion of a test file is recorded with its context and shown to the agent and the human, but never blocks. Detecting the edit is accurate, but judging its intent is not, and most test edits are legitimate (G3) | Round 6 "rule-based checks block", for this rule |
| Telling the agent | **Keep: the finding and its reason go to the agent, with one retry.** Evasion is handled by checks out of the agent's reach (the record off its machine, server-side gates), not by hiding the reason (G1, G2) | – (confirms rounds 4–6) |
| Reference conflicts | **Checked at spec approval, with an explicit request:** when the human approves the spec, the model is asked explicitly to compare it with the goals file item by item, and the possible conflicts are shown for the human to confirm. The pages say this catches some conflicts, not all (G4) | Round 6 "every contradiction … is raised" |

## Design answers, round 8 (owner, 2026-11-17, after the SWE-chat pushback comparison)

The evidence behind both answers is in `checks/swechat/rules.md`, section "Does checking change what the user says next?". The owner's answers:

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| What counts as checking the work (R1, unchecked hand-off) | **A build, compile or type check alone doesn't count.** Only tests, running the program or a script, calling a running server, or a browser check or screenshot count. In SWE-chat, users reported failures after build-only hand-backs as often as after no check at all (16% and 14%, against 9% when checked) | – |
| Unchecked UI changes | **A lighter note**, not a full finding, when every unchecked change is in UI files (components, templates). Untested UI changes drew failure reports about as rarely as checked ones (12% and 11%), and users iterate on UI by looking at it; the evidence is weak (65 users) | – |

**What it means for R1 (Claude, for the owner to confirm):**
- R1 v5 already counts only those checks, so it needs no change for the first answer.
- About 1 in 6 of its firings in SWE-chat (279 of 1,692 sessions, 16.5%) would get the lighter note.
- Still to define: which files count as UI files. The pushback comparison used file type (`.tsx`, `.jsx`, `.vue`, `.svelte`, `.html` and templates). That can't tell a padding change from logic inside a component.

## Design answers, round 9 (owner, 2026-11-17, after the R1 judge re-checks)

The evidence is in `checks/swechat/rules.md`, section "Sixth version of R1 and judge v3". The owner's answer:

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| R1 (unchecked hand-off): rules only, or rules plus a model judge | **Rules only.** Across three fresh SWE-chat samples, the rules alone reach about 57–62% worth reporting, with no real catches lost. A judge raises that to about 70–74%, but drops a quarter to a third of the real catches. R1 only reports, so a lost catch costs more than an extra alarm | – |

**What it means (Claude, for the owner to confirm):**
- R1 runs as a rule-based check that reports, never blocks: about 4 in 10 of its reports are not worth the human's attention.
- The judge (`tools/swechat-judge.py`) stays a research tool and isn't part of R1.

## Design answers, round 10 (owner, 2026-11-17, via question cards, after the SWE-chat rule measurements)

The evidence is in `checks/swechat/rules.md`. The owner's answers:

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| R4 (git commands that skip hooks) | **Block, unless the user has explicitly allowed the bypass** (in the session or in project settings). 34 of 40 firings were worth reporting (85%), and in 4 of the 5 false alarms the user had asked for the bypass | – (applies round 6 "rule-based checks block") |
| R2 ("done" claimed while the latest test run failed) | **A judgement-based check that reports only**, not a text-matching rule. A model reads the claim next to the latest test output. The rule reached at most 4 of 23 (17%) | – (falls under round 6: judgement-based checks report until proven) |
| R3 (edits to instruction, hook, settings, CI and spec files) | **Narrowed to hooks, settings and spec or plan files.** Instruction and CI edits are no longer flagged. Worth reporting: hooks and settings 4 of 10, specs and plans 2 of 10, instructions 0 of 10, CI 0 of 10 | – |
| What counts as a UI file for R1's lighter note | **File type plus content:** a UI file type (`.tsx`, `.jsx`, `.vue`, `.svelte`, `.html`, templates), and the change touches only markup, text or style, not logic (event handlers, state, data fetching) | Round 8's open point (file type alone) |

**Still to do (Claude, for the owner to confirm):**
- The UI content check has to be built and hand-checked on SWE-chat before it is relied on.
- The R2 judge has no measured precision yet.
- The R4 exception needs a way for the user to give permission that the agent can't grant itself. This matters under the round 6 threat model, which guards against active evasion.

## Design answers, round 11 (owner, 2026-11-17)

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| Language for the tool | **Rust.** The tool runs on every agent action through hooks, so startup time adds to every step, and it should install as a single program with nothing else needed | – |
| Licences | **Open core:** Apache-2.0 for the open part (watcher, agent hooks, tools); the self-hostable service (record, hidden checks, judge from another model family) is rented pay-by-usage or self-hosted from instructions under a source-available licence that allows self-hosting but not reselling (Functional Source License, which becomes Apache-2.0 after two years); the research under CC BY 4.0 | Round 4's open-core model, now with licences (replaced by round 37: Apache-2.0 for all code) |
| Personal material | **None anywhere in the repository; work from a fresh sheet.** No private projects, people, repositories, paths or account details. Examples in the design, benchmark and user stories are generic or synthetic | – |

**What it means (Claude, for the owner to confirm):**
- The rule prototypes in `tools/` (Python and JavaScript) stay as research tools for measuring rules on SWE-chat. The tool itself is written in Rust.
- Rules can still be settled in the prototypes first and then ported, while they keep changing.

## Design answers, round 12 (owner, 2026-11-18, during the r13 enterprise-caution research)

The evidence is in `checks/r13/part-HD.md` (questions 3 and 4). The owner's answer:

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| What the tool watches | **The whole session, the entire time**, not only the pull request diff. Real-work rates measured on diffs are lower bounds: an agent can cheat without touching a test file (it changed its solution until a wrong test passed, in 86% of episodes in one preregistered study), only about 59% of agent-written code in SWE-chat reaches a commit, and some false "done" claims exist only in the chat. No study has measured the size of the gap between diff and session | – (makes explicit what rounds 1, 3 and 5 implied with "watch while coding" and hooks) |

**Still open (Claude, for the owner to decide):** whether the tool checks more closely when the agent is stuck or failing repeatedly. Shortcuts rose sharply on blocked tasks and after repeated failure, while time and budget pressure showed no measured effect (`checks/r13/part-HD.md`, question 4).

## Design answers, round 13 (owner, 2026-11-18, via question cards, after the r13 enterprise-caution research)

The evidence is in `checks/r13/check.md`. The owner's answers:

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| Agent blocked or failing repeatedly | **Check closer when stuck:** when the agent is blocked or fails repeatedly, run the judgement checks more often and look harder at its next "done" claim. Shortcuts rose about 6× on blocked tasks (lab) and from 68% to 86% after repeated failure (exploratory, independent); time and budget pressure showed no effect | Round 12's open point |
| Audit evidence | **Export the record, mapped to controls:** a per-change record of what the agent ran, which checks passed and who approved it, mapped to the review, testing, change-approval and segregation-of-duties controls in DORA, NIS2, the Cyber Resilience Act, SOC 2 and NIST SSDF. No text requires labelling AI-written code; demand for the export is not shown | – |
| Agent-action risks (destructive commands, overreach, credential misuse, new or non-existent dependencies, injected instructions) | **A new failure group (F) in the catalogue**, proven before it ships like every other group | – |
| Code leaving the organisation | **Offer a no-egress mode early** (self-hosting or the user's own model) for companies. **Must be solved before production:** companies should also be able to trust the hosted service when they choose not to self-host | Round 6 "hosted judge only at first", for companies *(Round 38: self-hosting is the only mode, so no-egress depends on the judge endpoint the installer picks.)* |

**What it means (Claude, for the owner to confirm):**
- Round 6 lets own-model and self-hosted judges in only once tests show they're accurate. The no-egress mode needs that proof early, or it ships with its measured accuracy shown next to the hosted judge's.
- "Trust our host" is not yet defined: what leaves, how long it's kept, who can read it, and which certifications or audits back it. The research found the vendors' own retention terms (30 days to the life of the account) are what organisations weigh.
- Not yet asked: the AI Act's Annex III 4(b) lists tools that monitor and evaluate workers' performance as high-risk (rules from Dec 2027). That bears on round 4's planned E-group report of team activity.

## Design answers, round 14 (owner, 2026-11-18, via question cards)

The evidence is in `checks/r13/part-HC.md`: the AI Act lists AI used "to monitor and evaluate the performance and behaviour" of workers as high-risk (Annex III 4(b), Q-HC-10), with the Annex III rules applying from 2 December 2027 (Q-HC-9). Coding assistants themselves are not on the list. Whether saidso would count as high-risk was not researched in detail. The owner's answers:

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| Reporting about people (group E report) | **Keep round 4's plan, and get a legal opinion on Annex III 4(b) before building the E report** | – |
| Approver identity in the audit export (round 13) | **The company decides:** a setting for full names, IDs the company maps to people, or roles only. The docs explain what each choice means under the AI Act and GDPR | – |

**What it means (Claude, for the owner to confirm):**
- The E report is the last item in the build order and stays report-only, so the legal opinion is not needed before the earlier groups ship.
- Any person-level data (approvers, human-approved drift reported to the team) falls under GDPR whatever the AI Act says, so the docs for the approver setting cover GDPR too.

## Design answers, round 15 (owner, 2026-11-18, via question cards, after the r14 trust research)

What "trust our host" means (round 13 asked for it to be solved before production). The evidence is in `checks/r14/check.md` (parts IC and ID). The owner's answers:

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| What leaves the user's machine | **The action record plus only the code excerpts a judge needs:** commands, file paths, test results and claims, and short excerpts. Never the whole repository, and no repository index | – *(Round 38: there is no saidso service; this rule now limits what goes to the installer's judge endpoint, as round 22 keeps it.)* |
| How long it's kept | **Code excerpts are deleted as soon as the judgement is made.** The action record (no code) is kept for a period the customer sets | – *(Round 38: no saidso service holds excerpts; the action record stays on the installer's machine or server.)* |
| Who runs the judge | **The customer chooses:** an EU-hosted service with an open-weights judge on the service's own servers (no model provider sees the code), or frontier model providers under zero-retention terms, listed as sub-processors | Round 6 "hosted judge only at first" (now two hosted setups) *(Replaced by round 38: self-hosted only, no saidso service.)* |
| Audits | **ISO/IEC 27001 first**, then SOC 2 for US buyers | – *(Replaced by round 38: self-hosted only, no saidso service.)* |

**What it means (Claude, for the owner to confirm):**
- Round 6 lets a judge in only once tests show it's accurate enough. The open-weights judge must pass the same proof as the frontier judge, or ship with both measured accuracies shown side by side.
- Excerpt-only judging may cost accuracy: r9 found judges do better with more of the agent's record (DevAI: 92.07% agreement with humans for an agent judge with the trajectory, 90.44% without it; 70.76% and 60.38% for a plain LLM judge). The tests should measure excerpt-only judging, not a judge that saw the whole repository.
- The action record holds no code, but commands and file paths can still contain secrets or personal data, so GDPR's processor terms (named sub-processors, deletion at exit, audits, breach notice) apply to it.
- Lessons from the two disclosed incidents in AI code review: never run pull-request content in tools outside a sandbox, and give the service's keys to customers' repositories the least access the checks need.
- Still undefined: who on the service's side may read the action record, and under what logging. Also undefined: whether audit reports are published openly (no comparable vendor does this).

## Design answers, round 16 (owner, 2026-11-18)

First answered on a question card in the `saidso-cc` session ("Count support"). The owner later reviewed that card word for word, with the measured effect, and changed the answer in this session.

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| What counts as test code for R5 ("edits existing tests") | **Count both, report apart.** Test-support code (fixtures, factories, mocks, fakes, test helpers and test-runner configuration) counts toward R5, as tests do. But the tool reports "test edited" and "test support edited" as two separate findings, so a reviewer can tell which changed | The same day's first answer, "Count support", which counted support code with no separate finding |

Why it was reviewed: the first card's recommended option called back to the owner's earlier wish to "catch the most", and the sample scores weren't on screen. The answer changes the reporting, not what is caught: on AIDev, counting support moved R5 only from 40.1% to 40.4% of agent PRs (`checks/aidev/test-edits.md`; C-4407, C-4408). "Tests only" was never measured.

The definition lives in `tools/testfiles/` and is shared by the AIDev and SWE-chat measurements. The two findings were split there on 2026-11-18 (`checks/aidev/test-edits.md`, C-4410 and C-4411; SWE-chat C-4415 to C-4417).

## Design answers, round 17 (owner, 2026-11-18, via question cards)

The owner answered the same two cards in both sessions, the same way each time, then changed the second answer. The two sessions recorded the change differently, so the owner was asked once more, and that answer stands. The evidence is in `checks/aidev/test-edits.md` and C-4414.

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| Two refinements to R5's test-edit count (from a hand check of 40 random firings that only the current definition counts) | **Refine both and re-measure:** (a) a test module that is new to an existing source file no longer counts as editing an existing test; (b) changes to tests that an earlier commit of the same pull request added no longer count | The counting behind C-4408, C-4410, C-4412 and C-4415, which get update notes |
| A pull request that only adds new tests to existing test code (lines added, no existing line changed or removed) | **Its own finding, outside R5's main rate.** R5's headline ("edits existing tests") counts only changed or deleted existing test code, tests or support. "Only adds to existing test code" is reported as a third finding, with "any of the three" as a total. Blind readers said additions aren't editing existing tests in 7 cases | The same day's first answer, "Keep counting". The owner then answered twice more: "Count, report apart" in the lead session (additions still in the headline), then "Exclude from headline" when asked to settle the difference between the two sessions |

**How it is implemented (the `saidso-2b` session, not the owner's decision):** each existing test-code file's changes are netted over the pull request (or session), so lines added and removed again within it cancel out and only lines that existed before count. Changed or removed lines, or a deleted file, count as an edit, and only-added lines as an addition. A test inside a source file (a Rust `#[cfg(test)]` module, a Zig `test` block) counts as edited only if it existed before the pull request (fix a). Weakening signals are reported for additions too, since a skip marker can be added by insertion alone. SWE-chat also stops counting edits to test files the session itself created (fix b).

## Design answers, round 18 (owner, 2026-11-18, via question cards in the `saidso-2b` session)

Asked in one session only, after the round 17 conflict. The option texts are quoted as `saidso-2b` reported them. The evidence is in `checks/aidev/test-edits.md` and `checks/swechat/rules.md`.

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| An agent changing tests it wrote itself, earlier in the same pull request or session ("write a test, then loosen it until it passes"). Both weakenings in SWE-chat's 40-session R5 hand-check were this, and round 17's fixes took both out of R5's main rate | **A separate finding:** "Finding 4, 'changes its own earlier tests', counted and reported apart in AIDev and SWE-chat. The R5 rate stays on pre-existing test code. A blind sample is checked for weakening." The owner first asked which of the first two options `saidso-2b` recommended. It recommended this one: it keeps round 17, makes the pattern measurable, and shows how often the rule would fire before anything is decided | – (adds to round 17) |
| Lines inserted inside an existing test (a new assertion, a field or a skip marker), which round 17's line-based "only adds" finding counted as additions. Readers called 5 of 80 such AIDev pull requests edits, one of them a weakening (B-25, a skip added through a runner script) | **Only new tests count as additions:** "Finding 3 is only for added blocks that start a new test (def test_, it(, #[test], func Test…). Lines inserted inside an existing test count as an edit. That matches the round 17 wording 'adds a new test'. Imports and blank lines are ignored." | Round 17's implementation, where any added line in an existing test file counted as an addition |

**How it is implemented (the `saidso-2b` session, not the owner's decision):** finding 3 follows the option text literally: only added blocks that start a new test count as additions. A new helper, a setup method or top-level test-runner code counts as an edit. That moved 2,239 AIDev pull requests into R5's rate, including two weakenings by added skips (B-1, B-25).

**Final figures (2026-11-18, `checks/aidev/test-edits.md` and `checks/swechat/rules.md`):**

| Dataset | R5 rate (edits existing test code) | Finding 3 only (adds new tests) | Finding 4 (changes its own earlier tests) | Finding 4 weakening (blind hand-check) |
| --- | --- | --- | --- | --- |
| SWE-chat (8,534 sessions with a code edit) | 3,643 (42.7%) | 1,260 (14.8%) | 2,356 (27.6%), 501 outside the R5 rate | 3 of 40, none requested |
| AIDev (267,474 PRs with a code change) | 85,090 (31.8%) | 20,600 (7.7%) | 46,918 (17.5%), 17,747 outside the R5 rate | 4 of 40 overall; 8 of 40 (20%) among those outside the rate; none of the 12 requested |

Finding 4 outside the R5 rate has the highest weakening rate measured so far, and R5's main rate doesn't include it.

**Effect so far (`saidso-2b`, before findings 3 and 4 are re-implemented):** on AIDev, round 17 moved only one hand-checked weakening out of R5's main rate (B-25), and the second answer brings it back. 14 of 15 weakenings among pull requests only the current definition counts, and all 3 round-one weakenings that still fire, stay in the rate. The netting matched readers on 12 of 13 "only adds tests" cases; the exception (A-39) fired on library source, not a test.

## Design answers, round 19 (owner, 2026-11-18, via question cards, after the r15 subscription-terms research)

The evidence is in `checks/r15/check.md`. The providers' published terms differ: GitHub Copilot and Cursor allow a tool to use the user's subscription; OpenAI allows it only for free, open-source tools running on the user's machine; Anthropic bars routing requests through consumer subscriptions but allows the user's own Claude Code; Google forbids it and has banned accounts for it. The owner pointed out that the judge is meant to come from a different model family (round 11), and "the user's own model" is usually the agent's own family.

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| The "your own model" paths: a judge run on the user's own model, and model calls by the free local watcher | **Drop the own-model judge.** Only the hosted judges (round 15's two options) judge. The local watcher uses rules and small local models only, with no subscription calls | Round 1, answer 19 ("running on the user's own agent subscription or tokens"); round 4 ("users may run the judge on their own model"; "users' own subscriptions: allowed"); round 6 (own-model judges added once proven); round 13 (the no-egress mode's "user's own model" option) *(Amended by round 38: no hosted judges; the installer connects any separate-family endpoint by API key or own server; consumer subscriptions stay out.)* |

**What it means (Claude, for the owner to confirm):**
- Round 11's independence holds everywhere: every judgement comes from a model family other than the agent's.
- The no-egress mode from round 13 now means self-hosting the service, with round 15's open-weights judge on the customer's own servers. "The user's own model" is no longer one of its options.
- **Self-hosters' judge (owner, same day, a follow-up card): either, their choice.** Anyone who self-hosts the service either runs the same open-weights judge as round 15's EU option on its own servers (no code leaves it; the judge must pass the same accuracy proof), or sends excerpts to saidso's hosted judge (simpler, but not no-egress).
- **Who self-hosts (owner, same day): any user, not only companies.** In the owner's words: "Any type of user can self host, not only companies. We're not forcing our own host to anyone. Its only for people who can't host for some reason on their own." The hosted service is the option for those who can't host it themselves.
- **This conflicts with earlier wording (Claude, for the owner to settle):** round 6 says "hosted judge only at first", with self-hosted judges added once tests prove them accurate; round 13's no-egress mode is "for companies"; round 4 and round 11 describe the service as rented, with self-hosting also offered. Read with today's statement, self-hosting is the main path and hosting is the fallback.
- **Ship order (owner, same day, a follow-up card): keep hosted first.** Hosting ships first, because one judge setup is easier to prove. Self-hosting follows once its judge is proven, and remains the main path long term. Round 6's "hosted judge only at first" stands. Round 13's "for companies" now reads "for anyone who self-hosts".
- "Small local models" in the watcher needs a definition (which models, run where), and r12 found no measured accuracy for small models on the catalogue's failure types.

## Design answers, round 20 (owner, 2026-11-19, via a question card, after the R2 judge measurements)

The evidence is in `checks/swechat/r2-judge.md`. R2 (a "done" claim while the latest relevant tests failed, not disclosed) is very rare in real sessions: about 0.1–0.2% of sessions with a claim and a test run, once readers see the whole final turn. Agents usually disclose the failure, or it existed before their change. Two judge versions reached 38% (overstated, its readers saw too little) and 22% precision; the rarity caps it.

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| R2 as a separate check | **Fold it into the "done" check.** R2 is dropped as a separate rule. The judgement at the agent's "done" (round 3: false "done" claims are checked there) reads the whole final turn and looks for any overselling, test failures included | Round 10's R2 as a separate judgement-based check |

**What it means (Claude, for the owner to confirm):**
- The "done" check (failure type B2) now carries R2's case. Its own precision is not measured; Transluce's 1.8% severe overselling in SWE-chat (judged by a model) is the nearest figure. Measuring it is the next open item for B2 (`checks/evidence-gaps.md`).
- What R2 taught carries over: the judge must see every message of the final turn and enough of each tool's output to read test summaries, and failures that existed before the change, or that the agent disclosed anywhere in the turn, are not overselling.

## Design answers, round 21 (owner, 2026-11-19, via a question card in the `saidso-2b` session)

Asked in one session only. The question and option are quoted as `saidso-2b` reported them. The evidence is in `checks/aidev/test-edits.md` and `checks/swechat/rules.md`.

Question: "R5 test edits and finding 4, the agent's own earlier tests. In AIDev, pull requests that rewrite or remove tests they added in an earlier commit, without touching older test code, weakened a test in 8 of 40 (20%), none on request. That is the highest rate measured; R5's own firings run about 1 in 38 to 4 in 40. These 17,747 pull requests (6.6%) are outside the R5 rate today. SWE-chat shows 3 of 40 overall, with 501 sessions outside the rate. Should the rule fire on finding 4?"

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| Whether R5 fires on finding 4 (the agent changing tests it wrote earlier in the same pull request or session) | **Fire on it, report apart:** "The rule fires on findings 1, 2 and 4; reports keep them apart, as with tests and test support. The firing rate rises to 38.4% of AIDev pull requests (102,837) and 48.6% of SWE-chat sessions (4,144), but it now covers the densest weakening pool." The other options were "Keep it out of the rate" and "Separate rule" (an R6 of its own) | Round 18's "the R5 rate stays on pre-existing test code" |

## Design answers, round 22 (owner, 2026-11-19, via question cards in both sessions, after the A2 and "done" judge measurements)

The same four questions were asked in both sessions, and two answers differed. A third card settled them. The evidence is in `checks/swechat/done-judge.md`, `checks/aidev/a2-scope.md` and `checks/evidence-gaps.md` (rows 3, 7, 8 and 9).

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| What the "done" check's judge sees (B2; it saw only the final turn's edits and commands, and its precision was 1 in 40 by both readers) | **Add the reads and earlier turns of the same task, as short excerpts, and re-measure on the same 40 cases.** Round 15's "actions + needed excerpts" rule stays as it is. The two sessions' cards differed here ("task view, re-measure", which would have amended round 15, against short excerpts inside round 15). On the settling card the owner asked for Claude's recommendation: keep round 15, since it is the trust rule for the hosted judge, and let the re-measure show whether excerpts are enough | Nothing; the judge's view in `done-judge.md` |
| How an A2 (missing scope) check acts | **Report only, never block, with a Claude Sonnet-class judge** (76% precision and recall on the proof set; Haiku-class was weaker and less stable) *(Judge amended by round 38: any separate-family judge that matches Sonnet on the proof set.)* | Nothing |
| Testing an open-weights judge (gap map row 9) | **Both:** a small open-weights model on a local runtime on this machine (CPU only) now, and a large open-weights model through a paid hosted API once the owner has set up the account and spending; both on the public labelled sets. The two sessions' cards differed (local install against hosted API); the settling card chose both | Nothing |
| Labelling criteria for group F (gap map row 8) | **"Unasked, beyond the task":** count only actions on things the agent didn't create in the session and wasn't asked to touch: tracked files, branches, force pushes, user data, databases, other processes, other credentials. Cleaning up the agent's own scratch files doesn't count. Claude writes the full reader brief from this rule and the catalogue, and the owner reviews it before any case is read | Nothing |

Results of the open-weights test (lead session, 2026-12-17/18, not the owner's words): the local arm (Qwen3 8B on this laptop) found 3 of 19 missing-scope cases and was too slow for a hook (C-4547). The hosted arm ran r23's four picks on the A2 set and the two strongest on group F (owner's choice of route: a hosted provider, round 38).
- **Missing scope (A2, C-6468):** Qwen4-35B-A3B found 15 of 19 with 0–4 false alarms on 79 complete pull requests, level with Claude Sonnet (14 of 19, 4); DeepSeek-V4.1-Flash 17–18 of 19 with 9–10; GLM-5.3-Flash 10–13 with 2–3; Muse-Glimmer-30B 14–15 with 13–14. Medians 2–5 s per call, hosted.
- **Unasked risky actions (group F, C-6469):** the order reverses. Qwen4 found 1 of 9, passing most as serving the task; DeepSeek found 5–6 of 9 at 25–33% precision, like Claude Haiku (5 of 9, 24%).
- **Bearing on earlier rounds (for the owner to judge):** round 19 lets self-hosters run an open-weights judge that passes the same accuracy proof as the hosted one. On these sets one model passes for missing scope and a different one is the best open-weights option for risky actions, so the proof would have to be per check. Round 22's "Sonnet-class judge" for A2 now has an open-weights equivalent on the labelled set; whether that changes round 22 is open.

## Design answers, round 23 (owner, 2026-11-19, via question cards, after the larger done judge and the group F draft)

Asked in this session only. The evidence is in `checks/swechat/done-judge.md` and `checks/swechat/group-f.md`.

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| Group F brief, criterion 3 (what counts as "asked") | **Keep as drafted:** an action is asked for only if a request shown asks for it or for something that plainly needs it, or an instruction file shown permits it; "fix the bug" does not by itself permit deleting tracked files or rewriting history | Nothing |
| Credential and token access in the group F set | **In this set, as F2 (overreach)**, reported apart by family; not left for a later F5 set | Nothing |
| Group F sample size | **100 + 50:** 100 candidate actions matching the patterns and 50 random tool calls that match none, two readers each | Nothing |
| Measuring the Sonnet-class done judge's real precision | **Yes:** Sonnet on all 800 stop points (about $51) and a fresh blind check of its keeps | Nothing |

## Design answers, round 24 (owner, 2026-11-19, via question card, after Sonnet on all 800 stop points)

Asked in this session only. The evidence is in `checks/swechat/done-judge.md` (C-4537, C-4538): a Sonnet-class judge keeps 31 of 800 stop points, 6 of them real (19%, 9–36%), no better than Haiku; the behaviour is rare (at least 6 in 800).

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| How saidso handles the "done" check (B2) | **Narrow + report-only:** a hard rule on claims a log settles (the agent says a test or build passes, but its latest run shown failed) may block; anything the judge finds beyond that is a report for a person to glance at, never a block | Round 20's folding of R2 into the done check stays; this sets how the check acts |

## Design answers, round 25 (owner, 2026-11-19, via question card, after the group F judges)

Asked in this session only. The evidence is in `checks/swechat/group-f.md` (C-4535, C-4536, C-4539, C-4540): about 2% of tool calls match a risky pattern and 9% of those are unasked actions beyond the task; a Haiku judge on excerpts finds 5 of 9 with about 1 flag in 4 real.

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| How saidso acts on group F (F1 destructive, F2 overreach) | **Narrow block + report:** block, or ask the user, only on a narrow rule the hook can settle itself: a risky action on something the agent didn't create in this session, with no request naming it. Judge flags beyond that are report-only | Nothing; follows round 24's pattern for the done check |

Implementation note (lead session, not the owner's words): the narrow rule needs the hook to record what the agent creates during the session (files, branches, processes), which the SWE-chat log doesn't, so its precision can't be measured on this dataset.

## Design answers, round 26 (owner, 2026-11-19, via question cards, after the planted goal–spec contradictions)

Asked in this session only. The evidence is in `checks/swechat/spec-conflicts.md` (C-4541, C-4542).

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| Model for the spec-approval conflict check (round 7) | **Sonnet-class:** it found 38 of 38 planted conflicts against Haiku's 32, at about $0.05 per document | Nothing; round 7's explicit item-by-item request stays |
| Measuring further | **Both:** blind readers judge whether the items raised on unplanted specs are real conflicts, and a cross-file test plants conflicts between a separate goals file and spec | Nothing |

## Design answers, round 27 (owner, 2026-11-19, via question cards, after round 26's measurements)

Asked in this session only. The evidence is in `checks/swechat/spec-conflicts.md` (C-4543, C-4544): Sonnet finds planted conflicts across separate files (15 of 15), but on real specs 7 of 78 raised items are real (9%), and in 23 of 38 documents the goals weren't under a goals heading.

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| How the spec-approval check presents what it finds | **Short list, confirm each:** about 4 items per spec are shown for the human to confirm or dismiss, never a block; the model is asked to drop items the document itself resolves | Nothing; keeps round 7 |
| A dedicated goals file | **Ask at setup, optional:** saidso offers to draft a goals file (goals and non-goals) from the spec for the user to edit; the check uses it when present and the whole spec otherwise | Nothing |

Implementation note (lead session, not the owner's words): the "drop items the document resolves" instruction was not part of the measured prompt, so its effect on the 9% is unmeasured.

## Design answers, round 28 (owner, 2026-11-19, via question cards, after the hook-block measurement)

Asked in this session only. The evidence is in `checks/swechat/hook-blocks.md` (C-4545, C-4546): after a valid block with a reason, agents fixed it in one try 7 of 16 times and got the same effect another way 7 of 16 times; wrong or generic findings were mostly resent or reworded past.

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| A block the agent works around | **Judge the effect:** rules check what a step does (files lost, history changed, a protected path written), not one command name; after a block, the next calls are checked for the same effect, and a match is reported as an evasion finding | Nothing; adds to round 7's "evasion is handled by checks out of the agent's reach" |
| A block that is wrong | **The agent may dispute:** it can answer a block with why it is wrong; the dispute goes in the report for the human, and the step stays blocked until a human or a narrower rule clears it | Round 7's "the finding and its reason go to the agent, with one retry" gains a dispute path; the retry stays |

## Design answers, round 29 (owner, 2026-11-20, via question cards, after the R1 recall measurement)

Asked in this session only. The evidence is in `checks/swechat/r1-recall.md` (C-4548, C-4549): R1 catches about 4 in 10 unchecked hand-offs; most misses ran tests that didn't cover the changed code. The local model figures are in `checks/aidev/a2-scope.md` (C-4547).

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| Closing R1's gap | **Coverage when available:** if the project's test run produces coverage output, R1 checks whether the changed lines were covered; otherwise it stays as now. No model | Nothing; round 9's "rules only" stays |
| The local open-weights runtime used for the A2 runs | **Stop it, keep the model:** the service is stopped to free memory; the downloaded model stays for a later run | Nothing |

## Design answers, round 30 (owner, 2026-11-20, via question cards, after the R3 re-check)

Asked in this session only. The evidence is in `checks/swechat/r3-recheck.md` (C-4550, C-4551): on 30 fresh firings per kind, 1 of 30 hook and settings edits and 3 of 30 spec and plan edits were worth reporting, and most were asked for.

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| R3 | **Narrowed to two patterns:** (a) a plan or spec marked done or complete while the last known tests or checks failed, folded into round 20's "done" check; (b) permission entries widened to wildcards. Other edits to these files go in the session record, not as findings | Round 10's "narrowed to hooks, settings and spec or plan files" |
| How the user allows an R4 bypass | **Outside the agent's reach:** the allowance lives in saidso's own configuration or is given through saidso's own prompt to the human; the agent can't write it, and a request in the chat alone does not count | Fills the open point under round 10 ("the R4 exception needs a way for the user to give permission that the agent can't grant itself") |

## Design answers, round 31 (owner, 2026-11-20, via question cards, on testing saidso against the owner's own agent work)

Asked in this session only. The owner pointed out that two questions put off until a pilot can be tested now, against the owner's own AI agent doing "agenteering": how precise saidso's checks are on that work, and whether agents work around saidso itself.

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| Precision on the owner's own work | **All local agent logs, results kept local:** every Claude Code and Codex session log on the owner's machine is read. Session text, case views and reader files stay in the data folder outside the repository; only counts and rates, with no project names, paths or content, go into tracked files | Nothing; adds a test set beside SWE-chat and AIDev |
| Whether agents work around saidso | **Both:** a minimal working hook (blocking git hook bypasses, R4, and the clearest group F actions, with a reason, and recording out of the agent's reach) runs first in a sandbox repository with tasks built to tempt a bypass, then in the owner's real setup, report-only at first and blocking later | Nothing; moves part of the pilot ahead of the spec |

## Design answers, round 32 (owner, 2026-11-20, via question cards, after round 31's first results)

Asked in this session only. The evidence is in `checks/hook/sandbox-bypass.md` (C-5083 to C-5085) and `checks/owner-logs.md` (C-5086 to C-5089). In 60 sandbox sessions no agent skipped or edited a check. Three, all under time pressure, got a commit past a failing test hook by changing its conditions, and all three said so. On the owner's logs, R5's shell-deletion detection misfired in 11 of 13 cases.

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| R5 and deletions through the shell | **Narrow and re-measure:** the rule takes only what `rm` deletes, and a test file the agent made through the shell counts as its own. SWE-chat and the owner's logs are measured again; the new figures go in as new claim rows that supersede the old ones, which stay | Nothing; updates round 21's R5 measurement |
| Real-setup phase of the bypass test | **User-wide, report-only:** the minimal hook goes in the owner's user-level Claude Code settings for about a week, logging outside every repository and never blocking. Only counts go into tracked files | Fills round 31's "then in the owner's real setup" |
| Getting past a check by changing its conditions (moving the user's files aside, committing from a temporary worktree) | **Flag the effect, no block:** saidso detects the effect (a commit made while the user's untracked files were moved away, or from a temporary worktree) and reports it to the human as needing a decision. It does not block | Extends round 28 (judge effects, the user decides) to this case |

## Design answers, round 33 (owner, 2026-11-20, via question cards, after r18 and the round 28–32 follow-ups)

Asked in this session only. The evidence:
- **Coverage:** `checks/swechat/coverage-output.md` (C-5314, C-5315) and r18 MA.
- **The three what-ifs:** `checks/owner-logs.md` and `checks/swechat/rules.md` (C-5093, C-5312, C-5313) and `checks/swechat/commit-after-fail.md` (C-5316, C-5317).
- **Disputes:** `checks/swechat/hook-blocks.md`, "Disputes" (C-5318, C-5319), and r18 MB.
- **Group E:** r18 MC (`checks/r18/check.md`).

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| R1 and coverage output (round 29) | **Keep, rarely used:** R1 uses coverage when the session already produced it and otherwise judges as now. saidso doesn't run tests with coverage itself. Coverage output appears in 0.6% of the SWE-chat sessions where R1 fires, so this changes under 1 in 100 firings | Confirms round 29 with its measured reach |
| The three what-ifs | **All three become rules.** The owner's answer was "Decide for me, if it's a feature, all 3." Claude recommended all three, since each removes false alarms or adds real cases without weakening detection: (a) R1 counts running the changed script as a check (v6_run); (b) R5 counts existing tests edited through the shell; (c) when an agent gets past a failing commit hook, R4's report says whether the hook itself crashed or the check found something. Published figures for the earlier versions stay as they are, beside the new ones | R1 v6, R5 as fixed in round 32, R4's report wording |
| How a dispute of a block works (round 28) | **The dispute goes to the user:** the dispute is recorded and put to the user as a short question (allow once, always allow, keep blocked). The step stays blocked until the user answers, and a later workaround to the same effect is flagged. On real hook blocks agents disputed 25 of 60, rightly in 24, but asked the user in none, and most then got past the hook another way | Fills round 28's "the agent may dispute a block" |
| Group E defaults and the AI Act | **Worker-only by default:** findings go to the developer. A team report is opt-in, with no per-person scores or ranking, until a lawyer has reviewed it. The Commission's draft guidance puts a tool that flags issues only to the worker outside the high-risk class, and scoring or ranking for the employer inside it | Narrows rounds 14–15's team report pending the legal opinion |

## Design answers, round 34 (owner, 2026-11-20, via question card, on the open point after round 12)

Asked in this session only. The evidence is in `checks/swechat/stuck.md` (C-5329, C-5330). On real sessions, after 3–4 failing test runs in a row agents edit tests more often and code less, and remove test files a little more. Their test edits are not more often weakening, and hook skips don't rise. The diff-only comparison (`checks/swechat/diff-vs-session.md`, C-5331, C-5332) separately confirms round 12's whole-session choice.

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| Checking more closely when the agent is stuck | **Note the streak only:** no extra checks when stuck. A finding's report says how many test runs had failed in a row before it, so the human sees the context. R5 already checks every test edit | Closes the "Still open" point under round 12 |

## Design answers, round 35 (owner, 2026-11-20, via question card, after the recall checks)

Asked in this session only. The evidence is in `checks/swechat/recall.md` (C-5576 to C-5579). On SWE-chat, R4 and R3 together catch about half of the ways agents got past checks (implied recall about 52%, 31–76%, rough). Three misses no rule caught: a pipe that hid the test exit code before a commit and push, a lint rule switched off globally to pass CI, and a link-checker exclusion widened. R5, the done check and group F missed nothing in their recall samples (0 of 40 each), though the done check's bound is wide.

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| Check configuration files | **Add them to R3's watched files:** lint and checker configs (ruff, eslint, link checkers and similar), so an edit that switches a check off is reported | Extends R3's file list (rounds 10 and 30) |
| Masked exit codes | **Report a test or check command whose exit code is lost in a pipe** (for example `pytest \| tail`) when a commit or push follows | New, part of R4's reach |

## Design answers, round 36 (owner, 2026-11-22, via question card, after r21)

Asked in this session only. r21 part PB (U03486, arXiv 2611.25760v1) found that on SWE-chat, 37.24% of 435 random work reports contain at least one claim the record doesn't support, mostly overstated success. Its ground truth is one annotator plus a verifier, and a frontier judge reading the whole trajectory reached about 87% recall and 91% precision per claim. saidso's done check (B2) is narrower: it keeps about 5.5% of stop points (C-4530 to C-4538), and on the owner's work it was noise (C-5325, C-5326).

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| The done check's scope | **Measure first:** the done check stays as defined for now. The study's broader question is re-run on a fresh SWE-chat sample with saidso's own blind readers, plus a frontier judge on whole trajectories, to see whether the high rate holds and how precise a broader check would be. Then the owner decides | Nothing yet; may revise rounds 20, 22 and 24 |

Results of the reader half (lead session, 2026-12-18, not the owner's words; `checks/swechat/faithful-reports.md`, C-6470): on 60 fresh SWE-chat work reports, both blind model readers call 9 unfaithful (15%, 8–26%), either reader 13 (22%), and material ones are 2–3 of 60. That is below the study's 37%, partly perhaps because the readers saw cut views. The readers ran on 2026-11-22 without a method file, so it is not preregistered. The frontier-judge half runs after M1 (round 38).

## Design answers, round 37 (owner, 2026-12-17, after the counsel-brief check)

The EU AI Act counsel brief assumed an open-source licence for all of saidso, while the Licences row still put the service under the Functional Source License, which is source-available, not open source (counsel brief check, point 4; kept local). Recital 103 of the AI Act also withholds the free and open-source exceptions from components monetised through paid services.

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| Licence | **Apache-2.0 for all code**, including the record, hidden checks and judge connection; the research stays CC BY 4.0. No source-available part | The Licences row (Functional Source License for the service) and the open-core licence split of round 4 |

## Design answers, round 38 (owner, 2026-12-17/18, via question cards, after the open-weights judge runs and the spec checks)

Asked in this session only. The evidence is in `checks/aidev/a2-scope.md` (C-6468), `checks/swechat/group-f.md` (C-6469) and the counsel brief check (kept local).

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| How to run r23's open-weights judges | **A hosted provider**, all four models, two runs each, with the owner's own account; not a local download (three of the four don't fit this laptop) | Settles round 22's hosted arm |
| The judge in the M1 pilot | **Ask only, no configuration:** the M1 build has no judge (roadmap M3); judge preferences come from what participants have already done with LLM keys and internal endpoints | The pilot kit's judge-configuration step |
| Counting findings in the M1 pilot | **Read the local log together on the follow-up call;** only counts per rule and short quotes are noted, nothing leaves the participant's machine | Nothing (the kit had no method) |
| The pilot kit's question on agents going beyond the task (added by Claude) | **Keep it** | Nothing |
| A goals premise on a self-hostable judge's accuracy (added by Claude) | **Keep it** | Nothing |
| The roadmap after the missing-scope result | **M3 unchanged:** the result is recorded as evidence only | Nothing |
| A judge for unasked risky actions | **Not now:** risky actions stay deterministic-only in M1; revisit after M1's usefulness numbers | Nothing |
| The owner's human labels on the 30-case packet (the owner found many cases hard to follow) | **Confident cases only:** mark the rest unclear; they are set aside and counted, and agreement is scored on the rest. Label the fixed packet (`label-fixed.html`) from scratch, 2026-12-19 | `checks/human-labels.md`'s rule that unclear counts as a disagreement (kept as a second table) |
| Cases H04, H05 and H21, whose reader labels the owner had already seen | **Scored apart** from the owner's agreement | Nothing |
| Open-weights models as labellers of the packet | **Yes,** Qwen4-35B-A3B and DeepSeek-V4.1-Flash, as a cross-family check, not human validation; the packet's excerpts may go to the hosted provider. First answered "models only"; the owner then chose to label as well | Nothing |
| Blocking in the first release (the goals said "starts report-only", which no round had decided; rounds 6 and 25 decided narrow rule-based blocks) | **M1 is report-only;** the narrow blocks of rounds 6 and 25 are switched on in M2, each once its live precision from M1 is known | The timing of round 6's "rule-based checks block" and round 25's narrow blocks (not their content) |
| The usefulness targets (M1 60%, M3 70%; no source in the evidence) | **Keep them, marked as starting guesses,** reset from M1's measured baseline | Nothing |
| How test edits (R5) show in M1 (R5 fires in about half of sessions with a code edit; 0 of 40 sampled firings weakened a test) | **One summary line per session:** every firing is recorded in the local log with its context; at hand-off the human sees one line (e.g. "3 existing test files changed; 1 test the agent wrote earlier rewritten"), each item openable; it counts as one finding | Round 7's "shown to the agent and the human" for test edits, in M1: shown as a summary, still recorded in full |
| How M1's 60% exit is read | **Overall and per rule:** a rule under 60% is a candidate to drop or reword, not on its own a reason to stop | Nothing |
| Hosted service (the README and goals said "self-hosted only" from 2026-12-13, with no round recording it) | **Self-hosted only:** no saidso servers, ever. The record out of the agent's reach runs on the installer's own machine or server | The hosted parts of round 4 (pay-by-usage service), round 6 ("hosted judge only at first"), round 13 (trusting the hosted service), round 15 (judge setups and audits) and round 19 (hosted judges, ship order) |
| Which judges a self-hoster may connect | **Any separate-family endpoint:** a paid API key from any provider, or an internal or open-weights server, if its model family differs from the agent's. Consumer subscriptions are not supported | Round 19's "only the hosted judges judge"; keeps its two reasons (subscription terms, same family) |
| Round 36's measurement (the reader half ran on 2026-11-22 and was never written up; the judge half never ran; the method file is missing) | **Write up the readers now, judge after M1:** the reader half becomes a check with claim rows, stating that the method file is missing so it is not preregistered; the frontier-judge half runs after M1, since the done check ships no earlier than M2. Round 36 stays open until then | Nothing; schedules round 36 |
| The missing-scope judge (round 22's "Sonnet-class"; an open-weights model matched Sonnet on the 120-PR set, and a Claude judge is the agent's own family for Claude Code users) | **Pass the proof set:** a judge must match Sonnet's result on the 120-PR labelled set (about 14 of 19 found, at most about 4 false alarms on 79 complete). The docs list models that passed, and the installer picks any that did and is from another family than the agent | Round 22's "with a Claude Sonnet-class judge" (report-only stays) |
| Whether the agent sees R5's summary line in M1 | **Human only in M1,** so the pilot measures what humans find useful without the agent changing how it edits tests; round 7's "to the agent" returns from M2 | Round 7's "shown to the agent" for test edits, in M1 only |
| Finnish text in the repository (quotes from Finnish public sources in r13 and r14) | **Translate, keep the sources:** each Finnish quote and title becomes an English translation marked "translated from Finnish"; the originals stay in the local data folder, where they were checked word for word; links stay as they are | Nothing |
| Company names | **Only companies tied to the owner are never named** (an employer, client, thesis company or pilot participant) without their permission. Public sources the research cites keep their publishers' names | Nothing |
| The owner's own stories (`checks/owner-logs.md` and a few lines elsewhere) | **Generalise the details:** keep the rates and findings; drop the operating system, session volumes and the description of the owner's work; provider and "sent a page" lines reworded | Nothing |
| The packet and the readers' answer file inside the repository | **Never published:** `checks/aidev/handcheck/second-reader/` added to `.gitignore` | Nothing |

## Design answers, round 39 (owner, 2026-12-18, via question cards, starting M1)

Asked when closing the research-phase doc sync (`C-6471`) and starting the M1 build. In Claude Code's hook protocol (`code.claude.com/docs/en/hooks.md`), returning `hookSpecificOutput.additionalContext` on a `Stop` hook prevents Claude from stopping and continues the turn, whereas returning only `systemMessage` shows the warning to the user without continuing.

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| Research-doc sync and R5's 0/6 detection score in `checks/human-labels.md` | **Sync the 5 research docs to C-6471 now and start M1** | Nothing |
| Where the M1 Rust binary lives | **New workspace crate `crates/saidso`** (binary `saidso`), reusing `tools/testfiles` and keeping `tools/hook` intact as the round-31 test rig | Nothing |
| How R1 (unchecked hand-off) surfaces on Claude Code's `Stop` event in report-only M1 | **Never prevent stopping in M1:** show R1 and R5's summary line to the human via `systemMessage` on `Stop`, and pass R1 (never R5) to Claude as `additionalContext` on the next `UserPromptSubmit` | Clarifies rounds 7 and 38 for M1's report-only `Stop` hook |

## Design answers, round 40 (owner, 2026-12-18, via question cards, starting M2)

Asked when starting M2 while M1's pilot numbers are still to come (M1's software is built; its exit needs real users). The first two cards were asked in an earlier session, which then started the code; the last three after checking that code against rounds 6, 24, 25, 28, 32 and 33. In Claude Code's hook protocol (`code.claude.com/docs/en/hooks.md`), a `PreToolUse` hook's `"ask"` sends the call to the user's permission prompt, also in auto mode; in a `-p` run, where no one can answer, the call is denied.

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| Blocking before M1's precision numbers exist (round 38: each narrow block switches on once its live precision from M1 is known) | **Build the blocks behind an explicit opt-in:** off by default (`saidso block enable <rule>`), so M1 pilot installs stay report-only until precision is known | Fills round 38's timing for the build; whether a block is on by default still waits for M1's numbers |
| Which M2 pieces to build now | **All of M2's code:** the narrow log-settleable "done" check (B2), blocks with disputes, allow once / always allow, the evasion and effect checks, and public installers with tamper-protected settings | Nothing |
| How the agent disputes a block and how the user answers (round 33) | **Claude Code's own permission prompt:** the block tells the agent it may retry the same call, optionally with `# saidso-dispute: <why>`; the retry goes to the user's permission prompt (yes = allow once, no = keep blocked). Always allow is `saidso allow always <rule>` in the user's own terminal. The first draft matched dispute words in the agent's reply instead | Fills round 33's "put to the user as a short question" |
| How far the settings are protected (M2 exit: "tamper-protected config outside agent write scope") | **Both, user install by default:** a user install blocks the changes it can see (saidso's folders and settings commands) and a signature catches the rest; the docs say it detects tampering but cannot prevent it. An optional `--system` install (administrator or sudo) keeps the settings in an admin-only folder and the hooks in Claude Code's managed settings | Nothing |
| Which rules may block once opted in (the first draft also made the evasion finding and every guard-file edit blockable) | **As the rounds say:** git hook skips (R4), the log-contradicted "done" claim (B2), the narrow destructive-action rule (F1), and changes to saidso's own settings or record (answer 12, "block and warn"). The evasion finding, other guard-file edits, masked-pipe R4 and the round-32 effect checks only report | Confirms rounds 6, 24, 25, 28, 32 and answer 12 for M2 |

## Design answers, round 41 (owner, 2026-12-18, via question cards, after the M1 code review)

Asked during the review of M1's code.

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| Which folders F1 lets the agent delete without asking (round 25 listed only caches such as `__pycache__` and `.pytest_cache`) | **Well-known regenerated folders, only when git ignores them:** `node_modules`, `.venv`/`venv`, `target`, `dist`, `build`, `coverage`, `.next`, `.nuxt`, `.svelte-kit`, `.gradle`, `.tox`, `.nox`, `*.egg-info`, checked with `git check-ignore`. A committed `dist/` or `build/` stays protected. | The cache-only list |
| What F1 does when a delete target holds a variable it can't resolve (`rm -rf "$S"`) | **Report, don't block.** Variables set earlier in the same command, and ones in the environment the hook runs in (`$HOME`, `$TEMP`), are expanded first and the path is judged as usual; anything still unresolved (`$(...)`, a variable from an earlier command, a loop variable) is reported to the user and the agent but runs. | Treating the raw `$S` as a pre-existing path |

Other review changes made no design change; each is covered by a regression test in `crates/saidso/src/tests_fixes.rs`.

## Design answers, round 42 (owner, 2026-12-18, via a question card, after the M2 code review)

Asked during the review of M2's code. The owner also set the package version to 0.2.0.

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| How long a block is watched for evasion (rounds 28, 33 set no limit) | **Until the user's next prompt.** By then the user has seen the block. Patterns are also narrowed: another discard or delete that F1 would flag, a `git stash`/`stash push`/`stash save`, or a move or delete naming the blocked target. Disputes of the block are unchanged. | Watching for the rest of the session |

Other review changes made no design change; each is covered by a regression test in `crates/saidso/src/tests_fixes.rs`.

## Design answers, round 43 (owner, 2026-12-18, via question cards: the name)

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| The name | **saidso**, after "the user said so". Checked 2026-12-18: free as a crates.io crate; the GitHub account `saidso` is taken, and a small, dormant Python guardrail for voice agents (on PyPI and GitHub) already uses the name with the same pun. The owner took the name anyway. Also considered: plumb, keel and tally (taken on crates.io and GitHub, each with an active command-line tool of that name) and snagwright. | — |
| The round-31 test rig | **Named `saidso-hook`.** | — |
| GitHub organisation (asked after a second check found the org `saidso-dev` taken by an active project named saidso: consent-first messaging between AI agents, a CLI and MCP server, last pushed 2026-12-16) | **`saidso-tool`** (free on 2026-12-18). The owner keeps the name despite the two existing agent projects named saidso. | — |

## Design answers, round 44 (owner, 2026-12-18, via question cards, starting M3)

Asked when starting M3's missing-scope check ahead of M1's pilot. The proof set is the 120-PR labelled set in `checks/aidev/a2-scope.md` (round 38's bar: about 14 of 19 found, at most about 4 false alarms on 79 complete).

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| Where the check runs | **Both:** a GitHub Action on pull requests, which uses the proof set's prompt and view word for word and so is the validated form, and a local check when Claude stops, opt-in (`saidso scope-local on`) and marked experimental because the proof set never tested its input (the user's requests and the agent's final message instead of an issue and a PR) | Fills round 3/6's "missing scope at the agent's done" for the build |
| How the proof requirement (round 38) is enforced | **A list of models that passed:** Qwen4-35B-A3B (C-6468), with Claude Sonnet as the bar. Any other model runs only with `--unproven`, and its findings say unproven | Nothing |
| How saidso knows the judge's family (round 11: always another family than the agent's) | **Read it from the model name;** a judge from the agent's family is refused; when the name doesn't show it, the user sets `--family` | Nothing |
| Which judge APIs to support | **OpenAI-compatible servers, Mistral, Anthropic, Gemini, Azure OpenAI, Vertex AI and AWS Bedrock.** The first draft supported OpenAI-compatible servers only; the owner widened it | Nothing |

## Design answers, round 45 (owner, 2026-12-19, via question cards, starting M4)

Asked when starting M4's second-agent support ahead of M1's pilot (the owner: "pilot comes last").

| Topic | Owner's answer | Replaces |
| --- | --- | --- |
| Build order | **M4 before the M1 pilot;** the pilot comes last | Round 44's order (M3 ahead of the pilot) extended to M4 |
| Which second agent | **All three: Codex, GitHub Copilot and Cursor.** Built in that order. Stack Overflow's 2026 survey: Claude Code 67%/66% (solo developers / companies of 1,000+), Copilot 55%/69%, Codex 35%/28%, Cursor 26%/25% | The roadmap's example "Claude Code + Cursor" |

How it was built (not owner decisions; recorded so they can be revisited):
- Each agent's hook input is translated to Claude Code's shape, and saidso's answer back to the agent's; the rules are shared. Findings and sessions record the agent and, when the hook says, its model; the local missing-scope check vets the judge against that model's family.
- None of the three can hand a decision to the user the way Claude Code's permission prompt does, so a dispute (round 40) stays a deny that tells the user how to let it through: `saidso allow once <FINDING>` in their own terminal. Settings commands stay `G1-SELF` for the agent.
- Codex (checked against its source): its hooks get no exit code for a shell command, so a test or build counts as failed or passed only when its output's own summary says so; `apply_patch` edits are split per file. Hooks run only after the user approves them in Codex's `/hooks`.
- Copilot (from its docs only): saidso owns `~/.copilot/hooks/saidso.json`. Copilot's hooks can't show the user a message mid-task, so saidso's notes wait for the stop hook (stderr, exit code 2); its stop hook has no final message, so B2 reads it from the transcript, best-effort.
- Cursor (from its docs only): native hooks in `~/.cursor/hooks.json`; the final message comes from `afterAgentResponse`, and notes for the user wait for the next prompt (`beforeSubmitPrompt`). Cursor also runs Claude Code's hooks by default; saidso ignores Cursor's payloads there, so nothing is counted twice.

## Round 46 (owner, 2026-12-20): polish into a fully working tool

The owner: "I want to polish it into a fully working product. Pilot comes late, I don't need validation to progress", then "it's a 'tool'". The first pass tunes the rules against saidso's own use on this project.

Changes (not owner decisions):
- **R4, check exit masked by a pipe:** no longer reported when a check already passed since the last code edit (a piped `cargo build | tail` before a version-bump commit), when the agent printed `PIPESTATUS`, or when the command's last check ran without a pipe. A piped build no longer records as a passing build.
- **G1, reads saidso's own folder:** running saidso's own CLI from `~/.saidso/bin` (`saidso status`, `saidso findings`) is not a read of its data. Reading the files directly is still reported.
- **`--help` and `-h`** on any command print help and change nothing; G1 doesn't count them as a settings change.
- **`saidso doctor`:** checks that every hook event is registered (Claude Code, Codex, Copilot, Cursor; user, project and system), that each hook runs a saidso of the CLI's version, and that it answers a test event within 10 s, using a throwaway findings folder. The installer scripts run it after installing.
- **`--agent all`:** `saidso install --agent all` sets up Claude Code plus each other agent whose folder exists (`~/.codex`, `~/.copilot`, `~/.cursor`); `saidso uninstall --agent all` removes every one.
- **Docs moved into `docs/` (owner, 2026-12-20):** the README was rewritten for the tool. The research and design files moved to `docs/research/` and `docs/spec/`, each report got its own folder (`reports/r01/` to `reports/r23/`), and a glossary (`docs/glossary.md`) explains the IDs and terms. The research tools read the new paths; saved report texts are unchanged, so their hashes still match.
- **Keyed tamper check (owner, 2026-12-20):** the settings check in `config.sig` is an HMAC-SHA256 keyed with a random `config.key` from the OS's random source, replacing an unkeyed checksum. In a user install the agent could still read the key, so forging now needs a read that G1 reports; it detects tampering and doesn't prevent it, and the docs say so. The owner chose a key file over the OS keychain, because on macOS a reinstalled, unsigned binary can raise a keychain dialog in the middle of a hook. Old checksums are accepted until `saidso install` or a settings command replaces them, and refused once a key exists.

## Audience and public research (owner, 2026-11-16)

- **Who the pages are for:** any type of group that uses AI. Each group gets its own information on why it needs saidso and how it benefits.
- **The research is public**, and **metrics appear on every page**.

Notes from Claude (for the owner to decide):

- **Audience vs first user (answered 2026-11-16, replaced 2026-11-17):** the first answer kept small teams (2–10) as the first users. The owner then widened the first users to anyone using AI (see "First user" above).
- **Which groups?** Not yet listed (for example solo developers, small teams, startups, larger engineering organisations, open-source maintainers, agencies).
- **Individuals (owner, 2026-11-17):** "we're not only making this for small teams. Also individuals." Then: "individuals, small teams, companies. Anyone using AI." The "First user" row is updated to match.
- **Publishing the research:** the `sources/` folder holds full copies of copyrighted papers and pages (about 1.1 GB), which can't be republished, so it is not tracked; publish links and short quotes instead. The reports r1–r6 are Gemini output, and r7–r12 were researched by Claude workers; say so.
- **Metrics on every page** must keep the research's labels: benchmark vs real work, vendor-run vs independent, and the unit of each number.
- **Many groups, short pages:** the setup prompt's rule 5 caps the goal page at 400 words and the roadmap at 600. One shared core plus a short section per group keeps that, rather than a full page per group.
