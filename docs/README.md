# saidso docs

The research and design behind saidso. For installing and using the tool, start with the [README](../README.md) and the [crate README](../crates/saidso/README.md).

| | |
| --- | --- |
| [evidence.md](evidence.md) | The evidence behind saidso's rules, in one page: what the research found and how each rule performed |
| [glossary.md](glossary.md) | Every ID and term: rules, failure types, claim and finding IDs, runs, question sets, milestones |
| **Design** | |
| [spec/goals.md](spec/goals.md) | What saidso is for, who it's for, and the premises it still has to prove |
| [spec/roadmap.md](spec/roadmap.md) | Milestones M1–M4 and their exit criteria |
| [research/concept-notes.md](research/concept-notes.md) | The owner's design decisions, round by round |
| **Research** | |
| [research/README.md](research/README.md) | Research status, layout and tools, and how a report is added |
| [research/evidence.md](research/evidence.md) | Every checked claim (C-001 to C-6471), with verdict, source quote, URL and date |
| [research/failure-catalogue.md](research/failure-catalogue.md) | The failure types A1–F5 and what the evidence shows for each |
| [research/reports/](research/reports/README.md) | The research reports r1–r23, one folder per run |
| [research/checks/](research/checks/README.md) | How each report was checked, and the project's own measurements |

## Layout

```
docs/
  README.md            this page
  glossary.md
  evidence.md          the evidence behind the rules, on one page
  spec/                goals and roadmap
  research/
    README.md          status, layout, tools
    evidence.md        checked claims
    failure-catalogue.md
    concept-notes.md   design decisions by round
    reports/
      README.md        index of runs
      prompts.md       the prompts behind each run
      hashes.tsv
      r01/ ... r23/    report.md, saved.md (Gemini runs), urls.txt
    checks/            one folder per run, plus measurements
```
