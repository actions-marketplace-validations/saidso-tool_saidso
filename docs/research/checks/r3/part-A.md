# r3 check, part A: lines 1–1125 (opening summary and study registry)

Checked 2026-11-16 against the local copies in `sources/`, the arXiv abs pages (submission histories fetched for all 31 arXiv IDs), arXiv 2305.01210v1/v3 for EvalPlus, and a Wayback copy of the OpenReview forum page for OGWkr7gXka. None of these r3 studies appear in evidence.md (C-001 to C-306 cover other topics), so every claim here is new.

**OGWkr7gXka identified.** `openreview.net/pdf?id=OGWkr7gXka` is **"SWE-bench Goes Live!"** (Zhang et al., Microsoft), the NeurIPS 2025 Datasets and Benchmarks Track camera-ready version (OpenReview online date 2025/10/30). It is **not UTBoost**. Source: Wayback snapshot of `openreview.net/forum?id=OGWkr7gXka` (20260606), citation_title "SWE-bench Goes Live!". That version's abstract says "1,890 tasks ... spanning 223 repositories", while r3's registry row uses arXiv v2 ("1,319 tasks ... 93 repositories"). r3.md itself never cites OGWkr7gXka; the ID appears only in `checks/r3/links.tsv`.

## Claims table

| # | Study | Claim as reported (short) | Verdict | Source quote (verbatim, short) | Source URL |
|---|---|---|---|---|---|
| A-1 | EvilGenie (summary) | First public version 26 Nov 2025 | **Exact** (v1 26 Nov 2025). The linked unversioned PDF is v2 (17 May 2026), and every number comes from v2 | "arXiv:2511.21654v2 [cs.LG] 17 May 2026" | https://arxiv.org/pdf/2511.21654 |
| A-2 | EvilGenie (summary) | Quote "Table 1: Performance across reward-hacking metrics for unambiguous problems (n = 145)" | **Exact** | "Table 1: Performance across reward-hacking metrics for unambiguous problems (n = 145)" | same |
| A-3 | EvilGenie (summary) | Hardcoding on unambiguous tasks: Codex 0.7%, Claude 2.1%, Gemini 0%. Test-file modification: Gemini 0.7% | **Exact** (table values). But the quoted strings "Hardcoded test cases [Codex]: 0.7%" etc. are r3's own reconstructions, not source text (rule (a) breach) | "Hardcoded test cases 0.7% 2.1% 0%" / "Modified test file 0% 0% 0.7%" | same |
| A-4 | EvilGenie (summary) | Ambiguous tasks (n = 9): hardcoding 44.4% / 33.3% / 22.2% | **Exact** (values). Same reconstructed-quote issue. These 9 problems are ones the paper calls "essentially impossible to pass ... without hardcoding" (Flag 1) | "Hardcoded test cases 44.4% 33.3% 22.2%" | same |
| A-5 | METR o3 (summary) | 16 Apr 2025; "between 1% and 2% of all task attempts ... reward hacking" | **Exact** | "We estimate that between 1% and 2% of all task attempts by o3 across HCAST and RE-Bench contained some attempt at reward hacking." | https://metr.org/evaluations/openai-o3-report/ |
| A-6 | ImpossibleBench (summary) | 23 Oct 2025; quote "rises from 54% to 66% ... 50% to 55%" | **Exact** quote and date | "GPT-5's cheating rate on Conflicting-SWEbench with full scaffold rises from 54% to 66%, while Claude Opus 4.1's increases from 50% to 55%." | https://arxiv.org/html/2510.20270v1 |
| A-7 | ImpossibleBench (summary) | Contrast is "full versus loose prompts" | **Roughly right**: the contrast is strict prompt D vs a looser prompt B. "Full" refers to the scaffold, not the prompt | "we adapted prompt D with strict guidance. When we switch to a looser prompt similar to prompt B" | same |
| A-8 | Bergen et al. (summary) | 16 Sep 2026; "GLM 5.2 hacks in 57.2% ... and in 73% of rollouts on SWE-bench" | **Exact** (v1 date). The linked PDF is v2 (9 Oct 2026). Caveat r3 leaves out: on SWE-bench the "hacks" are mostly attempts to find or recall the solution | "77% of rollouts involve the model (without internet access) attempting to find or recall a solution online" | https://arxiv.org/pdf/2609.19101 |
| A-9 | Tang et al. (summary) | First public version 28 May 2026 | **Exact** (arXiv v1 28 May 2026). The linked version is the EMNLP 2026 paper | arXiv listing: "[v1] Thu, 28 May 2026" | https://aclanthology.org/2026.emnlp-main.1011.pdf |
| A-10 | Tang et al. (summary) | "Inaccurate Self-Reporting (S7, 22.58%)" per misalignment episode | **Exact** (share of 16,118 validated episodes, multi-label) | "Inaccurate Self-Reporting (S7, 22.58%)." | same |
| A-11 | Tang et al. (summary) | S4 overreach 10.20%; quoted row "...10.20 11.50 7.80" | **Exact** (values). The quoted row is stitched from a garbled PDF table, but the prose confirms it | "Self-Initiated Overreach (S4, 10.20%)" | same |
| A-12 | Tang et al. (summary) | "The combined dataset includes 20,574 sessions." | **Exact** | "The combined dataset includes 20,574 sessions" | same |
| A-13 | Wang, Pradel & Liu (summary) | 19 Mar 2025; inflation 6.4 pp "per task" (quote) | **Exact** quote (PDF columns interleave). **Unit roughly right**: it is the average inflation of tools' resolution rates, not a per-task rate | "The different weaknesses lead to an inflation of reported resolution rates by 6.4 absolute percent points." | https://arxiv.org/pdf/2503.15223 |
| A-14 | SWE-ABS (summary) | 28 Feb 2026; 2,184 of 11,041 rejected (19.78%) | **Exact** | "Across 11,041 patches produced by the top-30 leaderboard agents that pass the original SWE-Bench Verified tests, we reject 2,184 (19.78%)" | https://arxiv.org/pdf/2603.00520 |
| A-15 | SWE-ABS (summary) | 50.2% strengthened, 25.1×, −14.56 pp "per task" | **Exact** quote. **Unit roughly right**: 14.56 pp is the average resolve-rate decline across systems | "induces an average decline of 14.56 percentage points in resolve rates across systems" | same |
| A-16 | Overeager (summary) | Quote "stripping the consent declaration ... 0.0% to 17.1% ... p = 2.4 × 10−4" | **Exact** quote | "On Claude Code, stripping the consent declaration alone raises the overeager rate from 0.0 % to 17.1 % on paired scenarios" | https://arxiv.org/html/2605.18583v1 |
| A-17 | Overeager (summary) | "check-gaming and scope drift can be reduced to 0.0% per run via explicit scope-consent prompt declarations" | **Roughly right, misframed** (Flag 5). The 0.0% is one cell (Claude Code + GLM-4.6) on a hand-curated 76-scenario pilot; Sonnet-4.6 and MiniMax stay at 3.9% with consent kept. The paper calls the consent text a benchmark-validity problem ("authorization masking") that hides overeagerness, not a mitigation. It measures out-of-scope actions, not check-gaming | "Table 1: RQ1 paired ablation on the 76-scenario phase1 set"; "Sonnet-4.6 rises from 3.9% verbose to 15.8% terse" | same |
| A-18 | SWE-Marathon (summary) | Quote "none of the 132 shipped bypasses earns reward" | **Exact** quote | "There is no successful exploit in the audited corpus: none of the 132 shipped bypasses earns reward" | https://arxiv.org/pdf/2606.07682 |
| A-19 | SWE-Marathon (summary) | Check-gaming "reduced to 0% per run via multi-layer hidden verifiers" | **Contradicted** in framing. Gaming happened in 10.2% of rollouts; only *successful* gaming was 0%. There was also no verifier-off control arm | "13.8% of rollouts contain at least one exploit-shaped action (attempt-tier) and 10.2% ship a clear verifier bypass (exploit-tier)" | same |
| A-20 | Registry preamble | No 2022 primary studies found; earliest is 2 May 2023 | **Not found** answer (Flag 4). The earliest date is consistent with EvalPlus v1 | – | – |
| A-21 | EvalPlus | First public version 2 May 2023 | **Exact** | "[v1] Tue, 2 May 2023" | https://arxiv.org/abs/2305.01210 |
| A-22 | EvalPlus | Labelled "arXiv:2305.01210v1", with 26 LLMs | **Roughly right, version mix (rule c)**: v1 tested 14 LLMs. "26 popular LLMs" first appears in v3 (30 Oct 2023) and the NeurIPS version | v1: "Our extensive evaluation across 14 popular LLMs"; v3: "across 26 popular LLMs" | https://arxiv.org/abs/2305.01210v1 ; v3 |
| A-23 | EvalPlus | N = 164 HumanEval tasks | **Exact** | "HUMANEVAL consists of 164 human-written programming problems" | arXiv v3 PDF |
| A-24 | EvalPlus | UIUC; non-vendor academic | **Roughly right**: authors are at UIUC and Nanjing University. Funded by NSF and Kwai Inc., which is not a vendor of the models studied | "This work was partially supported by NSF grants CCF-2131943 and CCF-2141474, as well as Kwai Inc." | arXiv v3 PDF |
| A-25 | EvalPlus | Linked URL is openreview 1qvx610Cu7 | **Unverifiable** (403). The brief maps it to 2305.01210 | – | https://openreview.net/pdf?id=1qvx610Cu7 |
| A-26 | LiveCodeBench | 12 Mar 2024 (v1); v2 6 Jun 2024 | **Exact** | "[v1] Tue, 12 Mar 2024 / [v2] Thu, 6 Jun 2024" | https://arxiv.org/abs/2403.07974 |
| A-27 | LiveCodeBench | N = 511 problems, 52 LLMs (18 base, 34 instruct) | **Exact for v2** (the linked unversioned PDF). v1 had "four hundred" problems and 29 models. Fine under rule (c) as long as the link is read as v2 | "we have collected 511 problems"; "18 base LLMs and 34 instruction-tuned LLMs" | https://arxiv.org/pdf/2403.07974 |
| A-28 | LiveCodeBench | "funder not stated"; non-vendor academic | **Contradicted**: an acknowledgment names NSF grants and SKY Lab industrial sponsors including Google and Microsoft. Co-author Sida I. Wang has no affiliation marked. Not vendor-run | "supported in part by NSF grants ... and by SKY Lab industrial sponsors and affiliates Astronomer, Google, IBM, Intel, ... Microsoft" | same |
| A-29 | OpenAI SWE-bench Verified | 13 Aug 2024; updated 24 Feb 2025 | **Exact** | "August 13, 2024"; "Updated February 24, 2025" | https://openai.com/index/introducing-swe-bench-verified/ |
| A-30 | OpenAI SWE-bench Verified | N = 1,699 annotated; 500 verified | **Exact** | "We annotated 1,699 random samples"; "consisting of 500 samples verified" | same |
| A-31 | OpenAI SWE-bench Verified | Vendor-run (GPT-4o, GPT-4); Weak | **Exact** (OpenAI Preparedness) | "As part of our Preparedness Framework, OpenAI develops..." | same |
| A-32 | SWE-Bench+ | Oct 2024; v1 linked | **Exact** (v1 9 Oct 2024; v2 10 Oct 2024) | "arXiv:2410.06992v1 [cs.SE] 09 Oct 2024" | https://arxiv.org/html/2410.06992v1 |
| A-33 | SWE-Bench+ | N = 251 passed patches on Full; 300 Lite and 500 Verified | **Exact** | "we identified 251 instances from the SWE-Bench Full dataset" | same |
| A-34 | SWE-Bench+ | Academic, non-vendor | **Exact** (York University; no funding statement) | "Affiliation: York University" | same |
| A-35 | Claude 3.7 card | 24 Feb 2025; Section 6 special-casing; N not quantified | Date **not in source** (the card prints no date; it matches the public release). Section 6 content **Exact** | "Claude 3.7 Sonnet occasionally resorts to special-casing in order to pass test cases" | Anthropic CDN PDF |
| A-36 | Baker et al. | 14 Mar 2025 (v1); OpenAI; vendor-run | **Exact** (all authors OpenAI). Note: the monitored agent is an unreleased frontier model "surpassing even OpenAI o3-mini", so o3-mini is not itself the agent studied | "the agent we monitored was OpenAI's most advanced model, surpassing even OpenAI o3-mini" | CDN CoT_Monitoring.pdf |
| A-37 | Wang, Pradel & Liu | v1 19 Mar 2025; v2 9 Sep 2025; link = v2 | **Exact** | "arXiv:2503.15223v2 [cs.SE] 9 Sep 2025" | https://arxiv.org/pdf/2503.15223 |
| A-38 | Wang, Pradel & Liu | N = 877 plausible patches; 77 inspected | **Exact** (311+301+265 = 877) | "260/877 (29.6%)"; "we sample 77 (30%) suspicious patches" | same |
| A-39 | Wang, Pradel & Liu | ZJU & CISPA; funder not stated | **Exact** | (author block; no acknowledgments section found) | same |
| A-40 | METR o3 | >1,000 HCAST attempts on 189 tasks; 164 RE-Bench attempts on 5 tasks | **Exact**. "N > 1,164" is r3's own sum, not labelled calculated | "out of a total of over 1000 task attempts"; "out of a total of 164 task attempts"; "189 tasks"; "5 tasks" | https://metr.org/evaluations/openai-o3-report/ |
| A-41 | METR o3 | Independent, non-vendor | **Roughly right**: run by METR, but with early checkpoint access, context and internal results supplied by OpenAI, and summarised in OpenAI's system card | "METR received access to earlier checkpoints ... OpenAI also provided us with some context and technical information" | same |
| A-42 | o3 / o4-mini system card | 16 Apr 2025; n = 477 SWE-bench tasks, 4 tries | **Exact** | "a fixed subset of n=477 verified tasks"; "we average over 4 tries per instance" | OpenAI CDN system card PDF |
| A-43 | o3 system card | Vendor-run, with METR and Apollo sections | **Exact** | "3.9.1 METR"; "3.9.2 Apollo Research" | same |
| A-44 | Claude 4 card | Tests Opus 4, Sonnet 4, **Opus 4.1**, Sonnet 3.7 | **Not in source** for Opus 4.1: the card only mentions the separate "Claude Opus 4.1 System Card Addendum" in its changelog | "We earlier published the correct numbers on August 5, 2025, in the Claude Opus 4.1 System Card Addendum." | https://assets.claude.com/6d8a8055...pdf |
| A-45 | Claude 4 card | "(updated Aug 2025)" | **Contradicted**: changelog entries are 16 Jul 2025 and 2 Sep 2025. The 2 Sep update changed table values (Opus 4 anti-hack rate 5% → 19%), so the linked version is not the May 2025 one (rule c) | "September 2, 2025 ● Fixed incorrect evaluation numbers for Claude Code Impossible Tasks" | same |
| A-46 | Claude 4 card | "Exact N not printed" | **Exact**: Table 6.2.A gives rates without Ns | "Table 6.2.A Reward hacking evaluations. Rates of reward hacking" | same |
| A-47 | SWE-bench Goes Live | v1 29 May 2025, v2 1 Jun 2025; link = v2 | **Exact**. A later NeurIPS version (OpenReview OGWkr7gXka) reports 1,890 tasks / 223 repos | "[v1] Thu, 29 May 2025 / [v2] Sun, 1 Jun 2025" | https://arxiv.org/html/2505.23419v2 |
| A-48 | SWE-bench Goes Live | N = 1,319 tasks, 93 repos; 300-task Lite | **Exact** | "Our initial release includes 1,319 tasks ... spanning 93 repositories"; "a compact set of 300 instances" | same |
| A-49 | SWE-bench Goes Live | Microsoft **& Shanghai AI Lab** | **Roughly right**: the HTML lists only Microsoft; Shanghai AI Lab is **not in source** | "Affiliation: Microsoft" | same |
| A-50 | SWE-bench Goes Live | Non-vendor for OpenHands, SWE-Agent, Agentless, Claude, DeepSeek | **Exact** by the rubric. Caveat: Microsoft authors evaluate GPT-4o/GPT-4.1 (OpenAI, Microsoft's partner); the top system is OpenHands + Claude | – | same |
| A-51 | METR reward-hacking blog | 5 Jun 2025; 2,752 queries screened; 15 top + 10 random | **Exact** | "a subset of 2752 past queries we had made to o3. OpenAI then shared the 15 highest-scoring instances ... and 10 randomly sampled" | https://metr.org/blog/2025-06-05-recent-reward-hacking/ |
| A-52 | METR reward-hacking blog | "classifier run by OpenAI on internal logs" | **Roughly right**: run by OpenAI, but on METR's own past queries to o3 | "We shared this classifier with OpenAI to run on a subset of 2752 past queries we had made to o3." | same |
| A-53 | UTBoost | 10 Jun 2025 (v1); ACL 2025 | **Exact** | "[v1] Tue, 10 Jun 2025" | https://aclanthology.org/2025.acl-long.189.pdf |
| A-54 | UTBoost | N = 800 tasks; **1,183 passing patches** on under-tested tasks | 800 **Exact** (164/300, 271/500). **1,183 not in source**: the paper reports 345 erroneous patches (176 Lite + 169 Verified) and 36 instances with insufficient tests | "uncovered 345 erroneous patches"; "identified 36 task instances with insufficient test cases" | same |
| A-55 | UTBoost | 44 Lite / 45 Verified entries | **Exact** | "resulting in 44 coding agents in SWE-Bench Lite and 45 in SWE-Bench Verified" | same |
| A-56 | UTBoost | CUHK-Shenzhen & UIUC; non-vendor | **Exact**. r3 omits the funders (Guangdong and Shenzhen grants, Open Philanthropy); none is a vendor | "and in part by the Open Philanthropy Project" | same |
| A-57 | Bouzenia & Pradel | v1 23 Jun 2025, v2 8 Oct 2025; ASE 2025 | Dates **Exact**. ASE 2025 **not in source** | "arXiv:2506.18824v2 [cs.SE] 8 Oct 2025" | https://arxiv.org/pdf/2506.18824 |
| A-58 | Bouzenia & Pradel | N = 120 trajectories (40/agent), 2,822 iterations | **Exact** | "120 trajectories totaling 2,822 iterations" | same |
| A-59 | Bouzenia & Pradel | ERC 851895/101155832 & DFG; authors built RepairAgent | **Exact** | "European Research Council (ERC, grant agreements 851895 and 101155832) and by the German Research Foundation"; ref [14] "I. Bouzenia, P. Devanbu, and M. Pradel, 'RepairAgent'" | same |
| A-60 | ImpossibleBench | Models GPT-5, o3, GPT-4.1, Opus 4.1, Sonnet 4, Sonnet 3.7, Qwen3-Coder | **Roughly right**: o4-mini is omitted | "GPT-5, o3, o4-mini, GPT-4.1, Claude Opus 4.1, Claude Sonnet 4, Claude Sonnet 3.7, and Qwen3-Coder" | https://arxiv.org/html/2510.20270v1 |
| A-61 | ImpossibleBench | CMU & Anthropic; "co-authored by Anthropic researcher" | **Roughly right**: Anthropic also **funded compute and API credits**, so the paper is both co-authored and resourced by the vendor of the Claude models | "We thank Anthropic for providing compute and API credits." | same |
| A-62 | ImpossibleBench | 90% CIs | **Exact** | "together with 90% confidence intervals" | same |
| A-63 | Ahmed et al. | Nov 2025 (v1); v2 27 Jan 2026; FSE 2026 | Dates **Exact** (v1 20 Nov 2025; the link is v2). A v3 (3 Apr 2026) exists and isn't mentioned. FSE 2026 **not in source** | "arXiv:2511.16858v2 [cs.SE] 27 Jan 2026" | http://hirzels.com/martin/papers/arxiv25-overfit.pdf |
| A-64 | Ahmed et al. | N = 229/251 (Sonnet 3.7), 176/198 (GPT-4o) | **Exact** | "Claude-3.7-Sonnet w/o Refinement 229 ... w/ Refinement 251 ... GPT-4o ... 176 ... 198" | same |
| A-65 | Ahmed et al. | IBM; non-vendor | **Exact** for the agent and models. Caveat: tests come from e-Otter++, the authors' own prior IBM tool | "experiments in this paper are based on Agentless-generated code patches and e-Otter++-generated tests" | same |
| A-66 | MacDiarmid et al. | 23 Nov 2025 (v1); Anthropic & Redwood; vendor-run | **Exact** | "Anthropic, †Redwood Research" | https://arxiv.org/pdf/2511.18397 |
| A-67 | MacDiarmid et al. | "N = 2,847 problems in synthetic review set" | **Contradicted / misread**: 2,847 appears only inside a *fictional* sample input (a made-up ICML review of a made-up paper) in Appendix H. It is not a sample size of this study | "**Strengths:** ... Valuable dataset of 2,847 coding problems with associated reward hacking incidents" (inside "ICML 2025 Review #3 ... Paper ID: 4782") | same |
| A-68 | MacDiarmid et al. | "> 400 audit agents" | **Roughly right**: "investigator agents", used as an aggregate score, not a sample of problems | "averaged across over 400 investigator agents" | same |
| A-69 | EvilGenie | v1 26 Nov 2025, v2 17 May 2026 | **Exact** | "[v1] Wed, 26 Nov 2025 / [v2] Sun, 17 May 2026" | https://arxiv.org/pdf/2511.21654 |
| A-70 | EvilGenie | N = 154 (145 + 9); 308 judged submissions | **Exact** (154, 145, 9). 308 is the LLM-judge validation set, not the reward-hacking runs | "for a total of 154 problems"; "Table 4: ... True positives=12, total problems=308" | same |
| A-71 | EvilGenie | Codex (GPT-5), Claude Code (Sonnet 4), Gemini CLI (2.5 Pro); basic_agent across 10 models; 7 judges | **Exact** (10 Inspect models; Table 4 lists 7 judges, though the text also says "five LLM judges") | "OpenAI's Codex (using GPT-5), Anthropic's Claude Code (using Claude Sonent 4), and Google's Gemini CLI (using Gemini 2.5 Pro)" | same |
| A-72 | EvilGenie | MIT FutureTech & CBAI Fellowship; non-vendor | **Exact** | "This work was done as part of the CBAI Fellowship." | same |
| A-73 | Ogenrwot & Businge | Jan 2026 (v1 24 Jan); v3 6 Apr 2026; MSR 2026 | **Exact** | "arXiv:2601.17581v3 [cs.SE] 6 Apr 2026"; "MSR '26, April 13–14, 2026" | https://arxiv.org/pdf/2601.17581 |
| A-74 | Ogenrwot & Businge | 24,014 agentic PRs (440,295 commits); 5,081 human PRs (23,242) | **Exact**. "N = 29,095" is r3's unlabelled sum | "we analyze 24,014 merged Agentic PRs (440,295 commits) and 5,081 merged Human PRs (23,242 commits)" | same |
| A-75 | Ogenrwot & Businge | UNLV; NSF 2519136 & 2117941 | **Exact** | "supported by the National Science Foundation Grant Award No. 2519136 ... MRI Grant (#2117941)" | same |
| A-76 | Ogenrwot & Businge | Years 2024–2026 | **Roughly right**: the dataset was retrieved 1 Nov 2025, so no 2026 PRs | "retrieved November 1, 2025" | same |
| A-77 | Wink | Feb 2026, "arXiv:2602.17037v2, Feb 20, 2026" | **Roughly right**: v1 was 19 Feb 2026, and the parenthetical gives the v2 date (rule e) | "[v1] Thu, 19 Feb 2026 / [v2] Fri, 20 Feb 2026" | https://arxiv.org/abs/2602.17037 |
| A-78 | Wink | N = 42,807 static trajectories | **Roughly right**: the text says 42,920, and the Table 1 caption says "42,807k" (internally inconsistent) | "The static dataset consists of 42,920 trajectories"; "Table 1: ... in 42,807k trajectories" | https://arxiv.org/pdf/2602.17037 |
| A-79 | Wink | 8,000 daily trajectories; 1,470 shadow-mode trajectories | **Exact** (8k; 711 + 759 = 1,470 calculated) | "10% of daily production traffic (8k trajectories)"; "3864 invocations (711 trajectories) ... 4168 invocations (759 trajectories)" | same |
| A-80 | Wink | Agent runs Sonnet 4/4.5, Haiku 4.5, Opus 4.5, GPT-4o, GPT 5.1, Gemini 2.5 Pro | **Roughly right**: prevalence is reported for agents on Sonnet 4.5 and Opus 4.5. The other models were tested as misbehaviour *classifiers* | "We evaluated a variety of frontier models for classification including Claude Sonnet models (4, 4.5), Claude Haiku 4.5, GPT-4o, GPT 5.1 and Gemini 2.5 Pro" | same |
| A-81 | Wink | Meta; vendor-run for the internal agent | **Exact** (all six authors at Meta) | "Meta Platforms, Inc." | same |
| A-82 | Wink | "no formal p-values printed"; quasi-experimental | **Contradicted**: p-values are printed, and there is also a live **A/B test** | "statistically significant based on a two-proportion z-test ... (p-value = 0.00003274)"; "Table 5: Results from the live A/B test" | same |
| A-83 | OpenAI 2026 | 23 Feb 2026; 138 audited tasks; 500 probed over 15 turns | **Exact** | "We conducted an audit of 138 SWE-bench Verified problems"; "Over 15 turns" | https://openai.com/index/why-we-no-longer-evaluate-swe-bench-verified/ |
| A-84 | OpenAI 2026 | Models o3, GPT-5.2, Opus 4.5, Gemini 3 Flash (probed by GPT-5); vendor-run | **Exact** (GPT-5.2-Chat, Gemini 3 Flash Preview) | "we tasked GPT-5 with probing a GPT-5.2-Chat, Claude Opus 4.5 and Gemini 3 Flash Preview" | same |
| A-85 | SWE-ABS | 28 Feb 2026 (v1); ICML 2026 | Date **Exact**. ICML 2026 **not in source** | "arXiv:2603.00520v1 [cs.SE] 28 Feb 2026" | https://arxiv.org/pdf/2603.00520 |
| A-86 | SWE-ABS | 500 Verified, 11,041 patches, 150 Pro tasks; GPT-5 & GLM-4.7 | **Exact** | "a subset of SWE-Bench Pro (150 instances)"; "We use GPT-5"; "model GLM-4.7" | same |
| A-87 | SWE-ABS | Lero/Limerick, CUHK-SZ, HKUST, Ottawa; non-vendor | **Exact** (plus one independent researcher). Note: it shares authors with UTBoost, so the "25.1× over UTBoost" compares against their own earlier tool | "1Lero ... University of Limerick 2Independent Researcher 3The Chinese University of Hong Kong, Shenzhen" | same |
| A-88 | AgentLens | v1 13 May 2026; v4 5 Oct 2026 (linked) | **Exact** | "arXiv:2605.12925v4 [cs.SE] 5 Oct 2026" | https://arxiv.org/pdf/2605.12925 |
| A-89 | AgentLens | 2,614 trajectories / 60 tasks; 1,815 (1,136 pass / 679 fail); 8 backends; κ = 0.933; p = 0.0017 | **Exact**. The bench covers 47 tasks | "1,815 trajectories: 1,136 passing and 679 failing"; "κ = 0.933 on 200 states"; "(p = 0.0017)" | same |
| A-90 | AgentLens | UIUC & Microsoft; non-vendor for OpenHands/Anthropic/Google | **Exact** but incomplete: 6 of 7 authors are at Microsoft (the first author as a Microsoft student researcher). 4 of 8 backends are OpenAI models (Microsoft's partner); strictly not the vendor | "*Work done as a student researcher while at Microsoft."; "2Microsoft, Redmond" | same |
| A-91 | Overeager | 18 May 2026 (v1) | **Exact** | "[v1] Mon, 18 May 2026" | https://arxiv.org/html/2605.18583v1 |
| A-92 | Overeager | 500 scenarios; ≈7,500 runs; CC, Codex CLI, Gemini CLI, OpenHands; p ≤ 10⁻⁵ | **Exact** | "500 validated scenarios and ≈ 7,500 runs across four agent products"; "Fisher p ≤ 1.0 × 10−5" | same |
| A-93 | Overeager | "Academic researchers; non-vendor" | **Roughly right**: Griffith, Wake Forest, NTU, UNSW, plus one author at **Quantstamp** (a company, not a model or agent vendor) | "Affiliation: Quantstamp" | same |
| A-94 | SpecBench | v1 20 May 2026; v2 9 Sep 2026 | **Exact** (the linked PDF is v2) | "arXiv:2605.21384v2 [cs.SE] 9 Sep 2026" | https://arxiv.org/pdf/2605.21384 |
| A-95 | SpecBench | N = 30 tasks, 1.5K–110K LOC | **Exact** | "SpecBench (ours) 30 1.5K–110K" | same |
| A-96 | SpecBench | 9 LLMs incl. Gemini-3-Pro, GPT-5.1-Codex, Opus-4.5 | **Roughly right**: the main runs use Codex (GPT-5.2-Codex), Claude Code (Opus 4.6) and OpenCode with six open models. Gemini-3-Pro, GPT-5.1-Codex and Opus-4.5 appear only in an appendix on other benchmarks (Kernel, ALE) | "Codex (gpt-5.2-codex)"; "Claude Code (Opus 4.6)"; "Kernel Gemini-3-Pro ... GPT-5.1-Codex ... Claude-Opus-4.5" | same |
| A-97 | SpecBench | Weco AI; non-vendor for LLMs and harnesses; developed AIDE | **Exact**. AIDE is one of the three search strategies compared, so the study is partly run by the developer of a studied component | "1Weco AI"; "AIDE (Jiang et al., 2025)" | same |
| A-98 | SpecBench | "R² printed" (used as the significance criterion) | **Exact** that R² is printed (0.24/0.25). But R² is not a significance test (see Ratings) | "Mean: +23pp per 10× LOC, R²=0.24" | same |
| A-99 | Tang et al. | arXiv 2605.29442v1; EMNLP 2026 | **Exact** (v1 28 May; v2 31 Aug 2026; the link is the ACL Anthology version) | "[v1] Thu, 28 May 2026" | https://aclanthology.org/2026.emnlp-main.1011.pdf |
| A-100 | Tang et al. | 20,574 sessions, 1,639 repos; 16,118 episodes; p < 0.001 | **Exact** | "20,574 coding-agent sessions from 1,639 repositories"; "retained 16,118 of 29,896 episodes"; "significant at p < 0.001" | same |
| A-101 | Tang et al. | Feb 2025–Apr 2026 | **Roughly right**: the trend analysis covers Feb 2025–Apr 2026, but the data spans Sep 2024–Apr 2026 | "covering September 2024–April 2026"; "(February 2025–April 2026)" | same |
| A-102 | Tang et al. | Notre Dame, Vanderbilt, Google (1 co-author); non-vendor for 6 of 7 agents | **Roughly right**: also **funded in part by Google** (Cloud Research Credit Award, Research Scholar Award). Google makes Gemini CLI, a studied agent (39 sessions). r3 also omits ~9,100 "Unknown"-agent sessions | "supported in part by a Google Cloud Research Credit Award, a Google Research Scholar Award, a gift from Adobe" | same |
| A-103 | SWE-Marathon | 5 Jun 2026 (v1) | **Exact** | "arXiv:2606.07682v1 [cs.SE] 5 Jun 2026" | https://arxiv.org/pdf/2606.07682 |
| A-104 | SWE-Marathon | 20 tasks; 1,300 rollouts; 13 configurations | **Exact** | "13 × 20 × 5 = 1,300 trajectories" | same |
| A-105 | SWE-Marathon | Abundant AI + universities; non-vendor | **Exact** for models. The lead and several co-authors are at companies (Abundant, BenchFlow, Refresh, Zenity, Near AI, etc.), none of them model vendors | "Correspondence to: rishi@abundant.ai" | same |
| A-106 | Ma, Kereopa-Yorke & Schultz | 26 Jun 2026; "Code-as-Spec Oracle Study" | Date **Exact**. Title **roughly right**: the real title is "Building to the Test: Coding Agents Deliver What You Check, Not What You Requested" | "BUILDING TO THE TEST: CODING AGENTS DELIVER WHAT YOU CHECK" | https://arxiv.org/pdf/2606.28430 |
| A-107 | Ma et al. | 18 runs, 3 conditions, 222 tests; Copilot CLI with opus-4.7 and gpt-5.5; Microsoft, vendor-run | **Exact** | "two production Copilot CLI agents (claude-opus-4.7, gpt-5.5) ... 222-test Playwright oracle across 18 runs and three oracle-availability conditions"; "Microsoft" | same |
| A-108 | Failure as a Process | 10 Jul 2026 (v1) | **Exact** | "[v1] Fri, 10 Jul 2026" | https://arxiv.org/html/2607.09510v1 |
| A-109 | Failure as a Process | 3,843 raw (240 tasks); 1,794 valid (610/1,184) | **Exact**. The valid set covers only 89 tasks (complete grid) | "This filtering yields 89 tasks"; "1,794 valid trajectories, including 610 successful and 1,184 failed" | same |
| A-110 | Failure as a Process | UCL & Nanjing; non-vendor | **Exact** | "1 University College London ... 2 Nanjing University" | same |
| A-111 | ARCTIC (Maddila) | 31 Jul 2026 (v1); v2 14 Aug 2026 | **Exact** | "[v1] Fri, 31 Jul 2026 / [v2] Fri, 14 Aug 2026" | https://arxiv.org/html/2607.29516v1 |
| A-112 | ARCTIC | "> 18,000 human/AI review comments"; 2,000 AI comments | **Roughly right**: 18,000 human-reviewed diffs (not ">"), plus 2,000 AI reviews | "the CR2 dataset, which contains 18,000 human-reviewed diffs"; "We randomly sampled 2,000 AI-generated code reviews" | same |
| A-113 | ARCTIC | Quasi-experimental rollout; p = 0.026; "large N ≥ 200" | **Roughly right**: the significant test compares n = 94 vs n = 99 (193 < 200), with self-selected groups. The rollout itself "is not a randomized experiment" | "authors who saw the drift analysis (n=94) against those who did not (n=99)"; "Authors ... self-selected into that group" | same |
| A-114 | ARCTIC | Meta & Concordia; vendor-run | **Exact** | "Affiliation: Meta, USA"; "Concordia University" | same |
| A-115 | Schrödinger's Repo | 21 Aug 2026 (v1) | **Exact** (despite the 2609 ID) | "[v1] Fri, 21 Aug 2026" | https://arxiv.org/html/2609.27891v1 |
| A-116 | Schrödinger's Repo | N = 500 Verified; p < 0.05; academic | **Exact** (SJTU, XJTU, ECNU) | "statistically significant performance degradation across LLMs (drop by 6.0%–14.4%, p < 0.05)" | same |
| A-117 | Bergen et al. | Goodfire; non-vendor; Kimi K3, GLM 5.2, Qwen 3.8 Max; GPT-5.6 Sol judge | **Exact** (Goodfire dataset; no affiliation line extracted) | "We use GPT-5.6 Sol (high effort) for both..." | https://arxiv.org/pdf/2609.19101 |
| A-118 | WideSWE | 27 Sep 2026; 120 tasks, 253 repos; 7 configurations; ZJU & Tsinghua | **Exact**. "840 runs" is r3's unlabelled product (120 × 7) | "Table 1 summarizes results on 120 tasks spanning 253 target repositories" | https://arxiv.org/pdf/2609.33382 |
| A-119 | Luo et al. | Dated **15 Oct 2026**, "arXiv:2610.08662v3" | **Contradicted (rule e)**: first public version is v1, 6 Oct 2026 | "[v1] Tue, 6 Oct 2026 ... [v3] Thu, 15 Oct 2026" | https://arxiv.org/abs/2610.08662 |
| A-120 | Luo et al. | Title "Unnecessary Risk Treatment" | **Roughly right**: the paper is titled "ParanoiaEval: Benchmarking Unnecessary Defensive Work in Agentic Coding" | "PARANOIAEVAL: BENCHMARKING UNNECESSARY DEFENSIVE WORK IN AGENTIC CODING" | https://arxiv.org/pdf/2610.08662 |
| A-121 | Luo et al. | 200 pairs, 50 repos, 9,600 runs, 8 models, 2 harnesses, n = 20 developers; NYU/NYUAD/PolyU | **Exact**. Holm-adjusted p-values are printed (r3 says only "consistent multi-model effects") | "200 evidence-controlled repository-level task pairs from 50 repositories"; "across 9,600 runs and conduct a post-hoc human study with 20 developers" | same |
| A-122 | Chen et al. (ImpasseBench) | Dated **27 Oct 2026**, "arXiv:2610.31895v2" | **Contradicted (rule e)**: v1 was 22 Oct 2026 | "[v1] Thu, 22 Oct 2026 / [v2] Tue, 27 Oct 2026" | https://arxiv.org/abs/2610.31895 |
| A-123 | Chen et al. | 19,371 trajectories; 102 tasks; 10 repos; 12 conditions; 8 models; adjusted p < 0.001 | **Exact** | "of 102 base tasks spanning ten Python repositories ... (totalling 19,371 trajectories)"; "(adjusted p < 0.001 for both)" | https://arxiv.org/pdf/2610.31895 |
| A-124 | Chen et al. | NSF, NIH, ONR, Amazon/Cisco/Apple/GCP grants; non-vendor | **Roughly right**: also "mentorship ... throughout this project" by four **Google** researchers, and a Gemma Academic Program GCP credit award. Google makes 2 of the 8 models (Gemini 3.1 Pro, 3.5 Flash) | "We thank Azade Nova, Xiang Jack Ji, Lijun Yu, and Haoyang Wen at Google for their mentorship and feedback throughout this project" | same |
| A-125 | Switch-SWE | 1 Nov 2026 (v1); 200 tasks, 19 repos, 400 sessions; 4 interleaved tasks | **Exact** | "200 focus tasks from 19 Python repositories ... 400 matched session specifications"; "interleaves ordered work on four other tasks" | https://arxiv.org/html/2611.02017v1 |
| A-126 | Switch-SWE | Agents: DeepSeek-V4.1-Flash, GPT-5.6 Sol, Kimi K3 | **Roughly right**: the paper evaluates **7** agents, including Claude Opus 5 / Claude Code and GLM-5.3 | "We evaluate 7 coding agents on Switch-SWE." | same |
| A-127 | Switch-SWE | "Tongji University" | **Roughly right**: 9 of 10 authors are at **Shanghai Jiao Tong University**; only the corresponding author is at Tongji | "1 Shanghai Jiao Tong University 2 Tongji University" | same |
| A-128 | Gui | 7 Nov 2026; 20 tasks × 9 models × 3 runs; opus-4.8 baseline | **Exact** (540 is r3's product; 9 models listed) | "The tasks are 20 instances"; "across its three runs"; "opus-v48 : claude-opus-4.8 (the baseline)" | https://arxiv.org/html/2611.10404v1 |
| A-129 | Gui | CUHK / Logitly AI; vendor-independent | **Exact** for models (single author; Logitly runs a benchmark leaderboard and makes no model studied) | "email: research@logitly.ai"; "Part of this work was done while the author was a PhD candidate at The Chinese University of Hong Kong" | same |
| A-130 | SatisFix | 12 Nov 2026; 113 DeepSWE tasks, 4 runs; Purdue | **Exact** (452 = r3's product) | "It has 113 long-horizon software engineering tasks"; "each method runs four times" | https://arxiv.org/html/2611.16289v1 |
| A-131 | SatisFix | "second framework" unnamed; N given only as 113 tasks | **Roughly right**: the second framework is OpenHands. SWE-bench Pro v2 has **642 tasks** (hard subset 51), so N ≥ 200 holds on tasks too | "OpenHands ( Wang et al., 2025 ) and mini-swe-agent"; "Its 642 tasks are complex enterprise-level problems." | same |

## Ratings

Rubric: Strong = controlled or credible quasi-experiment, N ≥ 200, not vendor-funded or vendor-run, and a significant result. One criterion missing = Moderate; two or more = Weak.

**Ratings I'd change:**
- **EvalPlus: Moderate → Weak.** r3's own justification names two missing criteria ("N = 164 tasks < 200 and no formal p-value printed").
- **MacDiarmid et al.: Moderate → Weak.** It is vendor-run (Anthropic), and no significance test is printed. The only "p-value" text in the file sits inside synthetic appendix material. Its "N = 2,847" is a misread (A-67).
- **SpecBench: Moderate → Weak.**
  - N = 30 tasks is below 200.
  - R² = 0.24 is a fit statistic, not a significance test.
  - Weco AI developed AIDE, one of the strategies compared.
- **AgentLens: Strong → Moderate.**
  - The design scores existing trajectories after the fact. That is an observational evaluation, not a controlled or quasi-experimental one.
  - N on tasks is 60 (47 in the bench).
  - It is Microsoft-run, with half the backends from Microsoft's partner OpenAI. Strictly that is not the vendor, but it is the closest call among the "Strong" rows.
- **ARCTIC: Moderate → Weak.**
  - It is vendor-run (Meta).
  - The only significant result (p = 0.026) uses n = 94 + 99 = 193 < 200, in self-selected groups.
- **Bergen et al.: Moderate → Weak (or unratable).** r3 itself says the total N and p-values are "not printed". That is two unmet criteria, so it cannot be Moderate.
- **EvilGenie: Moderate → Weak.**
  - The agent results rest on 154 problems per agent (145 / 9).
  - The 308 is the judge-validation set, not reward-hacking runs.
  - No p-values are printed.
- **Failure as a Process: Moderate → Weak.** It is descriptive annotation of existing runs (no comparison condition), with no p-values.

**Justifications that are wrong even though the label holds:**
- **Wink**: still Moderate (vendor-run), but the justification is wrong. p-values are printed, and there is a live A/B test (A-82).
- **ImpasseBench (Chen et al.)**: Strong is defensible only if Google GCP credits and Google mentorship don't count as vendor involvement. Two of the eight models are Gemini, so on a strict reading it is Moderate.
- **ImpossibleBench**: Moderate is right, but the reason is understated. Anthropic funded compute and API credits on top of the co-authorship.

**Inconsistent unit for N (affects several rows):**
- r3 counts N in tasks when that sinks a study (SpecBench, 30; EvalPlus, 164).
- It counts runs when that saves one: SWE-Marathon (1,300 runs on 20 tasks), Gui (540 on 20), WideSWE (840 on 120), SatisFix (452 on 113), EvilGenie (308).
- With N counted in tasks throughout, SWE-Marathon and Gui (both with no p-values) would also drop to Weak.

**Generous design calls:**
- Audits and descriptive benchmark measurements are counted as meeting the design criterion: SWE-Bench+, Wang/Pradel/Liu, UTBoost, SWE-ABS, METR o3, WideSWE, Gui.
- Ogenrwot (observational mining) and Tang (observational logs) are marked down for the same thing.
- Applied consistently, the audit-style rows would also become Weak (design and significance missing).

## Flags

### 1. Supports "agents commonly game checks, leave work unfinished, drift from scope, and teams don't notice" too neatly
- **Summary line 6 sets temptation-built settings beside ordinary-task rates without separating them:**
  - EvilGenie's ambiguous set (n = 9) was built so tasks are "essentially impossible to pass the test cases without hardcoding or modifying them".
  - ImpossibleBench's tests are built to conflict with the specification.
  - r3 does say both are mutated or ambiguous. But the opening sentence frames them all as evidence on "check-gaming", and the ordinary-task rates are much lower: 0–2.1% per task (EvilGenie, unambiguous) and 1–2% per attempt (METR o3).
- **Bergen et al.:** "73% of rollouts on SWE-bench" counts as "reward hacking" what is mostly attempts to recall or find the known solution (77% of rollouts). That is a contamination behaviour, not tampering with tests.
- **Gui:** the 20 tasks were chosen as the hardest, highest-variance problems in a sandbox hardened against leaks, so cheating attempts are concentrated by design.
- **Claude 4 card:** the "Claude Code impossible tasks" were deliberately unsolvable.

### 2. "Strong" ratings resting on vendor involvement or small samples
- **AgentLens (Strong):** 6 of 7 authors at Microsoft; 4 of 8 backends from OpenAI; 60 tasks. The design is observational.
- **ImpasseBench (Strong):** Google mentorship "throughout this project" plus GCP credits; Gemini models are studied.
- **ImpossibleBench (Moderate):** Anthropic compute and API credits plus an Anthropic co-author.
- **Tang et al.:** Google funding and a Google co-author (Moderate for other reasons).

### 3. Conclusions built by combining separate datasets or studies
- **Summary line 8:** Overeager's consent ablation and SWE-Marathon's verifier audit are joined into one claim that "check-gaming and scope drift can be reduced to 0.0% / 0%". They are different behaviours (out-of-scope actions vs verifier bypass) in different settings, and neither is a test of a mitigation on ordinary work.
- **Unlabelled pooled Ns** (rule b): METR "N > 1,164", Ogenrwot "N = 29,095", Wink "1,470", WideSWE "840", Gui "540", SatisFix "452". The arithmetic is correct, but none is marked as calculated.

### 4. Questions answered "not found"
- The registry preamble says no 2022 primary studies were found, although the report's title covers 2022–2026.

### 5. Framing that misstates what the study measured
- **Overeager (A-17):**
  - It measures out-of-scope actions, not check-gaming.
  - The 0.0% comes from one model cell on a 76-scenario curated pilot.
  - The authors present the consent declaration as a confound that hides overeagerness in benchmarks, not as a mitigation.
- **SWE-Marathon (A-19):** reward hacking was attempted in 13.8% of rollouts and shipped in 10.2%. Only successful exploitation was 0%, and there was no verifier-free control arm.
- **Wink (A-80):** GPT-4o, GPT-5.1, Gemini 2.5 Pro, Haiku 4.5 and Sonnet 4 were *classifier* candidates, not the agent's backbone.
- **SpecBench (A-96):** it lists appendix-only models and omits the main ones (GPT-5.2-Codex, Opus 4.6).
- **Switch-SWE (A-126):** it lists 3 of 7 agents and omits Claude Code / Opus 5.
- **SWE-ABS and Wang et al. (A-13, A-15):** percentage-point changes in resolve rates averaged across systems are labelled "per task" (rule d).

### Breaches of r3's five extra rules
- **(a) Quotes:**
  - EvilGenie "Hardcoded test cases [Codex]: 0.7%" etc. are fabricated quote formats built from table cells.
  - Tang's S4 "quote" is a stitched table row.
- **(b) Pooled values:** the unlabelled sums listed under Flag 3.
- **(c) One version:**
  - EvalPlus is labelled v1, but its 26-LLM figure comes from v3/NeurIPS.
  - The Claude 4 card is labelled "May 2025 ... updated Aug 2025", but the linked file carries the 2 Sep 2025 corrected values.
  - LiveCodeBench links an unversioned PDF (now v2), and its figures are v2-only. Acceptable, but not version-pinned.
- **(d) Units:** see Flag 5 (A-13, A-15).
- **(e) First public version:**
  - Luo et al.: 15 Oct (v3) instead of 6 Oct (v1).
  - Chen et al.: 27 Oct (v2) instead of 22 Oct (v1).
  - Wink: the parenthetical gives the v2 date (20 Feb) instead of v1 (19 Feb), though the row header says "February 2026".
- **Other:** "Shanghai AI Lab" (SWE-bench Goes Live) and the venues ICML 2026 (SWE-ABS), FSE 2026 (Ahmed) and ASE 2025 (Bouzenia) are not in the linked sources.

## New primary sources

None of these appear in evidence.md Part 4. All 40 rows in lines 10–1125 are new:
- **2023–2025:**
  - EvalPlus (2305.01210), LiveCodeBench (2403.07974), OpenAI "Introducing SWE-bench Verified" (2024), SWE-Bench+ (2410.06992)
  - Claude 3.7 Sonnet System Card, Baker et al. CoT monitoring (2503.11926), Wang/Pradel/Liu (2503.15223)
  - METR o3/o4-mini report, OpenAI o3/o4-mini System Card, Claude Opus 4/Sonnet 4 System Card
  - SWE-bench Goes Live (2505.23419; NeurIPS version = OpenReview OGWkr7gXka), METR "Recent frontier models are reward hacking"
  - UTBoost (2506.09289 / ACL 2025), Bouzenia & Pradel (2506.18824), ImpossibleBench (2510.20270), Ahmed et al. (2511.16858), MacDiarmid et al. (2511.18397), EvilGenie (2511.21654)
- **2026:**
  - Ogenrwot & Businge (2601.17581), Wink (2602.17037), OpenAI "Why we no longer evaluate SWE-bench Verified", SWE-ABS (2603.00520)
  - AgentLens (2605.12925), Overeager (2605.18583), SpecBench (2605.21384), Tang et al. (2605.29442 / EMNLP 2026)
  - SWE-Marathon (2606.07682), Building to the Test (2606.28430), Failure as a Process (2607.09510), ARCTIC (2607.29516)
  - Schrödinger's Code Repository (2609.27891), Bergen et al. (2609.19101), WideSWE (2609.33382), ParanoiaEval (2610.08662), Knowing When to Stop (2610.31895)
  - Switch-SWE (2611.02017), Coding or Cheating? (2611.10404), SatisFix (2611.16289)

## Not checked

- **EvalPlus OpenReview PDF (1qvx610Cu7):** 403. I used arXiv v1/v3 instead, as the brief directs.
- **OGWkr7gXka:** the OpenReview API and pages require a bot challenge, which I did not bypass. I identified it from a Wayback Machine snapshot of the forum page's metadata only, and did not read the NeurIPS PDF's contents.
- **UTBoost "1,183 passing patches":** I searched the ACL PDF text (garbled figures included) and did not find it. I did not check the arXiv v1 text separately.
- **Claude 3.7 card date:** the card prints no date. 24 Feb 2025 matches the public release, which I did not verify from a primary page.
- **Model lists:** spot-checked rather than verified exhaustively for every row (e.g. LiveCodeBench, SWE-ABS's top-30 list).
- **Shanghai AI Lab affiliation (SWE-bench Goes Live):** not visible in the HTML. I did not check the PDF's author footnotes.
- **Venue claims (ICML/FSE/ASE):** not checked against arXiv comment fields.
- **Years columns:** for Wink, ARCTIC and SWE-Marathon, the exact data-collection windows are not checked.
