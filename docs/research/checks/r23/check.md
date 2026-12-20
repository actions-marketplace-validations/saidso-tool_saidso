# r23 check (Gemini report, no share link), 2026-12-17

Report text: `reports/r23/saved.md` (readable copy `reports/r23/report.md`, the same text; 4,991 chars). Angle, as the text gives it: open-weights models a self-hosting user could run as saidso's separate-family judge, how they fail as judges, and a benchmark protocol to pick one. Claim-level detail is in `checks/r23/part-A.md` (47 rows). Evidence rows C-6421 to C-6467.

This replaces a first check written on 2026-12-16 that tested only links and arXiv IDs.

## Provenance

- **Source:** the Gemini app (the owner says Gemini 4 Neon; the first check file said "Argon 4"), pasted on 2026-12-16. **No share link was kept.** The prompt was added to `reports/prompts.md` on 2026-12-17. It asked for verbatim quotes, published accuracy evidence and ~10k-token latency per model; the summary has no quotes and no judge-accuracy evidence for any pick, and most of its latency figures are in no source.
- **Not the full report.** The saved text is a condensed summary: it cites no URLs, only two arXiv IDs (2612.00822, 2611.05662). The other 20 URLs in the list, including a third paper (2606.01629, long-form judge benchmarking), back no sentence in the saved text. The original paste is kept outside the repository with the owner's local working data.
- **Edited on 2026-12-17:** files renamed to `saved/r23.md` and `r23.md`; the out-of-date status note at the top was removed. Nothing else was changed.

## Duplicate check

SHA-256 (whitespace-normalised) `973cd39907bff017…`: no match with any earlier report.

## Links and IDs

- **Links (`links.tsv`, from `check-links`):** 22 cited; 21 returned 200; DataCamp 403 (bot block; it backs no sentence in the saved text).
- **arXiv (`arxiv.tsv`):** 3 IDs, all exist, none in `evidence.md` before.
- **Primary sources r23 didn't cite:** r23's model figures rest on blogs and comparison sites. The four picks' and two screened models' Hugging Face model cards were fetched for this check (`extra-urls.txt`).

## Verdicts (47 claims)

| Exact | Roughly right | Not in source | Contradicted | Unverifiable |
| --- | --- | --- | --- | --- |
| 21 | 5 | 15 | 4 | 2 |

All 37 quotes in `part-A.md` matched mechanically to their saved copies.

## Most important errors

1. **PARSE (2612.00822) misread.** r23 reads it as "open-weight judges: 8.0%–9.5% recall at 1% FPR vs 41.5% for grammar monitoring". In fact 8.0% is the best of five judges, and 9.5% is PARSE's own recall once 121 ambiguous negatives are restored. That restoration erases most of PARSE's advantage. r23's advice to tune group F to a 2–5% FPR is built on this reading.
2. **The cue-bias paper (2611.05662) argues against r23's fix.** The bias is real (Exact), but the paper's conclusion is "not to blind it to context but to calibrate it": cues also correct about 30% of otherwise-wrong verdicts. r23 cites it to recommend stripping the author's claims and saidso's flag reason.
3. **A labelled set that doesn't exist.** The protocol benchmarks on "saidso's labelled 120-PR and 95-session sets". The 95 came from the owner's prompt, not from Gemini. The 120-PR A2 set exists; no 95-session set does. Group F's set is 100 pattern matches plus 50 others (`checks/swechat/group-f.md`).
4. **15 figures are in no source**, including most serving and latency numbers that the acceptance gates depend on: Qwen's 22.8–51.9 s, GLM's 107.24 s, 55 ms and 357 tok/s, and 639.2 GB; DeepSeek's 614 GB floor and Vals 57.9%; Muse-Glimmer's 18.34 GB; every gemma and Mistral figure; Ollama "serialises beyond 2–3 users"; SGLang's ">60% prefix overlap"; and the `glm45` parser flag.
5. **Qwen's default reasoning effort** is `high` per its model card, not `xhigh`.
6. **Muse-Glimmer's AA score "6"** conflicts with Qubrid's 35 for the "high" setting.

## What holds

- **Licences:** all four picks have permissive, OSI-approved licences on their own model cards. Qwen4-35B-A3B and Muse-Glimmer-30B are Apache 2.0; DeepSeek-V4.1-Flash-1017 and GLM-5.3-Flash are MIT.
- **Sizes:** Qwen 35B/3B active, with 20B n-gram and 2B MTP; GLM 320B/18B; DeepSeek 763B on Hugging Face with a 552B backbone and ~510 GB of weights.
- **Third-party speed and score figures:** Muse 0.79 s TTFT and 108.9 tok/s; DeepSeek 45.63 s vs 1.38 s to first answer token, AA 33 and 36% non-hallucination; Muse 28.4% AgentDojo attack success.

## Flags

- **Resting on vendor or marketing pages:** almost every model figure comes from blogs and comparison sites (Eden AI, Mindstudio, Vora, Regolo, Akash, Fastino, Apxml, Emergent, Qubrid), not from the model cards or measured runs. Speeds are hosted-API measurements, not a user's own hardware.
- **No judge accuracy for any pick** on saidso's failure types. r23 says so itself, and its whole lineup is ranked by general coding indexes.

## Design proposals in the report (not adopted)

The lineup, the 2–5% FPR target, the two-arm protocol, the acceptance gates (P95 ≤ 30 s, ≥ 99% valid JSON, recall ≥ 80% at FPR ≤ 15%, and so on) and the go/no-go rule are Gemini's proposals, not decisions. The owner decides them. Before using any of them, note that the FPR target rests on error 1, the cue-stripping rule on error 2, and the session set on error 3.

## What is new for saidso

- **New primary sources:** 2611.05662 (confirmation bias in tool-using judges), 2612.00822 (PARSE grammar monitoring vs open-weight judges on AgentDojo), 2606.01629 (long-form judge benchmark, URL list only), and four model cards.
- **Useful and checked:** judge verdicts can be flipped by a single false cue even when the judge has tools and ground truth. Five open-weight judges caught at most 8.0% of AgentDojo hijacks at a 1% FPR. Both bear on the separate-family judge, which `evidence-gaps.md` rows 9–10 already list as own measurement.
- **Measured since (2026-12-17, C-6468):** all four of r23's picks were run on the 120-PR A2 set through a hosted provider (`../aidev/a2-scope.md`). Qwen4-35B-A3B (r23's Tier A primary) matched Claude Sonnet; DeepSeek-V4.1-Flash (Tier B primary) had the highest recall but many false alarms; GLM-5.3-Flash (Tier B backup) was precise but missed a third or more; Muse-Glimmer-30B (Tier A backup) flagged too much. r23's latency figures for full reasoning don't apply: at `low` reasoning the hosted medians were 2–5 s. On group F's risky-action set (C-6469) Qwen4 found 1 of 9 and DeepSeek 5–6 of 9, so r23's Tier A primary is not a good judge for both of its tasks.

## Stop signals

- **Nothing new / vendor claims:** the model comparison rests mostly on marketing and comparison pages. Judge accuracy on saidso's failure types can only come from running the candidates on the labelled sets (rows 9–10), not from desk research.

Claude's recommendation, for the owner to decide: no further desk run on judge models. If a self-hosted judge is wanted for M3, measure one or two candidates on the existing 120-PR set, the same way Qwen3 8B was measured (C-4547).

## Open (needs the owner)

- The full report text or a share link, if still available.
