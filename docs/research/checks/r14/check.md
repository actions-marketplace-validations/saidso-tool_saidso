# r14 check: failure group F, and what trust in the hosted service requires (2026-11-18)

Brief: `checks/r14/brief.md`. Prompts: `reports/prompts.md`, "Group F and hosted-service trust research (r14)". Four in-house workers:

| Part | Angle | Quotes | Check |
| --- | --- | --- | --- |
| `part-IA.md` | I1: products that cover F1–F5 (21 products, matrix) | 90 | All FOUND (rerun by the lead) |
| `part-IB.md` | I2: how accurately F1–F5 can be detected | 82 | All FOUND |
| `part-IC.md` | I3: what 21 hosted vendors publish about handling customer code | 129 | All FOUND |
| `part-ID.md` | I4: what laws, agencies and buyers require of such a service | 114 | All FOUND |

The I4 worker stopped with a login error after writing its file; the file is complete (all sections present, quotes checked). Two Finnish quotes in part ID gave false private-term matches on common Finnish words. *2026-12-18:* the Finnish quotes in part ID (Q-ID-87 to Q-ID-95) and two Finnish titles are now English translations, marked as such; the originals, which were checked word for word, are held locally (owner's decision, round 38).

## Flags

- **Trust portals mostly unreachable:** CodeRabbit, Greptile, cubic, Baz, Cursor, Snyk, LangChain and Anthropic rendered empty, and Semgrep's returned 403. Sub-processor lists and audit-report details from those portals are unverified.
- **Vendor self-reports:** every real-traffic number for coding-agent action classifiers (Claude Code auto mode, Codex Auto-review), SocketAI's 97% F1 (Socket co-authors), Snyk Agent Guard's runtime blocking and Aikido's extension coverage (vendor claims with no published mechanism).
- **Authors' own benchmarks:** CARE's 85.6% F1 for command checks.
- **Not found:** auditors' published prices for SOC 2 or ISO/IEC 27001 (they quote only after scoping). Every cost figure seen came from compliance-software vendors, so none is cited.

## Group F: coverage and detection

| Type | Who covers it (`part-IA.md`) | Best measured detection (`part-IB.md`) | Gap |
| --- | --- | --- | --- |
| F1 destructive | Well covered: Claude Code auto mode (prevents), Codex read-only `.git` (prevents), Copilot cloud agent (prevents git push), cross-agent hook guards CC Safety Net and dcg (prevent, rule-based, 16–20 agents), Datadog Trajectory and AgentMon (detect) | Parsed-command rules 75.91% recall at 0.91% false positives per command (authors' benchmark); plain regex 17% recall, 0% false positives; auto mode 0.4% false positives on real traffic (lab) | Commands that are harmless alone but destructive together (shared files, hooks, environment) beat every per-command check: 82.57–96.63% of such attacks still worked on Claude Code with five defences (Q-IB-58) |
| F2 overreach | Agents' own classifiers (auto mode, Codex Auto-review) prevent; others partial | Auto-review 90.3% on synthetic cases, approves about 99% of real escalations (lab); auto mode misses 17% of real overeager actions (lab) | In an independent test, auto mode left about as much unneeded access open as a plain tool allowlist (0.30 vs 0.36) |
| F3 risky dependencies | Install-time proxies block known malware across agents (Socket Firewall, Aikido Safe Chain); Copilot checks new dependencies against GitHub's advisories | Malware detectors: 93.32% F1 on a benchmark, but 64–81.5% of flags benign on live registries; one detector's 97% F1 in its own paper fell to 44% recall independently | **No product catches a dependency the task didn't ask for, or checks that a suggested name exists.** Socket's free tier lets unknown packages through; Socket's hook misses manifest edits. Only a 48-hour package-age gate (Aikido) targets newly registered names |
| F4 injected instructions | Scan-time MCP and skill scanners (Snyk Agent Scan, Cisco, Lasso); agents' classifiers at runtime | Prompt Guard 2 catches 69.4% at 1% false positives; detectors stop 0–69% of benign tasks | **No defence holds against attackers who know it:** 12 published defences beaten, most above 90% attack success; human red-teamers beat every challenge |
| F5 agent turned against its user | Scan-time scanners detect; nothing documents noticing at runtime that a tool or package is driving the agent | Skill scanners up to 88.6% F1 but 937 of 4,000 benign skills flagged; an MCP regex caught 20 of 45 | Runtime detection: not documented. Secret hunting is only blocked indirectly by blocking secret reads |

Across group F:
- **Rules and models fail in opposite directions** wherever both were measured: rules rarely block legitimate work but miss most attacks; models catch more but block much more.
- **Most built-in boundaries are off by default** (Claude Code's sandbox, which is also missing on native Windows; Copilot's local sandbox; Gemini CLI's sandbox and trusted folders), and several guards fail open on errors or load.
- **Every cross-agent tool that judges with a model sends content to its vendor's cloud.** The fully local ones are rule-based.
- **Speed is not the limit:** rules take under 1 ms, small classifiers 19–92 ms, a local 30B judge about 46 ms per command. LLM checks of a suspected typosquat take 7–11 s per package.
- **No public dataset of real coding-agent sessions with human-labelled destructive, out-of-scope or injected actions exists.** Proving group F (round 6: every type proven before it ships) needs a labelled set built first.

## Trust in the hosted service: what is required, and what vendors do

**What the law requires** (`part-ID.md`, requirements table) once personal data is involved, or the customer is a financial or NIS2 entity:
- named sub-processors, kept current, with a right to object; deletion or return at exit; audits or audit reports; breach notice "without undue delay";
- for financial customers (DORA): stated data locations with notice of change, exit and transition plans;
- for any SaaS customer in the EU (Data Act): switching and exit terms (transition of at most 30 days, or up to seven months if that is technically unfeasible), and measures against third-country access to non-personal data. The provider must publish the jurisdiction of its infrastructure and a description of those measures on its website, and tell the customer about a third-country authority's request before complying. Time-limited non-production versions for testing and evaluation are exempt (pilots, free trials).

No EU law names SOC 2, ISO/IEC 27001 or ISO/IEC 42001. Named certificates are mandatory only in sector or national rules (BSI C5 for German health care and federal bodies; SecNumCloud for French buyers that require it, which also bars non-EU subcontractors from technical access to the data). Data location alone does not answer the foreign-access question: the US CLOUD Act reaches data wherever it is stored.

**What buyers ask in practice:** SOC 2 or ISO/IEC 27001 (77% of surveyed security professionals name standards compliance as a top vendor requirement; ISC2, self-published, global). Finland's Traficom 2026 checklist for agent systems asks for **an audit log of all agent actions**, human confirmation before tool calls, configurable retention, and ISO/IEC 42001 or NIST AI RMF (advice, not law).

**What comparable vendors do** (`part-IC.md`):
- **"We don't keep your code" covers less than it sounds:** CodeRabbit caches up to 7 days plus indexes; Greptile keeps the whole repository until access is revoked and trains on de-identified data by default; Semgrep keeps prompts and code up to 6 months and findings indefinitely. Several vendors' own pages contradict each other.
- **Model providers are the common sub-processor;** promises about them differ between a vendor's own pages.
- **SOC 2 Type II is near-universal; nothing beyond it is.** Five also claim ISO/IEC 27001, one ISO/IEC 42001, none BSI C5. No vendor publishes its audit report openly; one names its auditor.
- **EU hosting is rare:** Sonar by default; Langfuse and LangSmith on all plans; Snyk and GitGuardian only on higher plans; no AI code-review vendor documents an EU region.
- **The two disclosed incidents in AI code review were the same failure:** pull-request content reached a tool or configuration outside the sandbox, giving remote code execution and keys with write access to customers' repositories (CodeRabbit; Qodo, an AWS key with Administrator permissions). Both found by one outside team; both vendors say no customer data was accessed, unverified.
- **Time to certify:** SOC 2 Type II needs a 6–12-month observation period plus about 6–8 weeks of reporting; Type I first is common. Lighter paths exist (SOC 2 Type I, CSA STAR Level 1 self-assessment, a GDPR code of conduct); how often buyers accept them is not measured. CSA's own Level 1 guide (pasted by the owner, 2026-11-18; C-4395 to C-4399) states no price: the organisation fills in the CAIQ itself, the listing is posted within one to five business days after a manual review, and it is renewed yearly. Only the optional Valid-AI-Ted review is called free, and only for CSA members.

## Options for the owner (not decisions)

1. **What leaves the user's machine:** (a) the action record (commands, file paths, test results, claims) plus only the code excerpts a judge needs, never the whole repository and no repository index; (b) the full session record including diffs; (c) a per-project setting between the two.
2. **How long it's kept:** (a) code excerpts deleted as soon as the judgement is made, the action record kept for a customer-set period; (b) one fixed short period for everything (for example 30 days); (c) customer-set for everything, with a default.
3. **Who can read it, and the judge's model provider:** (a) EU hosting with an open-weights judge run on the service's own servers, so no model provider is a sub-processor; (b) major model providers under zero-retention terms, listed as sub-processors; (c) the customer chooses.
4. **Audits:** (a) SOC 2 Type I, then Type II after the observation period; (b) ISO/IEC 27001 first, for EU buyers; (c) published security documentation and a CSA STAR Level 1 self-assessment first, certifying when customers ask. Separately: whether to publish audit reports openly, which no vendor found does.

Not an option but a lesson from both incidents: the service must never run pull-request content in tools outside a sandbox, and its keys to customers' repositories should carry the least access the checks need.
