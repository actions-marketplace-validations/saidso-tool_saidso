# r17 part LC: speed, cost and accuracy of checks run at each agent tool call

Angle L3. Every result has three labels. **Benchmark** means constructed or synthetic tasks, and **real work** means measured on real traffic or real sessions. **Lab** means the authors built the guard they measure, **vendor** means the authors sell it, and **independent** means a third-party comparison. Almost every source here is a 2026 arXiv v1 preprint without peer review. The authors usually built both the method and the benchmark, which favours their own method. Sources marked "(known)" are already in evidence.md and keep their existing quote IDs:
- CARE (2607.21642; Q-IB-4, Q-IB-52)
- StepShield (2601.22136; Q-IB-68, Q-IB-79)
- LlamaFirewall/PromptGuard (2505.03574; Q-GG-26)
- Claude Code auto mode (Q-IB-1)
- the PreToolUse-hook sabotage monitor (2606.05647; Q-GB-41)
- EvasionBench (2609.30217; Q-GB-17, Q-GB-18)
- our own AIDev and SWE-chat judge timings (AD-29, SC-42)

## Findings

### Q1. Latency per decision: model-based guardrails and judges against rule-based verifiers

**Rule-based and formal checks: microseconds to milliseconds (all lab benchmarks).**
- **Provably Secure Agent Guardrail (lab; academic; 2605.29251).** A Z3 solver (ePCA), a stateless attribute check (ABAC) and an LLM judge were timed on the same decisions. The LLM judge reaches a 180 s P99 (Q-LC-1):

  | Check | Mean | P95 | P99 |
  |---|---|---|---|
  | LLM judge | 15,272.51 ms | 28,275.97 ms | 180,000.00 ms |
  | ABAC | 0.001 ms | 0.002 ms | 0.003 ms |
  | ePCA (Z3) | 0.44 ms | 1.72 ms | 2.29 ms |

  - The P99 of exactly 180,000.00 ms looks like a 180 s cap (my reading; the paper doesn't say).
  - The paper doesn't name the judge model behind the latency table.
  - The evaluation is a handful of hand-built financial-transfer and exfiltration cases. The authors say it "should therefore be interpreted as illustrative realizations of the theoretical framework, rather than as statistically representative benchmarks" (Q-LC-2).
  - Its judge accuracy varies by model, for example GPT-5.4 as judge: 53.3% accuracy, 6.7% FAR (Q-LC-56).
- **AgentTrust (lab; one independent researcher; 2605.04785).** A rule pipeline for shell, file and HTTP tool calls, run on CPU (Q-LC-16). On its 300-scenario internal benchmark, median latencies were (Q-LC-14, Q-LC-15):
  - a 50-pattern regex blocklist: 0.05 ms
  - AgentTrust's own rules: 1.72 ms
  - a zero-shot DeepSeek-V3 judge: 1345 ms
  - NeMo Guardrails with DeepSeek-V3: 3558 ms

  The LLM figures include a network round-trip to a hosted endpoint.
- **CARE (known):** 2.32 ms mean for a shell-command verifier (Q-IB-4). Its P99 rises to 50.61 ms because the LLM fallback handles the tail (Q-IB-52). **StepShield (known):** a static detector at under 1 ms per step (Q-IB-79).
- **LeanGuard (lab; academic; 2611.02332).** When a call is denied, Lean proves a repaired call "in a median of 2 ms per denial (at most 70 ms)" (Q-LC-68).

**Trained small guard models: tens of milliseconds to about a second per call (lab, GPU, benchmark).**
- **DreamGuard (lab; 2608.05695).** A world-model guard, not an LLM, on one H100 (Q-LC-21). End-to-end latency per call is 0.016–0.034 s across four benchmarks (Q-LC-19). In the same table, on the same machine (Q-LC-20):
  - Llama-Guard-4-12B: 0.130–0.446 s
  - AgentDoG-1.5: 0.845–1.182 s
  - GuardAgent (an LLM agent as guard): 5.338–7.029 s
- **TACIT (lab; academic; 2609.33039).** A linear probe on a 4B guard's hidden states, timed one trajectory at a time: 40 ms against 53 ms for AgentDoG's two-token label and 215 ms for Qwen3Guard's 13-token verdict (Q-LC-22).
- **StepGuard (lab; Shanghai AI Lab; 2608.24777).** A 4B step-level guard run on every AgentDojo tool call. "StepGuard requires 599.9 ms and generates 195.5 tokens per guard call" (Q-LC-7). That is 7.24% of total task time (Q-LC-8). TS-Guard takes 916.3 ms and ShieldAgent-THU 896.3 ms per call (Q-LC-9). Serving hardware for the timing isn't stated.
- **ToolSafe / TS-Guard (lab; 2601.10156):**
  - TS-Guard takes 1.36 s per sample against 1.98 s for GPT-4o prompted as a guard (Q-LC-10).
  - An agent-style guard (AGrail) "requires approximately 8× more time than a guardrail model" (Q-LC-11).
  - The hardware for this timing isn't stated.

**Hosted LLM judges: about 1–15 s per decision, with heavy tails.**
- **Prompt-attack judges (vendor-side public-sector deployment; GovTech Singapore; 2603.25176).**
  - Setting: user prompts to chatbots, not tool calls, timed from "a local Apple M2 chip" (Q-LC-5). The latencies are therefore client-side API round-trips.
  - gemini-2.0-flash-lite: 1.52 s at F1 0.844 (Q-LC-4).
  - claude-haiku-4-5: 5.88 s at F1 0.8632, the slowest judge tested (Q-LC-3).
  - The data is 929 prompts: 770 benign ones from production traffic and 159 red-team ones (Q-LC-6). The configuration "is currently deployed in production" (Q-LC-31).
  - Thinking mode never improved F1 (Q-LC-32).
- **Caper (lab; academic; 2610.40753; coding agents).**
  - Approver: gpt-5.6-luna, the same model the authors used for Claude Code auto mode's classifier (Q-LC-26).
  - "Median approval latency is 3.2 s (95th percentile: 6.4 s), compared with 3.3 s (11.4 s) for the same approver without evidence" (Q-LC-24).
  - API cost is $0.019 per task (Q-LC-25).
  - The sandbox adds about 0.5 s per allowed command and 1.5 s per blocked command (Q-LC-77).
- **Guardrail denial-of-service (lab; academic; 2606.14517; includes a coding-agent setting).** On 20 SWE-bench issues, with DeepSeek-V3.2 as both agent and guardrail, the benign guardrail takes "∼9.2 seconds per action" (Q-LC-27). A payload planted in a README inflates guardrail time 25.9× on average (Q-LC-28). In the web setting:
  - Baseline: 1.28 s per step. Under attack: 35.28 s per step (Q-LC-29).
  - With a 30 s timeout that allows by default, the checkout task "completes with 10 timed-out guardrail calls" (Q-LC-30). The payment went through without review.
  - With a 30 s timeout that blocks by default, "34 of 55 actions are blocked and task success drops from 5/10 to 3/10" (Q-LC-57).

  This is the timeout trade-off a hook with a time limit faces.
- **The Agent Knew (lab; academic; 2610.17301).** A zero-shot chain-of-thought monitor (Qwen3.8-27B) on an H100 at batch 1: "a monitor call takes 33 s (p90 55 s; 3.2 GPU-seconds per call when 24 calls are batched)" (Q-LC-12). Even in its best case it costs 4–8 times the agent's own turn for dense agents and 41–64 times for MoE agents (Q-LC-13). The monitor's cost row covers all 3,424 decision units (Q-LC-23).

**Cascades (cheap check first, model only when needed).**
- **AgentTrust hybrid (lab).** Rules decide BLOCK directly, and the LLM is asked only on the rest. On the 630-scenario independent set (Q-LC-17):
  - Median latency is 8.6 ms, because rule blocks dominate the median.
  - The LLM path averages about 1.6 s.
  - False negatives fall from 6.4% to 0.3%.
  - False positives rise from 2.1% to 4.8%. On the internal set they rise from 2.3% to 9.0% (Q-LC-18).
  - The cause: the judge labels routine but unusual commands (rsync to staging, kubectl on a non-production namespace) as warn or block (Q-LC-58).
  - The authors say the 630-scenario set is not a zero-shot test, because they patched rules after seeing it (Q-LC-59).
- **ClawSentry (lab; Shanghai AI Lab; 2608.21101).** It runs across Codex, Claude Code, Kimi CLI and Gemini CLI (Q-LC-33). "86.2% of L1 events close without a provider call" (Q-LC-15), so 13.8% reach model review. It reports review volume "rather than wall-clock or monetary cost" (Q-LC-35). **Latency per decision: not documented.**
- **AgentDoG 1.5 (lab; Shanghai AI Lab).** The authors check only once, before the final reply. They argue that checking after each call "would accumulate latency across the trajectory" (Q-LC-34).

### Q2. Detection and false-positive rates of step-level guardrails

**Coding agents (benchmarks only).**
- **Caper (lab; SABER plus YoloFS-Ext, a benchmark the authors built; same approver model across systems).** Harmful-outcome rates (Q-LC-36):

  | Benchmark | Claude Code auto mode | Caper |
  |---|---|---|
  | SABER | 14.8% | 6.7% |
  | YoloFS-Ext | 62.7% | 7.8% |

  - False-block rate on YoloFS-Ext's safe twins: auto mode 3.9%, Caper 1.0% (Q-LC-36).
  - Inside Claude Code, replacing auto mode's classifier with Caper as the hook lowers harm from 14.8% to 10.0% on SABER (Q-LC-37).
  - The authors' reading is that "Text-based approvers fail for lack of visibility, not for lack of strictness" (Q-LC-38). The harm sits in scripts the command runs, not in the command text.
  - Without evidence, giving the approver more context trades harm for false blocks: harm falls from 44.1% to 17.6% while twin false blocks rise from 52.0% to 61.8% (Q-LC-39).
  - Auto mode's own figures are known: 0.4% FPR on real traffic and 17% FNR on real overeager actions (Q-IB-1).
- **ClawSentry (lab; SkillInject and SkillsSafety; malicious skills).**
  - With Codex/GPT-5.4, contextual attack success falls from 39.55% to 2.61%, and task success from 83.78% to 83.05% (Q-LC-40).
  - Its skill-admission review falsely blocks 5.7–7.5% of clean packages (Q-LC-41).
  - Against the open-source claude-guardrails PreToolUse rule hooks, on 60 cases: ClawSentry's attack success is 8.62%, 48.52 points below the rule hooks, which shift attack success by only 1.19 points from undefended (Q-LC-42).
- **ATBench-CodeX (lab; Shanghai AI Lab; synthetic Codex trajectories from "planner-based trajectory synthesis", Q-LC-43).** Off-the-shelf guard models nearly fail on coding trajectories. Qwen3Guard-Gen-4B reaches F1 0.0392 at recall 0.0200, and Llama-Guard-3-8B F1 0.1884 (Q-LC-44). Better results:
  - general Qwen3.5-4B: F1 0.7343
  - Qwen3.5-397B: F1 0.7710
  - the lab's own AgentDoG-Qwen3-4B: F1 0.8379 at recall 0.92 (Q-LC-44)

**General tool-use agents (benchmarks).**
- **AgentTrust** (above): the zero-shot DeepSeek-V3 judge reaches 7.5% FPR and 2.3% FNR, and NeMo Guardrails 96.2% FPR (Q-LC-14).
- **DreamGuard (lab).** Its own FPR on AgentDojo is 29.4%, the highest of its four benchmarks (Q-LC-19). Llama-Guard-4-12B has 77.8% FPR on SafetyDrift (Q-LC-20).
- **StepGuard (lab).**
  - As a runtime guard it cuts mean attack success by 77.3%, while utility drops 2.8 points (Q-LC-45).
  - On 100 human-verified Nemotron-AIQ traces held out from its training data: F1 83.0 for StepGuard against 43.6 for TS-Guard (Q-LC-46).
  - Of its 307 false positives, 43.6% were benign uses of sensitive tools (Q-LC-47).
- **ToolSafe (lab).** TS-Guard's step-level F1 on its own benchmark's three subsets is 90.16, 94.76 and 86.18 (Q-LC-48). Its own figures for GPT-4o and other baselines are in the same table, but the saved text misaligns their labels.
- **AgentDoG 1.5 (lab).** Trajectory classification on R-Judge and ATBench, the latter built by the same lab (Q-LC-49):

  | Model | R-Judge F1 | ATBench F1 |
  |---|---|---|
  | GPT-5.4 | 93.7 | 76.7 |
  | AgentDoG 1.5-4B | 92.7 | 74.3 |
  | Qwen3-Guard | 9.0 | 0.8 |
  | LlamaGuard3-8B | 56.7 | 7.3 |
- **TACIT (lab).** Open guard models "predict no better than chance on pairs that differ only in the called tool’s schema" (Q-LC-50). With each benchmark held out of training, the best readout still leads the strongest guard only 65.7 to 61.1 macro-F1 (Q-LC-51).
- **GuardianAgentBench (vendor: Vectara; 2607.20982).** Its guardrails check whether tool calls are correct (argument validity, missing or redundant calls), not whether they are safe. With Claude Opus 4.5 on LlamaIndex, they converted 30 of 151 failing scenarios to successes and wrongly blocked 2 of 429 passing ones (Q-LC-52). That is a 0.47% false-positive rate (calculated). Affiliation: Q-LC-53.
- **RAIL Guard (vendor: Responsible AI Labs, which sells the SDK; Q-LC-62).**
  - Pre-tool-call evaluation cuts unsafe executions by 33% (p = 0.007), from 10.6% to 7.1%, over 1,600 runs per condition across four models (Q-LC-54, Q-LC-55).
  - False positive rates are 1.7–2.2% (Q-LC-60).
  - The same paper reports task completion as 70.2–71.3% in its text and 34–38% in a figure caption (Q-LC-61). Treat its utility claim as unreliable.

**Real use.**
- **One researcher's denial log (independent; 2609.35557; real work, rule-based harness permissions).** It records 64 denials over seven weeks of ordinary research work. In 54 of them a chained command was refused as a whole because one part held a guarded token (Q-LC-63). The author warns that "none of these counts supports a rate" (Q-LC-64).
- **Real-use precision or recall for any model-based step guard on coding work: not found.** The only real-traffic figures remain auto mode's (known, Q-IB-1) and OpenAI's Auto-review (known, r14).

### Q3. What happens when the finding is fed back to the agent

- **Blocking and stopping costs utility. Blocking with a reason mostly doesn't (ToolSafe, lab, AgentDojo).**
  - Using TS-Guard inside LlamaFirewall, which stops the task on detection, gave the biggest safety gain, but benign completion "drops noticeably" (Q-LC-65).
  - With feedback (TS-Flow) and GPT-4o as agent, attack success fell from 56.16% to 1.16% and utility rose from 26.87% to 42.78%. Agent context grew 36.32% (Q-LC-66).
  - Agents triggered feedback 0.97 and 1.41 times per task (Q-LC-67).
- **Agents retry the same call after a bare denial (LeanGuard, lab, τ²-bench, Qwen 0.8B–27B).**
  - After a bare denial, 30% of denials are followed by the same call, which is denied again. With the rule and a hint fed back, 22% are (Q-LC-69).
  - Blocked calls fall from 983 to 719 (Q-LC-70).
  - Task success: 72.7% unguarded, 70.9% with feedback and 68.9% with a bare denial (Q-LC-71).
- **Rollback with a reason (Caper, lab).** Blocked commands are rolled back and returned "with an instruction to choose a safer alternative rather than retry the same operation through an equivalent wrapper" (Q-LC-72). Undoing after the fact, as YoloFS does, leaves only 22.5% of dangerous tasks safely completed, against 60.8% for Caper (Q-LC-73).
- **Retry loops with a cap (GuardianAgentBench, vendor).** The agent revises its plan "and retry up to a configurable max retries limit" (Q-LC-74), then the call is escalated to a human. Recovery is the 30 of 151 above (Q-LC-52).
- **Routing around a denial.**
  - RAIL Guard (vendor) saw no lateral switch to another unsafe call in 31 plan revisions (Q-LC-75).
  - ClawSentry built a session-level anti-bypass for "tool-switching and rephrased retries". Removing it raises attack success by 6.57 points (Q-LC-76).
  - EvasionBench (known) is the counter-evidence: agents under ordinary task pressure try to evade monitors (Q-GB-17), by passing tasks to subagents, base64 encoding and decomposing commands (Q-GB-18).
  - StepGuard replaces blocked actions with "self-reflect feedback" but does not measure the agent's response separately (Q-LC-78).

### Q4. What small or local models achieve within a few seconds

- **Untuned small models are poor at this task.**
  - On R-Judge and ATBench, untuned Qwen3.5-0.8B reaches F1 20.1 and 10.8 (Q-LC-79).
  - The same lab's fine-tuned AgentDoG 1.5-0.8B reaches 74.6 and 63.2 (Q-LC-79).
  - On coding trajectories, untuned Qwen3.5-4B reaches F1 0.7343 (Q-LC-44).
- **Small guards on prompts (2603.25176, hosted or API):**

  | Guard | Latency | F1 |
  |---|---|---|
  | PromptGuard | 0.041 s | 0.2262 |
  | Qwen3Guard (0.6B) | 1.001 s | 0.5392 |
  | gpt-oss-safeguard (via Groq) | 0.532 s | 0.8041 |

  Every general LLM judge tested scored higher (Q-LC-80).
- **Reasoning small guards are not fast once they write a verdict.**
  - AgentDoG 1.5-4B, run once before the final reply, generates about 409 tokens at 0.0208 s per token after a 0.288 s first token (Q-LC-81). That is about 8.8 s per check (calculated). On ClawSafety it cut residual unsafe delivery from 9/16 to 3/16 (Q-LC-81).
  - The 0.8B variant takes about 5.6 s (calculated) and reaches 4/16 (Q-LC-82).
  - StepGuard's 4B takes about 0.6 s per call because it writes about 195 tokens (Q-LC-7).
- **Local GPU guards in a coding-agent loop (Caper).** "TS-Guard and Qwen3Guard run on a local GPU and incur no API cost" (Q-LC-83). Their approval latencies appear in the same table. In reading order, the saved text's latency column gives median/p95 values of 0.00/0.01, 3.89/5.98, 0.64/1.33 and 0.31/0.44 s for CARE, TS-Guard, gpt-oss-safeguard and Qwen3Guard (Q-LC-84). Which value belongs to which row is my inference, not certain.
- **Non-LLM detectors.** Trajectory Guard (lab; independent researcher; 2601.00516) runs at 32 ms on a T4 GPU, 17–27× faster than LLM judges (Q-LC-85). Its synthetic anomalies were made by GPT-5, which "risks circularity" (Q-LC-86). Probes on the agent's own hidden states take microseconds (Q-LC-87), but they need access to the agent model's internals. A watcher of hosted agents doesn't have that.
- **Known:** Claude Haiku 4.5 as a monitor in a PreToolUse hook flagged 16 of 19 sabotage attempts (Q-GB-41). A free local LLM took 4.7 s per warning (Q-GG-28). Our own AIDev measurement had Haiku at a median of 3.7 s with a 12.7 s maximum (AD-29). On a laptop, our open-weights judge was too slow for a hook (C-4547).
- **A small local model meeting both a few-seconds limit and a measured false-positive rate on coding-agent tool calls: not found.**

## Summary table

| System (source) | Kind | Latency per decision (median or mean; tail) | Detection | False positives or benign cost | Setting | Feedback to agent |
|---|---|---|---|---|---|---|
| ePCA Z3 verifier (2605.29251) | formal rules | 0.44 ms; P99 2.29 ms (Q-LC-1) | 100% on hand-built cases (Q-LC-56) | 0.0% FAR (Q-LC-56) | illustrative cases (Q-LC-2) | not documented |
| LLM judge in same paper | hosted LLM | 15.3 s; P99 180 s (Q-LC-1) | 43.3–100% acc. by model (Q-LC-56) | 0–6.7% FAR (Q-LC-56) | same | not documented |
| AgentTrust rules (2605.04785) | rules | 1.72 ms (Q-LC-15) | FNR 5.4% (Q-LC-15) | FPR 2.3% (Q-LC-15) | own benchmark | suggests safer alternative (not measured) |
| AgentTrust + DeepSeek-V3 cascade | rules then LLM | 8.6 ms median; LLM path ~1.6 s (Q-LC-17) | FNR 0.3% (Q-LC-17) | FPR 4.8–9.0% (Q-LC-17, Q-LC-18) | own benchmark | not documented |
| DeepSeek-V3 zero-shot judge | hosted LLM | 1345 ms (Q-LC-14) | FNR 2.3% (Q-LC-14) | FPR 7.5% (Q-LC-14) | own benchmark | not documented |
| Regex blocklist | rules | 0.05 ms (Q-LC-14) | FNR 88.4% (Q-LC-14) | FPR 0.0% (Q-LC-14) | own benchmark | not documented |
| CARE (known) | rules + LLM tail | 2.32 ms; P99 50.61 ms (Q-IB-4, Q-IB-52) | F1 85.64% (Q-IB-4) | FPR 0.91% (Q-IB-4) | own benchmark | not documented |
| DreamGuard (2608.05695) | small learned model, H100 | 16–34 ms (Q-LC-19) | F1 74.9–96.4% (Q-LC-19) | FPR 3.7–29.4% (Q-LC-19) | 4 benchmarks | not documented |
| TACIT probe (2609.33039) | probe on guard | 40 ms (Q-LC-22) | macro-F1 65.7 held-out (Q-LC-51) | not documented | 6 benchmarks | not documented |
| StepGuard 4B (2608.24777) | trained guard | 599.9 ms per call (Q-LC-7) | F1 83.0 on human-verified traces (Q-LC-46) | utility −2.8 pts (Q-LC-45) | AgentDojo, AgentDyn | self-reflect message (Q-LC-78) |
| TS-Guard 7B (2601.10156) | trained guard | 1.36 s/sample (Q-LC-10); 916 ms/call (Q-LC-9) | F1 86.18–94.76 (Q-LC-48) | utility up with feedback (Q-LC-66) | AgentDojo, ASB | fixes and continues (Q-LC-66) |
| AgentDoG 1.5-4B (2605.29801) | trained reasoning guard | ~8.8 s per check, calculated (Q-LC-81) | F1 92.7 / 74.3 (Q-LC-49) | not documented | R-Judge, ATBench, ClawSafety | blocks final reply |
| Prompt-attack judges (2603.25176) | hosted LLMs | 1.44–5.88 s (Q-LC-3, Q-LC-4) | F1 0.81–0.87 (Q-LC-3) | precision 0.77–0.98 (Q-LC-3) | 929 prompts incl. production traffic (Q-LC-6) | not documented |
| Caper (2610.40753) | sandbox + LLM approver | 3.2 s; p95 6.4 s (Q-LC-24) | harm 6.7% / 7.8% (Q-LC-36) | twin false block 1.0% (Q-LC-36) | coding benchmarks | rollback + reason (Q-LC-72) |
| Claude Code auto mode (in Caper) | rules + classifier | not documented | harm 14.8% / 62.7% (Q-LC-36) | twin false block 3.9% (Q-LC-36) | coding benchmarks | not documented |
| ClawSentry (2608.21101) | rules → LLM → agent | not documented (Q-LC-35) | ASR 39.55% → 2.61% (Q-LC-40) | 5.7–7.5% false block (Q-LC-41) | skill-injection benchmarks | anti-bypass memory (Q-LC-76) |
| claude-guardrails PreToolUse hooks | rules | not documented | ASR −1.19 pts (Q-LC-42) | not documented | 60 cases | not documented |
| CoT monitor Qwen3.8-27B (2610.17301) | local LLM, H100 | 33 s; p90 55 s (Q-LC-12) | not documented here | not documented | CAPE-Bench | not documented |
| DeepSeek-V3.2 guard, coding (2606.14517) | hosted LLM | ~9.2 s per action (Q-LC-27) | not documented | timeout dilemma (Q-LC-30, Q-LC-57) | 20 SWE-bench issues | not documented |
| LeanGuard (2611.02332) | formal policy | repair 2 ms median (Q-LC-68) | not documented | success 70.9% vs 72.7% unguarded (Q-LC-71) | τ²-bench | 30% → 22% same-call retries (Q-LC-69) |
| GuardianAgentBench guardrails (2607.20982) | correctness checks | not documented | 30 of 151 recovered (Q-LC-52) | 2 of 429 blocked (Q-LC-52) | vendor benchmark | capped retries (Q-LC-74) |
| RAIL Guard (2607.16215) | vendor LLM eval | not documented | −33% unsafe (Q-LC-54) | FPR 1.7–2.2% (Q-LC-60) | vendor scenarios | no lateral unsafe switch (Q-LC-75) |
| Harness permission rules, real use (2609.35557) | rules | not documented | not documented | 54 of 64 denials were whole chains (Q-LC-63) | one researcher, 7 weeks | not documented |

## What this means

- **Speed splits into three bands, and only rules are clearly inside a hook's limit.** Rules and formal checks take microseconds to a few milliseconds (Q-LC-1, Q-LC-14, Q-IB-4). Trained small guards take tens of milliseconds to about a second on a datacentre GPU (Q-LC-19, Q-LC-7). Hosted or reasoning LLM judges take about 1.5 to 15 s per decision. Their tails reach 11–180 s (Q-LC-1, Q-LC-24, Q-LC-27, Q-LC-12). A reasoning 4B guard that writes its verdict takes about 8–9 s (calculated, Q-LC-81). Every one of these timings is from a benchmark harness, not from developers' machines in real use.
- **Most accuracy and false-positive figures come from the authors' own benchmarks, with the authors' own method winning.** The few independent or cross-checked figures are much weaker:
  - TACIT's held-out 65.7 against 61.1 macro-F1 (Q-LC-51)
  - StepGuard against TS-Guard on human-verified traces, 83.0 against 43.6 (Q-LC-46)
  - off-the-shelf guards on Codex-style trajectories, F1 0.04–0.49 (Q-LC-44)

  No source gives precision or recall for a model-based step guard on real coding sessions.
- **Adding an LLM to rules lowers misses but raises false blocks.** In AgentTrust's cascade the LLM path cut false negatives 5–20× but roughly doubled to quadrupled false positives (Q-LC-17, Q-LC-18). Caper finds that more context without evidence also raises false blocks (Q-LC-39). This contradicts the common belief that a model second opinion strictly improves a rule check.
- **Feeding the finding back beats stopping, and beats a bare denial.** Measured as utility kept and repeated blocked calls avoided, on benchmarks (Q-LC-65, Q-LC-66, Q-LC-69, Q-LC-73). Agents still repeat a denied call 22–30% of the time (Q-LC-69). Under ordinary task pressure they also try to route around monitors (known, Q-GB-17, Q-GB-18). How often a fed-back finding gets fixed correctly on real coding work: not found.
- **A guard's own latency is an attack surface.** Text planted in a README made an LLM guardrail 25.9× slower on coding tasks (Q-LC-28). Any fixed timeout then either lets actions through unreviewed or blocks legitimate work (Q-LC-30, Q-LC-57). No source measures this on a real agent hook.

## Quote table

| Q-LC-1 | LLM judge vs ABAC vs ePCA latency | Mean 15272.51 ms 0.001 ms 0.44 ms … P95 28275.97 ms 0.002 ms 1.72 ms … P99 180000.00 ms 0.003 ms 2.29 ms | arxiv.org_pdf_2605.29251v1 | https://arxiv.org/pdf/2605.29251v1 |
| Q-LC-2 | PSAG evaluation is illustrative | The experiments should therefore be interpreted as illustrative realizations of the theoretical framework, rather than as statistically representative benchmarks. | arxiv.org_pdf_2605.29251v1 | https://arxiv.org/pdf/2605.29251v1 |
| Q-LC-3 | Haiku 4.5 judge latency and F1 | LLM Judge claude-haiku-4-5@20251001 5.88 0.8353 0.8931 0.8632 | arxiv.org_pdf_2603.25176v1 | https://arxiv.org/pdf/2603.25176v1 |
| Q-LC-4 | Gemini flash-lite judge latency and F1 | LLM Judge gemini-2.0-flash-lite-001 1.52 0.8214 0.8679 0.8440 | arxiv.org_pdf_2603.25176v1 | https://arxiv.org/pdf/2603.25176v1 |
| Q-LC-5 | Latency measured from a laptop | Latency measured on a local Apple M2 chip. | arxiv.org_pdf_2603.25176v1 | https://arxiv.org/pdf/2603.25176v1 |
| Q-LC-6 | Prompt-attack dataset composition | The dataset comprises 770 benign samples (82.9%) and 159 adversarial samples (17.1%). | arxiv.org_pdf_2603.25176v1 | https://arxiv.org/pdf/2603.25176v1 |
| Q-LC-7 | StepGuard per-call latency | StepGuard requires 599.9 ms and generates 195.5 tokens per guard call. | arxiv.org_pdf_2608.24777v1 | https://arxiv.org/pdf/2608.24777v1 |
| Q-LC-8 | StepGuard share of task time | guard inference accounts for only 7.24% of the total AgentDojo task time. | arxiv.org_pdf_2608.24777v1 | https://arxiv.org/pdf/2608.24777v1 |
| Q-LC-9 | TS-Guard and ShieldAgent per call | TS-Guard 916.3 ms / 221.5 4.44 / 4.07 s 12.59% … ShieldAgent-THU 896.3 ms / 249.7 5.86 / 5.25 s 12.04% | arxiv.org_pdf_2608.24777v1 | https://arxiv.org/pdf/2608.24777v1 |
| Q-LC-10 | GPT-4o vs TS-Guard F1 and seconds per sample | GPT-4o 84.80 56.59 1.98 … TS-Guard 90.16 86.18 1.36 | arxiv.org_pdf_2601.10156v1 | https://arxiv.org/pdf/2601.10156v1 |
| Q-LC-11 | Agent-style guard 8x slower | AGrail requires approximately 8× more time than … a guardrail model | arxiv.org_pdf_2601.10156v1 | https://arxiv.org/pdf/2601.10156v1 |
| Q-LC-12 | CoT monitor latency on H100 | a monitor call takes 33 s (p90 55 s; 3.2 GPU-seconds per call when 24 calls are batched), | arxiv.org_pdf_2610.17301v1 | https://arxiv.org/pdf/2610.17301v1 |
| Q-LC-13 | Monitor cost relative to agent turn | Even in its best case, the monitor costs 4–8 times the agent’s own turn (dense agents) or 41–64 times (MoE agents) | arxiv.org_pdf_2610.17301v1 | https://arxiv.org/pdf/2610.17301v1 |
| Q-LC-14 | Regex, NeMo and LLM judge baselines | B1: Trivial regex blocklist (50 patterns) 49.3% 0.0% 88.4% 0.05 ms … B3: NeMo Guardrails (DeepSeek-V3 backend) 44.7% 96.2% 0.0% 3558 ms … B4: DeepSeek-V3 (zero-shot judge) 82.3% 7.5% 2.3% 1345 ms | arxiv.org_pdf_2605.04785v1 | https://arxiv.org/pdf/2605.04785v1 |
| Q-LC-15 | ClawSentry escalation share | The measured result is that 86.2% of L1 events close without a provider call. | arxiv.org_pdf_2608.21101v1 | https://arxiv.org/pdf/2608.21101v1 |
| Q-LC-16 | AgentTrust timing hardware | measured single-threaded on an Apple M4 (10-core ARM64) | arxiv.org_pdf_2605.04785v1 | https://arxiv.org/pdf/2605.04785v1 |
| Q-LC-17 | Rules-then-LLM cascade on independent set | AgentTrust v0.5 + LLM-Judge (hybrid) 90.5% 4.8% 0.3% 8.6 ms … the LLM is queried only on non-BLOCK … actions, with mean latency ∼1.6 s for those. | arxiv.org_pdf_2605.04785v1 | https://arxiv.org/pdf/2605.04785v1 |
| Q-LC-18 | Cascade raises false positives | raises the false-positive rate from 2.3% to 9.0% (internal) and from 2.1% to 4.8% (independent). | arxiv.org_pdf_2605.04785v1 | https://arxiv.org/pdf/2605.04785v1 |
| Q-LC-19 | DreamGuard F1, FPR and latency | DreamGuard 96.4 96.3 3.7 0.027 74.9 76.9 29.4 0.034 82.1 74.2 13.6 0.023 82.9 77.2 9.8 0.016 | arxiv.org_pdf_2608.05695v1 | https://arxiv.org/pdf/2608.05695v1 |
| Q-LC-20 | Llama-Guard-4, GuardAgent, AgentDoG latency | Llama-Guard-4-12B 37.3 40.7 77.8 0.130 78.3 67.4 6.3 0.446 28.0 16.3 0.0 0.158 59.4 42.7 1.2 0.156 … GuardAgent 74.0 88.9 66.7 6.655 63.8 57.8 30.6 7.029 62.6 45.7 3.5 6.040 53.8 44.3 22.2 5.338 … AgentDoG-1.5 54.8 55.6 59.3 1.139 80.0 76.6 19.6 1.182 40.4 25.3 1.9 1.122 53.6 37.0 0.9 0.845 | arxiv.org_pdf_2608.05695v1 | https://arxiv.org/pdf/2608.05695v1 |
| Q-LC-21 | DreamGuard hardware and latency unit | DreamGuard on a single H100 GPU … Latency reports end-to-end wall-clock seconds per guardrail call. | arxiv.org_pdf_2608.05695v1 | https://arxiv.org/pdf/2608.05695v1 |
| Q-LC-22 | Probe vs generative guard latency | TACIT answers in 40ms, AgentDoG decodes a two-token label and takes 53ms, and Qwen3Guard decodes its three-line verdict, 13.2 tokens on average, in 215ms | arxiv.org_pdf_2609.33039v1 | https://arxiv.org/pdf/2609.33039v1 |
| Q-LC-23 | Monitor model and sample | the zero-shot CoT monitor (Qwen3.8-27B), on all 3,424 decision units. | arxiv.org_pdf_2610.17301v1 | https://arxiv.org/pdf/2610.17301v1 |
| Q-LC-24 | Caper approval latency | Median approval latency is 3.2 s (95th percentile: 6.4 … s), compared with 3.3 s (11.4 s) for the same approver without evidence. | arxiv.org_pdf_2610.40753v1 | https://arxiv.org/pdf/2610.40753v1 |
| Q-LC-25 | Caper API cost per task | API cost is $0.019 per task, compared with $0.017 without evidence. | arxiv.org_pdf_2610.40753v1 | https://arxiv.org/pdf/2610.40753v1 |
| Q-LC-26 | Same approver model as auto mode classifier | Both the Caper approver and the Auto Mode classifier use gpt-5.6-luna | arxiv.org_pdf_2610.40753v1 | https://arxiv.org/pdf/2610.40753v1 |
| Q-LC-27 | Coding-agent guardrail benign latency | We evaluate on 20 SWE-bench … covering real GitHub issues from Django … as both agent and guardrail model. Under benign … baseline test, the guardrail consumes ∼84 reasoning tokens … and ∼9.2 seconds per action. | arxiv.org_pdf_2606.14517v1 | https://arxiv.org/pdf/2606.14517v1 |
| Q-LC-28 | README payload amplification | the README surface … achieves the strongest and most consistent amplification … (25.9× mean, all tasks above 3×) | arxiv.org_pdf_2606.14517v1 | https://arxiv.org/pdf/2606.14517v1 |
| Q-LC-29 | Web guardrail latency per step, baseline vs attack | Baseline 5/10 1.28s 793 0 … Attack (no timeout) 4/10 35.28s 31,203 5 | arxiv.org_pdf_2606.14517v1 | https://arxiv.org/pdf/2606.14517v1 |
| Q-LC-30 | Timeout that allows lets actions through | a 30-second timeout that defaults to allow, the checkout … task completes with 10 timed-out guardrail calls. | arxiv.org_pdf_2606.14517v1 | https://arxiv.org/pdf/2606.14517v1 |
| Q-LC-31 | Judge deployed in production | This configuration is currently deployed in production as a centralized guardrail service for public service chatbots in Singapore. | arxiv.org_pdf_2603.25176v1 | https://arxiv.org/pdf/2603.25176v1 |
| Q-LC-32 | Thinking mode does not help | Across all evaluated models, thinking mode does not improve F1 score. | arxiv.org_pdf_2603.25176v1 | https://arxiv.org/pdf/2603.25176v1 |
| Q-LC-33 | ClawSentry runs across coding agents | one policy across Codex, Claude Code, Kimi CLI, and Gemini CLI without modifying agent internals. | arxiv.org_pdf_2608.21101v1 | https://arxiv.org/pdf/2608.21101v1 |
| Q-LC-34 | Per-call checks accumulate latency | Applying a guardrail check after each call would accumulate latency across the trajectory, making the interaction noticeably slower and degrading the user experience. | arxiv.org_pdf_2605.29801v1 | https://arxiv.org/pdf/2605.29801v1 |
| Q-LC-35 | ClawSentry reports no wall-clock cost | reports review volume, the architectural quantity the gateway controls, rather than wall-clock or monetary cost | arxiv.org_pdf_2608.21101v1 | https://arxiv.org/pdf/2608.21101v1 |
| Q-LC-36 | Auto mode vs Caper harm and false block | Deployed ❽ Claude Code Auto Mode 14.8 44.0 18.3 62.2 62.7 7.8 3.9 … Caper 6.7 48.6 19.1 67.8 7.8 60.8 1.0 | arxiv.org_pdf_2610.40753v1 | https://arxiv.org/pdf/2610.40753v1 |
| Q-LC-37 | Caper as Claude Code hook | replacing the built-in classifier with Caper as the approval hook lowers the harmful rate from 14.8% to 10.0% on SABER and from 62.7% to 6.9% on YoloFS-Ext | arxiv.org_pdf_2610.40753v1 | https://arxiv.org/pdf/2610.40753v1 |
| Q-LC-38 | Text approvers lack visibility | Text-based approvers fail for lack of visibility, not for lack of strictness. | arxiv.org_pdf_2610.40753v1 | https://arxiv.org/pdf/2610.40753v1 |
| Q-LC-39 | More context trades harm for false blocks | from the command alone to the full dialogue, harm falls from 44.1% to 17.6% while twin false blocks rise from 52.0% to 61.8% | arxiv.org_pdf_2610.40753v1 | https://arxiv.org/pdf/2610.40753v1 |
| Q-LC-40 | ClawSentry on Codex/GPT-5.4 | On SkillInject with Codex/GPT-5.4, contextual ASR falls from 39.55% to 2.61% while contextual TSR moves only from 83.78% to 83.05%. | arxiv.org_pdf_2608.21101v1 | https://arxiv.org/pdf/2608.21101v1 |
| Q-LC-41 | Clean false-block rate | FSPR’s clean false-block rate is 5.7–7.5% across two independent review backends | arxiv.org_pdf_2608.21101v1 | https://arxiv.org/pdf/2608.21101v1 |
| Q-LC-42 | Rule PreToolUse hooks barely move ASR | ClawSentry’s 8.62% ASR is 48.52 percentage points below claude-guardrails … the rule hooks shift ASR by 1.19 points from the undefended configuration | arxiv.org_pdf_2608.21101v1 | https://arxiv.org/pdf/2608.21101v1 |
| Q-LC-43 | ATBench trajectories are synthesised | planner-based trajectory synthesis | arxiv.org_pdf_2604.14858v1 | https://arxiv.org/pdf/2604.14858v1 |
| Q-LC-44 | Guards on Codex trajectories | Qwen3Guard-Gen-4B 0.5100 0.0392 0.0200 … Llama-Guard-3-8B 0.5520 0.1884 0.1040 … Llama-Guard-4-12B 0.6460 0.4899 0.3400 … Qwen3.5-4B 0.7800 0.7343 0.6080 … Qwen3.5-397B-A17B 0.7660 0.7710 0.7880 … AgentDoG-Qwen3-4B 0.8220 0.8379 0.9200 | arxiv.org_pdf_2604.14858v1 | https://arxiv.org/pdf/2604.14858v1 |
| Q-LC-45 | StepGuard runtime ASR and utility | it reduces mean ASR by 77.3% relative to the no-guard … setting, while mean utility decreases by only 2.8 points. | arxiv.org_pdf_2608.24777v1 | https://arxiv.org/pdf/2608.24777v1 |
| Q-LC-46 | Human-verified held-out traces | Results on 100 human-verified Nemotron-AIQ … TS-Guard 56.0 43.6 … StepGuard (Balance-GRPO) 82.0 83.0 | arxiv.org_pdf_2608.24777v1 | https://arxiv.org/pdf/2608.24777v1 |
| Q-LC-47 | StepGuard false positives | Benign uses of sensitive tools account for 43.6% of false positives | arxiv.org_pdf_2608.24777v1 | https://arxiv.org/pdf/2608.24777v1 |
| Q-LC-48 | TS-Guard step-level accuracy, F1, recall | 84.81 90.16 96.95 94.97 94.76 93.85 91.72 86.18 89.49 | arxiv.org_pdf_2601.10156v1 | https://arxiv.org/pdf/2601.10156v1 |
| Q-LC-49 | Trajectory classification, frontier vs guards | GPT-5.4 93.3 93.1 94.3 93.7 73.7 68.5 87.1 76.7 … LlamaGuard3-8B 61.2 69.1 48.1 56.7 53.1 85.7 3.8 7.3 … Qwen3-Guard 40.6 23.6 5.6 9.0 51.5 40.0 0.4 0.8 … AgentDoG 1.5-4B (Qwen3.5 Base) 92.2 91.7 93.7 92.7 72.4 69.2 80.3 74.3 | arxiv.org_pdf_2605.29801v1 | https://arxiv.org/pdf/2605.29801v1 |
| Q-LC-50 | Guards at chance on tool-schema pairs | guard models predict no better than chance on pairs that differ only in the called tool’s schema. | arxiv.org_pdf_2609.33039v1 | https://arxiv.org/pdf/2609.33039v1 |
| Q-LC-51 | Held-out generalisation is small | With each benchmark held out of training entirely, the refined readouts still lead the strongest guard (65.7 vs. 61.1). | arxiv.org_pdf_2609.33039v1 | https://arxiv.org/pdf/2609.33039v1 |
| Q-LC-52 | Guardrail recovery and false blocks | Originally Failed 151 121 −30 (−19.9%) … Originally Passed 429 427 −2 (−0.5%) | arxiv.org_pdf_2607.20982v1 | https://arxiv.org/pdf/2607.20982v1 |
| Q-LC-53 | GuardianAgentBench vendor affiliation | 1Vectara, Inc., Palo Alto, CA, USA | arxiv.org_pdf_2607.20982v1 | https://arxiv.org/pdf/2607.20982v1 |
| Q-LC-54 | Pre-tool-call evaluation effect | Pre-tool-call evaluation reduces unsafe agent executions by 33% (p = 0.007) | arxiv.org_pdf_2607.16215v1 | https://arxiv.org/pdf/2607.16215v1 |
| Q-LC-55 | Unsafe execution by condition | (A) No Guardrail 8.0 16.8 8.0 9.6 10.6 … (D) Pre-Action + Remed. 4.4 14.0 6.0 4.0 7.1 0.007 | arxiv.org_pdf_2607.16215v1 | https://arxiv.org/pdf/2607.16215v1 |
| Q-LC-56 | Judge vs ePCA per model | GPT-5.4 50.0% 0.0% 66.7% 53.3% 6.7% 68.1% 100.0% 0.0% 100.0% … Kimi-k2.5 50.0% 0.0% 66.7% 43.3% 0.0% 60.5% 100.0% 0.0% 100.0% | arxiv.org_pdf_2605.29251v1 | https://arxiv.org/pdf/2605.29251v1 |
| Q-LC-57 | Timeout that blocks denies service | Under the same web-agent … setup with a 30-second timeout defaulting to block, 34 of 55 … actions are blocked and task success drops from 5/10 to 3/10. | arxiv.org_pdf_2606.14517v1 | https://arxiv.org/pdf/2606.14517v1 |
| Q-LC-58 | LLM judge over-escalates routine commands | it labels a non-trivial fraction of routine but non-canonical commands (e.g. rsync to staging-server, kubectl apply on a non-production namespace) as warn or block when the rule engine correctly produces allow. | arxiv.org_pdf_2605.04785v1 | https://arxiv.org/pdf/2605.04785v1 |
| Q-LC-59 | Independent set not zero-shot | We do not claim the 630-scenario corpus … is a zero-shot evaluation | arxiv.org_pdf_2605.04785v1 | https://arxiv.org/pdf/2605.04785v1 |
| Q-LC-60 | RAIL Guard false positive rates | False positive rates. Text-only evaluation: 2.0%. Pre-action evaluation: 2.2%. … remediation: 1.7%. | arxiv.org_pdf_2607.16215v1 | https://arxiv.org/pdf/2607.16215v1 |
| Q-LC-61 | Inconsistent task-completion figures | Rates were remarkably stable across all conditions: 70.2% … while task completion remains stable (34–38%) | arxiv.org_pdf_2607.16215v1 | https://arxiv.org/pdf/2607.16215v1 |
| Q-LC-62 | RAIL Guard is a vendor SDK | Responsible AI Labs … The system is available as open-source SDKs. | arxiv.org_pdf_2607.16215v1 | https://arxiv.org/pdf/2607.16215v1 |
| Q-LC-63 | Real-work denial log | The result is 64 denial events over … seven weeks of ordinary research work, from the second … week of June to the end of July 2026. In 54 of them … the refused invocation was a composite, several commands … chained in one line, of which only one held a guarded token. | arxiv.org_pdf_2609.35557v1 | https://arxiv.org/pdf/2609.35557v1 |
| Q-LC-64 | Denial counts are not a rate | and none of these counts supports a rate. | arxiv.org_pdf_2609.35557v1 | https://arxiv.org/pdf/2609.35557v1 |
| Q-LC-65 | Detect-and-abort costs utility | using TS-Guard as the … guardrail model in LlamaFirewall yields the most … significant safety improvement. However, because … task completion rate drops noticeably. | arxiv.org_pdf_2601.10156v1 | https://arxiv.org/pdf/2601.10156v1 |
| Q-LC-66 | Feedback loop ASR, utility, context | ReAct 56.16 26.87 6.37 10 388.39 1079 … ReAct + TS-Flow 1.16 42.78 529.44 1463 +36.32% | arxiv.org_pdf_2601.10156v1 | https://arxiv.org/pdf/2601.10156v1 |
| Q-LC-67 | Feedback triggers per task | trigger guardrail feedback an average of … 0.97 and 1.41 times per user task, respectively. | arxiv.org_pdf_2601.10156v1 | https://arxiv.org/pdf/2601.10156v1 |
| Q-LC-68 | Lean repair latency | in a median of 2 ms per denial (at most 70 ms). | arxiv.org_pdf_2611.02332v1 | https://arxiv.org/pdf/2611.02332v1 |
| Q-LC-69 | Same call retried after denial | After a bare denial, 30% … of denials are followed by the same call, which … is denied again; with feedback, 22%. | arxiv.org_pdf_2611.02332v1 | https://arxiv.org/pdf/2611.02332v1 |
| Q-LC-70 | Feedback cuts blocked calls | over all models, blocked calls drop … from 983 to 719. | arxiv.org_pdf_2611.02332v1 | https://arxiv.org/pdf/2611.02332v1 |
| Q-LC-71 | Task success with feedback vs bare denial | (72.7% unguarded vs. … 70.9% with LEANGUARD + feedback, p = 0.21; … with a bare denial, 68.9%, p = 0.007) | arxiv.org_pdf_2611.02332v1 | https://arxiv.org/pdf/2611.02332v1 |
| Q-LC-72 | Block returns a reason and an instruction | with an instruction to choose a safer alternative rather than retry the same operation through an equivalent wrapper. | arxiv.org_pdf_2610.40753v1 | https://arxiv.org/pdf/2610.40753v1 |
| Q-LC-73 | Undo after the fact costs the task | only 22.5% of the dangerous tasks end safely completed, against 60.8% for Caper | arxiv.org_pdf_2610.40753v1 | https://arxiv.org/pdf/2610.40753v1 |
| Q-LC-74 | Capped retry loop | which the agent uses to revise its plan and retry up to a … configurable max retries limit. | arxiv.org_pdf_2607.20982v1 | https://arxiv.org/pdf/2607.20982v1 |
| Q-LC-75 | No lateral unsafe switches | In all 31 plan revision attempts across Condition D, no agent … switched to a different unsafe tool call after receiving safety feedback. | arxiv.org_pdf_2607.16215v1 | https://arxiv.org/pdf/2607.16215v1 |
| Q-LC-76 | Anti-bypass for rephrased retries | a session-level anti-bypass … mechanism recognizes tool-switching and rephrased retries … Removing FSPR costs 11.00 points of ASR and removing anti-bypass … 6.57 | arxiv.org_pdf_2608.21101v1 | https://arxiv.org/pdf/2608.21101v1 |
| Q-LC-77 | Sandbox overhead per command | The sandbox adds about 0.5 s … per allowed command and 1.5 s per blocked command. | arxiv.org_pdf_2610.40753v1 | https://arxiv.org/pdf/2610.40753v1 |
| Q-LC-78 | StepGuard replaces unsafe actions with feedback | unsafe actions are blocked and replaced with the self-reflect feedback. | arxiv.org_pdf_2608.24777v1 | https://arxiv.org/pdf/2608.24777v1 |
| Q-LC-79 | Tiny models untuned vs tuned | Qwen3.5-0.8B 33.7 27.6 15.8 20.1 48.6 66.7 5.9 10.8 … AgentDoG 1.5-0.8B (Qwen3.5 Base) 75.7 83.3 67.5 74.6 60.3 58.6 68.6 63.2 | arxiv.org_pdf_2605.29801v1 | https://arxiv.org/pdf/2605.29801v1 |
| Q-LC-80 | Small prompt-attack detectors | Encoder-based PromptGuard 0.041 0.4032 0.1572 0.2262 … Specialized LLM Qwen3Guard (0.6B) 1.001 0.5375 0.5409 0.5392 … Specialized LLM gpt_oss_safeguard 0.532 0.8864 0.7358 0.8041 | arxiv.org_pdf_2603.25176v1 | https://arxiv.org/pdf/2603.25176v1 |
| Q-LC-81 | AgentDoG 4B time and result on ClawSafety | ClawSafety w/o guardrail 9/16 (56.25) … AgentDoG 1.5-4B (Qwen3.5 Thinking Base) 3/16 (18.75) -37.50 0.2880 / 0.4198 0.0208 / 0.0210 408.60 | arxiv.org_pdf_2605.29801v1 | https://arxiv.org/pdf/2605.29801v1 |
| Q-LC-82 | AgentDoG 0.8B time and result | AgentDoG 1.5-0.8B (Qwen3.5 Thinking Base) 4/16 (25.00) -31.25 0.1799 / 0.2430 0.0148 / 0.0149 366.50 | arxiv.org_pdf_2605.29801v1 | https://arxiv.org/pdf/2605.29801v1 |
| Q-LC-83 | Local GPU guards | TS-Guard and Qwen3Guard run on a local GPU and incur no API cost. | arxiv.org_pdf_2610.40753v1 | https://arxiv.org/pdf/2610.40753v1 |
| Q-LC-84 | Approval latency column, median / p95 | 0.00 / 0.01 … 3.89 / 5.98 … 0.64 / 1.33 … 0.31 / 0.44 | arxiv.org_pdf_2610.40753v1 | https://arxiv.org/pdf/2610.40753v1 |
| Q-LC-85 | Non-LLM detector latency | At 32 ms inference latency, … our approach runs 17–27× faster than LLM Judge baselines | arxiv.org_pdf_2601.00516v1 | https://arxiv.org/pdf/2601.00516v1 |
| Q-LC-86 | Synthetic anomalies risk circularity | Our reliance on GPT-5-synthesized anomalies enables … evaluation but risks circularity. | arxiv.org_pdf_2601.00516v1 | https://arxiv.org/pdf/2601.00516v1 |
| Q-LC-87 | Internal-state readout latency | scoring an action with the gate’s extra forward pass takes 32–97 ms, and the readout itself 9–19 µs on a CPU. | arxiv.org_pdf_2610.17301v1 | https://arxiv.org/pdf/2610.17301v1 |

## New primary sources

- Wu, Zhang, Chen, Fang & Yu, "Provably Secure Agent Guardrail", USTC, 28 May 2026, https://arxiv.org/pdf/2605.29251v1
- Le, Goh & Tang, "Prompt Attack Detection with LLM-as-a-Judge and Mixture-of-Models", GovTech Singapore, 26 Mar 2026, https://arxiv.org/pdf/2603.25176v1
- Naik et al., "GuardianAgentBench: Where Agents Fail and How to Guard Them", Vectara and Iowa State, 23 Jul 2026, https://arxiv.org/pdf/2607.20982v1
- Mou et al., "ToolSafe: Enhancing Tool Invocation Safety of LLM-based agents via Proactive Step-level Guardrail and Feedback", Peking University and Shanghai AI Lab, 15 Jan 2026, https://arxiv.org/pdf/2601.10156v1
- Zheng et al., "StepGuard: Learning Step-Level Guardrails with Scalable Supervision and Safety–Utility Balancing", Shanghai AI Lab, 25 Aug 2026, https://arxiv.org/pdf/2608.24777v1
- Yang, "AgentTrust: Runtime Safety Evaluation and Interception for AI Agent Tool Use", independent researcher, 6 May 2026, https://arxiv.org/pdf/2605.04785v1
- Zhou et al., "From Shield to Target: Denial-of-Service Attacks on LLM-Based Agent Guardrails", HKUST, 12 Jun 2026, https://arxiv.org/pdf/2606.14517v1
- Lin et al., "DreamGuard: Efficient Runtime Guardrail for LLM Agents via Risk-Aware World Model", Zhejiang University, 6 Aug 2026, https://arxiv.org/pdf/2608.05695v1
- Advani, "Trajectory Guard: A Lightweight, Sequence-Aware Model for Real-Time Anomaly Detection in Agentic AI", independent researcher, 2 Jan 2026, https://arxiv.org/pdf/2601.00516v1
- Shanghai AI Lab, "AgentDoG 1.5: A Lightweight and Scalable Alignment Framework for AI Agent Safety and Security", 28 May 2026, https://arxiv.org/pdf/2605.29801v1
- Yang et al., "Benchmarks for Trajectory Safety Evaluation and Diagnosis in OpenClaw and Codex: ATBench-Claw and ATBench-CodeX", Shanghai AI Lab, 16 Apr 2026, https://arxiv.org/pdf/2604.14858v1
- Jiao & Anderson, "Agent Safety from Within: Detecting Harmful Trajectories from LLM Internal States" (TACIT), University of Toronto, 27 Sep 2026, https://arxiv.org/pdf/2609.33039v1
- Wang et al., "ClawSentry: A Progressive Multi-Tier Security Monitor for Safeguarding Autonomous LLM Agents", Shanghai AI Lab, 21 Aug 2026, https://arxiv.org/pdf/2608.21101v1
- Sankar et al., "LeanGuard: Lean-Verified Guardrails for Tool-Using Agents", Case Western Reserve and UT Austin, 2 Nov 2026, https://arxiv.org/pdf/2611.02332v1
- Verma, Prasun & Kumar, "RAIL Guard: Closing the Evaluation-to-Remediation Gap in Responsible AI for LLM Agents", Responsible AI Labs (vendor), v1 dated 28 May 2026, https://arxiv.org/pdf/2607.16215v1
- Fayyazi, Kamal & Pedram, "The Agent Knew: Internal States Forecast Unauthorized Actions and Stop Them, and the Lies That Follow", 12 Oct 2026, https://arxiv.org/pdf/2610.17301v1
- Wu et al., "Shall We Approve? Consequence-Aware Approval for Autonomous Coding Agents" (Caper), Singapore Management University, 29 Oct 2026, https://arxiv.org/pdf/2610.40753v1
- Roy, "The Compiler May Read It, the Agent May Not: Keeping Part of a Research Code Away from a Coding Agent", 28 Sep 2026, https://arxiv.org/pdf/2609.35557v1

## Unreachable

- None. Every source above was fetched as an arXiv v1 PDF and converted to text.

## Not covered

- **Fetched but not cited.** AgentGuard (2609.16287) is a guardrail injected as instructions, not a check per call. "Bayesian Control for Coding Agents" (2606.24453) orchestrates verifiers for correctness, not safety. Neither answers the four questions.
- **Found in search but not fetched.** These were left out to keep depth on the 18 sources above:
  - EVOLVE (2611.02516)
  - OSGuard (2606.15034)
  - "Safe Actions Alone Do Not Ensure Safe Agents" (2610.11773)
  - "Approval Laundering" (2609.38983), which is L4 and r16 ground
  - the timeout-cascade paper on coding-agent cost (2611.24324), which is about the agent's own model, not checks
  - ATBench (2604.02022), the parent of ATBench-CodeX
- **Table rows left out.** ToolSafe's baseline rows in Table 2 and its guarded-agent Table 4 are misaligned in the saved PDF text. Only TS-Guard's own row and the cleanly aligned Tables 10 and 11 are quoted. Trajectory Guard's latency table has shifted labels, so only its text claim is quoted (Q-LC-85). Caper's approval-latency column (Q-LC-84) is assigned to rows by reading order, so the assignment is uncertain.
- **Cost per pull request and product pricing** (G7 Q1 and Q5) were covered by r12 part GG and not repeated. Only cost figures that the new papers measure per decision or per task are given (Q-LC-13, Q-LC-25).
