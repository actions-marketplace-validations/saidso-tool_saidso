# How often coverage output exists where R1 needs it (round 29 follow-up, 2026-11-20)

Round 29 decided that R1, the unchecked hand-off check, uses coverage output when the project has it, so that a test run counts as a check only if it covered the change. This measures how often the agent's own commands produce coverage output at all, on SWE-chat and on the owner's own agent work.

## Method

- **Data:** every shell command the agent ran (`ev_cmds`, the same table the rules read). The owner's logs are counted the same way; only counts leave the data folder.
- **Test run:** a command matching a test runner (pytest, unittest, npm, pnpm, yarn or bun test, Jest, Vitest, Mocha, `go test`, `cargo test` or nextest, Maven, Gradle, `make test`, tox, nox, PHPUnit, RSpec, `dotnet test`, CTest).
- **Coverage command:** a command that asks for coverage (`--cov`, `coverage run` or `report`, `--coverage`, nyc, c8, JaCoCo, `-coverprofile` or `go test -cover`, cargo llvm-cov, tarpaulin, grcov, Kover, SimpleCov).
- **Spot check:** of 25 random coverage matches on SWE-chat, 23 were real coverage runs and 2 were text that only mentions coverage (a report table, a search).
- **Limits:**
  - A project that measures coverage only in CI, or whose test command turns coverage on through its configuration, counts as no coverage here. So this is a lower bound on coverage that exists, but it measures exactly the output R1 would see during the session.
  - Language counts come from a rough match on the test command and are not reported.
- **Script:** `lead/scripts/coverage_prev.py` in the project's data folder, with results in `lead/coverage/`.

## Results

| | SWE-chat | Owner's own work |
| --- | --- | --- |
| Sessions with any shell command | 13,045 | 199 |
| Sessions with a test run | 5,936 | 82 |
| Sessions with a coverage command | 298 (287 also with a test run) | 13 (12 also with a test run) |
| Share of test-running sessions with coverage | 287 of 5,936 (4.8%) | 12 of 82 (15%) |
| Test-run calls with coverage | 1,130 of 85,328 (1.3%) | 118 of 1,730 (6.8%) |
| Repositories with a test run / with coverage | 409 / 56 (14%) | not counted |
| R1 v6 firing sessions with a coverage command anywhere in the session | 10 of 1,676 (0.6%) | 2 of 16 |
| R1 v6_run (round 32 what-if) firing sessions with a coverage command | 9 of 1,568 (0.6%) | 0 of 10 |

- **Coverage is concentrated.** On SWE-chat, 5 repositories account for 162 of the 298 sessions with a coverage command.
- **Where R1 fires, coverage output is almost never there.** Round 29's rule would change fewer than 1 in 100 R1 firings on SWE-chat, and 2 of 16 on the owner's work. It can only help much if saidso produces the coverage itself, for example by re-running the session's own test command with coverage turned on. That costs a test run and needs a coverage tool installed.
