# saidso — Goals

**For:** Anyone using AI coding agents (individuals, small teams, and large organisations).  
**Model:** Free, open-source, self-hosted only. No code goes to saidso servers. For LLM-judged checks, installers can use any provider (by paid API key, not a consumer subscription) or internal server—the only requirement is a different model family from the coding agent (round 38). M1 is report-only, so it never blocks work by surprise; the narrow rule-based blocks the owner decided (rounds 6 and 25) come from M2, once each rule's live precision is known (round 38).

## Goal

Catch when AI coding agents skip verification, weaken checks, leave requested scope unbuilt, or act beyond the task—and surface every finding to both the agent and the user before bad work ships.

## Outcome metrics

| Metric | How measured | Source | Target | Date |
| --- | --- | --- | --- | --- |
| Total installs | Unique downloads | GitHub Releases / crates.io | 50 installs | 2027-03-31 |
| Live finding usefulness | Useful/acted-on ÷ total findings | Pilot logs / feedback | ≥ 70% (min 100); a starting guess, reset from M1's measured baseline | 2027-04-30 |
| 30-day retention | Self-hosted users/teams active at day 30 | Check-ins / opt-in telemetry | 10 (≥ 2 teams) | 2027-06-30 |

## Premises

| Claim | Source | Checked | How to check |
| --- | --- | --- | --- |
| Unchecked hand-offs (R1 fires in 20.2% of SWE-chat sessions with a behavioural code change, 62% of sampled firings worth reporting; C-3647), missing PR scope (16% of sampled agent PRs that say they close one issue; C-4520) and unasked risky actions (9 of 100 risky-pattern tool calls; C-4535) occur on real work | `docs/research/checks/swechat/`, `docs/research/checks/aidev/`, `docs/research/checks/human-labels.md` | Partial (Claude readers; blind Gemini pass 26/30, κ 0.852; Claude Pro 19/30; owner's blind check from summaries 14/27, κ 0.48, and 14/25 confident, κ 0.52—5/5 on A2, 0/6 on R5 detection; C-6471) | 1–2 outside human devs label `label-fixed.html` (kept local because it holds dataset text; shared on request) in M1 |
| Deterministic rules fit hook timeouts; LLM judges take ~1.5–15 s, with tails to 180 s (report-only) | `docs/research/checks/evidence-gaps.md`; `docs/research/checks/aidev/a2-scope.md` (C-6468) | Yes | Hosted open-weights judges: median 1.7–4.8 s per call on prompts up to ~40k tokens; Qwen4-35B-A3B, GLM-5.3-Flash and Muse-Glimmer-30B always under 30 s, DeepSeek-V4.1-Flash 231 of 240 calls. Own-server timing not yet measured |
| An open-weights judge an organisation can host itself is accurate enough | `docs/research/checks/aidev/a2-scope.md` (C-6468); `docs/research/checks/swechat/group-f.md` (C-6469) | Partial | Missing scope: Qwen4-35B-A3B finds 15 of 19 with 0–4 false alarms on 79 complete PRs, level with Claude Sonnet (14 of 19, 4); DeepSeek-V4.1-Flash 17–18 but 9–10 false alarms. Risky actions (group F): the ranking reverses. Qwen4 finds 1 of 9; DeepSeek-V4.1-Flash 5–6 of 9 at 25–33% precision, like Claude Haiku (5 of 9, 24%). Of the two models tested on both, neither is good at both; each check needs its own test. Still needed: the same on the org's own server |
| Users will self-host and connect their own separate-family judge (API or internal server) | Owner (2026-12-13) | No | M1 has no judge (round 38): the pilot asks what participants have already connected (pilot kit questions 7–8); actually connecting one is first tested in M3 |
| Surfacing every finding won't cause alert fatigue | `docs/research/concept-notes.md` | No | M1/M2: track disable/dismiss rate |
| Agents won't bypass hooks or tamper with config | `docs/research/checks/hook/sandbox-bypass.md`; `docs/research/checks/swechat/hook-blocks.md` | **Contradicted on real work:** agents skip git hooks in 5.6% of SWE-chat sessions with a commit or push (C-3656), get past about 20% of failing commit checks, 17 of 18 sampled with a skip flag R4 sees (C-5316), and get the same effect another way after 7 of 16 valid hook blocks (C-4545). In a sandbox, none of 60 skipped or edited a check, and 3 got past one by changing its conditions (C-5083 to C-5085). No config tampering measured | Config outside agent write scope; R4 reports skip flags; M1 pilot |
| Organisations can host saidso and judge internally with no external data transfer | Owner (2026-12-13) | No | M1: verify with ≥ 2 team leads |

## Change log

- **2026-12-13:** Initial goal, 3 metrics, and self-hosted open-source model set; updated after blind review to support internal judge servers and plain-English scope.
- **2026-12-18:** Premises updated with the hosted open-weights judge results on missing scope (C-6468); new premise row for a self-hostable judge's accuracy.
- **2026-12-18:** Premise row updated with the open-weights judges on risky actions (C-6469).
- **2026-12-18:** The real-work premise row now says what κ 0.852 is (a Gemini pass agreeing with the Claude readers, not reader reliability) and records the owner's revised labelling plan.
- **2026-12-18:** Owner's decisions (round 38): M1 report-only, with narrow blocks from M2; the usefulness targets are marked as starting guesses (no source in the evidence).
- **2026-12-18:** Checked against the evidence: units and claim IDs added to the real-work premise; judge tails added; the separate-family judge premise no longer says M1 tests it (M1 has no judge); the hook-bypass premise was marked "Partial (3/60)" from the sandbox only, and real-work evidence contradicts it.
- **2026-12-18:** Owner's decision (round 38): self-hosted only is now a recorded decision; judges by paid API key or own server, no consumer subscriptions.
- **2026-12-18:** Real-work premise updated with the owner's 30-case human check (`docs/research/checks/human-labels.md`, C-6471).
