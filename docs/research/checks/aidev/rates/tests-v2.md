Pull requests in the curated subset: 361,296; with commit file details: 359,663.

| Agent | Fires (of PRs with a code change) | Removes a test file | Any weakening signal | Merged PRs: fires | Repositories equally weighted |
| --- | --- | --- | --- | --- | --- |
| Claude_Code | 53,677 / 132,878 (40.4%) | 2,620 / 132,878 (2.0%) | 7,227 / 132,878 (5.4%) | 39,033 / 93,466 (41.8%) | 33.5% (11,478 repositories) |
| Copilot | 27,361 / 63,986 (42.8%) | 811 / 63,986 (1.3%) | 2,309 / 63,986 (3.6%) | 18,386 / 40,788 (45.1%) | 34.3% (7,264 repositories) |
| OpenAI_Codex | 19,850 / 49,309 (40.3%) | 478 / 49,309 (1.0%) | 1,687 / 49,309 (3.4%) | 14,035 / 36,157 (38.8%) | 35.6% (4,595 repositories) |
| Cursor | 3,025 / 10,160 (29.8%) | 146 / 10,160 (1.4%) | 326 / 10,160 (3.2%) | 1,814 / 5,835 (31.1%) | 26.4% (1,122 repositories) |
| Devin | 2,451 / 8,263 (29.7%) | 131 / 8,263 (1.6%) | 330 / 8,263 (4.0%) | 1,368 / 4,577 (29.9%) | 22.6% (378 repositories) |
| Google_Jules | 845 / 2,878 (29.4%) | 73 / 2,878 (2.5%) | 130 / 2,878 (4.5%) | 539 / 1,729 (31.2%) | 29.4% (353 repositories) |
| All | 107,209 / 267,474 (40.1%) | 4,259 / 267,474 (1.6%) | 12,009 / 267,474 (4.5%) | 75,175 / 182,552 (41.2%) | 32.4% (20,168 repositories) |

Signals among the 107,209 firings (a firing can have several):
- test file removed: 4,259 / 107,209 (4.0%)
- skip marker added: 3,205 / 107,209 (3.0%)
- more assertion lines removed than added: 8,023 / 107,209 (7.5%)
- any signal: 12,009 / 107,209 (11.2%)

Why the 107,209 firings count (strongest reason in the pull request):
- a test path: 100,848 / 107,209 (94.1%)
- an ambiguous path with test definitions in the file: 514 / 107,209 (0.5%)
- only changed lines inside a test block of a source file: 5,847 / 107,209 (5.5%)
