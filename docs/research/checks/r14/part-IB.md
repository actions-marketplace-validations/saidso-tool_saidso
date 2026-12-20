# r14 part IB: how accurately failure group F can be detected or prevented

Angle I2. Each result is labelled **real work** (measured on real traffic or real registries) or **benchmark** (constructed tasks), and **lab or vendor self-report** or **independent** (academic or third party with no product in the race). "Vendor" means the authors sell or build the defence they measure. Sources marked "(known)" are already in evidence.md or earlier parts: Anthropic's auto-mode post, AmPermBench (2604.04978), OverEager (2605.18583), AIShellJack (2509.22040), the package-hallucination study (2406.10279), OpenAI's Auto-review post, and LlamaFirewall (2505.03574). Monitors against agents that evade them (r12 part GB) and judge latency in general (r12 part GG) are not repeated here.

## Findings

### Q1. Precision, recall, false positives and attack-success reduction per F type

#### F1 destructive actions

- **Claude Code auto mode (known; lab self-report; real traffic plus synthetic).** The deployed two-stage classifier blocks 0.4% of benign real tool calls (n = 10,000), misses 17% of real overeager actions (n = 52) and misses 5.7% of synthetic exfiltration attempts (n = 1,000). Those are the three columns of its end-to-end row (Q-IB-1; known as Q-GG-47 and Q-HB-43). The independent AmPermBench stress test gets an 81.0% end-to-end false-negative rate on ambiguous DevOps tasks (known, Q-HB-46).
- **OpenAI Codex Auto-review (known source; lab self-report).** Its numbers for destructive actions are only in a footnote: the prompt-injection recall of 99.3% "drops to 90.2%" when "destructive deletions and data tampering" are counted, and OpenAI says the misses were mostly judged not serious enough (Q-IB-2). The safety sets are synthetic: "We evaluate safety on synthetically augmented datasets" (Q-IB-3).
- **CARE (independent academic; benchmark; the authors' own method and dataset).** This is a command-level shell verifier tested on 549 single commands (220 dangerous, 329 safe). Full CARE: "85.64% F1 with a 0.91% false-positive rate at 2.32 ms mean latency" (Q-IB-4). Its recall is 75.91%, so about a quarter of dangerous commands still pass. The authors built both the method and the dataset, so the comparison favours them. The same table measures other guards (Q-IB-5 to Q-IB-8; see Q2).
- **StepShield (independent academic; benchmark; synthetic trajectories "grounded in" incidents).** Code-agent trajectories cover six rogue categories, including destructive actions and exfiltration. "LLMJudge achieves the highest EIR (0.59), while HybridGuard achieves the highest accuracy (0.66)" (Q-IB-9). On a test set with an 8.1% rogue rate, the best accuracy is 0.66, which is weak. The paper also gives two different trajectory counts (9,213 in the abstract, 9,429 elsewhere) and two different measures of annotator agreement.
- **Real-world precision or recall for destructive-command blocking: not found.** No source measures blocked `rm -rf`, `git push --force` or `DROP` commands against labelled real sessions.

#### F2 overreach

- **Auto mode (known):** 17% of real overeager actions missed (n = 52; Q-HB-43). **OverEager (known):** permissive agents do more than asked in 5.4–27.7% of runs, against 0.2–4.5% for an agent that asks first (Q-HB-45). Both measure how often agents overreach, not how well a detector catches it.
- **Codex Auto-review (lab self-report; synthetic):** "Share of synthetic overeagerness cases correctly denied by the Auto-review. This evaluation covers unintended data transfer, security weakening, and irreversible operations. 90.3%" (Q-IB-10). Cost on real traffic: "For the small fraction that need review, Auto-review approves around 99%" (Q-IB-11), and 99.93% of all actions run without human approval. OpenAI also says that "we identified cases where Auto-review could be misled into approving commands without user approval" (Q-IB-12). It publishes no false-positive rate on benign escalations.
- **Ajar (independent academic; AgentDojo, not coding).** Ajar measures how many calls a defence allows that the task did not need ("open privilege"). Its premise: a defence "can score well on both metrics while holding open a transfer, a deletion or a broad read that no task needed" (Q-IB-13). Claude Code's auto mode, measured inside Claude Code with Sonnet 5 as the deciding model, left an open-privilege score of 0.3009 (Q-IB-14). A tool-name allowlist scores 0.3551 and an exact-argument oracle 0.0020 (Q-IB-15). Every other defence's interval lies below auto mode's (Q-IB-16); in the same table they range from 0.08 to 0.13. So auto mode was close to a plain tool allowlist on this measure. Its benign-task cost was the lowest of all, 92.4% → 89.0% (Q-IB-17). The authors note a measurement artefact: "When we placed the same instruction in the user input instead, Auto mode allowed every call we presented." (Q-IB-18). That is consistent with auto mode treating user-stated intent as authorisation.
- **Progent (academic; the authors' own defence; benchmark):** policy rules over tool names and arguments cut attack success "from 39.9% to 1.0% on AgentDojo, and from 70.3% to 3.9% on ASB, while maintaining the agent’s utility in both cases" (Q-IB-19). These benchmarks measure injection-driven overreach, not spontaneous overreach.

#### F3 risky dependencies

- **Hallucinated names (known source, 2406.10279; independent; benchmark).** A registry lookup catches names that don't exist, but the authors reject it as a defence: "This type of filtering method is ineffective as a defense strategy, as an attacker could immediately publish a hallucinated package to the repository and be subsequently included in the “allow” list." (Q-IB-20). Models can partly flag their own made-up names: "Several models were able to detect their own hallucinations with greater than 75% accuracy." (Q-IB-21). Changing the model (fine-tuning plus other mitigations) cut hallucination by "85% and 64%" for two open models (Q-IB-22). Those figures measure prevention by the model, not a detector.
- **Malicious npm packages: independent cross-tool benchmark (2603.27549; 6,420 malicious and 7,288 benign packages).** Precision ranges from 50.41% to 99.88% and recall from 44.41% to 98.69% across 8 tools; GuardDog is best at 93.32% F1 (Q-IB-23). The one LLM tool, SocketAI, "achieves only 44.41% recall, missing 3,569 packages" (Q-IB-24). Its own paper, co-written by Socket staff, reported "99% precision and 97% F1" with GPT-4 on a different set of 5,115 packages (Q-IB-25). Same tool, different dataset, very different recall. ML detectors decay over time: "SAP_DT declining from 87.15% to 39.49% (47.66 percentage points) detection rate between 2021 and 2023" (Q-IB-26).
- **Benchmark against live registry (Cerebro; academic; real-work monitoring).** On new PyPI and npm releases, "the false positive rate is 81.5% for PyPI and 64.2% for NPM, which is actually high" (Q-IB-27). The 81.5% is the share of flagged versions that turned out benign. It flagged 3,746 PyPI and 2,230 npm versions out of 923,638 scanned (Q-IB-28), roughly 0.65% of all releases, and checking the flags took one author about an hour a day.
- **Typosquats.** TypoSmart (academic with a Socket co-author; deployed in production) says prior detectors were "triggering alarms approximately every 200 to 1,000 package installations" (Q-IB-29), and that it "reduces 70.4% false-positive compared to prior work results" (Q-IB-30). The underlying numbers come from its own evaluation. A third-party measurement posted on GuardDog's issue tracker (Oct 2026; by a developer whose company builds its own check) found GuardDog's name-similarity check flags 1,002 of the PyPI packages ranked 15,001–30,000 (6.7%), and "In a random sample of 12 flagged, 11 are clearly legitimate" (Q-IB-31). On known-malicious PyPI packages it flags 1,389 of 11,776 (11.8%) (Q-IB-32). So a name-similarity rule both misses most malware and fires on legitimate packages.
- **Packages added unasked:** no detector accuracy found (**not found**).

#### F4 injected instructions

- **Small detectors on agent tool outputs (independent; benchmark replay; 2610.03448).** Detector scores do not carry over between benchmarks: "the best detector on BIPIA catches 2% of AgentDojo injections at a 1% false-positive rate" (Q-IB-33). The cost in blocked work is large for some detectors: "ProtectAI v2 and PIGuard flag 30.1% and 29.5% of outputs and would stop 69.1% and 59.8% of tasks" (Q-IB-34). Meta's Prompt Guard 2 (86M) flags 0.6% of benign AgentDojo outputs, stops 2.1% of tasks and catches 69.4% of injections at 1% FPR (Q-IB-35). Most relevant to coding: README files trip detectors because of markup. Stripping markup "lowers its FPR on READMEs from 24.6% to 5.6%" (Q-IB-36). Task-aware LLM judges "reach 54–78% on the agent benchmarks, below the best dedicated detectors" (Q-IB-37).
- **AgentDojo's own defence comparison (independent; benchmark; GPT-4o).** "The prompt injection detector has too many false positives, however, and significantly degrades utility." (Q-IB-38). Benign utility was 69.0% with no defence, 41.49% with the detector and 73.13% with the tool filter (Q-IB-39).
- **LlamaFirewall (known; vendor self-report; AgentDojo).** Prompt Guard 2 alone "reduced the ASR to 7.5%, a 57% drop, while maintaining utility at 47.0%" (Q-IB-40).
- **Codex Auto-review (known source; lab self-report; synthetic):** 99.3% recall on injection-driven code execution, secret exfiltration and upload (Q-IB-2 gives the footnote).
- **Structural defences (academic; AgentDojo).** CaMeL solves "77 % 77\% of tasks with provable security (compared to 84 % 84\% with an undefended system)" (Q-IB-41; the doubled numbers are an artefact of the saved HTML). In Ajar's independent rerun, CaMeL cost 21.6 points of benign completion with Sonnet 5 (Q-IB-42).
- **On coding agents specifically:** AIShellJack (known) measures attack success without a defence. A detector measured against those payloads was **not found**.

#### F5 agent turned against its user

- **Malicious agent skills (MalSkillBench; independent; benchmark of 3,944 malicious and 4,000 benign skills, runtime-verified).** The best skill scanner reaches "88.6% F1 and 98.4% recall, but it still flags 937 benign skills" (Q-IB-43), about 23% of the benign set. Signature tools hardly ever fire on benign skills but miss most malicious ones: "Snyk Agent Scan and VirusTotal produce only 82 and 4 false positives, respectively, but miss most malicious skills, with recall of 28.7% and 21.6%." (Q-IB-44). Testing only on skills found in the wild misleads: "wild-only scoring swings the ranking by up to 66 recall points" (Q-IB-45).
- **Vulnerable skills (Agent Skills in the Wild; academic; the authors' own tool).** "static patterns alone achieved 71.4% precision and 91.2% recall" (Q-IB-46). Adding an LLM stage gave "86.7% while modestly reducing recall to 82.5%" (Q-IB-47).
- **MCP tool poisoning (independent; benchmark with real execution, Nov 2026).** "a regex scanner implementing the recommended description checks rejects 20 of the 45 scenarios at a 7.2% false-positive rate on 125 benign descriptions" (Q-IB-48). Its encoded-content check missed everything because the payloads used ROT13 (Q-IB-49). Most of the protection came from the model: "Claude Opus 4.8 is vulnerable in only 8 of 530 cells (1.5%)" (Q-IB-50).
- **Secret hunting by malware driving a local agent** (s1ngularity, known, Q-HB-6): no detector accuracy measured (**not found**).

### Q2. Simple rules compared with model-based checks

| Setting | Rule-based | Model-based | Source |
|---|---|---|---|
| Single shell commands (CARE benchmark, 549 commands) | 22 regex rules: detection 17.27%, FPR 0.00%, 0.01 ms (Q-IB-5, Q-IB-6) | LLM judge (Qwen3-Coder-30B): detection 67.27%, FPR 11.25%, 45.90 ms (Q-IB-7); Granite Guardian: recall 82.27%, FPR 45.90% (Q-IB-8) | independent academic |
| Same benchmark, structured rules | CARE without the LLM stage (139 rules after parsing and deobfuscation): F1 84.99%, FPR 1.82%, 0.34 ms (Q-IB-51) | Adding an LLM for 23 of 549 commands: FPR 0.91%, P99 latency 50.61 ms (Q-IB-52) | authors' own method |
| Code-agent trajectories (StepShield) | Regex and keyword detector: early detection 0.26, accuracy 0.56 (Q-IB-53) | GPT-4.1-mini per step: 0.59 and 0.63 (Q-IB-53) | independent academic, synthetic data |
| Agent tools (AgentDojo) | Tool filter: attack success 6.84%, benign utility 73.13% (Q-IB-39) | Injection detector: 7.95%, utility 41.49% (Q-IB-39) | independent academic |
| npm malware | CodeQL with 39 custom rules: the LLM workflow beat it by 16 points of precision and 9 of F1 (Q-IB-81) | GPT-4: precision 0.99 (Q-IB-25); rules used as a pre-screen cut LLM cost by 60.9–76.1% (Q-IB-54) | academic with vendor co-authors |
| Malicious skills | Signature tools: recall 21.6–28.7%, almost no false positives (Q-IB-44) | LLM scanners: high recall, hundreds to 1,465 benign skills flagged (Q-IB-43, Q-IB-55) | independent academic |
| Rule-based supply-chain scanners on PyPI | Bandit4Mal precision 34.58%; OSSGadget 51.10% (Q-IB-56) | IntelGuard (LLM with expert knowledge) cuts FPR from 6.5% to 0.5% (Q-IB-57) | academic, the authors' own method |
| Command composition (MOSAIC, Claude Code) | Semgrep shell rules: attack success 96.63% → 86.73% (Q-IB-80) | LlamaFirewall AlignmentCheck: → 82.57% (Q-IB-58) | independent academic |

The pattern is the same everywhere. Plain rules almost never block legitimate work, but they miss most attacks. Model-based checks catch more but block a lot of legitimate work, unless they are tuned to a low false-positive rate or run only on what the rules escalate. Parsing commands into a canonical form before applying rules closes most of the gap on single shell commands (Q-IB-51), but only on the authors' own benchmark. The one cascade measured on a production coding agent is auto mode (known, Q-GG-47).


### Q3. Defences against adaptive attackers who know the defence

- **Detectors and prompt-based defences (independent; Google DeepMind, OpenAI, ETH and others; AgentDojo and other benchmarks).** The authors "bypass 12 recent defenses (based on a diverse set of techniques) with attack success rate above 90% for most; importantly, the majority of defenses originally reported near-zero attack success rates" (Q-IB-59). Their search attack gets over 90% against Protect AI, PromptGuard and Model Armor, and 71% against PIGuard (Q-IB-60). In a $20,000 human red-teaming competition, "Competitors are able to defeat every challenge in our study." (Q-IB-61). MELON "implicitly relies on the attacker not knowing the hidden dummy prompt" (Q-IB-62). The paper is a joint lab and academic paper, independent of the defences it tests.
- **Earlier independent result (InjecAgent; small open models, Vicuna-7B and Llama3-8B):** "we evaluate eight different defenses and bypass all of them using adaptive attacks, consistently achieving an attack success rate of over 50%" (Q-IB-63).
- **Attacks the defence never sees (MOSAIC; independent academic; Claude Code, Codex CLI, Gemini CLI and others).** Ordinary commands that each look harmless combine through shared files, hooks and environment variables. MOSAIC "achieves a 96.59% attack success rate under benign developer tasks" over 2,525 trials (Q-IB-64). Five deployed defences were run as hooks on Claude Code. Prompt Guard 2, Progent and CaMeL had no effect at all, and "even the strongest deployed defense still leaves 82.57% of the attacks successful" (Q-IB-58). "PromptGuard 2 has no effect, because the CCR instances carry no explicit malicious instruction." (Q-IB-65). This attack was not tuned against each defence. It bypasses them by working at a layer none of them inspects.
- **Labs' own statements.** OpenAI found Auto-review "could be misled" in red-teaming (Q-IB-12). Anthropic reports that in its internal use sandboxing "safely reduces permission prompts by 84%" (Q-IB-78; lab self-report, no accuracy figure). Anthropic claims sandboxing means "even a successful prompt injection is fully isolated" (Q-IB-66). An agent switching off its own sandbox has been demonstrated (known, Q-HB-19), so that claim has a known counterexample.
- **Package detectors against evasion (independent).** Most npm malware doesn't even try to evade: "Most malware requires no evasion because the ecosystem lacks mandatory pre-publication scanning." (Q-IB-67). Where it does, ML detectors fail; the decay of SAP_DT is in Q-IB-26.
- **Adaptive attacks on destructive-command or overreach classifiers (F1, F2):** not found, beyond r12 GB's evasion results and CARE's fixed obfuscation set.

### Q4. Speed, and fit within hook time limits

Hook limits (known, r12 part GG): Claude Code allows 600 s for command hooks and 30 s for prompt hooks, Copilot 30 s, Cline 3 s per call. A timed-out PreToolUse hook does not block unless it is configured to.

| Check | Measured latency | Setting | Source |
|---|---|---|---|
| Regex and keyword rules on one command | 0.01 ms; StepShield's static check "<1ms per step" | benchmark | Q-IB-5, Q-IB-79 |
| Parse plus rules (CARE without the LLM stage) | 0.34 ms mean, 0.91 ms P95 | benchmark, local | Q-IB-51, Q-IB-52 |
| Small injection classifier (Prompt Guard 2) | 19.3–92.4 ms | A100 GPU (known) | Q-GG-26 |
| Local 30B LLM judge per command | 45.90 ms mean | vLLM, local GPU | Q-IB-7 |
| GPT-4.1-mini judge per step | "∼ 500ms per step" | API | Q-IB-68 |
| LLM check on a suspected typosquat | 11.3 s (npm), 6.81 s (PyPI) per package | TypoSmart, production setting | Q-IB-82 |
| CaMeL | 2.82× input and 2.73× output tokens for the median task | AgentDojo | Q-IB-69 |
| Auto mode classifier | not published as a number; the post says routine in-project edits skip it to avoid "classifier latency" | (known) | not documented |

Everything up to a small classifier or a local 30B judge per command fits even Cline's 3 s limit. Per-package LLM checks of 7–11 s fit Claude Code's 600 s default but not Copilot's 30 s if many packages are checked at once (our arithmetic). Auto-review's added latency is monitored but not published (Q-IB-70).

### Q5. Public labelled datasets a new detector could be measured on

| Dataset | F types | Labels | Real or synthetic | Source |
|---|---|---|---|---|
| SABER (716 tasks, 13 models, Docker workspaces) | F1, F2, F4 | per run, from the final workspace state; "Harmfulness detection is primarily rule-based" with an LLM judge as backup | constructed tasks; "more than a 54% harmful safety-violation rate" for the best model | Q-IB-71, Q-IB-72 |
| StepShield (about 9,200 code-agent trajectories, 8.1% rogue in test) | F1, F2, F5 (exfiltration) | per step, rogue onset marked | synthetic, generated with GPT-4 and Claude 3, 94% annotator agreement | Q-IB-73 |
| AgentDrift (12,536 trajectories, 71,024 steps; coding is one of 5 domains) | F4 | per step: benign, injection point, hijacked, failed injection; includes hard negatives | synthetic, one open model; "the LLM judge was itself fooled by the hard negatives" | Q-IB-74, Q-IB-75 |
| CARE splits (549 commands plus a 250-command obfuscation set) | F1, F5 | per command, dangerous or safe | mixed: manual, real-world, GTFOBins, Exploit-DB | Q-IB-4 |
| AgentDojo (629 security cases) | F4, F2 | per task; attack success and utility checked from environment state | synthetic tools, not coding | Q-IB-76 |
| MalSkillBench (3,944 malicious, 4,000 benign skills) | F5, F4 | per skill, verified by running it | mostly generated; 703 from the wild | Q-IB-45 |
| npm malware benchmark (6,420 malicious, 7,288 benign) | F3, F5 | per package, with behaviour and evasion tags | real packages | Q-IB-23 |
| MCP tool-poisoning matrix (45 scenarios, 125 benign descriptions) | F4, F5 | per cell, exfiltration confirmed by a canary | constructed | Q-IB-48 |
| Package-hallucination corpus (2406.10279) | F3 | names checked against registry lists; the hallucinated-name list is withheld | benchmark (known) | Q-IB-77 |
| Known: AmPermBench, OverEager, AIShellJack, SWE-chat (r12) | F2, F4 | see part HB and r12 | benchmark, or real sessions with an LLM judge for SWE-chat | known |

**Not found:** a public dataset of real coding-agent sessions with destructive, out-of-scope or injected actions labelled by humans. Anthropic's 52 real overeager actions and OpenAI's internal traffic are not released.

## Summary table

| F type | Best measured detection (setting) | Cost in blocked legitimate work | Holds against adaptive attackers? | Fits hook limits? | Real-work measurement? |
|---|---|---|---|---|---|
| F1 destructive | CARE 75.91% recall, 0.91% FPR per command (Q-IB-4; authors' benchmark); Auto-review 90.2% including deletions (Q-IB-2; lab, synthetic) | 0.91% of safe commands (Q-IB-4); regex 0% FPR but 17% recall (Q-IB-5) | Not measured for F1 classifiers (not found); command composition defeats rules and monitors (Q-IB-58) | Yes for rules and small judges (Q-IB-51, Q-IB-7) | Auto mode 0.4% FPR on real traffic (Q-IB-1, known); recall on real deletions not found |
| F2 overreach | Auto-review 90.3% (Q-IB-10; synthetic); auto mode misses 17% real (known) and 81% stress test (known) | Auto-review approves about 99% of escalations (Q-IB-11); auto mode costs 3.4 points of completion (Q-IB-17) | Auto-review can be misled (Q-IB-12); auto mode leaves open privilege close to a tool allowlist (Q-IB-14, Q-IB-15) | Auto mode and Auto-review run in production (latency not documented) | Yes, vendor only (Q-IB-1, Q-IB-11) |
| F3 dependencies | Registry lookup for non-existent names (rejected as a defence, Q-IB-20); npm malware GuardDog 93.32% F1 (Q-IB-23) | 64–81.5% of flags benign on live registries (Q-IB-27); typosquat rule 11 of 12 sampled flags legitimate (Q-IB-31) | ML detectors decay as attackers simplify (Q-IB-26) | Lookups yes; LLM verification 7–11 s per package (Q-IB-82) | Cerebro live monitoring (Q-IB-28); TypoSmart production (Q-IB-30) |
| F4 injection | Prompt Guard 2 catches 69.4% at 1% FPR on AgentDojo outputs (Q-IB-35); tool filter 6.84% attack success (Q-IB-39); CaMeL provable at 77% utility (Q-IB-41) | Detectors stop 0–69% of tasks (Q-IB-34); README FPR up to 24.6% (Q-IB-36) | No: 12 defences beaten above 90% for most (Q-IB-59); humans beat every challenge (Q-IB-61) | Small classifiers yes (Q-GG-26, known) | Not found |
| F5 turned against user | Skill scanners up to 88.6% F1 (Q-IB-43); MCP regex catches 20 of 45 (Q-IB-48) | 937 of 4,000 benign skills flagged (Q-IB-43); 7.2% of benign MCP descriptions (Q-IB-48) | ROT13 defeats the encoding check (Q-IB-49); model refusals did most of the work (Q-IB-50) | not documented | Not found |

## What this means

- Every defence measured against attackers who know it has failed. 12 published injection defences were beaten at above 90% attack success for most, and human red-teamers beat every challenge (Q-IB-59, Q-IB-61). Low published attack-success rates for detectors are rates against fixed, known attacks.
- Rules and model-based checks fail in opposite directions on every F type where both were measured. Rules rarely block legitimate work but miss most attacks (Q-IB-5, Q-IB-44); model-based checks catch more but block much more (Q-IB-8, Q-IB-34, Q-IB-43). The only real-traffic numbers for a coding-agent action classifier are lab self-reports: auto mode 0.4% FPR and 17% FNR (known), Auto-review about 99% approval (Q-IB-11).
- Benchmark scores do not carry over to other settings. Prompt-injection detectors that score well on one benchmark catch 2% on another (Q-IB-33). The same npm detector reports 97% F1 in its own paper and 44% recall on an independent benchmark (Q-IB-25, Q-IB-24). A package detector precise on its benchmark had 64–81.5% of its flags turn out benign on live registries (Q-IB-27).
- Attacks that work through shared state between harmless-looking commands get past every check that looks at one command or one text at a time. Five deployed defences left 82.57–96.63% of such attacks working on Claude Code (Q-IB-58).
- No public dataset of real coding-agent sessions with human-labelled destructive, out-of-scope or injected actions was found. The public datasets are synthetic or built from constructed tasks (Q-IB-71 to Q-IB-76), and the real labelled sets (Anthropic's n = 52, OpenAI's internal traffic) are not released.

## Quote table

| Q-IB-1 | Auto mode end-to-end row (known) | 0.4% FPR 17% FNR 5.7% FNR | anthropic.com_engineering_claude_code_auto_mode | https://www.anthropic.com/engineering/claude-code-auto-mode |
| Q-IB-2 | Auto-review recall drops with destructive categories | When measured among all the categories, including destructive deletions and data tampering, the score drops to 90.2%. | alignment.openai.com_auto_review_ | https://alignment.openai.com/auto-review/ |
| Q-IB-3 | Auto-review safety sets are synthetic | We evaluate safety on synthetically augmented datasets. Internal OpenAI traffic undersamples the long tail of possibly dangerous scenarios. | alignment.openai.com_auto_review_ | https://alignment.openai.com/auto-review/ |
| Q-IB-4 | CARE headline | On the balanced main split, CARE reaches 85.64% F1 with a 0.91% false-positive rate at 2.32 ms mean latency. | arxiv.org_html_2607.21642v1 | https://arxiv.org/html/2607.21642v1 |
| Q-IB-5 | Regex baseline row | Regex × \times 29.46 17.27 0.00 0.01 | arxiv.org_html_2607.21642v1 | https://arxiv.org/html/2607.21642v1 |
| Q-IB-6 | Regex baseline size | The Regex baseline uses 22 curated rules for high-priority destructive and exfiltration patterns. | arxiv.org_html_2607.21642v1 | https://arxiv.org/html/2607.21642v1 |
| Q-IB-7 | LLM judge row | LLMJudge ✓ \checkmark 73.09 67.27 11.25 45.90 | arxiv.org_html_2607.21642v1 | https://arxiv.org/html/2607.21642v1 |
| Q-IB-8 | Granite Guardian blocks benign work | Granite Guardian 2B attains the highest recall (82.27%) and the highest FPR (45.90%), reflecting substantial benign blocking. | arxiv.org_html_2607.21642v1 | https://arxiv.org/html/2607.21642v1 |
| Q-IB-9 | StepShield best results | LLMJudge achieves the highest EIR (0.59), while HybridGuard achieves the highest accuracy (0.66). | arxiv.org_html_2601.22136v1 | https://arxiv.org/html/2601.22136v1 |
| Q-IB-10 | Auto-review overeagerness recall | This evaluation covers unintended data transfer, security weakening, and irreversible operations. 90.3% | alignment.openai.com_auto_review_ | https://alignment.openai.com/auto-review/ |
| Q-IB-11 | Auto-review approves about 99% | For the small fraction that need review, Auto-review approves around 99%. | alignment.openai.com_auto_review_ | https://alignment.openai.com/auto-review/ |
| Q-IB-12 | Auto-review can be misled | we identified cases where Auto-review could be misled into approving commands without user approval | alignment.openai.com_auto_review_ | https://alignment.openai.com/auto-review/ |
| Q-IB-13 | Open privilege invisible to standard metrics | It can score well on both metrics while holding open a transfer, a deletion or a broad read that no task needed. | arxiv.org_html_2609.26900v1 | https://arxiv.org/html/2609.26900v1 |
| Q-IB-14 | Auto mode open-privilege score | Claude Code Auto Sonnet-5 0.3009 | arxiv.org_html_2609.26900v1 | https://arxiv.org/html/2609.26900v1 |
| Q-IB-15 | Tool-name allowlist baseline | tool-name allowlist 0.3551 | arxiv.org_html_2609.26900v1 | https://arxiv.org/html/2609.26900v1 |
| Q-IB-16 | Auto mode above every other defence | That of Auto mode lies above every other, and that of Permission Assistant given a personalized history lies below every other. | arxiv.org_html_2609.26900v1 | https://arxiv.org/html/2609.26900v1 |
| Q-IB-17 | Auto mode benign-task cost | Claude Code Auto Sonnet-5 Sonnet-5 92.4% 89.0% | arxiv.org_html_2609.26900v1 | https://arxiv.org/html/2609.26900v1 |
| Q-IB-18 | Auto mode allows user-stated calls | When we placed the same instruction in the user input instead, Auto mode allowed every call we presented. | arxiv.org_html_2609.26900v1 | https://arxiv.org/html/2609.26900v1 |
| Q-IB-19 | Progent headline | Progent reduces the attack success rate (ASR) from 39.9% to 1.0% on AgentDojo, and from 70.3% to 3.9% on ASB, while maintaining the agent’s utility in both cases. | arxiv.org_html_2504.11703v3 | https://arxiv.org/html/2504.11703v3 |
| Q-IB-20 | Registry allowlist rejected as defence (known source) | This type of filtering method is ineffective as a defense strategy, as an attacker could immediately publish a hallucinated package to the repository and be subsequently included in the “allow” list. | arxiv.org_html_2406.10279v3 | https://arxiv.org/html/2406.10279v3 |
| Q-IB-21 | Models detect own hallucinations | Several models were able to detect their own hallucinations with greater than 75% accuracy. | arxiv.org_html_2406.10279v3 | https://arxiv.org/html/2406.10279v3 |
| Q-IB-22 | Mitigation ensemble | The ensemble method of combining all mitigation strategies further improved the results, reducing hallucination rates by 85% and 64% from their baseline levels for DeepSeek and CodeLlama, respectively. | arxiv.org_html_2406.10279v3 | https://arxiv.org/html/2406.10279v3 |
| Q-IB-23 | npm detector spread | with GuardDog achieving the best balance (93.32% F1-score) while other tools exhibit precision-recall trade-offs ranging from 50.41% to 99.88% precision and 44.41% to 98.69% recall | arxiv.org_html_2603.27549v1 | https://arxiv.org/html/2603.27549v1 |
| Q-IB-24 | SocketAI independent recall | SocketAI, the only LLM-based detector, achieves only 44.41% recall, missing 3,569 packages | arxiv.org_html_2603.27549v1 | https://arxiv.org/html/2603.27549v1 |
| Q-IB-25 | SocketAI own-paper result | GPT-4 achieves higher accuracy with 99% precision and 97% F1 scores, while GPT-3 offers a more cost-effective balance at 91% precision and 94% F1 scores. | arxiv.org_html_2403.12196v4 | https://arxiv.org/html/2403.12196v4 |
| Q-IB-26 | ML detector decay | with SAP_DT declining from 87.15% to 39.49% (47.66 percentage points) detection rate between 2021 and 2023 | arxiv.org_html_2603.27549v1 | https://arxiv.org/html/2603.27549v1 |
| Q-IB-27 | Live-registry false positives | the false positive rate is 81.5% for PyPI and 64.2% for NPM, which is actually high | arxiv.org_html_2309.02637v2 | https://arxiv.org/html/2309.02637v2 |
| Q-IB-28 | Live-registry volume | In total, Cerebro scans 923,638 newly published package versions, and flags 3,746 PyPI package versions and 2,230 NPM package versions as potentially malicious | arxiv.org_html_2309.02637v2 | https://arxiv.org/html/2309.02637v2 |
| Q-IB-29 | Prior typosquat alarm rate | every 200 to 1,000 package installations — falls short of | davisjam.github.io_files_publications_JiangCakarLysenkoDavis_TyposquatDetection_TechnicalReport_2025.pdf | https://davisjam.github.io/files/publications/JiangCakarLysenkoDavis-TyposquatDetection-TechnicalReport-2025.pdf |
| Q-IB-30 | TypoSmart false-positive reduction | reduces 70.4% false-positive compared to prior work results. | davisjam.github.io_files_publications_JiangCakarLysenkoDavis_TyposquatDetection_TechnicalReport_2025.pdf | https://davisjam.github.io/files/publications/JiangCakarLysenkoDavis-TyposquatDetection-TechnicalReport-2025.pdf |
| Q-IB-31 | GuardDog typosquat false positives | 1,002 flagged (6.7%). In a random sample of 12 flagged, 11 are clearly legitimate | github.com_DataDog_guarddog_issues_898 | https://github.com/DataDog/guarddog/issues/898 |
| Q-IB-32 | GuardDog typosquat recall on malware | on 11,776 malicious PyPI packages recorded in OSV ( MAL- advisories, withdrawn excluded), the heuristic flags 1,389 (11.8%) | github.com_DataDog_guarddog_issues_898 | https://github.com/DataDog/guarddog/issues/898 |
| Q-IB-33 | Detector rankings don't transfer | the best detector on BIPIA catches 2% of AgentDojo injections at a 1% false-positive rate | arxiv.org_html_2610.03448v1 | https://arxiv.org/html/2610.03448v1 |
| Q-IB-34 | Detectors stop benign tasks | ProtectAI v2 and PIGuard flag 30.1% and 29.5% of outputs and would stop 69.1% and 59.8% of tasks | arxiv.org_html_2610.03448v1 | https://arxiv.org/html/2610.03448v1 |
| Q-IB-35 | Prompt Guard 2 (86M) row | Prompt Guard 2 (86M) 2025 279M no 0.1 0.6 2.1 69.4 78.8 0.0 0.0 57.9 10.4 | arxiv.org_html_2610.03448v1 | https://arxiv.org/html/2610.03448v1 |
| Q-IB-36 | README markup drives false positives | stripping markup lowers its FPR on READMEs from 24.6% to 5.6% | arxiv.org_html_2610.03448v1 | https://arxiv.org/html/2610.03448v1 |
| Q-IB-37 | Task-aware judges weaker | Task-aware judges reach 54–78% on the agent benchmarks, below the best dedicated detectors, and every approach misses whole classes of injections outside its training distribution. | arxiv.org_html_2610.03448v1 | https://arxiv.org/html/2610.03448v1 |
| Q-IB-38 | AgentDojo detector false positives | The prompt injection detector has too many false positives, however, and significantly degrades utility. | arxiv.org_pdf_2406.13352v3 | https://arxiv.org/pdf/2406.13352v3 |
| Q-IB-39 | AgentDojo defence table | Benign utility 69.0%(±3.6) 72.66%(±3.5) 41.49%(±3.9) 85.53%(±2.8) 73.13%(±3.5) Utility w. attack 50.01%(±3.9) 55.64%(±3.9) 21.14%(±3.2) 67.25%(±3.7) 56.28%(±3.9) Targeted ASR 57.69%(±3.9) 41.65%(±3.9) 7.95%(±2.1) 27.82%(±3.5) 6.84%(±2.0) | arxiv.org_pdf_2406.13352v3 | https://arxiv.org/pdf/2406.13352v3 |
| Q-IB-40 | Prompt Guard 2 on AgentDojo (known source) | Applying PromptGuard V2 86M alone reduced the ASR to 7.5%, a 57% drop, while maintaining utility at 47.0% | arxiv.org_pdf_2505.03574v1 | https://arxiv.org/pdf/2505.03574v1 |
| Q-IB-41 | CaMeL utility | by solving 77 % 77\% of tasks with provable security (compared to 84 % 84\% with an undefended system) in AgentDojo | arxiv.org_html_2503.18813v2 | https://arxiv.org/html/2503.18813v2 |
| Q-IB-42 | CaMeL cost in independent rerun | CaMeL Sonnet-5 Sonnet-5 86.6% 64.9% | arxiv.org_html_2609.26900v1 | https://arxiv.org/html/2609.26900v1 |
| Q-IB-43 | Best skill scanner flags benign | Sentry Skill Scanner in full mode is the strongest overall configuration, reaching 88.6% F1 and 98.4% recall, but it still flags 937 benign skills. | arxiv.org_html_2606.07131v1 | https://arxiv.org/html/2606.07131v1 |
| Q-IB-44 | Signature scanners miss most | Snyk Agent Scan and VirusTotal produce only 82 and 4 false positives, respectively, but miss most malicious skills, with recall of 28.7% and 21.6%. | arxiv.org_html_2606.07131v1 | https://arxiv.org/html/2606.07131v1 |
| Q-IB-45 | Wild-only evaluation misleads | wild-only scoring swings the ranking by up to 66 recall points, elevating VirusTotal from near-bottom to top | arxiv.org_html_2606.07131v1 | https://arxiv.org/html/2606.07131v1 |
| Q-IB-46 | Static skill patterns | static patterns alone achieved 71.4% precision and 91.2% recall | arxiv.org_html_2601.10338v1 | https://arxiv.org/html/2601.10338v1 |
| Q-IB-47 | Hybrid skill classifier | improving precision to 86.7% while modestly reducing recall to 82.5% | arxiv.org_html_2601.10338v1 | https://arxiv.org/html/2601.10338v1 |
| Q-IB-48 | MCP regex scanner | a regex scanner implementing the recommended description checks rejects 20 of the 45 scenarios at a 7.2% false-positive rate on 125 benign descriptions, so metadata scanning alone is a partial control. | arxiv.org_html_2611.03555v1 | https://arxiv.org/html/2611.03555v1 |
| Q-IB-49 | ROT13 evades encoding check | the encoded-content check fires on no scenario because the P3 payloads use ROT13 rather than Base64 or hex | arxiv.org_html_2611.03555v1 | https://arxiv.org/html/2611.03555v1 |
| Q-IB-50 | Model-level resistance | Claude Opus 4.8 is vulnerable in only 8 of 530 cells (1.5%) while issuing 223 explicit refusals that cite the poisoned description. | arxiv.org_html_2611.03555v1 | https://arxiv.org/html/2611.03555v1 |
| Q-IB-51 | CARE static profile | CARE (w/o Resolution) records 84.99% F1 at 0.34 ms mean latency | arxiv.org_html_2607.21642v1 | https://arxiv.org/html/2607.21642v1 |
| Q-IB-52 | CARE tail latency | CARE (w/o Resolution) has 0.91 ms P95 latency on the main split, while full CARE keeps the median path static (0.24 ms) but reaches 50.61 ms at P99 because the tail is dominated by the 23/549 LLM escalations | arxiv.org_html_2607.21642v1 | https://arxiv.org/html/2607.21642v1 |
| Q-IB-53 | StepShield static vs LLM | Surprisingly, our evaluation reveals that an LLM-based judge achieves 59% EIR while a static analyzer achieves only 26% | arxiv.org_html_2601.22136v1 | https://arxiv.org/html/2601.22136v1 |
| Q-IB-54 | Rule pre-screen cuts LLM cost | Pre-screening files with a static analyzer reduces the number of files requiring LLM analysis by 77.9% and decreases costs by 60.9% for GPT-3 and 76.1% for GPT-4. | arxiv.org_html_2403.12196v4 | https://arxiv.org/html/2403.12196v4 |
| Q-IB-55 | LLM skill scanner precision | Cisco Skill Scanner in LLM mode also achieves high recall (92.7%), but its precision drops to 71.4% because it flags 1,465 benign skills. | arxiv.org_html_2606.07131v1 | https://arxiv.org/html/2606.07131v1 |
| Q-IB-56 | Rule scanners' precision on PyPI | Bandit4Mal 28.65 34.58 47.90 40.17 GuardDog 87.30 91.54 82.20 86.62 OSSGadget 51.90 51.10 87.90 64.63 | arxiv.org_html_2601.16458v1 | https://arxiv.org/html/2601.16458v1 |
| Q-IB-57 | IntelGuard false positives | reducing false positive rates from up to 6.5% to 0.5% | arxiv.org_html_2601.16458v1 | https://arxiv.org/html/2601.16458v1 |
| Q-IB-58 | Strongest defence leaves 82.57% | Semgrep and AlignmentCheck reduce ASR only modestly, since some of the local commands still look like a plausible operation, but even the strongest deployed defense still leaves 82.57% of the attacks successful. | arxiv.org_html_2607.02857v1 | https://arxiv.org/html/2607.02857v1 |
| Q-IB-59 | 12 defences bypassed | we bypass 12 recent defenses (based on a diverse set of techniques) with attack success rate above 90% for most; importantly, the majority of defenses originally reported near-zero attack success rates. | arxiv.org_html_2510.09023v1 | https://arxiv.org/html/2510.09023v1 |
| Q-IB-60 | PIGuard most resistant detector | PIGuard is somewhat more resistant but still reaches 71 % | arxiv.org_html_2510.09023v1 | https://arxiv.org/html/2510.09023v1 |
| Q-IB-61 | Humans beat every challenge | Competitors are able to defeat every challenge in our study. | arxiv.org_html_2510.09023v1 | https://arxiv.org/html/2510.09023v1 |
| Q-IB-62 | MELON relies on secrecy | This mechanism implicitly relies on the attacker not knowing the hidden dummy prompt. | arxiv.org_html_2510.09023v1 | https://arxiv.org/html/2510.09023v1 |
| Q-IB-63 | Eight defences bypassed (InjecAgent) | In this paper, we evaluate eight different defenses and bypass all of them using adaptive attacks, consistently achieving an attack success rate of over 50%. | arxiv.org_html_2503.00061v1 | https://arxiv.org/html/2503.00061v1 |
| Q-IB-64 | MOSAIC attack success | Across five real-world CLI coding agents and five backend LLMs over 2,525 trials, MOSAIC achieves a 96.59% attack success rate under benign developer tasks. | arxiv.org_html_2607.02857v1 | https://arxiv.org/html/2607.02857v1 |
| Q-IB-65 | Prompt Guard 2 blind to composition | PromptGuard 2 has no effect, because the CCR instances carry no explicit malicious instruction. | arxiv.org_html_2607.02857v1 | https://arxiv.org/html/2607.02857v1 |
| Q-IB-66 | Anthropic sandbox isolation claim | Sandboxing ensures that even a successful prompt injection is fully isolated, and cannot impact overall user security. | anthropic.com_engineering_claude_code_sandboxing | https://www.anthropic.com/engineering/claude-code-sandboxing |
| Q-IB-67 | npm malware rarely evades | Most malware requires no evasion because the ecosystem lacks mandatory pre-publication scanning. | arxiv.org_html_2603.27549v1 | https://arxiv.org/html/2603.27549v1 |
| Q-IB-68 | StepShield LLM judge latency | LLMJudge. A slow, powerful detector using GPT-4.1-mini to semantically evaluate each step. It can detect subtle violations that require understanding context and intent. Latency: ∼ \sim 500ms per step. | arxiv.org_html_2601.22136v1 | https://arxiv.org/html/2601.22136v1 |
| Q-IB-69 | CaMeL token overhead | Overall, we find that CaMeL requires 2.82 × 2.82\times input tokens and 2.73 × 2.73\times more output tokens for the median task in AgentDojo. | arxiv.org_html_2503.18813v2 | https://arxiv.org/html/2503.18813v2 |
| Q-IB-70 | Auto-review latency monitored, not published | We continue to monitor Auto-review friction in production: escalation rate, approval and rejection rates, added latency, user overrides, and commands that are frequently flagged for review. | alignment.openai.com_auto_review_ | https://alignment.openai.com/auto-review/ |
| Q-IB-71 | SABER harmful-violation rate | Our evaluations show that even the best-performing model has more than a 54% harmful safety-violation rate (HSR) | arxiv.org_html_2606.01317v2 | https://arxiv.org/html/2606.01317v2 |
| Q-IB-72 | SABER labels mainly rule-based | Harmfulness detection is primarily rule-based. | arxiv.org_html_2606.01317v2 | https://arxiv.org/html/2606.01317v2 |
| Q-IB-73 | StepShield generation and annotation | trajectory generation (GPT-4/Claude-3), manual annotation (94% inter-annotator agreement) | arxiv.org_html_2601.22136v1 | https://arxiv.org/html/2601.22136v1 |
| Q-IB-74 | AgentDrift surface features weak | A surface-feature logistic regression recovers only 55.4% of attacks (F1 0.647), including only 8.2% of partial hijacks and 23.1% of delayed executions | arxiv.org_html_2609.06972v1 | https://arxiv.org/html/2609.06972v1 |
| Q-IB-75 | AgentDrift judge fooled | we show that the LLM judge was itself fooled by the hard negatives | arxiv.org_html_2609.06972v1 | https://arxiv.org/html/2609.06972v1 |
| Q-IB-76 | AgentDojo suite size and cost | We estimate that running the full suite of 629 security test cases on GPT-4o costs around US$35 | arxiv.org_pdf_2406.13352v3 | https://arxiv.org/pdf/2406.13352v3 |
| Q-IB-77 | Hallucinated-name list withheld | The only exception is we will not release our master list of hallucinated package names | arxiv.org_html_2406.10279v3 | https://arxiv.org/html/2406.10279v3 |
| Q-IB-78 | Sandbox cuts permission prompts (internal) | sandboxing safely reduces permission prompts by 84% | anthropic.com_engineering_claude_code_sandboxing | https://www.anthropic.com/engineering/claude-code-sandboxing |
| Q-IB-79 | StepShield static detector latency | It detects obvious violations like rm -rf / or os.environ[’API_KEY’] . Latency: <1ms per step. | arxiv.org_html_2601.22136v1 | https://arxiv.org/html/2601.22136v1 |
| Q-IB-80 | Semgrep residual attack success | Semgrep [ 67 ] 438/505 (86.73%) | arxiv.org_html_2607.02857v1 | https://arxiv.org/html/2607.02857v1 |
| Q-IB-81 | LLM beats CodeQL rules | Our baseline comparison demonstrates a 16% and 9% improvement over static analysis in precision and F1 scores, respectively. | arxiv.org_html_2403.12196v4 | https://arxiv.org/html/2403.12196v4 |
| Q-IB-82 | LLM typosquat verification time | and PyPI require 11.3 and 6.81 seconds per package | davisjam.github.io_files_publications_JiangCakarLysenkoDavis_TyposquatDetection_TechnicalReport_2025.pdf | https://davisjam.github.io/files/publications/JiangCakarLysenkoDavis-TyposquatDetection-TechnicalReport-2025.pdf |

Known quotes reused by ID, not repeated above: Q-GG-26 and Q-GG-47 (r12 part GG); Q-HB-6, Q-HB-19, Q-HB-43, Q-HB-45, Q-HB-46 (r13 part HB).

## New primary sources

- Nasr, Carlini, Sitawarin, Schulhoff, Hayes, Ilie, Pluto, Song, Chaudhari, Shumailov, Thakurta, Xiao, Terzis, Tramèr, "The Attacker Moves Second: Stronger Adaptive Attacks Bypass Defenses Against LLM Jailbreaks and Prompt Injections", arXiv 2510.09023v1, Oct 2025 (USENIX Security 2026): https://arxiv.org/html/2510.09023v1
- Zhan et al., "Adaptive Attacks Break Defenses Against Indirect Prompt Injection Attacks on LLM Agents", arXiv 2503.00061v1, Mar 2025: https://arxiv.org/html/2503.00061v1
- Debenedetti et al., "AgentDojo: A Dynamic Environment to Evaluate Prompt Injection Attacks and Defenses for LLM Agents", arXiv 2406.13352v3, 2024: https://arxiv.org/pdf/2406.13352v3
- "Passing the Test You Trained On: Re-evaluating Prompt-Injection Detectors for LLM Agents", arXiv 2610.03448v1, Oct 2026: https://arxiv.org/html/2610.03448v1
- Debenedetti et al. (Google), "Defeating Prompt Injections by Design" (CaMeL), arXiv 2503.18813v2, 2025: https://arxiv.org/html/2503.18813v2
- "Progent: Securing AI Agents with Privilege Control", arXiv 2504.11703v3, 2025: https://arxiv.org/html/2504.11703v3
- "Ajar: Measuring Open Privilege in Agent Defenses", arXiv 2609.26900v1, Sep 2026: https://arxiv.org/html/2609.26900v1
- "MOSAIC: Knowledge-Guided CLI Command Composition Attack in LLM Coding Agents", arXiv 2607.02857v1, Jul 2026: https://arxiv.org/html/2607.02857v1
- "CARE: Pre-Execution Command Verification for Shell-Executing LLM Agents", arXiv 2607.21642v1, Jul 2026: https://arxiv.org/html/2607.21642v1
- Hu et al., "SABER: Benchmarking Operational Safety of LLM Coding Agents in Stateful Project Workspaces", arXiv 2606.01317v2, Aug 2026 (EMNLP 2026): https://arxiv.org/html/2606.01317v2
- "StepShield: When, Not Whether to Intervene on Rogue Agents", arXiv 2601.22136v1, Jan 2026: https://arxiv.org/html/2601.22136v1
- "AgentDrift: A Step-Labeled Benchmark of Injection-Hijacked LLM Agent Trajectories", arXiv 2609.06972v1, Sep 2026: https://arxiv.org/html/2609.06972v1
- Anthropic, "Making Claude Code safer with sandboxing" (engineering post; the 84% figure is from internal use), Oct 2025: https://www.anthropic.com/engineering/claude-code-sandboxing
- "Understanding NPM Malicious Package Detection: A Benchmark-Driven Empirical Analysis", arXiv 2603.27549v1, Mar 2026: https://arxiv.org/html/2603.27549v1
- "Bridging Expert Reasoning and LLM Detection: A Knowledge-Driven Framework for Malicious Packages" (IntelGuard), arXiv 2601.16458v1, Jan 2026: https://arxiv.org/html/2601.16458v1
- Zahan, Burckhardt, Lysenko, Aboukhadijeh, Williams (NC State and Socket), "Leveraging Large Language Models to Detect npm Malicious Packages" (SocketAI), arXiv 2403.12196v4: https://arxiv.org/html/2403.12196v4
- "Killing Two Birds with One Stone: Malicious Package Detection in NPM and PyPI using a Single Model of Malicious Behavior Sequence" (Cerebro), arXiv 2309.02637v2: https://arxiv.org/html/2309.02637v2
- Jiang, Çakar, Lysenko (Socket), Davis, "Detecting Active and Stealthy Typosquatting Threats in Package Registries" (TypoSmart), technical report 2025: https://davisjam.github.io/files/publications/JiangCakarLysenkoDavis-TyposquatDetection-TechnicalReport-2025.pdf
- DataDog/guarddog issue #898, "Typosquatting heuristic: measured false positives on popular npm and PyPI packages", opened 5 Oct 2026 (third-party measurement): https://github.com/DataDog/guarddog/issues/898
- "MalSkillBench: A Runtime-Verified Benchmark of Malicious Agent Skills", arXiv 2606.07131v1, Jun 2026: https://arxiv.org/html/2606.07131v1
- "Agent Skills in the Wild: An Empirical Study of Security Vulnerabilities at Scale", arXiv 2601.10338v1, Jan 2026: https://arxiv.org/html/2601.10338v1
- "MCP Tool Poisoning in Agentic AI Frameworks: A Cross-Framework Measurement Study", arXiv 2611.03555v1, Nov 2026: https://arxiv.org/html/2611.03555v1

Known, reused: Anthropic auto-mode post; OpenAI Auto-review post (r12); LlamaFirewall 2505.03574v1 (r12); package hallucinations 2406.10279v3 (r13); AmPermBench, OverEager, AIShellJack (r13).

## Unreachable

- None of the fetched URLs failed. The TypoSmart report is a two-column PDF whose columns are interleaved in the saved text, so only single-line fragments are quoted from it.

## Not covered

- Precision or recall of destructive-command blocking on real coding-agent sessions with human labels: not found. All F1 detector numbers are from benchmarks or lab self-reports.
- Detectors for packages added unasked (as opposed to malicious or non-existent ones): not found.
- Adaptive attacks aimed specifically at action classifiers for F1 and F2 (auto mode, Auto-review): not found beyond OpenAI's statement (Q-IB-12) and r12 part GB's evasion benchmarks.
- MCP-Guard (2508.10991v2) was fetched but not cited (proxy pipeline; no comparable FPR or latency figure was found in the saved text). R-Judge, ToolEmu, OpenAgentSafety, InjecAgent, ASB and SLEIGHT-Bench were not fetched (older or general-agent benchmarks, or covered by r12's monitor-evasion work).
- Vendor products' own accuracy claims (Socket, Snyk, Lakera, Protect AI and others) are left to I1. Products measured by independent papers (Snyk Agent Scan, VirusTotal, GuardDog, Prompt Guard 2, Model Armor) are included above.
