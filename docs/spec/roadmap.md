# saidso — Roadmap

**Scope:** Watch-while-coding hook + self-hosted PR/issue check, in Rust. Open-source, free to install. Deterministic rules run locally with zero LLM cost; opt-in LLM checks connect to any separate-family endpoint the installer controls (cloud API or internal server).  
**Status tags:** `[committed]` = next step; `[guess]` = later milestone, adjusted after earlier exit checks.

## Milestones

### M1 `[committed]` — Cheapest test of the riskiest premise: will users install and keep it on? (by 2027-01-31)
- **Riskiest premise tested:** Developers and teams will self-host saidso and find its findings useful enough not to disable it (plus human check of our detector baselines).
- **What we do:**
  1. Have 1–2 human developers label the fixed 30-case packet (`label-fixed.html`, kept local because it holds dataset text; shared on request) to confirm our AI-reader baselines. *2026-12-18:* the owner labelled it first from plain-English summaries (`docs/research/checks/human-labels.md`, C-6471: 14/27 blind, κ 0.48; 14/25 confident, κ 0.52; 5/5 on A2, 0/6 on R5 detection); open-weights models label it as a cross-family check, which doesn't count as human.
  2. Package the minimal Rust hook for **Claude Code first** (report-only deterministic rules: unchecked hand-offs, skipped git hooks, edited/weakened tests, narrow unasked destructive actions; no LLM key required in M1). Test edits (R5) are logged in full but shown as one summary line per session at hand-off, counted as one finding and shown to the human only in M1 (round 38) with a 5-minute install guide.
  3. Put it in front of 5–8 real users (solo devs + at least 2 team leads) for 1 week; measure setup time, internal-server/endpoint needs, and useful vs noise findings.
- **Metric moved:** Live finding usefulness (baseline) and Total installs (first 5–8).
- **Exit criterion (yes/no):** At least 5 users finish self-hosted setup in under 15 minutes AND mark ≥ 60% of findings useful over 1 week, read overall and per rule: a rule under 60% is a candidate to drop or reword, not on its own a reason to stop (round 38). *(60% and M3's 70% are starting guesses with no source in the evidence; reset from M1's measured baseline. For comparison, Google's Tricorder holds review checks to under 10% effective false positives, C-2415, C-2416.)*
- **Kill / rethink:** If fewer than 3 finish setup, or > 50% disable it within 7 days due to noise, stop adding checks and redesign onboarding/signal thresholds first.

### M2 `[guess]` — Public release (first tag v0.2.0): deterministic process rules + distribution (by 2027-03-31)
- **Metric moved:** Total installs (target: 50).
- **Blocking (round 38):** the narrow rule-based blocks the owner decided (rounds 6 and 25: git hook skips, a "done" claim the log contradicts, risky actions on things the agent didn't create) are switched on here, each only once its live precision from M1 is known. M1 itself is report-only. *2026-12-18 (round 40):* built in `crates/saidso` behind a per-rule opt-in (`saidso block enable`), off by default until M1's numbers; disputes go to the user through Claude Code's permission prompt; settings are signed and only the CLI writes them, with an optional admin-only `--system` install; installer scripts check the release checksum.
- **Exit criterion:** Public Rust binary + installer published with tamper-protected config outside agent write scope; 50 installs reached via developer communities and direct outreach.
- **Kill / rethink:** If < 20 installs by 2027-03-31, pause feature work and rethink positioning/distribution.

### M3 `[guess]` — Missing-scope PR check via separate-family judge (by 2027-04-30)
- **Metric moved:** Live finding usefulness (target: ≥ 70% across ≥ 100 findings).
- **Exit criterion:** Self-hosted PR check flags undisclosed missing scope against the linked issue/brief using the installer's separate-family endpoint (API or self-hosted server); live usefulness ≥ 70%.
- **Judge requirement (round 38):** any model from another family than the agent's that matches Claude Sonnet's result on the 120-PR labelled set (about 14 of 19 found, at most about 4 false alarms on 79 complete); the docs list the models that passed. For Claude Code users a Claude judge is the agent's own family.
- **Kill / rethink:** If usefulness stays < 60% after tuning, keep LLM scope checks opt-in and focus on deterministic rules.
- **Build (2026-12-18, round 44, ahead of M1's pilot; version 0.3.0):** `saidso scope-check` in `crates/saidso` judges a pull request against the one issue it closes, with the proof set's prompt and view word for word, and a report-only GitHub Action (`action.yml`) runs it. The judge is reached through an OpenAI-compatible server, Mistral, Anthropic, Gemini, Azure OpenAI, Vertex AI or Bedrock; its family is read from the model name and it is refused if that matches the agent's. Models off the proof list (Qwen4-35B-A3B; Claude Sonnet as the bar) need `--unproven` and their findings are marked so. An experimental local check when Claude stops (`saidso scope-local on`) is off by default; the proof set never tested its input. Not yet run on live PRs, and the Action is untested until a release exists.
- **Evidence so far (2026-12-17, C-6468, `docs/research/checks/aidev/a2-scope.md`):** on the 120-PR labelled set, the open-weights Qwen4-35B-A3B (Apache-2.0, 3B active parameters) found 15 of 19 PRs with missing scope with 0–4 false alarms on 79 complete ones, level with Claude Sonnet (14 of 19, 4), at a median of about 3 s per call on a hosted provider. DeepSeek-V4.1-Flash found 17–18 but with 9–10 false alarms; GLM-5.3-Flash 10–13 with 2–3. Not yet measured: the same models on an organisation's own server, and on live PRs.
- **Evidence on risky actions (2026-12-18, C-6469, `docs/research/checks/swechat/group-f.md`):** the judge ranking does not carry over to unasked risky actions, which no milestone yet judges (M1 has only a narrow deterministic rule). On 9 labelled cases, Qwen4-35B-A3B found 1, passing most as serving the task; DeepSeek-V4.1-Flash found 5–6 with about three in four flags false, like Claude Haiku. A judge picked for M3 is evidence for missing scope only.

### M4 `[guess]` — Second agent support & 30-day team retention (by 2027-06-30)
- **Metric moved:** 30-day retention (target: 10 active users/teams, ≥ 2 multi-person teams).
- **Exit criterion:** Works on at least 2 major coding agents (e.g. Claude Code + Cursor); 10 self-hosted users/teams still active at day 30.
- **Kill / rethink:** If < 5 active at day 30, interview churned users before adding new failure categories.
- **Build (2026-12-19, round 45, ahead of M1's pilot):** `saidso install --agent codex|copilot|cursor` in `crates/saidso` adds Codex, GitHub Copilot (CLI and VS Code agent mode) and Cursor beside Claude Code; their hook input is translated to Claude Code's shape and the same rules run on it. These agents can't hand a decision to the user, so a disputed block stays blocked until the user runs `saidso allow once <FINDING>`. Codex was checked against Codex's source; it doesn't tell hooks a command's exit code, so test and build results come from their output. Copilot and Cursor are built from their hook docs only and have not been tried against the agents. Not yet run with real users.

## Change log

- **2026-12-13:** Initial roadmap drafted (M1 committed; M2–M4 guesses).
- **2026-12-13:** Replaced internal codenames with plain English, focused M1 on Claude Code + deterministic rules (judge opt-in), and added self-hosted internal judge server support.
- **2026-12-18:** Added the open-weights judge results on the labelled missing-scope set to M3 as evidence; scope and dates unchanged.
- **2026-12-18:** Added the open-weights judge results on risky actions (group F) as evidence under M3; scope and dates unchanged.
- **2026-12-18:** Checked against the evidence and the decision rounds. Owner's decisions (round 38): M1 stays report-only and narrow blocks move to M2; the 60%/70% targets are marked as starting guesses.
- **2026-12-18:** Owner's decisions (round 38): R5 shows one summary line per session in M1; the 60% exit is read overall and per rule.
- **2026-12-18:** Owner's decisions (round 38): R5's summary line is for the human only in M1; M3's judge is any separate-family model that passes the 120-PR proof set.
- **2026-12-18:** M1 step 1 notes the owner's confident-only labelling and the cross-family model labels; scope and dates unchanged.
- **2026-12-18:** M1 step 1 updated with the owner's human-label result (C-6471); M1 build started in `crates/saidso` (round 39).
- **2026-12-18:** M2 code started ahead of M1's pilot (round 40): opt-in blocks, disputes, settings protection and installers; scope and dates unchanged.
- **2026-12-18:** M1 code reviewed (round 41); F1 now lets gitignored regenerated folders be deleted and reports, without blocking, targets it can't resolve. Scope and dates unchanged.
- **2026-12-18:** M2 code reviewed (round 42); evasion is watched until the user's next prompt; package version set to 0.2.0. Scope and dates unchanged.
- **2026-12-18:** M3 code started ahead of M1's pilot (round 44): the missing-scope PR check, its GitHub Action, seven judge APIs, the proof-list gate and an experimental local check; version 0.3.0. Scope and dates unchanged.
- **2026-12-19:** M4 code started ahead of M1's pilot (round 45): Codex, Copilot and Cursor support beside Claude Code. The exit example "Claude Code + Cursor" is now met in code by all three; the retention half and the dates are unchanged.
