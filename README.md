# saidso

saidso watches AI coding agents through their hooks and tells you when their work doesn't match what they say: a hand-off with nothing run that tests the change, a skipped check, a destructive command nobody asked for.

This repository holds the research behind saidso and, as it is built, the tool.

## Research and design

saidso's rules come from a research phase: more than 6,000 checked claims about how AI coding agents fail, and measurements on real agent sessions. [The evidence behind saidso](docs/evidence.md) summarises it on one page. All of it is in [docs/](docs/README.md): the evidence, the failure types, the design decisions, goals and roadmap, and a [glossary](docs/glossary.md) of the IDs and terms used across the repository.

## Licence

| Part | Licence |
| --- | --- |
| Code: the tools in `tools/` | [Apache License 2.0](LICENSE-APACHE) |
| Research: `docs/` and the review paper in `paper/` | [Creative Commons Attribution 4.0](LICENSE-CC-BY-4.0) |

Quotations from cited sources remain their authors' work and are not covered by these licences. The saved source copies in `sources/` are not part of the repository.
