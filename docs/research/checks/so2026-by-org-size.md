# Stack Overflow 2026 survey by company size (2026-11-17)

Fills part of gap G8 for individuals and small teams, using the survey's public response data. These are our own counts from the raw data, not figures Stack Overflow published, so they are not claim rows in `evidence.md`.

- **Data:** Stack Overflow Developer Survey 2026, `survey_results_public.csv` (30,903 responses), from https://github.com/StackExchange/Survey/raw/refs/heads/main/packages/archive/2026/survey_results_public.csv, downloaded 2026-11-17, SHA-256 `ad520b4d5d71f240141e63f0d6f81a3b1898cbdc69efe9ea985496533b15fc2c`. Not copied into `sources/` (122 MB); the link and hash identify it.
- **Who ran it:** Stack Overflow. It sells Stack Internal, ads and data licensing, not coding agents.
- **Script:** `cargo run --release --bin so-orgsize-xtab -- <folder>` reproduces every table below.
- **Bands:** from the question "Approximately how many people are employed by your employer?". "Just me" is the answer "Just me - I am a freelancer, sole proprietor, etc."; 100–999 merges two answers, and 1000+ merges three. "I don't know" and blanks are left out.
- **Limits:**
  - Only people who answered the employer question are counted, so hobbyists and students without an employer are missing from "Just me".
  - The bands count employees in the whole company, not the team.
  - The sample is self-selected and unweighted.
  - Each percentage is the share of the band's respondents to that question. For "select all" or "select up to 3" questions, the shares add up to more than 100%.
  - Differences of a few points between bands may be noise. The bands hold about 900–4,100 respondents each.

## Reading

- **Individuals and small companies judge AI tools on results and price; large companies judge them on policy.** "Useful and accurate results" is a top adoption factor for 45% of "Just me" respondents, against 23% at 1000+. "Reduces time spent correcting, retrying, or reworking outputs" counts for 19% against 8%. Price counts for 32% against 19%. Security and compliance run the other way: legal and compliance requirements count for 10% against 31%, and company policy for 4% against 25%.
- **Individuals switch tools by their own choice.** Only 1% of "Just me" respondents switched because their organisation required it, against 16% at 1000+. Better output quality (28%) and lower cost (9%) are their main reasons.
- **Trust is similar across sizes, with slightly more confidence at the small end.** About half of every band trusts AI output "when I can easily verify the output". 11% of "Just me" respondents trust it for important decisions, against 6% at 1000+.
- **Individuals and small companies have few controls on AI.** "None of the above" (no spending limits, no usage review, no approved tools) is 42% for "Just me" and 32% under 20 employees, against 7% at 1000+. A supervision tool would be the only check for many of them.
- **Claude Code leads in every band below 1,000 employees.** 67% of "Just me" respondents used it, against GitHub Copilot's 55%. At 1000+, Copilot leads with 69% against 66%.
- **Not in the survey:** whether people would pay for a supervision or review tool, whether they would install a third-party app, and why they would switch off a tool that flags problems.

### AITrust (respondents per band: Just me 1121, <20 2035, 20-99 2214, 100-999 2882, 1000+ 3978)

| Answer | Just me | <20 | 20-99 | 100-999 | 1000+ |
|---|---|---|---|---|---|
| I trust it when I can easily verify the output | 45% | 46% | 47% | 51% | 50% |
| I trust it for many tasks, but not important work decisions | 15% | 17% | 17% | 17% | 16% |
| I trust it for low-risk work tasks only | 16% | 16% | 16% | 15% | 15% |
| I do not trust it for most work tasks | 12% | 12% | 13% | 10% | 13% |
| I trust it for many tasks, including important work decisions | 11% | 8% | 6% | 6% | 6% |
| Not sure / I do not use AI tools | 1% | 0% | 0% | 0% | 0% |

### AIComplex (respondents per band: Just me 1124, <20 2038, 20-99 2217, 100-999 2883, 1000+ 3989)

| Answer | Just me | <20 | 20-99 | 100-999 | 1000+ |
|---|---|---|---|---|---|
| Good, but not great at handling complex tasks | 38% | 40% | 40% | 41% | 39% |
| Very well at handling complex tasks | 22% | 19% | 17% | 15% | 14% |
| Bad at handling complex tasks | 13% | 15% | 15% | 16% | 17% |
| Neither good or bad at handling complex tasks | 13% | 13% | 14% | 15% | 14% |
| Very poor at handling complex tasks | 7% | 8% | 8% | 6% | 9% |
| I don't use AI tools for complex tasks / I don't know | 8% | 5% | 6% | 6% | 6% |

### AIToolSwitch (respondents per band: Just me 1032, <20 1866, 20-99 2053, 100-999 2645, 1000+ 3685)

| Answer | Just me | <20 | 20-99 | 100-999 | 1000+ |
|---|---|---|---|---|---|
| No | 32% | 31% | 32% | 36% | 36% |
| Yes — better output quality | 28% | 30% | 27% | 22% | 21% |
| Yes — my organization required or recommended a different tool | 1% | 5% | 11% | 15% | 16% |
| Yes — better integration with my workflow or development environment | 8% | 7% | 7% | 7% | 8% |
| Yes — lower cost | 9% | 8% | 7% | 5% | 4% |
| Yes — better support for agents, automation, or coding workflows | 4% | 4% | 4% | 4% | 4% |
| Yes — another reason (write in) | 5% | 4% | 3% | 3% | 3% |
| Yes — the previous tool became too expensive, limited, or unavailable | 5% | 5% | 3% | 3% | 2% |
| Yes — access to a preferred model or provider | 3% | 2% | 2% | 2% | 3% |
| Yes — better security, privacy, or compliance | 2% | 2% | 2% | 2% | 2% |

### AIAdopt (respondents per band: Just me 976, <20 1810, 20-99 2022, 100-999 2651, 1000+ 3678)

| Answer | Just me | <20 | 20-99 | 100-999 | 1000+ |
|---|---|---|---|---|---|
| The tool produces useful and accurate results | 45% | 39% | 34% | 28% | 23% |
| The tool meets security, privacy requirements | 21% | 22% | 27% | 32% | 33% |
| The price is acceptable for the value it provides | 32% | 35% | 32% | 27% | 19% |
| The tool meets legal or compliance requirements | 10% | 12% | 19% | 25% | 31% |
| Not sure | 14% | 17% | 19% | 22% | 27% |
| Your company policy allows for usage | 4% | 7% | 12% | 19% | 25% |
| Employees or teams are asking to use it | 5% | 13% | 17% | 15% | 11% |
| There is evidence that the tool improves business outcomes | 13% | 14% | 12% | 13% | 12% |
| The tool reduces time spent correcting, retrying, or reworking outputs | 19% | 17% | 14% | 11% | 8% |
| The tool is worth paying more for because of better results | 12% | 14% | 11% | 10% | 7% |

### AIAvoid (respondents per band: Just me 1170, <20 2050, 20-99 2226, 100-999 2916, 1000+ 4044)

| Answer | Just me | <20 | 20-99 | 100-999 | 1000+ |
|---|---|---|---|---|---|
| I do not avoid using AI at work or school | 44% | 45% | 40% | 44% | 45% |
| Concern over losing job skills or training an AI to replace you | 12% | 16% | 18% | 17% | 17% |
| Moral or ethical concerns | 14% | 13% | 14% | 14% | 14% |
| Issues with privacy or security | 15% | 14% | 14% | 13% | 11% |
| Environmental concerns | 9% | 7% | 8% | 8% | 8% |
| Other, please specify: | 3% | 2% | 3% | 2% | 3% |
| Difficulty or lack of training | 3% | 3% | 3% | 2% | 2% |

### AIToken (respondents per band: Just me 980, <20 1793, 20-99 2012, 100-999 2655, 1000+ 3700)

| Answer | Just me | <20 | 20-99 | 100-999 | 1000+ |
|---|---|---|---|---|---|
| Set limits on AI tool or model usage or spending | 20% | 23% | 36% | 45% | 48% |
| Reviewed internal usage or spending data for AI tools or models | 14% | 16% | 25% | 35% | 36% |
| Approved different AI tools or models for different types of work | 12% | 17% | 25% | 31% | 35% |
| Set limits on who can use certain AI tools or models | 11% | 12% | 21% | 29% | 36% |
| Increased spending on AI tools or models because results justified it | 17% | 25% | 23% | 22% | 19% |
| None of the above | 42% | 32% | 18% | 11% | 7% |
| Not sure | 16% | 15% | 16% | 17% | 20% |
| Compared buying an AI tool with building something internally | 9% | 9% | 12% | 12% | 13% |
| Stopped using or reduced spending on other software tools while increasing inves | 6% | 7% | 8% | 9% | 10% |
| Negotiated shorter commitments or the ability to switch AI tools or models over  | 2% | 4% | 3% | 3% | 3% |

### KnowAgentTrust (respondents per band: Just me 1313, <20 2133, 20-99 2330, 100-999 3023, 1000+ 4149)

| Answer | Just me | <20 | 20-99 | 100-999 | 1000+ |
|---|---|---|---|---|---|
| I decide exactly what information to give the AI tool | 53% | 50% | 46% | 44% | 40% |
| I choose from available sources, files, or systems | 11% | 18% | 20% | 22% | 21% |
| I do not use AI tools or agents for work | 19% | 13% | 13% | 12% | 11% |
| The AI tool chooses the information automatically | 9% | 11% | 12% | 10% | 10% |
| I am not sure what information the AI tool uses | 5% | 5% | 6% | 6% | 7% |
| Someone else manages what information the AI tool can access | 2% | 2% | 3% | 7% | 11% |

### AICodeAgentHaveWorkedWith (respondents per band: Just me 877, <20 1668, 20-99 1874, 100-999 2446, 1000+ 3302)

| Answer | Just me | <20 | 20-99 | 100-999 | 1000+ |
|---|---|---|---|---|---|
| Claude Code | 67% | 73% | 76% | 72% | 66% |
| GitHub Copilot | 55% | 55% | 58% | 61% | 69% |
| OpenAI Codex | 35% | 37% | 32% | 29% | 28% |
| Cursor | 26% | 28% | 28% | 29% | 25% |
| Google Antigravity | 22% | 21% | 17% | 13% | 13% |
| Gemini Code Assist | 25% | 16% | 14% | 12% | 12% |
| Open Code | 15% | 15% | 14% | 14% | 13% |
| JetBrains AI | 15% | 14% | 16% | 15% | 11% |
| Windsurf | 8% | 8% | 7% | 5% | 6% |
| Warp | 7% | 6% | 5% | 5% | 5% |
