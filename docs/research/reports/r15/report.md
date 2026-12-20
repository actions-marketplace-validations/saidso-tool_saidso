# r15: may a third-party tool use the user's own AI subscription (researched in-house, 2026-11-18)

Checks AI providers' published terms on whether a third-party tool may use a user's own subscription, which round 4 had allowed on the owner's account of asking the providers (prompt J1 in `reports/prompts.md`, "Subscription terms research (r15)"; brief `checks/r15/brief.md`; reading in `checks/r15/check.md`). One worker. Every quote was copied from a saved source copy and matched mechanically.

Disclosure: several sources are Anthropic's terms, usage policy and help articles. Anthropic also makes the model that did this research. They are treated like every other source.

- Part JA (J1): may a third-party tool use the user's own AI subscription. 90 quotes.

---
# r15 part JA: may a third-party tool use the user's own AI subscription

Angle J1. All quotes come from the providers' own published terms, policies, help-centre articles and documentation, read from the local copies in `sources/` (fetched 2026-11-18). Each source's date is the one it shows; "undated" means the copy shows none. Binding terms (terms of service, usage policies, product-specific terms) are kept apart from help-centre articles and documentation, which are marked **[help]** or **[docs]**. Quotes already used in earlier rounds are marked "(known)".

Scope note: Anthropic's consumer terms copy is the version for consumers in the EEA and Switzerland (the one a Finnish user accepts), and OpenAI's is the Europe Terms of Use; the US versions were not compared.

## Findings

### Anthropic (Claude Free/Pro/Max/Ultra, Team/Enterprise, Claude Code, Agent SDK)

**Which terms apply.** Claude Code's legal page (undated) puts Free, Pro, Max and Ultra under the Consumer Terms and Team, Enterprise and API users under the Commercial Terms.

**(1) Automated access, third-party clients, credential sharing.**
- Consumer Terms (EEA version, effective Oct 8, 2025) bar automated access except with an API key or explicit permission: Q-JA-7. They bar sharing credentials or the account: Q-JA-8.
- The Usage Policy (effective Nov 12, 2026; applies to all users, consumer and commercial) bars services that route requests through consumer subscriptions or misrepresent the client: Q-JA-10. It also bars getting around the sign-in process: Q-JA-11.
- Claude Code's legal page **[docs, binding by reference: it states which terms govern]** limits OAuth (subscription) authentication to "ordinary use of Claude Code and other native Anthropic applications": Q-JA-1. It bars third-party developers from offering Claude.ai login or routing requests through Free/Pro/Max/Ultra credentials "on behalf of their users": Q-JA-2. It bars collecting or relaying Claude.ai credentials or session tokens: Q-JA-3. It reserves enforcement without notice: Q-JA-5.
- **It does distinguish Anthropic's own agent from other tools.** It explicitly does not prevent "an end user from signing in to the unmodified Claude Code binary with their own Claude subscription": Q-JA-4.
- **Help-centre article "Log in to your Claude account" [help], updated 2026-11-17 ("Updated yesterday" when fetched):** subscription usage is "designed to support ordinary use of native Anthropic applications": Q-JA-17. The "preferred way" for third-party tools, "including open-source projects", is an API key or linked billing: Q-JA-19. Anthropic "may at its discretion allow" paid subscribers with usage credits enabled to use "certain third-party tools", but may charge that use to usage credits rather than to subscription limits: Q-JA-18. Tools that misrepresent their identity or "route third-party traffic against subscription limits" are prohibited: Q-JA-20.

**(2) Running inside Claude Code, headless mode, the Agent SDK, and the plan's quota.**
- Hooks: Claude Code's own hook system includes "prompt" hooks that send a prompt to a Claude model for a single-turn verdict (Q-JA-23, known). That page does not say which credential or quota those calls use: not documented.
- Headless `claude -p` and the Agent SDK on a plan login: the help article "Use the Claude Agent SDK with your Claude plan" **[help]** says that when signed in with a plan, "the Claude Agent SDK and claude -p still draw from your subscription limits" (Q-JA-14). Its June 15, 2026 update says the same for "third-party app usage" (Q-JA-15).
- Limits on scripted use: the legal page says advertised plan limits "assume ordinary, individual usage of Claude Code and the Agent SDK" (Q-JA-6). It does not define "ordinary".
- CI and scripts: Claude Code documents a one-year subscription OAuth token (`claude setup-token`) for "CI pipelines, scripts". The docs say the token "authenticates with your Claude subscription": Q-JA-21. The GitHub Actions page advises an API key for shared secrets "since an OAuth token is tied to the subscription of the person who ran" the setup: Q-JA-22. Bare mode (`--bare`), recommended for scripted calls, "doesn't use your subscription login": Q-JA-24.

**(3) API key required for products; subscription tokens in other applications.**
- The Agent SDK overview **[docs]**: "Unless previously approved", third-party developers may not offer claude.ai login or rate limits "for their products, including agents built on the Claude Agent SDK": Q-JA-13.
- Linked billing (beta) **[help]** lets an app bill a customer's Claude Console organization through OAuth (Q-JA-25). It works only for Console organizations billed directly by Anthropic (Q-JA-26). The article lists Claude subscription plans (Pro, Max, Ultra, Team, Enterprise) among those that cannot be linked. That item contains an HTML entity in the saved copy, so it isn't quoted here.
- **Ambiguous:** a local open-source watcher that calls the user's own `claude` binary (or the Agent SDK) under the user's own plan login fits Q-JA-4 and Q-JA-14/15. It is also a "third-party tool" in the sense of Q-JA-18/19, whose use Anthropic "may at its discretion" allow and may move to usage credits. The pages do not say which applies to a tool that drives the unmodified Claude Code binary for its user. The Agent SDK note (Q-JA-13) concerns developers offering claude.ai login "for their products". It doesn't say whether a free, local, open-source tool counts as a product.

**(4) Changes and enforcement, 2025–2026 (Anthropic's own pages).**
- June 15, 2026: a previously announced change to Agent SDK usage was paused (Q-JA-15). Oct 7, 2026: Max, Ultra and Team plans gained monthly API credits (Q-JA-16), and plan-login SDK use was left unchanged (Q-JA-14).
- Nov 12, 2026: the Usage Policy took effect with the consumer-subscription routing clause (Q-JA-10). Whether that clause is new in this version was not checked: the version history wasn't fetched.
- Around Nov 17, 2026: the login article added the usage-credit rule for third-party tools (Q-JA-18). The earlier wording wasn't fetched.
- Enforcement is reserved "without prior notice" (Q-JA-5). Anthropic's own statement of any enforcement action against named third-party tools: not found in Anthropic's published pages. Press reports of 2026 blocks exist but are secondary and not used.

**(5) Outputs, competing services, benchmarking.**
- Consumer Terms bar using the Services "to develop any products or services that compete with our Services" (Q-JA-9). The Usage Policy bars using outputs "to train an AI model" without authorisation (Q-JA-12). The Commercial Terms bar access "to build a competing product or service" (Q-JA-27, known).
- Benchmarking or publishing evaluations: not found in the Consumer Terms, Commercial Terms or Usage Policy.
- **Ambiguous:** the terms don't say whether a judge that checks a coding agent's work "competes with our Services". Claude Code has its own code review product (r8–r11), but the terms neither define "compete" nor mention evaluation.

### OpenAI (ChatGPT Plus/Pro, Business/Enterprise, Codex)

**(1) Automated access, third-party clients, credential sharing.**
- Europe Terms of Use (updated January 16, 2026) for consumers: no sharing of credentials or making the account available to others (Q-JA-28). No "automatically or programmatically extracting data or Output" (Q-JA-29). No "circumventing any rate limits" (Q-JA-30).
- The Services Agreement (business; updated Dec 1, 2025, effective Jan 1, 2026) bars sharing credentials between users (Q-JA-31, known). It bars circumventing or configuring around Usage Limits (Q-JA-32).
- **Distinction between Codex and other tools:** the Codex app-server documentation **[docs]** says app-server (ChatGPT-login) authentication "has never been permitted for commercial or hosted services" (Q-JA-33, known). Local or open-source applications already using it may continue, with Sign in with ChatGPT recommended instead (Q-JA-34).
- **Sign in with ChatGPT (SIWC) Terms, effective November 4, 2026 (binding; the Service Terms point to them):** these are terms written for third-party apps using a user's ChatGPT account and plan (Q-JA-35). Requirements:
  - requests must come from the user's local runtime or a remote runtime only that user controls (Q-JA-36);
  - requests must be for the authenticated user, with express consent before background use (Q-JA-37);
  - the plan may be used only for the connected app, "not general-purpose API access" (Q-JA-38);
  - users must be able to use their plan without paying the app (Q-JA-39);
  - tokens must be stored locally under the user's control (Q-JA-40).
- The SIWC plan-usage docs **[docs]** cover "open-source and locally hosted apps" (Q-JA-41), which "can request permission to use the user's ChatGPT plan for eligible Responses API requests" (Q-JA-42).
- Client IDs for commercial integrations are "currently offered to a select group of commercial partners" (Q-JA-43). The open-source flow registers a client dynamically.

**(2) Running inside Codex, headless mode, the plan's quota.**
- `codex exec` (non-interactive) "reuses saved CLI authentication by default" (Q-JA-44, known), so a ChatGPT-plan login works for scripted runs.
- The Codex auth docs **[docs]** recommend an API key for "programmatic Codex CLI workflows, such as CI/CD jobs" (Q-JA-45). API-key use is billed at API prices, not from plan credits (Q-JA-46).
- The CI/CD guide **[docs]** calls an API key "the right way to authenticate automation" and allows plan-login automation only as an advanced path (Q-JA-47). It is not for public or open-source repositories (Q-JA-48).
- Hooks: Codex has hooks (known from r8–r11). Whether hooks may call the model on the plan: not found in the terms.

**(3) API key and separate billing; subscription tokens in other apps.** OpenAI is the one provider here that publishes a sanctioned route for a third-party app to use a consumer plan: SIWC plan usage (Q-JA-35 to Q-JA-42), with the conditions above. Outside SIWC, programmatic use is pointed to API keys (Q-JA-45, Q-JA-47).

**(4) Changes, 2025–2026.**
- The SIWC Terms took effect Nov 4, 2026 (Q-JA-35).
- The app-server note restates a past prohibition (Q-JA-33).
- On 2026-10-21 the Usage Policies were updated to "clarify restrictions on using OpenAI models and outputs to train other models" (Q-JA-49). The copy shows "Effective: November 20, 2026", two days after the fetch date.
- Enforcement against named tools: not found in OpenAI's pages.

**(5) Outputs, competing services, benchmarking.**
- Consumers: no "Using Output to develop models that compete with OpenAI" (Q-JA-50). Business: the same, except a Permitted Exception (Q-JA-51, known).
- The Usage Policies (effective Nov 20, 2026) bar supplying training material or signals for substitute models (Q-JA-52), "including labels, scores, rankings" (Q-JA-53). This applies "when outputs from product use or evaluation are later used" for training (Q-JA-54).
- They **expressly allow** "model evaluation and benchmarking" (Q-JA-55).
- **Ambiguous:** a judge's verdicts are "labels, scores" in form. Q-JA-53/54 restrict them only if they are used to train a model meant as an alternative to OpenAI's models.

### Google (Gemini, Gemini CLI, Gemini Code Assist, Antigravity)

**(1) Automated access, third-party clients.**
- Gemini CLI's terms page **[docs; the binding terms depend on the sign-in method]**: "Directly accessing the services powering Gemini CLI ... using third-party software, tools, or services ... is a violation of applicable terms and policies" (Q-JA-56), and "may be grounds for suspension or termination" (Q-JA-57). Which terms apply depends on the login (Q-JA-58).
- The FAQ **[docs]** names the supported route: "a Vertex AI or Google AI Studio API key" (Q-JA-59).
- The Antigravity Additional Terms (undated; binding) bar using the Service "in connection with products not provided by us" (Q-JA-60). Using third-party tools with Antigravity OAuth "is a breach of this Agreement" (Q-JA-61).
- Google Terms of Service (effective July 30, 2026) bar automated access only where it goes against robots.txt-style machine-readable instructions (Q-JA-62).

**(2) Running inside Gemini CLI on the plan's quota.**
- The Gemini CLI quota page **[docs]** gives Google-account sign-ins a daily request cap, e.g. "1000 maximum model requests / user / day" for Code Assist for individuals (Q-JA-63).
- Gemini CLI has hooks and a headless mode (known from r8–r11). Whether a tool may run Gemini CLI headless (`--prompt`, `--acp`) from another process on a Google-account login: **not answered.** A user asked exactly this in Google's discussion thread on 2026-06-24 (Q-JA-64; a user's question, not Google's); the saved copy shows no maintainer reply.

**(3) API key required.** Yes for third-party coding agents (Q-JA-59). Third-party use of Gemini CLI OAuth is prohibited (Q-JA-56).

**(4) Changes and enforcement.** On Feb 27, 2026 a Gemini CLI maintainer reported Antigravity bans for "the use of 3rd party tools or proxies to access Antigravity resources and quotas" (Q-JA-65). These "also blocked access to Gemini CLI and Gemini Code Assist" (Q-JA-66). A second violation leads to a permanent ban (Q-JA-67). This is a maintainer's post in Google's official repository, not a terms document.

**(5) Outputs, competing services.**
- Google Terms of Service: no "using AI-generated content from our services to develop machine learning models or related AI technology" (Q-JA-68).
- Generative AI Additional Terms (last modified Aug 9, 2023): "You may not use the Services to develop machine learning models or related technology" (Q-JA-69).
- Gemini API Terms (effective March 23, 2026): no developing "models that compete with the Services" (Q-JA-70).
- Benchmarking: not found.
- **Ambiguous:** "related AI technology" / "related technology" is undefined. These terms don't say whether an AI judge service built with Gemini's help falls under it.

### GitHub Copilot

**(1) Automated access, third-party clients, credentials.**
- Copilot for individuals is governed by Section J of the GitHub Terms of Service (Q-JA-71). Business and Enterprise use the Generative AI Services Terms (Q-JA-72, known).
- GitHub ToS (effective April 27, 2026): one person per login (Q-JA-73). Machine accounts are allowed for automated tasks (Q-JA-74). Excessive API requests can lead to suspension (Q-JA-75).
- The Acceptable Use Policies bar "excessive automated bulk activity" (Q-JA-76).
- A restriction on using Copilot through third-party clients: not found in the ToS, the AUP or the Generative AI Services Terms.

**(2)/(3) Third-party apps on the user's Copilot plan.**
- GitHub supports this directly. The Copilot SDK **[docs]** bills "each prompt being counted towards your usage allowance" (Q-JA-77). It accepts user tokens from an app's GitHub OAuth app (Q-JA-78) and per-session tokens in multi-user server mode (Q-JA-79).
- On January 16, 2026 GitHub announced official support for using Copilot Pro, Pro+, Business or Enterprise subscriptions in OpenCode, a third-party open-source agent (Q-JA-80), "through a formal partnership" (Q-JA-81).

**(4) Changes.**
- Usage-based billing on GitHub AI Credits for all plans from June 1, 2026 (Q-JA-82).
- The OpenCode support of Jan 16, 2026 (Q-JA-80).
- Enforcement against third-party tools: not found.

**(5) Outputs, competing, benchmarking.** Not found in Section J, the Generative AI Services Terms or the AUP. Section J governs data use for training and output responsibility, not competing use.

### Cursor

**(1) Automated access, third-party clients, credentials.**
- Terms of Service (last updated September 3, 2026): no renting, leasing, lending or selling the Service (Q-JA-83). No harvesting, scraping or extracting data (Q-JA-84). The user is responsible for the account and password (Q-JA-85).
- A rule on third-party clients or automated access as such: not found.

**(2)/(3) Scripted use on the plan.**
- The Cursor SDK **[docs]**: "User API keys bill to that user's plan" (Q-JA-86). SDK runs follow "the same pricing, request pools" as the IDE (Q-JA-87). Cursor's own "API key" is tied to the Cursor plan, unlike a model provider's API key.
- Team admins can turn off headless CLI mode, which Cursor calls "a usage policy, not a security boundary" (Q-JA-88).

**(4) Changes.** Not found beyond the terms' update date.

**(5) Outputs, competing, benchmarking.**
- No using the Service or Suggestions "to develop or train a model that is competitive with the Service" (Q-JA-89).
- Benchmark results may be given to third parties only with enough information for others to repeat the tests (Q-JA-90). This is the only benchmarking clause found among the five providers.

## Summary table

| Provider / plan | (1) Automated or third-party access to the subscription | (2) Scripted use of the provider's own agent on the plan | (3) Plan login inside another app | (4) Changes or enforcement 2025–26 | (5) Competing use, training, benchmarking |
|---|---|---|---|---|---|
| Anthropic consumer (Free/Pro/Max/Ultra) | Bot/script access barred except via API key or explicit permission (Q-JA-7); routing through consumer subscriptions barred (Q-JA-10) | `claude -p` and the Agent SDK draw from plan limits (Q-JA-14) [help]; limits assume "ordinary, individual usage" (Q-JA-6); CI token documented (Q-JA-21) | Third-party apps may not offer Claude.ai login (Q-JA-2, Q-JA-13); unmodified Claude Code binary allowed (Q-JA-4); third-party tools may be charged to usage credits (Q-JA-18) [help] | June 2026 pause (Q-JA-15); Oct 2026 API credits (Q-JA-16); usage-credit rule (Q-JA-18); enforcement reserved (Q-JA-5) | Competing products barred (Q-JA-9); training on outputs barred (Q-JA-12); benchmarking not found |
| Anthropic Team/Enterprise | OAuth "for purchasers of ... Team, and Enterprise" for native apps (Q-JA-1); same Usage Policy (Q-JA-10) | Same help article (Q-JA-14); setup-token covers Team/Enterprise (Q-JA-21) | Same as consumer (Q-JA-2) | Same as consumer (Q-JA-16) | Competing product barred (Q-JA-27); benchmarking not found |
| OpenAI consumer (Plus/Pro) | Programmatic extraction of Output barred (Q-JA-29); no circumventing rate limits (Q-JA-30) | `codex exec` uses saved login (Q-JA-44); API key recommended for automation (Q-JA-45, Q-JA-47) | Allowed through SIWC, under conditions (Q-JA-35 to Q-JA-40); app-server login never for commercial or hosted use (Q-JA-33) | SIWC Terms effective Nov 4, 2026 (Q-JA-35); Usage Policies update (Q-JA-49) | Competing models barred (Q-JA-50); training signals barred (Q-JA-52, Q-JA-53); evaluation and benchmarking allowed (Q-JA-55) |
| OpenAI Business/Enterprise | No credential sharing (Q-JA-31); no configuring around Usage Limits (Q-JA-32) | Plan-login CI only on trusted private infrastructure (Q-JA-47, Q-JA-48) | SIWC open-source flow documented (Q-JA-41); commercial client IDs by selection (Q-JA-43) | not found | Competing models barred except Permitted Exception (Q-JA-51) |
| Google consumer (Code Assist individuals, AI Pro/Ultra), Antigravity | Third-party use of Gemini CLI OAuth is a violation (Q-JA-56); Antigravity bars use "in connection with products not provided by us" (Q-JA-60) | Daily cap per Google-account login (Q-JA-63); calling Gemini CLI from another process unanswered (Q-JA-64) | Not allowed; use an API key (Q-JA-59) | Bans in Feb 2026 also cut Gemini CLI access (Q-JA-65, Q-JA-66) | ML development using outputs barred (Q-JA-68, Q-JA-69); benchmarking not found |
| Google business (Code Assist Standard/Enterprise, Vertex) | Governed by Google Cloud terms (Q-JA-58); not checked | not documented | API key is the supported route (Q-JA-59) | not found | Gemini API: no competing models (Q-JA-70); Cloud terms not checked |
| GitHub Copilot (all plans) | One person per login (Q-JA-73); no excessive automated bulk activity (Q-JA-76); third-party client rule not found | SDK prompts count toward the allowance (Q-JA-77) | Officially supported: SDK with user OAuth tokens (Q-JA-78), OpenCode partnership (Q-JA-80) | OpenCode support Jan 2026 (Q-JA-80); AI Credits billing June 2026 (Q-JA-82) | not found |
| Cursor | No renting or selling the Service (Q-JA-83); no scraping (Q-JA-84); third-party client rule not found | SDK and CLI with a user API key bill the user's plan (Q-JA-86, Q-JA-87) | Via the Cursor SDK and user API key (Q-JA-86) | not found | No competitive model (Q-JA-89); benchmark disclosure condition (Q-JA-90) |

## What this means

- **No provider gives a blanket yes, and the five differ sharply.**
  - GitHub openly supports third-party apps on a user's Copilot plan (SDK, OpenCode partnership).
  - OpenAI has a written permission with conditions: the SIWC Terms for local and open-source apps (user's own runtime, consent for background use, no charge, tokens stored locally). For commercial or hosted apps it has a partner waitlist.
  - Cursor bills SDK and CLI use with a user's Cursor key to that user's plan.
  - Google forbids third-party use of its consumer OAuth outright, and has banned accounts for it.
  - Anthropic forbids third-party apps from offering Claude.ai login or relaying credentials. It allows the user's own unmodified Claude Code binary on their plan, and reserves the right to charge other third-party tools to usage credits.
- **The common belief that "the providers confirmed it" doesn't hold as a general statement.** The published terms don't confirm it for Google. For Anthropic they leave it at Anthropic's discretion, and for OpenAI they attach conditions. Each answer depends on how the tool touches the model:
  - driving the provider's own agent binary as that user;
  - using the provider's sanctioned third-party sign-in;
  - or reusing the agent's OAuth token, which is forbidden by Anthropic (Q-JA-3), Google (Q-JA-56) and, outside SIWC, OpenAI (Q-JA-33).
- **Scripted use of the provider's own agent on a plan is documented, but with hedges.**
  - Anthropic: `claude -p` and the Agent SDK draw from plan limits [help] and a CI token exists, but limits "assume ordinary, individual usage".
  - OpenAI: `codex exec` reuses the plan login, but the docs call an API key "the right way" for automation.
  - Google: whether calling Gemini CLI headless from another tool counts as third-party use is an open public question with no published answer.
- **Several key statements sit in help articles and docs, not in the terms, and some were updated within the last two weeks.** Anthropic's usage-credit rule was updated around Nov 17, 2026, the Usage Policy took effect Nov 12, 2026, and OpenAI's SIWC Terms took effect Nov 4, 2026. Anthropic's two help articles also read differently:
  - Q-JA-15: third-party app usage "still draw[s] from your subscription limits";
  - Q-JA-18: Anthropic may draw third-party tool use "from usage credits".
- **On the judge:** none of the providers' terms reviewed here forbids evaluating a coding agent's output as such, and OpenAI expressly allows "model evaluation and benchmarking". Restrictions concern using outputs to train or develop competing models: OpenAI names "labels, scores, rankings", and Google bars "related AI technology". Only Cursor restricts publishing benchmarks.

## Quote table

| Q-JA-1 | Anthropic OAuth is for native apps | is intended exclusively for purchasers of Claude Free, Pro, Max, Ultra, Team, and Enterprise subscription plans and is designed to support ordinary use of Claude Code and other native Anthropic applications | code.claude.com_docs_en_legal_and_compliance.md | https://code.claude.com/docs/en/legal-and-compliance.md |
| Q-JA-2 | No third-party Claude.ai login or plan routing | Anthropic does not permit third-party developers to offer Claude.ai login into their own applications, or to route requests through Free, Pro, Max, or Ultra plan credentials on behalf of their users. | code.claude.com_docs_en_legal_and_compliance.md | https://code.claude.com/docs/en/legal-and-compliance.md |
| Q-JA-3 | No collecting or relaying credentials | developers may not collect, store, or intermediate Claude.ai credentials or session tokens — sign-in to a Claude account must complete through Anthropic's own flow. | code.claude.com_docs_en_legal_and_compliance.md | https://code.claude.com/docs/en/legal-and-compliance.md |
| Q-JA-4 | Own subscription in unmodified Claude Code allowed | Nor does it prevent an end user from signing in to the unmodified Claude Code binary with their own Claude subscription, including where a platform hosts Claude Code | code.claude.com_docs_en_legal_and_compliance.md | https://code.claude.com/docs/en/legal-and-compliance.md |
| Q-JA-5 | Enforcement without notice | Anthropic reserves the right to take measures to enforce these restrictions and may do so without prior notice. | code.claude.com_docs_en_legal_and_compliance.md | https://code.claude.com/docs/en/legal-and-compliance.md |
| Q-JA-6 | Plan limits assume ordinary use | Advertised usage limits for Pro, Max, and Ultra plans assume ordinary, individual usage of Claude Code and the Agent SDK. | code.claude.com_docs_en_legal_and_compliance.md | https://code.claude.com/docs/en/legal-and-compliance.md |
| Q-JA-7 | Consumer terms: no automated access without API key | Except when you are accessing our Services via an Anthropic API Key or where we otherwise explicitly permit it, to access the Services through automated or non-human means, whether through a bot, script, or otherwise. | anthropic.com_legal_consumer_terms | https://www.anthropic.com/legal/consumer-terms |
| Q-JA-8 | Consumer terms: no credential sharing | You may not share your Account login information, Anthropic API key, or Account credentials with anyone else or make your Account available to anyone else. | anthropic.com_legal_consumer_terms | https://www.anthropic.com/legal/consumer-terms |
| Q-JA-9 | Consumer terms: no competing products | To develop any products or services that compete with our Services, including to develop or train any artificial intelligence or machine learning algorithms or models or resell the Services. | anthropic.com_legal_consumer_terms | https://www.anthropic.com/legal/consumer-terms |
| Q-JA-10 | AUP: no routing through consumer subscriptions | Resell, proxy, or otherwise provide access to Claude through unauthorized means, including services that route requests through consumer subscriptions or misrepresent the product or client being used | anthropic.com_legal_aup | https://www.anthropic.com/legal/aup |
| Q-JA-11 | AUP: no circumventing sign-in | Intentionally bypass or interfere with capabilities, restrictions, or guardrails established within our products, including by circumvention of the account sign-up or log-in process | anthropic.com_legal_aup | https://www.anthropic.com/legal/aup |
| Q-JA-12 | AUP: no training on outputs | Use outputs to train an AI model (e.g., “model scraping” or “model distillation”) without prior authorization from Anthropic | anthropic.com_legal_aup | https://www.anthropic.com/legal/aup |
| Q-JA-13 | Agent SDK: no claude.ai login for third-party products | Unless previously approved, Anthropic does not allow third party developers to offer claude.ai login or rate limits for their products, including agents built on the Claude Agent SDK. | platform.claude.com_docs_en_agent_sdk_overview.md | https://platform.claude.com/docs/en/agent-sdk/overview.md |
| Q-JA-14 | SDK and claude -p on plan draw plan limits | Nothing changes for your plan: when you’re signed in with your Claude plan, the Claude Agent SDK and claude -p still draw from your subscription limits. | support.claude.com_en_articles_15036540 | https://support.claude.com/en/articles/15036540 |
| Q-JA-15 | June 2026 change paused | Update June 15, 2026: We’ve paused the previously-announced changes to Claude Agent SDK usage. For now, nothing has changed: Claude Agent SDK, claude -p , and third-party app usage still draw from your subscription limits. | support.claude.com_en_articles_15036540 | https://support.claude.com/en/articles/15036540 |
| Q-JA-16 | Oct 2026 monthly API credits | Update October 7, 2026: Claude Max, Ultra, and Team plans now include monthly API credits | support.claude.com_en_articles_15036540 | https://support.claude.com/en/articles/15036540 |
| Q-JA-17 | Subscription usage is for native apps | Subscription plans can only be used by subscribers, and the usage included in these plans is designed to support ordinary use of native Anthropic applications, including the Claude web, desktop, and mobile applications and Claude Code. | support.claude.com_en_articles_13189465_log_in_to_your_claude_account | https://support.claude.com/en/articles/13189465-log-in-to-your-claude-account |
| Q-JA-18 | Third-party tools may be drawn from usage credits | Anthropic may at its discretion allow paid subscribers who have enabled usage credits to use certain third-party tools to access Anthropic services included in paid subscription plans, but reserves the right to draw use of such third-party tools from usage credits rather than subscription limits. | support.claude.com_en_articles_13189465_log_in_to_your_claude_account | https://support.claude.com/en/articles/13189465-log-in-to-your-claude-account |
| Q-JA-19 | Preferred route for third-party tools is API key | The preferred way to access Anthropic services using third-party software, tools, or services (“third-party tools”), including open-source projects, is through API key authentication through Claude Console or a supported cloud provider, or through linked billing in apps that offer it. | support.claude.com_en_articles_13189465_log_in_to_your_claude_account | https://support.claude.com/en/articles/13189465-log-in-to-your-claude-account |
| Q-JA-20 | Misrepresenting tools prohibited | Use of third-party tools that misrepresent their identity to Anthropic’s servers, attempt to route third-party traffic against subscription limits, or otherwise violate applicable terms or policies is prohibited and such use may be enforced against. | support.claude.com_en_articles_13189465_log_in_to_your_claude_account | https://support.claude.com/en/articles/13189465-log-in-to-your-claude-account |
| Q-JA-21 | CI token uses the subscription | This token authenticates with your Claude subscription and requires a Pro, Max, Ultra, Team, or Enterprise plan. | code.claude.com_docs_en_authentication.md | https://code.claude.com/docs/en/authentication.md |
| Q-JA-22 | OAuth token tied to one person's subscription | since an OAuth token is tied to the subscription of the person who ran | code.claude.com_docs_en_github_actions.md | https://code.claude.com/docs/en/github-actions.md |
| Q-JA-23 | Prompt hooks call a Claude model (known) | send a prompt to a Claude model for single-turn evaluation. The model returns its decision as JSON. | code.claude.com_docs_en_hooks.md | https://code.claude.com/docs/en/hooks.md |
| Q-JA-24 | Bare mode skips subscription login (known) | because bare mode doesn't use your subscription login | code.claude.com_docs_en_headless.md | https://code.claude.com/docs/en/headless.md |
| Q-JA-25 | Linked billing via OAuth | A customer links its Claude Console organization to your platform using OAuth instead of pasting in an API key. | support.claude.com_en_articles_18467110 | https://support.claude.com/en/articles/18467110 |
| Q-JA-26 | Linked billing only for direct Console orgs | Linked billing works only for customers whose Claude Console organization is billed directly by Anthropic. | support.claude.com_en_articles_18467110 | https://support.claude.com/en/articles/18467110 |
| Q-JA-27 | Commercial terms: no competing product (known) | Customer may not and must not attempt to (a) access the Services to build a competing product or service, including to train competing AI models or resell the Services except as expressly approved by Anthropic | anthropic.com_legal_commercial_terms | https://www.anthropic.com/legal/commercial-terms |
| Q-JA-28 | OpenAI: no credential sharing | You may not share your account credentials or make your account available to anyone else and are responsible for all activities that occur under your account. | openai.com_policies_eu_terms_of_use_ | https://openai.com/policies/eu-terms-of-use/ |
| Q-JA-29 | OpenAI: no programmatic extraction | Automatically or programmatically extracting data or Output (defined below). | openai.com_policies_eu_terms_of_use_ | https://openai.com/policies/eu-terms-of-use/ |
| Q-JA-30 | OpenAI: no circumventing rate limits | Interfering with or disrupting our Services, including circumventing any rate limits or restrictions or bypassing any protective measures or safety mitigations we put on our Services. | openai.com_policies_eu_terms_of_use_ | https://openai.com/policies/eu-terms-of-use/ |
| Q-JA-31 | Business: no credential sharing (known) | Customer will not share Account access credentials or individual login credentials between multiple users. | openai.com_policies_services_agreement_ | https://openai.com/policies/services-agreement/ |
| Q-JA-32 | Business: no avoiding Usage Limits | violate or circumvent Usage Limits or otherwise configure the Services to avoid Usage Limits. | openai.com_policies_services_agreement_ | https://openai.com/policies/services-agreement/ |
| Q-JA-33 | App-server login never for commercial/hosted (known) | App-server authentication has never been permitted for commercial or hosted services. | learn.chatgpt.com_docs_app_server.md | https://learn.chatgpt.com/docs/app-server.md |
| Q-JA-34 | Local/OSS app-server use may continue | If you’ve built a local or open-source application using Codex app-server authentication, you can continue using it, though we recommend migrating to Sign in with ChatGPT | learn.chatgpt.com_docs_app_server.md | https://learn.chatgpt.com/docs/app-server.md |
| Q-JA-35 | SIWC lets apps use the user's account | SIWC lets users connect their ChatGPT accounts and, where enabled and otherwise eligible, use that connection to power features or perform actions in your app. | openai.com_policies_sign_in_with_chatgpt_terms_ | https://openai.com/policies/sign-in-with-chatgpt-terms/ |
| Q-JA-36 | SIWC: user-controlled runtime only | Requests must originate from the user’s local runtime or a remote runtime only that user controls. | openai.com_policies_sign_in_with_chatgpt_terms_ | https://openai.com/policies/sign-in-with-chatgpt-terms/ |
| Q-JA-37 | SIWC: consent for background use | Requests must be for the authenticated user and arise from their activity or expressly authorized automations or background processes. Obtain express consent before background use. | openai.com_policies_sign_in_with_chatgpt_terms_ | https://openai.com/policies/sign-in-with-chatgpt-terms/ |
| Q-JA-38 | SIWC: connected app only | Use the user’s plan only for the application they connected. Do not provide general-purpose API access for other tools or unrelated requests. | openai.com_policies_sign_in_with_chatgpt_terms_ | https://openai.com/policies/sign-in-with-chatgpt-terms/ |
| Q-JA-39 | SIWC: no charge | Users must be able to use their ChatGPT plan through SIWC without paying you or upgrading to a paid version of your application. | openai.com_policies_sign_in_with_chatgpt_terms_ | https://openai.com/policies/sign-in-with-chatgpt-terms/ |
| Q-JA-40 | SIWC: tokens stored locally | Any persistent storage of Authentication Tokens must be local and under the user’s control, not in a remote or managed environment. | openai.com_policies_sign_in_with_chatgpt_terms_ | https://openai.com/policies/sign-in-with-chatgpt-terms/ |
| Q-JA-41 | SIWC plan usage for OSS and local apps | These docs explain ChatGPT plan usage for open-source and locally hosted apps. | developers.openai.com_siwc_token_sharing_open_source.md | https://developers.openai.com/siwc/token-sharing-open-source.md |
| Q-JA-42 | OSS app may use the user's plan | your open-source app can request permission to use the user’s ChatGPT plan for eligible Responses API requests. | developers.openai.com_siwc_token_sharing_open_source.md | https://developers.openai.com/siwc/token-sharing-open-source.md |
| Q-JA-43 | Commercial SIWC by selection | Sign in with ChatGPT is currently offered to a select group of commercial partners. | developers.openai.com_siwc_request_client_id.md | https://developers.openai.com/siwc/request-client-id.md |
| Q-JA-44 | codex exec reuses saved login (known) | `codex exec` reuses saved CLI authentication by default. | learn.chatgpt.com_docs_non_interactive_mode.md | https://learn.chatgpt.com/docs/non-interactive-mode.md |
| Q-JA-45 | API key for programmatic Codex | Use API key authentication for programmatic Codex CLI workflows, such as CI/CD jobs. | developers.openai.com_codex_auth.md | https://developers.openai.com/codex/auth.md |
| Q-JA-46 | API key bills at API prices | When you sign in with an API key, Codex uses standard API pricing instead of included ChatGPT plan credits. | developers.openai.com_codex_auth.md | https://developers.openai.com/codex/auth.md |
| Q-JA-47 | Automation should use an API key | The right way to authenticate automation is with an API key. Use this guide only if you specifically need to run the workflow as your Codex account. | developers.openai.com_codex_auth_ci_cd_auth.md | https://developers.openai.com/codex/auth/ci-cd-auth.md |
| Q-JA-48 | Not for public or OSS repos | Do not use this workflow for public or open-source repositories. | developers.openai.com_codex_auth_ci_cd_auth.md | https://developers.openai.com/codex/auth/ci-cd-auth.md |
| Q-JA-49 | Usage Policies change on training | 2026-10-21: We’ve updated our Usage Policies to clarify restrictions on using OpenAI models and outputs to train other models. | openai.com_policies_usage_policies_ | https://openai.com/policies/usage-policies/ |
| Q-JA-50 | OpenAI: no competing models | Using Output to develop models that compete with OpenAI. | openai.com_policies_eu_terms_of_use_ | https://openai.com/policies/eu-terms-of-use/ |
| Q-JA-51 | Business: competing models except exception (known) | except for a Permitted Exception, use Output to develop artificial intelligence models that compete with OpenAI’s products and services | openai.com_policies_services_agreement_ | https://openai.com/policies/services-agreement/ |
| Q-JA-52 | No training signals for substitutes | You must not use OpenAI models or their outputs to generate, prepare, select, or supply training material or signals for models that are intended as alternatives to or substitutes for OpenAI models or services. | openai.com_policies_usage_policies_ | https://openai.com/policies/usage-policies/ |
| Q-JA-53 | Includes labels and scores | Providing feedback used in training, including labels, scores, rankings, preferences, rewards, or corrections. | openai.com_policies_usage_policies_ | https://openai.com/policies/usage-policies/ |
| Q-JA-54 | Applies to evaluation outputs later used | They also apply when outputs from product use or evaluation are later used or supplied for those training purposes. | openai.com_policies_usage_policies_ | https://openai.com/policies/usage-policies/ |
| Q-JA-55 | Evaluation and benchmarking allowed | You may use OpenAI models for research, software development, model evaluation and benchmarking, and product development, within these boundaries. | openai.com_policies_usage_policies_ | https://openai.com/policies/usage-policies/ |
| Q-JA-56 | Gemini CLI OAuth in third-party tools is a violation | Directly accessing the services powering Gemini CLI (for example, the Gemini Code Assist service) using third-party software, tools, or services (for example, using OpenClaw with Gemini CLI OAuth) is a violation of applicable terms and policies. | raw.githubusercontent.com_google_gemini_gemini_cli_main_docs_resources_tos_privacy.md | https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/resources/tos-privacy.md |
| Q-JA-57 | Suspension possible | Such actions may be grounds for suspension or termination of your account. | raw.githubusercontent.com_google_gemini_gemini_cli_main_docs_resources_tos_privacy.md | https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/resources/tos-privacy.md |
| Q-JA-58 | Terms depend on the service | When you use Gemini CLI to access or use Google’s services, the Terms of Service and Privacy Notices applicable to those services apply to such access and use. | raw.githubusercontent.com_google_gemini_gemini_cli_main_docs_resources_tos_privacy.md | https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/resources/tos-privacy.md |
| Q-JA-59 | Third-party agents should use an API key | If you would like to use a third-party coding agent with Gemini, the supported and secure method is to use a Vertex AI or Google AI Studio API key. | raw.githubusercontent.com_google_gemini_gemini_cli_main_docs_resources_faq.md | https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/resources/faq.md |
| Q-JA-60 | Antigravity: not with others' products | This includes, but is not limited to, using the Service in connection with products not provided by us. | antigravity.google_terms | https://antigravity.google/terms |
| Q-JA-61 | Antigravity OAuth in third-party tools is a breach | Using third party software, tools, or services to access the Service (e.g. using OpenClaw with Antigravity OAuth) is a breach of this Agreement. | antigravity.google_terms | https://antigravity.google/terms |
| Q-JA-62 | Google ToS automated access rule | using automated means to access content from any of our services in violation of the machine-readable instructions on our web pages | policies.google.com_terms_hl_en | https://policies.google.com/terms?hl=en |
| Q-JA-63 | Daily cap for Google-account login | 1000 maximum model requests / user / day | raw.githubusercontent.com_google_gemini_gemini_cli_main_docs_resources_quota_and_pricing.md | https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/resources/quota-and-pricing.md |
| Q-JA-64 | Open question on headless calls (user) | Can you explain if using Gemini CLI with --acp or --prompt or Antigravity CLI with --prompt called from another process/tool is the violation? | github.com_google_gemini_gemini_cli_discussions_20632 | https://github.com/google-gemini/gemini-cli/discussions/20632 |
| Q-JA-65 | Bans for third-party tools (maintainer) | These were the result of a series of Antigravity bans rolled out to address violations of the Antigravity Terms of Service (ToS), specifically the use of 3rd party tools or proxies to access Antigravity resources and quotas. | github.com_google_gemini_gemini_cli_discussions_20632 | https://github.com/google-gemini/gemini-cli/discussions/20632 |
| Q-JA-66 | Bans blocked Gemini CLI too | Because of the backend layer where abuse prevention occurs, bans for Antigravity usage also blocked access to Gemini CLI and Gemini Code Assist | github.com_google_gemini_gemini_cli_discussions_20632 | https://github.com/google-gemini/gemini-cli/discussions/20632 |
| Q-JA-67 | Second violation permanent | If an account is flagged for a second violation of ToS, it will be permanently banned. | github.com_google_gemini_gemini_cli_discussions_20632 | https://github.com/google-gemini/gemini-cli/discussions/20632 |
| Q-JA-68 | Google ToS: no ML development from outputs | using AI-generated content from our services to develop machine learning models or related AI technology | policies.google.com_terms_hl_en | https://policies.google.com/terms?hl=en |
| Q-JA-69 | GenAI terms: no ML development | You may not use the Services to develop machine learning models or related technology. | policies.google.com_terms_generative_ai_hl_en | https://policies.google.com/terms/generative-ai?hl=en |
| Q-JA-70 | Gemini API: no competing models | You may not use the Services to develop models that compete with the Services | ai.google.dev_gemini_api_terms | https://ai.google.dev/gemini-api/terms |
| Q-JA-71 | Copilot governed by ToS Section J | For all other GitHub Copilot users, your use of GitHub Copilot is governed by Section J (AI Features) of the GitHub Terms of Service | docs.github.com_en_site_policy_github_terms_github_terms_for_additional_products_and_features | https://docs.github.com/en/site-policy/github-terms/github-terms-for-additional-products-and-features |
| Q-JA-72 | Business: GenAI Services Terms (known) | Your use of Generative AI Services is subject to the Acceptable Use Policies, the AI Code of Conduct, and the Required Mitigations. | assets.ctfassets.net_8aevphvgewt8_5M04RGwkRts1Pj4vUIWGlp_0bd045a49674bcfe2fa0b9b692998e71_GitHub_Generative_AI_Services_ | https://assets.ctfassets.net/8aevphvgewt8/5M04RGwkRts1Pj4vUIWGlp/0bd045a49674bcfe2fa0b9b692998e71/GitHub_Generative_AI_Services_Terms_-_2026_03_05_-_FINAL.pdf |
| Q-JA-73 | One person per login | Your login may only be used by one person — i.e., a single login may not be shared by multiple people. | docs.github.com_en_site_policy_github_terms_github_terms_of_service | https://docs.github.com/en/site-policy/github-terms/github-terms-of-service |
| Q-JA-74 | Machine accounts allowed | A machine account is used exclusively for performing automated tasks. | docs.github.com_en_site_policy_github_terms_github_terms_of_service | https://docs.github.com/en/site-policy/github-terms/github-terms-of-service |
| Q-JA-75 | Excessive API use may be suspended | Abuse or excessively frequent requests to GitHub via the API may result in the temporary or permanent suspension of your Account | docs.github.com_en_site_policy_github_terms_github_terms_of_service | https://docs.github.com/en/site-policy/github-terms/github-terms-of-service |
| Q-JA-76 | No excessive automated bulk activity | using our servers for any form of excessive automated bulk activity, to place undue burden on our servers through automated means | docs.github.com_en_site_policy_acceptable_use_policies_github_acceptable_use_policies | https://docs.github.com/en/site-policy/acceptable-use-policies/github-acceptable-use-policies |
| Q-JA-77 | Copilot SDK bills the allowance | Billing for the Microsoft Copilot SDK is based on the same model as the Copilot CLI, with each prompt being counted towards your usage allowance. | raw.githubusercontent.com_github_copilot_sdk_main_README.md | https://raw.githubusercontent.com/github/copilot-sdk/main/README.md |
| Q-JA-78 | SDK takes users' OAuth tokens | Pass user tokens from your GitHub OAuth app | raw.githubusercontent.com_github_copilot_sdk_main_README.md | https://raw.githubusercontent.com/github/copilot-sdk/main/README.md |
| Q-JA-79 | Per-session identity in server mode | For multi-user server mode, pass a per-session `gitHubToken` so each session runs with the correct GitHub identity | raw.githubusercontent.com_github_copilot_sdk_main_docs_auth_README.md | https://raw.githubusercontent.com/github/copilot-sdk/main/docs/auth/README.md |
| Q-JA-80 | Copilot subscription in OpenCode | GitHub is officially supporting using your Copilot Pro, Pro+, Business, or Enterprise subscription with OpenCode. | github.blog_changelog_2026_01_16_github_copilot_now_supports_opencode_ | https://github.blog/changelog/2026-01-16-github-copilot-now-supports-opencode/ |
| Q-JA-81 | Formal partnership | GitHub Copilot now fully supports authentication with OpenCode through a formal partnership | github.blog_changelog_2026_01_16_github_copilot_now_supports_opencode_ | https://github.blog/changelog/2026-01-16-github-copilot-now-supports-opencode/ |
| Q-JA-82 | AI Credits billing from June 2026 | As of June 1, all Copilot plans bill based on GitHub AI Credits consumed. | github.blog_changelog_2026_06_01_updates_to_github_copilot_billing_and_plans_ | https://github.blog/changelog/2026-06-01-updates-to-github-copilot-billing-and-plans/ |
| Q-JA-83 | Cursor: no renting or selling | rent, lease, lend, or sell the Service | cursor.com_terms_of_service | https://cursor.com/terms-of-service |
| Q-JA-84 | Cursor: no scraping | harvest, scrape, or extract data from the Service | cursor.com_terms_of_service | https://cursor.com/terms-of-service |
| Q-JA-85 | Cursor: account responsibility | You are solely responsible for maintaining the confidentiality of your account and password, and you accept responsibility for all activities that occur under your account. | cursor.com_terms_of_service | https://cursor.com/terms-of-service |
| Q-JA-86 | Cursor SDK bills user plan | Service account API keys bill to the team that owns the service account. User API keys bill to that user's plan. | cursor.com_docs_sdk_typescript.md | https://cursor.com/docs/sdk/typescript.md |
| Q-JA-87 | SDK same pools as IDE | SDK runs follow the same pricing, request pools, and Privacy Mode rules as runs from the IDE and Cloud Agents. | cursor.com_docs_sdk_typescript.md | https://cursor.com/docs/sdk/typescript.md |
| Q-JA-88 | Headless toggle is a usage policy | Treat the setting as a usage policy, not a security boundary | cursor.com_docs_cli_headless.md | https://cursor.com/docs/cli/headless.md |
| Q-JA-89 | Cursor: no competitive model | use the Service or any Suggestions to develop or train a model that is competitive with the Service, or engage in model extraction or theft attacks | cursor.com_terms_of_service | https://cursor.com/terms-of-service |
| Q-JA-90 | Cursor: benchmark disclosure condition | provide to any third party the results of any benchmark tests of the Service, unless you include all necessary information for others to replicate the tests | cursor.com_terms_of_service | https://cursor.com/terms-of-service |

## New primary sources

- Anthropic, Consumer Terms of Service (EEA/Switzerland version), effective Oct 8, 2025, https://www.anthropic.com/legal/consumer-terms
- Anthropic, Usage Policy, effective Nov 12, 2026, https://www.anthropic.com/legal/aup
- Anthropic, Claude Code docs "Legal and compliance", undated, https://code.claude.com/docs/en/legal-and-compliance.md
- Anthropic, Claude Code docs "Authentication", undated, https://code.claude.com/docs/en/authentication.md
- Anthropic, Claude Code docs "GitHub Actions", undated, https://code.claude.com/docs/en/github-actions.md
- Anthropic, Agent SDK overview, undated, https://platform.claude.com/docs/en/agent-sdk/overview.md
- Anthropic Help Center, "Use the Claude Agent SDK with your Claude plan", updates of June 15 and Oct 7, 2026, https://support.claude.com/en/articles/15036540
- Anthropic Help Center, "Log in to your Claude account", updated about 2026-11-17, https://support.claude.com/en/articles/13189465-log-in-to-your-claude-account
- Anthropic Help Center, "Offer linked billing in your platform" (beta), updated 2026-11-18, https://support.claude.com/en/articles/18467110
- OpenAI, Europe Terms of Use, updated January 16, 2026, https://openai.com/policies/eu-terms-of-use/
- OpenAI, Usage Policies, effective November 20, 2026, https://openai.com/policies/usage-policies/
- OpenAI, Sign in with ChatGPT Terms, effective November 4, 2026, https://openai.com/policies/sign-in-with-chatgpt-terms/
- OpenAI, Sign in with ChatGPT developer docs: plan usage overview and "Request a client ID", undated, https://developers.openai.com/siwc/token-sharing-open-source.md and https://developers.openai.com/siwc/request-client-id.md
- OpenAI, Codex docs "Authentication" and "Maintain Codex account auth in CI/CD (advanced)", undated, https://developers.openai.com/codex/auth.md and https://developers.openai.com/codex/auth/ci-cd-auth.md
- Google, Gemini CLI "License, Terms of Service, and Privacy Notices" and FAQ, undated (main branch), https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/resources/tos-privacy.md and https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/resources/faq.md
- Google, Gemini CLI "Quotas and pricing", undated, https://raw.githubusercontent.com/google-gemini/gemini-cli/main/docs/resources/quota-and-pricing.md
- Google (Gemini CLI maintainer), "Addressing Antigravity Bans & Reinstating Access", Discussion #20632, Feb 27, 2026, https://github.com/google-gemini/gemini-cli/discussions/20632
- Google, Antigravity Additional Terms of Service, undated, https://antigravity.google/terms
- Google, Terms of Service, effective July 30, 2026, https://policies.google.com/terms?hl=en
- Google, Generative AI Additional Terms of Service, last modified Aug 9, 2023, https://policies.google.com/terms/generative-ai?hl=en
- Google, Gemini API Additional Terms of Service, effective March 23, 2026, https://ai.google.dev/gemini-api/terms
- GitHub, Terms of Service, effective April 27, 2026, https://docs.github.com/en/site-policy/github-terms/github-terms-of-service
- GitHub, Acceptable Use Policies, undated, https://docs.github.com/en/site-policy/acceptable-use-policies/github-acceptable-use-policies
- GitHub, Terms for Additional Products and Features (Copilot section), undated, https://docs.github.com/en/site-policy/github-terms/github-terms-for-additional-products-and-features
- GitHub, Copilot SDK README and auth docs, undated (main branch), https://raw.githubusercontent.com/github/copilot-sdk/main/README.md and https://raw.githubusercontent.com/github/copilot-sdk/main/docs/auth/README.md
- GitHub Changelog, "GitHub Copilot now supports OpenCode", Jan 16, 2026, https://github.blog/changelog/2026-01-16-github-copilot-now-supports-opencode/
- GitHub Changelog, "Updates to GitHub Copilot billing and plans", June 1, 2026, https://github.blog/changelog/2026-06-01-updates-to-github-copilot-billing-and-plans/
- Cursor (Anysphere), Terms of Service, last updated September 3, 2026, https://cursor.com/terms-of-service
- Cursor, docs "TypeScript SDK" and "Using Headless CLI", undated, https://cursor.com/docs/sdk/typescript.md and https://cursor.com/docs/cli/headless.md

Fetched and read but not quoted: OpenAI Terms of Use (rest of world, effective January 1, 2026; same clauses as the Europe version), OpenAI Service Terms (updated November 13, 2026; points to the SIWC Terms), OpenAI Help "Using Codex with your ChatGPT plan", OpenAI SIWC docs index and "Preview limitations", OpenAI cookbook "Sign in with ChatGPT", Google Generative AI Prohibited Use Policy, Anthropic Help "Use Claude Code with your Pro, Max, or Ultra plan".

## Unreachable

None. Every URL fetched returned text.

## Not covered

- **Anthropic's own statement of enforcement against named third-party tools (early 2026):** found only in press reports and posts on X, which are secondary sources (X can't be fetched under the rules). Left out.
- **OpenAI's DevDay announcement of plan usage in third-party apps (late September 2026):** seen only in secondary coverage. The binding SIWC Terms and docs are used instead.
- **Earlier versions of the Anthropic login article, the Claude Code legal page and the Anthropic Usage Policy:** not fetched, so this part doesn't establish when the routing and usage-credit clauses were first added.
- **Google Cloud terms for Gemini Code Assist Standard/Enterprise and Vertex AI, and Gemini Code Assist's own terms page:** not fetched. The business row for Google is therefore partly "not checked".
- **Codex, Gemini CLI, Copilot and Cursor hook documentation:** already covered in r8–r11. It isn't re-quoted, because none of those pages addresses subscription terms.
- **The legacy Gemini CLI consumer tier:** a secondary source said it ended in June 2026. Google's own quota page still lists it, and that wasn't checked further.
- **Linked billing's exclusion of subscription plans:** the article's line excluding Claude subscription plans (Pro, Max, Ultra, Team, Enterprise) isn't quoted, because the saved copy encodes its apostrophe as an HTML entity and the quote check can't match it. The finding states it in prose only.
