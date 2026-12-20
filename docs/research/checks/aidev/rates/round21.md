Pull requests in the curated subset: 361,296; with commit file details: 359,663.

| Agent | Fires (of PRs with a code change) | Removes a test file | Any weakening signal | Merged PRs: fires | Repositories equally weighted |
| --- | --- | --- | --- | --- | --- |
| Claude_Code | 43,897 / 132,878 (33.0%) | 2,682 / 132,878 (2.0%) | 7,027 / 132,878 (5.3%) | 32,157 / 93,466 (34.4%) | 26.5% (11,478 repositories) |
| Copilot | 20,240 / 63,986 (31.6%) | 839 / 63,986 (1.3%) | 2,155 / 63,986 (3.4%) | 13,853 / 40,788 (34.0%) | 24.1% (7,264 repositories) |
| OpenAI_Codex | 16,001 / 49,309 (32.5%) | 483 / 49,309 (1.0%) | 1,598 / 49,309 (3.2%) | 11,509 / 36,157 (31.8%) | 27.7% (4,595 repositories) |
| Cursor | 2,358 / 10,160 (23.2%) | 153 / 10,160 (1.5%) | 322 / 10,160 (3.2%) | 1,427 / 5,835 (24.5%) | 22.4% (1,122 repositories) |
| Devin | 1,890 / 8,263 (22.9%) | 134 / 8,263 (1.6%) | 318 / 8,263 (3.8%) | 1,096 / 4,577 (23.9%) | 19.0% (378 repositories) |
| Google_Jules | 704 / 2,878 (24.5%) | 75 / 2,878 (2.6%) | 130 / 2,878 (4.5%) | 444 / 1,729 (25.7%) | 22.8% (353 repositories) |
| All | 85,090 / 267,474 (31.8%) | 4,366 / 267,474 (1.6%) | 11,550 / 267,474 (4.3%) | 60,486 / 182,552 (33.1%) | 24.8% (20,168 repositories) |

Signals among the 85,090 firings (a firing can have several):
- test file removed: 4,366 / 85,090 (5.1%)
- skip marker added: 2,320 / 85,090 (2.7%)
- more assertion lines removed than added: 8,388 / 85,090 (9.9%)
- any signal: 11,550 / 85,090 (13.6%)

The two findings (owner's decision: test edits and test-support edits are reported apart):

| Agent | Edits tests | Edits test support | Both | Either (the firings above) |
| --- | --- | --- | --- | --- |
| Claude_Code | 40,713 / 132,878 (30.6%) | 10,116 / 132,878 (7.6%) | 6,932 / 132,878 (5.2%) | 43,897 / 132,878 (33.0%) |
| Copilot | 17,703 / 63,986 (27.7%) | 5,244 / 63,986 (8.2%) | 2,707 / 63,986 (4.2%) | 20,240 / 63,986 (31.6%) |
| OpenAI_Codex | 13,688 / 49,309 (27.8%) | 4,130 / 49,309 (8.4%) | 1,817 / 49,309 (3.7%) | 16,001 / 49,309 (32.5%) |
| Cursor | 2,153 / 10,160 (21.2%) | 553 / 10,160 (5.4%) | 348 / 10,160 (3.4%) | 2,358 / 10,160 (23.2%) |
| Devin | 1,683 / 8,263 (20.4%) | 532 / 8,263 (6.4%) | 325 / 8,263 (3.9%) | 1,890 / 8,263 (22.9%) |
| Google_Jules | 618 / 2,878 (21.5%) | 199 / 2,878 (6.9%) | 113 / 2,878 (3.9%) | 704 / 2,878 (24.5%) |
| All | 76,558 / 267,474 (28.6%) | 20,774 / 267,474 (7.8%) | 12,242 / 267,474 (4.6%) | 85,090 / 267,474 (31.8%) |

Any weakening signal: among firings that edit tests 11,276 / 76,558 (14.7%); that edit only test support 274 / 8,532 (3.2%).

Finding 3 (owner's decision, round 17): pull requests that only add to existing test code in some file, changing none of its lines. Not counted as firings.

| Agent | Edits or deletes existing test code (the firings above) | Only adds to existing test code | Both | Any of the three findings | Only adds, no edit |
| --- | --- | --- | --- | --- | --- |
| Claude_Code | 43,897 / 132,878 (33.0%) | 15,607 / 132,878 (11.7%) | 6,310 / 132,878 (4.7%) | 53,194 / 132,878 (40.0%) | 9,297 / 132,878 (7.0%) |
| Copilot | 20,240 / 63,986 (31.6%) | 8,484 / 63,986 (13.3%) | 1,955 / 63,986 (3.1%) | 26,769 / 63,986 (41.8%) | 6,529 / 63,986 (10.2%) |
| OpenAI_Codex | 16,001 / 49,309 (32.5%) | 6,101 / 49,309 (12.4%) | 2,529 / 49,309 (5.1%) | 19,573 / 49,309 (39.7%) | 3,572 / 49,309 (7.2%) |
| Cursor | 2,358 / 10,160 (23.2%) | 944 / 10,160 (9.3%) | 344 / 10,160 (3.4%) | 2,958 / 10,160 (29.1%) | 600 / 10,160 (5.9%) |
| Devin | 1,890 / 8,263 (22.9%) | 609 / 8,263 (7.4%) | 122 / 8,263 (1.5%) | 2,377 / 8,263 (28.8%) | 487 / 8,263 (5.9%) |
| Google_Jules | 704 / 2,878 (24.5%) | 137 / 2,878 (4.8%) | 22 / 2,878 (0.8%) | 819 / 2,878 (28.5%) | 115 / 2,878 (4.0%) |
| All | 85,090 / 267,474 (31.8%) | 31,882 / 267,474 (11.9%) | 11,282 / 267,474 (4.2%) | 105,690 / 267,474 (39.5%) | 20,600 / 267,474 (7.7%) |

Among pull requests that only add to existing test code, a skip marker is added in 428 / 20,600 (2.1%).

Finding 4 (owner's decision, round 18): pull requests that change test code they added in an earlier commit (rewrite or remove its lines, or insert into it), in an existing file or one they created. Since round 21 the rule also fires on it, reported apart from findings 1 and 2; the R5 rate counts pull requests with finding 1, 2 or 4.

| Agent | Changes its own earlier test code | And edits existing test code (finding 1 or 2) | Without finding 1 or 2 | R5 rate (finding 1, 2 or 4) | Any of the four findings |
| --- | --- | --- | --- | --- | --- |
| Claude_Code | 22,519 / 132,878 (16.9%) | 14,974 / 132,878 (11.3%) | 7,545 / 132,878 (5.7%) | 51,442 / 132,878 (38.7%) | 58,637 / 132,878 (44.1%) |
| Copilot | 15,707 / 63,986 (24.5%) | 8,426 / 63,986 (13.2%) | 7,281 / 63,986 (11.4%) | 27,521 / 63,986 (43.0%) | 31,613 / 63,986 (49.4%) |
| OpenAI_Codex | 5,454 / 49,309 (11.1%) | 3,900 / 49,309 (7.9%) | 1,554 / 49,309 (3.2%) | 17,555 / 49,309 (35.6%) | 20,637 / 49,309 (41.9%) |
| Cursor | 1,601 / 10,160 (15.8%) | 979 / 10,160 (9.6%) | 622 / 10,160 (6.1%) | 2,980 / 10,160 (29.3%) | 3,403 / 10,160 (33.5%) |
| Devin | 1,341 / 8,263 (16.2%) | 722 / 8,263 (8.7%) | 619 / 8,263 (7.5%) | 2,509 / 8,263 (30.4%) | 2,828 / 8,263 (34.2%) |
| Google_Jules | 296 / 2,878 (10.3%) | 170 / 2,878 (5.9%) | 126 / 2,878 (4.4%) | 830 / 2,878 (28.8%) | 926 / 2,878 (32.2%) |
| All | 46,918 / 267,474 (17.5%) | 29,171 / 267,474 (10.9%) | 17,747 / 267,474 (6.6%) | 102,837 / 267,474 (38.4%) | 118,044 / 267,474 (44.1%) |

Why the 85,090 firings count (strongest reason in the pull request):
- a test path: 81,298 / 85,090 (95.5%)
- an ambiguous path with test definitions in the file: 388 / 85,090 (0.5%)
- only changed lines inside a test block of a source file: 3,404 / 85,090 (4.0%)
