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
