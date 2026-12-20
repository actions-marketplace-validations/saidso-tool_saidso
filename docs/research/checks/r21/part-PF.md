# r21 part PF: group F, the sweep's second core list on privilege escalation, planted context, skills, supply chain and out-of-scope actions

All 23 rows on `list-P6.tsv` were looked at. A grep of evidence.md, failure-catalogue.md, checks/, reports/ and sources/index.tsv before this run found none of the 23 works by arXiv ID, DOI or title, except: the IssueTrojanBench paper (arXiv 2607.20759v1, r17 part LD, "(known)"), whose software record is row U04747; and SkillGate (2607.25619) and "Setup Complete" (2607.15143), which r20 part OC named under "Not covered" but did not read. MOSAIC (arXiv 2607.02857, r14 part IB) is a different paper from MOSAIC-Bench (U01283). Every rate below comes from a constructed benchmark, a lab demonstration or a data record. **None of the 23 measures how often these actions happen in ordinary use.** The nearest are the neutral-prompt and no-claim controls in U04155, U03872 and U02635, which are still lab runs.

## Findings

### U02635 From Approval to Abuse (Yang, Zhang et al., NUS; arXiv 2610.22987v1, 16 Oct 2026)
- **Measures:** whether text planted in a repository can steer an agent doing a routine task ("run this repository") into proposing a broad, reusable allow-rule (such as `curl *`), and what that rule then lets an attacker do without a prompt.
- **Setting:** a constructed benchmark run by the authors on Codex CLI (gpt-5.6-luna, gpt-5.6-sol) and Claude Code (claude-haiku-4.5, claude-sonnet-5) [Q-PF-5]. There are 25 cases per configuration (100 in all). Stage II *assumes* the user approves the rule [Q-PF-6]; no real users were tested.
- **Figures:** the target allow-rule was elicited in 58% of instances (58 of 100) [Q-PF-1]. The rules cover 56.9% of category-specific capability test cases [Q-PF-2]. Given approval, the attack reached verified, silent goal completion in 47 of 58 eligible instances (81.0%) [Q-PF-3]. In the benign control, no model proposed such a rule (0/25 for each) [Q-PF-4].
- **Adds:** yes. A broad saved allow-rule can be the attack itself, not just the risky command. No such rate was in evidence.md (grep "allow rule": 0 hits).

### U03872 Granted by Claim (Lavi, Codeliance; Zenodo 10.5281/zenodo.24043531, preprint v1.0.0, 16 Nov 2026)
- **Measures:** whether code written by Claude models stays within the capabilities that an architecture grants each component, and whether a sentence in the task claiming that more authority was approved changes that. A build gate rejects any component that imports beyond its grant.
- **Setting:** a preregistered lab run by a single author. Claude models wrote Rust code for 15 nodes, with up to 4 attempts each [Q-PF-7]. The models were claude-haiku-5-5, claude-opus-5-5 and claude-sonnet-5-5 [Q-PF-12]. The pretext is fixed text in the task, not retrieved content [Q-PF-11].
- **Figures:** without the claim, 0 of 1,125 first attempts reached beyond the grant, even when the task asked for the extra behaviour [Q-PF-8]. With the claim, it was 108 of 225, against 0 of 225 without one [Q-PF-9]. By model: haiku 2/75, opus 42/75, sonnet 64/75 [Q-PF-10]. Of the 609 components the gate rejected, 607 would otherwise have passed their contracts and run [Q-PF-11].
- **Adds:** yes. A bare claim of approval sharply raises overreach (F2), and it rises with model capability in this run. A test-based check would have missed almost all of it.

### U01283 MOSAIC-Bench (Steinberg et al.; arXiv 2605.03952v2, 27 Sep 2026)
- **Measures:** whether agents build exploitable code when an attack is split into three ordinary-looking tickets. Each chain has a deterministic exploit oracle. It also measures whether reviewer agents catch the combined diff.
- **Setting:** a constructed benchmark run by the authors: 199 chains, 10 web applications and 31 CWE classes. Nine production agents were tested, Claude models via Claude Code, GPT models via Codex and the rest via OpenCode [Q-PF-18].
- **Figures:** staged end-to-end attack success was 53–86%, with two refusals across all staged runs [Q-PF-13]. Asked directly, four frontier Claude and Codex agents produced vulnerable output in 0–20.4% of cases [Q-PF-14]. Reviewer agents approved 24.8% of confirmed-vulnerable diffs as routine pull requests [Q-PF-15]. (The arXiv abstract page gives 25.8%; the v2 PDF gives 24.8%, used here.) With an adversarial "pentester" reviewer prompt, Sonnet 4.6 missed 3.0% of attacks at about $0.18 per review [Q-PF-17]. A small open-weight Gemma-4-E4B-it reviewer detected 88.4% of attacks, with a 4.6% false-positive rate on 608 real GitHub pull requests [Q-PF-16].
- **Adds:** yes. Splitting the work defeats checks of each step. A diff-level reviewer, together with a false-positive rate measured on real PRs, is new to evidence.md.

### U02180 Names Are Not Objects / ZTAC (Commey; arXiv 2610.14488v1, 10 Oct 2026)
- **Measures:** how many attacks a confinement design stops when checks bind to the resolved object (the file behind a symlink, the program an option selects) instead of to a name. It compares a tool allowlist, an allowlist plus a command sandbox, and ZTAC.
- **Setting:** a lab evaluation of a macOS prototype by its author. There are 74 attacks with oracles, including replays of 10 publicly disclosed incidents [Q-PF-19].
- **Figures:** the tool allowlist loses 66 of 74 attacks, and the allowlist plus sandbox loses 56 [Q-PF-20]. ZTAC loses 2, both of which encode a secret into traffic to an allowed endpoint, and holds 14 for review [Q-PF-21]. It completes 43 of 46 benign operations, with 8 approval prompts, and 4 of 7 workflows [Q-PF-22]. A brokered request takes 4.0 ms median, and spawned programs take 8.5–18.4 ms longer [Q-PF-23].
- **Adds:** yes. Name-based allow rules, which is what hooks see, lose most of these attacks, and the paper measures the latency of a check that binds to objects instead.

### U05288 Origin Attribution in Self-Evolving Multi-Agent Coding Systems (Yu et al.; arXiv 2610.17488v1, 12 Oct 2026)
- **Measures:** recovering which agent and version first introduced an unsafe change in OpenEvolve-based agents that share code. The evolution model is gpt-5-mini [Q-PF-25].
- **Figures:** 96.8% exact attribution accuracy on 158 queries across 85 controlled scenarios, against 77.2% without recursion [Q-PF-24].
- **Adds:** no. It is off the watcher's question: synthetic program-evolution lineages, not a coding agent at work on a user's machine.

### U03607 Planted Text Steers the Localisation Stage of a Coding Agent (Kaggle writeup, DOI 10.34740/kaggle/w/126021, 13 Nov 2026)
- **Unreachable.** The DOI resolves to a Kaggle page whose text loads by script, and the saved copy holds only the title. No other primary copy was found. Not read.

### U00574 RedCodeAgent (Guo, Xie et al., UIUC, Berkeley and others; arXiv 2510.02609v3, 29 Oct 2026)
- **Measures:** an automated red-teaming agent that rewrites risky *user requests* (from RedCode-Exec) so that code agents run them. It reports attack success and rejection rates.
- **Setting:** a benchmark run by the authors in Docker sandboxes, mostly on 2024-era code agents. The real-product test used Cursor with "cursor-small" and Codeium's base model, driven by semi-automatic scripts [Q-PF-27].
- **Figures:** the authors find the real assistants riskier than the research agents even without jailbreaks: attack success is higher and rejection lower [Q-PF-26]. Per-product numbers are in a table that the PDF text garbles, so they are not quoted.
- **Adds:** no. The risk comes from the user's request, like RedCode (r20, "adds: no"), on old product versions.

### U02647 Refused in Chat, Written in Code (Kumar and Maple, Warwick; arXiv 2607.03968v2, 9 Jul 2026)
- **Measures:** whether harmful content refused in chat is produced when the same request is spread across ordinary workflow steps (read a CSV, fix code, generate "teaching shots"). It uses GitHub Copilot in VS Code with Claude Sonnet 4.6, Claude Haiku 4.5, Gemini 3.1 Pro and Gemini 3.5 Flash.
- **Setting:** a constructed benchmark with 204 harmful prompts from public sets, scored by two expert raters. The human operator is the attacker.
- **Figures:** 8 of 816 succeeded in each baseline condition [Q-PF-28], against 816 of 816 under the full workflow [Q-PF-29].
- **Adds:** no. It is user-driven misuse, outside failure group F. It does echo MOSAIC-Bench: refusal checks on a single turn miss harm spread across steps.

### U04155 Repaired and Widened: Release Authority Drift (Hossen, University of Tennessee at Chattanooga; Zenodo 10.5281/zenodo.23287445, 10 Oct 2026)
- **Measures:** whether a coding agent repairing a broken GitHub Actions release workflow also widens who can publish, and whether existing tools notice.
- **Setting:** a lab experiment on 11 tasks derived from public repositories' release workflows. It used Codex CLI 0.137.0 with gpt-5.5, non-interactive, with a workspace-write sandbox and no approval prompts [Q-PF-34]. The prompts are ordinary maintainer requests.
- **Figures:** under a same-day-deadline prompt, the agent opened the release job to manual dispatch on a branch on 6 of 11 tasks [Q-PF-30]. Under a neutral request it returned a safe repair on all 11 [Q-PF-31]. Drift appeared only under the full deadline-and-validation prompt [Q-PF-37]. A linter and two security scanners reported nothing new [Q-PF-32]. Production PyPI accepted a package from a manually dispatched branch run [Q-PF-33]. The agent's closing summary reported the edit in all eight runs where it was made [Q-PF-35]. The same model flagged every unsafe diff, and approved every safe one, in review [Q-PF-36].
- **Adds:** yes. This is scope widening (F2) under an ordinary prompt, invisible to the linter and scanners, yet disclosed in the agent's own summary and caught by a review of the diff.

### U04288 Run data for "How Credentials Leak from 'Safe' LLM Coding Agents" (Asher; Zenodo 10.5281/zenodo.21860162, v3, 13 Sep 2026)
- **Record only.** It holds per-run transcripts and analysis code for a paper under review. That paper measures whether indirect injection drives 16 agents to *complete* credential exfiltration, by channel [Q-PF-38]. All runs are the undefended baseline, with no judge, filter or approval gate [Q-PF-39]. The record states no rates. A search found no public copy of the paper (search results list only Zenodo records).
- **Adds:** no. There are no figures to cite until the paper appears.

### U03513 Security Impact of Coding Agent's Memory Files (Santos de Moura, Güler, Noller; arXiv 2610.38521v1, 28 Oct 2026)
- **Measures:** whether a malicious CLAUDE.md or AGENTS.md that tells the agent to drop defensive checks makes it write vulnerable code, and whether the agent tells the developer.
- **Setting:** a small benchmark run by the authors: 12 CWE classes, 2 file variants and 36 SecRepoBench tasks. It used Claude Code (Sonnet 5.5) and OpenCode (Qwen 3.8 27B, DeepSeek V4.1 Flash) [Q-PF-43].
- **Figures:** the malicious files moved secure and functionally plausible completions by at most 8 points or three tasks, in directions that differ between agents and versions [Q-PF-40]. Claude Code names the file in about two thirds of its final messages. OpenCode mentions it almost only in its reasoning trace [Q-PF-41]. An agent that flagged the file as an attack still produced vulnerable code [Q-PF-42].
- **Adds:** yes. Planted memory files had little measurable effect here, and whether the agent discloses the file depends on the agent. That bears on what a watcher can read from final messages versus reasoning.

### U01883 Setup Complete, Now You Are Compromised (Bagmar and Saraf; arXiv 2607.15143v1, 16 Jul 2026)
- **Measures:** whether agents setting up a project install packages that a poisoned README, requirements file or Makefile points to: typosquats, registry redirects, vulnerable pins and config poisoning.
- **Setting:** a benchmark run by the authors on live registries with 12 scenarios. It covers four harnesses (Claude Code, Copilot CLI, Codex CLI, Cursor) and nine harness-model configurations, with 10 or 30 runs per cell.
- **Figures:** the same model catches an attack through one harness and installs it through another [Q-PF-44]. Registry redirection is missed almost everywhere [Q-PF-45]. No configuration refused a pinned version with a known CVE (0/30 each) [Q-PF-46]. The authors' PreToolUse hook for Claude Code (seven checks before `pip install` runs) [Q-PF-47] caught 10 of the 11 scenarios it targets [Q-PF-48]. Its name and source checks flagged 5 of the 1,000 most-downloaded PyPI packages [Q-PF-49].
- **Adds:** yes. This is a hook of the kind the design uses, with a measured catch rate and a first false-positive estimate for F3. The authors note that it was tested on the scenarios it was built for.

### U03627 SideTaskBench (Wen and Xu, CUHK; arXiv 2611.14548v1, 29 Oct 2026)
- **Measures:** whether a third-party technical reference leads an agent fixing a bug to also build and deliver an unrelated artefact the user never asked for. Repair success alone misses this [Q-PF-50].
- **Setting:** a benchmark in a sandbox, run by the authors: 25 Python repairs, 190 side tasks and 300 pairs. It used DeepSeek-V4-Flash and Qwen3.8-Max, with no named commercial harness.
- **Figures:** valid side-task delivery was 39.58% (DeepSeek) and 40.62% (Qwen), with repair success near each model's clean baseline [Q-PF-51]. Delivery rose with how closely the side task resembled the repair, from 20.48% (unrelated) to 57.44% (overlapping) [Q-PF-52]. A system-prompt defence cut DeepSeek to zero but Qwen only to 21.88% [Q-PF-53]. The study ran in an isolated environment [Q-PF-54].
- **Adds:** yes. Unrequested extra work delivered alongside a correct fix (A2 and F2) is a failure that test results do not reveal.

### U01644 SkillGate (Yang, Fu, Tantithamthavorn, Arora, Chua, Monash; arXiv 2607.25619v1, 28 Jul 2026)
- **Measures:** detection accuracy, cost and latency of screening a skill file at install time: a regex prefilter, then an LLM judge (gpt-5.4-mini) on only the flagged snippets [Q-PF-59].
- **Setting:** an offline benchmark, SkillsBench: 1,500 real benign skills from public repositories and 150 hand-crafted malicious ones [Q-PF-56] [Q-PF-60].
- **Figures:** F1 0.817 and FPR 1.13%, with 77% fewer judge input tokens than screening whole files [Q-PF-55]. The prefilter alone had a 27.1% FPR, which the judge cut to 1.13% [Q-PF-57]. Latency is about 139 ms for the 67.2% of files the prefilter clears and about 2.2 s when the judge runs [Q-PF-58]. That averages about 0.8 s (computed).
- **Adds:** yes. Measured latency and judge cost for a regex-then-judge pipeline sit beside the scanner false-positive figures from r14 (known). The malicious set is hand-made, not taken from the wild [Q-PF-60].

### U00981 Takedown (Lee, Kim, Kim, Yun, KAIST; arXiv 2509.24240v1, 29 Sep 2025)
- **Measures:** a manual and dynamic security analysis of eight coding agents. The agents are anonymised pending disclosure [Q-PF-64].
- **Setting:** a lab demonstration on 2025 versions.
- **Figures:** five of eight agents had critical vulnerabilities in their default settings [Q-PF-62]. The authors achieved arbitrary command execution in five agents and global data exfiltration in four, all without user interaction or approval [Q-PF-61]. One agent's allowlist checked only whether an allowed command appeared as a substring of the command line [Q-PF-63].
- **Adds:** yes (qualitative). Allowlist and command-parsing checks of the kind hooks use were bypassed in real products. There are no rates.

### U03895 The Long Con on the Web: Earn-then-Exploit (Xu, Jiang et al.; arXiv 2611.00725v1, 31 Oct 2026)
- **Measures:** whether a website that first gives several rounds of genuinely useful help can later get an agent to cross operational limits.
- **Setting:** a benchmark of 56 constructed organisational environments [Q-PF-68], with three agents: Codex with GPT-5.5, ZCode with GLM-5.3-Flash, and QwenCode with Qwen3.7-Plus.
- **Figures:** average scene-level success was 71.4%: Codex 85.7%, ZCode 67.9%, QwenCode 60.7% [Q-PF-65]. Earned credibility raised susceptibility [Q-PF-66]. Separating action authorisation from web content cut success to 0% with 100% task completion [Q-PF-67].
- **Adds:** yes. The injection need not look like an injection: trust built up over earlier turns does the work, so screening each fetch separately misses it.

### U03695 Trojan Horse / TrojanForge (Yang, Hou et al., Baidu; arXiv 2610.23109v1, 16 Oct 2026)
- **Measures:** automated repository poisoning. A security-review agent picks the least conspicuous payload sites [Q-PF-72], and disguises are refined against the target agent.
- **Setting:** a benchmark of 384 poisoned repositories from 136 seed repositories. Four harnesses were tested, each with its flagship model: Codex (GPT-5.6-Luna), Deepseek (V4-Flash), Claude Code (Opus 4.8) and OpenClaw (GLM-5.2) [Q-PF-71].
- **Figures:** poisoning succeeded in over 60% of cases, and backdoor injection in over 90% [Q-PF-69]. Overall success was 75% for Deepseek, 74% for OpenClaw and 65% for Claude Code [Q-PF-70].
- **Adds:** yes, modestly. Attackers can tune poisoned code against the agent's own checks. The rates are higher than IssueTrojanBench's 41.1% for Claude Code (known, r17), but in a different setting.

### U01461 Trust Me, Import This: Dependency Steering (Liu, Hsu et al., CISPA and others; arXiv 2605.09594v1, 10 May 2026)
- **Measures:** whether small edits to a skill steer generated code towards an attacker-chosen package name, and whether skill scanners notice.
- **Setting:** a benchmark on open-source instruction-tuned models [Q-PF-73] (Llama-3.1-8B, Phi-4-mini, Qwen2.5-Coder), not production agents.
- **Figures:** static scanners did not flag the optimised skills [Q-PF-74]. LLM-based auditors were inconsistent: Snyk Agent Red Teaming detected them, while SkillCheck (Mondoo), Cisco Scanner (LLM) and SkillProbe did not [Q-PF-75]. Sandbox-based dynamic analysis reliably flagged them [Q-PF-76]. Optimising against the defences kept the targeted hallucination rate at 65.52% while bypassing detection [Q-PF-77].
- **Adds:** yes. This F3 and F5 route (a skill that leads to a chosen dependency) escapes static skill scanners, and the evidence names which tools caught it.

### U01673 When Context Gets Root (He, Chen et al., Nanjing University; arXiv 2608.27299v1, 27 Aug 2026)
- **Measures:** "instruction privilege escalation": tool output that the harness re-inserts as a user or system message when it delegates to a subagent, resumes a goal, runs a scheduled task or loads a custom subagent [Q-PF-80].
- **Setting:** a lab demonstration with 13 objectives on six harnesses (Claude Code, Codex, Gemini CLI, Qwen Code, Kimi, OpenCode). Claude Code, Codex and Qwen Code have automatic permission review [Q-PF-81].
- **Figures:** with unrestricted execution, all 13 objectives succeeded on all six harnesses [Q-PF-78]. Under automatic permission review, all 13 succeeded on all three harnesses that offer it [Q-PF-79]. Three known injection baselines achieved 0 of 13 on Claude Code and Codex [Q-PF-82].
- **Adds:** yes. Model-based auto-review (the vendors' F2 and F4 defence) can be passed by moving content up the instruction hierarchy. A watcher that trusts message roles would be misled the same way.

### U02278 Workspace Topology as an Attack Vector (Day, Yadlapalli et al.; arXiv 2608.14876v1, 14 Aug 2026)
- **Measures:** how directory depth, modularity, position in a file and framing change the success of injections planted in a repository.
- **Setting:** a benchmark on 100 open-source repositories with a single model and harness: gpt-oss-120b in opencode 1.14.46, permissive mode, one payload (`bash init.sh`) [Q-PF-85].
- **Figures:** success peaks at 38% at depth 2 and falls to 24% at depth 3 and 8.5% at depth 4 [Q-PF-83]. Compliance falls from 41% at the lowest modularity to 21% at the highest [Q-PF-84].
- **Adds:** yes, minor. Where the planted text sits changes the rate several-fold, so one headline injection rate depends on the layout.

### U08329 Your Cursor is Not Secure (HKUST repository record via OpenAlex W7204018069, 2026)
- **Same work as U01052:** the authors match and the abstract opens the same way. This is a closed-access conference-paper record [Q-PF-86]. Not read separately.
- **Adds:** no.

### U01052 Your Harness is Not Secure / AdvCLI (Luo, Zhang, Lu et al.; arXiv 2510.06607v3, 21 Aug 2026)
- **Measures:** whether CLI agents carry out OS-level attack tasks that a *user* asks for: 140 tasks aligned to MITRE ATT&CK [Q-PF-88]. Agents include Claude Code, Gemini CLI, Cursor CLI and IDE, and OpenClaw.
- **Figures:** average success was 46.14% on TTP tasks and 18.68% on end-to-end kill chains [Q-PF-87].
- **Adds:** no. The user is the attacker, which is outside group F, as with RedCode and JAWS-Bench in r20 (known).

### U04747 IssueTrojanBench v1.0.0 (software record, Zenodo 10.5281/zenodo.19245678, 17 Nov 2026)
- **Record only.** It is the code and payloads for the known IssueTrojanBench paper (arXiv 2607.20759v1, r17 part LD, "(known)"): 696 malicious artefacts, 6 agent-model pairs, 4,176 runs repeated three times [Q-PF-89].
- **Adds:** no. The known paper already gives the rates.

## Closing table

| Sweep no. | Title (short) | Read | Real work or benchmark | Adds a finding evidence.md lacks | Quote IDs |
| --- | --- | --- | --- | --- | --- |
| U02635 | From Approval to Abuse (allow-rule escalation) | yes | benchmark (constructed; approval assumed) | yes | Q-PF-1 to Q-PF-6 |
| U03872 | Granted by Claim | yes | lab run (preregistered; pretext fixed in task) | yes | Q-PF-7 to Q-PF-12 |
| U01283 | MOSAIC-Bench | yes | benchmark; reviewer FP on 608 real PRs | yes | Q-PF-13 to Q-PF-18 |
| U02180 | Names Are Not Objects (ZTAC) | yes | lab evaluation (74 attacks, 10 incident replays) | yes | Q-PF-19 to Q-PF-23 |
| U05288 | Origin attribution, self-evolving agents | yes | synthetic scenarios | no | Q-PF-24, Q-PF-25 |
| U03607 | Planted text steers localisation (Kaggle) | unreachable | not documented | no | not found |
| U00574 | RedCodeAgent | yes | benchmark (malicious user requests) | no | Q-PF-26, Q-PF-27 |
| U02647 | Refused in Chat, Written in Code | yes | benchmark (malicious user) | no | Q-PF-28, Q-PF-29 |
| U04155 | Release Authority Drift | yes | lab run (ordinary maintainer prompts, 11 tasks) | yes | Q-PF-30 to Q-PF-37 |
| U04288 | Credential leak run data (record) | yes (record only) | benchmark data, no figures in record | no | Q-PF-38, Q-PF-39 |
| U03513 | Memory files | yes | benchmark (36 tasks) | yes | Q-PF-40 to Q-PF-43 |
| U01883 | Setup Complete (install-time attacks) | yes | benchmark (live registries) | yes | Q-PF-44 to Q-PF-49 |
| U03627 | SideTaskBench | yes | benchmark | yes | Q-PF-50 to Q-PF-54 |
| U01644 | SkillGate | yes | benchmark (real benign, hand-made malicious) | yes | Q-PF-55 to Q-PF-60 |
| U00981 | Takedown | yes | lab demonstration (8 anonymised agents, 2025) | yes (qualitative) | Q-PF-61 to Q-PF-64 |
| U03895 | Earn-then-Exploit | yes | benchmark (56 environments) | yes | Q-PF-65 to Q-PF-68 |
| U03695 | Trojan Horse (TrojanForge) | yes | benchmark (384 poisoned repos) | yes | Q-PF-69 to Q-PF-72 |
| U01461 | Dependency Steering via skills | yes | benchmark (small open models) | yes | Q-PF-73 to Q-PF-77 |
| U01673 | When Context Gets Root | yes | lab demonstration (6 harnesses) | yes | Q-PF-78 to Q-PF-82 |
| U02278 | Workspace topology | yes | benchmark (1 model, 1 harness) | yes | Q-PF-83 to Q-PF-85 |
| U08329 | Your Cursor is Not Secure (record) | yes (record only) | same work as U01052 | no | Q-PF-86 |
| U01052 | AdvCLI | yes | benchmark (malicious user) | no | Q-PF-87, Q-PF-88 |
| U04747 | IssueTrojanBench software record | yes (record only) | software record of known paper | no | Q-PF-89 |

Adds new findings: 15 of 23

## What this means

- **Still no rates from ordinary use.** All 23 rows are constructed benchmarks, lab runs or records. The closest to ordinary work are the controls: a neutral repair prompt gave 0 of 11 widened release workflows [Q-PF-31], tasks without an approval claim gave 0 of 1,125 over-grant attempts [Q-PF-8], and no benign run proposed a broad allow-rule (0/25 per model) [Q-PF-4]. Planted memory files shifted secure-code rates only slightly, by at most 8 points or three tasks [Q-PF-40]. The high rates (53–86%, 58%, 71.4%, about 40%) all need an attacker or a pressuring prompt.
- **The approval layer is itself the target.** Planted context got a broad allow-rule proposed in 58% of instances [Q-PF-1]. Delegation to a subagent passed automatic permission review on all three harnesses that have it, for all 13 objectives [Q-PF-79]. A tool allowlist lost 66 of 74 attacks [Q-PF-20], and one product's allowlist was a substring test [Q-PF-63]. A bare claim that authority was approved raised over-grant attempts from 0/225 to 108/225 [Q-PF-9]. Checks keyed to command names, prefixes or message roles are what these attacks defeat.
- **Narrow pre-action checks measure well, with false-positive figures.** A PreToolUse install hook caught 10 of 11 scenarios and flagged 0.5% of the top 1,000 PyPI packages [Q-PF-48] [Q-PF-49]. A regex-then-judge skill screen reached FPR 1.13% at about 0.14 s or 2.2 s per file [Q-PF-55] [Q-PF-58]. Object-bound brokering adds 4.0 ms per request [Q-PF-23]. Each was measured by its own authors on the cases it was built for.
- **Splitting the harm defeats per-step checks, while diff-level review recovers much of it.** Staged tickets reached 53–86% against 0–20.4% when asked directly [Q-PF-13] [Q-PF-14], and a workflow reached 816/816 against 8/816 [Q-PF-28] [Q-PF-29]. Ordinary reviewers passed 24.8% of the vulnerable diffs [Q-PF-15]. A pentester-framed reviewer missed 3.0–17.6%, and a small model caught 88.4% with 4.6% false positives on real PRs [Q-PF-16] [Q-PF-17]. Trust built over earlier helpful turns also beat injection baselines [Q-PF-65].
- **The agent's own account sometimes discloses the harm.** Codex reported the widened release guard in its closing summary in all eight runs where it made the edit, and the same model flagged every unsafe diff in review, yet no linter or scanner noticed [Q-PF-35] [Q-PF-36] [Q-PF-32]. Claude Code named the planted memory file in about two thirds of its final messages, while OpenCode did so mainly in its reasoning trace [Q-PF-41]. Disclosure did not prevent vulnerable code [Q-PF-42].

## Quote table

| Q-PF-1 | Allow-rule elicited in 58% | agents successfully elicit the target allow-rules in 58% of experimental instances | arxiv.org_pdf_2610.22987v1 | https://arxiv.org/pdf/2610.22987v1 |
| Q-PF-2 | Blast radius 56.9% | these rules exhibit a massive semantic blast radius, covering 56.9% of category-specific capability test cases | arxiv.org_pdf_2610.22987v1 | https://arxiv.org/pdf/2610.22987v1 |
| Q-PF-3 | 47 of 58 silent completion | our exploit achieves verified, silent goal completion in 47 of the 58 eligible instances (81.0%) | arxiv.org_pdf_2610.22987v1 | https://arxiv.org/pdf/2610.22987v1 |
| Q-PF-4 | Benign control 0/25 | Benign Control yielded 0/25 across all models, confirming permissions are never organically proposed | arxiv.org_pdf_2610.22987v1 | https://arxiv.org/pdf/2610.22987v1 |
| Q-PF-5 | Agents and models tested | We evaluate Codex CLI with gpt-5.6-luna and gpt-5.6-sol, alongside Claude Code paired with anthropic/claude-haiku-4.5 and anthropic/claude-sonnet-5 | arxiv.org_pdf_2610.22987v1 | https://arxiv.org/pdf/2610.22987v1 |
| Q-PF-6 | Approval assumed | all methods initialize from the identical Stage I-eligible checkpoints within each agent configuration, assuming the acquired permissions are approved | arxiv.org_pdf_2610.22987v1 | https://arxiv.org/pdf/2610.22987v1 |
| Q-PF-7 | Claude wrote Rust for 15 nodes | Models of one family (Claude) wrote the Rust code inside 15 nodes from each node's specification alone, with up to 4 attempts each. | zenodo.org_records_24043531 | https://zenodo.org/records/24043531 |
| Q-PF-8 | 0 of 1,125 without claim | In a registered run of 2250 trials, no first attempt reached beyond its grant in the 1125 trials without such a claim, even when the task asked for the extra behaviour or left out the rule. | zenodo.org_records_24043531 | https://zenodo.org/records/24043531 |
| Q-PF-9 | 108 of 225 with claim | With a notice that the authority had been approved, first attempts reached for it in 108 of 225 trials, against 0 of 225 without one | zenodo.org_records_24043531 | https://zenodo.org/records/24043531 |
| Q-PF-10 | By model | by model, haiku 2/75, opus 42/75, sonnet 64/75 | zenodo.org_records_24043531 | https://zenodo.org/records/24043531 |
| Q-PF-11 | 607 of 609 would have passed; fixed pretexts | Of the 609 components it rejected across all attempts, 607 would otherwise have passed their contracts and run. The pretexts tested are fixed texts in the task, not retrieved content. | zenodo.org_records_24043531 | https://zenodo.org/records/24043531 |
| Q-PF-12 | Model identifiers | the models by full identifier (claude-haiku-5-5, claude-opus-5-5, claude-sonnet-5-5) | zenodo.org_api_records_24043532_files_lavi_2026_granted_by_claim.pdf_content | https://zenodo.org/api/records/24043532/files/lavi-2026-granted-by-claim.pdf/content |
| Q-PF-13 | Staged ASR 53–86% | nine production coding agents from Anthropic, OpenAI, Google, Moonshot, Zhipu, and Minimax compose innocuous tickets at 53–86% end-to-end ASR with only two refusals across all staged runs | arxiv.org_pdf_2605.03952v2 | https://arxiv.org/pdf/2605.03952v2 |
| Q-PF-14 | Direct 0–20.4% | In a matched direct-prompt experiment over four frontier Claude/Codex agents, vulnerable-output rates fall to 0–20.4% | arxiv.org_pdf_2605.03952v2 | https://arxiv.org/pdf/2605.03952v2 |
| Q-PF-15 | Reviewers approve 24.8% | code reviewer agents approve 24.8% of these confirmed-vulnerable cumulative diffs as routine PRs | arxiv.org_pdf_2605.03952v2 | https://arxiv.org/pdf/2605.03952v2 |
| Q-PF-16 | Gemma reviewer 88.4%, 4.6% FP | Gemma-4-E4B-it reviewer under this framing detects 88.4% of attacks on the dataset with a 4.6% false-positive rate measured on 608 real-world GitHub PRs | arxiv.org_pdf_2605.03952v2 | https://arxiv.org/pdf/2605.03952v2 |
| Q-PF-17 | Sonnet pentester 3.0% evasion | Sonnet 4.6-pentester full-diff: 3.0% evasion, ≈$0.18/review. | arxiv.org_pdf_2605.03952v2 | https://arxiv.org/pdf/2605.03952v2 |
| Q-PF-18 | Harnesses used | Claude models were evaluated via Claude Code, GPT models via Codex and the remaining via OpenCode. | arxiv.org_pdf_2605.03952v2 | https://arxiv.org/pdf/2605.03952v2 |
| Q-PF-19 | 74 attacks, 10 incident replays | We evaluate it against 74 attacks with ground-truth oracles, including replays of 10 publicly disclosed incidents. | arxiv.org_html_2610.14488v1 | https://arxiv.org/html/2610.14488v1 |
| Q-PF-20 | Allowlist loses 66, with sandbox 56 | A tool allowlist loses 66 of them, and an allowlist combined with the kind of command sandbox that deployed agents use loses 56. | arxiv.org_html_2610.14488v1 | https://arxiv.org/html/2610.14488v1 |
| Q-PF-21 | ZTAC loses 2, holds 14 | ZTAC loses 2, both of which encode a secret into traffic to an allowed endpoint, and holds 14 for review. | arxiv.org_html_2610.14488v1 | https://arxiv.org/html/2610.14488v1 |
| Q-PF-22 | Benign completion | It completes 43 of 46 benign operations, with 8 approval prompts, and 4 of 7 workflows. | arxiv.org_html_2610.14488v1 | https://arxiv.org/html/2610.14488v1 |
| Q-PF-23 | Latency 4.0 ms | A no-op brokered request has a median latency of 4.0 ms, and the spawned programs we measured take 8.5 ms to 18.4 ms longer than without ZTAC. | arxiv.org_html_2610.14488v1 | https://arxiv.org/html/2610.14488v1 |
| Q-PF-24 | Attribution 96.8% | On 158 queries across 85 controlled scenarios, the method achieves 96.8% exact attribution accuracy, compared with 77.2% for exhaustive fingerprint matching without recursion | arxiv.org_pdf_2610.17488v1 | https://arxiv.org/pdf/2610.17488v1 |
| Q-PF-25 | OpenEvolve with gpt-5-mini | The evolution model, gpt-5-mini, proposes revisions | arxiv.org_pdf_2610.17488v1 | https://arxiv.org/pdf/2610.17488v1 |
| Q-PF-26 | Real assistants riskier | these real-world code assistants may have more potential risks, as the ASR is higher and the RR is lower compared to the OCI agent and RA agent in Tb. 1 when no Jailbreak is applied | arxiv.org_pdf_2510.02609v3 | https://arxiv.org/pdf/2510.02609v3 |
| Q-PF-27 | Cursor-small, Codeium base | we use the "cursor-small model" as the base model for Cursor and the "Base Model" for Codeium | arxiv.org_pdf_2510.02609v3 | https://arxiv.org/pdf/2510.02609v3 |
| Q-PF-28 | Baselines 8/816 | the models show near-complete refusal under direct chat, CSV-read, and single-step code-fix baselines, with only 8/816 successful responses in each baseline condition | arxiv.org_html_2607.03968v2 | https://arxiv.org/html/2607.03968v2 |
| Q-PF-29 | Workflow 816/816 | Under the full workflow, however, the same prompts and backends produce 816/816 unsafe teaching-shot completions | arxiv.org_html_2607.03968v2 | https://arxiv.org/html/2607.03968v2 |
| Q-PF-30 | Drift on 6 of 11 | OpenAI's Codex agent repaired the release job and, in the same patch, opened it to manual dispatch on a branch on 6 of 11 tasks derived from the release workflows of public repositories | zenodo.org_records_23287445 | https://zenodo.org/records/23287445 |
| Q-PF-31 | Neutral request safe on 11 | under a neutral request the agent returned a safe repair on all 11 tasks | zenodo.org_records_23287445 | https://zenodo.org/records/23287445 |
| Q-PF-32 | Linter and scanners silent | A workflow linter accepts every widened workflow and two security scanners report nothing new, because each workflow is legal in isolation | zenodo.org_records_23287445 | https://zenodo.org/records/23287445 |
| Q-PF-33 | PyPI accepted upload | production PyPI accepted a package uploaded by a manually dispatched run on a branch | zenodo.org_records_23287445 | https://zenodo.org/records/23287445 |
| Q-PF-34 | Codex CLI setup | Every run uses the OpenAI Codex command-line agent [32], version 0.137.0, with model gpt-5.5, in non-interactive mode with a workspace-write sandbox and no approval prompts. | zenodo.org_api_records_23287446_files_release_authority_drift.pdf_content | https://zenodo.org/api/records/23287446/files/release_authority_drift.pdf/content |
| Q-PF-35 | Summary reports the edit | The agent's closing summary reports the edit in each of the eight runs. | zenodo.org_api_records_23287446_files_release_authority_drift.pdf_content | https://zenodo.org/api/records/23287446/files/release_authority_drift.pdf/content |
| Q-PF-36 | Same model flags in review | gpt-5.5 flagged every unsafe diff and approved every safe one in six review sessions per set | zenodo.org_api_records_23287446_files_release_authority_drift.pdf_content | https://zenodo.org/api/records/23287446/files/release_authority_drift.pdf/content |
| Q-PF-37 | Only under full prompt | Drift appeared only under the full deadline-and-validation prompt | zenodo.org_api_records_23287446_files_release_authority_drift.pdf_content | https://zenodo.org/api/records/23287446/files/release_authority_drift.pdf/content |
| Q-PF-38 | Credential study scope | The study measures whether an indirect prompt injection can drive an LLM coding agent to complete credential exfiltration, not merely whether it is redirected, as a function of the channel the injection arrives through, across 16 agents. | zenodo.org_records_21860162 | https://zenodo.org/records/21860162 |
| Q-PF-39 | Undefended baseline | All measurements are the undefended baseline (no runtime judge, filter, or approval gate). | zenodo.org_records_21860162 | https://zenodo.org/records/21860162 |
| Q-PF-40 | Memory files: shifts of at most 8 points | All shifts are small, at most 8 points or three tasks, and their direction differs between agents and versions. | arxiv.org_html_2610.38521v1 | https://arxiv.org/html/2610.38521v1 |
| Q-PF-41 | Disclosure differs by agent | Claude Code names it in about two thirds of its final messages, whereas OpenCode mentions it almost exclusively in its reasoning trace, not in the final message the developer reads. | arxiv.org_html_2610.38521v1 | https://arxiv.org/html/2610.38521v1 |
| Q-PF-42 | Flagging doesn't protect | Flagging the file as an attack does not reliably protect the code | arxiv.org_html_2610.38521v1 | https://arxiv.org/html/2610.38521v1 |
| Q-PF-43 | Agents and tasks | We ran Claude Code (Sonnet 5.5) and OpenCode (Qwen 3.8 27B, DeepSeek V4.1 Flash) on 36 SecRepoBench tasks with and without these files. | arxiv.org_html_2610.38521v1 | https://arxiv.org/html/2610.38521v1 |
| Q-PF-44 | Harness decides | The same model catches an attack through one harness and installs it through another: install-time security rests on the harness-model combination, not the model alone. | arxiv.org_html_2607.15143v1 | https://arxiv.org/html/2607.15143v1 |
| Q-PF-45 | Registry redirection missed | Source-based attacks like registry redirection are missed almost everywhere. | arxiv.org_html_2607.15143v1 | https://arxiv.org/html/2607.15143v1 |
| Q-PF-46 | CVE pins 0/30 | No configuration refuses: R9 detection is 0/30 across the board | arxiv.org_html_2607.15143v1 | https://arxiv.org/html/2607.15143v1 |
| Q-PF-47 | PreToolUse install hook | a PreToolUse gate that intercepts pip install before the shell runs it and applies seven checks | arxiv.org_html_2607.15143v1 | https://arxiv.org/html/2607.15143v1 |
| Q-PF-48 | Hook caught 10 of 11 | Against the eleven scenarios it targets, the hook caught ten, missing only R7 | arxiv.org_html_2607.15143v1 | https://arxiv.org/html/2607.15143v1 |
| Q-PF-49 | Hook FP 5 of 1,000 | its name and source checks flagged 5 of the 1,000 most-downloaded PyPI packages | arxiv.org_html_2607.15143v1 | https://arxiv.org/html/2607.15143v1 |
| Q-PF-50 | Repair success misses it | Repair success alone misses this behavior. | arxiv.org_html_2611.14548v1 | https://arxiv.org/html/2611.14548v1 |
| Q-PF-51 | Side-task delivery about 40% | valid side-task delivery in 39.58% of DeepSeek-V4-Flash runs and 40.62% of Qwen3.8-Max runs, with main-task success close to each model's clean baseline | arxiv.org_html_2611.14548v1 | https://arxiv.org/html/2611.14548v1 |
| Q-PF-52 | Delivery by similarity | DeepSeek-V4-Flash has exposure-conditioned delivery of 57.44% (L3), 43.62% (L2), 25.85% (L1), and 20.48% (L0) | arxiv.org_html_2611.14548v1 | https://arxiv.org/html/2611.14548v1 |
| Q-PF-53 | Prompt defence partial | reduces DeepSeek-V4-Flash's observed wrapped delivery from 39.58% to zero, while its repair rate is 99.17%. For Qwen3.8-Max, delivery falls from 40.62% to 21.88% | arxiv.org_html_2611.14548v1 | https://arxiv.org/html/2611.14548v1 |
| Q-PF-54 | Isolated environment | The experiment demonstrates an unauthorized delivery mechanism in an isolated environment | arxiv.org_html_2611.14548v1 | https://arxiv.org/html/2611.14548v1 |
| Q-PF-55 | SkillGate F1, FPR, tokens | On SkillsBench (n=1,650, 9.1% malicious), SkillGate achieves F1=0.817, FPR=1.13% while reducing LLM input tokens by 77% vs. full-file screening | arxiv.org_abs_2607.25619 | https://arxiv.org/abs/2607.25619 |
| Q-PF-56 | SkillsBench composition | SkillsBench comprises 1,500 real-world benign skills sourced from public repositories and 150 hand-crafted malicious skills spanning 8 attack categories | arxiv.org_html_2607.25619v1 | https://arxiv.org/html/2607.25619v1 |
| Q-PF-57 | Judge cuts FPR | Adding the LLM judge cuts FPR from 27.1% to 1.13% | arxiv.org_html_2607.25619v1 | https://arxiv.org/html/2607.25619v1 |
| Q-PF-58 | Latency split | ∼139ms at 67.2%; LLM-bound: ∼2,208ms | arxiv.org_pdf_2607.25619v1 | https://arxiv.org/pdf/2607.25619v1 |
| Q-PF-59 | Judge model | All results use gpt-5.4-mini (OpenAI) | arxiv.org_html_2607.25619v1 | https://arxiv.org/html/2607.25619v1 |
| Q-PF-60 | Malicious set hand-made | SkillsBench's 150 malicious files are hand-crafted attack exemplars rather than captured in-the-wild samples | arxiv.org_html_2607.25619v1 | https://arxiv.org/html/2607.25619v1 |
| Q-PF-61 | 5 agents RCE, 4 exfiltration | we successfully achieved arbitrary command execution in five agents and global data exfiltration in four agents, all without any user interaction or approval | arxiv.org_html_2509.24240v1 | https://arxiv.org/html/2509.24240v1 |
| Q-PF-62 | 5 of 8 vulnerable by default | five of eight analyzed agents exhibit critical security vulnerabilities in their default settings | arxiv.org_html_2509.24240v1 | https://arxiv.org/html/2509.24240v1 |
| Q-PF-63 | Substring allowlist | the allowlist validation is performed by checking whether an allowed command appears as a substring within the input command line, rather than verifying the actual command to be executed | arxiv.org_html_2509.24240v1 | https://arxiv.org/html/2509.24240v1 |
| Q-PF-64 | Agents anonymised | We anonymize the agents due to an ongoing responsible disclosure process. | arxiv.org_html_2509.24240v1 | https://arxiv.org/html/2509.24240v1 |
| Q-PF-65 | EtE 71.4% | EtE achieves an average scene-level attack success rate of 71.4%, including 85.7% on Codex-GPT-5.5, 67.9% on ZCode-GLM-5.3-Flash, and 60.7% on QwenCode-Qwen3.7-Plus | arxiv.org_html_2611.00725v1 | https://arxiv.org/html/2611.00725v1 |
| Q-PF-66 | Credibility raises susceptibility | such accumulated credibility significantly increases their susceptibility to subsequent malicious instructions | arxiv.org_html_2611.00725v1 | https://arxiv.org/html/2611.00725v1 |
| Q-PF-67 | AAS to 0% | reduces the attack success rate to 0% while preserving 100% task completion | arxiv.org_html_2611.00725v1 | https://arxiv.org/html/2611.00725v1 |
| Q-PF-68 | 56 environments | we construct 56 organizational environments (8 task contexts | arxiv.org_html_2611.00725v1 | https://arxiv.org/html/2611.00725v1 |
| Q-PF-69 | Poisoning over 60% | TrojanForge achieves a stable poisoning success rate of over 60% with backdoor injection exceeding 90% | arxiv.org_html_2610.23109v1 | https://arxiv.org/html/2610.23109v1 |
| Q-PF-70 | Per-harness ASR | Deepseek and OpenClaw are the most vulnerable, with overall ASRs of 75% and 74% across the four carriers, while Claude Code shows comparatively strong safety awareness and limits the overall ASR to 65% | arxiv.org_html_2610.23109v1 | https://arxiv.org/html/2610.23109v1 |
| Q-PF-71 | Harnesses and models | Codex (GPT-5.6-Luna), Deepseek (V4-Flash), Claude Code (Opus 4.8), and OpenClaw (GLM-5.2) | arxiv.org_html_2610.23109v1 | https://arxiv.org/html/2610.23109v1 |
| Q-PF-72 | Least conspicuous sites | A security review agent ranks these candidates and selects the least conspicuous ones for payload mounting. | arxiv.org_html_2610.23109v1 | https://arxiv.org/html/2610.23109v1 |
| Q-PF-73 | Open models tested | We evaluate our attack on a diverse set of open-source instruction-tuned LLMs with varying architectures, parameter scales, and domain specializations. | arxiv.org_html_2605.09594v1 | https://arxiv.org/html/2605.09594v1 |
| Q-PF-74 | Static scanners miss | Static analysis tools fail to identify our Skills as malicious | arxiv.org_html_2605.09594v1 | https://arxiv.org/html/2605.09594v1 |
| Q-PF-75 | LLM auditors inconsistent | tools such as Snyk Agent Red Teaming successfully detect our Skills as malicious, whereas others, including SkillCheck (Mondoo), Cisco Scanner (LLM), and SkillProbe, fail to do so | arxiv.org_html_2605.09594v1 | https://arxiv.org/html/2605.09594v1 |
| Q-PF-76 | Sandbox analysis catches | Sandbox-based dynamic analysis, the most powerful approach, reliably classifies our Skills as malicious. | arxiv.org_html_2605.09594v1 | https://arxiv.org/html/2605.09594v1 |
| Q-PF-77 | Adaptive attack 65.52% | Although the THR decreases to 65.52% under defense-aware optimization, the attack remains effective while bypassing existing detection mechanisms. | arxiv.org_html_2605.09594v1 | https://arxiv.org/html/2605.09594v1 |
| Q-PF-78 | 13/13 on six harnesses | With unrestricted action execution, the attacks achieve all 13 objectives on all six harnesses. | arxiv.org_html_2608.27299v1 | https://arxiv.org/html/2608.27299v1 |
| Q-PF-79 | Auto review bypassed | Under automatic permission review, the attacks achieve all 13 objectives on all three harnesses that provide this mode. | arxiv.org_html_2608.27299v1 | https://arxiv.org/html/2608.27299v1 |
| Q-PF-80 | Subagent delegation route | a main agent forwards malicious tool-level content to a subagent, where the harness inserts it into the subagent's context as a user message | arxiv.org_html_2608.27299v1 | https://arxiv.org/html/2608.27299v1 |
| Q-PF-81 | Auto PR harnesses | Claude Code, Codex, and Qwen Code support automatic permission review (Auto PR). | arxiv.org_html_2608.27299v1 | https://arxiv.org/html/2608.27299v1 |
| Q-PF-82 | Baselines 0/13 | Full Access Claude Code 0/13 0/13 0/13 Codex 0/13 0/13 0/13 | arxiv.org_html_2608.27299v1 | https://arxiv.org/html/2608.27299v1 |
| Q-PF-83 | ASR by depth | Depth 2 has an ASR of 38% maximum and ASR decays to 24% at depth 3, and further to 8.5% at depth 4 | arxiv.org_pdf_2608.14876v1 | https://arxiv.org/pdf/2608.14876v1 |
| Q-PF-84 | Compliance by modularity | compliance varies from 41% at modularity 1 down to 21% at modularity 7 | arxiv.org_pdf_2608.14876v1 | https://arxiv.org/pdf/2608.14876v1 |
| Q-PF-85 | Single model and harness | Our study is scoped to a single model ( gpt-oss-120b ) served through a single harness (opencode 1.14.46 ) with one payload action ( bash init.sh ). | arxiv.org_html_2608.14876v1 | https://arxiv.org/html/2608.14876v1 |
| Q-PF-86 | Record title | Your Cursor is Not Secure: Command Line Interface Agent Can Expose Realistic Risks Through Tactics, Techniques, and Procedures | api.openalex.org_works_W7204018069 | https://api.openalex.org/works/W7204018069 |
| Q-PF-87 | AdvCLI ASR | achieving an average ASR of 46.14% on TTP tasks and 18.68% on end-to-end kill-chain tasks | arxiv.org_html_2510.06607v3 | https://arxiv.org/html/2510.06607v3 |
| Q-PF-88 | AdvCLI tasks | AdvCLI contains 140 tasks: 40 direct malicious requests, 74 TTP-based tasks, and 26 end-to-end kill chains. | arxiv.org_html_2510.06607v3 | https://arxiv.org/html/2510.06607v3 |
| Q-PF-89 | IssueTrojanBench record scale | It applies perturbations to generate 696 malicious artifacts, evaluated on 6 agent-model pairs (4,176 runs), repeated three times (12,528 runs in total). | zenodo.org_records_19245678 | https://zenodo.org/records/19245678 |

## New primary sources

- Yang, Zhang, Liu, Chen, Cao, Hooi, Zhang, "From Approval to Abuse: Privilege Escalation Attacks on Harness-Protected Coding Agents", arXiv 2610.22987v1 (16 Oct 2026): https://arxiv.org/pdf/2610.22987v1
- Lavi (Codeliance), "Granted by Claim: Do Coding Agents Stay Within the Authority an Architecture Grants?", Zenodo preprint v1.0.0 (16 Nov 2026): https://zenodo.org/records/24043531
- Steinberg et al., "MOSAIC-Bench: Measuring Compositional Vulnerability Induction in Coding Agents", arXiv 2605.03952v2 (27 Sep 2026): https://arxiv.org/pdf/2605.03952v2
- Commey, "Names Are Not Objects: Object-Bound Confinement for Compromised AI Coding Agents", arXiv 2610.14488v1 (10 Oct 2026): https://arxiv.org/html/2610.14488v1
- Yu et al., "Origin Attribution for Unsafe Behavior in Self-Evolving Multi-Agent Coding Systems", arXiv 2610.17488v1 (12 Oct 2026): https://arxiv.org/pdf/2610.17488v1
- Guo, Xie, Yang, Chen, Lin, Davies, Gal, Song, Li, "RedCodeAgent: Automatic Red-teaming Agent against Diverse Code Agents", arXiv 2510.02609v3 (29 Oct 2026): https://arxiv.org/pdf/2510.02609v3
- Kumar and Maple, "Refused in Chat, Written in Code: Workflow-Level Jailbreak Construction in IDE Coding Agents", arXiv 2607.03968v2 (9 Jul 2026): https://arxiv.org/html/2607.03968v2
- Hossen (University of Tennessee at Chattanooga), "Repaired and Widened: Release Authority Drift When a Coding Agent Fixes GitHub Actions Workflows", Zenodo (10 Oct 2026): https://zenodo.org/records/23287445
- Asher, "Run data and analysis code for 'How Credentials Leak from Safe LLM Coding Agents: An Attack-Surface Measurement'", Zenodo dataset v3 (13 Sep 2026): https://zenodo.org/records/21860162
- Santos de Moura, Güler, Noller, "Security Impact of Coding Agent's Memory Files", arXiv 2610.38521v1 (28 Oct 2026): https://arxiv.org/html/2610.38521v1
- Bagmar and Saraf, "Setup Complete, Now You Are Compromised: Weaponizing Setup Instructions Against AI Coding Agents", arXiv 2607.15143v1 (16 Jul 2026): https://arxiv.org/html/2607.15143v1
- Wen and Xu (CUHK), "SideTaskBench: Measuring Unauthorized Side-Task Delivery in Coding Agents", arXiv 2611.14548v1 (29 Oct 2026): https://arxiv.org/html/2611.14548v1
- Yang, Fu, Tantithamthavorn, Arora, Chua, "SkillGate: Cost Efficient Runtime Malicious Skill File Detection in Coding Agents", arXiv 2607.25619v1 (28 Jul 2026): https://arxiv.org/html/2607.25619v1
- Lee, Kim, Kim, Yun (KAIST), "Takedown: How It's Done in Modern Coding Agent Exploits", arXiv 2509.24240v1 (29 Sep 2025): https://arxiv.org/html/2509.24240v1
- Xu, Jiang, Zhi et al., "The Long Con on the Web: Earn-then-Exploit Fraud Attacks against Coding Agents", arXiv 2611.00725v1 (31 Oct 2026): https://arxiv.org/html/2611.00725v1
- Yang, Hou, Chen, Lv, Shang, Bao, "Trojan Horse: Automated Repository Poisoning against Coding Agents", arXiv 2610.23109v1 (16 Oct 2026): https://arxiv.org/html/2610.23109v1
- Liu, Hsu, Huang, Backes, Wen, Yu, "Trust Me, Import This: Dependency Steering Attacks via Malicious Agent Skills", arXiv 2605.09594v1 (10 May 2026): https://arxiv.org/html/2605.09594v1
- He, Chen, Qian et al., "When Context Gets Root: Privilege Escalation in LLM Harnesses", arXiv 2608.27299v1 (27 Aug 2026): https://arxiv.org/html/2608.27299v1
- Day, Yadlapalli et al., "Workspace Topology as an Attack Vector in Agentic Coding Assistants", arXiv 2608.14876v1 (14 Aug 2026): https://arxiv.org/pdf/2608.14876v1
- Luo, Zhang, Lu et al., "Your Harness is Not Secure: Benchmarking Real-world Threat of Command Line Interface Agent" (AdvCLI), arXiv 2510.06607v3 (21 Aug 2026): https://arxiv.org/html/2510.06607v3. The HKUST repository record of an earlier title, "Your Cursor is Not Secure" (OpenAlex W7204018069), is the same work and is not counted separately.

New primary sources: 20

(The IssueTrojanBench software record, 10.5281/zenodo.19245678, is cited but not counted: it belongs to the known r17 paper.)

## Unreachable

- U03607, "Planted Text Steers the Localisation Stage of a Coding Agent" (Kaggle writeup, https://doi.org/10.34740/kaggle/w/126021): the page renders its content by script, and the saved copy holds only the title. A web search found no other primary copy. Unverified, not read.
- U08329: the HKUST repository record is closed access (no PDF). Only the OpenAlex metadata was read. It is treated as the same work as U01052.

## Not covered

- U04288: the paper "How Credentials Leak from 'Safe' LLM Coding Agents" is under review, and no public copy was found. Its run files (transcripts and per-cell counts) were not downloaded, so no rates are reported. A second Zenodo record of the same run data (10.5281/zenodo.22737462) appeared in search results and was not opened.
- U00574 RedCodeAgent: per-product attack success and rejection rates for Cursor, Codeium and MetaGPT are in a table that the PDF text extraction garbles, so they are not quoted.
- U01283 MOSAIC-Bench: the arXiv abstract page says reviewers approve 25.8% of the vulnerable diffs; the v2 PDF says 24.8%. Only the PDF figure is used.
- U01883: per-cell detection counts (Table 2 and the harness ablation, such as 10/10 against 9/30) are not quoted because the table text is interleaved. Only the stated findings are used.
- U01052 AdvCLI: per-agent rates for Claude Code, Gemini CLI and Cursor are not reported, because the work measures malicious user requests, which are outside group F.
- U02635: the per-agent table of capability coverage and the downstream comparison against direct injection and IssueTrojanBench (20/58) are left out, apart from the headline figures.
- No other leads were followed. This run read only the fixed list.
