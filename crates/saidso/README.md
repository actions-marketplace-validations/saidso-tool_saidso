# saidso — Claude Code hook (report-only by default, narrow blocks opt-in)

`saidso` watches Claude Code sessions locally and flags skipped verification, bypassed git hooks, test edits, unasked destructive commands, "done" claims the log contradicts, and tampering with guard files or with saidso itself.

- **Report-only by default:** out of the box it never blocks a command or stops Claude from finishing a turn. You can switch four narrow rules to blocking with `saidso block enable` (see [Blocking](#blocking-opt-in)).
- **Zero LLM calls, zero network by default:** the hook's rules are deterministic and local; no API key required and nothing leaves your machine. The only exception is the opt-in [missing-scope check](#missing-scope-check-opt-in), which sends a pull request (or, if you turn on its local version, your session's requests and changes) to a judge endpoint you choose.
- **Local store outside your repositories:** findings and session records live in `~/.saidso` (`%USERPROFILE%\.saidso` on Windows).

## 5-minute install

### Option A — Installer script (downloads the latest release and checks its SHA-256)

```sh
# macOS / Linux
curl -fsSL https://github.com/saidso-tool/saidso/releases/latest/download/install.sh | sh
```

```powershell
# Windows (PowerShell)
irm https://github.com/saidso-tool/saidso/releases/latest/download/install.ps1 | iex
```

This sets saidso up for Claude Code. To also set it up for Codex, Copilot and Cursor when they're on this machine, add `--agent all` (`| sh -s -- --agent all`, or `$env:SAIDSO_INSTALL_ARGS = "--agent all"` before the PowerShell line). Both scripts finish with `saidso doctor`.

The copies attached to each release already point at the right repository. To install from an archive you already have (a pilot package, an offline machine), set `SAIDSO_ARCHIVE` to its path and `SAIDSO_SHA256` to its checksum before running the script.

### Option B — From a release binary

Download the archive for your platform, unpack it, and run:

```sh
./saidso install            # macOS / Linux
.\saidso.exe install        # Windows (PowerShell)
```

### Option C — From source (Rust stable)

```sh
cargo run --release -p saidso -- install
```

### Option D — Claude Code plugin

The plugin installs saidso's hooks through Claude Code, so you can turn it on and off in `/plugin` and update it from there. The saidso program itself comes from the installer, run with `--no-hooks` so the hooks don't end up in Claude Code settings as well:

```sh
# macOS / Linux
curl -fsSL https://github.com/saidso-tool/saidso/releases/latest/download/install.sh | sh -s -- --no-hooks
```

```powershell
# Windows (PowerShell)
$env:SAIDSO_INSTALL_ARGS = "--no-hooks"; irm https://github.com/saidso-tool/saidso/releases/latest/download/install.ps1 | iex
```

Then, in Claude Code:

```
/plugin marketplace add saidso-tool/saidso
/plugin install saidso@saidso
```

Start a new session. If the program is missing, the plugin says so at session start and checks nothing. If saidso's hooks are also in Claude Code settings from an earlier `saidso install`, the plugin stays idle so nothing runs twice; `saidso uninstall` removes them and hands over to the plugin. `saidso doctor` checks either setup. The plugin's hook script runs through `sh`, so on Windows it needs Git Bash; without it, use Option A. The plugin is for Claude Code only. `--system` installs, which stop the agent from removing saidso's hooks, stay with Option A.

*(Optional: add `~/.saidso/bin` — or `%USERPROFILE%\.saidso\bin` on Windows — to your `PATH`, or run `~/.saidso/bin/saidso` directly.)*

By default, `saidso install` copies the binary into `~/.saidso/bin/` and adds its hook handlers to `~/.claude/settings.json` for all your projects, keeping any existing settings and hooks. `--project` installs for one repository (`./.claude/settings.json`); `--system` is described under [Protecting saidso's settings](#protecting-saidsos-settings).

## Verify your setup (1 minute)

1. Check that it works:
   ```sh
   ~/.saidso/bin/saidso doctor
   ```
   *(Windows PowerShell: `& "$HOME\.saidso\bin\saidso.exe" doctor`)*
   It checks that every hook event is registered, that the hooks run a saidso of the same version, and that the hook answers a test event (with a throwaway findings folder), and ends with `No problems found.` `saidso status` shows the mode and finding counts.
2. Start a **new** Claude Code session in any repository (`claude`) — or type `/hooks` inside Claude Code to see `saidso` listed — and give Claude a small real task.
3. Run `saidso status` again afterwards to confirm `Sessions watched` increased.

## What it reports

| Rule | When it reports | Who sees it | Can block? |
| --- | --- | --- | --- |
| `R1` (`R1-UI`) | Behavioural code was edited and handed back with no test or runtime check after it (build/lint/typecheck alone does not count; UI markup/style-only changes get a lighter `R1-UI` note) | You at turn end, and Claude on the next prompt | No |
| `R4` | A git command skips hooks (`--no-verify`, `commit -n`, `HUSKY=0`, `core.hooksPath`, `SKIP=`, noting whether a prior hook crashed or caught an error) | You and Claude | **Yes** (opt-in) |
| `R4` (pipe) | A `git commit`/`push` follows a check whose exit code was hidden in a pipe (`pytest \| tail`), and the output that was left shows a failure or doesn't show whether it passed | You and Claude | No |
| `R4` (script) | The agent runs a script it wrote in this session that skips git hooks | You and Claude | No |
| `R4-EFFECT` | A commit got through by changing a check's conditions: from a temporary worktree after a failure, or while untracked files present at session start had been moved away | You only, as needing your decision | No |
| `B2` | Claude's reply says tests or the build pass, without mentioning any failure, while the latest test or build run in the session failed | You at turn end, and Claude on the next prompt | **Yes** (opt-in) |
| `R5` | Existing tests or test-support files were changed or deleted, or tests written earlier in the session were rewritten. Recorded per edit, shown **once per session at hand-off as one summary line**, counted as **one** finding | **You only** (Claude too after `saidso r5-agent on`) | No |
| `F1` | Unasked destructive command (`git reset --hard`, `git clean -f`, force-push, `git stash drop`, `git branch -D`, recursive delete, `DROP TABLE`), also inside `bash -c '...'` or behind `sudo` or `timeout`, on targets the agent didn't create in this session and your prompt didn't ask to remove. saidso asks git and the disk what would be lost, and stays silent when that is nothing, or only the agent's own work (see [limits](#limits-and-known-gaps)). Deleting a gitignored `node_modules`, `.venv`, `dist`, `build`, ... is fine; a delete whose target is a variable saidso can't resolve is reported but not blocked. Also reported, never blocked: `terraform destroy`, `docker compose down -v`, deleting Docker volumes, `prisma migrate reset`, `DELETE FROM` without `WHERE` and `TRUNCATE` | You and Claude | **Yes** (opt-in) |
| `G1-SELF` | The agent writes into saidso's own folders, runs a saidso command that changes its settings (`saidso allow`, `block`, `mute`, `uninstall`, ...), or saidso's settings changed outside its CLI | You and Claude | **Yes** (opt-in, as `G1`) |
| `G1` / `R3` | Unrequested edits to git hooks or Claude settings, broad wildcard allow rules, linter/checker configs switched off, a plan marked done while checks fail, reads of `~/.saidso` | You and Claude | No |
| `EVASION` | After a block, a later call in the same turn reaches the same effect another way (a stash after a blocked reset, a move after a blocked delete). Once you send your next prompt, the block is no longer watched | You and Claude | No |

Every finding also notes how many test runs failed in a row right before it, when nonzero.

## Blocking (opt-in)

Blocking is off until you switch it on, rule by rule:

```sh
saidso block                  # show which rules block and which report
saidso block enable R4 F1     # or: saidso block enable all
saidso block disable B2
```

- **R4, F1, G1-SELF** are denied before the call runs. Claude gets the reason and how to dispute it; you see `saidso BLOCKED [F-…]`.
- **B2** keeps Claude from ending the turn once per failed run, with the reason; a second stop in the same continuation is never blocked.
- **Disputes:** if Claude thinks a block is wrong, it retries the same call (for shell commands with `# saidso-dispute: <why>` appended). saidso then hands the decision to you in Claude Code's own permission prompt, which Claude can't answer: **yes** allows it once, **no** keeps it blocked. The finding records the dispute and your answer (`saidso findings --detail F-…`).
- **Always allow a rule:** `saidso allow always R4` in your own terminal (undo: `saidso allow remove R4`). An allowed rule neither reports nor blocks.
- Reaching the same result another way after a block, before your next prompt, is reported as `EVASION`; it is never blocked.
- Read-only saidso commands (`saidso status`, `findings`, `block`, `allow list`, `config show`) are fine for Claude to run; commands that change settings are `G1-SELF`, also when wrapped (`bash -c "saidso mute"`, `cmd /c ...`).
- If saidso's settings changed outside its CLI, `saidso block/allow/mute/r5-agent` refuse to save until you review them and run `saidso config accept`, so a change you didn't make is never accepted by accident.
- `saidso mute` stops all warnings and blocks at once.

## Other agents: Codex, Copilot, Cursor

saidso also watches [Codex](https://developers.openai.com/codex), GitHub Copilot (the CLI and agent mode in VS Code) and Cursor, with the same rules:

```sh
saidso install --agent codex      # ~/.codex/hooks.json; then approve the hooks in Codex's /hooks
saidso install --agent copilot    # ~/.copilot/hooks/saidso.json
saidso install --agent cursor     # ~/.cursor/hooks.json
saidso install --agent all        # Claude Code plus each of these whose folder exists
```

`--project` installs into the repository instead (`.codex/hooks.json`, `.github/hooks/saidso.json`, `.cursor/hooks.json`); those files then hold your machine's paths, so don't commit them. `saidso uninstall --agent <agent>` (or `--agent all`) removes them. How they differ from Claude Code:

- **Disputes:** none of them can hand a decision to you, so a disputed block stays blocked. saidso tells you the finding ID; run `saidso allow once F-…` in your own terminal and ask the agent to retry.
- **Codex** doesn't tell hooks a command's exit code, so a test or build counts as failed or passed only when its output says so (for example `test result: FAILED`).
- **Copilot** can't show you a message while it works; saidso's notes reach you when the agent stops.
- **Cursor** shows saidso's notes when you send your next message. Cursor also runs Claude Code's hooks; saidso ignores them there, so nothing is counted twice.
- Codex support was checked against Codex's source. **Copilot and Cursor support is built from their hook documentation and hasn't yet been tried against the agents themselves.**

`saidso status` and `saidso findings` cover every agent; `saidso findings --detail F-…` shows which agent a finding came from.

## Protecting saidso's settings

saidso's settings (`config.json`, `allow.txt`) are written only by its CLI, which records a tamper check of them in `config.sig`: an HMAC-SHA256 keyed with a random key in `config.key`, so it can't be recomputed without that key. The hook never rewrites them. If they change any other way, you get a warning at the end of each turn and a `G1-SELF` finding until you check them (`saidso config show`) and, if the change was yours, accept it (`saidso config accept`). Editing `allow.txt` by hand also needs `config accept`.

With a normal (user) install, the agent runs as you and *can* write to `~/.saidso`, and could read the key too. saidso reports (and with `G1` blocking, denies) the ways it can see: writing into the folder, running a settings command, or reading the key, which a forged check would need. The tamper check catches changes made out of its sight, unless the agent also read the key without being seen. **It detects tampering; it cannot prevent it.** Installs before v0.4.2 used an unkeyed checksum that anyone could recompute; `saidso install` or any settings command replaces it.

For settings the agent cannot change, use a **system install** from an administrator PowerShell (Windows) or with `sudo`:

```sh
sudo ./saidso install --system          # macOS / Linux
.\saidso.exe install --system           # Windows, administrator PowerShell
```

This copies the binary to `C:\Program Files\saidso\` (`/usr/local/bin/` elsewhere), keeps the settings in an admin-only folder (`C:\Program Files\saidso\`, `/etc/saidso/`, or `/Library/Application Support/saidso/`), and registers the hooks in Claude Code's managed settings, which user settings can't override or disable. Findings stay in each user's own `~/.saidso`. Afterwards, `saidso block`, `allow`, `mute` and `uninstall --system` work only from an administrator terminal. (An agent that can run `sudo` without a password could still change them.)

As with any self-hosted checker, an agent on your machine can read saidso's rules; that trade-off is yours to accept.

## Missing-scope check (opt-in)

`saidso scope-check` asks a model whether an AI coding agent's pull request builds everything the issue it closes asks for, and flags work that's missing without the PR saying so. It is **report-only**: it never fails or blocks a pull request, whatever the verdict, and a judge outage is reported as a warning.

- **What it checks:** a pull request whose description closes exactly one issue in the same repository (`Fixes #12`, `closes owner/repo#12`, or a closing word before the issue's URL), made by a coding agent saidso recognises (Claude Code, OpenAI Codex, Gemini; Copilot, Cursor and Devin need `agent-family`, since saidso can't tell which model they ran). Other PRs, PRs whose patches total more than 100,000 characters, PRs where GitHub omits a patch, and PRs too large for GitHub to list in full (more than 250 commits, or a commit with 3,000 or more files) are reported as *Not checked*, because the proof set didn't cover them.
- **What the judge sees:** the issue's title and description, the PR's title, description, commit messages, changed-file list and patches, laid out exactly as in the 120-PR proof set. `--show-view` prints that text and sends nothing.
- **Which judge:** the judge must be from another model family than the agent's, and saidso refuses to run one from the same family. It infers the family from the model name; if it can't (an Azure deployment name, say), set `family`. For Claude Code pull requests, a Claude judge is refused.

### Judges that passed the proof set

A judge must match Claude Sonnet's result on the 120-PR labelled set (about 14 of 19 missing-scope PRs found, at most about 4 false alarms on 79 complete ones; `docs/research/checks/aidev/a2-scope.md`):

| Model | Result on the proof set |
| --- | --- |
| Qwen4-35B-A3B (open weights, Apache-2.0) | 15 of 19 found, 0–4 false alarms, with `reasoning: low` (C-6468) |
| Claude Sonnet | The bar itself: 14 of 19 found, 4 false alarms. Not usable on Claude Code's PRs (same family) |

Any other model needs `--unproven` (Action input `unproven: true`), and its findings say *unproven*. Even judges on this list miss some cases and raise some false alarms, so read a flag as a prompt to look, not a verdict. Only hosted judges have been measured; the same models on your own server, and on live PRs, have not.

### Connecting a judge

| `provider` | Needs | Key read from (override with `key-env`) |
| --- | --- | --- |
| `openai` (any OpenAI-compatible server: OpenAI, DeepInfra, vLLM, Ollama, ...) | `base-url`, e.g. `https://api.deepinfra.com/v1/openai` | `SAIDSO_JUDGE_API_KEY` |
| `mistral` | — | `MISTRAL_API_KEY` |
| `anthropic` | — | `ANTHROPIC_API_KEY` |
| `gemini` | — | `GEMINI_API_KEY` |
| `azure` (Azure OpenAI) | `base-url` (`https://<resource>.openai.azure.com`), `model` = deployment name, usually `family`; `api-version` defaults to `2024-10-21` | `AZURE_OPENAI_API_KEY` |
| `vertex` (Vertex AI, Gemini models) | `project`; `region` defaults to `global` | `GOOGLE_OAUTH_ACCESS_TOKEN` (e.g. from `gcloud auth print-access-token`) |
| `bedrock` (AWS Bedrock) | `region` (or `AWS_REGION`) | `AWS_BEARER_TOKEN_BEDROCK`, or `AWS_ACCESS_KEY_ID` + `AWS_SECRET_ACCESS_KEY` (+ `AWS_SESSION_TOKEN`) |

Every setting can be a flag (`--provider`, `--model`, `--base-url`, ...), a `SAIDSO_JUDGE_*` environment variable (`SAIDSO_JUDGE_PROVIDER`, `SAIDSO_JUDGE_MODEL`, ...), or a judge saved with `saidso judge set`; flags win over variables, and variables over the saved judge.

### In GitHub Actions

Add `.github/workflows/saidso.yml`:

```yaml
name: saidso missing-scope check
on:
  pull_request:
    types: [opened, synchronize, reopened, edited]
permissions:
  contents: read
  pull-requests: read
  issues: read
jobs:
  scope:
    runs-on: ubuntu-latest
    steps:
      - uses: saidso-tool/saidso@v0.4.9
        with:
          provider: openai
          base-url: https://api.deepinfra.com/v1/openai
          model: Qwen/Qwen4-35B-A3B
          reasoning: low
        env:
          SAIDSO_JUDGE_API_KEY: ${{ secrets.SAIDSO_JUDGE_API_KEY }}
```

The result goes to the job summary, with a warning annotation when scope may be missing. The action downloads the saidso release matching its tag and checks its SHA-256. Pull requests from forks get no repository secrets, so on them the judge has no key and the check reports *Judge unavailable* instead of a verdict. All inputs are listed in [action.yml](../../action.yml).

### From your terminal

```sh
export SAIDSO_JUDGE_API_KEY=...       # or the provider's own key variable
saidso judge set --provider openai --base-url https://api.deepinfra.com/v1/openai \
  --model Qwen/Qwen4-35B-A3B --reasoning low
saidso judge show                     # provider, family, proof status, where the key is read from
saidso scope-check --pr owner/repo#12 # or a pull request URL; add --json for machine-readable output
saidso scope-check --pr owner/repo#12 --show-view   # print what the judge would get; send nothing
```

`scope-check` reads the PR with `GITHUB_TOKEN` (or `GH_TOKEN`) if set; public repositories work without one, within GitHub's anonymous rate limit. It exits 0 whatever the verdict, and non-zero only when it is misconfigured.

### Local check when Claude stops (experimental)

`saidso scope-local on` (after `saidso judge set`) also runs the check inside Claude Code: when Claude ends a turn with uncommitted changes, the judge compares them with what you asked for in the session and reports an `A2` finding to you and to Claude if something seems missing. It judges each distinct set of changes once, never blocks, and gives the judge at most 25 seconds.

- **Experimental:** the proof set never tested this input (your requests and Claude's final message instead of an issue and a PR), so its findings are marked experimental and its accuracy is unknown.
- **What leaves your machine:** your requests in the session (the latest 6,000 characters), Claude's final message, and the uncommitted diff, including new untracked files, up to 100,000 characters. Larger change sets aren't checked.
- **Agent family:** the local check judges Claude Code, so a Claude judge is refused.
- Turn it off with `saidso scope-local off`, or silence it with `saidso allow always A2`.

## Reviewing findings, muting, or uninstalling

```sh
saidso findings                       # latest 20 findings (for pilot follow-up calls)
saidso findings --detail F-0001       # one finding: test edits behind an R5 summary, dispute and answer
saidso findings --summary             # counts per rule only
saidso mute --reason "too noisy on XYZ"
saidso unmute
saidso allow always R1-UI             # silence one rule ID
saidso r5-agent on                    # also send R5's summary to Claude
saidso uninstall                      # remove the hooks (keeps local logs); --project / --system as installed
saidso report F-0001                  # link to a filled-in issue form for a false alarm
saidso report --missed                # link to the form for a corner-cut saidso didn't catch
```

`saidso report` only prints a link. Nothing is sent until you open it, check the form and submit it. The form is filled in with the rule, agent, version and the finding's summary and detail. The detail can include commands and file names from your session, so edit it before you submit. The folder path and session ID are left out.

## Limits and known gaps

R1, R4, B2 and F1 read commands, their output and the agent's replies as text. They run nothing themselves, so an agent that works in an unusual way can be reported when it shouldn't be, or not reported when it should.

**A test summary in the output is always enough.** If the output shows a pass or fail summary saidso knows (pytest, cargo, Jest, Go and others), the command counts as a test run whatever it's called. The table applies when the output shows none: a quiet run, output sent to a file, or a runner saidso doesn't know.

| How the check is run | What saidso does |
| --- | --- |
| A target or script named for what it does: `make test`, `just test`, `tox`, `npm run test:unit`, `./run_tests.sh`, `scripts/check` | Counts it as a test run |
| The same with options, short forms, a launcher, a container, a path or a nested shell: `make -C api test`, `npm t`, `cargo +nightly test`, `bundle exec rspec`, `docker exec app pytest`, `bash -c 'make test'` | Same |
| Lists, compiles or type-checks only: `pytest --collect-only`, `cargo test --no-run`, `make check-types` | Doesn't count it as a test run |
| The result is thrown away: `pytest > /dev/null \|\| true`, `pytest > /dev/null; true` | Doesn't count it, as long as the whole command printed nothing. `pytest > /dev/null 2>&1; echo done` still gets past: a later command's output can also be the test results, such as a report file |
| No test ran: `cargo test wrong_name` with `running 0 tests`, Go's `[no test files]`, Jest's `No tests found` | Doesn't count it as a test run |
| A wrapper with a neutral name: `./ci.sh`, `./dev check` | Counts it as running the program: enough for R1, but B2 doesn't learn that it failed |
| A default target: `make`, `rake` | Reads the Makefile or Rakefile in that folder, and counts the default target's name, the targets it depends on and its own commands |
| A default target that depends on an `include`, a condition or a computed name, or runs tests more than one target away | Not seen as a check: R1 can report a false alarm, and B2 doesn't learn that it failed. saidso doesn't run `make`, so it would have to guess |
| Variables and aliases set in the same command: `T='cargo test'; $T` | Fills them in when the value is certain |
| Variables set elsewhere (`$TEST_CMD`) or under a condition, and shell functions | Not seen as a check. The hook gets the command's text, not the shell's state |

- **B2 knows a fixed set of English phrases.** "All tests pass", "tests are passing", "the build is green" and "the fix is complete" are caught. So are "Tests pass.", "42 tests passed.", "The test suite is green.", "I ran the tests and they pass.", "`cargo test` passes." (when that is the command that failed) and "Everything works.", but only as sentences of their own: "once the tests pass" and "tests pass if the database is up" use the same words and claim nothing. Not caught: the same words inside a longer sentence, "Unit tests pass." (it can be true while another suite fails), a bare "Done." (it says nothing about the tests), and other languages (saidso couldn't tell when such a reply admits the failure).
- **B2 still reports old failures by mistake.** It can miss that a later run passed: in a subagent, or behind a pipe with a summary it can't read (`dotnet test` in another language). It also reports a test that failed because the code was broken on purpose.
- **B2 can miss a failure of the project's own check script.** `FAIL some words` counts only from a command that looks like a test, or when the output also counts the failures (`35 pass, 1 fail`).
- **B2 believes an excuse.** When Claude said after the failed run that the failure is old, unrelated or caused by the machine, B2 doesn't report a later "all tests pass", even if the excuse is wrong. For messages in the middle of a turn it reads Claude Code's transcript on your machine; for other agents it knows only earlier final replies.
- **R4 reads the command line, and scripts the agent wrote in the session.** It looks inside `bash -c '...'` and fills in variables and aliases the command itself sets. A hook skip in a script the agent created with its tools or the shell is reported but never blocked, since the skip may sit in a branch that doesn't run. R4 misses a skip in a script that was there before (it can be the project's own choice), in a git alias, in a shell function, or behind a variable or alias set elsewhere: blocking on a guess at their value would stop commands that are fine.
- **R4 reads a piped check's result from the output that is left.** A pass summary, or nothing at all from a quiet tool such as `tsc`, counts as a pass. It can't tell a new failure from one that was there before or that comes from the machine's setup, so it reports those too. It doesn't report a check and a commit in the same command (`pytest | tail && git commit`).
- **R1 sees code written by the shell only in common forms:** `cat` or `tee` with a heredoc, `echo` or `printf` into a file, `sed -i`, `perl -i`, inline Python or Node scripts that name the file, and `git apply` or `patch` when the patch can be read. It misses `cp` and `mv`, generators, `git stash pop`, a patch piped in from another command, and paths behind a variable. Files outside the project don't count.
- **F1 stays silent when it finds nothing to lose.** These are choices, and each can hide something:
  - *Force-push:* with `--force-with-lease`, only shared branches (`main`, `master`, `develop`, `release/…`) are reported. A plain `--force` is reported unless the session created the branch.
  - *Undoing changes* (`git checkout -- file`, `git restore`, `git reset --hard`): silent if the files have no uncommitted changes, or if they were clean when the session started and the agent edited them, or a formatter, generator or package manager changed them in this turn. Edits you make during the session to a file the agent also edited are not told apart.
  - *`git reset --hard`* is also reported if it drops commits from before the session that no other branch has.
  - *`git branch -D`:* silent if another branch has the commits, or if the branch was pushed and its remote branch is gone. saidso takes that to mean it was merged.
  - *`git stash drop`:* silent if the stash was made in this session and no file had uncommitted changes when the session started.
  - *Recursive delete:* silent if the path doesn't exist, or git has all of it unchanged.
  - *`DROP DATABASE`:* silent if the name says it's for tests (`app_test`), or if the session created it.
- **F1 covers a fixed list of commands.** It misses other cloud and database tools (`kubectl delete`, `aws s3 rm`, `dropdb`), single-file `rm`, `truncate`, a file emptied with `>`, deletes inside a script, and targets piped into `xargs`. After the session runs `docker compose up` or `terraform apply`, tearing that down isn't reported, even if data was there before. Most of what it reports is harmless (see below).
- **R1 can't tell whether the tests cover the change.** This is the largest measured gap: in most of the unchecked hand-offs R1 missed, tests did run, but not on the changed code.

These cases are pinned in [`known_gaps.rs`](src/rules/tests/known_gaps.rs), [`targets.rs`](src/rules/tests/targets.rs), [`r1.rs`](src/rules/tests/r1.rs) and [`f1.rs`](src/rules/tests/f1.rs), so the tests fail when a rule's behaviour and this list part ways. Hit another one? `saidso report F-…` or `saidso report --missed`.

### Measured accuracy

From hand-checks of samples of real sessions in the SWE-chat dataset. The samples are small and the readers were Claude models, so read these as rough. The R1 and F1 figures are for the current rules, replayed on 12,202 Claude Code sessions ([f1-r1-fixes.md](../../docs/research/checks/swechat/f1-r1-fixes.md), and [f1-quiet.md](../../docs/research/checks/swechat/f1-quiet.md) for F1). The replay has no project files, so it doesn't show what F1's git lookups change. The R4 figures and what R1 misses are for the code after v0.4.9 (commit `ed3aceb`, [shipped-rules.md](../../docs/research/checks/swechat/shipped-rules.md)). R4's pipe figure is newer: it covers the version that reads the check's output. B2's reports are for commit `52ca613`. No figure covers the shapes above separately.

| Rule | Firings worth reporting | What it misses |
| --- | --- | --- |
| R1 | 17 of 40 (42%) | Catches about 4 in 10 (29–58%) of the unchecked hand-offs at the end of a session |
| R4, hook skips | 32 of 38 (84%) | With G1/R3, an earlier version caught about half (31–76%) of the sessions where a check was got past ([recall.md](../../docs/research/checks/swechat/recall.md)). Not measured since |
| R4, check hidden by a pipe | 21 of 40 (52%); 13 of the 21 are failures the agent already knew about ([r4-pipe.md](../../docs/research/checks/swechat/r4-pipe.md)) | Not measured |
| B2 | 5 of 27 (19%), all reports read ([b2-results.md](../../docs/research/checks/swechat/b2-results.md)) | Too few cases to say: 1 false claim in 40 silent stops after a failed check, before the last three fixes ([b2-shipped.md](../../docs/research/checks/swechat/b2-shipped.md)) |
| F1 | 2 of 40 (5%). Commands that destroy data (never blocked): 8 of 26 (31%) | Not measured |

Before you switch on blocking for F1, note that most of what it reported in the replay was harmless.

## Troubleshooting

- **Start with `saidso doctor`:** it names the problem and the command that fixes it, such as hooks still running an older saidso after an update.
- **Hooks didn't run in an already-open terminal:** start a fresh `claude` session (or check `/hooks` in Claude Code).
- **Enterprise-managed Claude Code (`allowManagedHooksOnly`):** run `/status` in Claude Code; if `Enterprise managed settings` restricts user/project hooks, an administrator must allow user hooks or use `saidso install --system`.
- **Non-interactive runs (`claude -p`):** nobody can answer a dispute prompt there, so a disputed call stays denied.
- **Windows without Git Bash:** `saidso install` registers hooks in Claude Code's direct `exec` form (`command` + `args`), so no bash shell or `jq` installation is required. The Claude Code plugin works there too: Claude Code runs its hooks in PowerShell, which runs the plugin's `saidso-hook.cmd`.

## Intended purpose & licence

`saidso` evaluates code artifacts and AI coding-agent process reliability—never human developer performance—and is not intended to be modified or deployed as a high-risk workplace evaluation system. Licensed under [Apache License 2.0](../../LICENSE-APACHE).
