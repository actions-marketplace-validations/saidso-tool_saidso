# r15 check: may a third-party tool use the user's own AI subscription (2026-11-18)

Brief: `checks/r15/brief.md`. Prompt: `reports/prompts.md`, "Subscription terms research (r15)". One in-house worker.

| Part | Angle | Quotes | Check |
| --- | --- | --- | --- |
| `part-JA.md` | J1: providers' published terms on third-party tools using a subscription | 90 | All FOUND, no numbering problems (rerun by the lead) |

## Flags

- **Help articles and docs, not only binding terms.** Several key rules (Anthropic's third-party tools article, Codex app-server login) are in help centres or documentation, which change without notice. Several changed in the two weeks before this run.
- **Two Anthropic help articles disagree** on whether third-party tool use draws on plan limits or on separately billed usage credits (Q-JA-14, Q-JA-18). Left unresolved.
- **Google's enforcement** is reported by a Gemini CLI maintainer in a GitHub discussion (Q-JA-65, Q-JA-67), not in Google's terms.
- **Not checked:** Google Cloud terms for business plans. **Not found:** any Anthropic rule on benchmarking.

## What it means for the design

Round 4 recorded: users' own subscriptions are **allowed**, on the owner's earlier, unverified account. The published terms say it depends on the provider:

| Provider | Using the user's subscription from a third-party tool |
| --- | --- |
| GitHub Copilot | Allowed: the Copilot SDK bills the user's allowance with the user's OAuth token; a formal third-party partnership exists (Q-JA-77, Q-JA-78, Q-JA-80) |
| Cursor | Allowed through the Cursor SDK and CLI with the user's API key (Q-JA-86, Q-JA-87) |
| OpenAI | Allowed with conditions through "Sign in with ChatGPT": open-source or local apps, running on the user's machine, with consent for background use, charging nothing, tokens kept local. Paid or hosted apps need OpenAI's selection; app-server login "has never been permitted for commercial or hosted services" (Q-JA-33, Q-JA-35 to Q-JA-43) |
| Anthropic | Restricted: other apps may not offer Claude login or pass on Claude credentials, and the Usage Policy bars "services that route requests through consumer subscriptions" (Q-JA-2, Q-JA-10, Q-JA-13). The user's own unmodified Claude Code, run headless, draws on the plan (Q-JA-14). Anthropic "may at its discretion" allow third-party tools, possibly charged to usage credits (Q-JA-18) |
| Google | Forbidden: Gemini CLI or Antigravity login in third-party tools violates the terms; bans were reported in February 2026 (Q-JA-56, Q-JA-59, Q-JA-60, Q-JA-65, Q-JA-67) |

- **The split matches saidso's own split.** The open-source watcher on the user's machine, which charges nothing, fits OpenAI's conditions and runs inside each provider's own agent (hooks, headless mode). The paid hosted service doesn't: hosted or commercial use of a subscription is barred or needs the provider's selection everywhere except Copilot and Cursor.
- **The judge on "the user's own model" (rounds 6 and 15)** is affected by the same rules, plus output-use limits: OpenAI allows evaluation and benchmarking but bars training substitute models on its outputs; Google bars using outputs for "related AI technology" (undefined); Cursor restricts publishing benchmarks.
- **The owner's account (round 4) is not contradicted for what it may have covered** (for example running checks inside the provider's own agent). It is contradicted as a general rule.
