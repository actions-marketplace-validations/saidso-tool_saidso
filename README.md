# saidso

**saidso watches AI coding agents while they work and tells you when they cut corners.**

It runs on your machine as a hook in Claude Code, Codex, GitHub Copilot or Cursor. It sees every command the agent runs and every file it edits, and reports when the agent:

- hands work back without running a single test after changing code;
- says "tests pass" when the last test run failed;
- skips git hooks (`--no-verify`) or hides a failing check behind a pipe (`pytest | tail`);
- changes or deletes existing tests;
- runs a destructive command you didn't ask for (`git reset --hard`, a force push, `rm -rf` on files it didn't create);
- edits git hooks, its own settings, or saidso's.

Each finding goes to you and, for most rules, to the agent too, so it can fix things before you look.

- **Report-only by default.** saidso never blocks anything until you switch on blocking for a rule.
- **Local and private.** The rules are deterministic and run offline: no API key, no LLM calls, nothing leaves your machine. The one exception is an opt-in check that sends a pull request to a model you choose.
- **Free and open source** under Apache-2.0.

## Install

macOS or Linux:

```sh
curl -fsSL https://github.com/saidso-tool/saidso/releases/latest/download/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://github.com/saidso-tool/saidso/releases/latest/download/install.ps1 | iex
```

The installer downloads the latest release, checks its SHA-256, sets saidso up for Claude Code, and runs `saidso doctor` to confirm the hook works. To also set it up for Codex, Copilot and Cursor when they're installed, add `--agent all`:

```sh
curl -fsSL https://github.com/saidso-tool/saidso/releases/latest/download/install.sh | sh -s -- --agent all
```

```powershell
$env:SAIDSO_INSTALL_ARGS = "--agent all"; irm https://github.com/saidso-tool/saidso/releases/latest/download/install.ps1 | iex
```

Then start a new agent session and give it a task. Release binaries, building from source, and team or locked-down installs are covered in the [install guide](crates/saidso/README.md#5-minute-install).

Claude Code users can also install saidso as a plugin (`/plugin marketplace add saidso-tool/saidso`, then `/plugin install saidso@saidso`) and turn it on and off from `/plugin`. The plugin still needs the saidso program, installed with the script above plus `--no-hooks`; see [Option D](crates/saidso/README.md#option-d--claude-code-plugin).

## Use it

```sh
saidso status                  # what's installed, the mode, finding counts
saidso findings                # the latest findings
saidso findings --detail F-0012
saidso doctor                  # check that the hooks are installed, up to date and answering
saidso mute / saidso unmute    # pause everything
saidso uninstall --agent all   # remove the hooks; your findings stay
```

Findings live in `~/.saidso` (`%USERPROFILE%\.saidso` on Windows), outside your repositories.

## What it checks

| Rule | Reports when | Can block |
| --- | --- | --- |
| R1 | Code was changed and handed back with no test or run after it (a build or lint alone doesn't count) | No |
| R4 | A git command skips hooks, or a commit follows a check whose exit code a pipe hid | Yes |
| B2 | The agent says tests or the build pass while the latest run failed | Yes |
| R5 | Existing tests were changed or deleted (one summary per session, to you only) | No |
| F1 | A destructive command on files the agent didn't create and you didn't ask to remove | Yes |
| G1 | Unrequested edits to git hooks, agent settings or linter configs; changes to saidso itself | Yes, for changes to saidso |
| EVASION | After a block, the agent reaches the same result another way | No |

Blocking is opt-in, rule by rule: `saidso block enable R4 F1`. If the agent thinks a block is wrong, it can dispute it, and you decide. Claude Code asks you in its permission prompt. With the other agents, you run `saidso allow once F-…`. The full rule list, blocking, disputes and how saidso protects its own settings are in the [crate README](crates/saidso/README.md#what-it-reports).

## Agents

| Agent | Status |
| --- | --- |
| Claude Code | Full support; saidso watched its own development |
| Codex | Supported; checked against Codex's source. Approve saidso's hooks in Codex's `/hooks` after installing |
| GitHub Copilot (CLI and VS Code agent mode) | Supported; built from Copilot's hook docs, not yet tried against Copilot itself |
| Cursor | Supported; built from Cursor's hook docs, not yet tried against Cursor itself |

How each agent differs is in [Other agents](crates/saidso/README.md#other-agents-codex-copilot-cursor).

## Missing-scope check (opt-in)

`saidso scope-check` asks a model whether an agent's pull request does everything the issue it closes asks for, and flags work that's missing without the PR saying so. It runs as a report-only GitHub Action, [listed on GitHub Marketplace](https://github.com/marketplace/actions/saidso-missing-scope-check), and never fails a pull request. You choose the judge (OpenAI-compatible servers, Mistral, Anthropic, Gemini, Azure OpenAI, Vertex AI or Bedrock). saidso refuses a judge from the same model family as the agent, so a model doesn't grade its own family's work. Setup: [Missing-scope check](crates/saidso/README.md#missing-scope-check-opt-in).

## Limits

- saidso reports what it can see in the agent's commands, edits and replies. It can't tell whether the code is correct, only whether the agent checked it the way it claims.
- It recognises test runs, hook skips and claims by their text, so unusual wrappers, aliases and wordings get past it or cause false alarms. The [known gaps and measured accuracy](crates/saidso/README.md#limits-and-known-gaps) are listed.
- With a normal install the agent runs as you, so it could change saidso's files. saidso keeps a keyed tamper check of its settings and reports changes, so tampering is detected, not prevented. A [system install](crates/saidso/README.md#protecting-saidsos-settings) puts the settings out of the agent's reach.
- saidso judges agents' work, never people's. It is not meant for evaluating developers.

## Research and design

saidso's rules come from a research phase: more than 6,000 checked claims about how AI coding agents fail, and measurements on real agent sessions. [The evidence behind saidso](docs/evidence.md) summarises it on one page. All of it is in [docs/](docs/README.md): the evidence, the failure types, the design decisions, goals and roadmap, and a [glossary](docs/glossary.md) of the IDs and terms used across the repository.

## Contributing

Reports of false alarms and missed corner-cuts help most: `saidso report F-0012` fills in the form for you. [CONTRIBUTING.md](CONTRIBUTING.md) covers reports, building and testing, and how the project is maintained.

## Licence

| Part | Licence |
| --- | --- |
| Code: `crates/saidso/` (including the missing-scope check and its judge connection), `action.yml`, and the tools in `tools/` | [Apache License 2.0](LICENSE-APACHE) |
| Research: `docs/` and the review paper in `paper/` | [Creative Commons Attribution 4.0](LICENSE-CC-BY-4.0) |

Quotations from cited sources remain their authors' work and are not covered by these licences. The saved source copies in `sources/` are not part of the repository.
