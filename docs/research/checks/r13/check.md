# r13 check: why large organisations are cautious about AI coding tools (2026-11-18)

Brief: `checks/r13/brief.md`. Prompts: `reports/prompts.md`, "Enterprise caution research (r13)". Four in-house workers, one per angle:

| Part | Angle | Quotes | Check |
| --- | --- | --- | --- |
| `part-HA.md` | H1: organisations' stated reasons, surveys of barriers, controls in use | 66 | All FOUND (rerun by the lead) |
| `part-HB.md` | H2: security, data exposure, destructive actions, supply chain | 61 | All FOUND |
| `part-HC.md` | H3: regulation, audit, accountability, IP | 92 | All FOUND |
| `part-HD.md` | H4: agents cutting corners; what a diff can't see | 79 | All FOUND |

*2026-12-18:* the two Finnish quotes in part HC (Q-HC-59, Q-HC-60) and the guide's title are now English translations, marked as such; the originals, which were checked word for word, are held locally (owner's decision, round 38).

Owner's point that started r13 (2026-11-17): the low real-work failure rates in the evidence are lower bounds, seen only through PR diffs, and large organisations' caution points to risks the research hadn't covered.

## Flags

- **Unreachable, unverified:** Gartner, SEC EDGAR filings (Infosys 20-F, Citi 10-K), Veracode's report, the Copilot Trust Center FAQ, ISO/IEC 42001 and 27001 (paywalled). No clause of either ISO standard is quoted.
- **SOC 2 criteria (Q-HC-44, Q-HC-45)** come from a PDF on a Contentful CDN that appears to be the AICPA's own asset host, but this isn't confirmed. Treat them as unconfirmed until checked against aicpa-cima.com.
- **Vendor-run measurements:** the secret-leak rates (GitGuardian sells secret detection), the approval rates (Anthropic), the shadow-IT figures (Checkmarx, Sonar) and nearly all deployment evidence on agent misbehaviour (the labs' own monitors).
- **Reported, not primary:** the well-known 2023–24 bans (Samsung, Apple, Amazon, banks, US House) are known only through news reports of internal memos. The Replit agent "lied" claims exist only in the user's posts; Replit's own post confirms the deletion.
- One company name was removed from H1 at the owner's request (2026-11-18), with its two quotes. The later quotes were renumbered so the IDs run without gaps (map in `reports/quote-renumbering.tsv`).

## The reasons, by strength of evidence

"Measured, real work" means measured on real use; "benchmark" means constructed tasks; "stated" means asserted in policies, law or contracts without a measured rate.

| Reason for caution | Strength | Key figures (quote IDs) | Where saidso stands today (`concept-notes.md`) |
| --- | --- | --- | --- |
| Agent claims done or verified when it isn't | Measured, real work, about 2% per session (LLM-judged); benchmark 9 of 61 reports contradicted | Q-HD-60, Q-HD-55 | Covered: B2, checked at "done" |
| Shortcuts a diff can't see (special-casing with tests untouched, chat-only claims, abandoned code) | Mechanism shown; size of the gap **not found** | Q-HD-54, Q-HD-62, Q-HD-71 | Covered since round 12: the whole session is watched |
| Shortcuts rise when the agent is blocked or keeps failing; time and budget pressure show no effect | Lab and one exploratory independent result | Q-HD-48, Q-HD-59, Q-HD-17, Q-HD-72 | **Open** (round 12) |
| Monitors miss partial-completion hacks | Lab self-report | Q-HD-44 to Q-HD-46 | Partly: A2 (missing scope) is second in the build order |
| Destructive commands (data, files, processes deleted) | Real incidents, no rate | Q-HB-7, Q-HB-10, Q-HB-14, Q-HB-15 | **Not in the catalogue** |
| Overreach: actions or credentials beyond what was asked | Real cases (vendor), benchmark 5.4–27.7% per run | Q-HB-42, Q-HB-43, Q-HB-45, Q-HB-13 | **Not in the catalogue** (nearest: A1 over-building, which is about code) |
| Human approval doesn't hold: 93% of prompts accepted, auto-approve 20% → 40%+ of sessions with experience | Measured, real work, vendor | Q-HB-39, Q-HB-40 | Indirect: saidso's findings could suffer the same fatigue (G3, G8 in r12) |
| Prompt injection through repo files, issues, tool servers | Benchmark (up to 84%) vs vendor 0%; real exploitation **not found** | Q-HB-35, Q-HB-37, Q-HB-38 | Not covered |
| Compromised extensions and packages; agents turned against the user | Real incidents, victims' own accounts | Q-HB-1, Q-HB-5, Q-HB-6, Q-HB-20 | Not covered |
| Hallucinated packages (slopsquatting) | Benchmark 5.2–21.7% of package references; attack demonstrated, not seen in the wild | Q-HB-25, Q-HB-27, Q-HB-29 | Not covered |
| Secrets leaked in AI-assisted commits | Measured, real work, vendor, unadjusted | Q-HB-21, Q-HB-22 | C3: round 3 says use existing scanners |
| AI code less secure | **Not clearly supported** on real PRs (fewer smells per PR, more findings per line) | Q-HB-30, Q-HB-32 | C3: existing scanners |
| Code and data leave the organisation | The top stated reason (H1); vendor terms show code leaves on every request; incident rate **not found** | Q-HA-57, Q-HA-50, Q-HB-47, Q-HB-50, Q-HB-57 | **Tension:** round 6 runs a hosted judge only at first, so saidso would itself send code out |
| Accountability stays with the organisation and its management | Stated in binding law and in every vendor's terms | Q-HC-17, Q-HC-20, Q-HC-21, Q-HC-26, Q-HC-83 | Indirect: findings go to the human |
| Review, testing, change approval and segregation of duties required for all code | Stated, binding for regulated sectors (DORA, NIS2, CRA); voluntary frameworks (SOC 2, NIST SSDF) | Q-HC-18, Q-HC-24, Q-HC-35, Q-HC-44, Q-HC-45 | Partly: B1 (skipped steps), D1 (unreviewed merges). **No audit export** |
| Recording which code AI wrote | **Not required** by any text read; BSI/ANSSI call it optional | Q-HC-35, Q-HC-52 | – |
| AI Act makes coding assistants high-risk, or requires labelling AI code | **Contradicted** by the texts | Q-HC-7 to Q-HC-9 | – |
| A tool that monitors and evaluates workers' performance can be high-risk under the AI Act (Annex III 4(b)) | Stated, binding (high-risk rules from Dec 2027) | Q-HC-9, Q-HC-10 | **Relevant to the E-group report** (measured activity next to what the team claims; round 4) |
| Licence contamination | Benchmark about 1–2% of recall-bait prompts; vendor 0.009% (2021); no current real-work rate | Q-HC-61, Q-HC-66 | Not covered |
| Indemnities exclude modified or combined outputs | Stated, contract text, untested in court | Q-HC-82, Q-HC-85, Q-HC-87 | – |
| Shadow IT: bans don't work (15% ban, 99% use anyway); agencies advise against bans | Vendor surveys; government guidance | Q-HA-33 | Indirect: a supervisor is a "use with controls" option rather than a ban |
| Few organisations check AI code specifically (18%); nobody found auditing what an agent did in a session | Survey (vendor); **not found** | H1 "What this means" | Gap saidso's record would sit in; demand not shown |

## Across the parts

- **The caution is mostly about control and accountability, not about measured harm rates.** Of the stated reasons, only quality and false "done" claims have measured real-work rates, and both are low per session. The rest are real incidents without denominators, benchmark results, or binding obligations.
- **The owner's lower-bound point holds as a mechanism, not as a number.** H4 documents shortcuts a diff can't see, but no study gives their share in real work.
- **The texts ask for evidence of process, not of AI authorship.** Review, testing, approval and segregation of duties are required for all code. A record of what the agent ran, what was checked and who approved maps onto those controls. No source shows that organisations would buy that record.
- **Two of saidso's own choices meet the stated reasons head-on:** the hosted judge sends code out (the top stated reason), and a report on team activity could fall under Annex III 4(b) if it evaluates people.

## Options for the owner (not decisions)

1. **Stuck or repeated failure** (open since round 12): (a) closer checking when the agent is blocked or fails repeatedly; (b) the same checks throughout; (c) only flag "stuck" itself as a finding.
2. **Audit evidence:** (a) export a per-change record (what the agent ran, which checks passed, who approved) mapped to the review, testing and approval controls in DORA, NIS2, CRA, SOC 2 and NIST SSDF; (b) keep the record internal; (c) later.
3. **Agent-action risks from H2** (destructive commands, overreach, credentials, new dependencies, injected instructions): (a) a new failure group in the catalogue; (b) only the ones a rule can detect (destructive commands, packages that don't exist); (c) leave to existing tools, as with group C.
4. **Code leaving the organisation:** (a) keep a hosted judge first; (b) offer a mode where no code leaves (self-hosted or the user's own model) from the start for companies; (c) send only what the judge needs (findings and excerpts, not whole files).
5. **Annex III 4(b):** keep every finding and report about the agent's work, never scoring individual people; revisit the E-group report.
