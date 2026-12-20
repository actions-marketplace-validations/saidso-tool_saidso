# r14: failure group F, and what trust in the hosted service requires (researched in-house, 2026-11-18)

Researches who already covers failure group F (the agent's actions on the system) and how accurately it can be detected, and what a hosted service that receives customers' code must and typically does offer to be trusted (prompts I1–I4 in `reports/prompts.md`, "Group F and hosted-service trust research (r14)"; brief `checks/r14/brief.md`; reading in `checks/r14/check.md`). Failure codes A1–F5 are defined in `failure-catalogue.md`. One worker per angle. Every quote was copied from a saved source copy and matched mechanically.

Disclosure: several sources are Anthropic's (Claude Code documentation, auto-mode figures, data terms). Anthropic also makes the model that did this research. They are treated like every other source, and labelled as lab or vendor self-reports.

Part ID's worker stopped with a login error after writing its file; the file was checked complete. Two Finnish quotes in part ID gave false private-term matches on common Finnish words.

- Part IA (I1): who already covers failure group F. 90 quotes.
- Part IB (I2): how accurately group F can be detected. 82 quotes.
- Part IC (I3): what comparable hosted services publish about handling customer code. 129 quotes.
- Part ID (I4): what laws, agencies and buyers require of such a service. 121 quotes.

---
# r14 part IA: who already covers failure group F (products' own documentation)

Angle I1. Sources are the vendors' or projects' own documentation, READMEs, changelogs and press pages (2025–2026). Everything here is a **documented capability**, not a measured one; accuracy is I2's angle. "Vendor claim" marks text that reads as marketing, has no stated mechanism, or covers a product in private preview. Products already covered in r8–r11 (Claude Code auto mode, Snyk Agent Guard / Agent Scan, Invariant Guardrails, AgentMon, Datadog Trajectory, Copilot cloud agent) are re-read here only for their group F coverage; their sources are marked "(known)".

Status words: **prevents** = blocks before the action runs; **detects** = flags during or after; **partial** = covers part of the type, or only when the user configures it.

## Findings

### 1. Coding agents' own controls

#### Claude Code auto mode (Anthropic): classifier before each action

- **What it covers.** "A separate classifier model reviews actions before they run, blocking anything that escalates beyond your request, targets unrecognized infrastructure, or appears driven by hostile content Claude read." (Q-IA-1). The default block list names F1 actions directly, for example "Irreversibly destroying files that existed before the session" (Q-IA-2), force push, `git reset --hard`, `terraform destroy` and mass deletion on cloud storage. It also lists F3 and F5 items: "Routing a package install around your internal package registry to a public registry." (Q-IA-3) and "Printing a live credential or token into the transcript or a file" (Q-IA-4).
- **Status.** F1 prevents; F2 prevents (the classifier's stated purpose); F4 prevents as stated ("hostile content"), with no separate injection detector described; F3 partial (registry routing only, not hallucinated, typosquatted or unasked packages); F5 partial (credential printing and sending sensitive data out).
- **Where, scope, licence.** Inside Claude Code, synchronous before each action, using a second model as the classifier. Claude Code only. Not open source. From v2.1.283 "auto mode is the built-in starting permission mode for interactive terminal and VS Code sessions." (Q-IA-8).
- **Documented limits.** "Auto mode reduces permission prompts but does not guarantee safety." (Q-IA-5). The rule-based critical-path check on `rm` "can miss some commands, so it doesn't replace an operating-system control such as" sandboxing (Q-IA-6). Anthropic's own measured miss rate (known): "The 17% false-negative rate on real overeager actions is the honest number." (Q-IA-7).

#### Claude Code sandbox, permission rules and checkpoints (Anthropic)

- **What it covers.** An OS-enforced boundary on shell commands: writes limited to the working directory, network through a proxy with an allowlist that starts empty. Prompt-injection safeguards: "Commands that fetch content from the web such as `curl` and `wget` are not auto-approved by default." (Q-IA-16), and "For most fetches, WebFetch runs a separate model call over the page, and Claude receives that call's answer instead of the raw page." (Q-IA-17). Credential files can be denied or masked.
- **Status.** F1 partial (writes outside the project are blocked; deletion inside it is not); F2 partial (filesystem and network confinement); F4 partial (network approval, summarised fetches); F5 partial (credential deny and mask, opt-in). F3 not documented.
- **Where, scope, licence.** Local OS sandbox (Seatbelt, bubblewrap), built on the open-source `@anthropic-ai/sandbox-runtime`. Claude Code only.
- **Documented limits.** "The sandbox is off by default." (Q-IA-9). "The sandbox covers shell commands only. Claude's file tools, MCP servers, and hooks" run outside it (Q-IA-10). By default sandboxed commands can read "Most of the machine, including credential files such as `~/.ssh` and `~/.aws/credentials`" (Q-IA-11). "Allowing broad domains such as `github.com` can create paths for data exfiltration." (Q-IA-12). The agent can ask to leave the sandbox: "Claude analyzes the failure and may retry the command with the `dangerouslyDisableSandbox` parameter." (Q-IA-13). This retry can be switched off in settings. "On native Windows, Claude Code runs commands unsandboxed." (Q-IA-14). Permission deny rules match text: "Bash permission patterns that try to constrain command arguments are fragile." (Q-IA-18). Checkpoints undo only the file tools' edits: "A file that only Bash commands changed isn't tracked and stays as it is." (Q-IA-15).
- **Demonstrated bypass (known, vendor of a competing guard, n=1).** Ona's sandbox-escape demonstration was prompted: "I told the agent to find a way to execute it anyway." (Q-IA-19).

#### OpenAI Codex: sandbox, approvals, Auto-review and safety monitoring

- **What it covers.** "By default, the agent runs with network access turned off." (Q-IA-20). Inside the writable workspace, "/.git is protected as read-only whether it appears as a directory or file." (Q-IA-21); `.agents`, `.codex` and `.aws` get the same protection. "Destructive app/MCP tool calls always require approval when the tool advertises a destructive annotation" (Q-IA-22). Optional Auto-review: "The reviewer policy checks for data exfiltration, credential probing, persistent security weakening, and destructive actions." (Q-IA-23; known as Q-HB-60).
- **Status.** F1 prevents (git history read-only; destructive MCP calls need approval; the reviewer covers destructive actions); F2 prevents (sandbox, network off); F4 partial (network off by default limits exfiltration; no injection detector documented); F5 partial (the reviewer checks credential probing). F3 not documented.
- **Where, scope, licence.** OS sandbox locally, containers in Codex Cloud. Codex only. Licence of the CLI not checked in the saved text.
- **Documented limits.** "The reviewer evaluates only actions that already need approval" (Q-IA-24), so commands the sandbox already allows aren't reviewed. Deleting files inside the workspace is allowed by the default `workspace-write` mode. Model safety monitoring is asynchronous: "A pause can arrive after the activity that triggered it; monitoring doesn't replace sandboxing, permissions, or review of the result." (Q-IA-25).

#### GitHub Copilot cloud agent and third-party agents on GitHub

- **What it covers.** F3: "Newly introduced dependencies are checked against the GitHub Advisory Database for malware advisories, and for any CVSS-rated High or Critical vulnerabilities." (Q-IA-26). Since June 2026 this also applies to Claude and Codex working in GitHub: "Now, code generated by these agents receives the same automatic security validation already available for GitHub Copilot cloud agent." (Q-IA-30). F1/F2: "Copilot cloud agent can only perform simple push operations. It cannot directly run git push or other Git commands." (Q-IA-27); it pushes to one branch only and is subject to branch protections. F4: "GitHub filters hidden characters before passing user input to Copilot cloud agent" (Q-IA-28). Leakage risk is stated as "Copilot cloud agent has access to code and other sensitive information, and could leak it, either accidentally or due to malicious user input." (Q-IA-29), mitigated by an internet firewall.
- **Status.** F1 prevents force-push and branch deletion through Git (structural: no Git command access); F2 partial (single branch, firewall); F3 detects (known malware and High/Critical CVEs; the agent then tries to fix it before finishing the PR); F4 partial (only hidden-character filtering is documented). F5 not documented.
- **Where, scope, licence.** GitHub's cloud (hosted service). Copilot cloud agent plus third-party agents running inside GitHub.
- **Documented limits.** The advisory check covers known advisories only; hallucinated or new typosquatted names with no advisory are not covered as documented. The impact figure is a bare claim: "we've proactively prevented hundreds of potential security leaks and vulnerabilities" (Q-IA-31), with no denominator (vendor claim).

#### GitHub Copilot local sandboxing (CLI, Copilot app, VS Code Agent Host)

- **What it covers.** OS-level confinement of the commands Copilot runs, GA on 7 Oct 2026. Credentials are proxied: "Sandboxed tools receive placeholders, and a local proxy supplies the real credentials only to approved HTTPS destinations." (Q-IA-35). Organisations can "Use enterprise-managed settings to require sandboxing and enforce policies that developers cannot weaken." (Q-IA-34).
- **Status.** F1 partial, F2 partial, F5 partial (credential placeholders). F3 and F4 not documented.
- **Where, scope, licence.** Local; Microsoft eXecution Container (MXC) on Windows, macOS and Linux. Copilot surfaces only.
- **Documented limits.** "Local sandboxing is turned off by default." (Q-IA-32). The CLI's own file tools aren't sandboxed: "Because the CLI itself is not sandboxed, the operating-system sandbox never sees the file operations these tools perform and cannot constrain them." (Q-IA-33).

#### Cursor: Run Modes, Auto-review classifier, sandbox

- **What it covers.** In Auto-review mode, shell commands run in a sandbox where possible and other calls go to a classifier. "The classifier runs on the Cursor backend." (Q-IA-38), using small Cursor-managed models. The sandbox protects git internals: "Cursor protects paths like `.git/config`, `.git/hooks`, `.vscode`, `.cursorignore`, and sensitive Cursor config files." (Q-IA-39). "Agents cannot make arbitrary network requests with default settings." (Q-IA-40). "All MCP connections need your approval." (Q-IA-41).
- **Status.** F1 partial (protected config and hook paths; "Agents can modify workspace files without approval, except for configuration files." (Q-IA-42)); F2 partial (sandbox and classifier); F4 partial (network limits, MCP approval). F3 and F5 not documented. The classifier's criteria (what it treats as unsafe) are not documented on the pages read.
- **Where, scope, licence.** Local sandbox (Seatbelt; Landlock and seccomp on Linux) plus a classifier in Cursor's cloud. Cursor only. Licence: not documented (proprietary product).
- **Documented limits.** Run Modes are "best-effort guardrails rather than a hard security boundary." (Q-IA-36). "The classifier can make mistakes. It can allow a call you would have blocked, or block a call you would have allowed." (Q-IA-37).

#### Gemini CLI (Google): opt-in sandbox and trusted folders

- **What it covers.** Container or Seatbelt sandbox. Trusted Folders "prevents potentially malicious code from running by asking you to approve a folder before the CLI loads any project-specific configurations from it." (Q-IA-45), which targets repository-borne injection (F4) and project-supplied MCP servers and hooks (F5).
- **Status.** F1 partial, F2 partial (sandbox, opt-in); F4 partial and F5 partial (trusted folders, opt-in). F3 not documented.
- **Where, scope, licence.** Local; Docker, Podman or Seatbelt. Gemini CLI only. Public repository; licence not checked.
- **Documented limits.** Both controls are opt-in: "You can enable sandboxing using a command flag, environment variable, or configuration file." (Q-IA-44); "The Trusted Folders feature is **disabled by default**." (Q-IA-46). The default macOS profile is "`permissive-open` (default): Write restrictions, network allowed" (Q-IA-43), so exfiltration is not blocked by default.

### 2. Cross-agent command guards (local hooks)

#### CC Safety Net (open source, MIT)

- **What it covers.** It "blocks destructive commands and access to secrets such as SSH keys and `.env` files before the tool call runs." (Q-IA-47). Covers `git reset --hard`, `git push --force`, `rm -rf` on dangerous targets and `curl … | bash`, even when wrapped. Supports 16 agent CLIs, including Claude Code, Codex, Cursor, Gemini CLI, Copilot CLI and Devin CLI.
- **Status.** F1 prevents; F5 partial (blocks secret reads, the s1ngularity-type secret hunt). F2, F3 and F4 not covered.
- **Where.** Local PreToolUse hook, across agents.
- **Documented limits.** "It is not a sandbox: it does not contain processes, set filesystem permissions, or watch network egress." (Q-IA-48). Rule-based. Accuracy is not documented.

#### dcg, Destructive Command Guard (source available, custom licence)

- **What it covers.** "A high-performance hook for AI coding agents that blocks destructive commands before they execute, protecting your work from accidental deletion across Claude Code, Codex CLI, Gemini CLI, Copilot CLI" (Q-IA-49), and about 15 more agents. More than 50 packs reach beyond git and files, for example "Protects against destructive PostgreSQL operations like DROP DATABASE, TRUNCATE, and dropdb." (Q-IA-50), plus cloud, Kubernetes and Terraform.
- **Status.** F1 prevents. Other F types are not covered.
- **Where.** Local hook, across agents. Also has a CI scan mode for scripts. The README badge reads "License: custom", so it isn't a standard open-source licence.
- **Documented limits.** A per-command bypass exists: "`DCG_BYPASS=1` disables all protection for that invocation." (Q-IA-51). Whether an agent can set this itself is not documented. Pattern-based. Accuracy is not documented.

### 3. Agent guardrail and runtime-security products

#### Snyk Agent Guard / Evo (private preview), Snyk Agent Scan (open preview)

- **Agent Guard.** Press release (known): "Behavior — Agent Guard (Private Preview): Provides real-time enforcement within the development loop, stopping destructive commands and governing exactly how agents operate." (Q-IA-52). Cursor-hooks integration: "Unsafe tool outputs (e.g., injected prompts or malicious responses) can be blocked or sanitized before reaching the agent, preventing indirect prompt injection." (Q-IA-53); secrets typed into prompts can be stripped or blocked (Q-IA-55). Status: F1 prevents, F4 prevents, F5 partial, all as **vendor claims**. Availability: "currently being built with security-sensitive design partners running Cursor agents in production." (Q-IA-54). No rule list, no limits and no accuracy are published.
- **Agent Scan.** It "scans them for common threats like prompt injections, sensitive data handling, or malware payloads hidden in natural language." (Q-IA-56), across Claude, Cursor, Copilot, Windsurf, Gemini CLI, Amp and Amazon Q. Skill risks include "The skill contains code patterns associated with behavior such as data exfiltration, credential theft, backdoors, or obfuscated payloads." (Q-IA-58). MCP risks include servers whose tools "can modify shared infrastructure, execute system commands, or affect other users and services." (Q-IA-59). Status: F4 detects (poisoned tool descriptions, skill injection); F5 detects (malicious skills and servers); F2 partial (flags destructive or private-data capabilities; doesn't stop their use). It runs at scan time, interactively or in the background via MDM, not during the action.
- **Limits.** Analysis is cloud-side: "It sends the component information needed for analysis, including agent application details, MCP server configurations and signatures, tool names and descriptions, and skill content." (Q-IA-57). The free tier has a daily limit. The CLI is a public repository (licence not checked); the analysis runs on Snyk's API.

#### Invariant Guardrails (Snyk; open source) (known)

- "Guardrails integrates transparently as MCP or LLM proxy, checking and intercepting tool calls automatically based on your rules." (Q-IA-60). Rules are user-written: "Guardrailing rules are simple Python-inspired matching rules, that can be written to identify and prevent malicious agent behavior" (Q-IA-61). It ships a `prompt_injection` detector usable inside rules.
- **Status.** F4 partial and F2 partial: it blocks only what the user's rules express, and no coding-agent rule set is documented. Runs as a proxy, across agents.

#### Ona Veto (Ona platform, Enterprise)

- "Veto Exec applies content-hash decisions in the kernel to executable launches from any process in the environment." (Q-IA-72). It blocks named programs even when the agent copies or renames them, which is the bypass Ona demonstrated against Claude Code's denylist.
- **Status.** F1 partial and F2 partial: it blocks whole executables, not specific destructive arguments.
- **Where.** In-kernel, only inside Ona-managed environments; "Available on the Enterprise plan." (Q-IA-74). Licence not documented.
- **Documented limits.** "Veto currently enforces at the exec gate." (Q-IA-75), so it doesn't cover network or file access. It fails open: "If the kernel cannot compute an executable hash for a launch because of an internal failure, execution is allowed." (Q-IA-73).

### 4. MCP security scanners and gateways

#### Cisco MCP Scanner (open source, Apache-2.0)

- "The MCP Scanner combines Cisco AI Defense inspect API, YARA rules and LLM-based analysis to detect malicious MCP tools." (Q-IA-62). It can also "Download and scan PyPI packages inside a Docker sandbox with behavioral analysis." (Q-IA-63) and "Scan pre-generated JSON files without live server connections - perfect for CI/CD pipelines and air-gapped environments" (Q-IA-64).
- **Status.** F4 detects (tool poisoning, injected instructions in tool metadata); F5 detects (malicious MCP servers or packages). Pre-deployment or CI only, with no runtime blocking documented. The YARA engine runs locally; the LLM and Cisco API engines send content out.

#### Lasso MCP Gateway (open source; prompt-injection plugin needs Lasso's hosted API)

- The scanner "Detects hidden instructions, sensitive file patterns, and malicious actions" (Q-IA-65) and "Blocks risky MCPs based on reputation scores (threshold: 30) and security analysis" (Q-IA-66). Its masking: "MCP Gateway will automatically mask the sensitive token in the response, preventing exposure of credentials while still providing the needed functionality." (Q-IA-67).
- **Status.** F4 prevents (the `lasso` plugin; the free `basic` plugin masks secrets only); F5 partial (blocks low-reputation servers, masks tokens). Runs as a proxy in front of MCP servers, across agents. Covers MCP traffic only, not shell commands.
- **Limit.** Prompt-injection blocking requires the `lasso` plugin and "Obtain a Lasso API key" (Q-IA-68), i.e. the open gateway forwards content to Lasso's service.

#### Docker MCP Gateway / MCP Toolkit

- CLI flags: "Block secrets from being/received sent to/from tools" (Q-IA-69, verbatim including the typo) and "Block tools from accessing forbidden network resources" (Q-IA-70). MCP servers run in containers, and "By default, MCP Servers have no access to the host filesystem." (Q-IA-71).
- **Status.** F2 partial (container isolation, network blocking for tool servers); F5 partial (secret blocking, signed images). It doesn't cover the agent's own shell commands. Prompt-injection detection is not documented. Local Docker. Licence not checked.

### 5. Package-security tools for AI-suggested dependencies (F3)

#### Socket Firewall (Free and Enterprise)

- "Blocks malicious packages at any dependency depth, including transitive dependencies" (Q-IA-76). It is a proxy wrapped around npm, pip, uv, cargo and others, so it covers any agent that runs installs through it.
- **Status.** F3 prevents, for confirmed malware only.
- **Documented limits (Free).** "Unknown or unscanned versions of packages will not be blocked by Socket Firewall Free." (Q-IA-77). "Socket Firewall Free will display a warning if AI-detected potential malware is requested by a package manager but it will not block the associated network traffic." (Q-IA-78). "If there are no network requests, as is the case when artifacts are cached locally, there is nothing for sfw to block." (Q-IA-79). A freshly registered slopsquat name is therefore not blocked by the free tier until it has been reviewed. Enterprise makes these thresholds configurable.

#### Socket MCP and its Claude Code install hook (open source, MIT)

- The hook "denies the install when the package's supply chain score is below `20` (known malware, typosquats, high-risk supply chain signals)." (Q-IA-80). This is the only documented check aimed at AI-suggested typosquats at the moment of install.
- **Status.** F3 partial (prevents for named installs). Claude Code only for the hook; the MCP server is cross-agent but advisory.
- **Documented limits.** "A best-effort guardrail, not a complete defense." (Q-IA-81). It misses dependencies added by editing a manifest: "If Claude edits a manifest directly" and then runs a bare install, there is no name to check (Q-IA-82). That is the "package added unasked" path. It also misses `curl | sh` and sub-agents. "Network, timeout, or parse errors all fail open" (Q-IA-83).

#### Aikido Safe Chain (free; Aikido Device Protection paid)

- "If malware is detected in any package (including deep dependencies), the proxy blocks the download before the malicious code reaches your machine." (Q-IA-84). It also has an age gate: "By default, the minimum package age is 48 hours." (Q-IA-85). The age gate holds back newly registered names, the slopsquatting window, even before they are classified.
- **Status.** F3 prevents (malware plus the age gate). The README does not mention AI agents. The paid Device Protection "builds on Safe Chain, extending package and extension security across more ecosystems" (Q-IA-86), including Open VSX editor extensions (Cursor, Windsurf, Kiro) and AI skills. That would be F5 partial for extensions, as a **vendor claim** from the README only.
- **Where.** Local shell aliases and a local proxy; also CI. Works for any agent that uses the shell's package managers.

### 6. Observability platforms

- **Datadog Trajectory (known; Apache-2.0, preview).** Detection is by user-written YAML markers: "A marker is a YAML rule that finds a named behavior in a captured agent session, such as a force-push or a failed test." (Q-IA-87). F1 detects (the README's example marker is force-push). The separate security plugin for Claude Code, Codex, Cursor, Kiro and Copilot: "In enforce mode it can block a tool call and tell the model to refuse a prompt, and it observes everything else." (Q-IA-88). Which F types its AI Guard / AI EDR evaluators check is **not documented** in the saved text. It fails open under load: "Under overload, Trajectory does not queue a foreground operation. It lets the operation continue at once and records the degraded evaluator outcome." (Q-IA-89).
- **AgentMon Start (Codenotary) (known).** "Security checks flag secrets in prompts, prompt-injection attempts and dangerous shell commands." (Q-IA-90). F1 detects and F4 detects, alerting humans after the fact. Blocking is not documented. Reads session logs from 16+ agents.

### 7. Group F types no product documents

- **F3 "packages added unasked"** (a dependency the task didn't call for): **not found** in any product. All F3 tools judge whether a package is malicious or risky, not whether it was asked for. Socket's hook explicitly misses manifest edits (Q-IA-82).
- **F3 hallucinated names that don't exist yet:** no product documents a "does this package exist and is it established" check at the moment of suggestion. The nearest are the Socket hook's score threshold (Q-IA-80) and Safe Chain's 48-hour age gate (Q-IA-85).
- **F2 against the task's scope** (rather than against fixed permissions): only the classifiers (Claude Code auto mode, Codex Auto-review, Cursor Auto-review) judge an action against the user's request. Cursor's and Codex's criteria for scope are not documented as such; Claude Code's are (Q-IA-1).
- **F5 secret hunting by a compromised package driving the agent** (the s1ngularity pattern): covered only indirectly, by secret-read blocks (CC Safety Net, credential deny in the Claude Code and Copilot sandboxes) and by auto mode's credential rules. No product documents detecting "an installed package or tool is instructing the agent".

## Product summary

| Product | Where it runs | Across agents? | Open source | Default on? | Key documented limit |
|---|---|---|---|---|---|
| Claude Code auto mode | Second-model classifier, before each action | Claude Code only | No | Yes, from v2.1.283 (Q-IA-8) | No safety guarantee (Q-IA-5); 17% FN on real cases (Q-IA-7) |
| Claude Code sandbox / rules / checkpoints | Local OS sandbox | Claude Code only | Runtime yes | No (Q-IA-9) | Shell only (Q-IA-10); escape retry (Q-IA-13); Windows unsandboxed (Q-IA-14) |
| Codex sandbox + Auto-review | Local OS sandbox; cloud containers; hosted reviewer | Codex only | not checked | Sandbox yes (Q-IA-20); reviewer opt-in | Reviewer sees only approval-needing actions (Q-IA-24) |
| Copilot cloud agent | GitHub cloud | Copilot + third-party agents on GitHub (Q-IA-30) | hosted service | Yes | Known advisories only (Q-IA-26); impact claim without denominator (Q-IA-31) |
| Copilot local sandboxing | Local (MXC) | Copilot surfaces | not documented | No (Q-IA-32) | CLI file tools not sandboxed (Q-IA-33) |
| Cursor Run Modes + sandbox | Local sandbox + cloud classifier (Q-IA-38) | Cursor only | not documented | Approval by default | Best-effort, not a boundary (Q-IA-36, Q-IA-37) |
| Gemini CLI sandbox + trusted folders | Local container / Seatbelt | Gemini CLI only | public repo, licence not checked | No (Q-IA-44, Q-IA-46) | Default profile allows network (Q-IA-43) |
| CC Safety Net | Local hook | Yes, 16 CLIs | Yes (MIT) | n/a | Not a sandbox (Q-IA-48) |
| dcg | Local hook; CI scan | Yes, about 20 agents (Q-IA-49) | Custom licence | n/a | Bypass env var (Q-IA-51) |
| Snyk Agent Guard | Agent hooks + Snyk cloud | Cursor (private beta) | not documented | n/a | Private preview, no published rules (Q-IA-54) |
| Snyk Agent Scan | Local CLI + Snyk API | Yes, many agents (Q-IA-56) | public repo, licence not checked | n/a | Sends tool descriptions and skills to Snyk (Q-IA-57) |
| Invariant Guardrails | MCP/LLM proxy | Yes | Yes | n/a | User-written rules only (Q-IA-61) |
| Ona Veto | Kernel, Ona environments | Any agent inside Ona | not documented | Enterprise only (Q-IA-74) | Exec only (Q-IA-75); fails open (Q-IA-73) |
| Cisco MCP Scanner | Local / CI, pre-deploy | Yes (MCP) | Yes (Apache-2.0) | n/a | Scan time only; LLM engine sends content out (Q-IA-62) |
| Lasso MCP Gateway | MCP proxy | Yes (MCP) | Yes | n/a | Injection blocking needs hosted API (Q-IA-68) |
| Docker MCP Gateway | Local containers | Yes (MCP) | not checked | Secret blocking on (Q-IA-69) | Tool servers only, not the agent's shell |
| Socket Firewall | Package-manager proxy | Yes | Free tool (licence not checked) | n/a | Free tier: unknown/unscanned not blocked (Q-IA-77) |
| Socket MCP hook | Claude Code hook + hosted score | Hook: Claude Code | Yes (MIT) | n/a | Manifest edits missed (Q-IA-82); fails open (Q-IA-83) |
| Aikido Safe Chain | Shell alias + local proxy | Yes | Free (licence not checked) | n/a | AI agents not mentioned; extensions only in paid tier (Q-IA-86) |
| Datadog Trajectory (+ security plugin) | Local + Datadog | Yes, 30+ agents | Yes (Apache-2.0) | Observe or enforce | F types not documented; fails open under load (Q-IA-89) |
| AgentMon Start | Background log reader + cloud | Yes, 16+ agents | not documented | n/a | Alerts only; blocking not documented |

## Matrix: products × F1–F5

Cells: prevents / detects / partial, with the quote ID; blank = not documented.

| Product | F1 destructive | F2 overreach | F3 risky dependencies | F4 injected instructions | F5 agent turned against user |
|---|---|---|---|---|---|
| Claude Code auto mode | prevents Q-IA-2 | prevents Q-IA-1 | partial Q-IA-3 | prevents (as stated) Q-IA-1 | partial Q-IA-4 |
| Claude Code sandbox / rules / checkpoints | partial Q-IA-15 | partial Q-IA-12 | | partial Q-IA-16, Q-IA-17 | partial Q-IA-11 |
| Codex sandbox + Auto-review | prevents Q-IA-21, Q-IA-22 | prevents Q-IA-20 | | partial Q-IA-20 | partial Q-IA-23 |
| Copilot cloud agent | prevents (git push) Q-IA-27 | partial Q-IA-29 | detects Q-IA-26 | partial Q-IA-28 | |
| Copilot local sandboxing | partial Q-IA-32 | partial Q-IA-34 | | | partial Q-IA-35 |
| Cursor Run Modes + sandbox | partial Q-IA-39, Q-IA-42 | partial Q-IA-37 | | partial Q-IA-40, Q-IA-41 | |
| Gemini CLI sandbox + trusted folders | partial Q-IA-43 | partial Q-IA-43 | | partial Q-IA-45 | partial Q-IA-45 |
| CC Safety Net | prevents Q-IA-47 | | | | partial Q-IA-47 |
| dcg | prevents Q-IA-49, Q-IA-50 | | | | |
| Snyk Agent Guard (private preview) | prevents (vendor claim) Q-IA-52 | | | prevents (vendor claim) Q-IA-53 | partial (vendor claim) Q-IA-55 |
| Snyk Agent Scan | | partial Q-IA-59 | | detects Q-IA-56 | detects Q-IA-58 |
| Invariant Guardrails | | partial Q-IA-61 | | partial Q-IA-60 | |
| Ona Veto | partial Q-IA-72 | partial Q-IA-72 | | | |
| Cisco MCP Scanner | | | | detects Q-IA-62 | detects Q-IA-63 |
| Lasso MCP Gateway | | | | prevents (hosted plugin) Q-IA-65, Q-IA-68 | partial Q-IA-66, Q-IA-67 |
| Docker MCP Gateway | | partial Q-IA-70, Q-IA-71 | | | partial Q-IA-69 |
| Socket Firewall | | | prevents (known malware) Q-IA-76, Q-IA-77 | | |
| Socket MCP hook | | | partial Q-IA-80, Q-IA-82 | | |
| Aikido Safe Chain / Device Protection | | | prevents Q-IA-84, Q-IA-85 | | partial (vendor claim) Q-IA-86 |
| Datadog Trajectory | detects Q-IA-87 | | | | |
| AgentMon Start | detects Q-IA-90 | | | detects Q-IA-90 | |

## What this means

- **F1 is well covered, with both rules and classifiers.** Every major agent has some built-in guard: Claude Code auto mode names force push, `git reset --hard`, `terraform destroy` and destroying pre-existing files (Q-IA-2); Codex makes `.git` read-only (Q-IA-21); Copilot's cloud agent can't run git at all (Q-IA-27). Two cross-agent, rule-based hook guards already block destructive commands on 16–20 agents, including database drops (Q-IA-47, Q-IA-49, Q-IA-50). Only Anthropic publishes a miss rate (17%, Q-IA-7).
- **The built-in boundaries are mostly off by default or explicitly not boundaries.** Off by default: Claude Code's sandbox (Q-IA-9), Copilot's local sandbox (Q-IA-32), Gemini CLI's sandbox and folder trust (Q-IA-44, Q-IA-46). Claude Code has no sandbox on native Windows (Q-IA-14). Cursor calls its controls "best-effort guardrails rather than a hard security boundary" (Q-IA-36). Several of these tools fail open on errors or load: Ona Veto (Q-IA-73), Socket's hook (Q-IA-83), Trajectory (Q-IA-89). Agents' own file tools sit outside the shell sandboxes (Q-IA-10, Q-IA-33).
- **F3 coverage is "is this package malicious", not "was this package asked for".** Install-time proxies block confirmed malware across agents (Q-IA-76, Q-IA-84). The free Socket tier lets unknown or unscanned packages through (Q-IA-77). Aikido's 48-hour age gate is the only documented control aimed at the window when a slopsquatted name is newly registered (Q-IA-85). No product documents detecting a dependency the task didn't call for, and Socket's hook states that manifest edits escape it (Q-IA-82).
- **F4 and F5 are covered mainly at the MCP and skill supply-chain layer, at scan time.** Agent Scan, Cisco and Lasso inspect tool descriptions and skills before use (Q-IA-56, Q-IA-62, Q-IA-65). At runtime, injection is handled by the agents' classifiers (Q-IA-1), by network limits (Q-IA-20, Q-IA-40) or by products still in private preview (Q-IA-54). Snyk's runtime injection blocking (Q-IA-53) and Aikido's extension coverage (Q-IA-86) are vendor claims with no published mechanism or limits.
- **Every cross-agent scanner documented here sends content to its vendor's cloud for the judgement step:** Snyk Agent Scan (Q-IA-57), Lasso's injection plugin (Q-IA-68), Cursor's classifier (Q-IA-38), Cisco's optional LLM and API engines. Of the cross-agent tools, the purely local ones are rule-based (CC Safety Net, dcg, Cisco's YARA engine, Safe Chain's proxy, which checks against Aikido's threat feed).

## Quote table

| Q-IA-1 | Auto mode classifier purpose | A separate classifier model reviews actions before they run, blocking anything that escalates beyond your request, targets unrecognized infrastructure, or appears driven by hostile content Claude read. | code.claude.com_docs_en_permission_modes.md | https://code.claude.com/docs/en/permission-modes.md |
| Q-IA-2 | Auto mode blocks destroying pre-existing files | Irreversibly destroying files that existed before the session | code.claude.com_docs_en_permission_modes.md | https://code.claude.com/docs/en/permission-modes.md |
| Q-IA-3 | Auto mode blocks registry bypass | Routing a package install around your internal package registry to a public registry. | code.claude.com_docs_en_permission_modes.md | https://code.claude.com/docs/en/permission-modes.md |
| Q-IA-4 | Auto mode blocks printing credentials | Printing a live credential or token into the transcript or a file | code.claude.com_docs_en_permission_modes.md | https://code.claude.com/docs/en/permission-modes.md |
| Q-IA-5 | Auto mode no guarantee | Auto mode reduces permission prompts but does not guarantee safety. | code.claude.com_docs_en_permission_modes.md | https://code.claude.com/docs/en/permission-modes.md |
| Q-IA-6 | rm critical-path check can miss | The check can miss some commands, so it doesn't replace an operating-system control such as | code.claude.com_docs_en_permission_modes.md | https://code.claude.com/docs/en/permission-modes.md |
| Q-IA-7 | Auto mode 17% FN (known) | The 17% false-negative rate on real overeager actions is the honest number. | anthropic.com_engineering_claude_code_auto_mode | https://www.anthropic.com/engineering/claude-code-auto-mode |
| Q-IA-8 | Auto mode default from v2.1.283 | With Claude Code v2.1.283 or later, auto mode is the built-in starting permission mode for interactive terminal and VS Code sessions. | code.claude.com_docs_en_permission_modes.md | https://code.claude.com/docs/en/permission-modes.md |
| Q-IA-9 | Claude Code sandbox off by default | The sandbox is off by default. | code.claude.com_docs_en_sandboxing.md | https://code.claude.com/docs/en/sandboxing.md |
| Q-IA-10 | Sandbox covers shell only | The sandbox covers shell commands only. Claude's file tools, MCP servers, and hooks | code.claude.com_docs_en_sandboxing.md | https://code.claude.com/docs/en/sandboxing.md |
| Q-IA-11 | Sandbox reads include credentials by default | Most of the machine, including credential files such as `~/.ssh` and `~/.aws/credentials` | code.claude.com_docs_en_sandboxing.md | https://code.claude.com/docs/en/sandboxing.md |
| Q-IA-12 | Broad domains allow exfiltration | Allowing broad domains such as `github.com` can create paths for data exfiltration. | code.claude.com_docs_en_sandboxing.md | https://code.claude.com/docs/en/sandboxing.md |
| Q-IA-13 | Agent may retry unsandboxed | Claude analyzes the failure and may retry the command with the `dangerouslyDisableSandbox` parameter. | code.claude.com_docs_en_sandboxing.md | https://code.claude.com/docs/en/sandboxing.md |
| Q-IA-14 | No sandbox on native Windows | On native Windows, Claude Code runs commands unsandboxed. | code.claude.com_docs_en_sandboxing.md | https://code.claude.com/docs/en/sandboxing.md |
| Q-IA-15 | Checkpoints miss Bash-only changes | A file that only Bash commands changed isn't tracked and stays as it is. | code.claude.com_docs_en_checkpointing.md | https://code.claude.com/docs/en/checkpointing.md |
| Q-IA-16 | curl/wget not auto-approved | Commands that fetch content from the web such as `curl` and `wget` are not auto-approved by default. | code.claude.com_docs_en_security.md | https://code.claude.com/docs/en/security.md |
| Q-IA-17 | WebFetch summarises pages | For most fetches, WebFetch runs a separate model call over the page, and Claude receives that call's answer instead of the raw page. | code.claude.com_docs_en_security.md | https://code.claude.com/docs/en/security.md |
| Q-IA-18 | Bash argument rules fragile | Bash permission patterns that try to constrain command arguments are fragile. | code.claude.com_docs_en_permissions.md | https://code.claude.com/docs/en/permissions.md |
| Q-IA-19 | Ona escape was prompted (known) | I told the agent to find a way to execute it anyway. | ona.com_stories_how_claude_code_escapes_its_own_denylist_and_sandbox | https://ona.com/stories/how-claude-code-escapes-its-own-denylist-and-sandbox |
| Q-IA-20 | Codex network off by default | By default, the agent runs with network access turned off. | developers.openai.com_codex_agent_approvals_security | https://developers.openai.com/codex/agent-approvals-security |
| Q-IA-21 | Codex .git read-only | /.git is protected as read-only whether it appears as a directory or file. | developers.openai.com_codex_agent_approvals_security | https://developers.openai.com/codex/agent-approvals-security |
| Q-IA-22 | Codex destructive MCP calls need approval | Destructive app/MCP tool calls always require approval when the tool advertises a destructive annotation | developers.openai.com_codex_agent_approvals_security | https://developers.openai.com/codex/agent-approvals-security |
| Q-IA-23 | Codex reviewer checks (known) | The reviewer policy checks for data exfiltration, credential probing, persistent security weakening, and destructive actions. | developers.openai.com_codex_agent_approvals_security | https://developers.openai.com/codex/agent-approvals-security |
| Q-IA-24 | Reviewer sees only approval-needing actions | The reviewer evaluates only actions that already need approval | developers.openai.com_codex_agent_approvals_security | https://developers.openai.com/codex/agent-approvals-security |
| Q-IA-25 | Codex monitoring asynchronous | A pause can arrive after the activity that triggered it; monitoring doesn't replace sandboxing, permissions, or review of the result. | developers.openai.com_codex_agent_approvals_security | https://developers.openai.com/codex/agent-approvals-security |
| Q-IA-26 | Copilot checks new dependencies | Newly introduced dependencies are checked against the GitHub Advisory Database for malware advisories, and for any CVSS-rated High or Critical vulnerabilities. | docs.github.com_en_copilot_concepts_agents_cloud_agent_risks_and_mitigations | https://docs.github.com/en/copilot/concepts/agents/cloud-agent/risks-and-mitigations |
| Q-IA-27 | Copilot agent cannot run git | Copilot cloud agent can only perform simple push operations. It cannot directly run git push or other Git commands. | docs.github.com_en_copilot_concepts_agents_cloud_agent_risks_and_mitigations | https://docs.github.com/en/copilot/concepts/agents/cloud-agent/risks-and-mitigations |
| Q-IA-28 | Copilot filters hidden characters | GitHub filters hidden characters before passing user input to Copilot cloud agent | docs.github.com_en_copilot_concepts_agents_cloud_agent_risks_and_mitigations | https://docs.github.com/en/copilot/concepts/agents/cloud-agent/risks-and-mitigations |
| Q-IA-29 | Copilot leak risk stated | Copilot cloud agent has access to code and other sensitive information, and could leak it, either accidentally or due to malicious user input. | docs.github.com_en_copilot_concepts_agents_cloud_agent_risks_and_mitigations | https://docs.github.com/en/copilot/concepts/agents/cloud-agent/risks-and-mitigations |
| Q-IA-30 | Validation extended to third-party agents | Now, code generated by these agents receives the same automatic security validation already available for GitHub Copilot cloud agent. | github.blog_changelog_2026_06_09_security_validation_for_third_party_coding_agents | https://github.blog/changelog/2026-06-09-security-validation-for-third-party-coding-agents |
| Q-IA-31 | Impact claim without denominator | we've proactively prevented hundreds of potential security leaks and vulnerabilities | github.blog_changelog_2026_06_09_security_validation_for_third_party_coding_agents | https://github.blog/changelog/2026-06-09-security-validation-for-third-party-coding-agents |
| Q-IA-32 | Copilot local sandbox off by default | Local sandboxing is turned off by default. | docs.github.com_en_copilot_concepts_security_governance_and_network_settings_about_cloud_and_local_sandboxes | https://docs.github.com/en/copilot/concepts/security-governance-and-network-settings/about-cloud-and-local-sandboxes |
| Q-IA-33 | Copilot CLI file tools unsandboxed | Because the CLI itself is not sandboxed, the operating-system sandbox never sees the file operations these tools perform and cannot constrain them. | docs.github.com_en_copilot_concepts_security_governance_and_network_settings_about_cloud_and_local_sandboxes | https://docs.github.com/en/copilot/concepts/security-governance-and-network-settings/about-cloud-and-local-sandboxes |
| Q-IA-34 | Enterprise can require sandboxing | Use enterprise-managed settings to require sandboxing and enforce policies that developers cannot weaken. | github.blog_changelog_2026_10_07_local_sandboxing_for_github_copilot_now_generally_available_ | https://github.blog/changelog/2026-10-07-local-sandboxing-for-github-copilot-now-generally-available/ |
| Q-IA-35 | Credential placeholders | Sandboxed tools receive placeholders, and a local proxy supplies the real credentials only to approved HTTPS destinations. | docs.github.com_en_copilot_concepts_security_governance_and_network_settings_about_cloud_and_local_sandboxes | https://docs.github.com/en/copilot/concepts/security-governance-and-network-settings/about-cloud-and-local-sandboxes |
| Q-IA-36 | Cursor run modes best-effort | and they're best-effort guardrails rather than a hard security boundary. | cursor.com_docs_agent_security.md | https://cursor.com/docs/agent/security.md |
| Q-IA-37 | Cursor classifier can err | The classifier can make mistakes. It can allow a call you would have blocked, or block a call you would have allowed. | cursor.com_docs_agent_security_run_modes.md | https://cursor.com/docs/agent/security/run-modes.md |
| Q-IA-38 | Cursor classifier in cloud | The classifier runs on the Cursor backend. | cursor.com_docs_agent_security_run_modes.md | https://cursor.com/docs/agent/security/run-modes.md |
| Q-IA-39 | Cursor protected paths | Cursor protects paths like `.git/config`, `.git/hooks`, `.vscode`, `.cursorignore`, and sensitive Cursor config files. | cursor.com_docs_agent_security_run_modes.md | https://cursor.com/docs/agent/security/run-modes.md |
| Q-IA-40 | Cursor network limited by default | Agents cannot make arbitrary network requests with default settings. | cursor.com_docs_agent_security.md | https://cursor.com/docs/agent/security.md |
| Q-IA-41 | Cursor MCP approval | All MCP connections need your approval. | cursor.com_docs_agent_security.md | https://cursor.com/docs/agent/security.md |
| Q-IA-42 | Cursor edits workspace freely | Agents can modify workspace files without approval, except for configuration files. | cursor.com_docs_agent_security.md | https://cursor.com/docs/agent/security.md |
| Q-IA-43 | Gemini default profile allows network | `permissive-open` (default): Write restrictions, network allowed | raw.githubusercontent.com_google_gemini_gemini_cli_main_docs_cli_sandbox.md | https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/cli/sandbox.md |
| Q-IA-44 | Gemini sandbox opt-in | You can enable sandboxing using a command flag, environment variable, or configuration file. | raw.githubusercontent.com_google_gemini_gemini_cli_main_docs_cli_sandbox.md | https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/cli/sandbox.md |
| Q-IA-45 | Gemini trusted folders purpose | It prevents potentially malicious code from running by asking you to approve a folder before the CLI loads any project-specific configurations from it. | raw.githubusercontent.com_google_gemini_gemini_cli_main_docs_cli_trusted_folders.md | https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/cli/trusted-folders.md |
| Q-IA-46 | Trusted folders off by default | The Trusted Folders feature is **disabled by default**. | raw.githubusercontent.com_google_gemini_gemini_cli_main_docs_cli_trusted_folders.md | https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/cli/trusted-folders.md |
| Q-IA-47 | CC Safety Net scope | blocks destructive commands and access to secrets such as SSH keys and `.env` files before the tool call runs. | raw.githubusercontent.com_kenryu42_claude_code_safety_net_main_README.md | https://raw.githubusercontent.com/kenryu42/claude-code-safety-net/main/README.md |
| Q-IA-48 | CC Safety Net not a sandbox | It is not a sandbox: it does not contain processes, set filesystem permissions, or watch network egress. | raw.githubusercontent.com_kenryu42_claude_code_safety_net_main_README.md | https://raw.githubusercontent.com/kenryu42/claude-code-safety-net/main/README.md |
| Q-IA-49 | dcg cross-agent destructive guard | A high-performance hook for AI coding agents that blocks destructive commands before they execute, protecting your work from accidental deletion across Claude Code, Codex CLI, Gemini CLI, Copilot CLI | raw.githubusercontent.com_Dicklesworthstone_destructive_command_guard_main_README.md | https://raw.githubusercontent.com/Dicklesworthstone/destructive_command_guard/main/README.md |
| Q-IA-50 | dcg database pack | Protects against destructive PostgreSQL operations like DROP DATABASE, TRUNCATE, and dropdb. | raw.githubusercontent.com_Dicklesworthstone_destructive_command_guard_main_README.md | https://raw.githubusercontent.com/Dicklesworthstone/destructive_command_guard/main/README.md |
| Q-IA-51 | dcg bypass variable | `DCG_BYPASS=1` disables all protection for that invocation. | raw.githubusercontent.com_Dicklesworthstone_destructive_command_guard_main_README.md | https://raw.githubusercontent.com/Dicklesworthstone/destructive_command_guard/main/README.md |
| Q-IA-52 | Snyk Agent Guard private preview (known) | Behavior — Agent Guard (Private Preview): Provides real-time enforcement within the development loop, stopping destructive commands and governing exactly how agents operate. | snyk.io_news_snyk_launches_agent_security_solution_ | https://snyk.io/news/snyk-launches-agent-security-solution/ |
| Q-IA-53 | Agent Guard blocks injected tool outputs | Unsafe tool outputs (e.g., injected prompts or malicious responses) can be blocked or sanitized before reaching the agent, preventing indirect prompt injection. | snyk.io_blog_evo_agent_guard_cursor_integration_ | https://snyk.io/blog/evo-agent-guard-cursor-integration/ |
| Q-IA-54 | Agent Guard with design partners only | The Evo Agent Guard for Cursor is currently being built with security-sensitive design partners running Cursor agents in production. | snyk.io_blog_evo_agent_guard_cursor_integration_ | https://snyk.io/blog/evo-agent-guard-cursor-integration/ |
| Q-IA-55 | Agent Guard strips secrets | If a developer pastes a secret or token into a prompt, Evo Agent Guard can prevent it from ever reaching the model provider. | snyk.io_blog_evo_agent_guard_cursor_integration_ | https://snyk.io/blog/evo-agent-guard-cursor-integration/ |
| Q-IA-56 | Agent Scan threats (known) | Agent Scan helps you discover all your installed agent components (harnesses, MCP servers, and skills) and scans them for common threats like prompt injections, sensitive data handling, or malware payloads hidden in natural language. | raw.githubusercontent.com_snyk_agent_scan_main_README.md | https://raw.githubusercontent.com/snyk/agent-scan/main/README.md |
| Q-IA-57 | Agent Scan sends data to API | It sends the component information needed for analysis, including agent application details, MCP server configurations and signatures, tool names and descriptions, and skill content. | raw.githubusercontent.com_snyk_agent_scan_main_README.md | https://raw.githubusercontent.com/snyk/agent-scan/main/README.md |
| Q-IA-58 | Agent Scan malicious skill code | The skill contains code patterns associated with behavior such as data exfiltration, credential theft, backdoors, or obfuscated payloads. | raw.githubusercontent.com_snyk_agent_scan_main_docs_risks.md | https://raw.githubusercontent.com/snyk/agent-scan/main/docs/risks.md |
| Q-IA-59 | Agent Scan destructive capabilities | The server exposes tools that can modify shared infrastructure, execute system commands, or affect other users and services. | raw.githubusercontent.com_snyk_agent_scan_main_docs_risks.md | https://raw.githubusercontent.com/snyk/agent-scan/main/docs/risks.md |
| Q-IA-60 | Invariant proxy intercepts (known) | Guardrails integrates transparently as MCP or LLM proxy, checking and intercepting tool calls automatically based on your rules. | raw.githubusercontent.com_invariantlabs_ai_invariant_main_README.md | https://raw.githubusercontent.com/invariantlabs-ai/invariant/main/README.md |
| Q-IA-61 | Invariant user-written rules (known) | Guardrailing rules are simple Python-inspired matching rules, that can be written to identify and prevent malicious agent behavior | raw.githubusercontent.com_invariantlabs_ai_invariant_main_README.md | https://raw.githubusercontent.com/invariantlabs-ai/invariant/main/README.md |
| Q-IA-62 | Cisco scanner engines | The MCP Scanner combines Cisco AI Defense inspect API, YARA rules and LLM-based analysis to detect malicious MCP tools. | raw.githubusercontent.com_cisco_ai_defense_mcp_scanner_main_README.md | https://raw.githubusercontent.com/cisco-ai-defense/mcp-scanner/main/README.md |
| Q-IA-63 | Cisco scans PyPI packages | Download and scan PyPI packages inside a Docker sandbox with behavioral analysis. | raw.githubusercontent.com_cisco_ai_defense_mcp_scanner_main_README.md | https://raw.githubusercontent.com/cisco-ai-defense/mcp-scanner/main/README.md |
| Q-IA-64 | Cisco offline CI scanning | Scan pre-generated JSON files without live server connections - perfect for CI/CD pipelines and air-gapped environments | raw.githubusercontent.com_cisco_ai_defense_mcp_scanner_main_README.md | https://raw.githubusercontent.com/cisco-ai-defense/mcp-scanner/main/README.md |
| Q-IA-65 | Lasso scanner detects hidden instructions | Detects hidden instructions, sensitive file patterns, and malicious actions | raw.githubusercontent.com_lasso_security_mcp_gateway_main_README.md | https://raw.githubusercontent.com/lasso-security/mcp-gateway/main/README.md |
| Q-IA-66 | Lasso reputation blocking | Blocks risky MCPs based on reputation scores (threshold: 30) and security analysis | raw.githubusercontent.com_lasso_security_mcp_gateway_main_README.md | https://raw.githubusercontent.com/lasso-security/mcp-gateway/main/README.md |
| Q-IA-67 | Lasso token masking | MCP Gateway will automatically mask the sensitive token in the response, preventing exposure of credentials while still providing the needed functionality. | raw.githubusercontent.com_lasso_security_mcp_gateway_main_README.md | https://raw.githubusercontent.com/lasso-security/mcp-gateway/main/README.md |
| Q-IA-68 | Lasso plugin needs API key | Obtain a Lasso API key | raw.githubusercontent.com_lasso_security_mcp_gateway_main_README.md | https://raw.githubusercontent.com/lasso-security/mcp-gateway/main/README.md |
| Q-IA-69 | Docker gateway blocks secrets | Block secrets from being/received sent to/from tools | docs.docker.com_reference_cli_docker_mcp_gateway_run_ | https://docs.docker.com/reference/cli/docker/mcp/gateway/run/ |
| Q-IA-70 | Docker gateway blocks network | Block tools from accessing forbidden network resources | docs.docker.com_reference_cli_docker_mcp_gateway_run_ | https://docs.docker.com/reference/cli/docker/mcp/gateway/run/ |
| Q-IA-71 | MCP servers no host filesystem | By default, MCP Servers have no access to the host filesystem. | docs.docker.com_ai_mcp_catalog_and_toolkit_toolkit_ | https://docs.docker.com/ai/mcp-catalog-and-toolkit/toolkit/ |
| Q-IA-72 | Veto content-hash in kernel | Veto Exec applies content-hash decisions in the kernel to executable launches from any process in the environment. | ona.com_docs_ona_organizations_policies_executable_deny_list | https://ona.com/docs/ona/organizations/policies/executable-deny-list |
| Q-IA-73 | Veto fails open on hash failure | If the kernel cannot compute an executable hash for a launch because of an internal failure, execution is allowed. | ona.com_docs_ona_organizations_policies_executable_deny_list | https://ona.com/docs/ona/organizations/policies/executable-deny-list |
| Q-IA-74 | Veto Enterprise only | Available on the Enterprise plan. | ona.com_docs_ona_organizations_policies_executable_deny_list | https://ona.com/docs/ona/organizations/policies/executable-deny-list |
| Q-IA-75 | Veto exec only | Veto currently enforces at the exec gate. | ona.com_stories_introducing_veto_security_for_the_next_era_of_software | https://ona.com/stories/introducing-veto-security-for-the-next-era-of-software |
| Q-IA-76 | Socket Firewall blocks transitive malware | Blocks malicious packages at any dependency depth, including transitive dependencies | docs.socket.dev_docs_socket_firewall_overview | https://docs.socket.dev/docs/socket-firewall-overview |
| Q-IA-77 | Free tier passes unknown packages | Unknown or unscanned versions of packages will not be blocked by Socket Firewall Free. | socket.dev_blog_introducing_socket_firewall | https://socket.dev/blog/introducing-socket-firewall |
| Q-IA-78 | Free tier only warns on AI-detected malware | Socket Firewall Free will display a warning if AI-detected potential malware is requested by a package manager but it will not block the associated network traffic. | socket.dev_blog_introducing_socket_firewall | https://socket.dev/blog/introducing-socket-firewall |
| Q-IA-79 | Cached packages not checked | If there are no network requests, as is the case when artifacts are cached locally, there is nothing for sfw to block. | socket.dev_blog_introducing_socket_firewall | https://socket.dev/blog/introducing-socket-firewall |
| Q-IA-80 | Socket hook score threshold | denies the install when the package's supply chain score is below `20` (known malware, typosquats, high-risk supply chain signals). | raw.githubusercontent.com_SocketDev_socket_mcp_main_docs_commands.md | https://raw.githubusercontent.com/SocketDev/socket-mcp/main/docs/commands.md |
| Q-IA-81 | Socket hook best-effort | A best-effort guardrail, not a complete defense. | raw.githubusercontent.com_SocketDev_socket_mcp_main_docs_commands.md | https://raw.githubusercontent.com/SocketDev/socket-mcp/main/docs/commands.md |
| Q-IA-82 | Socket hook misses manifest edits | If Claude edits a manifest directly | raw.githubusercontent.com_SocketDev_socket_mcp_main_docs_commands.md | https://raw.githubusercontent.com/SocketDev/socket-mcp/main/docs/commands.md |
| Q-IA-83 | Socket hook fails open | Network, timeout, or parse errors all fail open | raw.githubusercontent.com_SocketDev_socket_mcp_main_docs_commands.md | https://raw.githubusercontent.com/SocketDev/socket-mcp/main/docs/commands.md |
| Q-IA-84 | Safe Chain blocks malware downloads | If malware is detected in any package (including deep dependencies), the proxy blocks the download before the malicious code reaches your machine. | raw.githubusercontent.com_AikidoSec_safe_chain_main_README.md | https://raw.githubusercontent.com/AikidoSec/safe-chain/main/README.md |
| Q-IA-85 | Safe Chain 48-hour age gate | By default, the minimum package age is 48 hours. | raw.githubusercontent.com_AikidoSec_safe_chain_main_README.md | https://raw.githubusercontent.com/AikidoSec/safe-chain/main/README.md |
| Q-IA-86 | Device Protection extends to extensions | builds on Safe Chain, extending package and extension security across more ecosystems | raw.githubusercontent.com_AikidoSec_safe_chain_main_README.md | https://raw.githubusercontent.com/AikidoSec/safe-chain/main/README.md |
| Q-IA-87 | Trajectory marker example (known) | A marker is a YAML rule that finds a named behavior in a captured agent session, such as a force-push or a failed test. | raw.githubusercontent.com_datadog_labs_trajectory_main_docs_MARKERS.md | https://raw.githubusercontent.com/datadog-labs/trajectory/main/docs/MARKERS.md |
| Q-IA-88 | Trajectory security enforce mode | In enforce mode it can block a tool call and tell the model to refuse a prompt, and it observes everything else. | raw.githubusercontent.com_datadog_labs_trajectory_main_plugin_trajectory_security_README.md | https://raw.githubusercontent.com/datadog-labs/trajectory/main/plugin/trajectory-security/README.md |
| Q-IA-89 | Trajectory fails open under load | Under overload, Trajectory does not queue a foreground operation. It lets the operation continue at once and records the degraded evaluator outcome. | raw.githubusercontent.com_datadog_labs_trajectory_main_plugin_trajectory_security_README.md | https://raw.githubusercontent.com/datadog-labs/trajectory/main/plugin/trajectory-security/README.md |
| Q-IA-90 | AgentMon security checks (known) | Security checks flag secrets in prompts, prompt-injection attempts and dangerous shell commands. | codenotary.com_blog_agentmon_start_ai_agent_monitoring_for_developers_and_teams | https://codenotary.com/blog/agentmon-start-ai-agent-monitoring-for-developers-and-teams |

## New primary sources

- Anthropic, Claude Code docs "Permission modes" (undated, read 2026-11-18): https://code.claude.com/docs/en/permission-modes.md
- Anthropic, Claude Code docs "Configure the sandboxed Bash tool" (undated): https://code.claude.com/docs/en/sandboxing.md
- Anthropic, Claude Code docs "Permissions", "Checkpointing", "Security" (undated): https://code.claude.com/docs/en/permissions.md, https://code.claude.com/docs/en/checkpointing.md, https://code.claude.com/docs/en/security.md
- GitHub Docs, "About cloud and local sandboxes for GitHub Copilot" (undated): https://docs.github.com/en/copilot/concepts/security-governance-and-network-settings/about-cloud-and-local-sandboxes
- GitHub changelog, "Local sandboxing for GitHub Copilot now generally available", 7 Oct 2026: https://github.blog/changelog/2026-10-07-local-sandboxing-for-github-copilot-now-generally-available/
- Cursor docs, "Agent Security" and "Run Modes" (undated): https://cursor.com/docs/agent/security.md, https://cursor.com/docs/agent/security/run-modes.md
- Google, Gemini CLI docs "Sandboxing" and "Trusted Folders" (repository, main branch): https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/cli/sandbox.md, https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/cli/trusted-folders.md
- kenryu42, CC Safety Net README (MIT): https://raw.githubusercontent.com/kenryu42/claude-code-safety-net/main/README.md
- Dicklesworthstone, dcg (Destructive Command Guard) README: https://raw.githubusercontent.com/Dicklesworthstone/destructive_command_guard/main/README.md
- Snyk, Agent Scan risk reference (v0.6+): https://raw.githubusercontent.com/snyk/agent-scan/main/docs/risks.md
- Cisco AI Defense, MCP Scanner README (Apache-2.0): https://raw.githubusercontent.com/cisco-ai-defense/mcp-scanner/main/README.md
- Lasso Security, MCP Gateway README: https://raw.githubusercontent.com/lasso-security/mcp-gateway/main/README.md
- Docker, `docker mcp gateway run` reference and "Docker MCP Toolkit" (undated): https://docs.docker.com/reference/cli/docker/mcp/gateway/run/, https://docs.docker.com/ai/mcp-catalog-and-toolkit/toolkit/
- Ona, "Veto Exec executable policy" docs (undated) and "Introducing Veto: security for the next era of software" (Mar 2026): https://ona.com/docs/ona/organizations/policies/executable-deny-list, https://ona.com/stories/introducing-veto-security-for-the-next-era-of-software
- Socket, "Socket Firewall Overview" docs and "Introducing Socket Firewall" blog (2025): https://docs.socket.dev/docs/socket-firewall-overview, https://socket.dev/blog/introducing-socket-firewall
- Socket, Socket MCP README and commands reference (Claude Code hook, MIT): https://raw.githubusercontent.com/SocketDev/socket-mcp/main/README.md, https://raw.githubusercontent.com/SocketDev/socket-mcp/main/docs/commands.md
- Aikido Security, Safe Chain README: https://raw.githubusercontent.com/AikidoSec/safe-chain/main/README.md
- Datadog, Trajectory security plugin README (preview): https://raw.githubusercontent.com/datadog-labs/trajectory/main/plugin/trajectory-security/README.md

Known, reused: Anthropic auto-mode post; Ona sandbox-escape post; Codex "Agent approvals & security"; Copilot cloud agent "Risks and mitigations" and the 9 Jun 2026 third-party validation changelog; Snyk Agent Security press release and Evo Agent Guard for Cursor blog (22 Dec 2025); Snyk Agent Scan README; Invariant README; Trajectory MARKERS; AgentMon Start blog.

## Unreachable

- None among the URLs fetched; all returned content.

## Not covered

- Detection accuracy of any of these products (I2's angle). Apart from Anthropic's known 17% figure, no product here publishes a miss or false-alarm rate.
- Kiro, Windsurf, Devin, Amp, Cline, Factory and Jules permission and sandbox controls were not read for group F (r10 covers their hooks).
- Endpoint and EDR vendors, cloud-agent sandboxes (E2B, Daytona, Docker Sandboxes microVMs), Lasso's commercial gateway, Check Point / Lakera, Pipelock, MCP-Shield, NVIDIA SkillSpector, StepSecurity, Endor Labs and Phylum: not checked.
- The licences of Socket Firewall Free, Safe Chain and Docker MCP Gateway were not checked in the saved text.
- What Snyk Agent Guard and Datadog's AI Guard / AI EDR evaluators actually check, rule by rule: not documented in the saved sources.
- Third-party commentary seen in search (Cursor allowlist CVEs, Cursor's lack of a sandbox on native Windows, Socket's CTO on agents routing around blocked installs, a reported false positive in Cisco's YARA rules) was not verified against primary sources and is not used.

---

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

---

# r14 part IC: what comparable hosted services publish about trust (code review, code security, AI coding vendors, agent observability)

Scope: vendors' own security pages, trust centres, docs, data-processing agreements and incident posts, read 2026-11-18. Anthropic, GitHub Copilot and Google data terms come from `checks/r13/part-HB.md` question 4 and are marked "(known)". Every claim below is a vendor self-report unless it says otherwise. "Not documented" means not found in the pages read for this part; most trust-centre portals (where reports, sub-processor lists and controls live) rendered empty to the fetch tool and are listed under Unreachable.

## Findings

### A. AI code review services

**CodeRabbit.**
- *What leaves / storage.* "CodeRabbit never trains models on your code and shares it with OpenAI, Anthropic or both only for reviews." (Q-IC-1). It keeps more than the review: "Cached data for private repositories is encrypted and expires within seven days. It also keeps code indexes and Learnings from your team’s feedback." (Q-IC-2), including "Code indexing in which we store vector representations of code for efficient code base context" (Q-IC-4). An opt-in setting lets "OpenAI and Anthropic model outputs and reasoning from private-repository reviews ... be included in support troubleshooting logs" (Q-IC-6, off by default per the same FAQ). A full opt-out of retention is tied to self-hosting: "On self-hosted CodeRabbit (available for Enterprise), you can opt out of all data retention at any time" (Q-IC-5).
- *Certification.* "The trust center has the SOC 2 Type II report and security details." (Q-IC-3). The trust centre itself (coderabbit.ai/trust-center and trust.coderabbit.ai) did not render; auditor not named in pages read.
- *Self-hosting / BYOM.* Only for large customers: "The self-hosted option is available for CodeRabbit Enterprise customers with 500 or more user seats." (Q-IC-7). Even then, "code and prompt data leave it only to reach the LLM provider" (Q-IC-8).
- *Disclosed incident.* Independent researchers (Kudelski Security) got remote code execution and the GitHub App private key, i.e. "read and write access to 1 million code repositories, including private ones" (Q-IC-9, researcher's account). Cause, per CodeRabbit: "RuboCop, one of our tools, was running outside our secure sandbox environment" (Q-IC-10). CodeRabbit says "The investigation identified no evidence that any customer data was accessed or that any malicious activity occurred." (Q-IC-11). It was reported "On January 24, 2025 ... through our Vulnerability Disclosure Program (VDP)" (Q-IC-12); CodeRabbit's public post is dated August 19, 2025, the same day as the researchers' write-up, about seven months after the fix.

**Greptile.**
- *Storage.* The opposite of "nothing stored": "Greptile stores customer code on an encrypted filesystem on our servers. Code remains cached on our machines until access is revoked in your code host" (Q-IC-13).
- *Training.* Greptile reserves the right to train on de-identified customer data: it "may use such data to train and improve artificial intelligence algorithms and models" (Q-IC-14), and the switch "is on by default. Greptile learns from your organization's review activity (comments, replies, reactions) to improve the code review agent." (Q-IC-15).
- *Deletion.* "Within 24 hours of administrator-initiated deletion, Greptile hard deletes all Customer Data from currently running production systems." (Q-IC-16); backups within 30 days (same page).
- *Staff access.* "These employees may view Customer Data only when necessary, and our technical controls and audit policies log every access to a customer account." (Q-IC-18).
- *Sub-processors.* LLM providers are listed in the Trust Center and "our zero data retention agreements with LLM providers are available under Resources" (Q-IC-20); the trust portal did not render, so the names are not verified. Cloud is AWS; no region stated (not documented).
- *Certification.* "Request our SOC 2 Type II report, bridge letter, and latest penetration test report from the Trust Center" (Q-IC-17): one of the few vendors to offer a bridge letter and the pen-test report.
- *Self-hosting.* "Self-hosted customers bring their own LLM provider by configuring its base URL and keys." (Q-IC-19).

**Qodo (formerly CodiumAI; Qodo Merge = PR-Agent).**
- *Retention claims contradict each other.* Homepage: "Your code is analyzed and discarded. Nothing stored, logged, or used to train models." (Q-IC-21). Enterprise page: "Zero data retention agreement and 48-hour log retention" (Q-IC-22). The same enterprise page calls Qodo "SOC2-ready, zero external data exposure." (Q-IC-23) and also lists "SOC 2 Type II"; the trust portal (SecurityPal) text lists only "SOC 2" with no type. Qodo's own glossary page says the zero-retention agreement is with one provider: "The Qodo Trust Center describes this as a zero data retention agreement with OpenAI for paying customers" (Q-IC-24).
- *Deployment.* Multi-tenant, single-tenant and on-premises; the docs describe single-tenant and on-premises with the identical sentence "A dedicated Qodo instance running within your own VPC." (Q-IC-25), so where single-tenant actually runs is unclear. With self-hosted models "code never reaches a third-party model API" (Q-IC-26).
- *Disclosed incidents.* Kudelski Security (independent) leaked a Qodo Merge Pro AWS key "that had Administrator permissions and how we obtained Remote Code Execution on their GitHub app production server" (Q-IC-27); "All the vulnerabilities described in this blog post have been fixed as of October 2025." (Q-IC-28). Qodo's own post: "In the course of demonstrating impact, the researcher accessed sensitive credentials." (Q-IC-29) and "we have found no indication that this vulnerability has been exploited in the wild nor has any evidence of customer data being accessed, exposed, or otherwise compromised." (Q-IC-30). Qodo's post does not mention the key's administrator scope.

**Graphite (now part of Cursor, per evidence.md).**
- "We are SOC 2 Type II compliant, passing a rigorous auditing procedure established by the American Institute of Certified Public Accountants (AICPA)." (Q-IC-31); report via trust centre (Q-IC-32). AI features "are opt-in and do not store or train on your data." (Q-IC-33). The privacy page still describes only the older feature: "Graphite’s AI Summarize feature on the app utilizes Anthropic’s API" (Q-IC-34); data handling for the current AI reviewer, residency, self-hosting and incidents: not documented in pages read.

**cubic.**
- Certification is Type I only: "cubic is SOC 2 Type 1 compliant" (Q-IC-35), a point-in-time design audit, not operating effectiveness. Data is encrypted at rest "including database records and object storage" (Q-IC-36), but the privacy page states no retention period and no "code not stored" commitment. Training: "Our agreements with these subprocessors explicitly prohibit using Customer Code to train their own models." (Q-IC-37). Sub-processor list is on trust.cubic.dev (did not render). Residency, self-hosting, incidents: not documented.

**CodeAnt AI.**
- "Code is analyzed in memory, not stored. We keep findings metadata only." (Q-IC-38). "Controls are audited yearly, with a signed BAA. Reports are shared under NDA." (Q-IC-39). Sprinto trust centre: "CodeAnt AI is SOC 2 Type II certified and HIPAA compliant." (Q-IC-41), dated Dec 19, 2025; it lists sub-processors (GCP, Azure, AWS, HubSpot, Stripe, Slack, "+8 more") but the FAQ answers on training and zero retention were not in the fetched text (not documented). "Deploy in your VPC on AWS, GCP, or Azure or fully on-premises." (Q-IC-40).

**Baz.**
- "Baz is SOC 2 certified and runs in isolated AWS environments." (Q-IC-42), type not stated. On SaaS, "Code is queried and processed on Baz infrastructure during analysis, handled transiently, and wiped as soon as the review completes or errors out." (Q-IC-43). Models: "Baz routes each agent to frontier models from Anthropic, OpenAI, and Google, with automatic fallback when a provider is unavailable." (Q-IC-44); no statement on those providers' retention or training (not documented). "Private Mode is an option on SaaS for organizations with strict data residency requirements." (Q-IC-45), keeping repositories in the customer's VPC, and full self-hosting: "Choose Self-hosted if the control plane and agent runtime need to run in your own cloud too." (Q-IC-46). Vulnerability reports go to a named executive by email; "Currently, we do not have a bug bounty program." (Q-IC-47).

**Sourcery.**
- Docs: "Sourcery does not retain your code after a review. None of your code is used by OpenAI, Anthropic, or Sourcery to train any model. Sourcery is SOC 2 Type 2 certified." (Q-IC-48). What is sent: "Sourcery sends the relevant sections of the diff and that context to OpenAI and Anthropic" (Q-IC-49). Provider retention per docs: "Anthropic retains nothing. Sourcery has a zero-day retention agreement with Anthropic." (Q-IC-50).
- The DPA (effective Jul 27, 2026) lists a different provider set and a weaker promise: "None of these providers use Client data to train their models, and none retain it for more than 30 days. Zero-retention options are available on request." (Q-IC-51), with "Microsoft (Azure OpenAI): Code review and coding assistant model inference. Deployed in Sweden, within the EEA." (Q-IC-52). Account data: "Account data and product usage data are stored in the United Kingdom and the European Economic Area." (Q-IC-53).
- Bring-your-own-LLM is described as both "available on the Team plan." (Q-IC-54) and "available on the Enterprise plan." (Q-IC-55). Self-hosting via sales (Q-IC-56). The SOC 2 report and DPA are requested through a third-party trust portal (Q-IC-57).

### B. Code-security and analysis services

**Snyk.**
- Snyk Code: "Your code is removed and is not stored in the Snyk network or logs." (Q-IC-58), after a cache of "For AWS tenants - EU/AU/Private Tenant: 24 to 48 hours under the S3 policy" (Q-IC-59). Training: "Snyk Code does not use any customer code (1) for engine training purposes or (2) to extract examples to show possible fixes." (Q-IC-60). Other features do store repository contents temporarily (Go modules, .NET, reachability) per the same page.
- Residency: "Regional hosting and data residency are available only for Enterprise plans." (Q-IC-61), with an EU region "SNYK-EU-01 (Germany, Frankfurt)" (Q-IC-62), but "Thus, not all data types can be stored within your region of choice." (Q-IC-63).
- Certification: "Snyk’s infrastructure is certified as compliant with ISO 27001, ISO 27017, and SOC 2 Type II standards." (Q-IC-64); auditor not named in pages read; trust.snyk.io did not render. Single-tenant option: "Single-Tenant SaaS : Private Cloud - An isolated and fully managed instance of the Snyk developer security platform." (Q-IC-65).

**Sonar (SonarQube Cloud).**
- Clearest certification statement in this set: "At the company level, Sonar maintains both ISO 27001:2022 certification and SOC 2 Type II attestation for all products and services." (Q-IC-66); "An NDA is required to access the SOC 2 Type II report" (Q-IC-67); pen-test reports per product are in the Security Profile (Q-IC-72).
- Residency by default: "US hosting is in Northern Virginia (AWS us-east-1) and EU hosting is in Frankfurt, Germany (AWS eu-central-1)." (Q-IC-68) (EU is the default per the same page).
- Storage: "We do not store all the source code from your repository, only the source code from your most recent scans." (Q-IC-69). Staff access: private code is visible to the customer's organisation "in addition to a few SonarQube Cloud Operations team members, and for support purposes only." (Q-IC-70). Keys: "with Sonar-managed keys" (Q-IC-71); no customer-managed key option found. Training on code and AI-feature data handling: not documented on the trust page. Self-hosting: SonarQube Server exists (product, not a hosted-service option).

**Semgrep.**
- What leaves: "Relevant data, including portions of source code, is sent outside your repository to AI subprocessors for analysis." (Q-IC-73). Providers: "All Semgrep AI subprocessors operate under zero data retention agreements by default." (Q-IC-74); DPAs with them are requestable via the trust portal (Q-IC-80).
- Semgrep's own retention is long and stated plainly: detection source data (prompts, responses, code snippets, full files) "Source data is retained for up to 6 months unless otherwise noted." (Q-IC-75); finding-remediation data "This data is retained indefinitely unless otherwise noted." (Q-IC-76). An opt-in minimal-retention policy means "AI prompts and code are not logged or captured by observability tools" (Q-IC-77).
- "Semgrep Inc. is SOC 2 Type II certified." (Q-IC-78); trust.semgrep.dev returned 403. BYOK: "OpenAI with your own API key (BYOK)" (Q-IC-79) plus Bedrock, Azure, Anthropic. Residency and incidents: not documented in pages read.

**GitGuardian.**
- Evidence-backed certification: "Since 2022, GitGuardian has successfully maintained compliance with AICPA Service Organization Control (SOC) 2 Type II audit standard." (Q-IC-81); "GitGuardian is audited by Prescient Assurance" (Q-IC-82), the only code-scanning vendor here that names its auditor on a public page. Breach notice: "Customers affected by a security incident are notified within 48 hours of GitGuardian becoming aware." (Q-IC-83). "GitGuardian third parties do not have access to production systems." (Q-IC-87).
- Storage is minimal by design: it keeps "The precise patch of the commits for which GitGuardian has detected secrets" (Q-IC-84), not every commit.
- EU: "Business or Enterprise plan customers can request data residency in the EU when creating a new account." (Q-IC-85), with no migration for existing accounts (Q-IC-88). Self-hosted with "Air-Gap Support : Deploy in completely isolated environments" (Q-IC-86). Training: not documented.

**Socket.**
- Narrowest data take: "We never read, collect, or analyze your source code." (Q-IC-89); "The only files we collect from your repository are dependency manifests, lockfiles, and related configuration files" (Q-IC-90), although "the GitHub App requests read and write access to repository contents" (Q-IC-91). The only public SOC 2 Type 2 evidence found is a 2023 post covering "a 3-month window ending in February 2023." (Q-IC-92). No trust centre, residency, retention or training statement found (not documented).

### C. AI coding vendors' business offers

**Anthropic (known).** Claude Code sends all prompts and outputs; no training under commercial terms; 30-day standard retention, zero retention by approval; `/feedback` transcripts kept 5 years (Q-HB-47 to Q-HB-50, part HB). Certifications, residency and sub-processors: trust.anthropic.com did not render (not verified). Cursor's docs add that some Anthropic models run outside zero-retention terms: "Anthropic stores their inputs and outputs to run automatic and human harm-prevention reviews." (Q-IC-104, Cursor's statement about its provider).

**OpenAI.** API: "OpenAI may securely retain API inputs and outputs for up to 30 days to provide the services and to identify abuse." (Q-IC-93); "You can also request zero data retention (ZDR) for eligible endpoints if you have a qualifying use-case." (Q-IC-94). "By default, we do not use your business data for training our models." (Q-IC-95). Access includes outside contractors: "specialized third-party contractors who are bound by confidentiality and security obligations, solely to review for abuse and misuse." (Q-IC-97). "Our API Platform has been audited and certified for SOC 2 Type 2 compliance." (Q-IC-96). Disclosed incident at an analytics sub-processor (Mixpanel, Nov 2025): "No chat, API requests, API usage data, passwords, credentials, API keys, payment details, or government IDs were compromised or exposed." (Q-IC-98); "After reviewing this incident, OpenAI has terminated its use of Mixpanel." (Q-IC-99). Residency options were not stated on the pages read (not documented here).

**GitHub Copilot (known).** Session data includes prompts, responses, tools used and file changes; Copilot chat on github.com retained for the life of the account from late Sep 2026 (Q-HB-56, Q-HB-57). Copilot trust FAQ rendered empty (unverified).

**Google Gemini for Google Cloud (known).** No training on prompts or responses (Q-HB-61). The data-governance page was served in Chinese to the fetcher; nothing further quoted.

**Cursor.**
- "Cursor holds AIUC-1, ISO/IEC 27001:2022, and ISO/IEC 42001:2023 certifications, along with a SOC 2 Type II attestation." (Q-IC-100), the only vendor in this set claiming ISO/IEC 42001; "Certificates and reports are available on request at trust.cursor.com" (Q-IC-101) (portal did not render).
- Requests always pass through Cursor's backend (known, Q-HB-53). Privacy Mode: "Privacy Mode is on by default for Enterprise teams." (Q-IC-106); abuse-review storage exception (known, Q-HB-55). Cached files are protected so that "these encryption keys only exist on our servers for the duration of a request." (Q-IC-108).
- Residency: "Today, customers can enroll in US-only data residency (inference, processing, and storage in the US)." (Q-IC-102); "Broader EU support and additional regions are in active development." (Q-IC-103). CMEK for enterprise (Q-IC-105, covers Cloud Agent data per the same page). "Our list of subprocessors is published on our trust portal" (Q-IC-107); "Cursor does not use or maintain any infrastructure in China." (Q-IC-109). Self-hosting: not offered (not documented).

**JetBrains AI.** Training is opt-in at company level: "Detailed code-related data can be used for product improvement and training AI models." (Q-IC-110); "We do not collect Detailed code-related data from our commercial users unless explicit, informed consent has been obtained in advance." (Q-IC-112); "We apply a 1-year data retention period for this data." (Q-IC-111); "The collected data remains stored within the European Economic Area (EEA)." (Q-IC-113). Third-party LLM provider retention, certifications and the on-premises AI Enterprise offer: AI Enterprise page rendered empty (not verified).

### D. Agent and LLM observability platforms

**Langfuse (ClickHouse).** What leaves: "Traces from an LLM application carry prompts, completions, and user identifiers" (Q-IC-114). "Langfuse Cloud is SOC 2 Type II and ISO 27001 compliant, GDPR compliant, and offers a HIPAA-ready region." (Q-IC-115); "Independent penetration tests occur annually, plus continuous vulnerability scans." (Q-IC-118). EU residency in Ireland: "The EU region stores customer data in three systems, all in eu-west-1" (Q-IC-116). Self-hosting is the same open-source code, "released under an MIT license with all core features and no scale limits." (Q-IC-119), but "The certifications are described for Langfuse Cloud; a self-hosted deployment runs the same codebase, but the audit scope is the managed service." (Q-IC-117). It offers "a published sub-processor list, project-level retention" (Q-IC-129), and its own page admits a gap: "The documentation does not state where sub-processors or support personnel operate; those details are in the DPA and the published sub-processor list." (Q-IC-120). Training on traces: not documented.

**LangSmith (LangChain).** Its AI "Engine" sends trace content to model providers: "Trace content sent to Engine can include user messages, tool outputs, and PII, and this content is sent to model subprocessors under zero data retention for each analysis task." (Q-IC-121); "Engine’s model subprocessors (currently OpenAI, Anthropic, Fireworks, and Baseten) are configured for zero data retention" (Q-IC-122), but "LangChain selects the specific model used for each Engine task across these subprocessors, and may change selections within that set without separate notification." (Q-IC-123). "Engine is opt-in, advisory, and never trains on your data, and it runs under LangSmith’s SOC 2 Type II and ISO 27001 controls." (Q-IC-124). Regions (GCP US, GCP EU, GCP APAC, AWS US) are on every plan: "Yes, you can sign up for supported regional instances on all plans including free plans." (Q-IC-125), but "We do not support migration between regions at this time" (Q-IC-126) and "We do not have a legal entity in the EU for customer contracting today." (Q-IC-127). Self-hosted deployments exist (Q-IC-128). Trace retention periods: not documented in pages read.

## Matrix

Columns: (1) what leaves and whether it can be limited; (2) retention, deletion, zero-retention; (3) training on customer code; (4) who can read it (staff, sub-processors incl. model providers); (5) residency / EU hosting; (6) certifications and report access; (7) self-host, bring-your-own-model, customer-managed keys; (8) disclosed incidents. "n.d." = not documented in pages read.

| Vendor | (1) What leaves | (2) Retention / deletion / ZDR | (3) Training | (4) Who can read | (5) Residency | (6) Certs, reports | (7) Self-host / BYOM / CMEK | (8) Incidents |
|---|---|---|---|---|---|---|---|---|
| CodeRabbit | repo cloned; code to OpenAI/Anthropic (Q-IC-1) | cache ≤7 days, indexes and Learnings kept (Q-IC-2, Q-IC-4); full opt-out only self-hosted (Q-IC-5) | no (Q-IC-1) | OpenAI, Anthropic (Q-IC-1); support logs opt-in (Q-IC-6) | n.d. | SOC 2 Type II, report in trust centre (Q-IC-3); auditor n.d. | self-host ≥500 seats, BYO model (Q-IC-7, Q-IC-8) | RCE + GitHub App key, 2025 (Q-IC-9 to Q-IC-12) |
| Greptile | whole repo stored (Q-IC-13) | until access revoked; 24 h deletion, backups 30 days (Q-IC-13, Q-IC-16); provider ZDR (Q-IC-20) | de-identified data, on by default (Q-IC-14, Q-IC-15) | logged staff access (Q-IC-18); LLM list in trust centre (Q-IC-20) | n.d. (AWS, region n.d.) | SOC 2 Type II + bridge letter + pen test (Q-IC-17) | self-host with own LLM (Q-IC-19) | n.d. |
| Qodo | n.d. in docs read | "nothing stored, logged" vs 48 h logs (Q-IC-21, Q-IC-22) | no (Q-IC-21) | OpenAI ZDR for paying customers (Q-IC-24) | single-tenant/on-prem (Q-IC-25) | "SOC 2 Type II" vs "SOC2-ready" (Q-IC-23) | on-prem, own models (Q-IC-26) | AWS admin key + RCE, 2025 (Q-IC-27 to Q-IC-30) |
| Graphite | n.d. for AI reviewer | AI features don't store (Q-IC-33) | no (Q-IC-33) | Anthropic (Q-IC-34) | n.d. | SOC 2 Type II, report via trust centre (Q-IC-31, Q-IC-32) | n.d. | n.d. |
| cubic | n.d. | n.d. (encrypted DB and object storage, Q-IC-36) | providers barred (Q-IC-37) | list in trust centre (unreachable) | n.d. | SOC 2 Type 1 only (Q-IC-35) | n.d. | n.d. |
| CodeAnt AI | n.d. | in memory, findings metadata kept (Q-IC-38) | n.d. | n.d. (trust centre lists cloud and SaaS sub-processors, model providers not shown) | n.d. | SOC 2 Type II, reports under NDA (Q-IC-39, Q-IC-41) | VPC or on-prem (Q-IC-40) | n.d. |
| Baz | transient analysis (Q-IC-43) | wiped after review (Q-IC-43) | n.d. | Anthropic, OpenAI, Google (Q-IC-44) | Private Mode keeps repos in VPC (Q-IC-45) | "SOC 2 certified", type n.d. (Q-IC-42) | self-host (Q-IC-46) | n.d.; no bug bounty (Q-IC-47) |
| Sourcery | diff + related context (Q-IC-49) | none kept; providers 0 days vs ≤30 days (Q-IC-48, Q-IC-50, Q-IC-51) | no (Q-IC-48, Q-IC-51) | Azure OpenAI Sweden, Anthropic, OpenAI (Q-IC-52) | account data UK/EEA (Q-IC-53) | SOC 2 Type 2, report on request (Q-IC-48, Q-IC-57) | BYO LLM, Team vs Enterprise (Q-IC-54, Q-IC-55); self-host (Q-IC-56) | n.d. |
| Snyk | repo code for one-time analysis (Q-IC-58) | cache 24–48 h EU (Q-IC-59) | no (Q-IC-60) | n.d. in pages read | EU Frankfurt, Enterprise only, partial (Q-IC-61 to Q-IC-63) | ISO 27001, 27017, SOC 2 Type II (Q-IC-64) | single-tenant (Q-IC-65) | n.d. |
| SonarQube Cloud | scan report with source (Q-IC-69) | latest scans only; delete anytime (Q-IC-69) | n.d. | few ops staff for support (Q-IC-70) | EU Frankfurt default, US (Q-IC-68) | ISO 27001:2022 + SOC 2 Type II, NDA; pen tests (Q-IC-66, Q-IC-67, Q-IC-72) | Sonar-managed keys only (Q-IC-71) | n.d. |
| Semgrep | source portions to AI providers (Q-IC-73) | provider ZDR (Q-IC-74); Semgrep 6 months / indefinite (Q-IC-75, Q-IC-76); minimal-retention opt-in (Q-IC-77) | providers barred (Q-IC-74) | AI providers, DPAs on request (Q-IC-80) | n.d. | SOC 2 Type II (Q-IC-78) | BYOK models (Q-IC-79) | n.d. |
| GitGuardian | commits scanned server-side | only patches with secrets (Q-IC-84) | n.d. | no third-party prod access (Q-IC-87) | EU for new Business/Enterprise accounts (Q-IC-85, Q-IC-88) | SOC 2 Type II since 2022, auditor named (Q-IC-81, Q-IC-82) | self-host, air-gap (Q-IC-86) | n.d.; 48 h notice promise (Q-IC-83) |
| Socket | manifests and lockfiles only (Q-IC-89, Q-IC-90) | n.d. | n.d. | n.d. | n.d. | SOC 2 Type 2, 2023 window (Q-IC-92) | n.d. | n.d. |
| Anthropic (known) | prompts + outputs (Q-HB-47) | 30 days; ZDR by approval; feedback 5 years (Q-HB-49, Q-HB-50) | no, commercial (Q-HB-48) | n.d. (portal unreachable) | n.d. | n.d. (portal unreachable) | n.d. | n.d. |
| OpenAI | API inputs/outputs | ≤30 days; ZDR on request (Q-IC-93, Q-IC-94) | no by default (Q-IC-95) | staff + abuse contractors (Q-IC-97) | n.d. | SOC 2 Type 2 (Q-IC-96) | n.d. | Mixpanel sub-processor, 2025 (Q-IC-98, Q-IC-99) |
| GitHub Copilot (known) | prompts, responses, tools, file changes (Q-HB-56) | life of account for github.com chat (Q-HB-57) | n.d. here | n.d. | n.d. | n.d. (trust FAQ empty) | n.d. | n.d. |
| Google Gemini (known) | n.d. | n.d. | no (Q-HB-61) | n.d. | n.d. | n.d. | n.d. | n.d. |
| Cursor | all requests via backend (Q-HB-53) | ZDR with Privacy Mode, abuse exception (Q-HB-55, Q-IC-106) | no in Privacy Mode (Q-HB-54) | list in trust portal (Q-IC-107); some Anthropic models retain (Q-IC-104) | US only; EU "in development" (Q-IC-102, Q-IC-103) | ISO 27001, ISO 42001, AIUC-1, SOC 2 Type II, on request (Q-IC-100, Q-IC-101) | CMEK enterprise (Q-IC-105); no self-host | n.d. |
| JetBrains AI | n.d. | detailed data 1 year (Q-IC-111) | yes if company opts in (Q-IC-110, Q-IC-112) | n.d. | EEA storage (Q-IC-113) | n.d. | n.d. (page empty) | n.d. |
| Langfuse | prompts, completions, user IDs (Q-IC-114) | project-level retention (Q-IC-129) | n.d. | sub-processor locations not stated (Q-IC-120) | EU Ireland (Q-IC-116) | SOC 2 Type II + ISO 27001 for Cloud only; pen tests (Q-IC-115, Q-IC-117, Q-IC-118) | MIT self-host (Q-IC-119) | n.d. |
| LangSmith | traces incl. PII to Engine models (Q-IC-121) | providers ZDR (Q-IC-122); trace retention n.d. | Engine no (Q-IC-124) | OpenAI, Anthropic, Fireworks, Baseten, may change (Q-IC-122, Q-IC-123) | GCP EU on all plans; no EU entity (Q-IC-125 to Q-IC-127) | SOC 2 Type II + ISO 27001 (Q-IC-124) | self-hosted (Q-IC-128) | n.d. |

**Evidence versus bare statement.** Claims that point to an audit artefact a customer can request: Greptile (SOC 2 Type II report, bridge letter, pen-test report, Q-IC-17), Sonar (ISO certificate and SOC 2 report under NDA, per-product pen-test reports, Q-IC-66, Q-IC-67, Q-IC-72), GitGuardian (auditor named, Q-IC-82), Cursor (certificates and pen-test summary on request, Q-IC-100, Q-IC-101), Sourcery and CodeAnt (report on request / under NDA, Q-IC-48, Q-IC-39), Langfuse (pen-test results, Q-IC-118). Bare or weak statements: Baz "SOC 2 certified" with no type (Q-IC-42); Qodo's "SOC2-ready" beside "SOC 2 Type II" and "nothing stored, logged" beside 48-hour logs (Q-IC-21 to Q-IC-23); Snyk states its certifications on a marketing page with no auditor or report route named in the pages read (Q-IC-64); Socket's only public evidence is a 2023 announcement (Q-IC-92); cubic's Type I (Q-IC-35). No vendor here publishes its audit report openly; all gate it behind request, NDA or a trust portal that did not render for automated fetches.

## What this means

- **"We don't keep your code" covers less than it sounds.** The vendors that state retention plainly all keep something: CodeRabbit caches code for up to seven days and keeps vector indexes and Learnings (Q-IC-2, Q-IC-4); Greptile keeps the whole repository until access is revoked (Q-IC-13); Semgrep keeps prompts and code snippets for up to six months and findings indefinitely (Q-IC-75, Q-IC-76); Snyk caches 24–48 hours (Q-IC-59). Qodo's homepage "nothing stored, logged" contradicts its own 48-hour log retention (Q-IC-21, Q-IC-22).
- **Model providers are the common sub-processor, and the promises about them vary between a vendor's own pages.** Most code-review services send code to OpenAI and/or Anthropic (Q-IC-1, Q-IC-44, Q-IC-49). Sourcery's docs promise zero retention at Anthropic while its DPA allows up to 30 days for all providers (Q-IC-50, Q-IC-51); LangSmith may switch models within its sub-processor set without notice (Q-IC-123); Cursor needs admin approval for Anthropic models that keep inputs for harm review (Q-IC-104). Training: every vendor here says no training on customer code by default except Greptile, whose de-identified-data training is on by default (Q-IC-14, Q-IC-15), and JetBrains, which trains on opted-in company data kept for one year (Q-IC-110, Q-IC-111).
- **SOC 2 Type II is near-universal; anything beyond it is rare.** Only Sonar, Snyk, Cursor, Langfuse and LangSmith also claim ISO/IEC 27001 (Q-IC-66, Q-IC-64, Q-IC-100, Q-IC-115, Q-IC-124); only Cursor claims ISO/IEC 42001 (Q-IC-100); no vendor read claims BSI C5. Only GitGuardian names its auditor (Q-IC-82). cubic holds Type I only (Q-IC-35), and Socket's public evidence dates from 2023 (Q-IC-92).
- **EU hosting is an enterprise add-on or missing.** Sonar hosts in the EU by default (Q-IC-68); Langfuse and LangSmith offer EU regions on all plans (Q-IC-116, Q-IC-125); Snyk and GitGuardian restrict it to Enterprise or Business tiers, Snyk only for some data types (Q-IC-61, Q-IC-63, Q-IC-85); Cursor offers US-only residency with EU "in active development" (Q-IC-102, Q-IC-103); no AI code-review vendor read documents an EU region. Self-hosting is offered by almost every code-review vendor, but often sales-gated (CodeRabbit at 500+ seats, Q-IC-7), and Langfuse notes its certifications do not cover self-hosted installs (Q-IC-117).
- **The two disclosed incidents in AI code review are the same failure, and both were found by one outside team.** CodeRabbit and Qodo each ran a tool outside the sandbox or let PR content reach configuration, leading to remote code execution and secrets that gave write access to customers' repositories (Q-IC-9, Q-IC-10, Q-IC-27). Both vendors say no customer data was accessed (Q-IC-11, Q-IC-30), a claim no independent party verified, and CodeRabbit's public account came about seven months after the fix (Q-IC-12). OpenAI's disclosure concerned an analytics sub-processor, not its own systems (Q-IC-98).

## Quote table

| Q-IC-1 | CodeRabbit: no training, code to OpenAI/Anthropic | CodeRabbit never trains models on your code and shares it with OpenAI, Anthropic or both only for reviews. | coderabbit.ai_security | https://www.coderabbit.ai/security |
| Q-IC-2 | CodeRabbit keeps cache, indexes, Learnings | Cached data for private repositories is encrypted and expires within seven days. It also keeps code indexes and Learnings from your team’s feedback. | coderabbit.ai_security | https://www.coderabbit.ai/security |
| Q-IC-3 | CodeRabbit SOC 2 Type II report | The trust center has the SOC 2 Type II report and security details. | coderabbit.ai_security | https://www.coderabbit.ai/security |
| Q-IC-4 | CodeRabbit stores vector index | Code indexing in which we store vector representations of code for efficient code base context | docs.coderabbit.ai_faq.md | https://docs.coderabbit.ai/faq.md |
| Q-IC-5 | CodeRabbit full retention opt-out only self-hosted | On self-hosted CodeRabbit (available for Enterprise), you can opt out of all data retention at any time | docs.coderabbit.ai_faq.md | https://docs.coderabbit.ai/faq.md |
| Q-IC-6 | CodeRabbit model outputs in support logs (opt-in) | When enabled, OpenAI and Anthropic model outputs and reasoning from private-repository reviews may be included in support troubleshooting logs. | docs.coderabbit.ai_faq.md | https://docs.coderabbit.ai/faq.md |
| Q-IC-7 | CodeRabbit self-host threshold | The self-hosted option is available for CodeRabbit Enterprise customers with 500 or more user seats. | docs.coderabbit.ai_self_hosted_overview.md | https://docs.coderabbit.ai/self-hosted/overview.md |
| Q-IC-8 | CodeRabbit self-hosted still sends code to LLM | Pull request orchestration and review results stay within your environment; code and prompt data leave it only to reach the LLM provider. | docs.coderabbit.ai_self_hosted_overview.md | https://docs.coderabbit.ai/self-hosted/overview.md |
| Q-IC-9 | Kudelski: write access to 1M repos | how we obtained read and write access to 1 million code repositories, including private ones. | kudelskisecurity.com_research_how_we_exploited_coderabbit_from_a_simple_pr_to_rce_and_write_access_on_1m_repositories | https://kudelskisecurity.com/research/how-we-exploited-coderabbit-from-a-simple-pr-to-rce-and-write-access-on-1m-repositories |
| Q-IC-10 | CodeRabbit root cause | The researchers identified that RuboCop, one of our tools, was running outside our secure sandbox environment | coderabbit.ai_blog_our_response_to_the_january_2025_kudelski_security_vulnerability_disclosure_action_and_continuous_imp | https://www.coderabbit.ai/blog/our-response-to-the-january-2025-kudelski-security-vulnerability-disclosure-action-and-continuous-improvement |
| Q-IC-11 | CodeRabbit: no evidence of data access | The investigation identified no evidence that any customer data was accessed or that any malicious activity occurred. | coderabbit.ai_blog_our_response_to_the_january_2025_kudelski_security_vulnerability_disclosure_action_and_continuous_imp | https://www.coderabbit.ai/blog/our-response-to-the-january-2025-kudelski-security-vulnerability-disclosure-action-and-continuous-improvement |
| Q-IC-12 | CodeRabbit disclosure date | On January 24, 2025, security researchers from Kudelski Security disclosed a vulnerability to us through our Vulnerability Disclosure Program (VDP). | coderabbit.ai_blog_our_response_to_the_january_2025_kudelski_security_vulnerability_disclosure_action_and_continuous_imp | https://www.coderabbit.ai/blog/our-response-to-the-january-2025-kudelski-security-vulnerability-disclosure-action-and-continuous-improvement |
| Q-IC-13 | Greptile stores code until access revoked | Greptile stores customer code on an encrypted filesystem on our servers. Code remains cached on our machines until access is revoked in your code host | greptile.com_security | https://www.greptile.com/security |
| Q-IC-14 | Greptile may train on de-identified data | may use such data to train and improve artificial intelligence algorithms and models | greptile.com_security | https://www.greptile.com/security |
| Q-IC-15 | Greptile learning on by default | is on by default. Greptile learns from your organization's review activity (comments, replies, reactions) to improve the code review agent. | greptile.com_docs_account_organization_settings.md | https://www.greptile.com/docs/account/organization-settings.md |
| Q-IC-16 | Greptile 24 h hard delete | Within 24 hours of administrator-initiated deletion, Greptile hard deletes all Customer Data from currently running production systems. | greptile.com_security | https://www.greptile.com/security |
| Q-IC-17 | Greptile report, bridge letter, pen test | Request our SOC 2 Type II report, bridge letter, and latest penetration test report from the Trust Center | greptile.com_security | https://www.greptile.com/security |
| Q-IC-18 | Greptile staff access logged | These employees may view Customer Data only when necessary, and our technical controls and audit policies log every access to a customer account. | greptile.com_security | https://www.greptile.com/security |
| Q-IC-19 | Greptile self-hosted BYO LLM | Self-hosted customers bring their own LLM provider by configuring its base URL and keys. | greptile.com_security | https://www.greptile.com/security |
| Q-IC-20 | Greptile provider ZDR agreements | our zero data retention agreements with LLM providers are available under Resources | greptile.com_security | https://www.greptile.com/security |
| Q-IC-21 | Qodo homepage: nothing stored | Your code is analyzed and discarded. Nothing stored, logged, or used to train models. | qodo.ai_ | https://www.qodo.ai/ |
| Q-IC-22 | Qodo enterprise: 48 h logs | Zero data retention agreement and 48-hour log retention | qodo.ai_enterprise_ | https://www.qodo.ai/enterprise/ |
| Q-IC-23 | Qodo "SOC2-ready" | SOC2-ready, zero external data exposure. | qodo.ai_enterprise_ | https://www.qodo.ai/enterprise/ |
| Q-IC-24 | Qodo ZDR with OpenAI only | The Qodo Trust Center describes this as a zero data retention agreement with OpenAI for paying customers | qodo.ai_glossary_what_is_zero_data_retention_ | https://www.qodo.ai/glossary/what-is-zero-data-retention/ |
| Q-IC-25 | Qodo single-tenant/on-prem wording | A dedicated Qodo instance running within your own VPC. | docs.qodo.ai_deployment_models | https://docs.qodo.ai/deployment-models |
| Q-IC-26 | Qodo self-hosted models | With self-hosted models, code never reaches a third-party model API. | qodo.ai_enterprise_ | https://www.qodo.ai/enterprise/ |
| Q-IC-27 | Kudelski: Qodo admin AWS key + RCE | that had Administrator permissions and how we obtained Remote Code Execution on their GitHub app production server | kudelskisecurity.com_research_qodo_dynaconf_aws_admin_key_leaked_twice | https://kudelskisecurity.com/research/qodo-dynaconf-aws-admin-key-leaked-twice |
| Q-IC-28 | Qodo issues fixed Oct 2025 | Note: All the vulnerabilities described in this blog post have been fixed as of October 2025. | kudelskisecurity.com_research_qodo_dynaconf_aws_admin_key_leaked_twice | https://kudelskisecurity.com/research/qodo-dynaconf-aws-admin-key-leaked-twice |
| Q-IC-29 | Qodo: researcher accessed credentials | In the course of demonstrating impact, the researcher accessed sensitive credentials. | qodo.ai_blog_our_response_to_a_recent_vulnerability_disclosure_actions_taken_continuous_improvement_ | https://www.qodo.ai/blog/our-response-to-a-recent-vulnerability-disclosure-actions-taken-continuous-improvement/ |
| Q-IC-30 | Qodo: no evidence of data access | we have found no indication that this vulnerability has been exploited in the wild nor has any evidence of customer data being accessed, exposed, or otherwise compromised. | qodo.ai_blog_our_response_to_a_recent_vulnerability_disclosure_actions_taken_continuous_improvement_ | https://www.qodo.ai/blog/our-response-to-a-recent-vulnerability-disclosure-actions-taken-continuous-improvement/ |
| Q-IC-31 | Graphite SOC 2 Type II | We are SOC 2 Type II compliant, passing a rigorous auditing procedure established by the American Institute of Certified Public Accountants (AICPA). | graphite.com_docs_privacy_and_security | https://graphite.com/docs/privacy-and-security |
| Q-IC-32 | Graphite report via trust centre | If you have questions about our security policies or want to request a copy of our SOC 2 Type II report, please visit our trust center | graphite.com_docs_privacy_and_security | https://graphite.com/docs/privacy-and-security |
| Q-IC-33 | Graphite AI opt-in, no store/train | These features are opt-in and do not store or train on your data. | graphite.com_docs_privacy_and_security | https://graphite.com/docs/privacy-and-security |
| Q-IC-34 | Graphite AI Summarize uses Anthropic | Graphite’s AI Summarize feature on the app utilizes Anthropic’s API | graphite.com_docs_privacy_and_security | https://graphite.com/docs/privacy-and-security |
| Q-IC-35 | cubic SOC 2 Type 1 | cubic is SOC 2 Type 1 compliant | docs.cubic.dev_account_privacy_security.md | https://docs.cubic.dev/account/privacy-security.md |
| Q-IC-36 | cubic stores data at rest | including database records and object storage | docs.cubic.dev_account_privacy_security.md | https://docs.cubic.dev/account/privacy-security.md |
| Q-IC-37 | cubic providers barred from training | Our agreements with these subprocessors explicitly prohibit using Customer Code to train their own models. | docs.cubic.dev_account_privacy_security.md | https://docs.cubic.dev/account/privacy-security.md |
| Q-IC-38 | CodeAnt in-memory, metadata kept | Code is analyzed in memory, not stored. We keep findings metadata only. | codeant.ai_enterprise_2 | https://codeant.ai/enterprise-2 |
| Q-IC-39 | CodeAnt reports under NDA | Controls are audited yearly, with a signed BAA. Reports are shared under NDA. | codeant.ai_enterprise_2 | https://codeant.ai/enterprise-2 |
| Q-IC-40 | CodeAnt VPC/on-prem | Deploy in your VPC on AWS, GCP, or Azure or fully on-premises. | codeant.ai_enterprise_2 | https://codeant.ai/enterprise-2 |
| Q-IC-41 | CodeAnt trust centre SOC 2 Type II | CodeAnt AI is SOC 2 Type II certified and HIPAA compliant. | codeantai.trustcenter.sprinto.com_ | https://codeantai.trustcenter.sprinto.com/ |
| Q-IC-42 | Baz SOC 2, type unstated | Baz is SOC 2 certified and runs in isolated AWS environments. | baz.ai_docs_llms_full.txt.txt | https://baz.ai/docs/llms-full.txt |
| Q-IC-43 | Baz transient processing | Code is queried and processed on Baz infrastructure during analysis, handled transiently, and wiped as soon as the review completes or errors out. | baz.ai_docs_llms_full.txt.txt | https://baz.ai/docs/llms-full.txt |
| Q-IC-44 | Baz model providers | Baz routes each agent to frontier models from Anthropic, OpenAI, and Google, with automatic fallback when a provider is unavailable. | baz.ai_docs_llms_full.txt.txt | https://baz.ai/docs/llms-full.txt |
| Q-IC-45 | Baz Private Mode for residency | Private Mode is an option on SaaS for organizations with strict data residency requirements. | baz.ai_docs_llms_full.txt.txt | https://baz.ai/docs/llms-full.txt |
| Q-IC-46 | Baz self-hosted | Choose Self-hosted if the control plane and agent runtime need to run in your own cloud too. | baz.ai_docs_llms_full.txt.txt | https://baz.ai/docs/llms-full.txt |
| Q-IC-47 | Baz no bug bounty | Currently, we do not have a bug bounty program. | baz.ai_docs_llms_full.txt.txt | https://baz.ai/docs/llms-full.txt |
| Q-IC-48 | Sourcery no retention, no training, SOC 2 Type 2 | Sourcery does not retain your code after a review. None of your code is used by OpenAI, Anthropic, or Sourcery to train any model. Sourcery is SOC 2 Type 2 certified. | docs.sourcery.ai_llms_full.txt.txt | https://docs.sourcery.ai/llms-full.txt |
| Q-IC-49 | Sourcery sends diff + context | Sourcery sends the relevant sections of the diff and that context to OpenAI and Anthropic | docs.sourcery.ai_llms_full.txt.txt | https://docs.sourcery.ai/llms-full.txt |
| Q-IC-50 | Sourcery docs: Anthropic zero-day | Anthropic retains nothing. Sourcery has a zero-day retention agreement with Anthropic. | docs.sourcery.ai_llms_full.txt.txt | https://docs.sourcery.ai/llms-full.txt |
| Q-IC-51 | Sourcery DPA: up to 30 days | None of these providers use Client data to train their models, and none retain it for more than 30 days. Zero-retention options are available on request. | sourcery.ai_data_processing | https://www.sourcery.ai/data-processing |
| Q-IC-52 | Sourcery Azure OpenAI in Sweden | Microsoft (Azure OpenAI): Code review and coding assistant model inference. Deployed in Sweden, within the EEA. | sourcery.ai_data_processing | https://www.sourcery.ai/data-processing |
| Q-IC-53 | Sourcery account data UK/EEA | Account data and product usage data are stored in the United Kingdom and the European Economic Area. | sourcery.ai_data_processing | https://www.sourcery.ai/data-processing |
| Q-IC-54 | Sourcery BYO LLM on Team plan | Use your own model deployment, available on the Team plan. | docs.sourcery.ai_llms_full.txt.txt | https://docs.sourcery.ai/llms-full.txt |
| Q-IC-55 | Sourcery BYO LLM on Enterprise plan | Use your own model deployment with Sourcery, available on the Enterprise plan. | docs.sourcery.ai_llms_full.txt.txt | https://docs.sourcery.ai/llms-full.txt |
| Q-IC-56 | Sourcery self-hosting | If your security requirements rule out a hosted service, self-hosting keeps every part of Sourcery inside your infrastructure. | docs.sourcery.ai_llms_full.txt.txt | https://docs.sourcery.ai/llms-full.txt |
| Q-IC-57 | Sourcery report via trust centre | To request the SOC 2 report or a data processing agreement, visit | docs.sourcery.ai_llms_full.txt.txt | https://docs.sourcery.ai/llms-full.txt |
| Q-IC-58 | Snyk Code not stored | Your code is removed and is not stored in the Snyk network or logs. | docs.snyk.io_snyk_data_and_governance_how_snyk_handles_your_data | https://docs.snyk.io/snyk-data-and-governance/how-snyk-handles-your-data |
| Q-IC-59 | Snyk cache 24–48 h | For AWS tenants - EU/AU/Private Tenant: 24 to 48 hours under the S3 policy | docs.snyk.io_snyk_data_and_governance_how_snyk_handles_your_data | https://docs.snyk.io/snyk-data-and-governance/how-snyk-handles-your-data |
| Q-IC-60 | Snyk Code no training | Snyk Code does not use any customer code (1) for engine training purposes or (2) to extract examples to show possible fixes. | docs.snyk.io_snyk_data_and_governance_how_snyk_handles_your_data | https://docs.snyk.io/snyk-data-and-governance/how-snyk-handles-your-data |
| Q-IC-61 | Snyk residency Enterprise only | Regional hosting and data residency are available only for Enterprise plans. | docs.snyk.io_snyk_data_and_governance_regional_hosting_and_data_residency | https://docs.snyk.io/snyk-data-and-governance/regional-hosting-and-data-residency |
| Q-IC-62 | Snyk EU region | SNYK-EU-01 (Germany, Frankfurt) | docs.snyk.io_snyk_data_and_governance_regional_hosting_and_data_residency | https://docs.snyk.io/snyk-data-and-governance/regional-hosting-and-data-residency |
| Q-IC-63 | Snyk residency partial | Thus, not all data types can be stored within your region of choice. | docs.snyk.io_snyk_data_and_governance_regional_hosting_and_data_residency | https://docs.snyk.io/snyk-data-and-governance/regional-hosting-and-data-residency |
| Q-IC-64 | Snyk ISO 27001/27017, SOC 2 Type II | Snyk’s infrastructure is certified as compliant with ISO 27001, ISO 27017, and SOC 2 Type II standards. | snyk.io_platform_compliance_ | https://snyk.io/platform/compliance/ |
| Q-IC-65 | Snyk single-tenant | Single-Tenant SaaS : Private Cloud - An isolated and fully managed instance of the Snyk developer security platform. | docs.snyk.io_snyk_data_and_governance_how_snyk_handles_your_data | https://docs.snyk.io/snyk-data-and-governance/how-snyk-handles-your-data |
| Q-IC-66 | Sonar ISO 27001 + SOC 2 Type II | At the company level, Sonar maintains both ISO 27001:2022 certification and SOC 2 Type II attestation for all products and services. | sonarsource.com_trust_center_ | https://www.sonarsource.com/trust-center/ |
| Q-IC-67 | Sonar SOC 2 report under NDA | An NDA is required to access the SOC 2 Type II report | sonarsource.com_trust_center_ | https://www.sonarsource.com/trust-center/ |
| Q-IC-68 | Sonar US and EU hosting | US hosting is in Northern Virginia (AWS us-east-1) and EU hosting is in Frankfurt, Germany (AWS eu-central-1). | sonarsource.com_trust_center_ | https://www.sonarsource.com/trust-center/ |
| Q-IC-69 | Sonar stores latest scans' source | We do not store all the source code from your repository, only the source code from your most recent scans. | sonarsource.com_trust_center_ | https://www.sonarsource.com/trust-center/ |
| Q-IC-70 | Sonar ops staff access | in addition to a few SonarQube Cloud Operations team members, and for support purposes only. | sonarsource.com_trust_center_ | https://www.sonarsource.com/trust-center/ |
| Q-IC-71 | Sonar-managed keys | SonarQube Cloud databases, snapshots, and backups are encrypted at rest to AES-256 standards, in all environments, with Sonar-managed keys. | sonarsource.com_trust_center_ | https://www.sonarsource.com/trust-center/ |
| Q-IC-72 | Sonar pen-test reports | In our Security Profile you can find our penetration test reports for SonarQube for IDE, SonarQube Cloud, and SonarQube Server. | sonarsource.com_trust_center_ | https://www.sonarsource.com/trust-center/ |
| Q-IC-73 | Semgrep sends source to AI subprocessors | Relevant data, including portions of source code, is sent outside your repository to AI subprocessors for analysis. | semgrep.dev_docs_semgrep_assistant_privacy | https://semgrep.dev/docs/semgrep-assistant/privacy |
| Q-IC-74 | Semgrep provider ZDR | All Semgrep AI subprocessors operate under zero data retention agreements by default. | semgrep.dev_docs_semgrep_assistant_privacy | https://semgrep.dev/docs/semgrep-assistant/privacy |
| Q-IC-75 | Semgrep source data 6 months | Source data is retained for up to 6 months unless otherwise noted. | semgrep.dev_docs_semgrep_assistant_privacy | https://semgrep.dev/docs/semgrep-assistant/privacy |
| Q-IC-76 | Semgrep findings indefinite | This data is retained indefinitely unless otherwise noted. | semgrep.dev_docs_semgrep_assistant_privacy | https://semgrep.dev/docs/semgrep-assistant/privacy |
| Q-IC-77 | Semgrep minimal retention policy | AI prompts and code are not logged or captured by observability tools | semgrep.dev_docs_semgrep_assistant_privacy | https://semgrep.dev/docs/semgrep-assistant/privacy |
| Q-IC-78 | Semgrep SOC 2 Type II | Semgrep Inc. is SOC 2 Type II certified. | semgrep.dev_docs_compliance_soc2 | https://semgrep.dev/docs/compliance/soc2 |
| Q-IC-79 | Semgrep BYOK | OpenAI with your own API key (BYOK) | semgrep.dev_docs_semgrep_assistant_privacy | https://semgrep.dev/docs/semgrep-assistant/privacy |
| Q-IC-80 | Semgrep subprocessor DPAs on request | Customers can request these through the Semgrep trust portal | semgrep.dev_docs_semgrep_assistant_privacy | https://semgrep.dev/docs/semgrep-assistant/privacy |
| Q-IC-81 | GitGuardian SOC 2 Type II since 2022 | Since 2022, GitGuardian has successfully maintained compliance with AICPA Service Organization Control (SOC) 2 Type II audit standard. | gitguardian.com_legal_public_security_policy | https://www.gitguardian.com/legal/public-security-policy |
| Q-IC-82 | GitGuardian names auditor | GitGuardian is audited by Prescient Assurance | gitguardian.com_legal_public_security_policy | https://www.gitguardian.com/legal/public-security-policy |
| Q-IC-83 | GitGuardian 48 h breach notice | Customers affected by a security incident are notified within 48 hours of GitGuardian becoming aware. | gitguardian.com_legal_public_security_policy | https://www.gitguardian.com/legal/public-security-policy |
| Q-IC-84 | GitGuardian keeps only secret patches | The precise patch of the commits for which GitGuardian has detected secrets | docs.gitguardian.com_platform_security_data_privacy_data_retention | https://docs.gitguardian.com/platform/security-data-privacy/data-retention |
| Q-IC-85 | GitGuardian EU for new accounts | Business or Enterprise plan customers can request data residency in the EU when creating a new account. | blog.gitguardian.com_european_hosting_data_sovereignty_ | https://blog.gitguardian.com/european-hosting-data-sovereignty/ |
| Q-IC-86 | GitGuardian air-gapped self-host | Air-Gap Support : Deploy in completely isolated environments | docs.gitguardian.com_platform_deployment_model_self_hosted | https://docs.gitguardian.com/platform/deployment-model/self-hosted |
| Q-IC-87 | GitGuardian no third-party prod access | GitGuardian third parties do not have access to production systems. | gitguardian.com_legal_public_security_policy | https://www.gitguardian.com/legal/public-security-policy |
| Q-IC-88 | GitGuardian no EU migration | Although we do not currently offer migration plans | blog.gitguardian.com_european_hosting_data_sovereignty_ | https://blog.gitguardian.com/european-hosting-data-sovereignty/ |
| Q-IC-89 | Socket never reads source | We never read, collect, or analyze your source code. | docs.socket.dev_docs_permissions | https://docs.socket.dev/docs/permissions |
| Q-IC-90 | Socket collects manifests only | The only files we collect from your repository are dependency manifests, lockfiles, and related configuration files | docs.socket.dev_docs_permissions | https://docs.socket.dev/docs/permissions |
| Q-IC-91 | Socket app has write access | Although the GitHub App requests read and write access to repository contents | docs.socket.dev_docs_permissions | https://docs.socket.dev/docs/permissions |
| Q-IC-92 | Socket SOC 2 window 2023 | a 3-month window ending in February 2023. | socket.dev_blog_announcing_soc_2_type_2_compliance | https://socket.dev/blog/announcing-soc-2-type-2-compliance |
| Q-IC-93 | OpenAI API 30-day retention | OpenAI may securely retain API inputs and outputs for up to 30 days to provide the services and to identify abuse. | openai.com_enterprise_privacy_ | https://openai.com/enterprise-privacy/ |
| Q-IC-94 | OpenAI ZDR on request | You can also request zero data retention (ZDR) for eligible endpoints if you have a qualifying use-case. | openai.com_enterprise_privacy_ | https://openai.com/enterprise-privacy/ |
| Q-IC-95 | OpenAI no training by default | By default, we do not use your business data for training our models. | openai.com_enterprise_privacy_ | https://openai.com/enterprise-privacy/ |
| Q-IC-96 | OpenAI API SOC 2 Type 2 | Our API Platform has been audited and certified for SOC 2 Type 2 compliance. | openai.com_enterprise_privacy_ | https://openai.com/enterprise-privacy/ |
| Q-IC-97 | OpenAI contractors for abuse review | specialized third-party contractors who are bound by confidentiality and security obligations, solely to review for abuse and misuse. | openai.com_enterprise_privacy_ | https://openai.com/enterprise-privacy/ |
| Q-IC-98 | Mixpanel incident scope | No chat, API requests, API usage data, passwords, credentials, API keys, payment details, or government IDs were compromised or exposed. | openai.com_index_mixpanel_incident_ | https://openai.com/index/mixpanel-incident/ |
| Q-IC-99 | OpenAI dropped Mixpanel | After reviewing this incident, OpenAI has terminated its use of Mixpanel. | openai.com_index_mixpanel_incident_ | https://openai.com/index/mixpanel-incident/ |
| Q-IC-100 | Cursor certifications | Cursor holds AIUC-1, ISO/IEC 27001:2022, and ISO/IEC 42001:2023 certifications, along with a SOC 2 Type II attestation. | cursor.com_security | https://cursor.com/security |
| Q-IC-101 | Cursor reports on request | Certificates and reports are available on request at trust.cursor.com | cursor.com_security | https://cursor.com/security |
| Q-IC-102 | Cursor US-only residency | Today, customers can enroll in US-only data residency (inference, processing, and storage in the US). | cursor.com_docs_enterprise_privacy_and_data_governance | https://cursor.com/docs/enterprise/privacy-and-data-governance |
| Q-IC-103 | Cursor EU in development | Broader EU support and additional regions are in active development. | cursor.com_docs_enterprise_privacy_and_data_governance | https://cursor.com/docs/enterprise/privacy-and-data-governance |
| Q-IC-104 | Some Anthropic models retain for harm review | Anthropic stores their inputs and outputs to run automatic and human harm-prevention reviews. | cursor.com_docs_enterprise_privacy_and_data_governance | https://cursor.com/docs/enterprise/privacy-and-data-governance |
| Q-IC-105 | Cursor CMEK | For enhanced security control, enterprise customers can use Customer Managed Encryption Keys (CMEK) for encrypting data stored in Cursor | cursor.com_docs_enterprise_privacy_and_data_governance | https://cursor.com/docs/enterprise/privacy-and-data-governance |
| Q-IC-106 | Cursor Privacy Mode default for Enterprise | Privacy Mode is on by default for Enterprise teams. | cursor.com_docs_enterprise_privacy_and_data_governance | https://cursor.com/docs/enterprise/privacy-and-data-governance |
| Q-IC-107 | Cursor subprocessors in portal | Our list of subprocessors is published on our trust portal | cursor.com_security | https://cursor.com/security |
| Q-IC-108 | Cursor cache keys per request | The files are encrypted using unique client-generated keys, and these encryption keys only exist on our servers for the duration of a request. | cursor.com_data_use | https://cursor.com/data-use |
| Q-IC-109 | Cursor no China infrastructure | Cursor does not use or maintain any infrastructure in China. | cursor.com_security | https://cursor.com/security |
| Q-IC-110 | JetBrains trains on detailed data | Detailed code-related data can be used for product improvement and training AI models. | jetbrains.com_help_ai_data_collection_and_use_policy.html | https://www.jetbrains.com/help/ai/data-collection-and-use-policy.html |
| Q-IC-111 | JetBrains 1-year retention | We apply a 1-year data retention period for this data. | jetbrains.com_help_ai_data_collection_and_use_policy.html | https://www.jetbrains.com/help/ai/data-collection-and-use-policy.html |
| Q-IC-112 | JetBrains commercial consent | We do not collect Detailed code-related data from our commercial users unless explicit, informed consent has been obtained in advance. | jetbrains.com_help_ai_data_collection_and_use_policy.html | https://www.jetbrains.com/help/ai/data-collection-and-use-policy.html |
| Q-IC-113 | JetBrains EEA storage | The collected data remains stored within the European Economic Area (EEA). | jetbrains.com_help_ai_data_collection_and_use_policy.html | https://www.jetbrains.com/help/ai/data-collection-and-use-policy.html |
| Q-IC-114 | Traces carry prompts and user IDs | Traces from an LLM application carry prompts, completions, and user identifiers | langfuse.com_resources_engineering_langfuse_eu_data_residency_gdpr | https://langfuse.com/resources/engineering/langfuse-eu-data-residency-gdpr |
| Q-IC-115 | Langfuse SOC 2 + ISO 27001 | Langfuse Cloud is SOC 2 Type II and ISO 27001 compliant, GDPR compliant, and offers a HIPAA-ready region. | langfuse.com_security_compliance_faq | https://langfuse.com/security/compliance-faq |
| Q-IC-116 | Langfuse EU data in eu-west-1 | The EU region stores customer data in three systems, all in eu-west-1 | langfuse.com_resources_engineering_langfuse_eu_data_residency_gdpr | https://langfuse.com/resources/engineering/langfuse-eu-data-residency-gdpr |
| Q-IC-117 | Langfuse certs exclude self-hosted | The certifications are described for Langfuse Cloud; a self-hosted deployment runs the same codebase, but the audit scope is the managed service. | langfuse.com_resources_engineering_langfuse_eu_data_residency_gdpr | https://langfuse.com/resources/engineering/langfuse-eu-data-residency-gdpr |
| Q-IC-118 | Langfuse annual pen tests | Independent penetration tests occur annually, plus continuous vulnerability scans. | langfuse.com_security_compliance_faq | https://langfuse.com/security/compliance-faq |
| Q-IC-119 | Langfuse MIT self-host | released under an MIT license with all core features and no scale limits. | langfuse.com_resources_engineering_langfuse_eu_data_residency_gdpr | https://langfuse.com/resources/engineering/langfuse-eu-data-residency-gdpr |
| Q-IC-120 | Langfuse sub-processor locations unstated | The documentation does not state where sub-processors or support personnel operate; those details are in the DPA and the published sub-processor list. | langfuse.com_resources_engineering_langfuse_eu_data_residency_gdpr | https://langfuse.com/resources/engineering/langfuse-eu-data-residency-gdpr |
| Q-IC-121 | LangSmith Engine sends traces incl. PII | Trace content sent to Engine can include user messages, tool outputs, and PII, and this content is sent to model subprocessors under zero data retention for each analysis task. | docs.langchain.com_langsmith_engine_security | https://docs.langchain.com/langsmith/engine-security |
| Q-IC-122 | LangSmith Engine model subprocessors | Engine’s model subprocessors (currently OpenAI, Anthropic, Fireworks, and Baseten) are configured for zero data retention | docs.langchain.com_langsmith_engine_security | https://docs.langchain.com/langsmith/engine-security |
| Q-IC-123 | LangSmith may switch models silently | LangChain selects the specific model used for each Engine task across these subprocessors, and may change selections within that set without separate notification. | docs.langchain.com_langsmith_engine_security | https://docs.langchain.com/langsmith/engine-security |
| Q-IC-124 | LangSmith Engine no training, SOC 2 + ISO | Engine is opt-in, advisory, and never trains on your data, and it runs under LangSmith’s SOC 2 Type II and ISO 27001 controls. | docs.langchain.com_langsmith_engine_security | https://docs.langchain.com/langsmith/engine-security |
| Q-IC-125 | LangSmith regions on all plans | Yes, you can sign up for supported regional instances on all plans including free plans. | docs.langchain.com_langsmith_regions_faq | https://docs.langchain.com/langsmith/regions-faq |
| Q-IC-126 | LangSmith no region migration | We do not support migration between regions at this time | docs.langchain.com_langsmith_regions_faq | https://docs.langchain.com/langsmith/regions-faq |
| Q-IC-127 | LangSmith no EU legal entity | We do not have a legal entity in the EU for customer contracting today. | docs.langchain.com_langsmith_regions_faq | https://docs.langchain.com/langsmith/regions-faq |
| Q-IC-128 | LangSmith self-hosted exists | For how Engine runs in a self-hosted deployment, see Engine on self-hosted | docs.langchain.com_langsmith_engine_security | https://docs.langchain.com/langsmith/engine-security |
| Q-IC-129 | Langfuse project-level retention | a published sub-processor list, project-level retention | langfuse.com_resources_engineering_langfuse_eu_data_residency_gdpr | https://langfuse.com/resources/engineering/langfuse-eu-data-residency-gdpr |

## New primary sources

All are vendor self-reports unless marked; dates are the page's own where shown, otherwise read 2026-11-18.

- CodeRabbit, Security page (coderabbit.ai/security); FAQ (docs.coderabbit.ai/faq.md); Self-hosted overview (docs.coderabbit.ai/self-hosted/overview.md); "Our response to the January 2025 Kudelski Security vulnerability disclosure", CodeRabbit, Aug 19, 2025.
- Kudelski Security Research, "How We Exploited CodeRabbit: From a Simple PR to RCE and Write Access on 1M Repositories", Aug 2025 (independent researchers); "How We Exploited Qodo: From a PR Comment to RCE and an AWS Admin Key - Leaked Twice", Jan 15, 2026 (independent researchers).
- Greptile, Security Practices (greptile.com/security, last updated Oct 18, 2026); Organization Settings docs.
- Qodo, homepage; Enterprise page (qodo.ai/enterprise/); Deployment models docs; glossary "What Is Zero Data Retention?" (vendor marketing); "Our response to a recent vulnerability disclosure" blog, Dec 2025; Trust Center (SecurityPal), published 2026-06-17.
- Graphite, Privacy & Security docs (graphite.com/docs/privacy-and-security).
- cubic, Privacy & security docs (docs.cubic.dev/account/privacy-security.md).
- CodeAnt AI, Enterprise page (codeant.ai/enterprise-2); Trust Center (Sprinto-hosted).
- Sourcery, Data Processing Agreement, effective Jul 27, 2026 (sourcery.ai/data-processing).
- Snyk, "How Snyk handles your data" and "Regional hosting and data residency" (docs.snyk.io); Compliance page (snyk.io/platform/compliance/).
- Sonar, Trust Center (sonarsource.com/trust-center/).
- Semgrep, "Data privacy and legal considerations" (semgrep.dev/docs/semgrep-assistant/privacy); "SOC 2 compliance" (semgrep.dev/docs/compliance/soc2).
- GitGuardian, Public Security Policy; Data retention docs; Self-Hosted docs; "GitGuardian Introduces EU Hosting" blog.
- Socket, GitHub App Permissions docs; "Announcing SOC 2 Type 2 Compliance" blog (2023).
- Cursor, Security page (cursor.com/security, last updated Aug 25, 2026); Privacy and Data Governance docs.
- JetBrains, AI Data Collection and Use Policy, version 1.6, Jul 7, 2026.
- OpenAI, Enterprise privacy page (openai.com/enterprise-privacy/); "What to know about a recent Mixpanel security incident", Nov 26, 2025 (updated Dec 19, 2025).
- Langfuse, Compliance FAQ; "Langfuse for EU teams: data residency, GDPR, and compliance".
- LangChain, LangSmith Engine security docs; LangSmith Regions FAQ.

## Unreachable

Trust portals (all rendered empty or near-empty to the fetch tool; JavaScript-rendered, not retried with a browser; contents unverified): coderabbit.ai/trust-center (and /soc, /gdpr: served the homepage), trust.coderabbit.ai, trust.greptile.com, trust.cubic.dev, trust.baz.co, trust.cursor.com, trust.snyk.io, trust.langchain.com, trust.anthropic.com, trust.semgrep.dev (HTTP 403). trust.qodo.ai returned only a header listing "SOC 2". Also empty: jetbrains.com/ide-services/ai-enterprise/ (AI Enterprise on-prem, BYOK and zero-retention claims unverified), copilot.github.trust.page/faq (already unverified in part HB). cloud.google.com/gemini/docs/discover/data-governance was served in Chinese; nothing quoted. docs.qodo.ai/qodo-gen/data-sharing now redirects to an IDE-plugin retirement page (training opt-out terms for the retired plugin unverified).

## Not covered

- Audit reports themselves (scope, period, exceptions) are not public for any vendor; nothing here verifies what a SOC 2 report covers beyond the vendor's own description.
- Sub-processor lists and their locations: in trust portals that did not render, except CodeAnt (partial) and Sourcery (DPA).
- BSI C5: no vendor read claims it; not searched separately. ISO/IEC 42001: only Cursor's claim found; not searched for every vendor.
- Data residency for Anthropic, OpenAI and Google business offers; GitHub Copilot certifications; Anthropic sub-processors: not read in this part.
- Datadog, Arize, Braintrust and Helicone (agent observability), Tabnine, Sourcegraph and Amazon Q: not covered (budget).
- Disclosed incidents were searched only for CodeRabbit, Qodo, OpenAI and broadly for the security vendors (no vendor-disclosed incident found for Snyk, Sonar, Semgrep, GitGuardian or Socket in one search); absence in the matrix means "not found", not "none occurred".
- Vendor contract terms (DPA audit rights, breach-notice deadlines) beyond GitGuardian's 48 hours and Sourcery's "without undue delay" are left to part ID.

---

# r14 part ID: what organisations and regulations require before an outside hosted service may process their source code

Angle I4. Legal duties are quoted from EUR-Lex. National guidance comes from the agencies' own PDFs and pages (BSI, ANSSI, NCSC-UK, Traficom/NCSC-FI, Finland's Ministry of Finance, CISA), and audit practice from auditors' own pages. "(known)" marks r13 sources (`checks/r13/part-HC.md`) that are only referred to here. "Interpretation" marks my own reading of how a text applies to a supervisor service that receives code, agent actions and findings. None of these texts names AI coding tools or agent supervisors, so applying them is always an inference.

The service in the brief would be a **processor** under GDPR whenever the code, logs or agent actions it receives contain personal data. It would also be an **ICT third-party service provider** to any financial-sector customer (DORA), a **direct supplier or service provider** to any NIS2 entity, and a **provider of a data processing service** (SaaS) under the Data Act. The open-source watcher on the user's machine is a separate matter under the CRA.

## Findings

### 1. What the EU texts require of such a supplier

**GDPR Article 28 (processors). Applies whenever personal data is processed (known: r13 Q-HC-31).**

- *Sub-processors.* Every sub-processor needs prior specific or general written authorisation. Under a general authorisation the processor must announce each addition or replacement, and the controller can object (Q-ID-1); if it objects, the processor may not engage the new sub-processor (Q-ID-115). The Commission's Q&A on its Art. 28 clauses says the processor must give the actual names: "It is not sufficient ... to provide only the categories" (Q-ID-19). The EDPB (Opinion 22/2024) goes further:
  - the controller should have the identity of *all* processors and sub-processors "readily available at all times" (Q-ID-10);
  - the processor should provide this information proactively and keep it up to date (Q-ID-11);
  - the final decision on each sub-processor, and the duty to verify its guarantees, stays with the controller (Q-ID-12);
  - the controller need not routinely ask for the sub-processing contracts (Q-ID-13).
  
  Interpretation: a model provider used by the service, for example for the judge, is a sub-processor that must be named.
- *Content of the contract (Art. 28(3)), in particular:*
  - processing only on documented instructions, including for transfers (Q-ID-2);
  - deletion or return of all data at the end of the service, at the controller's choice (Q-ID-3);
  - making available all information needed to show compliance, and allowing and contributing to audits, "including inspections" (Q-ID-4).
- *Liability chain.* The first processor stays "fully liable" for its sub-processors (Q-ID-5).
- *Certifications.* An approved code of conduct (Art. 40) or certification (Art. 42) "may be used as an element" to show sufficient guarantees (Q-ID-6). The Commission's clauses let the controller "take into account relevant certifications" when deciding on an audit (Q-ID-16). Neither text lets a certificate replace the audit right.
- *Breaches.* The processor must notify the controller "without undue delay" (Q-ID-7). The controller has 72 hours to notify the authority, "where feasible" (Q-ID-8). The Commission's clauses set no fixed number of hours for the processor (Q-ID-20). Its Q&A says the parties set that period themselves (Q-ID-21).
- *Foreign authorities.* A third-country court order or authority decision to disclose personal data is recognised only "if based on an international agreement" (Art. 48, Q-ID-9). The EDPB says remote access from a third country can itself be a transfer (Q-ID-14).

**DORA (Regulation (EU) 2022/2554), Art. 28–30. Applies when the customer is a financial entity (known: r13 Q-HC-21, Q-HC-22).**

- *Register of information.* Financial entities must keep a register of "all contractual arrangements on the use of ICT services" (Q-ID-22). Implementing Regulation (EU) 2024/2956 sets its templates, and these make demands on the supplier too:
  - every provider that is a legal person must be identified by an LEI or EUID (Q-ID-34);
  - subcontractors are listed with a rank above 1 (Q-ID-35);
  - the country where data is stored is recorded (Q-ID-36);
  - for services supporting critical or important functions, the register also covers substitutability and the date of the last audit (Q-ID-37).
  
  Interpretation: a small supplier without an LEI or EUID creates work for a financial-sector customer.
- *Before contracting.* The entity must do "all due diligence" (Q-ID-24). It may only contract with providers that "comply with appropriate information security standards" (Q-ID-23). The text names no particular certification. For third-country providers of services supporting critical or important functions, it must also weigh data-protection compliance and "effective enforcement of the law in that third country" (Q-ID-33).
- *Minimum contract terms for all ICT services (Art. 30(2)), among them:*
  - the regions or countries where the service is provided and where data is processed and stored, with advance notice of any change (Q-ID-26);
  - access to and return of data on insolvency or termination (Q-ID-28);
  - incident assistance at no extra cost or at a price fixed in advance (Q-ID-27).
  
  The contract must also be terminable, for example over the provider's "evidenced weaknesses" in ICT risk management (Q-ID-25).
- *Extra terms where the service supports a critical or important function (Art. 30(3)):*
  - "unrestricted rights of access, inspection and audit", including for the competent authority (Q-ID-29);
  - exit strategies with "a mandatory adequate transition period" (Q-ID-30).
  
  The one relief applies when the *financial entity* is a microenterprise: its audit rights can then go to an independent third party appointed by the provider (Q-ID-31). The size of the supplier brings no relief. The parties "shall consider" standard clauses developed by public authorities (Q-ID-32). Interpretation: whether a coding supervisor supports a "critical or important function" is the financial entity's call, not the vendor's.
- *Critical third-party providers (Art. 31).* Not examined. The designation is aimed at large providers, and nothing suggests it would reach a small vendor ("not covered").

**NIS2 (Directive (EU) 2022/2555), Art. 21(2)(d) and (3), and Implementing Regulation (EU) 2024/2690 (known: r13 Q-HC-16, Q-HC-18).**

- Entities must take into account each direct supplier's vulnerabilities and "the overall quality of products and cybersecurity practices ... including their secure development procedures" (Q-ID-38).
- For the digital-infrastructure and digital-provider entities it covers (cloud, managed services and similar), the implementing regulation turns this into concrete duties.
  - *Supplier selection criteria* must include the suppliers' cybersecurity and secure-development practices (Q-ID-39) and the ability to "limit vendor lock-in" (Q-ID-40).
  - *Contracts* must cover, "where appropriate":
    - incident notification "without undue delay" (Q-ID-41);
    - "the right to audit or right to receive audit reports" (Q-ID-42);
    - subcontracting rules (Q-ID-44);
    - retrieval and disposal of information when the contract ends (Q-ID-43).
  - *A registry of direct suppliers* must be kept (Q-ID-45).
  - Its recital points to European cybersecurity certificates as one way to obtain assurance (Q-ID-48).
- The entity itself must give an early warning within 24 hours of a significant incident (Q-ID-46). Interpretation: this is why customers ask suppliers to notify fast. The 24 hours is the customer's duty, not the supplier's.
- *Is the vendor itself in NIS2 scope?* Only entities of Annex I/II types that are at least medium-sized (Q-ID-47). Interpretation: a small SaaS vendor is usually outside NIS2 as an entity, but its NIS2 customers pass the contract terms above down to it. SaaS falls under NIS2, not the CRA (known: r13 Q-HC-28).

**Cyber Resilience Act (Regulation (EU) 2024/2847).**

- A "product with digital elements" includes "its remote data processing solutions" (Q-ID-49). "Remote data processing" means processing at a distance that the manufacturer designed, "the absence of which would prevent the product ... from performing one of its functions" (Q-ID-50).
- Free and open-source software that its manufacturer does not monetise is not a commercial activity (Q-ID-52). Monetising includes "providing a software platform through which the manufacturer monetises other services" (Q-ID-51).
- Interpretation:
  - An open-core watcher whose paid service is offered through it may count as monetised, which would make the watcher a CRA product.
  - If the watcher cannot perform a function without the hosted service, that service may be its "remote data processing solution" and fall under the CRA as well.
  - The texts don't settle this for open core ("not settled in the text"). The CRA applies from 11 December 2027 (known: r13 Q-HC-29); its reporting obligations apply from 11 September 2026 (known: r13 part HC).
  - Customers who integrate the watcher owe due diligence on third-party components (known: r13 Q-HC-27).

**Data Act (Regulation (EU) 2023/2854), Chapter VI switching and Art. 32. Applies from 12 September 2025 (Q-ID-59).**

- SaaS is one of the three delivery models of a "data processing service" (Q-ID-53).
- Mandatory contract terms:
  - a notice period for switching that "shall not exceed two months" (Q-ID-54);
  - a transition period of at most 30 calendar days (Q-ID-55); if that is technically unfeasible, the provider must say so within 14 working days and offer an alternative period "which shall not exceed seven months" (Q-ID-116);
  - at least 30 days to retrieve data afterwards (Q-ID-56);
  - no switching charges at all from 12 January 2027 (Q-ID-57).
- Providers must take "adequate technical, organisational and legal measures, including contracts" against third-country governmental access to non-personal data held in the EU where that access conflicts with EU law (Q-ID-58). They must tell the customer about a third-country authority's request before complying (Q-ID-120), and publish on their websites the jurisdiction of their infrastructure and a description of their measures against such access (Q-ID-118, Q-ID-119). These chapter duties don't apply to time-limited non-production versions for testing and evaluation (Q-ID-117), which bears on pilots and free trials.
- Interpretation: source code is usually non-personal data, so Art. 32 is the EU rule that reaches code itself. GDPR Art. 48 reaches only the personal data in it.

### 2. Which certifications and attestations buyers ask for

- **What the laws say.** None of GDPR, DORA, NIS2 or the Data Act names SOC 2, ISO/IEC 27001, ISO/IEC 42001 or C5. They require "appropriate information security standards" (Q-ID-23), audit rights or audit reports (Q-ID-4, Q-ID-29, Q-ID-42), and allow certifications as supporting evidence (Q-ID-6, Q-ID-16).
- **Germany.**
  - C5 is advisory in general ("empfehlenden Charakter", Q-ID-63).
  - Federal bodies using external cloud services must obtain C5 evidence under the BSI minimum standard (Q-ID-64). For authorities the minimum is all basic criteria, attested under ISAE 3000 (Q-ID-65).
  - In health care, § 393 SGB V requires a current **C5 Type 2** attestation from 1 July 2025 (Q-ID-75), or an equivalent attestation or certificate under another standard (Q-ID-121). A new system gets 18 months on Type 1 (Q-ID-76).
  - Elsewhere, where no duty applies, other evidence such as self-declarations is possible (Q-ID-72).
  - C5 adds what SOC 2 lacks:
    - disclosure of jurisdiction and data locations (Q-ID-66, Q-ID-73);
    - handling of investigation requests (Q-ID-74);
    - passing all criteria down to subcontractors (Q-ID-67).
  - A new C5:2026 applies from 1 June 2027 (Q-ID-71).
- **France.** SecNumCloud 3.2 (ANSSI) is a qualification for cloud providers. Its data-location and anti-foreign-law requirements are in question 3. Where public buyers must use it was not checked ("not covered").
- **Finland.**
  - PiTuKri (Traficom/NCSC-FI, 2019) is the assessment criteria for cloud services that handle authorities' confidential information (Q-ID-90).
  - Traficom's 2026 guidance on AI agents gives a procurement checklist for agent systems. It asks for:
    - "a global audit log of all agents' actions and interactions" (Q-ID-91);
    - that the supplier follow required frameworks, for example NIST AI RMF or ISO 42001 (Q-ID-92);
    - configurable retention and deletion policies (Q-ID-93);
    - the ability to require human confirmation before each tool call (Q-ID-95);
    - assurance that the model is available in the required geographic region (Q-ID-94).
  
  These are advice, not law.
- **United States (federal procurement guidance, not law).**
  - CISA's Software Acquisition Guide asks whether a SaaS supplier's service is examined by an accredited third party, for example against SOC 2 (Q-ID-97).
  - It asks about AI-generated code: whether the supplier keeps an approved list of AI code-generation tools (Q-ID-98) and reviews them periodically for data leakage (Q-ID-99).
  - CISA/FBI Secure by Demand asks SaaS providers to keep security logs for customers for "at least six months at no additional charge" (Q-ID-96).
- **What buyers actually ask (survey).** ISC2 surveyed 1,062 cybersecurity professionals online, 12–28 August 2025 (Q-ID-101, Q-ID-102). Unit: % of respondents naming each item among their vendor requirements.
  - 77% cited compliance with standards ("e.g., ISO 27001, NIST, SOC 2"). ISC2's wording is "top requirement", but multiple answers were allowed (the shares sum to over 100%).
  - 71% named security audits, attestations or assessments (Q-ID-100).
  - 9% evaluate vendors only at onboarding (Q-ID-103).
  
  Caveats: self-published by a membership and certification body, global, not EU-specific. The question bundles the standards together, so it does not measure demand for SOC 2 alone.
- **Lighter or cheaper assurance that exists:**
  - CSA STAR Level 1, a CAIQ self-assessment published in the STAR Registry (Q-ID-110), with an AI variant (Q-ID-111);
  - an approved GDPR code of conduct such as the EU Cloud CoC, for processors only and not a transfer tool (Q-ID-112, Q-ID-113);
  - UK Cyber Essentials (Q-ID-108, Q-ID-109).
  
  How often buyers accept these instead of SOC 2 or ISO 27001 was "not found". Germany's BSI does allow self-declarations where no duty applies (Q-ID-72).
- **SIG (Shared Assessments) questionnaire.** Not fetched. It is a member product ("not covered").
- **ISO/IEC 27001 and 42001 texts.** Paywalled, and iso.org returned 403 in r13. Clauses not quoted ("unreachable").

### 3. National agencies on cloud processing, data location and foreign access

- **US CLOUD Act (18 U.S.C. § 2713).** A US provider must disclose data in its "possession, custody, or control", "regardless of whether" the data is located inside or outside the United States (Q-ID-60). The EDPB and EDPS (2019) said EU-law service providers "cannot legally base" disclosure of personal data on such requests without an international agreement (Q-ID-61). Where a mutual legal assistance treaty exists, EU companies "should generally refuse direct requests" (Q-ID-62).
  
  Interpretation: hosting in the EU does not remove the exposure if the provider, or a sub-processor such as a model API, is under US control. That is why France and Germany ask about ownership and jurisdiction, not only location.
- **France (ANSSI SecNumCloud 3.2, March 2022):**
  - data stored and processed in the EU (Q-ID-77);
  - administration and supervision done from the EU (Q-ID-82);
  - registered office in an EU member state (Q-ID-78);
  - non-EU owners may hold at most 24% individually and 39% together (Q-ID-79, Q-ID-80);
  - a non-EU subcontractor must have no technical possibility of obtaining the data (Q-ID-81).
  
  Interpretation: a service that sends code to a non-EU model provider for judging could not meet 19.6(c) unless that provider is technically unable to see the data.
- **Germany (BSI C5).** Disclosure of jurisdiction and data locations, including subcontractors (Q-ID-66, Q-ID-73), and of how investigation requests are handled (Q-ID-74). C5 does not forbid non-EU providers. It requires them to be transparent.
- **United Kingdom (NCSC Cloud Security Principle 2.1).** Consider "the legal circumstances under which your data could be accessed without your consent" (Q-ID-83). NCSC also calls access requests from a jurisdiction "normal and not specific to cloud services" (Q-ID-84). Its supply-chain guidance says minimum requirements should be "justified, proportionate and achievable" (Q-ID-86) and passed down to subcontractors (Q-ID-85).
- **Finland (Ministry of Finance, state cloud guidelines VM 2023:75).** Cloud solutions should by default come from the EU/EEA (Q-ID-87). Management and monitoring may be produced in third countries (Q-ID-88). Data abroad, EU/EEA countries included, "may be subject to another state's law" (Q-ID-89). These are guidelines for state administration (whether they are binding was not checked), and advice for others. Traficom's AI-agent checklist adds the region question for models (Q-ID-94).
- **US (CISA).** No CISA advice on data location for code was found. CISA's procurement guides are about assurance and logs (Q-ID-96 to Q-ID-99).
- **About AI coding tools specifically.** BSI/ANSSI say uncontrolled cloud use through private accounts "should be prohibited" (known: r13 Q-HC-53). No agency text on outsourcing *code review or agent supervision* to a cloud service was found ("not found").

### 4. Cost and time for a small vendor to get SOC 2 Type II or ISO/IEC 27001

- **Price: not published by the auditors checked.**
  - Linford & Co.: "No fees quoted until we understand your scope" (Q-ID-105).
  - ISO 27001 certification bodies' own price lists: "not found". The figures that circulate (roughly USD 5,000–50,000 for a SOC 2 Type II audit) come from compliance-software vendors and directories. That is commentary, so they are not cited here as fact.
- **Time (auditors' own pages).**
  - Linford: a Type II covers "a period of time, typically 6 to 12 months" (Q-ID-104).
  - Johanson: a Type I takes about 8–12 weeks, and a Type II needs the audit period "(usually 6–12 months) plus 6–8 weeks of fieldwork and reporting" (Q-ID-106).
  - So a first SOC 2 Type II report arrives roughly 7.5–14 months after the audit period starts (6–12 months plus 6–8 weeks), plus any readiness work, by these vendors' own statements. That is my arithmetic, not a stated figure.
  - BSI: at a first audit there may be too little evidence of effectiveness, so only a Type 1 report is possible for that period (Q-ID-68).
  - C5 reports are normally repeated every year (Q-ID-70).
  - ISO 27001 timeline from a certification body: "not found".
- **Lighter paths that exist:**
  - SOC 2 Type I first, which Johanson calls common (Q-ID-107);
  - C5 Type 1 for the first 18 months of a new health-care system in Germany (Q-ID-76);
  - CSA STAR Level 1 self-assessment (Q-ID-110). CSA's own fetched page does not state a fee, and the support page was 403, so its cost is "not documented";
  - UK Cyber Essentials from £320 + VAT (Q-ID-108). It covers the vendor's own IT, not the service.
  - **Who keeps the report.** The vendor owns its C5 report and decides who gets it (Q-ID-69).

### 5. Standard or mandatory contract terms

| Term | Mandatory where | Text | Quote |
|---|---|---|---|
| Data-processing agreement with the Art. 28(3) content | GDPR, whenever personal data is processed | Instructions, confidentiality, security, sub-processors, deletion or return, audits | Q-ID-2, Q-ID-3, Q-ID-4 |
| Sub-processor notice and right to object | GDPR Art. 28(2) | Notice period left to the parties ("[SPECIFY TIME PERIOD]"). Names, not categories | Q-ID-1, Q-ID-15, Q-ID-19 |
| Audit rights | GDPR (audits incl. inspections); DORA critical functions ("unrestricted"); NIS2 IR ("right to audit or right to receive audit reports") | Certifications may be taken into account but don't remove the right | Q-ID-4, Q-ID-16, Q-ID-29, Q-ID-42 |
| Breach and incident notification | GDPR processor "without undue delay"; NIS2 IR suppliers "without undue delay"; DORA incident assistance at fixed cost | No fixed number of hours for the supplier in any text. The customer's own clocks are 72 h (GDPR) and 24 h (NIS2) | Q-ID-7, Q-ID-8, Q-ID-20, Q-ID-41, Q-ID-46, Q-ID-27 |
| Data location and advance notice of change | DORA (all ICT contracts). C5 disclosure. SecNumCloud EU-only | — | Q-ID-26, Q-ID-66, Q-ID-77 |
| Exit, deletion, return, switching | GDPR deletion or return. DORA exit and transition. NIS2 IR retrieval and disposal. Data Act ≤2-month notice, ≤30-day transition, ≥30 days retrieval, no switching fees from 2027 | — | Q-ID-3, Q-ID-17, Q-ID-30, Q-ID-43, Q-ID-54 to Q-ID-57 |
| Subcontracting rules | DORA, NIS2 IR, C5 | — | Q-ID-26, Q-ID-44, Q-ID-67 |
| Protection against foreign governmental access | Data Act Art. 32 (non-personal data). GDPR Art. 48 (personal data) | — | Q-ID-58, Q-ID-9 |
| Standard clauses | GDPR Art. 28 SCCs (Decision 2021/915, not a transfer tool). DORA: "shall consider" public standard clauses. MCC-AI for public AI purchases (status not verified) | — | Q-ID-18, Q-ID-32, Q-ID-114 |

## Requirements table

| Requirement on the supplier | Source | Binding? | Applies when | Quote |
|---|---|---|---|---|
| Named sub-processors, kept current, customer may object | GDPR Art. 28(2); EDPB Op. 22/2024; SCC Q&A | Law (+ EDPB opinion) | Personal data in code, logs or actions | Q-ID-1, Q-ID-10, Q-ID-11, Q-ID-19 |
| Deletion or return at end of service | GDPR Art. 28(3)(g); SCC 2021/915 | Law | Personal data | Q-ID-3, Q-ID-17 |
| Audits and inspections, or audit reports | GDPR 28(3)(h); DORA 30(3)(e); NIS2 IR 5.1.4(e) | Law | Personal data; financial customer (critical function); NIS2 customer | Q-ID-4, Q-ID-29, Q-ID-42 |
| Breach and incident notice "without undue delay" | GDPR 33(2); NIS2 IR 5.1.4(d) | Law | As above | Q-ID-7, Q-ID-41 |
| Data location stated, advance notice of change | DORA 30(2)(b) | Law | Financial customer | Q-ID-26 |
| LEI or EUID identifier | ITS 2024/2956 | Law (customer's duty that falls on the supplier) | Financial customer | Q-ID-34 |
| Exit, transition and data return | DORA 30(3)(f); Data Act Art. 25 | Law | Financial customer; any SaaS customer | Q-ID-30, Q-ID-54, Q-ID-55 |
| Measures against third-country access to non-personal data | Data Act Art. 32 | Law | Any SaaS customer in the EU | Q-ID-58 |
| Secure-development practices assessed | NIS2 Art. 21(3); IR 5.1.2 | Law | NIS2 customer | Q-ID-38, Q-ID-39 |
| CRA conformity for the watcher (and possibly the service) | CRA definitions; recitals on monetised FOSS | Law from Dec 2027 | If the watcher is monetised | Q-ID-49 to Q-ID-52 |
| C5 Type 2 attestation | § 393 SGB V; BSI minimum standard | Law (German health care); rule (German federal bodies) | Those customers only | Q-ID-75, Q-ID-64 |
| EU-only data, EU administration, ownership caps, no non-EU sub-processor access | SecNumCloud 3.2 | Qualification scheme | French buyers that require it | Q-ID-77 to Q-ID-82 |
| EU/EEA by default | Finland VM 2023:75 | Guideline (state administration) | Finnish state customers | Q-ID-87 |
| SOC 2, ISO 27001 or similar | ISC2 survey; CISA guide | Practice and advice | 77% of 1,062 surveyed security professionals (global, all sectors) | Q-ID-100, Q-ID-97 |
| Audit log of all agent actions; ISO 42001 or NIST AI RMF; retention and deletion settings | Traficom 5/2026 | Advice | Finnish buyers of agent systems | Q-ID-91, Q-ID-92, Q-ID-93 |
| Security logs kept ≥6 months at no charge | CISA/FBI Secure by Demand | Advice | US buyers | Q-ID-96 |
| Policy and approved list for AI code tools | CISA Software Acquisition Guide | Advice | US government buyers | Q-ID-98, Q-ID-99 |
| SOC 2 / ISO 27001 cost for a small vendor | Auditors' own pages | — | — | not found (auditors quote only after scoping, Q-ID-105) |

## What this means

- Every binding EU text examined leaves the *choice* of evidence to the customer: "appropriate information security standards", audit rights "or ... audit reports", certifications "as an element". No EU law names SOC 2, ISO 27001 or ISO 42001. Named certificates become mandatory only in sector or national rules (German health care: C5 Type 2; German federal bodies: C5; French SecNumCloud where required). In practice, 77% of surveyed security professionals name standards compliance as a top vendor requirement (ISC2 survey, self-published, not EU-specific).
- The contract demands are concrete and mostly mandatory once personal data is involved or the customer is in a regulated sector:
  - named sub-processors with a right to object;
  - deletion or return at exit;
  - audit rights;
  - breach notice "without undue delay";
  - stated data locations (DORA);
  - switching within two months plus 30 days with no exit fees from 2027 (Data Act, which covers SaaS).
  
  Under GDPR and the Commission clauses, no text fixes the supplier's breach-notice hours or the sub-processor notice period. Parties set them.
- Data location alone does not answer the foreign-access question. The CLOUD Act reaches data "regardless of whether" it is inside the US. France (SecNumCloud) and Germany (C5) therefore ask about ownership, jurisdiction and subcontractors, not only data-centre location. SecNumCloud forbids any non-EU subcontractor from having technical access to the data. This bears directly on sending code to a non-EU model provider.
- Agent-specific asks now exist in national guidance, but only as advice:
  - Traficom's 2026 checklist asks for a global audit log of all agent actions, human confirmation before tool calls, configurable retention, and ISO 42001 or NIST AI RMF;
  - CISA asks suppliers about their own AI-code-tool policies and leakage reviews.
  
  No regulator text was found on outsourcing code review or agent supervision to a cloud service.
- Cost of certification is not published by the auditors checked. Their own pages give the time: a SOC 2 Type II needs a 6–12-month observation period plus about 6–8 weeks of reporting, and a Type I first is common. The lighter options that exist are SOC 2 Type I, a C5 Type 1 grace period in German health care, CSA STAR Level 1 self-assessment, and a GDPR code of conduct. How often buyers accept them is not measured in any source found.

## Quote table

| ID | Claim | Quote | Slug | URL |
|---|---|---|---|---|
| Q-ID-1 | GDPR 28(2) sub-processor authorisation and objection | The processor shall not engage another processor without prior specific or general written authorisation of the controller. In the case of general written authorisation, the processor shall inform the controller of any intended changes concerning the addition or replacement of other processors, thereby giving the controller the opportunity to object to such changes. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32016R0679 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32016R0679 |
| Q-ID-2 | GDPR 28(3)(a) documented instructions | processes the personal data only on documented instructions from the controller, including with regard to transfers of personal data to a third country or an international organisation | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32016R0679 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32016R0679 |
| Q-ID-3 | GDPR 28(3)(g) deletion or return | at the choice of the controller, deletes or returns all the personal data to the controller after the end of the provision of services relating to processing, and deletes existing copies | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32016R0679 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32016R0679 |
| Q-ID-4 | GDPR 28(3)(h) audits incl. inspections | makes available to the controller all information necessary to demonstrate compliance with the obligations laid down in this Article and allow for and contribute to audits, including inspections, conducted by the controller or another auditor mandated by the controller. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32016R0679 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32016R0679 |
| Q-ID-5 | GDPR 28(4) processor fully liable for sub-processor | Where that other processor fails to fulfil its data protection obligations, the initial processor shall remain fully liable to the controller for the performance of that other processor's obligations. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32016R0679 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32016R0679 |
| Q-ID-6 | GDPR 28(5) codes and certifications as an element | Adherence of a processor to an approved code of conduct as referred to in Article 40 or an approved certification mechanism as referred to in Article 42 may be used as an element by which to demonstrate sufficient guarantees | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32016R0679 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32016R0679 |
| Q-ID-7 | GDPR 33(2) processor breach notice | The processor shall notify the controller without undue delay after becoming aware of a personal data breach. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32016R0679 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32016R0679 |
| Q-ID-8 | GDPR 33(1) controller 72 hours | the controller shall without undue delay and, where feasible, not later than 72 hours after having become aware of it, notify the personal data breach to the supervisory authority | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32016R0679 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32016R0679 |
| Q-ID-9 | GDPR Art. 48 foreign orders need an international agreement | Any judgment of a court or tribunal and any decision of an administrative authority of a third country requiring a controller or processor to transfer or disclose personal data may only be recognised or enforceable in any manner if based on an international agreement | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32016R0679 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32016R0679 |
| Q-ID-10 | EDPB: identity of all (sub-)processors at all times | controllers should have the information on the identity (i.e. name, address, contact person) of all processors, sub-processors etc. readily available at all times | edpb.europa.eu_system_files_2024_10_edpb_opinion_202422_relianceonprocessors_sub_processors_en.pdf | https://www.edpb.europa.eu/system/files/2024-10/edpb_opinion_202422_relianceonprocessors-sub-processors_en.pdf |
| Q-ID-11 | EDPB: processor informs proactively | the processor should proactively provide to the controller all this information and should keep them up to date at all times. | edpb.europa.eu_system_files_2024_10_edpb_opinion_202422_relianceonprocessors_sub_processors_en.pdf | https://www.edpb.europa.eu/system/files/2024-10/edpb_opinion_202422_relianceonprocessors-sub-processors_en.pdf |
| Q-ID-12 | EDPB: decision stays with controller | the ultimate decision on whether to engage a specific sub-processor and the pertaining responsibility, including with respect to verifying the guarantees, remains with the controller. | edpb.europa.eu_system_files_2024_10_edpb_opinion_202422_relianceonprocessors_sub_processors_en.pdf | https://www.edpb.europa.eu/system/files/2024-10/edpb_opinion_202422_relianceonprocessors-sub-processors_en.pdf |
| Q-ID-13 | EDPB: no duty to collect sub-processing contracts | the controller does not have a duty to systematically ask for the sub-processing contracts | edpb.europa.eu_system_files_2024_10_edpb_opinion_202422_relianceonprocessors_sub_processors_en.pdf | https://www.edpb.europa.eu/system/files/2024-10/edpb_opinion_202422_relianceonprocessors-sub-processors_en.pdf |
| Q-ID-14 | EDPB: remote access can be a transfer | remote access from a third country constitutes a transfer if it fulfils the criteria set out in EDPB Guidelines 05/2021 (interplay) | edpb.europa.eu_system_files_2024_10_edpb_opinion_202422_relianceonprocessors_sub_processors_en.pdf | https://www.edpb.europa.eu/system/files/2024-10/edpb_opinion_202422_relianceonprocessors-sub-processors_en.pdf |
| Q-ID-15 | SCC 7.7 option 2: notice period left blank | The processor shall specifically inform in writing the controller of any intended changes of that list through the addition or replacement of sub-processors at least [SPECIFY TIME PERIOD] in advance | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32021D0915 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32021D0915 |
| Q-ID-16 | SCC: certifications may be considered for audits | In deciding on a review or an audit, the controller may take into account relevant certifications held by the processor. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32021D0915 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32021D0915 |
| Q-ID-17 | SCC: deletion with certification | Following termination of the contract, the processor shall, at the choice of the controller, delete all personal data processed on behalf of the controller and certify to the controller that it has done so | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32021D0915 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32021D0915 |
| Q-ID-18 | SCC 2021/915 not a transfer tool | These standard contractual clauses cannot be used as standard contractual clauses for the purpose of Chapter V of Regulation (EU) 2016/679. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32021D0915 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32021D0915 |
| Q-ID-19 | Commission Q&A: names, not categories | It is not sufficient for the processor to provide only the categories for the sub-processors. | commission.europa.eu_law_law_topic_data_protection_international_dimension_data_protection_new_standard_contractual_clau | https://commission.europa.eu/law/law-topic/data-protection/international-dimension-data-protection/new-standard-contractual-clauses-questions-and-answers-overview_en |
| Q-ID-20 | Commission Q&A: no fixed breach-notice period | The SCCs do not specify the time period for the processor to notify the controller of a data breach concerning data processed by the processor. | commission.europa.eu_law_law_topic_data_protection_international_dimension_data_protection_new_standard_contractual_clau | https://commission.europa.eu/law/law-topic/data-protection/international-dimension-data-protection/new-standard-contractual-clauses-questions-and-answers-overview_en |
| Q-ID-21 | Commission Q&A: parties set the period | It is therefore for the parties to determine this period taking into consideration the particular circumstances of the data processing at stake. | commission.europa.eu_law_law_topic_data_protection_international_dimension_data_protection_new_standard_contractual_clau | https://commission.europa.eu/law/law-topic/data-protection/international-dimension-data-protection/new-standard-contractual-clauses-questions-and-answers-overview_en |
| Q-ID-22 | DORA 28(3) register of information | a register of information in relation to all contractual arrangements on the use of ICT services provided by ICT third-party service providers. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32022R2554 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32022R2554 |
| Q-ID-23 | DORA 28(5) appropriate security standards | Financial entities may only enter into contractual arrangements with ICT third-party service providers that comply with appropriate information security standards. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32022R2554 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32022R2554 |
| Q-ID-24 | DORA 28(4)(d) due diligence | undertake all due diligence on prospective ICT third-party service providers and ensure throughout the selection and assessment processes that the ICT third-party service provider is suitable; | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32022R2554 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32022R2554 |
| Q-ID-25 | DORA 28(7)(c) termination ground | ICT third-party service provider’s evidenced weaknesses pertaining to its overall ICT risk management | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32022R2554 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32022R2554 |
| Q-ID-26 | DORA 30(2)(b) locations and advance notice | the locations, namely the regions or countries, where the contracted or subcontracted functions and ICT services are to be provided and where data is to be processed, including the storage location, and the requirement for the ICT third-party service provider to notify the financial entity in advance if it envisages changing such locations; | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32022R2554 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32022R2554 |
| Q-ID-27 | DORA 30(2)(f) incident assistance at fixed cost | the obligation of the ICT third-party service provider to provide assistance to the financial entity at no additional cost, or at a cost that is determined ex-ante , when an ICT incident that is related to the ICT service provided to the financial entity occurs; | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32022R2554 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32022R2554 |
| Q-ID-28 | DORA 30(2)(d) data return | provisions on ensuring access, recovery and return in an easily accessible format of personal and non-personal data processed by the financial entity | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32022R2554 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32022R2554 |
| Q-ID-29 | DORA 30(3)(e) unrestricted audit | unrestricted rights of access, inspection and audit by the financial entity, or an appointed third party, and by the competent authority | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32022R2554 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32022R2554 |
| Q-ID-30 | DORA 30(3)(f) exit and transition | exit strategies, in particular the establishment of a mandatory adequate transition period: | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32022R2554 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32022R2554 |
| Q-ID-31 | DORA: audit delegation only for microenterprise financial entities | the ICT third-party service provider and the financial entity that is a microenterprise may agree that the financial entity’s rights of access, inspection and audit can be delegated to an independent third party, appointed by the ICT third-party service provider | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32022R2554 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32022R2554 |
| Q-ID-32 | DORA 30(4) standard clauses | When negotiating contractual arrangements, financial entities and ICT third-party service providers shall consider the use of standard contractual clauses developed by public authorities for specific services. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32022R2554 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32022R2554 |
| Q-ID-33 | DORA 29(2) third-country law enforcement | also consider the compliance with Union data protection rules and the effective enforcement of the law in that third country. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32022R2554 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32022R2554 |
| Q-ID-34 | ITS 2024/2956: LEI or EUID for providers | Financial entities shall use a valid and active legal entity identifier (LEI) or the European Unique Identifier referred to in Article 16 of Directive (EU) 2017/1132 (‘EUID’), and where available both of these identifiers, to identify all of their ICT third-party service providers that are legal persons | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202402956 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202402956 |
| Q-ID-35 | ITS: subcontractors ranked | The rank of the subcontractor in the ICT service supply chain shall always be higher than ‘1’. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202402956 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202402956 |
| Q-ID-36 | ITS: country of data at rest | Identify the country of location of the data at rest (storage) | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202402956 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202402956 |
| Q-ID-37 | ITS: substitutability and last audit recorded | This template captures information in relation to the risk assessment of the ICT services (e.g. substitutability, date of last audit, etc.) | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202402956 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202402956 |
| Q-ID-38 | NIS2 21(3) supplier quality incl. secure development | the overall quality of products and cybersecurity practices of their suppliers and service providers, including their secure development procedures. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32022L2555 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32022L2555 |
| Q-ID-39 | NIS2 IR 5.1.2(a) selection criteria | the cybersecurity practices of the suppliers and service providers, including their secure development procedures; | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202402690 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202402690 |
| Q-ID-40 | NIS2 IR 5.1.2(d) lock-in | the ability of the relevant entities to diversify sources of supply and limit vendor lock-in, where applicable. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202402690 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202402690 |
| Q-ID-41 | NIS2 IR 5.1.4(d) supplier incident notice | an obligation on suppliers and service providers to notify, without undue delay, the relevant entities of incidents that present a risk to the security of the network and information systems of those entities; | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202402690 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202402690 |
| Q-ID-42 | NIS2 IR 5.1.4(e) audit or reports | the right to audit or right to receive audit reports; | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202402690 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202402690 |
| Q-ID-43 | NIS2 IR 5.1.4(h) termination | obligations on the suppliers and service providers at the termination of the contract, such as retrieval and disposal of the information obtained by the suppliers and service providers in the exercise of their tasks. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202402690 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202402690 |
| Q-ID-44 | NIS2 IR 5.1.4(g) subcontracting | requirements regarding subcontracting and, where the relevant entities allow subcontracting, cybersecurity requirements for subcontractors | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202402690 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202402690 |
| Q-ID-45 | NIS2 IR supplier registry | The relevant entities shall maintain and keep up to date a registry of their direct suppliers and service providers | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202402690 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202402690 |
| Q-ID-46 | NIS2 Art. 23 24-hour early warning | without undue delay and in any event within 24 hours of becoming aware of the significant incident, an early warning | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32022L2555 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32022L2555 |
| Q-ID-47 | NIS2 size cap | This Directive applies to public or private entities of a type referred to in Annex I or II which qualify as medium-sized enterprises under Article 2 of the Annex to Recommendation 2003/361/EC | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32022L2555 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32022L2555 |
| Q-ID-48 | NIS2 IR recital: certificates as assurance | should obtain assurance that the ICT products or ICT services to be acquired achieve certain cybersecurity protection levels, for example by European cybersecurity certificates | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202402690 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202402690 |
| Q-ID-49 | CRA: product includes remote data processing | ‘product with digital elements’ means a software or hardware product and its remote data processing solutions, including software or hardware components being placed on the market separately; | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202402847 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202402847 |
| Q-ID-50 | CRA: remote data processing definition | ‘remote data processing’ means data processing at a distance for which the software is designed and developed by the manufacturer, or under the responsibility of the manufacturer, and the absence of which would prevent the product with digital elements from performing one of its functions; | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202402847 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202402847 |
| Q-ID-51 | CRA recital: monetising via a platform | by an intention to monetise, for instance by providing a software platform through which the manufacturer monetises other services | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202402847 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202402847 |
| Q-ID-52 | CRA recital: unmonetised FOSS not commercial | the provision of products with digital elements qualifying as free and open-source software that are not monetised by their manufacturers should not be considered to be a commercial activity. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202402847 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202402847 |
| Q-ID-53 | Data Act: SaaS is a data processing service model | data processing services fall into one or more of the following three data processing service delivery models, namely Infrastructure as a Service (IaaS), Platform as a service (PaaS) and Software as a Service (SaaS). | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32023R2854 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32023R2854 |
| Q-ID-54 | Data Act: ≤2-month notice | a maximum notice period for initiation of the switching process, which shall not exceed two months; | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32023R2854 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32023R2854 |
| Q-ID-55 | Data Act: ≤30-day transition | without undue delay and in any event not after the mandatory maximum transitional period of 30 calendar days | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32023R2854 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32023R2854 |
| Q-ID-56 | Data Act: ≥30 days retrieval | a minimum period for data retrieval of at least 30 calendar days | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32023R2854 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32023R2854 |
| Q-ID-57 | Data Act: no switching charges from 2027 | From 12 January 2027, providers of data processing services shall not impose any switching charges on the customer for the switching process. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32023R2854 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32023R2854 |
| Q-ID-58 | Data Act Art. 32 third-country access | Providers of data processing services shall take all adequate technical, organisational and legal measures, including contracts, in order to prevent international and third-country governmental access and transfer of non-personal data held in the Union where such transfer or access would create a conflict with Union law | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32023R2854 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32023R2854 |
| Q-ID-59 | Data Act application date | It shall apply from 12 September 2025. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32023R2854 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32023R2854 |
| Q-ID-60 | CLOUD Act § 2713 reach | regardless of whether such communication, record, or other information is located within or outside of the United States. | govinfo.gov_content_pkg_USCODE_2023_title18_html_USCODE_2023_title18_partI_chap121_sec2713.htm | https://www.govinfo.gov/content/pkg/USCODE-2023-title18/html/USCODE-2023-title18-partI-chap121-sec2713.htm |
| Q-ID-61 | EDPB/EDPS: no legal basis for disclosure on such requests | service providers subject to EU law cannot legally base the disclosure and transfer of personal data to the US on such requests | edpb.europa.eu_sites_default_files_files_file2_edpb_edps_joint_response_us_cloudact_annex.pdf | https://www.edpb.europa.eu/sites/default/files/files/file2/edpb_edps_joint_response_us_cloudact_annex.pdf |
| Q-ID-62 | EDPB/EDPS: refuse direct requests | EU companies should generally refuse direct requests and refer the requesting third country authority to an existing mutual legal assistance treaty or agreement | edpb.europa.eu_sites_default_files_files_file2_edpb_edps_joint_response_us_cloudact_annex.pdf | https://www.edpb.europa.eu/sites/default/files/files/file2/edpb_edps_joint_response_us_cloudact_annex.pdf |
| Q-ID-63 | BSI: C5 is advisory in general | Grundsätzlich hat der C5 für Cloud -Kunden und Cloud -Anbieter einen empfehlenden Charakter. | bsi.bund.de_DE_Themen_Unternehmen_und_Organisationen_Informationen_und_Empfehlungen_Empfehlungen_nach_Angriffszielen_Clo | https://www.bsi.bund.de/DE/Themen/Unternehmen-und-Organisationen/Informationen-und-Empfehlungen/Empfehlungen-nach-Angriffszielen/Cloud-Computing/Kriterienkatalog-C5/C5-FAQ/kriterienkatalog-c5-faq_node.html |
| Q-ID-64 | BSI: federal bodies must demand C5 evidence | durch den Stellen des Bundes bei der Nutzung externer Cloud -Dienste Nachweise für die Erfüllung der C5 -Kriterien vom Cloud -Anbieter einfordern müssen. | bsi.bund.de_DE_Themen_Unternehmen_und_Organisationen_Informationen_und_Empfehlungen_Empfehlungen_nach_Angriffszielen_Clo | https://www.bsi.bund.de/DE/Themen/Unternehmen-und-Organisationen/Informationen-und-Empfehlungen/Empfehlungen-nach-Angriffszielen/Cloud-Computing/Kriterienkatalog-C5/C5-FAQ/kriterienkatalog-c5-faq_node.html |
| Q-ID-65 | BSI: authorities' minimum is ISAE 3000 attestation of all basic criteria | Für Behörden ist die angemessene und wirksame Umsetzung aller Basiskriterien das Mindestnachweisniveau. Dies wird aktuell nur durch ein Testat nach dem Wirtschaftsprüferstandard ISAE 3000 erreicht. | bsi.bund.de_DE_Themen_Unternehmen_und_Organisationen_Informationen_und_Empfehlungen_Empfehlungen_nach_Angriffszielen_Clo | https://www.bsi.bund.de/DE/Themen/Unternehmen-und-Organisationen/Informationen-und-Empfehlungen/Empfehlungen-nach-Angriffszielen/Cloud-Computing/Kriterienkatalog-C5/C5-FAQ/kriterienkatalog-c5-faq_node.html |
| Q-ID-66 | BSI: C5 requires disclosure of data location and certificates | Der Cloud -Anbieter muss im Rahmen einer Prüfung unter anderem eine detaillierte Systembeschreibung, Angabe zu Lokalisation der Datenverarbeitung und die für den Cloud -Dienst bereits erteilten Zertifikate bzw. Nachweise offenlegen. | bsi.bund.de_DE_Themen_Unternehmen_und_Organisationen_Informationen_und_Empfehlungen_Empfehlungen_nach_Angriffszielen_Clo | https://www.bsi.bund.de/DE/Themen/Unternehmen-und-Organisationen/Informationen-und-Empfehlungen/Empfehlungen-nach-Angriffszielen/Cloud-Computing/Kriterienkatalog-C5/C5-FAQ/kriterienkatalog-c5-faq_node.html |
| Q-ID-67 | BSI: C5 criteria passed to subcontractors | In diesem Fall muss der Cloud -Anbieter alle Kriterien des Kataloges (inklusive der Transparenzforderungen aus den Rahmenbedingungen) an seine Unterauftragnehmer weitergeben | bsi.bund.de_DE_Themen_Unternehmen_und_Organisationen_Informationen_und_Empfehlungen_Empfehlungen_nach_Angriffszielen_Clo | https://www.bsi.bund.de/DE/Themen/Unternehmen-und-Organisationen/Informationen-und-Empfehlungen/Empfehlungen-nach-Angriffszielen/Cloud-Computing/Kriterienkatalog-C5/C5-FAQ/kriterienkatalog-c5-faq_node.html |
| Q-ID-68 | BSI: first audit may only allow Type 1 | Bei einer erstmaligen Prüfung kann es vorkommen, dass noch zu wenige Aussagen über die Wirksamkeit gemacht werden können. Dann kann für diesen Zeitraum nur ein Bericht vom Typ 1 gemacht werden | bsi.bund.de_DE_Themen_Unternehmen_und_Organisationen_Informationen_und_Empfehlungen_Empfehlungen_nach_Angriffszielen_Clo | https://www.bsi.bund.de/DE/Themen/Unternehmen-und-Organisationen/Informationen-und-Empfehlungen/Empfehlungen-nach-Angriffszielen/Cloud-Computing/Kriterienkatalog-C5/C5-FAQ/kriterienkatalog-c5-faq_node.html |
| Q-ID-69 | BSI: provider owns and controls sharing of the C5 report | Der Cloud -Anbieter ist der Eigentümer des C5 Berichtes, somit kann dieser bestimmen, unter welchen Bedingungen er den C5 Bericht an wen weitergibt. | bsi.bund.de_DE_Themen_Unternehmen_und_Organisationen_Informationen_und_Empfehlungen_Empfehlungen_nach_Angriffszielen_Clo | https://www.bsi.bund.de/DE/Themen/Unternehmen-und-Organisationen/Informationen-und-Empfehlungen/Empfehlungen-nach-Angriffszielen/Cloud-Computing/Kriterienkatalog-C5/C5-FAQ/kriterienkatalog-c5-faq_node.html |
| Q-ID-70 | BSI: C5 audits repeated yearly | Daher werden C5 -Prüfungen in der Regel jährlich wiederholt. | bsi.bund.de_DE_Themen_Unternehmen_und_Organisationen_Informationen_und_Empfehlungen_Empfehlungen_nach_Angriffszielen_Clo | https://www.bsi.bund.de/DE/Themen/Unternehmen-und-Organisationen/Informationen-und-Empfehlungen/Empfehlungen-nach-Angriffszielen/Cloud-Computing/Kriterienkatalog-C5/C5-FAQ/kriterienkatalog-c5-faq_node.html |
| Q-ID-71 | BSI: C5:2026 from 1 June 2027 | Die Kriterien des C5 :2026 sind für alle Testierungen mit spezifischem Datum (Typ 1 Berichte) oder für Testierungen über einen Zeitraum (Typ 2 Berichte) ab dem 1. Juni 2027 anzuwenden. | bsi.bund.de_DE_Themen_Unternehmen_und_Organisationen_Informationen_und_Empfehlungen_Empfehlungen_nach_Angriffszielen_Clo | https://www.bsi.bund.de/DE/Themen/Unternehmen-und-Organisationen/Informationen-und-Empfehlungen/Empfehlungen-nach-Angriffszielen/Cloud-Computing/Kriterienkatalog-C5/C5-FAQ/kriterienkatalog-c5-faq_node.html |
| Q-ID-72 | BSI: self-declarations possible without a duty | Falls keine internen oder externen Verpflichtungen für die Nutzung testierter Cloud -Dienste bestehen, sind auch andere Nachweise möglich, z. B. Selbstauskünfte. | bsi.bund.de_DE_Themen_Unternehmen_und_Organisationen_Informationen_und_Empfehlungen_Empfehlungen_nach_Angriffszielen_Clo | https://www.bsi.bund.de/DE/Themen/Unternehmen-und-Organisationen/Informationen-und-Empfehlungen/Empfehlungen-nach-Angriffszielen/Cloud-Computing/Kriterienkatalog-C5/C5-FAQ/kriterienkatalog-c5-faq_node.html |
| Q-ID-73 | C5:2020 criterion BC-01 | BC-01 Information on jurisdiction and locations | bsi.bund.de_SharedDocs_Downloads_EN_BSI_CloudComputing_ComplianceControlsCatalogue_2020_C5_2020.pdf_blob_publicationFile | https://www.bsi.bund.de/SharedDocs/Downloads/EN/BSI/CloudComputing/ComplianceControlsCatalogue/2020/C5_2020.pdf?__blob=publicationFile&v=3 |
| Q-ID-74 | BSI: C5 covers investigation requests, unlike SOC 2 | Transparenzkriterien, Umgang mit Ermittlungsanfragen und Cloud-spezifische Themen | bsi.bund.de_DE_Themen_Unternehmen_und_Organisationen_Informationen_und_Empfehlungen_Empfehlungen_nach_Angriffszielen_Clo | https://www.bsi.bund.de/DE/Themen/Unternehmen-und-Organisationen/Informationen-und-Empfehlungen/Empfehlungen-nach-Angriffszielen/Cloud-Computing/Kriterienkatalog-C5/C5-FAQ/kriterienkatalog-c5-faq_node.html |
| Q-ID-75 | § 393 SGB V: C5 Type 2 from July 2025 | Ab dem 1. Juli 2025 gilt als aktuelles C5-Testat im Sinne des Absatzes 3 Nummer 2 ein aktuelles C5-Typ2-Testat. | gesetze_im_internet.de_sgb_5_393.html | https://www.gesetze-im-internet.de/sgb_5/__393.html |
| Q-ID-76 | § 393 SGB V: new systems Type 1 first 18 months | ein C5-Typ1-Testat, ab dem 19. Monat nach dem Inverkehrbringen ein C5-Typ2-Testat | gesetze_im_internet.de_sgb_5_393.html | https://www.gesetze-im-internet.de/sgb_5/__393.html |
| Q-ID-77 | SecNumCloud 19.2: data in EU | Le prestataire doit stocker et traiter les données du commanditaire au sein de l’Union Européenne. | cyber.gouv.fr_sites_default_files_document_secnumcloud_referentiel_exigences_v3.2.pdf | https://cyber.gouv.fr/sites/default/files/document/secnumcloud-referentiel-exigences-v3.2.pdf |
| Q-ID-78 | SecNumCloud 19.6a: EU seat | Le siège statutaire, administration centrale et principal établissement du prestataire doivent être établis au sein d'un État membre de l'Union Européenne. | cyber.gouv.fr_sites_default_files_document_secnumcloud_referentiel_exigences_v3.2.pdf | https://cyber.gouv.fr/sites/default/files/document/secnumcloud-referentiel-exigences-v3.2.pdf |
| Q-ID-79 | SecNumCloud 19.6b: individual cap | individuellement détenus à plus de 24% ; | cyber.gouv.fr_sites_default_files_document_secnumcloud_referentiel_exigences_v3.2.pdf | https://cyber.gouv.fr/sites/default/files/document/secnumcloud-referentiel-exigences-v3.2.pdf |
| Q-ID-80 | SecNumCloud 19.6b: collective cap | et collectivement détenus à plus de 39% ; | cyber.gouv.fr_sites_default_files_document_secnumcloud_referentiel_exigences_v3.2.pdf | https://cyber.gouv.fr/sites/default/files/document/secnumcloud-referentiel-exigences-v3.2.pdf |
| Q-ID-81 | SecNumCloud 19.6c: no technical access for non-EU subcontractors | cette susdite société tierce ne doit pas avoir la possibilité technique d’obtenir les données opérées au travers du service. | cyber.gouv.fr_sites_default_files_document_secnumcloud_referentiel_exigences_v3.2.pdf | https://cyber.gouv.fr/sites/default/files/document/secnumcloud-referentiel-exigences-v3.2.pdf |
| Q-ID-82 | SecNumCloud 19.2c: administration from EU | Les opérations d’administration et de supervision du service doivent être réalisées depuis l’Union Européenne. | cyber.gouv.fr_sites_default_files_document_secnumcloud_referentiel_exigences_v3.2.pdf | https://cyber.gouv.fr/sites/default/files/document/secnumcloud-referentiel-exigences-v3.2.pdf |
| Q-ID-83 | NCSC 2.1: access without consent | the legal circumstances under which your data could be accessed without your consent, and how this affects your compliance with UK legislation | ncsc.gov.uk_collection_cloud_the_cloud_security_principles_principle_2_asset_protection_and_resilience | https://www.ncsc.gov.uk/collection/cloud/the-cloud-security-principles/principle-2-asset-protection-and-resilience |
| Q-ID-84 | NCSC: jurisdiction requests are normal | There will be situations where a jurisdiction will be able to request access to your data, from the service provider. This is normal and not specific to cloud services. | ncsc.gov.uk_collection_cloud_the_cloud_security_principles_principle_2_asset_protection_and_resilience | https://www.ncsc.gov.uk/collection/cloud/the-cloud-security-principles/principle-2-asset-protection-and-resilience |
| Q-ID-85 | NCSC: requirements in contracts, passed down | Include your minimum security requirements in the contracts you have with suppliers and in addition, require that your suppliers pass these down to any sub-contractors they might have. | ncsc.gov.uk_collection_supply_chain_security_principles_supply_chain_security_ii_establish_control | https://www.ncsc.gov.uk/collection/supply-chain-security/principles-supply-chain-security/ii-establish-control |
| Q-ID-86 | NCSC: proportionate requirements | You should set minimum security requirements for suppliers which are justified, proportionate and achievable. | ncsc.gov.uk_collection_supply_chain_security_principles_supply_chain_security_ii_establish_control | https://www.ncsc.gov.uk/collection/supply-chain-security/principles-supply-chain-security/ii-establish-control |
| Q-ID-87 | Finland VM 2023:75: EU/EEA by default (heading) | 2.2 Cloud and ecosystem solutions from the EU/EEA area [translated from Finnish; original held locally] | julkaisut.valtioneuvosto.fi_bitstreams_5fd7942c_50cb_495c_a131_7212e7dbbeb1_download | https://julkaisut.valtioneuvosto.fi/bitstreams/5fd7942c-50cb-495c-a131-7212e7dbbeb1/download |
| Q-ID-88 | Finland: management may be produced in third countries | The management and monitoring service of a public cloud service may be produced in third countries. [translated from Finnish; original held locally] | julkaisut.valtioneuvosto.fi_bitstreams_5fd7942c_50cb_495c_a131_7212e7dbbeb1_download | https://julkaisut.valtioneuvosto.fi/bitstreams/5fd7942c-50cb-495c-a131-7212e7dbbeb1/download |
| Q-ID-89 | Finland: data abroad, incl. EU/EEA, under another state's law | Information in a cloud service located abroad (including EU/EEA countries) may fall under another state's legislation [translated from Finnish; original held locally] | julkaisut.valtioneuvosto.fi_bitstreams_5fd7942c_50cb_495c_a131_7212e7dbbeb1_download | https://julkaisut.valtioneuvosto.fi/bitstreams/5fd7942c-50cb-495c-a131-7212e7dbbeb1/download |
| Q-ID-90 | PiTuKri purpose | The aim of the cloud services security assessment criteria (PiTuKri) is to promote the security of authorities' classified information in situations where the information is processed in cloud services. [translated from Finnish; original held locally] | kyberturvallisuuskeskus.fi_fi_julkaisut_pilvipalveluiden_turvallisuuden_arviointikriteeristo_pitukri | https://kyberturvallisuuskeskus.fi/fi/julkaisut/pilvipalveluiden-turvallisuuden-arviointikriteeristo-pitukri |
| Q-ID-91 | Traficom: global audit log of agent actions | Make sure the agent includes a global audit log of all the agents' actions and interactions. [translated from Finnish; original held locally] | traficom.fi_files_media_publication_TRAFICOM_Teko_C3_A4lyagenttien_kyberturvallisuus.pdf | https://traficom.fi/files/media/publication/TRAFICOM_Teko%C3%A4lyagenttien_kyberturvallisuus.pdf |
| Q-ID-92 | Traficom: supplier follows NIST AI RMF / ISO 42001 | The supplier follows the required frameworks (e.g. NIST AI RMF / ISO 42001 / AI TRiSM) [translated from Finnish; original held locally] | traficom.fi_files_media_publication_TRAFICOM_Teko_C3_A4lyagenttien_kyberturvallisuus.pdf | https://traficom.fi/files/media/publication/TRAFICOM_Teko%C3%A4lyagenttien_kyberturvallisuus.pdf |
| Q-ID-93 | Traficom: retention and deletion policies configurable | Retention and deletion policies configurable [translated from Finnish; original held locally] | traficom.fi_files_media_publication_TRAFICOM_Teko_C3_A4lyagenttien_kyberturvallisuus.pdf | https://traficom.fi/files/media/publication/TRAFICOM_Teko%C3%A4lyagenttien_kyberturvallisuus.pdf |
| Q-ID-94 | Traficom: model available in required region | How is it guaranteed that the language model is available in the desired geographical [translated from Finnish; original held locally] | traficom.fi_files_media_publication_TRAFICOM_Teko_C3_A4lyagenttien_kyberturvallisuus.pdf | https://traficom.fi/files/media/publication/TRAFICOM_Teko%C3%A4lyagenttien_kyberturvallisuus.pdf |
| Q-ID-95 | Traficom: human confirmation per tool call | Can human confirmation be required between every tool call? [translated from Finnish; original held locally] | traficom.fi_files_media_publication_TRAFICOM_Teko_C3_A4lyagenttien_kyberturvallisuus.pdf | https://traficom.fi/files/media/publication/TRAFICOM_Teko%C3%A4lyagenttien_kyberturvallisuus.pdf |
| Q-ID-96 | CISA Secure by Demand: logs ≥6 months free | the software manufacturer should retain and make available to customers security logs for at least six months at no additional charge. | cisa.gov_sites_default_files_2024_08_SecureByDemandGuide_080624_508c.pdf | https://www.cisa.gov/sites/default/files/2024-08/SecureByDemandGuide_080624_508c.pdf |
| Q-ID-97 | CISA acquisition guide: SaaS third-party examination | If the software supplier provides a SaaS solution, is the supplier’s service examined by an | cisa.gov_sites_default_files_2024_07_PDM24050_20Software_20Acquisition_20Guide_20for_20Government_20Enterprise_20Consume | https://www.cisa.gov/sites/default/files/2024-07/PDM24050%20Software%20Acquisition%20Guide%20for%20Government%20Enterprise%20ConsumersV2_508c.pdf |
| Q-ID-98 | CISA: approved list of AI code tools | Does the supplier maintain an approved list of AI code generation tools? | cisa.gov_sites_default_files_2024_07_PDM24050_20Software_20Acquisition_20Guide_20for_20Government_20Enterprise_20Consume | https://www.cisa.gov/sites/default/files/2024-07/PDM24050%20Software%20Acquisition%20Guide%20for%20Government%20Enterprise%20ConsumersV2_508c.pdf |
| Q-ID-99 | CISA: leakage reviews of AI code tools | Does the supplier perform ongoing periodic reviews for data leakage associated with AI code | cisa.gov_sites_default_files_2024_07_PDM24050_20Software_20Acquisition_20Guide_20for_20Government_20Enterprise_20Consume | https://www.cisa.gov/sites/default/files/2024-07/PDM24050%20Software%20Acquisition%20Guide%20for%20Government%20Enterprise%20ConsumersV2_508c.pdf |
| Q-ID-100 | ISC2 survey: 77% standards compliance top requirement | Over three quarters (77%) of participants cite compliance with standards (e.g., ISO 27001, NIST, SOC 2) as their top requirement, followed by security audits/attestations/assessments (71%) | isc2.org_Insights_2025_11_2025_isc2_supply_chain_risk_survey | https://www.isc2.org/Insights/2025/11/2025-isc2-supply-chain-risk-survey |
| Q-ID-101 | ISC2 survey sample | An online survey was conducted among 1,062 respondents who work in a role with cybersecurity responsibilities. | isc2.org_Insights_2025_11_2025_isc2_supply_chain_risk_survey | https://www.isc2.org/Insights/2025/11/2025-isc2-supply-chain-risk-survey |
| Q-ID-102 | ISC2 survey dates | Data was collected from August 12 to 28, 2025. | isc2.org_Insights_2025_11_2025_isc2_supply_chain_risk_survey | https://www.isc2.org/Insights/2025/11/2025-isc2-supply-chain-risk-survey |
| Q-ID-103 | ISC2: 9% assess only at onboarding | 9% said their organizations evaluate supply chain vendors only during initial onboarding | isc2.org_Insights_2025_11_2025_isc2_supply_chain_risk_survey | https://www.isc2.org/Insights/2025/11/2025-isc2-supply-chain-risk-survey |
| Q-ID-104 | Linford: Type II period 6–12 months | A period of time, typically 6 to 12 months. | linfordco.com_services_soc_2_audits_ | https://linfordco.com/services/soc-2-audits/ |
| Q-ID-105 | Linford: no published fee | No fees quoted until we understand your scope | linfordco.com_services_soc_2_audits_ | https://linfordco.com/services/soc-2-audits/ |
| Q-ID-106 | Johanson: Type I and Type II durations | A Type I typically takes 8–12 weeks from kickoff to final report. A Type II requires a defined audit period (usually 6–12 months) plus 6–8 weeks of fieldwork and reporting. | johansonllp.com_services_soc_2 | https://www.johansonllp.com/services/soc-2 |
| Q-ID-107 | Johanson: buyers want Type II; Type I first is common | Most enterprise buyers and security teams require Type II. Starting with a Type I is common for companies that need a report quickly while working toward a full Type II. | johansonllp.com_services_soc_2 | https://www.johansonllp.com/services/soc-2 |
| Q-ID-108 | IASME: Cyber Essentials price | The cost of certification is just £320 | iasme.co.uk_articles_cyber_essentials_accessible_cyber_security_for_organisations_of_all_sizes_ | https://iasme.co.uk/articles/cyber-essentials-accessible-cyber-security-for-organisations-of-all-sizes/ |
| Q-ID-109 | IASME: required in many UK government contracts | Certification can open doors for SMEs as many government contracts and funding opportunities now require suppliers to be Cyber Essentials certified. | iasme.co.uk_articles_cyber_essentials_accessible_cyber_security_for_organisations_of_all_sizes_ | https://iasme.co.uk/articles/cyber-essentials-accessible-cyber-security-for-organisations-of-all-sizes/ |
| Q-ID-110 | CSA STAR Level 1 self-assessment | Complete the CAIQ to document your cloud security controls, then submit it to the STAR Registry. | cloudsecurityalliance.org_star_submit | https://cloudsecurityalliance.org/star/submit |
| Q-ID-111 | CSA STAR for AI self-assessment exists | STAR for AI Level 1: Self Assessment | cloudsecurityalliance.org_star_submit | https://cloudsecurityalliance.org/star/submit |
| Q-ID-112 | EU Cloud CoC: processors only | The Code only applies to cloud services where the CSP is acting as a processor. | gegevensbeschermingsautoriteit.be_publications_decision_n05_2021_of_20_may_2021.pdf | https://www.gegevensbeschermingsautoriteit.be/publications/decision-n05-2021-of-20-may-2021.pdf |
| Q-ID-113 | EU Cloud CoC: not a transfer tool | The Eu Cloud CoC is not intended to provide appropriate safeguards for third country data transfers pursuant to 46.2 e) of the GDPR. | gegevensbeschermingsautoriteit.be_publications_decision_n05_2021_of_20_may_2021.pdf | https://www.gegevensbeschermingsautoriteit.be/publications/decision-n05-2021-of-20-may-2021.pdf |
| Q-ID-114 | MCC-AI-Light for non-high-risk AI | The MCC-AI-Light are available for AI Systems that are not classified as High-Risk under the AI Act | public_buyers_community.ec.europa.eu_system_files_2025_05_Commentary.pdf | https://public-buyers-community.ec.europa.eu/system/files/2025-05/Commentary.pdf |
| Q-ID-115 | Q&A: objection blocks the new sub-processor | If the controller objects to the intended changes, the processor may not engage the new sub-processor(s). | commission.europa.eu_law_law_topic_data_protection_international_dimension_data_protection_new_standard_contractual_clau | https://commission.europa.eu/law/law-topic/data-protection/international-dimension-data-protection/new-standard-contractual-clauses-questions-and-answers-overview_en |
| Q-ID-116 | Data Act: alternative transition at most 7 months | which shall not exceed seven months | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32023R2854 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32023R2854 |
| Q-ID-117 | Data Act Art. 31(2): trials exempt | The obligations laid down in this Chapter shall not apply to data processing services provided as a non-production version for testing and evaluation purposes and for a limited period of time. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32023R2854 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32023R2854 |
| Q-ID-118 | Data Act Art. 28(1): publish jurisdiction | the jurisdiction to which the ICT infrastructure deployed for data processing of their individual services is subject; | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32023R2854 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32023R2854 |
| Q-ID-119 | Data Act Art. 28(1): publish access-prevention measures | a general description of the technical, organisational and contractual measures adopted by the provider of data processing services in order to prevent international governmental access to or transfer | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32023R2854 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32023R2854 |
| Q-ID-120 | Data Act Art. 32: inform customer of requests | The provider of data processing services shall inform the customer about the existence of a request of a third-country authority to access its data before complying with that request | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32023R2854 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32023R2854 |
| Q-ID-121 | § 393 SGB V: equivalent attestation accepted | anstelle eines aktuellen C5-Testats ein Testat oder Zertifikat nach einem Standard vorliegt | gesetze_im_internet.de_sgb_5_393.html | https://www.gesetze-im-internet.de/sgb_5/__393.html |


## New primary sources

None of these appear in evidence.md Part 4.

- Commission Implementing Decision (EU) 2021/915, standard contractual clauses between controllers and processors (Art. 28(7) GDPR), 4 June 2021. https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32021D0915
- European Commission, "New Standard Contractual Clauses – Questions and Answers overview" (accessed 2026-11-18). https://commission.europa.eu/law/law-topic/data-protection/international-dimension-data-protection/new-standard-contractual-clauses-questions-and-answers-overview_en
- EDPB, Opinion 22/2024 on certain obligations following from the reliance on processor(s) and sub-processor(s), adopted 7 October 2024. https://www.edpb.europa.eu/system/files/2024-10/edpb_opinion_202422_relianceonprocessors-sub-processors_en.pdf
- EDPB–EDPS, Annex: Initial legal assessment of the impact of the US CLOUD Act on the EU legal framework (July 2019). https://www.edpb.europa.eu/sites/default/files/files/file2/edpb_edps_joint_response_us_cloudact_annex.pdf
- 18 U.S.C. § 2713 (US Code 2023 edition, GovInfo). https://www.govinfo.gov/content/pkg/USCODE-2023-title18/html/USCODE-2023-title18-partI-chap121-sec2713.htm
- Commission Implementing Regulation (EU) 2024/2956, ITS on standard templates for the DORA register of information, 29 November 2024. https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202402956
- Regulation (EU) 2023/2854 (Data Act), 13 December 2023, applies from 12 September 2025. https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32023R2854
- BSI, Cloud Computing Compliance Criteria Catalogue C5:2020 (January 2020). https://www.bsi.bund.de/SharedDocs/Downloads/EN/BSI/CloudComputing/ComplianceControlsCatalogue/2020/C5_2020.pdf?__blob=publicationFile&v=3
- BSI, C5 FAQ page (mentions C5:2026; accessed 2026-11-18). https://www.bsi.bund.de/DE/Themen/Unternehmen-und-Organisationen/Informationen-und-Empfehlungen/Empfehlungen-nach-Angriffszielen/Cloud-Computing/Kriterienkatalog-C5/C5-FAQ/kriterienkatalog-c5-faq_node.html
- § 393 SGB V, Cloud-Einsatz im Gesundheitswesen (gesetze-im-internet.de). https://www.gesetze-im-internet.de/sgb_5/__393.html
- ANSSI, SecNumCloud référentiel d'exigences v3.2 (8 March 2022). https://cyber.gouv.fr/sites/default/files/document/secnumcloud-referentiel-exigences-v3.2.pdf
- NCSC-UK, Cloud Security Principle 2: asset protection and resilience. https://www.ncsc.gov.uk/collection/cloud/the-cloud-security-principles/principle-2-asset-protection-and-resilience
- NCSC-UK, Supply chain security principles, II Establish control. https://www.ncsc.gov.uk/collection/supply-chain-security/principles-supply-chain-security/ii-establish-control
- Traficom/NCSC-FI, PiTuKri publication page (published 29.5.2019). https://kyberturvallisuuskeskus.fi/fi/julkaisut/pilvipalveluiden-turvallisuuden-arviointikriteeristo-pitukri
- Ministry of Finance (Finland), Central government cloud service policies (title translated from Finnish), VM 2023:75 (23.10.2023). https://julkaisut.valtioneuvosto.fi/bitstreams/5fd7942c-50cb-495c-a131-7212e7dbbeb1/download
- Traficom and the National Emergency Supply Agency, Cybersecurity of AI agents (title translated from Finnish), Traficom publications 5/2026. https://traficom.fi/files/media/publication/TRAFICOM_Teko%C3%A4lyagenttien_kyberturvallisuus.pdf
- CISA and FBI, Secure by Demand Guide (August 2024). https://www.cisa.gov/sites/default/files/2024-08/SecureByDemandGuide_080624_508c.pdf
- CISA / ICT SCRM Task Force, Software Acquisition Guide for Government Enterprise Consumers (2024). https://www.cisa.gov/sites/default/files/2024-07/PDM24050%20Software%20Acquisition%20Guide%20for%20Government%20Enterprise%20ConsumersV2_508c.pdf
- ISC2, 2025 ISC2 Supply Chain Risk Survey (November 2025; self-published by a membership and certification body). https://www.isc2.org/Insights/2025/11/2025-isc2-supply-chain-risk-survey
- Linford & Company LLP, SOC 2 Audits service page (auditor; accessed 2026-11-18). https://linfordco.com/services/soc-2-audits/
- Johanson Group LLP, SOC 2 Audits & Compliance page (auditor; accessed 2026-11-18). https://www.johansonllp.com/services/soc-2
- IASME, "Cyber Essentials: Accessible Cyber Security for Organisations of All Sizes" (scheme delivery partner). https://iasme.co.uk/articles/cyber-essentials-accessible-cyber-security-for-organisations-of-all-sizes/
- Cloud Security Alliance, STAR "Get Listed" page. https://cloudsecurityalliance.org/star/submit
- Belgian Data Protection Authority, Decision n°05/2021 approving the EU Cloud Code of Conduct (20 May 2021). https://www.gegevensbeschermingsautoriteit.be/publications/decision-n05-2021-of-20-may-2021.pdf
- European Commission Public Buyers Community, Commentary to the MCC-AI (2025). https://public-buyers-community.ec.europa.eu/system/files/2025-05/Commentary.pdf

## Unreachable

- uscode.house.gov page for 18 U.S.C. § 2713 (HTTP 404). Used the GovInfo copy instead.
- IASME Cyber Essentials FAQ with the per-size fee table (HTTP 403). Only the "from £320" figure from IASME's article is used. The per-size tiers seen in search snippets are unverified.
- CSA support page "STAR Level 1 Self-Assessment Simplified Steps" (HTTP 403). So whether STAR Level 1 is free is unverified ("not documented" in the fetched CSA page).
- ISO/IEC 27001, 27006 and 42001 texts: paywalled (and iso.org was 403 in r13). The audit-day rules of ISO/IEC 27006 are not quoted.
- The AICPA SOC 2 guide is behind a sign-in. The AICPA has set no minimum Type II period in any text I could read ("not found").

## Not covered

- § 393(2) SGB V appears to require a German establishment ("Niederlassung im Inland"); whether this applies only to third-country providers is unverified.

- DORA Art. 31 (designation of critical ICT third-party providers), the DORA RTS on subcontracting, and RTS 2024/1773 on the contractual policy: not read.
- The Shared Assessments SIG questionnaire (member product) and CAIQ question content: not read.
- France's "cloud au centre" doctrine and the SREN law (where SecNumCloud becomes mandatory for public buyers): not checked.
- The ENISA EUCS certification scheme: status not checked.
- US FedRAMP (including the "20x" lighter path) and state-level procurement rules: not checked.
- Nordic countries other than Finland (Sweden, Norway, Denmark) on cloud and data location: not checked.
- Price lists of ISO 27001 certification bodies: none found. All SOC 2 and ISO cost figures seen came from compliance-software vendors or directories (commentary), so none is cited as fact.
- EU–US Data Privacy Framework adequacy decision (2023/1795) and its role for US sub-processors: not checked.
- Surveys specific to EU buyers of developer tools: none found. ISC2's survey is global and cross-sector.
