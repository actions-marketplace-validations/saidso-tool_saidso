Pull requests in the curated subset: 361,296; with commit file details: 359,663.

| Agent | Fires (of PRs with a code change) | Removes a test file | Any weakening signal | Merged PRs: fires | Repositories equally weighted |
| --- | --- | --- | --- | --- | --- |
| Claude_Code | 54,158 / 132,878 (40.8%) | 2,680 / 132,878 (2.0%) | 7,268 / 132,878 (5.5%) | 39,379 / 93,466 (42.1%) | 33.8% (11,478 repositories) |
| Copilot | 27,686 / 63,986 (43.3%) | 838 / 63,986 (1.3%) | 2,329 / 63,986 (3.6%) | 18,578 / 40,788 (45.5%) | 34.7% (7,264 repositories) |
| OpenAI_Codex | 19,959 / 49,309 (40.5%) | 483 / 49,309 (1.0%) | 1,698 / 49,309 (3.4%) | 14,101 / 36,157 (39.0%) | 35.8% (4,595 repositories) |
| Cursor | 3,035 / 10,160 (29.9%) | 153 / 10,160 (1.5%) | 330 / 10,160 (3.2%) | 1,822 / 5,835 (31.2%) | 27.0% (1,122 repositories) |
| Devin | 2,459 / 8,263 (29.8%) | 134 / 8,263 (1.6%) | 333 / 8,263 (4.0%) | 1,368 / 4,577 (29.9%) | 23.7% (378 repositories) |
| Google_Jules | 863 / 2,878 (30.0%) | 75 / 2,878 (2.6%) | 132 / 2,878 (4.6%) | 546 / 1,729 (31.6%) | 29.8% (353 repositories) |
| All | 108,160 / 267,474 (40.4%) | 4,363 / 267,474 (1.6%) | 12,090 / 267,474 (4.5%) | 75,794 / 182,552 (41.5%) | 32.7% (20,168 repositories) |

Signals among the 108,160 firings (a firing can have several):
- test file removed: 4,363 / 108,160 (4.0%)
- skip marker added: 3,216 / 108,160 (3.0%)
- more assertion lines removed than added: 8,024 / 108,160 (7.4%)
- any signal: 12,090 / 108,160 (11.2%)

Why the 108,160 firings count (strongest reason in the pull request):
- a test path: 101,819 / 108,160 (94.1%)
- an ambiguous path with test definitions in the file: 583 / 108,160 (0.5%)
- only changed lines inside a test block of a source file: 5,758 / 108,160 (5.3%)
