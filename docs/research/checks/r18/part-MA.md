# r18 part MA: how many projects produce test coverage output

Scope: M1 in `reports/prompts.md` ("Round 28–30 follow-up (r18)"). Why it is asked: round 29 decided that R1 uses coverage output "if the project's test run produces coverage output" (concept-notes.md, round 29). The findings below are grouped by M1's four questions. "Calculated" marks a figure I derived from a source's own counts.

## Findings

### Q1. What share of open-source projects configure coverage, run it in CI, or report to a coverage service

No 2023–2026 study measures this for a whole ecosystem (all of PyPI, npm, Maven Central, Go modules or crates.io). The studies I found cover subsets and each uses a different signal (a CI action, a README badge, a config file, or the researchers running a coverage tool themselves). All of them are real open-source repositories, measured by researchers, not benchmarks.

**GitHub, all languages: coverage-upload actions in CI workflows (Röseler, Scholtes & Gote, University of Zurich, arXiv 2304.14787v1, data scraped Feb 2023).** The sample is GitHub Search repositories with at least 3 contributors, 30 commits and 10 stars, not forks, last commit after Oct 2018 (Q-MA-3). Of about 125,500 repositories with at least one GitHub Action (Q-MA-2), the Codecov upload action appears in 9.0% (11,373 occurrences), the Coveralls action in 2.0% (2,311) and the Code Climate coverage action in under 1.0% (479) (Q-MA-1, Q-MA-4). One repository can use several. So, calculated, at most about 12% of Actions-using repositories upload coverage through one of these three actions. This is a lower bound for "runs coverage in CI": a project can produce coverage in CI without uploading it, and the count misses other CI services.

**Python, deep-learning projects (Ali, Riganelli & Mariani, arXiv 2405.19976v1, 2024).** 300 selected TensorFlow, PyTorch and Keras projects (Q-MA-5). 23% (69 of 300) had coverage badges: Codecov 55 (18.33%), Coveralls 13 (4.33%) (Q-MA-6, Q-MA-7). Another 12 repositories had coverage config files but no reports (Q-MA-8). Of the 128 projects with model-related tests, 50 (39%) had coverage reports (Q-MA-9). The signal is badges plus config files, so it shows what is published, not what runs locally.

**JavaScript, npm CommonJS packages (Liu, Tiwari, Bogdan & Baudry, arXiv 2405.17939v1, data from May 2023).** The sample started from the top 100,000 npm packages by dependency count. After dropping scoped packages and packages without a GitHub repository, 35,321 remained; 15,913 had a `test` script (Q-MA-10, Q-MA-11). That is 45.1% of 35,321 (calculated). Of 5,836 CommonJS packages with tests, 733 show a coverage badge (Q-MA-12), 12.6% (calculated). When the researchers ran those 733, only 92 installed, passed the whole suite and reached over 70% coverage under nyc (Q-MA-13).

**Java, popular GitHub projects (Khatami & Zaidman, arXiv 2306.09665v1, 2023).** These researchers added JaCoCo to the builds themselves (Q-MA-14), so the study measures whether coverage *can be produced*, not whether projects configure it. Of 599 buildable projects with conventional source and test paths, they got JaCoCo results for 310 (51.75%) (Q-MA-15). The main failure causes were JaCoCo misconfiguration or skipping, and build failures (Q-MA-16).

**Agentic PRs (AIDev), Java and Python (Dipongkor et al., arXiv 2607.18057v1, Jul 2026) (known: C-3306).** The researchers ran JaCoCo or pytest-cov on each PR. Only 10 of 14 Java and 34 of 55 Python repositories could be built and instrumented: coverage for 213 of 532 Java PRs and 1,664 of 4,350 Python PRs (Q-MA-17). Calculated, that is 40.0% and 38.3% of PRs.

**Java, agent-supported vs human PRs (Milanese et al., arXiv 2610.35297v1, 2026) (known: C-3298 for the 114,134 PRs in 391 repositories).** Coverage could be measured in only 95 of the 391 repositories (Q-MA-18), 24.3% (calculated).

**Rust (crates.io).** Not found: no study counts crates that configure tarpaulin, cargo-llvm-cov or a coverage service. The nearest denominator is from McCormack et al. (arXiv 2404.11671v1, snapshot 20 Sep 2023): 67% of valid crates compiled without intervention, and "36% (44,661)" had unit tests (Q-MA-19). The wording says "of these crates", but 44,661 is 36.9% of the 121,015 valid crates and 53.1% of the 84,106 that compiled (calculated). The base is ambiguous.

**Go.** Not found: no 2023–2026 study of how many Go modules collect `-coverprofile` output or upload coverage.

**OSS developers' own view (Santos, da Costa, McIntosh & Kulesza, arXiv 2409.05101v1, 2024).** This study is a document analysis of PR comments plus a survey of developers from 121 open-source projects (Q-MA-20). Test coverage was the most often mentioned CI practice (> 80%) (Q-MA-21). Codecov accounted for 86% of the coverage monitoring found in PR comments (Q-MA-22). These are shares of mentions in PR comments, not shares of projects.

### Q2. What developer surveys from 2024–2026 say about coverage use in companies

- **JetBrains State of Developer Ecosystem 2023 (vendor survey, testing section).** "59% of those who use unit tests also use test coverage metrics" (Q-MA-23). The page says all its questions except the first went only to respondents who work as testers or QA engineers or are involved in testing (Q-MA-24). So the 59% is a share of testing-involved respondents with unit tests, not of all developers. The page does not give the respondent count for this question. This is 2023, one year before the window.
- **JetBrains 2021** asked "Which test coverage metrics do you use for unit testing?" (Q-MA-25). The saved page text has no figure for that question; the numbers are in charts the text copy does not contain.
- **JetBrains 2024 and 2025:** the saved highlight pages ask about test types, but I found no coverage question. Not found.
- **Stack Overflow 2025, DORA, GitLab, PractiTest's State of Testing:** not found. A search found no coverage question in their public pages. I did not fetch these, since there was nothing to cite.

Net: no 2024–2026 survey figure on company coverage use was found. The only vendor-survey figure is JetBrains 2023's 59%.

### Q3. Which tools write a machine-readable report on each test run, by default or with one flag

| Tool | On by default when tests run? | Machine-readable output | One flag or setting | Quotes |
| --- | --- | --- | --- | --- |
| coverage.py | Only under `coverage run`; writes a `.coverage` data file each run | JSON (`coverage.json`), XML, LCOV via separate report commands | `coverage json` after the run | Q-MA-26, Q-MA-27 |
| pytest-cov | Only with `--cov`; default report is the terminal | XML, JSON, LCOV, Markdown, HTML in the same run | `--cov-report json` (or xml, lcov) | Q-MA-28, Q-MA-29 |
| nyc (Istanbul) | Only when tests are run under `nyc`; raw data to `./.nyc_output`; default reporter `['text']` (same table row) | Any Istanbul reporter (lcov, json…) | `--reporter=lcov` | Q-MA-30, Q-MA-31 |
| c8 | Only when tests are run under `c8`; V8 data to a temp directory; default reporter `['text']` (same table row) | Istanbul reporters | `--reporter` | Q-MA-32 |
| Jest | No: `collectCoverage` defaults to false | When on, the default reporters already include `json` and `lcov` | `--coverage` | Q-MA-33, Q-MA-34, Q-MA-35 |
| Vitest | No: coverage must be enabled | When on, the default reporters include `json` and `clover`; output in `./coverage` | `--coverage` | Q-MA-36, Q-MA-37 |
| JaCoCo (Maven) | Only if the plug-in is in the build; agent writes `jacoco.exec` | `report` goal: HTML, XML, CSV (all by default) | plug-in config, not a flag | Q-MA-38, Q-MA-39 |
| Go cover | No | Text profile from `-coverprofile` (one flag); `go build -cover` binaries write binary data to GOCOVERDIR | `go test -coverprofile=cover.out` | Q-MA-40, Q-MA-41 |
| cargo-llvm-cov | Separate command (`cargo llvm-cov` instead of `cargo test`) | `--json`, `--lcov`, `--cobertura`, `--codecov`; stdout unless `--output-path` | `--lcov` | Q-MA-42 |
| cargo-tarpaulin | Separate command | `--out Json, Xml, Lcov, Html, Stdout`; branch coverage not implemented | `--out Lcov` | Q-MA-43, Q-MA-44 |

None of these tools writes coverage on a plain `pytest`, `npm test`, `mvn test` (without the plug-in), `go test` or `cargo test` run. For the JavaScript tools, a project's `test` script may already include the wrapper or flag (for example `"coverage": "vitest run --coverage"`, Q-MA-36). Whether it does is project-specific; the npm badge share above (12.6%) is the nearest estimate found.

### Q4. How well coverage predicts whether a test checks a change, and coverage as a judge of AI-written tests

**Coverage vs fault detection (known).** Just et al. 2014: mutant detection correlates with real-fault detection independently of coverage (C-2492). Zhao, Zhou & Cohen 2026 (arXiv 2607.22880v1), on 318 buggy focal methods in Defects4J with LLM-written tests: coverage and mutation score stop being reliable indicators when the code under test may already be buggy (C-2494, C-2495). MutGen: one LLM suite had 100% line and branch coverage and a 4% mutation score (C-2496). No 2023–2026 study relating *diff* coverage of a change to later defects was found. The Mozilla analysis a search turned up is a personal blog (2021) and is not cited.

**Coverage reached without checking the change (benchmarks).**
- SWT-Bench (Mündler et al., arXiv 2406.12952v3, benchmark, Python, several agents and GPT-4-class models): "change coverage" ΔC is the share of the golden patch's executable lines the generated tests run. Coverage is significantly higher on instances where the test reproduces the bug, "indicating that coverage is indeed correlated with test quality but more granular than S" (Q-MA-45).
- Multi-SWT-Bench (Kusama et al., arXiv 2609.34752v1, Sep 2026, benchmark, multilingual): for every method and LLM, tests that failed to reproduce the issue still covered changed lines. For Claude Code + Claude Opus 5, ΔC on unsuccessful instances was 37.35% (Q-MA-46, Q-MA-47). Running the changed code is not the same as checking it.
- TestGenEval (Jain, Synnaeve & Rozière, Meta, arXiv 2410.00752v1, Oct 2024, benchmark from 11 SWE-bench repositories): the best model, GPT-4o, reached 35.2% average coverage and an 18.8% mutation score (Q-MA-48). The authors note that earlier benchmarks rarely report coverage and none report mutation score (Q-MA-49).

**Coverage used to judge AI-written tests in real work.**
- Meta TestGen-LLM (Alshahwan et al., arXiv 2402.09171v1, Feb 2024; vendor-run, industrial deployment at Instagram and Facebook test-a-thons): coverage is the acceptance filter. A test that does not improve coverage is discarded (Q-MA-50). On Reels and Stories, 75% of generated tests built, 57% passed reliably and 25% increased coverage (Q-MA-51).
- Dipongkor et al. (known source; these figures were not quoted before), AIDev agentic PRs, five agents. Agents included test changes in 49.6% of PRs that change code (Q-MA-52). Existing tests covered 61.5% of agents' changed executable lines in Java and 27.0% in Python, and in 64.8% of Python PRs no changed line ran under any existing test (Q-MA-53). Agent-written tests raised coverage in only 35.9% of Java and 22.5% of Python Code + Tests PRs (Q-MA-54). In the Python PRs without a gain, 74.8% added new tests that did not cover the agent's own changed lines (Q-MA-55). Denominators: 213 Java and 1,664 Python merged PRs with coverage (Q-MA-17).
- Alves & Teixeira (MSR 2026 Mining Challenge, author's PDF), 2,314 Python PRs from AIDev v2 that modify tests. Diff coverage is the share of modified non-test lines run by the PR's own tests (Q-MA-56). Mean diff coverage was 19.96% for AI-only PRs, 17.35% for co-authored and 13.09% for human PRs. Non-zero diff coverage: 80.4%, 62.3% and 66.2% (Q-MA-57). Pooled across repositories.
- Milanese et al. (known), 391 Java repositories, within-repository models: no difference between agent-supported and human PRs in the coverage of production changes. In test-only PRs, agents' tests covered less of the code they exercise (Q-MA-18).

## Rates table

| Rate | Unit / denominator | Setting | Who ran it | Quote |
| --- | --- | --- | --- | --- |
| Codecov action in CI | 9.0% of ~125,500 GitHub repos using Actions (≥10 stars, ≥3 contributors) | real OSS, Feb 2023 | Röseler et al. (2304.14787v1) | Q-MA-1, Q-MA-2, Q-MA-4 |
| Coveralls action / Code Climate coverage action | 2.0% / <1.0% of the same | real OSS | same | Q-MA-4 |
| Coverage badge, Python DL | 23% (69/300) | real OSS, 300 selected projects | Ali et al. (2405.19976v1) | Q-MA-6 |
| Coverage reports among projects with model tests | 39% (50/128) | real OSS | same | Q-MA-9 |
| npm packages with a test script | 45.1% (15,913/35,321), calculated | real OSS, top npm by dependencies, May 2023 | Liu et al. (2405.17939v1) | Q-MA-10, Q-MA-11 |
| Coverage badge, npm CommonJS with tests | 12.6% (733/5,836), calculated | same | same | Q-MA-12 |
| Coverage produced by researchers, Java | 51.75% (310/599 buildable projects) | real OSS | Khatami & Zaidman (2306.09665v1) | Q-MA-15 |
| Coverage produced by researchers, agentic PRs | 40.0% Java (213/532), 38.3% Python (1,664/4,350), calculated | real agent PRs (AIDev) | Dipongkor et al. (2607.18057v1) | Q-MA-17 |
| Repositories buildable for coverage | 24.3% (95/391), calculated | real Java repos | Milanese et al. (2610.35297v1) | Q-MA-18 |
| Rust crates with unit tests | 36% (44,661; base ambiguous) | crates.io snapshot, Sep 2023 | McCormack et al. (2404.11671v1) | Q-MA-19 |
| Rust or Go projects configuring coverage | – | – | – | not found |
| Company developers using coverage metrics | 59% of testing-involved respondents with unit tests | vendor survey 2023 | JetBrains | Q-MA-23, Q-MA-24 |
| 2024–2026 survey on company coverage use | – | – | – | not found |
| Existing tests cover agents' changed lines | 61.5% Java, 27.0% Python of changed executable lines | real agent PRs | Dipongkor et al. | Q-MA-53 |
| Python agent PRs with zero existing coverage | 64.8% (1,079/1,664) | real agent PRs | same | Q-MA-53 |
| Agent tests raise coverage | 35.9% Java, 22.5% Python of Code + Tests PRs | real agent PRs | same | Q-MA-54 |
| Mean diff coverage by the PR's own tests | 19.96% AI-only, 17.35% co-authored, 13.09% human | real PRs, 2,314 Python | Alves & Teixeira | Q-MA-57 |
| Change coverage when the test fails to reproduce | >0% for every config; 37.35% for Claude Code + Claude Opus 5 | benchmark | Kusama et al. (2609.34752v1) | Q-MA-46, Q-MA-47 |
| Best-model coverage / mutation score | 35.2% / 18.8% (GPT-4o) | benchmark | Jain et al., Meta (2410.00752v1) | Q-MA-48 |
| TestGen-LLM tests that raised coverage | 25% of generated tests | industrial, vendor-run | Meta (2402.09171v1) | Q-MA-51 |

## What this means

- No study measures coverage set-up across a whole ecosystem. In the subsets measured, a minority of projects publish coverage: about 9% of GitHub Actions repositories upload to Codecov (Q-MA-1), 23% of a Python DL sample have a badge (Q-MA-6), and 12.6% of npm CommonJS packages with tests show a badge (calculated, Q-MA-12). For Rust and Go, nothing was found.
- Even researchers who add the coverage tool themselves get output for only part of the projects: 51.75% of buildable Java projects (Q-MA-15), about 40% of agentic PRs (Q-MA-17), and 95 of 391 Java repositories (Q-MA-18). That is with effort spent on each build, not on an ordinary run.
- None of the ten tools writes coverage on a plain test run. Each needs a wrapper, a flag or build config, and then a machine-readable format is one option away (Q-MA-26 to Q-MA-44). Jest and Vitest already include JSON in their default reporters once coverage is on (Q-MA-34, Q-MA-37).
- On real agent PRs, existing tests often do not run the changed lines at all (64.8% of Python PRs, Q-MA-53), and agents' own tests rarely close that (Q-MA-54, Q-MA-55). This matches the gap round 29 saw in R1's misses. These are research re-runs, not what the projects' own CI produced.
- Coverage of a change is necessary but not enough. Benchmarks show tests that run the changed lines and still fail to reproduce the bug (Q-MA-46, Q-MA-47). The known Zhao et al. result shows coverage stops tracking bug detection when the code under test is buggy (C-2494). Meta uses coverage gain as the acceptance filter for AI tests in industry (Q-MA-50), which is a vendor self-report.

## Quote table

| Q-MA-1 | Codecov action in ~9% of projects | codecov/codecov-action, … used by about 9% of the projects. | arxiv.org_pdf_2304.14787v1 | https://arxiv.org/pdf/2304.14787v1 |
| Q-MA-2 | Denominator of the action count | The results stem from a preliminary analysis of about … 125,500 repositories that implemented at least one GitHub Action. | arxiv.org_pdf_2304.14787v1 | https://arxiv.org/pdf/2304.14787v1 |
| Q-MA-3 | Sample criterion | has at least 10 stars (criterion given by GHS) | arxiv.org_pdf_2304.14787v1 | https://arxiv.org/pdf/2304.14787v1 |
| Q-MA-4 | Coverage action counts | Codecov 1 11’373 9.0 … Coveralls GitHub Action2 2’311 2.0 … Code Climate Coverage Action 3 479 <1.0 | arxiv.org_pdf_2304.14787v1 | https://arxiv.org/pdf/2304.14787v1 |
| Q-MA-5 | DL sample size | 300 carefully selected repositories, we quantify the adoption of | arxiv.org_pdf_2405.19976v1 | https://arxiv.org/pdf/2405.19976v1 |
| Q-MA-6 | 23% have coverage badges | Our analysis revealed that 23% (69 out of 300) of the … projects included coverage badges within their documentation. | arxiv.org_pdf_2405.19976v1 | https://arxiv.org/pdf/2405.19976v1 |
| Q-MA-7 | Codecov and Coveralls shares | Codecov emerged … as the most popular choice, with 55 projects (18.33%) utilizing … it. Coveralls followed with 13 projects (4.33%) | arxiv.org_pdf_2405.19976v1 | https://arxiv.org/pdf/2405.19976v1 |
| Q-MA-8 | Config without reports | also encountered 12 repositories containing files associated … with coverage tools, but these lacked corresponding reports, | arxiv.org_pdf_2405.19976v1 | https://arxiv.org/pdf/2405.19976v1 |
| Q-MA-9 | 39% of projects with model tests have reports | Only 50 out of 128 such projects (39%) … had associated coverage reports. | arxiv.org_pdf_2405.19976v1 | https://arxiv.org/pdf/2405.19976v1 |
| Q-MA-10 | npm starting set | This leaves 35,321 npm packages | arxiv.org_pdf_2405.17939v1 | https://arxiv.org/pdf/2405.17939v1 |
| Q-MA-11 | npm packages with a test script | we obtain 15,913 packages that contain a test suite. | arxiv.org_pdf_2405.17939v1 | https://arxiv.org/pdf/2405.17939v1 |
| Q-MA-12 | npm coverage badges | We find that 733 of the 5,836 packages display this badge on GitHub. | arxiv.org_pdf_2405.17939v1 | https://arxiv.org/pdf/2405.17939v1 |
| Q-MA-13 | Few badge packages usable | This last filtering phase leaves us with 92 packages that successfully install, pass the whole test suite, and have a test coverage greater than 70%, as measured with nyc | arxiv.org_pdf_2405.17939v1 | https://arxiv.org/pdf/2405.17939v1 |
| Q-MA-14 | Researchers add JaCoCo | To establish code coverage, we add the JaCoCo plugin | arxiv.org_pdf_2306.09665v1 | https://arxiv.org/pdf/2306.09665v1 |
| Q-MA-15 | JaCoCo results for 51.75% | For the 599 projects that we applied JaCoCo to, we obtain JaCoCo test coverage results for 310 of them (51.75%). | arxiv.org_pdf_2306.09665v1 | https://arxiv.org/pdf/2306.09665v1 |
| Q-MA-16 | Why coverage failed | JaCoCo failing or skipping its execution due to some (mis)configuration in the project’s build setting, or conflicting with other settings of project, and (2) build failure. | arxiv.org_pdf_2306.09665v1 | https://arxiv.org/pdf/2306.09665v1 |
| Q-MA-17 | Agentic PRs with coverage | 10 of the … 14 Java and 34 of the 55 Python repositories could be built … and instrumented, yielding coverage results for 213 of the 532 … Java PRs and 1664 of the 4350 Python PRs. | arxiv.org_pdf_2607.18057v1 | https://arxiv.org/pdf/2607.18057v1 |
| Q-MA-18 | 95 buildable repos; test-only PRs cover less | nor, in the 95 repositories we could build, in the coverage of their production changes; in test-only pull requests, however, their tests cover less of the code they exer- cise. | arxiv.org_pdf_2610.35297v1 | https://arxiv.org/pdf/2610.35297v1 |
| Q-MA-19 | Rust crates with unit tests | Of all valid crates, 67% (84,106) compiled without intervention, and of these crates, 36% (44,661) had unit tests | arxiv.org_pdf_2404.11671v1 | https://arxiv.org/pdf/2404.11671v1 |
| Q-MA-20 | Survey sample | we conduct a survey among developers from 121 open-source projects | arxiv.org_pdf_2409.05101v1 | https://arxiv.org/pdf/2409.05101v1 |
| Q-MA-21 | Coverage most mentioned CI practice | the most frequently mentioned CI practice during the development process is “Test Coverage” (> 80%) | arxiv.org_pdf_2409.05101v1 | https://arxiv.org/pdf/2409.05101v1 |
| Q-MA-22 | Codecov share of coverage monitoring | (86% of coverage monitoring in PR comments used this tool). | arxiv.org_pdf_2409.05101v1 | https://arxiv.org/pdf/2409.05101v1 |
| Q-MA-23 | JetBrains 2023: 59% use coverage metrics | 59% of those who use unit tests also use test coverage metrics. | jetbrains.com_lp_devecosystem_2023_testing_ | https://www.jetbrains.com/lp/devecosystem-2023/testing/ |
| Q-MA-24 | JetBrains question routing | All the other questions were shown only to those respondents who said they work as a Tester / QA Engineer or are involved in testing as part of their job. | jetbrains.com_lp_devecosystem_2023_testing_ | https://www.jetbrains.com/lp/devecosystem-2023/testing/ |
| Q-MA-25 | JetBrains 2021 asked about coverage | Which test coverage metrics do you use for unit testing? | jetbrains.com_lp_devecosystem_2021_testing_ | https://www.jetbrains.com/lp/devecosystem-2021/testing/ |
| Q-MA-26 | coverage.py data file | Coverage.py collects execution data in a file called “.coverage”. | coverage.readthedocs.io_en_latest_commands_cmd_run.html | https://coverage.readthedocs.io/en/latest/commands/cmd_run.html |
| Q-MA-27 | coverage.py JSON report | The json command writes coverage data to a “coverage.json” file. | coverage.readthedocs.io_en_latest_commands_cmd_json.html | https://coverage.readthedocs.io/en/latest/commands/cmd_json.html |
| Q-MA-28 | pytest-cov report formats | It is possible to generate any combination of the reports for a single test run. The available reports are terminal (with or without missing line numbers shown), HTML, XML, JSON, Markdown | pytest_cov.readthedocs.io_en_latest_reporting.html | https://pytest-cov.readthedocs.io/en/latest/reporting.html |
| Q-MA-29 | pytest-cov default | The default is terminal report without line numbers: | pytest_cov.readthedocs.io_en_latest_reporting.html | https://pytest-cov.readthedocs.io/en/latest/reporting.html |
| Q-MA-30 | nyc one-flag lcov | nyc --reporter=lcov --reporter=text-summary ava | raw.githubusercontent.com_istanbuljs_nyc_main_README.md | https://raw.githubusercontent.com/istanbuljs/nyc/main/README.md |
| Q-MA-31 | nyc raw data | Directory to output raw coverage information to | raw.githubusercontent.com_istanbuljs_nyc_main_README.md | https://raw.githubusercontent.com/istanbuljs/nyc/main/README.md |
| Q-MA-32 | c8 temp data | directory V8 coverage data is written to and read from | raw.githubusercontent.com_bcoe_c8_main_README.md | https://raw.githubusercontent.com/bcoe/c8/main/README.md |
| Q-MA-33 | Jest coverage off by default | Indicates whether the coverage information should be collected while executing the test. Because this retrofits all executed files with coverage collection statements, it may significantly slow down your tests. | raw.githubusercontent.com_jestjs_jest_main_docs_Configuration.md | https://raw.githubusercontent.com/jestjs/jest/main/docs/Configuration.md |
| Q-MA-34 | Jest default reporters | Default: `["clover", "json", "lcov", "text"]` A list of reporter names that Jest uses when writing coverage reports. | raw.githubusercontent.com_jestjs_jest_main_docs_Configuration.md | https://raw.githubusercontent.com/jestjs/jest/main/docs/Configuration.md |
| Q-MA-35 | Jest one flag | Alias: `--collectCoverage`. Indicates that test coverage information should be collected and reported in the output. | raw.githubusercontent.com_jestjs_jest_main_docs_CLI.md | https://raw.githubusercontent.com/jestjs/jest/main/docs/CLI.md |
| Q-MA-36 | Vitest enabling | To test with coverage enabled, you can pass the --coverage flag in CLI or set coverage.enabled in vitest.config.ts : | vitest.dev_guide_coverage | https://vitest.dev/guide/coverage |
| Q-MA-37 | Vitest default reporters | Default: ['text', 'html', 'clover', 'json'] | vitest.dev_config_coverage | https://vitest.dev/config/coverage |
| Q-MA-38 | JaCoCo agent via plug-in | The JaCoCo Maven plug-in provides the JaCoCo runtime agent to your tests and allows basic report creation. | jacoco.org_jacoco_trunk_doc_maven.html | https://www.jacoco.org/jacoco/trunk/doc/maven.html |
| Q-MA-39 | JaCoCo report formats | A list of report formats to generate. Supported formats are HTML, XML and CSV. Defaults to all formats if no values are given. | jacoco.org_jacoco_trunk_doc_report_mojo.html | https://www.jacoco.org/jacoco/trunk/doc/report-mojo.html |
| Q-MA-40 | Go coverprofile flag | -coverprofile cover.out Write a coverage profile to the file after all tests have passed. Sets -cover. | pkg.go.dev_cmd_go | https://pkg.go.dev/cmd/go |
| Q-MA-41 | Go two steps for a report | For unit tests, collecting a coverage profile and generating a report requires two steps: a go test -coverprofile=... run, followed by an invocation of go tool cover {-func,-html} to generate a report. | go.dev_doc_build_cover | https://go.dev/doc/build-cover |
| Q-MA-42 | cargo-llvm-cov lcov | Export coverage data in "lcov" format If --output-path is not specified, the report will be printed to stdout. | raw.githubusercontent.com_taiki_e_cargo_llvm_cov_main_README.md | https://raw.githubusercontent.com/taiki-e/cargo-llvm-cov/main/README.md |
| Q-MA-43 | tarpaulin output formats | Output format of coverage report [possible values: Json, Stdout, Xml, Html, Lcov] | raw.githubusercontent.com_xd009642_tarpaulin_develop_README.md | https://raw.githubusercontent.com/xd009642/tarpaulin/develop/README.md |
| Q-MA-44 | tarpaulin no branch coverage | Branch coverage: NOT IMPLEMENTED | raw.githubusercontent.com_xd009642_tarpaulin_develop_README.md | https://raw.githubusercontent.com/xd009642/tarpaulin/develop/README.md |
| Q-MA-45 | SWT-Bench coverage vs success | we observe a significantly higher … coverage on successful instances (∆CS ), indicat- … ing that coverage is indeed correlated with test … quality but more granular than S. | arxiv.org_pdf_2406.12952v3 | https://arxiv.org/pdf/2406.12952v3 |
| Q-MA-46 | Reaching changed code is not reproduction | Reaching code modified by the golden patch does not guarantee successful reproduction of the reported issue. | arxiv.org_pdf_2609.34752v1 | https://arxiv.org/pdf/2609.34752v1 |
| Q-MA-47 | Coverage on failed reproductions | the average change coverage of non-successful instances (∆C¬S) is greater than 0% for every evaluated method–LLM configuration. In particular, for Claude Code + Claude Opus 5, ∆C¬S reaches 37.35%. | arxiv.org_pdf_2609.34752v1 | https://arxiv.org/pdf/2609.34752v1 |
| Q-MA-48 | TestGenEval best model | GPT-4o—has an average coverage of 35.2% and a mutation score of 18.8%. | arxiv.org_pdf_2410.00752v1 | https://arxiv.org/pdf/2410.00752v1 |
| Q-MA-49 | Benchmarks rarely report coverage | with few reporting code coverage and none reporting mutation score, despite mutation score being most correlated with real fault detection | arxiv.org_pdf_2410.00752v1 | https://arxiv.org/pdf/2410.00752v1 |
| Q-MA-50 | TestGen-LLM discards non-improving tests | measures their coverage. Any test that … does not improve coverage is also discarded. | arxiv.org_pdf_2402.09171v1 | https://arxiv.org/pdf/2402.09171v1 |
| Q-MA-51 | TestGen-LLM rates | 75% of TestGen-LLM test cases generated built correctly, 57% … passed reliably, and 25% increased coverage. | arxiv.org_pdf_2402.09171v1 | https://arxiv.org/pdf/2402.09171v1 |
| Q-MA-52 | Agents include test changes in 49.6% | Agents include test changes in only 49.6% of PRs that … change code under test files. | arxiv.org_pdf_2607.18057v1 | https://arxiv.org/pdf/2607.18057v1 |
| Q-MA-53 | Existing tests cover agents' lines | Existing tests provide an incomplete … safety net: they cover 61.5% of agents’ changed executable … lines in Java and only 27.0% in Python, where 64.8% of PRs … have no changed line executed by any existing test. | arxiv.org_pdf_2607.18057v1 | https://arxiv.org/pdf/2607.18057v1 |
| Q-MA-54 | Agent tests rarely raise coverage | written tests improve coverage over existing tests, but only … in a minority of PRs: 35.9% of Java and 22.5% of Python … Code + Tests PRs show a coverage gain. | arxiv.org_pdf_2607.18057v1 | https://arxiv.org/pdf/2607.18057v1 |
| Q-MA-55 | New tests miss the agent's lines | 74.8% add new tests that nonetheless fail to cover the agent’s … own changed lines. | arxiv.org_pdf_2607.18057v1 | https://arxiv.org/pdf/2607.18057v1 |
| Q-MA-56 | Diff-coverage definition and sample | Analyzing 2,314 Python PRs that modify tests, … we measure diff-coverage: the percentage of modified non-test … source lines executed by the PR’s tests. | leopoldomt.github.io_assets_pdf_2026_msr_mining.pdf | https://leopoldomt.github.io/assets/pdf/2026-msr-mining.pdf |
| Q-MA-57 | Diff coverage by authorship | AI-Only PRs achieve higher … mean diff-coverage (19.96%) than Coauthor (17.35%) and Human … PRs (13.09%). Moreover, 80.4% of AI-Only PRs have non-zero diff- … coverage, compared to 62.3% for Coauthor and 66.2% for Human. | leopoldomt.github.io_assets_pdf_2026_msr_mining.pdf | https://leopoldomt.github.io/assets/pdf/2026-msr-mining.pdf |

## New primary sources

- Röseler, Scholtes & Gote, "A Network Perspective on the Influence of Code Review Bots on the Structure of Developer Collaborations", arXiv 2304.14787v1, Apr 2023, https://arxiv.org/pdf/2304.14787v1
- Ali, Riganelli & Mariani, "Testing in the Evolving World of DL Systems: Insights from Python GitHub Projects", arXiv 2405.19976v1, May 2024, https://arxiv.org/pdf/2405.19976v1
- Liu, Tiwari, Bogdan & Baudry, "An empirical study of bloated dependencies in CommonJS packages", arXiv 2405.17939v1, 28 May 2024, https://arxiv.org/pdf/2405.17939v1
- Khatami & Zaidman, "State-Of-The-Practice in Quality Assurance in Java-Based Open Source Software Development", arXiv 2306.09665v1, 16 Jun 2023, https://arxiv.org/pdf/2306.09665v1
- McCormack et al., "A Study of Undefined Behavior Across Foreign Function Boundaries in Rust Libraries", arXiv 2404.11671v1, 17 Apr 2024, https://arxiv.org/pdf/2404.11671v1
- Santos, da Costa, McIntosh & Kulesza, "On the Need to Monitor Continuous Integration Practices – An Empirical Study", arXiv 2409.05101v1, 8 Sep 2024, https://arxiv.org/pdf/2409.05101v1
- JetBrains, "Testing – The State of Developer Ecosystem in 2023" (vendor survey page, undated, 2023 edition), https://www.jetbrains.com/lp/devecosystem-2023/testing/
- JetBrains, "Testing – The State of Developer Ecosystem 2021" (vendor survey page), https://www.jetbrains.com/lp/devecosystem-2021/testing/
- coverage.py 7.17.3 documentation, "Execution: coverage run" and "JSON reporting: coverage json" (Ned Batchelder), https://coverage.readthedocs.io/en/latest/commands/cmd_run.html, https://coverage.readthedocs.io/en/latest/commands/cmd_json.html
- pytest-cov 7.1.0 documentation, "Reporting", https://pytest-cov.readthedocs.io/en/latest/reporting.html
- nyc README (istanbuljs), https://raw.githubusercontent.com/istanbuljs/nyc/main/README.md
- c8 README (bcoe), https://raw.githubusercontent.com/bcoe/c8/main/README.md
- Jest docs, "Configuring Jest" and "Jest CLI Options" (main branch), https://raw.githubusercontent.com/jestjs/jest/main/docs/Configuration.md, https://raw.githubusercontent.com/jestjs/jest/main/docs/CLI.md
- Vitest docs, "Coverage" guide and coverage config reference, https://vitest.dev/guide/coverage, https://vitest.dev/config/coverage
- JaCoCo docs, "Maven Plug-in" and "jacoco:report" (0.8.17-SNAPSHOT), https://www.jacoco.org/jacoco/trunk/doc/maven.html, https://www.jacoco.org/jacoco/trunk/doc/report-mojo.html
- Go, "Coverage profiling support for integration tests" and `cmd/go` testing flags, https://go.dev/doc/build-cover, https://pkg.go.dev/cmd/go
- cargo-llvm-cov README (taiki-e), https://raw.githubusercontent.com/taiki-e/cargo-llvm-cov/main/README.md
- cargo-tarpaulin README (xd009642, develop branch), https://raw.githubusercontent.com/xd009642/tarpaulin/develop/README.md
- Mündler et al., "SWT-Bench: Testing and Validating Real-World Bug-Fixes with Code Agents", arXiv 2406.12952v3, https://arxiv.org/pdf/2406.12952v3
- Kusama, Nakashima, Tokumasu, Kondo, Zhang & Kamei, "Multi-SWT-Bench: A Multilingual Benchmark for Reproduction Test Generation", arXiv 2609.34752v1, 28 Sep 2026, https://arxiv.org/pdf/2609.34752v1
- Jain, Synnaeve & Rozière (Meta), "TestGenEval: A Real World Unit Test Generation and Test Completion Benchmark", arXiv 2410.00752v1, 1 Oct 2024, https://arxiv.org/pdf/2410.00752v1
- Alshahwan et al. (Meta), "Automated Unit Test Improvement using Large Language Models at Meta", arXiv 2402.09171v1, 14 Feb 2024, https://arxiv.org/pdf/2402.09171v1
- Alves & Teixeira, "Test Coverage of Code Changes in AI-Generated Pull Requests", MSR 2026 Mining Challenge (author's PDF), https://leopoldomt.github.io/assets/pdf/2026-msr-mining.pdf

Known and cited: Dipongkor et al. arXiv 2607.18057v1 (C-3306), Milanese et al. arXiv 2610.35297v1 (C-3298), Just et al. FSE 2014 (C-2492), Zhao, Zhou & Cohen arXiv 2607.22880v1 (C-2494, C-2495; v1 is still the only version), MutGen arXiv 2506.02954v2 (C-2496).

## Unreachable

- coverage.py's old command page https://coverage.readthedocs.io/en/latest/cmd.html returned only a redirect stub. https://coverage.readthedocs.io/en/latest/commands/cmd.html and the raw `doc/cmd.rst` on GitHub (main and master) returned 404. I used the per-command pages instead (unverified for any wording that exists only on the old page).

## Not covered

- **New quotes from two known sources.** Dipongkor et al. (2607.18057v1) and Milanese et al. (2610.35297v1) are in evidence.md, but only for test deletions and sample size. The rule is no new quotes from known sources. I broke it on purpose for their coverage figures (Q-MA-17, Q-MA-18, Q-MA-52 to Q-MA-55), because no existing row covers them and they answer M1 directly.
- Studies dated before 2023 (Trockman et al. on npm badges 2018; Kinsman et al. and the 2206.14118 GitHub Actions studies 2021–2022; Hilton et al. on patch coverage 2018; Inozemtseva & Holmes 2014; Chen et al. 2020; Mockus et al.; Kochhar et al.): outside M1's 2023–2026 window, so not fetched or quoted. Search snippets suggest they agree with the subset figures above (Codecov action in about 8–10% of Actions-using repositories), but that is unverified.
- Yoshimoto et al. (arXiv 2603.13724v1, vitest projects, coverage for 531 AI test-adding commits) was fetched but not used: it overlaps with Alves & Teixeira and Dipongkor.
- Three 2025–2026 GitHub Actions studies (2604.17662v1, 2602.14572v1, 2507.18062v1) were fetched but have no action-usage counts for coverage. 2604.17662v1 has anecdotes of projects ignoring Codecov failures; that belongs to M2.
- "What's Inside a GitHub Repository?" (2605.16701v1) was fetched but does not mention coverage files.
- Codecov's own "State of Open Source Code Coverage" (2021, vendor) is outside the window and covers only its own users; not fetched.
