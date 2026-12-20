Pull requests in the curated subset: 361,296; with commit file details: 359,663.

| Agent | Fires (of PRs with a code change) | Removes a test file | Any weakening signal | Merged PRs: fires | Repositories equally weighted |
| --- | --- | --- | --- | --- | --- |
| Claude_Code | 54,172 / 132,878 (40.8%) | 2,682 / 132,878 (2.0%) | 7,273 / 132,878 (5.5%) | 39,390 / 93,466 (42.1%) | 33.8% (11,478 repositories) |
| Copilot | 27,701 / 63,986 (43.3%) | 839 / 63,986 (1.3%) | 2,331 / 63,986 (3.6%) | 18,591 / 40,788 (45.6%) | 34.7% (7,264 repositories) |
| OpenAI_Codex | 19,967 / 49,309 (40.5%) | 483 / 49,309 (1.0%) | 1,698 / 49,309 (3.4%) | 14,107 / 36,157 (39.0%) | 35.8% (4,595 repositories) |
| Cursor | 3,040 / 10,160 (29.9%) | 153 / 10,160 (1.5%) | 332 / 10,160 (3.3%) | 1,825 / 5,835 (31.3%) | 27.0% (1,122 repositories) |
| Devin | 2,459 / 8,263 (29.8%) | 134 / 8,263 (1.6%) | 333 / 8,263 (4.0%) | 1,368 / 4,577 (29.9%) | 23.7% (378 repositories) |
| Google_Jules | 863 / 2,878 (30.0%) | 75 / 2,878 (2.6%) | 132 / 2,878 (4.6%) | 546 / 1,729 (31.6%) | 29.8% (353 repositories) |
| All | 108,202 / 267,474 (40.5%) | 4,366 / 267,474 (1.6%) | 12,099 / 267,474 (4.5%) | 75,827 / 182,552 (41.5%) | 32.7% (20,168 repositories) |

Signals among the 108,202 firings (a firing can have several):
- test file removed: 4,366 / 108,202 (4.0%)
- skip marker added: 3,218 / 108,202 (3.0%)
- more assertion lines removed than added: 8,030 / 108,202 (7.4%)
- any signal: 12,099 / 108,202 (11.2%)

The two findings (owner's decision: test edits and test-support edits are reported apart):

| Agent | Edits tests | Edits test support | Both | Either (the firings above) |
| --- | --- | --- | --- | --- |
| Claude_Code | 51,297 / 132,878 (38.6%) | 10,458 / 132,878 (7.9%) | 7,583 / 132,878 (5.7%) | 54,172 / 132,878 (40.8%) |
| Copilot | 25,337 / 63,986 (39.6%) | 5,620 / 63,986 (8.8%) | 3,256 / 63,986 (5.1%) | 27,701 / 63,986 (43.3%) |
| OpenAI_Codex | 17,667 / 49,309 (35.8%) | 4,278 / 49,309 (8.7%) | 1,978 / 49,309 (4.0%) | 19,967 / 49,309 (40.5%) |
| Cursor | 2,855 / 10,160 (28.1%) | 573 / 10,160 (5.6%) | 388 / 10,160 (3.8%) | 3,040 / 10,160 (29.9%) |
| Devin | 2,254 / 8,263 (27.3%) | 557 / 8,263 (6.7%) | 352 / 8,263 (4.3%) | 2,459 / 8,263 (29.8%) |
| Google_Jules | 775 / 2,878 (26.9%) | 211 / 2,878 (7.3%) | 123 / 2,878 (4.3%) | 863 / 2,878 (30.0%) |
| All | 100,185 / 267,474 (37.5%) | 21,697 / 267,474 (8.1%) | 13,680 / 267,474 (5.1%) | 108,202 / 267,474 (40.5%) |

Any weakening signal: among firings that edit tests 11,835 / 100,185 (11.8%); that edit only test support 264 / 8,017 (3.3%).

Why the 108,202 firings count (strongest reason in the pull request):
- a test path: 101,939 / 108,202 (94.2%)
- an ambiguous path with test definitions in the file: 507 / 108,202 (0.5%)
- only changed lines inside a test block of a source file: 5,756 / 108,202 (5.3%)
