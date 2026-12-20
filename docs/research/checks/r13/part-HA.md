# r13 part HA: why large organisations restrict or govern AI coding tools

Angle H1. Researched in-house, 2026-11-17. Detailed security incidents, legal texts and agent-behaviour evidence are left to parts HB–HD. "Reported, not primary" means the organisation's position is known only through a journalist's account of an internal document. "Known" means the source is already in `evidence.md`. Every survey here measures opinion or self-reported practice; none measures harm.

## Findings

### 1. Which organisations restrict or set conditions, and the reasons they give

**Early bans (2023) were on consumer chatbots, were mostly temporary, and the main reason was code or data leaving the company.** Only one of them comes from an organisation's own published words. The rest are known only through news reports of internal memos.

- **Samsung (May 2023), reported, not primary.** A memo seen by Bloomberg, as relayed by The Register, said: "there are also growing concerns about security risks presented by generative AI" (Q-HA-1). The trigger was reportedly staff pasting source code into ChatGPT. The Register calls the Korean media accounts "unconfirmed" (Q-HA-2). The ban was described as "temporary" (Q-HA-3). Samsung's own published statement: not found.
- **Apple (May 2023), reported, not primary.** According to TechCrunch summarising the WSJ, Apple restricted ChatGPT and GitHub Copilot because it "is worried about its confidential data ending up with developers who trained the models on user data" (Q-HA-4). The same article lists Bank of America, Citi, Deutsche Bank, Goldman Sachs, Wells Fargo, JPMorgan, Walmart and Verizon as restricting ChatGPT (Q-HA-5). That list is also reported, not primary, and covers chatbots, not coding tools specifically.
- **Amazon (Jan 2023), reported, not primary.** This was a warning, not a ban. A company lawyer, quoted from Slack screenshots seen by Insider and relayed by Gizmodo, wrote that inputs "may be used as training data" and that Amazon "wouldn't want its output to include or resemble our confidential information" (Q-HA-6).
- **US House of Representatives (Mar 2024), reported, not primary.** The ban covered Microsoft Copilot (the Microsoft 365 assistant, not GitHub Copilot). Guidance obtained by Axios and quoted by The Register gave this reason: "the threat of leaking House data to non-House approved cloud services" (Q-HA-7). The ban was pending a government edition of the product (Q-HA-8).

**Later positions (2024–2026) in organisations' own words are conditions, not bans.**

- **ANSSI and BSI (French and German national cybersecurity agencies; Sep 2024), primary, about coding assistants specifically.** They give three groups of reasons:
  - inputs can leak "depending on the contract conditions of providers" (Q-HA-9);
  - the tools "cannot guarantee to generate high quality source code" (Q-HA-10);
  - novel attack vectors: package hallucination, indirect prompt injection and poisoning (Q-HA-11).

  They also recommend against bans in practice. Uncontrolled access through employees' private accounts "should be prohibited", and sanctioned enterprise offers should be provided to reduce shadow IT (Q-HA-12). Licensing violations are named as a risk but explicitly left out of scope (Q-HA-13).
- **UK Government Digital Service (GDS) and the UK government's AI Insights guidance (updated 3 Aug 2026), primary.** This guidance argues that *prohibiting or delaying* AI coding assistants is itself a risk. It lists three concerns for senior leaders, one of which is "unsanctioned shadow IT" (Q-HA-14, Q-HA-15). Its conditions:
  - enterprise contracts only, because free and personal tiers train on prompts (Q-HA-16);
  - the developer is "fully responsible" for the code (Q-HA-17);
  - human peer review on the main branch (Q-HA-18);
  - no use where a service is developed and deployed from a single environment, which "may introduce unacceptable risks" (Q-HA-19).

  It names IP and licensing as "the most often discussed" legal topics (Q-HA-20). The GDS trial that preceded it was measured by surveys and usage data across 1,900 licences in 50+ organisations (Q-HA-21). The trial was to feed a possible update of "central government IT usage policies" (Q-HA-22).
- **Accenture (FY2025 10-K, Oct 2025), primary.** Accenture both uses and sells AI. Its risk factor lists "harmful content, accuracy, bias, intellectual property infringement or misappropriation, defamation, data privacy, cybersecurity and health and safety" (Q-HA-23). It names the EU AI Act as a source of compliance cost (Q-HA-24). It says internal use "presents additional risks, costs and challenges" (Q-HA-25). It is not specific to coding tools.
- **Capgemini (2025 Universal Registration Document, Mar 2026), primary.** The AI risk it states runs the *other* way: generative and agentic AI are raising clients' productivity expectations, which creates "execution risk where anticipated efficiency gains are not fully achieved" (Q-HA-26). No caution about coding tools as such was found in its risk factors.
- **Infosys (Form 20-F 2025).** Search results show contract-risk language on confidentiality, IP ownership and liability in AI-led projects, and clients "demanding higher commitments around productivity". The filing returned 403 on all three URLs tried, so this is unverified and not quoted.
- **Banks (Citi FY2025 10-K).** Unreachable (403 from SEC EDGAR). A bank's own published reason for restricting *coding* tools: not found.
- **Linux kernel project (2026), primary.** Rules for AI coding assistants:
  - "AI agents MUST NOT add Signed-off-by tags", because only humans can certify the Developer Certificate of Origin (Q-HA-27);
  - an AI-assisted bug report must state what could not be built or tested, because "maintainers currently waste too much time analyzing unverified reports and untested fixes" (Q-HA-28).

  That second reason is stated, not measured.
- **Apache Software Foundation, primary.** Its stated reason for conditions is "the risk of reproducing copyrightable portions of materials that they were trained on" (Q-HA-29). It recommends disclosing the tool in commit messages (Q-HA-30).

TCS: not checked. Capgemini and Accenture publish no coding-tool restriction; their policies are general AI governance.

### 2. Barriers in surveys with a published method

| Survey (who ran it; sells AI or dev tools?) | Date, sample, sizes | Top barriers or concerns | Quote |
|---|---|---|---|
| Checkmarx 2024 (sells application security) | Early 2024; 900 CISOs and application security professionals; companies with $750M+ revenue | 80% worried about security threats from developers using AI; 15% prohibit AI code generation; 99% say it is used regardless | Q-HA-31, Q-HA-32, Q-HA-33, Q-HA-62 |
| Checkmarx 2025, with Censuswide | Aug 2025; 1,519 CISOs, AppSec managers and developers; sizes not stated on page | Only 18% have clear policies on AI | Q-HA-34, Q-HA-64 |
| GitLab 2024 Global DevSecOps (sells AI DevSecOps platform) | Apr 2024; 5,300+ professionals; sizes 24 or fewer to 4,000+ | 56% of executives call AI in the software development lifecycle risky. 40% of individual contributors name privacy and data security as a top obstacle. 35% of executives name skills as an obstacle | Q-HA-35, Q-HA-36, Q-HA-37 |
| Cisco Data Privacy Benchmark 2024 (sells security; generative AI in general, not coding) | Jan 2024; privacy and security professionals (the sample of 2,600 is from search only; PDF 403) | Threats to legal and IP rights 69%; disclosure to public or competitors 68% | Q-HA-38 |
| JetBrains State of Developer Ecosystem 2025 (sells AI coding tools; known) | Oct 2025; sample not stated on the saved page | Top five concerns: inconsistent quality, limited understanding of complex code, privacy and security, impact on own skills, lack of context | Q-HA-39 |
| Stack Overflow 2025 (known; method in evidence.md) | 2025; agent questions asked of respondents who use agents | Concerns about AI agents: accuracy 87%, security and privacy of data 81% | Q-HA-40 |
| Sonar State of Code 2026 (sells code quality tools; known) | Oct 2025; 1,149 developers who use AI; 43% at 1,000+ employees | Biggest concern is security; 47% worry about new or subtle vulnerabilities | Q-HA-41 |
| LangChain State of Agent Engineering (sells agent tooling; agents in general, not coding) | Nov–Dec 2025; 1,300+ | Quality is the top blocker (32%). At 2,000+ employees, security is second (24.9%) | Q-HA-42 |

**How the reasons rank.** In developer surveys, quality and accuracy rank first or level with security (JetBrains, Stack Overflow 2025, LangChain). In surveys of security leaders and executives, security, data and IP rank first (Checkmarx, Cisco, GitLab executives). The ranking depends on whom the survey asks. Gartner's surveys of engineering and application leaders (May and Sep 2025) are known only from search summaries and were unreachable (403).

### 3. Concerns stated more by large organisations than by small ones

- **Stack Overflow 2026, split by company size (known; `checks/so2026-by-org-size.md`).** Adoption factors at 1,000+ employees compared with "Just me" (self-employed):
  - legal or compliance requirements: 31% vs 10%;
  - company policy allows it: 25% vs 4%;
  - meets security and privacy requirements: 33% vs 21%.

  In the other direction:
  - useful and accurate results: 23% vs 45%;
  - price: 19% vs 32%;
  - less rework: 8% vs 19%.

  Personal avoidance because of privacy or security is not higher at large firms (11% vs 15%). The overall figure is 13.0% (Q-HA-43). Large organisations' caution shows up as policy and compliance, not as individual developers' worry.
- **Sonar 2026 (known; enterprise means 1,000+ employees).**
  - Exposure of sensitive data: 61% vs 54% at small and mid-sized firms (Q-HA-44).
  - Compliance with standards: 38% vs 28% (Q-HA-45).
  - Direct prompt injection: 34% vs 25% (Q-HA-46).
- **LangChain (agents in general).** Security rises to the second barrier at 2,000+ employees (Q-HA-42).
- **GitHub/Wakefield 2024.** The survey covered only companies with 1,000+ employees, so it gives no comparison with small firms. Company support for AI coding tools varies by country: 88% in the US, 59% in Germany (Q-HA-47, Q-HA-61).
- **Accountability, auditability and vendor lock-in by company size: not found in any survey.** Lock-in appears only as advice in UK guidance ("Do not introduce dependencies on AICAs"; Q-HA-48). Cost points the other way: small firms weigh price more.

### 4. Controls in practice, and how many organisations have them

| Control | Who uses or recommends it | How many organisations (unit, sample) | Quote |
|---|---|---|---|
| Outright ban on AI code generation | Samsung (temporary, reported); 15% of large firms in Checkmarx 2024 | 15% of organisations (per respondent, 900 security leaders, $750M+ revenue); 27% banned generative AI in general (Cisco, per respondent) | Q-HA-32, Q-HA-49 |
| Approved-tool lists and limits on who can use what | ANSSI/BSI, UK GDS | Cisco: 61% limit which generative AI tools employees can use. Stack Overflow 2026, 1,000+: 35% approve tools per type of work, 36% limit who can use tools (known) | Q-HA-49, Q-HA-66 |
| Data rules (what may be entered) | ANSSI/BSI, UK, Amazon (reported) | Cisco: 63% limit what data can be entered | Q-HA-49 |
| Enterprise contracts instead of personal accounts | ANSSI/BSI, UK | Sonar: 35% of developers use top AI tools through personal accounts | Q-HA-12, Q-HA-16, Q-HA-50 |
| Formal AI policy | ISACA, Checkmarx | ISACA Europe 2025: 31% have a formal, comprehensive policy (561 respondents). Checkmarx 2025: 18% have clear policies. Checkmarx 2024: 29% have any governance | Q-HA-65, Q-HA-51, Q-HA-64, Q-HA-63 |
| Separate review rules or automated checks for AI code | Sonar | 18% of enterprises vs 12% of small firms; 39% of enterprises say compliance review is more rigorous, vs 28% of small firms | Q-HA-52, Q-HA-53 |
| Mandatory human review and branch protection | UK guidance; Linux kernel (human signs off) | Rate: not found | Q-HA-18, Q-HA-27 |
| Disclosure of AI-written code | ASF (recommended "Generated-by"); Linux kernel (no AI sign-off) | Rate: not found | Q-HA-30, Q-HA-27 |
| Logging or audit of AI use | Vendor features (see below) | Stack Overflow 2026, 1,000+: 36% reviewed usage or spending data (known). Audit of *what the agent did*: not found | none |
| Vendor-side controls | GitHub Copilot enterprise policies and content exclusion; Claude Code managed settings (vendor documentation) | Adoption: not found | Q-HA-54, Q-HA-55, Q-HA-56 |

**A control gap the vendor itself documents.** GitHub states that content exclusion "is not a filesystem security boundary" (Q-HA-55).

### 5. Do the stated reasons match measured problems?

- **Data leaving the company.** This is the most common stated reason (Samsung, Apple, Amazon, House, ANSSI/BSI, Cisco, UK).
  - Evidence that it happens comes from one reported incident (Samsung, unconfirmed per The Register).
  - Self-reports: 48% of Cisco respondents say they entered non-public company information into generative AI tools (per respondent; Q-HA-57).
  - Sonar: 35% of developers use personal accounts.

  These measure exposure behaviour, not harm. Measured harm from code leaked through coding tools is not found in H1 sources (see HB).
- **Bans do not stop use.**
  - Checkmarx: 99% say AI code tools are used "regardless of prohibitions" (Q-HA-33).
  - GitHub: not every respondent's company had sanctioned the tools (Q-HA-58).
  - ANSSI/BSI and UK guidance both treat shadow IT from bans as a risk in itself (Q-HA-12, Q-HA-15).

  This is consistent survey evidence (opinion and self-report, vendor-run) that bans move use out of sight rather than stopping it.
- **Quality.** Quality is stated by ANSSI/BSI and ranks first in developer surveys. The quality failure rates in `evidence.md` (r2–r12) are the measured side. No organisation's published policy links its caution to a measured defect rate: stated, not measured.
- **Other drivers.**
  - Regulation: Accenture's EU AI Act cost (Q-HA-24).
  - Customer trust: 94% of Cisco respondents say customers would not buy if data were not protected (Q-HA-59).
  - Legal accountability: the Linux kernel requires a human to sign the Developer Certificate of Origin; the UK makes the developer responsible.
  - Client contracts: Infosys (unverified; filing unreachable).
  - A force against caution: Capgemini says clients now expect AI-driven productivity gains (Q-HA-26).
- **Workload on reviewers.** The Linux kernel says unverified AI reports waste maintainers' time (Q-HA-28). ANSSI/BSI say quality assurance teams must scale with AI output (Q-HA-60). Both are stated, not measured.

## Reasons table

| Reason | Who states it | Best evidence the risk is real | Strength |
|---|---|---|---|
| Code or confidential data sent to the provider, used for training or leaked | Samsung, Apple, Amazon, US House (all reported); ANSSI/BSI; UK GDS; Cisco respondents | Samsung incident (reported, unconfirmed). 48% of Cisco respondents entered non-public company information (per respondent, privacy and security professionals; Q-HA-57). 35% of developers use personal accounts (Sonar, per developer; Q-HA-50) | Survey of self-reported behaviour plus one reported incident; vendor-run surveys. Harm rate: not found |
| Shadow IT and personal accounts bypassing policy | ANSSI/BSI, UK guidance, Checkmarx | 99% say AI code tools are used despite bans (Checkmarx, per respondent, 900 security leaders; Q-HA-33) | Survey of opinion (vendor) |
| Insecure or low-quality generated code | ANSSI/BSI, Accenture ("accuracy"), Checkmarx (80% worried), JetBrains/Stack Overflow developers | Measured elsewhere in `evidence.md` (r2–r12). No organisation cites a figure for it | Stated by organisations; measured separately (benchmarks and real work) |
| IP and licence (reproducing licensed code, ownership) | ASF, UK guidance, Accenture, Cisco (69%), Infosys (unverified) | None in H1 sources (see HC) | Stated only |
| Regulation and compliance (EU AI Act etc.) | Accenture, Sonar enterprises (38%), Stack Overflow 2026 1,000+ (31%) | None. Cost is projected, not measured | Stated only |
| New attack vectors (package hallucination, prompt injection) | ANSSI/BSI; Sonar enterprises (34–35%) | ANSSI/BSI cite a 19.7% hallucinated-package rate from Spracklen et al. (benchmark; see HB) | Benchmark |
| Accountability (a human must answer for the code) | Linux kernel, UK guidance, ASF | None; this is a legal and process principle | Stated only |
| Reviewer and maintainer overload | Linux kernel, ANSSI/BSI | None in H1 sources | Stated only |
| Skills loss | ANSSI/BSI, GitLab executives (35% skills gap), JetBrains | Measured elsewhere (Shen & Tamkin, known) | Survey of opinion; measured separately |
| Customer trust and reputation | Cisco (94%), Accenture | None | Survey of opinion (vendor) |
| Vendor lock-in | UK guidance only | None | Stated only |
| Productivity pressure from clients (a force against caution) | Capgemini, Infosys (unverified) | None | Stated only |

## What this means

- **The most common stated reason, data leaving the company, rests on one reported incident and self-reported exposure.** The incident is Samsung, which no primary source confirms. The self-reports include 48% of Cisco respondents entering non-public information and 35% of developers on personal accounts. No source here measures how often a coding tool actually leaked code: not found (see HB).
- **Bans are rare, temporary and ineffective by the surveys' own numbers.** 15% of large firms ban AI code generation, yet 99% report use anyway. Both the French/German cybersecurity agencies and UK government guidance advise against bans because they push use into shadow IT. The dominant control in published policies is "approved tools on enterprise contracts, with data rules and human review".
- **Large organisations' caution is about policy and compliance, not individual distrust.** At 1,000+ employees, legal/compliance and company policy weigh about three to six times more than for individuals. Personal avoidance for privacy reasons is no higher, and trust in output is similar across sizes (Stack Overflow 2026, known).
- **IP/licence, regulation, accountability, reviewer overload and lock-in are stated only.** No organisation's published reasoning cites a measured rate. Quality is the one reason with measured evidence (r2–r12), and organisations do not cite it.
- **Few organisations have controls specific to AI-written code.** 18% of enterprises have distinct guidelines or automated checks for AI code (Sonar). Figures for disclosure of AI-written code, or for audit of what an agent did during a session: not found.

## Quote table

| Q-HA-1 | Samsung memo (reported): security concern | there are also growing concerns about security risks presented by generative AI | theregister.com_software_2023_05_02_samsung_to_ban_staff_from_using_chatgpt_after_code_leak_655856 | https://www.theregister.com/software/2023/05/02/samsung-to-ban-staff-from-using-chatgpt-after-code-leak/655856 |
| Q-HA-2 | Samsung trigger reported as unconfirmed | An earlier ban was lifted earlier this year amid unconfirmed reports from Korean media that Samsung staffers had entered corporate secrets into the chatbot | theregister.com_software_2023_05_02_samsung_to_ban_staff_from_using_chatgpt_after_code_leak_655856 | https://www.theregister.com/software/2023/05/02/samsung-to-ban-staff-from-using-chatgpt-after-code-leak/655856 |
| Q-HA-3 | Samsung ban temporary | Samsung has imposed a "temporary" ban on generative AI tools like ChatGPT after what appears to be an accidental source code leak. | theregister.com_software_2023_05_02_samsung_to_ban_staff_from_using_chatgpt_after_code_leak_655856 | https://www.theregister.com/software/2023/05/02/samsung-to-ban-staff-from-using-chatgpt-after-code-leak/655856 |
| Q-HA-4 | Apple restriction reason (reported) | Apple is worried about its confidential data ending up with developers who trained the models on user data | techcrunch.com_2023_05_19_apple_reportedly_limits_internal_use_of_ai_powered_tools_like_chatgpt_and_github_copilot_ | https://techcrunch.com/2023/05/19/apple-reportedly-limits-internal-use-of-ai-powered-tools-like-chatgpt-and-github-copilot/ |
| Q-HA-5 | Banks and others restricted ChatGPT (reported) | Other organizations including banks like Bank of America, Citi, Deutsche Bank, Goldman Sachs, Wells Fargo , and JPMorgan , as well as Walmart and telecom giant Verizon have also restricted their staff from accessing ChatGPT. | techcrunch.com_2023_05_19_apple_reportedly_limits_internal_use_of_ai_powered_tools_like_chatgpt_and_github_copilot_ | https://techcrunch.com/2023/05/19/apple-reportedly-limits-internal-use-of-ai-powered-tools-like-chatgpt-and-github-copilot/ |
| Q-HA-6 | Amazon lawyer warning (reported) | your inputs may be used as training data for a further iteration of ChatGPT, and we wouldn’t want its output to include or resemble our confidential information | gizmodo.com_amazon_chatgpt_ai_software_job_coding_1850034383 | https://gizmodo.com/amazon-chatgpt-ai-software-job-coding-1850034383 |
| Q-HA-7 | US House Copilot reason (reported) | The Microsoft Copilot application has been deemed by the Office of Cybersecurity to be a risk to users due to the threat of leaking House data to non-House approved cloud services | theregister.com_2024_04_01_us_house_copilot_ban_ | https://www.theregister.com/2024/04/01/us_house_copilot_ban/ |
| Q-HA-8 | House ban pending a government edition | barred from using Microsoft's Copilot chatbot and AI productivity tools, pending the launch of a version tailored to the needs of government users | theregister.com_2024_04_01_us_house_copilot_ban_ | https://www.theregister.com/2024/04/01/us_house_copilot_ban/ |
| Q-HA-9 | ANSSI/BSI: inputs may leak | One important issue is that sensitive information can be leaked through the user inputs depending on the contract conditions of providers. | bsi.bund.de_SharedDocs_Downloads_EN_BSI_KI_ANSSI_BSI_AI_Coding_Assistants.pdf_blob_publicationFile_v_7 | https://www.bsi.bund.de/SharedDocs/Downloads/EN/BSI/KI/ANSSI_BSI_AI_Coding_Assistants.pdf?__blob=publicationFile&v=7 |
| Q-HA-10 | ANSSI/BSI: quality not guaranteed | the current generation of AI coding assistants cannot guarantee to generate high quality source code | bsi.bund.de_SharedDocs_Downloads_EN_BSI_KI_ANSSI_BSI_AI_Coding_Assistants.pdf_blob_publicationFile_v_7 | https://www.bsi.bund.de/SharedDocs/Downloads/EN/BSI/KI/ANSSI_BSI_AI_Coding_Assistants.pdf?__blob=publicationFile&v=7 |
| Q-HA-11 | ANSSI/BSI: new attack vectors | These attack vectors include package confusion attacks through package hallucination, indirect prompt injections and poisoning attacks. | bsi.bund.de_SharedDocs_Downloads_EN_BSI_KI_ANSSI_BSI_AI_Coding_Assistants.pdf_blob_publicationFile_v_7 | https://www.bsi.bund.de/SharedDocs/Downloads/EN/BSI/KI/ANSSI_BSI_AI_Coding_Assistants.pdf?__blob=publicationFile&v=7 |
| Q-HA-12 | ANSSI/BSI: prohibit private accounts, offer sanctioned tools | The use of uncontrolled access to coding assistants (e.g. through private accounts of employees) in the cloud should be prohibited for business software development. | bsi.bund.de_SharedDocs_Downloads_EN_BSI_KI_ANSSI_BSI_AI_Coding_Assistants.pdf_blob_publicationFile_v_7 | https://www.bsi.bund.de/SharedDocs/Downloads/EN/BSI/KI/ANSSI_BSI_AI_Coding_Assistants.pdf?__blob=publicationFile&v=7 |
| Q-HA-13 | ANSSI/BSI: licensing out of scope | There are further risks, such as potential licensing violations when using AI-generated code, which have no direct security connection and are not addressed in the following. | bsi.bund.de_SharedDocs_Downloads_EN_BSI_KI_ANSSI_BSI_AI_Coding_Assistants.pdf_blob_publicationFile_v_7 | https://www.bsi.bund.de/SharedDocs/Downloads/EN/BSI/KI/ANSSI_BSI_AI_Coding_Assistants.pdf?__blob=publicationFile&v=7 |
| Q-HA-14 | UK: prohibiting or delaying is itself a concern | prohibiting or delaying the onboarding of AICA tools within their organisations pose three significant concerns | gov.uk_government_publications_ai_insights_ai_insights_ai_coding_assistants_for_developers_in_hmg_html | https://www.gov.uk/government/publications/ai-insights/ai-insights-ai-coding-assistants-for-developers-in-hmg-html |
| Q-HA-15 | UK: shadow IT risk | the unregulated use of AICA leading to unsanctioned shadow IT, with its associated risks | gov.uk_government_publications_ai_insights_ai_insights_ai_coding_assistants_for_developers_in_hmg_html | https://www.gov.uk/government/publications/ai-insights/ai-insights-ai-coding-assistants-for-developers-in-hmg-html |
| Q-HA-16 | UK: enterprise contracts only | it is strongly recommended that you only make use of business or enterprise level contracts, or local model execution of open source models | gov.uk_government_publications_ai_insights_ai_insights_ai_coding_assistants_for_developers_in_hmg_html | https://www.gov.uk/government/publications/ai-insights/ai-insights-ai-coding-assistants-for-developers-in-hmg-html |
| Q-HA-17 | UK: developer fully responsible | As a developer, you are fully responsible for the code you produce, whether this is AI assisted or not. | gov.uk_government_publications_ai_insights_ai_insights_ai_coding_assistants_for_developers_in_hmg_html | https://www.gov.uk/government/publications/ai-insights/ai-insights-ai-coding-assistants-for-developers-in-hmg-html |
| Q-HA-18 | UK: human peer review on main | Merges made to the main branch need to be subject to human peer review by one or more peers, and adhere to your organisation’s policies. | gov.uk_government_publications_ai_insights_ai_insights_ai_coding_assistants_for_developers_in_hmg_html | https://www.gov.uk/government/publications/ai-insights/ai-insights-ai-coding-assistants-for-developers-in-hmg-html |
| Q-HA-19 | UK: single-environment deployment unacceptable | if your production service is developed, maintained and deployed from a single environment, using AI coding assistants may introduce unacceptable risks. | gov.uk_government_publications_ai_insights_ai_insights_ai_coding_assistants_for_developers_in_hmg_html | https://www.gov.uk/government/publications/ai-insights/ai-insights-ai-coding-assistants-for-developers-in-hmg-html |
| Q-HA-20 | UK: IP and licensing most discussed | The most often discussed ethical and legal topics with regards to AI coding assistants are related to intellectual property rights and licensing issues. | gov.uk_government_publications_ai_insights_ai_insights_ai_coding_assistants_for_developers_in_hmg_html | https://www.gov.uk/government/publications/ai-insights/ai-insights-ai-coding-assistants-for-developers-in-hmg-html |
| Q-HA-21 | GDS trial method | In total, we distributed 1900 trial licences across more than 50 UK public sector organisations, and recorded the impact of these AICAs using a combination of surveys and tool usage data. | technology.blog.gov.uk_2025_09_12_why_you_should_use_ai_coding_assistants_in_the_public_sector_ | https://technology.blog.gov.uk/2025/09/12/why-you-should-use-ai-coding-assistants-in-the-public-sector/ |
| Q-HA-22 | GDS trial to inform usage policy | which could lead to an update of central government IT usage policies on AICAs | technology.blog.gov.uk_2025_09_12_why_you_should_use_ai_coding_assistants_in_the_public_sector_ | https://technology.blog.gov.uk/2025/09/12/why-you-should-use-ai-coding-assistants-in-the-public-sector/ |
| Q-HA-23 | Accenture: list of AI risks | the use of AI may give rise to risks related to harmful content, accuracy, bias, intellectual property infringement or misappropriation, defamation, data privacy, cybersecurity and health and safety, among others | accenture.com_content_dam_accenture_final_accenture_com_document_4_Accenture_2025_10_K.pdf | https://www.accenture.com/content/dam/accenture/final/accenture-com/document-4/Accenture-2025-10-K.pdf |
| Q-HA-24 | Accenture: regulation incl. EU AI Act | Several jurisdictions where we operate are considering or have proposed or enacted legislation and policies regulating AI and non-personal data, such as the European Union’s AI Act. | accenture.com_content_dam_accenture_final_accenture_com_document_4_Accenture_2025_10_K.pdf | https://www.accenture.com/content/dam/accenture/final/accenture-com/document-4/Accenture-2025-10-K.pdf |
| Q-HA-25 | Accenture: internal use has risks | Leveraging AI capabilities for our internal functions and operations presents additional risks, costs and challenges | accenture.com_content_dam_accenture_final_accenture_com_document_4_Accenture_2025_10_K.pdf | https://www.accenture.com/content/dam/accenture/final/accenture-com/document-4/Accenture-2025-10-K.pdf |
| Q-HA-26 | Capgemini: productivity expectations raise execution risk | execution risk where anticipated efficiency gains are not fully | investors.capgemini.com_file_12772_download_1 | https://investors.capgemini.com/file/12772?download=1 |
| Q-HA-27 | Linux kernel: no AI sign-off, human certifies DCO | AI agents MUST NOT add Signed-off-by tags. Only humans can legally certify the Developer Certificate of Origin (DCO). | kernel.org_doc_html_next_process_coding_assistants.html | https://kernel.org/doc/html/next/process/coding-assistants.html |
| Q-HA-28 | Linux kernel: unverified AI reports waste maintainer time | maintainers currently waste too much time analyzing unverified reports and untested fixes | kernel.org_doc_html_next_process_coding_assistants.html | https://kernel.org/doc/html/next/process/coding-assistants.html |
| Q-HA-29 | ASF: reproduction of training material | a prominent concern with generative AI is the risk of reproducing copyrightable portions of materials that they were trained on | apache.org_legal_generative_tooling.html | https://www.apache.org/legal/generative-tooling.html |
| Q-HA-30 | ASF: disclose the tool | a recommended practice is for contributors to indicate the tooling used to create the contribution | apache.org_legal_generative_tooling.html | https://www.apache.org/legal/generative-tooling.html |
| Q-HA-31 | Checkmarx 2024: 80% worried | 80% are worried about security threats stemming from developers using AI | checkmarx.com_press_releases_ninety_nine_percent_of_development_teams_use_ai_for_code_generation_while_eighty_percent_ar | https://checkmarx.com/press-releases/ninety-nine-percent-of-development-teams-use-ai-for-code-generation-while-eighty-percent-are-worried-about-security-threats-stemming-from-developers-using-ai-checkmarx-study-reveals/ |
| Q-HA-32 | Checkmarx 2024: 15% prohibit; sample | 15% of respondents have explicitly prohibited the use of AI tools for code generation within their organizations | checkmarx.com_press_releases_ninety_nine_percent_of_development_teams_use_ai_for_code_generation_while_eighty_percent_ar | https://checkmarx.com/press-releases/ninety-nine-percent-of-development-teams-use-ai-for-code-generation-while-eighty-percent-are-worried-about-security-threats-stemming-from-developers-using-ai-checkmarx-study-reveals/ |
| Q-HA-33 | Checkmarx 2024: used regardless; 29% governance | 99% report that AI code-generation tools are being used regardless of prohibitions | checkmarx.com_press_releases_ninety_nine_percent_of_development_teams_use_ai_for_code_generation_while_eighty_percent_ar | https://checkmarx.com/press-releases/ninety-nine-percent-of-development-teams-use-ai-for-code-generation-while-eighty-percent-are-worried-about-security-threats-stemming-from-developers-using-ai-checkmarx-study-reveals/ |
| Q-HA-34 | Checkmarx 2025: 18% clear policies; sample | this is a global survey of 1,519 CISOs, AppSec Managers, and software developers across the US, UK, Europe, APAC, and ANZ | checkmarx.com_future_of_application_security_in_the_era_of_ai_report_ | https://checkmarx.com/future-of-application-security-in-the-era-of-ai-report/ |
| Q-HA-35 | GitLab 2024: executives call AI risky | 56% of CxOs said introducing AI into the software development lifecycle is risky, while only 40% of individual contributors cited concerns about privacy and data security as a top obstacle | about.gitlab.com_press_releases_2024_06_25_gitlab_survey_reveals_tension_around_ai_security_and_developer_productivity_w | https://about.gitlab.com/press/releases/2024-06-25-gitlab-survey-reveals-tension-around-ai-security-and-developer-productivity-within-organizations/ |
| Q-HA-36 | GitLab 2024 sample | In April 2024, GitLab surveyed over 5,300 CxOs, IT leaders, developers, and security and operations professionals worldwide | about.gitlab.com_press_releases_2024_06_25_gitlab_survey_reveals_tension_around_ai_security_and_developer_productivity_w | https://about.gitlab.com/press/releases/2024-06-25-gitlab-survey-reveals-tension-around-ai-security-and-developer-productivity-within-organizations/ |
| Q-HA-37 | GitLab 2024: skills obstacle | 35% of CxOs identified the lack of an appropriate skill set to employ AI or interpret AI output as an obstacle to using AI | about.gitlab.com_press_releases_2024_06_25_gitlab_survey_reveals_tension_around_ai_security_and_developer_productivity_w | https://about.gitlab.com/press/releases/2024-06-25-gitlab-survey-reveals-tension-around-ai-security-and-developer-productivity-within-organizations/ |
| Q-HA-38 | Cisco 2024: IP and disclosure top concerns | Among the top concerns, businesses cited the threats to an organization’s legal and Intellectual Property rights (69%), and the risk of disclosure of information to the public or competitors (68%). | newsroom.cisco.com_c_r_newsroom_en_us_a_y2024_m01_organizations_ban_use_of_generative_ai_over_data_privacy_security_cisc | https://newsroom.cisco.com/c/r/newsroom/en/us/a/y2024/m01/organizations-ban-use-of-generative-ai-over-data-privacy-security-cisco-study.html |
| Q-HA-39 | JetBrains 2025: top concerns (known) | The inconsistent quality of AI-generated code AI tools’ limited understanding of complex code and logic Privacy and security risks | blog.jetbrains.com_research_2025_10_state_of_developer_ecosystem_2025_ | https://blog.jetbrains.com/research/2025/10/state-of-developer-ecosystem-2025/ |
| Q-HA-40 | Stack Overflow 2025: agent concerns (known) | 87% of all respondents agree they are concerned about the accuracy, and 81% agree they have concerns about the security and privacy of data. | survey.stackoverflow.co_2025_ai | https://survey.stackoverflow.co/2025/ai |
| Q-HA-41 | Sonar 2026: sample (known) | The final sample size for the study included 1,149 responses, distributed globally. | sonarsource.com_state_of_code_developer_survey_report.pdf | https://www.sonarsource.com/state-of-code-developer-survey-report.pdf |
| Q-HA-42 | LangChain: security second at 2k+ employees | Among enterprises (2k+ employees), quality remains the top blocker but security emerges as the 2nd largest concern, cited by 24.9% of respondents | langchain.com_state_of_agent_engineering | https://www.langchain.com/state-of-agent-engineering |
| Q-HA-43 | Stack Overflow 2026: privacy/security avoidance overall (known) | Issues with privacy or security 1,802 13.0% | survey.stackoverflow.co_2026_ai | https://survey.stackoverflow.co/2026/ai |
| Q-HA-44 | Sonar: enterprises' data-exposure concern (known) | In large enterprises (over 1,000 employees), the percentage of developers concerned about exposure of sensitive company or customer data jumps to 61%. | sonarsource.com_state_of_code_developer_survey_report.pdf | https://www.sonarsource.com/state-of-code-developer-survey-report.pdf |
| Q-HA-45 | Sonar: compliance concern by size (known) | Ensuring compliance with industry and organizational standards (38%, compared to 28% for SMB) | sonarsource.com_state_of_code_developer_survey_report.pdf | https://www.sonarsource.com/state-of-code-developer-survey-report.pdf |
| Q-HA-46 | Sonar: prompt injection by size (known) | Direct prompt injections (34%, compared to 25% for SMB) | sonarsource.com_state_of_code_developer_survey_report.pdf | https://www.sonarsource.com/state-of-code-developer-survey-report.pdf |
| Q-HA-47 | GitHub 2024: company support by country; 1,000+ only | The U.S. leads with 88% of respondents indicating at least some company support for AI use, while Germany is lowest at 59%. | github.blog_news_insights_research_survey_ai_wave_grows_ | https://github.blog/news-insights/research/survey-ai-wave-grows/ |
| Q-HA-48 | UK: avoid dependency on tools | The appropriate use of AI coding assistants should introduce no end product, code or documentation dependencies on the employed tool. | gov.uk_government_publications_ai_insights_ai_insights_ai_coding_assistants_for_developers_in_hmg_html | https://www.gov.uk/government/publications/ai-insights/ai-insights-ai-coding-assistants-for-developers-in-hmg-html |
| Q-HA-49 | Cisco 2024: data limits, tool limits, bans | 63% have established limitations on what data can be entered, 61% have limits on which GenAI tools can be used by employees, and 27% said their organization had banned GenAI applications altogether for the time being. | newsroom.cisco.com_c_r_newsroom_en_us_a_y2024_m01_organizations_ban_use_of_generative_ai_over_data_privacy_security_cisc | https://newsroom.cisco.com/c/r/newsroom/en/us/a/y2024/m01/organizations-ban-use-of-generative-ai-over-data-privacy-security-cisco-study.html |
| Q-HA-50 | Sonar: personal accounts (known) | Across the top 10 AI tools, our data shows that 35% of developers are accessing them through personal accounts rather than work-sanctioned ones. | sonarsource.com_state_of_code_developer_survey_report.pdf | https://www.sonarsource.com/state-of-code-developer-survey-report.pdf |
| Q-HA-51 | ISACA Europe 2025: 31% formal policy; sample | All figures are based on fieldwork conducted by ISACA between 28 March and 14 April 2025, amongst a total of 561 business and IT professionals in Europe. | isaca.org_about_us_newsroom_press_releases_2025_ai_use_is_outpacing_policy_and_governance_isaca_finds | https://www.isaca.org/about-us/newsroom/press-releases/2025/ai-use-is-outpacing-policy-and-governance-isaca-finds |
| Q-HA-52 | Sonar: distinct guidelines or checks for AI code (known) | Enterprises are more likely to have well-defined, distinct guidelines or automated checks specifically for AI-generated code (18%) compared to SMBs (12%). | sonarsource.com_state_of_code_developer_survey_report.pdf | https://www.sonarsource.com/state-of-code-developer-survey-report.pdf |
| Q-HA-53 | Sonar: more rigorous compliance review (known) | respondents say they are more rigorous now, compared to only 28% of SMBs. | sonarsource.com_state_of_code_developer_survey_report.pdf | https://www.sonarsource.com/state-of-code-developer-survey-report.pdf |
| Q-HA-54 | GitHub: enterprise policy control | Enterprise owners can define a policy for the whole enterprise, or delegate the decision to individual organization owners. | docs.github.com_en_copilot_how_tos_administer_copilot_manage_for_enterprise_manage_enterprise_policies | https://docs.github.com/en/copilot/how-tos/administer-copilot/manage-for-enterprise/manage-enterprise-policies |
| Q-HA-55 | GitHub: content exclusion is not a security boundary | Content exclusion is not a filesystem security boundary and cannot guarantee prevention of every form of file access. | docs.github.com_en_copilot_concepts_context_content_exclusion | https://docs.github.com/en/copilot/concepts/context/content-exclusion |
| Q-HA-56 | Claude Code: organisation-managed settings | an organization can also deliver managed settings from the claude.ai console | code.claude.com_docs_en_settings.md | https://code.claude.com/docs/en/settings.md |
| Q-HA-57 | Cisco: respondents entered non-public info | many individuals have entered information that could be problematic, including employee information (45%) or non-public information about the company (48%) | newsroom.cisco.com_c_r_newsroom_en_us_a_y2024_m01_organizations_ban_use_of_generative_ai_over_data_privacy_security_cisc | https://newsroom.cisco.com/c/r/newsroom/en/us/a/y2024/m01/organizations-ban-use-of-generative-ai-over-data-privacy-security-cisco-study.html |
| Q-HA-58 | GitHub 2024: use not always sanctioned | That's not to say every one of their companies has sanctioned the use of these tools. | github.blog_news_insights_research_survey_ai_wave_grows_ | https://github.blog/news-insights/research/survey-ai-wave-grows/ |
| Q-HA-59 | Cisco: customers would not buy | 94% of respondents said their customers would not buy from them if they did not adequately protect data | newsroom.cisco.com_c_r_newsroom_en_us_a_y2024_m01_organizations_ban_use_of_generative_ai_over_data_privacy_security_cisc | https://newsroom.cisco.com/c/r/newsroom/en/us/a/y2024/m01/organizations-ban-use-of-generative-ai-over-data-privacy-security-cisco-study.html |
| Q-HA-60 | ANSSI/BSI: scale QA with AI | Gain in productivity of development teams must be compensated by appropriate scaling measures in quality assurance teams (AppSec, DevSecOps). | bsi.bund.de_SharedDocs_Downloads_EN_BSI_KI_ANSSI_BSI_AI_Coding_Assistants.pdf_blob_publicationFile_v_7 | https://www.bsi.bund.de/SharedDocs/Downloads/EN/BSI/KI/ANSSI_BSI_AI_Coding_Assistants.pdf?__blob=publicationFile&v=7 |
| Q-HA-61 | GitHub 2024 sample: 1,000+ employees only | among 2,000 non-student, enterprise respondents in the U.S., Brazil, India, and Germany who are not managers and work at companies with 1,000-plus employees | github.blog_news_insights_research_survey_ai_wave_grows_ | https://github.blog/news-insights/research/survey-ai-wave-grows/ |
| Q-HA-62 | Checkmarx 2024 sample | a survey of 900 CISOs and application security professionals in companies in North America, Europe and Asia-Pacific with annual revenue of $750 million or more | checkmarx.com_press_releases_ninety_nine_percent_of_development_teams_use_ai_for_code_generation_while_eighty_percent_ar | https://checkmarx.com/press-releases/ninety-nine-percent-of-development-teams-use-ai-for-code-generation-while-eighty-percent-are-worried-about-security-threats-stemming-from-developers-using-ai-checkmarx-study-reveals/ |
| Q-HA-63 | Checkmarx 2024: 29% governance | Only 29% of organizations have established any form of governance | checkmarx.com_press_releases_ninety_nine_percent_of_development_teams_use_ai_for_code_generation_while_eighty_percent_ar | https://checkmarx.com/press-releases/ninety-nine-percent-of-development-teams-use-ai-for-code-generation-while-eighty-percent-are-worried-about-security-threats-stemming-from-developers-using-ai-checkmarx-study-reveals/ |
| Q-HA-64 | Checkmarx 2025: 18% clear policies | Only 18% have clear policies on AI. | checkmarx.com_future_of_application_security_in_the_era_of_ai_report_ | https://checkmarx.com/future-of-application-security-in-the-era-of-ai-report/ |
| Q-HA-65 | ISACA Europe: 31% formal policy | not even a third (31%) of organisations have a formal, comprehensive AI policy in place | isaca.org_about_us_newsroom_press_releases_2025_ai_use_is_outpacing_policy_and_governance_isaca_finds | https://www.isaca.org/about-us/newsroom/press-releases/2025/ai-use-is-outpacing-policy-and-governance-isaca-finds |
| Q-HA-66 | ANSSI/BSI: clear tool and data guidelines | Employees must have clear guidelines on which tools they can use with what data for what purposes. | bsi.bund.de_SharedDocs_Downloads_EN_BSI_KI_ANSSI_BSI_AI_Coding_Assistants.pdf_blob_publicationFile_v_7 | https://www.bsi.bund.de/SharedDocs/Downloads/EN/BSI/KI/ANSSI_BSI_AI_Coding_Assistants.pdf?__blob=publicationFile&v=7 |

## New primary sources

Sources cited here that are not in evidence.md Part 4. JetBrains 2025, Stack Overflow 2025 and 2026, and Sonar 2026 are already known. Possible overlap with parts HB–HD is not checked.

- ANSSI and BSI, "AI Coding Assistants" (joint recommendations), Sep 2024. https://www.bsi.bund.de/SharedDocs/Downloads/EN/BSI/KI/ANSSI_BSI_AI_Coding_Assistants.pdf?__blob=publicationFile&v=7
- UK Government Digital Service, "AI Insights: AI Coding Assistants for developers in HMG", updated 3 Aug 2026. https://www.gov.uk/government/publications/ai-insights/ai-insights-ai-coding-assistants-for-developers-in-hmg-html
- UK Government Digital Service, "Why you should use AI coding assistants in the public sector" (blog on the trial), 12 Sep 2025. https://technology.blog.gov.uk/2025/09/12/why-you-should-use-ai-coding-assistants-in-the-public-sector/
- Accenture plc, Form 10-K for fiscal 2025 (company PDF), Oct 2025. https://www.accenture.com/content/dam/accenture/final/accenture-com/document-4/Accenture-2025-10-K.pdf
- Capgemini SE, 2025 Universal Registration Document, Mar 2026. https://investors.capgemini.com/file/12772?download=1
- Linux kernel documentation, "AI Coding Assistants" (linux-next, 16 Nov 2026). https://kernel.org/doc/html/next/process/coding-assistants.html
- Apache Software Foundation, "ASF Generative Tooling Guidance" (undated, current). https://www.apache.org/legal/generative-tooling.html
- Checkmarx, "Seven Steps to Safely Use Generative AI in Application Security" (press release), 25 Jul 2024. https://checkmarx.com/press-releases/ninety-nine-percent-of-development-teams-use-ai-for-code-generation-while-eighty-percent-are-worried-about-security-threats-stemming-from-developers-using-ai-checkmarx-study-reveals/
- Checkmarx with Censuswide, "The Future of Application Security in the Era of AI" (landing page), Aug 2025. https://checkmarx.com/future-of-application-security-in-the-era-of-ai-report/
- Cisco, "2024 Data Privacy Benchmark Study" (newsroom release), 25 Jan 2024. https://newsroom.cisco.com/c/r/newsroom/en/us/a/y2024/m01/organizations-ban-use-of-generative-ai-over-data-privacy-security-cisco-study.html
- GitLab, 2024 Global DevSecOps Report (press release), 25 Jun 2024. https://about.gitlab.com/press/releases/2024-06-25-gitlab-survey-reveals-tension-around-ai-security-and-developer-productivity-within-organizations/
- GitHub with Wakefield Research, "Survey: The AI wave continues to grow on software development teams", 20 Aug 2024. https://github.blog/news-insights/research/survey-ai-wave-grows/
- ISACA, "AI use is outpacing policy and governance" (2025 AI Pulse Poll, Europe), Jun 2025. https://www.isaca.org/about-us/newsroom/press-releases/2025/ai-use-is-outpacing-policy-and-governance-isaca-finds
- LangChain, "State of Agent Engineering" (survey Nov–Dec 2025). https://www.langchain.com/state-of-agent-engineering
- GitHub Docs, "Content exclusion for GitHub Copilot" and "Managing policies and features for GitHub Copilot in your enterprise" (undated). https://docs.github.com/en/copilot/concepts/context/content-exclusion, https://docs.github.com/en/copilot/how-tos/administer-copilot/manage-for-enterprise/manage-enterprise-policies
- News reports, used only as "reported, not primary":
  - The Register on Samsung, 2 May 2023;
  - TechCrunch on Apple, 19 May 2023;
  - Gizmodo on Amazon, Jan 2023;
  - The Register on the US House, 1 Apr 2024.

## Unreachable

All entries below are unverified.

- **Gartner press releases (403).** Numbers are known only from search summaries:
  - 22 May 2025, 77% of engineering leaders;
  - 30 Sep 2025, 15% considering fully autonomous agents;
  - 30 Sep 2026, 54% with no defined approach to limiting AI agent access.
- **SEC EDGAR (403).** Accenture FY2025 10-K HTML (the company PDF was used instead) and the Citigroup FY2025 10-K.
- **Infosys Form 20-F 2025 and 2026 (403 on three URLs).** Contract, IP and liability language is known only from search snippets.
- **Cisco 2024 Data Privacy Benchmark PDF (403).** The sample size (2,600, summer 2023, 12 countries) is known only from search; the newsroom page was used.
- **Paywalled originals, not tried:** Bloomberg (Samsung), WSJ (Apple), Business Insider (Amazon), Axios (US House).

## Not covered

- **TCS and Wipro filings.** Not checked.
- **A bank's or insurer's own published restriction on coding tools.** Not found. Bank restrictions are known only through news reports, and they were on ChatGPT.
- **Nordic large companies' published coding-tool policies.** Not found.
- **Fetched but not cited:**
  - Dutch government-wide vision on generative AI (Jan 2024): about generative AI in general, and its two-column PDF text does not support clean quotes;
  - Okta/AlphaSights survey (identity vendor, agents in general);
  - Deloitte State of AI page (the risk figures are not on the reachable page).
- **Deferred to other parts.** Measured rates of code leakage, secrets or prompt injection in real use (HB). Legal and standards texts, and IP indemnities (HC). Agent shortcut behaviour (HD).
- **Not found:**
  - the share of organisations requiring disclosure of AI-written code;
  - the share logging or auditing what an agent did during a session;
  - any organisation linking its restriction to a measured defect or incident rate of its own.
