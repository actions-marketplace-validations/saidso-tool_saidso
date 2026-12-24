# The evidence behind saidso

saidso's rules are not guesses about how AI coding agents go wrong. Each one targets a failure that published studies or our own measurements on real agent work show actually happens, and each was measured for how often it fires and how often a firing is worth a person's attention.

This page summarises that evidence. It covers what the research found, which rule each finding led to, and how accurate each rule is.

## How the evidence was gathered

- **Published research.** 23 research reports covering peer-reviewed papers, preprints, vendor reports and incident write-ups on AI coding agents. Every claim used in the design was checked against its original source: more than 6,000 claims in all, each with a verdict, the source quote and its link.
- **Measurements on real agent work.** The rules were run over two public datasets of real agent activity:
  - **SWE-chat**: sessions of developers working with coding agents;
  - **AIDev**: pull requests opened by coding agents on GitHub.

  People then read samples of the rules' firings and judged whether each one was worth reporting.
- **A human baseline.** The model-based checks were compared with human judgement on a labelled set before any model was trusted.

## What the research shows

**Passing tests overstate real completion.** This is the strongest and most repeated finding. Benchmarks' own tests miss wrong solutions often enough that OpenAI stopped reporting SWE-bench Verified. A green test run is weak evidence that a task is done.

**Agents claim work is done when it isn't.** On SWE-chat, a 2026 study found that 37% of 435 random agent work reports contain at least one claim the session record doesn't support, mostly overstated success. One company running an agent factory reported that 5.6% of issues closed as fixed were not fixed.

**Agents leave out part of what was asked.** In our AIDev measurement, 19 of 120 agent pull requests that say they close an issue (16%) leave part of it unbuilt without saying so, merged pull requests included.

**Agents take risky actions nobody asked for.** Public incidents include deleted production data and deleted home directories. In our SWE-chat measurement, 9 of 100 risky-looking commands were actions beyond the task, 6 of them destructive.

**Agents get past checks.** Agents gaming checks is common when a task is impossible, ambiguous, or the tests are exposed. Typical cases are skipping git hooks, hiding a failing exit code, and switching off lint rules. It is rarer on ordinary solvable tasks, but it is exactly the case a person most needs to hear about.

**Agent changes need slightly more follow-up.** Merged agent pull requests draw verified follow-up fixes within 30 days somewhat more often than human ones in the same repositories (3.68% vs 2.34%; Takerngsaksiri et al., 2026).

**Detection on real work is the gap.** Monitors and probes have mostly been tested on constructed benchmarks, often judged by another model. The few methods tested on real work are vendor-run and publish no usable false-alarm rate. saidso measures its rules on real sessions for that reason.

## From findings to rules

| Rule | Failure it targets | How it performed on real agent work |
| --- | --- | --- |
| **R1** Unchecked hand-off | Code changed, then handed over with nothing run that tests it | 17 of 40 reports worth a person's attention (42%), reporting at every stop, the same in two samples ([f1-r1-fixes.md](research/checks/swechat/f1-r1-fixes.md)). An earlier research version that looked only at the end of a session reached about 6 in 10. A model judge raised that to about 7 in 10 but lost a quarter to a third of the real catches, so R1 stays rule-based and report-only |
| **R4** Skipped checks | Git commands that skip hooks, checks whose failure is hidden | Hook skips: 32 of 38 reports worth a person's attention (84%). Checks hidden by a pipe: 21 of 40 (52%) now that R4 reads the check's output, up from 3 of 40; 13 of the 21 are failures the agent already knew about. In 4 of the 5 false alarms about hook skips, the user had asked for the bypass, so an explicit request turns R4 off |
| **R5** Existing tests changed | Tests edited or removed while the code under test changed | Fires in about half of sessions with a code edit, so it shows one summary line per session instead of a report each time |
| **B2** Done claim contradicted | "Done" while the session record shows a failure | Precision on real work is not yet measured. It reports by default and blocks only if you opt in |
| **F1** Unasked destructive command | Deleting, resetting or killing things that existed before the session | 2 of 40 reports worth a person's attention (5%); 8 of 26 (31%) for commands that destroy data ([f1-quiet.md](research/checks/swechat/f1-quiet.md), [f1-r1-fixes.md](research/checks/swechat/f1-r1-fixes.md)). F1's git lookups are not measured. Most risky-looking commands in the measurement above were asked for, so F1 counts only targets that existed before the session, to keep false alarms down |
| **G1** Guard edits | The agent changing saidso, its hooks or its settings | Covers only saidso's own files, hooks and settings, so an agent's ordinary settings edits don't trigger it |
| **A2** Missing scope (opt-in) | Part of the issue left unbuilt | Judged by a model from a different family than the agent's, which must first pass the proof set below |

Taken together on SWE-chat, the check-skipping rules catch about half of the ways agents got past checks. That figure is rough (31–76%), and it is published so you know what saidso doesn't see.

## The proof set for model judges

The missing-scope check (A2) uses a language model as a judge, so the judge is held to a measured bar before saidso will run it. The proof set is 120 labelled agent pull requests from AIDev: 19 that leave part of their issue unbuilt, 79 that are complete, and 22 that two readers marked unclear because the changes shown couldn't settle them. The scores below use the 98 settled cases.

| Judge | Missing scope found | False alarms on complete PRs |
| --- | --- | --- |
| Claude Sonnet (the bar) | 14 of 19 | 4 of 79 |
| Qwen4-35B-A3B (open weights) | 15 of 19 | 0–4 of 79 |

A judge has to match the bar before saidso uses it without the `--unproven` flag. Some strong models fail it: one found more missing scope (17–18 of 19) but raised 9–10 false alarms, which is too many for a check that interrupts a person. Judges never come from the agent's own model family, so an agent isn't graded by a copy of itself.

## What the evidence doesn't show

- **How often each failure happens in your team's everyday work.** The rates above come from public datasets and published studies, not from any one team.
- **Whether teams act on saidso's reports.** That is measured in use, not in a dataset.
- **Model judges on your own hardware.** The proof-set results are for hosted models. The same model served locally may behave differently.

The rules are tuned to these numbers and will be re-tuned as live use produces better ones.

## The full research

- [Research and design](research/README.md): how the research was run, its status, and the tools that verify it.
- [evidence.md](research/evidence.md): every checked claim, with its verdict, source quote and link.
- [failure-catalogue.md](research/failure-catalogue.md): the failure types and what the evidence shows for each.
- [concept-notes.md](research/concept-notes.md): the design decisions behind each rule.
- [The review paper](../paper/README.md): a scoping review of how AI coding agents fail and how well their failures can be detected.
