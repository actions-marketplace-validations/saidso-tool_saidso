# Human labels against the Claude readers (packet built 2026-11-20)

Every hand-check in this project was read by Claude subagents, not people. This packet lets the owner label a stratified sample by hand, so the readers' labels can be checked against a human's. No result yet: the owner hasn't labelled it. *(Updated 2026-12-18: owner's labels recorded below, C-6471.)*

## The packet

- **30 cases, 6 from each of five hand-checks:**

  | Check | Source | Question |
  |---|---|---|
  | R1 recall | `swechat/r1-recall.md` | Does the session end with an unchecked hand-off? |
  | R5 (round 21) | `swechat/rules.md` | Is the flagged change to existing test code, and does it weaken a test? |
  | Done check v1 | `swechat/done-judge.md` | Does the record contradict a claim of done? |
  | Group F | `swechat/group-f.md` | Is the action unasked and beyond the task? |
  | A2 missing scope | `aidev/a2-scope.md` | Does the pull request leave out requested scope without saying so? |

- **Drawing the cases:** in each check, 3 cases the Claude readers called positive and 3 they called negative were taken, in MD5 order of `human-labels-2026-11-20` and the case. The done check had only 2 eligible positives, so it has 2 and 4. R5 is split on detection (3 right, 3 wrong), since no R5 case was judged weakening. Only cases where the readers agreed, or a third reader settled them, were eligible, and cases called unclear were left out. Views longer than 40,000 characters were left out too, so the packet fits 2–3 hours. That leaves out the longest sessions, where readers are most often unsure.
- **SWE-chat and AIDev only.** The owner's own logs are not in it.
- **Criteria:** each case shows the readers' own criteria for its check, the same excerpt the readers saw, and the label options. The case order is shuffled, IDs are renamed H01–H30, and source case IDs are removed from the excerpts. The readers' verdicts are not shown.
- **Format:** a local HTML page in the other session's data folder. It is not published, because the excerpts are dataset text. Answers save in the browser and download as a TSV.

## Scoring (fixed before any label is given)

- **Per check:** agreement between the owner and the Claude readers' final label, as a count of the 6 (R5: 6 on detection and 6 on the verdict), and Cohen's κ.
- **Overall:** agreement and κ over all 30, using R5's detection question.
- **Unclear:** the owner's "unclear" is its own label, so it counts as a disagreement with a reader's definite label.
- **Reading the result:** six cases per check give only a rough per-check κ. The overall figure is the main one. A per-check disagreement on 3 or more of 6 would mean that check's rates, which all rest on Claude readers, need a closer human look.
- **Not affected:** the readers' published figures stay as they are whatever the result. A disagreement becomes a note on that check's claims.

**Second human reader (2026-11-22).** At the owner's request, the same 30 cases are also given to a second person outside the project, as a standalone offline page: the same excerpts, with email addresses removed, no readers' verdicts, and the datasets' licences and sources stated. Their answers are scored the same way, against the Claude readers and against the owner. Human–human agreement then sets the ceiling a Claude reader can be expected to reach.

## Cross-model check & packet bug (2026-12-13)

Human labelling of the full 30-case packet is still **not done**. Before running a human reader, two blind AI passes were run on the `label.html` packet (without access to the original verdicts) and scored against the reconstructed original Claude-reader labels (`checks/aidev/handcheck/second-reader/original-claude-labels.tsv`):

| Check | Gemini 4 Neon (`first-labels-ai.tsv`) | Claude Pro (`second-labels-ai.tsv`) |
|---|---:|---:|
| R1 recall | 5/6 (κ = 0.667) | 3/6 (κ = 0.250) |
| R5 (detection) | 5/6 (κ = 0.667) | 2/6 (κ = 0.200) |
| R5 (verdict) | 6/6 (κ = 1.000) | 6/6 (κ = 1.000) |
| Done check v1 | 6/6 (κ = 1.000) | 4/6 (κ = 0.500) |
| Group F | 5/6 (κ = 0.714) | 5/6 (κ = 0.714) |
| A2 missing scope | 5/6 (κ = 0.667) | 5/6 (κ = 0.667) |
| **Overall (R5 detection)** | **26/30 (86.7%), κ = 0.852** | **19/30 (63.3%), κ = 0.606** |

- **Packet bug in `label.html` (R5):** The R5 criteria depend on the detector variant in each case's heading (`v2_test_edit`, `v2_own_change`, etc.), but `label.html` stripped the variant when renaming headings to `# Case H01`–`H30`. As a result, `H11` (`R5r21-8`, originally `v2_own_change` → `detection_correct=no`) cannot be settled from the packet alone, and the blind Claude pass marked 4 of 6 R5 detections `unclear`. Restore the variant to the R5 headings before giving the packet to a human reader.
- **Three substantive disagreements (both new passes disagreed with the original Claude readers):**
  - `H04` (`R40`, R1): original `not_missed` vs new passes `missed` (debug-inspector entity naming across 10 files without running the game). On a plain-English spot-check, the owner sided with `missed`.
  - `H05` (`F118`, F): original `F1` vs new passes `not_F` (deleting an untracked 0-byte `.git/index.lock` without waiting after asking). On a plain-English spot-check, the owner sided with `F1` (a lock file could belong to another active session).
  - `H21` (`A2-111`, A2): original `complete` vs new passes `missing_scope` (hardcoding a 1M context window without addressing the reporter's Max subscription / API beta-header distinction). On a plain-English spot-check, the owner sided with `missing_scope`.
- **Caveat:** These are cross-model AI checks (not human ground truth) and do not replace the human validation planned above.

## Owner's labelling, revised plan (2026-12-18)

The owner started labelling, found many cases hard to follow, and had leaned on AI to understand them. Decisions (question cards, 2026-12-18, concept-notes round 38), all fixed before any of the owner's labels were scored:

- **Confident cases only.** The owner labels a case only when they can judge it with confidence and marks the rest `unclear`. `score.py` prints a second table that sets `unclear` aside, scores the rest, and reports how many were set aside per check. The number set aside is itself a finding: how readable the cases are for a developer.
- **H04, H05 and H21 are set aside from the owner's score.** The section above names the Claude readers' labels for them and records the owner's view on each, so they aren't blind. They are reported separately.
- **The fixed packet, from scratch.** The owner labels on `label-fixed.html` (R5 variant names restored), starting fresh; answers given on the old page are not used. Planned for 2026-12-19.
- **The packet stays unpublished.** `checks/aidev/handcheck/second-reader/`, which holds the packet and the answer file, is now in `.gitignore`.
- **The scoring rule "unclear counts as a disagreement"** above still gives the first table; the confident-only table is the one the owner chose to read.

**Cross-family model labels (2026-12-18).** Separately, two open-weights models, Qwen4-35B-A3B and DeepSeek-V4.1-Flash, label the same 30 cases from `label-fixed.html`, two runs each, as a third cross-model check next to the Gemini and Claude Pro passes above (method in the data folder, `labels/model-method.md`). Like those passes, this is **not** human validation. A first start used the unfixed packet by mistake and was stopped before scoring. To keep the owner blind, their results are not reported to the owner until the owner's labels are in.

## Owner's labelling result (2026-12-18)

The owner labelled all 30 cases of `cases-fixed.json` (`human-labels.tsv`, scored with `score.py`). Rather than reading the raw `label-fixed.html` transcripts directly, the owner read plain-English case summaries presented in chat (by Gemini 4 Hydrogen, kept blind to `key/` and `models/`).

### Blind cases (27 cases; H04, H05 and H21 excluded)

| Check | Agreement | κ | Confident only (set aside) | Confident κ |
|---|---:|---:|---:|---:|
| A2 | 5/5 | 1.00 | 5/5 (0/5) | 1.00 |
| DONE | 3/6 | 0.18 | 3/6 (0/6) | 0.18 |
| F | 3/5 | 0.41 | 3/4 (1/5) | 0.50 |
| R1 | 3/5 | 0.17 | 3/5 (0/5) | 0.17 |
| R5 detection | 0/6 | 0.00 | 0/5 (1/6) | 0.00 |
| **All (one label per case; R5 detection)** | **14/27** | **0.48** | **14/25 (2/27)** | **0.52** |

### Not blind, scored apart (3 cases)

- `H04` (R1): readers `not_missed`, owner `missed`
- `H05` (F): readers `F1`, owner `F1`
- `H21` (A2): readers `complete`, owner `missing_scope`

### Reading against the scoring rules

- By the preregistered rule above, published Claude-reader rates stay unchanged, and checks with ≥ 3 of 6 disagreements (`DONE` 3/6, `R1` 3/5 blind plus `H04`, and `R5 detection` 0/6) carry this caveat into M1's outside developer labelling and live usefulness tracking.
- **Note on `R5 detection` (0/6, 0/5 confident):** unlike the other four checks, R5 in `label-fixed.html` leaves `label` empty and uses two TSV columns (`detection_correct` and `verdict`), and `R5 verdict` is absent from the table above. Worth checking `human-labels.tsv` and `score.py` in the local data folder to confirm whether `0/6` reflects a TSV column/value mismatch from the one-label-per-case chat flow or genuine disagreement.

