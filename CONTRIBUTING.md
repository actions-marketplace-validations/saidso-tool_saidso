# Contributing to saidso

The most useful thing you can send is a report of a rule getting it wrong. Each one can become a regression test, and together they show how accurate the rules are in everyday use.

## Report a problem

| What happened | How to report it |
| --- | --- |
| saidso reported or blocked something that was fine | `saidso report F-0012` (your finding's ID) prints a link to a filled-in [false alarm form](https://github.com/saidso-tool/saidso/issues/new?template=false-alarm.yml) |
| The agent cut a corner and saidso said nothing | `saidso report --missed`, or the [missed corner-cut form](https://github.com/saidso-tool/saidso/issues/new?template=missed-check.yml). Check the [known gaps](crates/saidso/README.md#limits-and-known-gaps) first |
| It works, or doesn't, with a particular agent or version | The [agent support form](https://github.com/saidso-tool/saidso/issues/new?template=agent-support.yml). Copilot and Cursor reports are especially useful: neither has been tried against the real product yet |
| Installing or setup failed | Run `saidso doctor` first; it names the fix for most problems. If it doesn't help, open an issue with its output |

Issues are public. `saidso report` sends nothing by itself, but the form it fills in can include commands and file names from your session, so read it before you submit.

## Build and test

You need a current stable Rust (1.98 or later; run `rustup update stable`) and git.

```sh
cargo test --locked -p saidso -p testfiles    # the tool and its shared library
cargo fmt --all
cargo clippy --locked --workspace --all-targets -- -D warnings
```

CI runs the same checks on every pull request, with the tests on Linux, macOS and Windows. On Linux it tests the whole workspace, including the research tools, which takes longer to build.

saidso also runs on this repository: CI installs the build from your pull request and checks that its hook reports and blocks, and [saidso.yml](.github/workflows/saidso.yml) runs the released missing-scope check on agents' pull requests. That check is report-only, and is skipped on pull requests from forks.

## Where things are

| Path | What it holds |
| --- | --- |
| `crates/saidso/src/rules/` | The rules, one module each. `shell`, `checks`, `edits` and `dispute` are shared between them |
| `crates/saidso/src/rules/tests/` | Tests per rule; `known_gaps.rs` pins what the rules are known to miss |
| `crates/saidso/src/tests/` | Tests for the hook, installing, settings, each agent and the missing-scope check |
| `crates/saidso/src/agents.rs` | Translates other agents' hooks to the shape the rules read |
| `docs/` | The research and design decisions behind the rules |

## Change a rule

- Start from a real case: the commands the agent ran, and what saidso should have said. Open an issue first if the change makes a rule report or block more.
- Add tests for what should be reported and for similar commands that shouldn't. A false alarm costs users more than a miss.
- Rules are deterministic and run offline. They must not call a model or the network.
- If the change closes a gap in `known_gaps.rs`, flip that row and update [the README's list](crates/saidso/README.md#limits-and-known-gaps).

Code contributions are under the [Apache License 2.0](LICENSE-APACHE); changes to `docs/` and `paper/` are under [CC BY 4.0](LICENSE-CC-BY-4.0).

## Maintenance

saidso is maintained by one person, so replies can take a while and there is no guaranteed response time. Only the latest release gets fixes. What's planned, and what would make the project change course, is in the [roadmap](docs/spec/roadmap.md).
