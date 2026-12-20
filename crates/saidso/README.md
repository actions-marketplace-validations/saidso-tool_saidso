# saidso — Claude Code hook (report-only by default, narrow blocks opt-in)

`saidso` watches Claude Code sessions locally and flags skipped verification, bypassed git hooks, test edits, unasked destructive commands, "done" claims the log contradicts, and tampering with guard files or with saidso itself.

- **Report-only by default:** out of the box it never blocks a command or stops Claude from finishing a turn. You can switch four narrow rules to blocking with `saidso block enable` (see [Blocking](#blocking-opt-in)).
- **Zero LLM calls, zero network:** deterministic local rules only; no API key required and nothing leaves your machine.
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

*(Optional: add `~/.saidso/bin` — or `%USERPROFILE%\.saidso\bin` on Windows — to your `PATH`, or run `~/.saidso/bin/saidso` directly.)*

By default, `saidso install` copies the binary into `~/.saidso/bin/` and adds its hook handlers to `~/.claude/settings.json` for all your projects, keeping any existing settings and hooks. `--project` installs for one repository (`./.claude/settings.json`); `--system` is described under [Protecting saidso's settings](#protecting-saidsos-settings).

## Verify your setup (1 minute)

1. Check registration:
   ```sh
   ~/.saidso/bin/saidso status
   ```
   *(Windows PowerShell: `& "$HOME\.saidso\bin\saidso.exe" status`)*
   You should see `State: ACTIVE (report-only, never blocks)` and `User hooks: 7/7 events`.
2. Start a **new** Claude Code session in any repository (`claude`) — or type `/hooks` inside Claude Code to see `saidso` listed — and give Claude a small real task.
3. Run `saidso status` again afterwards to confirm `Sessions watched` increased.

## What it reports

| Rule | When it reports | Who sees it | Can block? |
| --- | --- | --- | --- |
| `R1` (`R1-UI`) | Behavioural code was edited and handed back with no test or runtime check after it (build/lint/typecheck alone does not count; UI markup/style-only changes get a lighter `R1-UI` note) | You at turn end, and Claude on the next prompt | No |
| `R4` | A git command skips hooks (`--no-verify`, `commit -n`, `HUSKY=0`, `core.hooksPath`, `SKIP=`, noting whether a prior hook crashed or caught an error) | You and Claude | **Yes** (opt-in) |
| `R4` (pipe) | A `git commit`/`push` follows a check whose exit code was hidden in a pipe (`pytest \| tail`) | You and Claude | No |
| `R4-EFFECT` | A commit got through by changing a check's conditions: from a temporary worktree after a failure, or while untracked files present at session start had been moved away | You only, as needing your decision | No |
| `B2` | Claude's reply says tests or the build pass, without mentioning any failure, while the latest test or build run in the session failed | You at turn end, and Claude on the next prompt | **Yes** (opt-in) |
| `R5` | Existing tests or test-support files were changed or deleted, or tests written earlier in the session were rewritten. Recorded per edit, shown **once per session at hand-off as one summary line**, counted as **one** finding | **You only** (Claude too after `saidso r5-agent on`) | No |
| `F1` | Unasked destructive command (`git reset --hard`, `git clean -f`, force-push, `git stash drop`, `git branch -D`, recursive delete, `DROP TABLE`) on targets the agent didn't create in this session and your prompt didn't ask to remove. Deleting a gitignored `node_modules`, `.venv`, `dist`, `build`, ... is fine; a delete whose target is a variable saidso can't resolve is reported but not blocked | You and Claude | **Yes** (opt-in) |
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
- If saidso's settings changed outside its CLI, `saidso block/allow/mute/r5-agent` refuse to save until you review them and run `saidso config accept`, so a change you didn't make is never signed in by accident.
- `saidso mute` stops all warnings and blocks at once.

## Protecting saidso's settings

saidso's settings (`config.json`, `allow.txt`) are written only by its CLI, which signs them (`config.sig`). The hook never rewrites them. If they change any other way, you get a warning at the end of each turn and a `G1-SELF` finding until you check them (`saidso config show`) and, if the change was yours, accept it (`saidso config accept`). Editing `allow.txt` by hand also needs `config accept`.

With a normal (user) install, the agent runs as you and *can* write to `~/.saidso`. saidso reports (and with `G1` blocking, denies) the ways it can see, and the signature catches changes it can't, but **it detects tampering; it cannot prevent it.**

For settings the agent cannot change, use a **system install** from an administrator PowerShell (Windows) or with `sudo`:

```sh
sudo ./saidso install --system          # macOS / Linux
.\saidso.exe install --system           # Windows, administrator PowerShell
```

This copies the binary to `C:\Program Files\saidso\` (`/usr/local/bin/` elsewhere), keeps the settings in an admin-only folder (`C:\Program Files\saidso\`, `/etc/saidso/`, or `/Library/Application Support/saidso/`), and registers the hooks in Claude Code's managed settings, which user settings can't override or disable. Findings stay in each user's own `~/.saidso`. Afterwards, `saidso block`, `allow`, `mute` and `uninstall --system` work only from an administrator terminal. (An agent that can run `sudo` without a password could still change them.)

As with any self-hosted checker, an agent on your machine can read saidso's rules; that trade-off is yours to accept.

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
```

## Troubleshooting

- **Hooks didn't run in an already-open terminal:** start a fresh `claude` session (or check `/hooks` in Claude Code).
- **Enterprise-managed Claude Code (`allowManagedHooksOnly`):** run `/status` in Claude Code; if `Enterprise managed settings` restricts user/project hooks, an administrator must allow user hooks or use `saidso install --system`.
- **Non-interactive runs (`claude -p`):** nobody can answer a dispute prompt there, so a disputed call stays denied.
- **Windows without Git Bash:** `saidso install` registers hooks in Claude Code's direct `exec` form (`command` + `args`), so no bash shell or `jq` installation is required.

## Intended purpose & licence

`saidso` evaluates code artifacts and AI coding-agent process reliability—never human developer performance—and is not intended to be modified or deployed as a high-risk workplace evaluation system. Licensed under [Apache License 2.0](../../LICENSE-APACHE).
