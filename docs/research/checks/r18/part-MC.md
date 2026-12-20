# r18 part MC: official guidance on the AI Act's employment category and on monitoring workers' use of software tools

Angle M3. This is desk research for a later lawyer's brief, not legal advice. Every quote is copied from the official text saved in `sources/`: EUR-Lex for EU law and CJEU judgments, the Commission's own PDFs, the Article 29 Working Party's opinion as the Commission hosts it, the EDPB's own PDF, and the national authorities' own pages (CNIL, Garante, Finland's Data Protection Ombudsman and Ministry of Economic Affairs and Employment). None of these texts mentions AI coding agents, developer tools or a watcher on top of one. Where I say how a text might bear on such a tool, it is marked **"Open question for the lawyer"**: the text itself doesn't settle it. No rates appear in this area. The only number of that kind is the Garante's 21-day guide value, and it is not a measured rate.

The AI Act (OJ L 2024/1689) and the Digital Omnibus on AI (OJ L 2026/1744) are already in evidence.md (r13 part HC). I reuse r13's quotes where they cover a provision (cited as "Q-HC-n, known"). New quotes from those two acts cover only provisions r13 didn't quote. The prompt asks for these provisions to be quoted exactly.

## Findings

### 1. What the AI Act and the Commission's guidance say about monitoring and evaluating workers

**The Act itself (Regulation (EU) 2024/1689)**

- *Classification route.* Annex III systems are high-risk by Article 6(2) (Q-MC-1). Annex III point 4(b) reads in full (Q-MC-2; r13 quoted only its last clause, Q-HC-10, known): systems intended "to make decisions affecting terms of work-related relationships, the promotion or termination of work-related contractual relationships, to allocate tasks based on individual behaviour or personal traits or characteristics or to monitor and evaluate the performance and behaviour of persons in such relationships."
- *Recital 57* gives the reasons. Such systems "may have an appreciable impact on future career prospects, livelihoods of those persons and workers’ rights" (Q-MC-3). Systems that monitor performance and behaviour "may also undermine their fundamental rights to data protection and privacy" (Q-MC-4).
- *The Article 6(3) filter.* An Annex III system is not high-risk where it poses no significant risk, "including by not materially influencing the outcome of decision making" (Q-MC-5). The four conditions are:
  - a narrow procedural task (Q-MC-6);
  - improving a previously completed human activity (not quoted separately);
  - detecting decision-making patterns or deviations without replacing the human assessment (Q-MC-7);
  - a preparatory task (Q-MC-8).

  Recital 53 gives as an example of the deviation condition a system that checks "ex post whether the teacher may have deviated from the grading pattern so as to flag potential inconsistencies or anomalies" (Q-MC-9).
- *Profiling overrides the filter.* An Annex III system "shall always be considered to be high-risk where the AI system performs profiling of natural persons" (Q-MC-10; recital 53 says the same, Q-MC-11). The AI Act borrows the GDPR definition of profiling, which names "performance at work" first among the aspects it covers (Q-MC-12).
- *A provider that relies on the filter* must document its assessment before placing the system on the market (Q-MC-13), and must still register the system in the EU database (Article 49(2), Q-MC-14).
- *What counts as an AI system.* The definition turns on a system that "infers, from the input it receives, how to generate outputs" (Q-MC-15). Recital 12 excludes "systems that are based on the rules defined solely by natural persons to automatically execute operations" (Q-MC-16).
  - Open question for the lawyer: the design has two parts. The rule-based part of the watcher may fall outside the definition. The judge-model part almost certainly falls inside it.
- *Intended purpose decides.* "Intended purpose" is what the provider specifies in its instructions, promotional or sales materials and technical documentation (Q-MC-17).
- *A deployer can become the provider.* A deployer that changes the intended purpose of a non-high-risk system "including a general-purpose AI system" so that it becomes high-risk takes on provider obligations (Article 25(1)(c), Q-MC-18).
  - Open question for the lawyer: this would apply if an employer turns a coding watcher's output into a per-person performance evaluation.
- *Prohibition next door.* Article 5(1)(f) bans AI systems that "infer emotions of a natural person in the areas of workplace and education institutions", except for medical or safety reasons (Q-MC-19). It applies from 2 February 2025 (Q-MC-58).

**The Commission's guidance on high-risk classification (Article 6(5)): still a draft**

- *Status.* Article 6(5) required guidelines "no later than 2 February 2026" (Q-MC-20). As of this research (2026-11-20), the Commission had published only a draft, on 19 May 2026 (Q-MC-21). The draft's own disclaimer says: "These Guidelines are still a draft document." (Q-MC-22). The Omnibus left the Article 6(5) duty out of the postponement (Q-MC-59), so the original deadline was not moved. Whether a final version was adopted after the page's last update (23 July 2026, per the page) was **not found**.
- *General principles (draft):*
  - "not every software application or automated decision-making system falls within the scope of the AI Act" (Q-MC-23).
  - For general-purpose or multi-purpose systems, if the provider's materials present the system as broadly applicable and "do not consistently limit its application or exclude high-risk uses", its intended purpose is deemed to include the high-risk uses (Q-MC-24).
  - "merely asserting (for example in the terms of service) that high-risk uses are excluded is insufficient" where the provider's presentation promotes such uses (Q-MC-25).
- *Annex III part (draft), horizontal points:*
  - Human involvement "has no effect on the classification of the system as high-risk under Article 6(2)" (Q-MC-26).
  - A provider "cannot exempt and categorise an AI system as ‘low risk’ simply by adding to it a requirement for human involvement" (Q-MC-27).
  - Split architectures are assessed as a whole, and this "extends to complex, interconnected setups like agentic AI systems" (Q-MC-28).
- *Point 4(b), monitoring and evaluating (draft paras 273–278).* These are the passages closest to a tool that watches workers' use of software:
  - Monitoring is "not per se unlawful: managerial oversight is inherent in the employment relationship" (Q-MC-29).
  - "Monitor" and "evaluate" are alternatives. The category applies "regardless of whether this affects a formal term contractually established, such as pay or working time" (Q-MC-30).
  - "Performance" includes "the number of tasks completed or output speed" and "the quality of work" (Q-MC-31). "Behaviour" includes adherence to workplace rules and "patterns of interaction with colleagues" (Q-MC-32).
  - **Out of scope:** systems used purely to meet external legal obligations, or "purely and exclusively for medical and safety reasons or to protect property and company assets" (Q-MC-33).
  - **Not high-risk:** systems that support workers in their tasks "without being designed to pressure workers to achieve additional productivity" (Q-MC-34), "provided the AI system only flags potential issues to the worker, not to the employer or any other person within the employer organisation" (Q-MC-35).
- *Draft examples:*
  - In scope: a law firm's allocation of work by associates' behavioural scores (Q-MC-36).
  - Out of scope: a courier's deviation-detection system that informs "only the employee in charge" (Q-MC-37), "Provided that it is not intended to be used also for performance assessment" (Q-MC-38).
  - Within 4(b) but exempt under Art. 6(3)(d): an attendance-report compiler that "merely consolidates existing information" (Q-MC-39).
  - Open question for the lawyer: these examples come closest to the line between a watcher whose findings go only to the developer and an "E-group" team report that goes to managers. The draft doesn't discuss software developers or coding tools ("not found").
- *Prohibited-practices guidelines (C(2025) 5052, final).*
  - Inferring emotions "from written text (content/sentiment analyses)" is not based on biometric data and is outside the Article 5(1)(f) ban (Q-MC-40).
  - Inferring emotions "from key stroke (way of typing)" is biometric and inside the ban (Q-MC-41).
- *Commission guidelines on the AI system definition (C(2025) 5053).* The draft cites them (Q-MC-23 context). I did not fetch them; see "Not covered".

### 2. Obligations for a deployer (employer) and a provider, with dates

**Provider of a high-risk Annex III system**

- Must make the system comply with the Section 2 requirements (Art. 16(a), Q-MC-42).
- For points 2 to 8 of Annex III, conformity assessment is internal control under Annex VI, "which does not provide for the involvement of a notified body" (Art. 43(2), Q-MC-43).
- Must register before placing on the market (Art. 49(1), Q-MC-44).
- After the Omnibus, SMEs and small mid-caps may provide the Annex IV technical documentation "in a simplified manner" (Art. 11(1) as amended, Q-MC-45).

**Deployer of a high-risk system (the employer)**

- Use the system according to the instructions for use (Art. 26(1), Q-MC-46).
- Assign human oversight (Art. 26(2), Q-HC-8, known).
- Monitor the system's operation (Art. 26(5), Q-MC-47).
- Keep the logs for at least six months (Art. 26(6), Q-HC-7, known).
- **Workers' information (Art. 26(7)):** "Before putting into service or using a high-risk AI system at the workplace, deployers who are employers shall inform workers’ representatives and the affected workers" (Q-MC-48).
- Use the provider's information for the GDPR DPIA (Art. 26(9), Q-MC-49).
- Inform natural persons subject to decisions the system makes or assists in making (Art. 26(11), Q-MC-50).
- The fundamental-rights impact assessment (Art. 27) covers only public-law bodies, private entities providing public services, and points 5(b)–(c) deployers (Q-MC-51). So an ordinary private employer using a point 4 system is not named in it.
- Affected persons have a right to "clear and meaningful explanations of the role of the AI system" in decisions with legal or similarly significant effects (Art. 86(1), Q-MC-52).
- The Act leaves room for national laws and collective agreements "more favourable to workers" (Art. 2(11), Q-MC-53). It is "without prejudice" to existing duties to inform and consult workers (recital 92, Q-MC-54).
- AI literacy (Art. 4, as replaced by the Omnibus) applies to every deployer, high-risk or not (Q-HC-3, known).
- Fines for breaching Article 26 obligations reach "EUR 15 000 000" or 3 % of worldwide turnover, whichever is higher (Art. 99(4), Q-MC-55).
- After the Omnibus, the Commission must also issue guidelines on Articles 25 and 26 (Art. 96(1)(a) as amended, Q-MC-56). No such guidelines found.

**Dates**

- *Original Act:* general application "from 2 August 2026" (Q-MC-57). Chapters I and II, which include Art. 4 and Art. 5, apply from 2 February 2025 (Q-MC-58).
- *After the Omnibus:* "Chapter III, Sections 1, 2, and 3, with the exception of Article 6(5), shall apply from:" (Q-MC-59) 2 December 2027 for Annex III systems (Q-HC-9, known), and 2 August 2028 for Annex I systems (Q-MC-60). The Commission's draft guidance says the same (Q-MC-61). Articles 6 and 16 to 27 sit in Sections 1 to 3, so Art. 26(7) and the other deployer duties above apply from 2 December 2027.
- *Grandfathering (Art. 111(2) as amended).* The Act applies to high-risk systems placed on the market before the Chapter III date "only if, as from that date, those systems are subject to significant changes in their designs" (Q-MC-62).
- *Open questions for the lawyer:*
  - Article 49 (registration) sits in Section 5, outside the postponed Sections 1–3.
  - Article 86 (explanation) sits in Chapter IX.
  - Both nominally fall under the general date of 2 August 2026. Their trigger, though, is classification under Article 6, which applies only from 2 December 2027.
  - I found no Commission text that resolves how these interact ("not found").

### 3. What the EDPB and national data protection authorities say about monitoring employees' use of software and tools

**EU level**

- *No EDPB guideline on employee monitoring since the GDPR took effect: not found.* The main EU-level text is still the Article 29 Working Party's Opinion 2/2017 on data processing at work (WP249, adopted 8 June 2017). It predates the GDPR's application, but it addresses the GDPR's coming obligations. It was not in the EDPB's May 2018 endorsement list as far as I checked (not verified in a primary source). It says:
  - Consent "is highly unlikely to be a legal basis for data processing at work, unless employees can refuse without adverse consequence" (Q-MC-63).
  - Processing should be "carried out in the least intrusive manner possible and be targeted to the specific area of risk" (Q-MC-64).
  - Among the new monitoring technologies it lists "tracking of application and device usage via unseen software" (Q-MC-65), and cloud office applications that "allow for very detailed logging of the activities of employees" (Q-MC-66).
  - **Blocking with review instead of logging.** In its TLS-inspection example, the tool "should be configured in a way to prevent permanent logging of employee activity, for example by blocking suspicious incoming or outgoing traffic and redirecting the user to an information portal where he or she may ask for review of such an automated decision" (Q-MC-67).
  - **False positives and warning first.** In its DLP example: a "false positive" alert might expose legitimate e-mails (Q-MC-68), and the rules "should be fully transparent to the users" (Q-MC-69). A warning should reach the sender before transmission "so as to give the sender the option to cancel" (Q-MC-70).
  - A DPIA "prior to the introduction of any monitoring technology" is good practice (Q-MC-71). A representative sample of employees should be involved in assessing the necessity of the monitoring (Q-MC-72).
  - "prevention should be given much more weight than detection" (Q-MC-73). Where blocking is possible, "blocking should be chosen" over continuous monitoring (Q-MC-74).
- *GDPR Art. 88(2).* National employment rules must include safeguards "with particular regard to ... monitoring systems at the work place" (Q-MC-75).
- *CJEU.*
  - C-34/21 (30 March 2023): national rules that do not satisfy Art. 88(2) are not "more specific rules" (Q-MC-76).
  - C-65/23 (19 December 2024), on a works agreement for HR software (Workday): the parties' discretion over what is "necessary" does not prevent "a full judicial review" (Q-MC-77). So a works agreement doesn't make monitoring lawful by itself.
- *The EDPB and the AI Omnibus.* See question 4. Joint EDPB–Commission guidelines on the AI Act and GDPR interplay were announced for 2026 (search lead only). Publication: **not found**.

**National authorities**

- **France (CNIL).**
  - Its guidance page on monitoring employees' activity says permanent surveillance "est en général considéré comme une atteinte excessive" (Q-MC-78).
  - A keylogger to monitor a teleworker is "disproportionné" (Q-MC-79).
  - Software that counts and transmits, transparently, the number of files handled "par trimestre" per employee "semble proportionné" (Q-MC-80).
  - Installing monitoring without first consulting the works council (CSE) in a company of 50 or more is unlawful (Q-MC-81).
  - Sanction SAN-2024-021 (19 December 2024): a fine of 40 000 euros for software that counted "inactivity" periods and took regular screenshots (Q-MC-82). Idle-time detection gave no reliable count of working time (Q-MC-83), and the screenshots were "particulièrement intrusive" (Q-MC-84).
  - I could not open the full decision on Légifrance (403). The CNIL's own press release is quoted instead.
- **Italy (Garante, guidance document of 6 June 2024 on e-mail metadata).**
  - It warns that cloud e-mail services may collect employees' usage metadata "per impostazione predefinita, in modo preventivo e generalizzato" (Q-MC-85).
  - Metadata needed only to run the service should as a guide not be kept beyond "21 giorni" (Q-MC-86).
  - Longer, generalised retention can amount to indirect remote control of workers. It then needs the Workers' Statute Art. 4(1) safeguards, a union agreement or a public authorisation (Q-MC-87).
  - This is the closest DPA text I found to logging a worker's tool usage by default. It concerns e-mail logs, not developer tools.
- **Finland.**
  - The Data Protection Ombudsman's FAQ: the employer's right of direction "does not entitle the employer to monitor the employee by collecting or viewing the identifying data accumulated through the employee’s use of the internet" (Q-MC-88).
  - The Ministry of Economic Affairs and Employment's brochure (6/2019, on Act 759/2004):
    - The cooperation procedure "cannot be used to agree on the collection of data that do not meet the necessity requirement" (Q-MC-89).
    - After it, the employer must fix "the purpose of the monitoring and the surveillance methods used in it" (Q-MC-90).
    - Data must relate to, among other things, "the management of the rights and obligations of the parties to the employment relationship" (Q-MC-91).
  - The Finlex translation page returned only a page shell, so the Act's own wording is not quoted.
- **UK (ICO, "Monitoring workers", October 2023).** The ICO's pages refused automated requests (403): unreachable, unverified. The UK is not an EU member state.
- **Logging developer activity specifically** (commits, coding tools, AI-agent sessions): **no opinion found** from the EDPB, the WP29 or any national DPA I checked.

### 4. Has the Digital Omnibus or another 2025–2026 amendment changed dates or scope?

- **Digital Omnibus on AI: adopted and in force.**
  - It is Regulation (EU) 2026/1744 of 8 July 2026 (Q-MC-92), after Parliament's position of 16 June and the Council's decision of 29 June 2026 (Q-MC-93).
  - It enters into force on the third day after OJ publication (Q-MC-94). Publication was 24 July 2026, so it entered into force on 27 July 2026 (calculated; consistent with the new Art. 113(d) date for Articles 102–110).
  - The reason it gives for the delay: "the delayed availability of standards, common specifications, and alternative guidance and the delayed establishment of national competent authorities" (Q-MC-95).
- **What changed for this area:**
  - Annex III high-risk rules moved from 2 August 2026 to 2 December 2027 (Q-MC-59, Q-HC-9 known).
  - The grandfathering cut-off moved with them (Q-MC-62).
  - AI literacy was weakened (Q-HC-3, known).
  - Registration of Article 6(3) "not high-risk" systems **was kept but simplified**: "it remains crucial ... that such AI systems are registered" (Q-MC-96). Providers must still document the assessment (Q-MC-97).
  - The Omnibus states that it does not affect the GDPR (Art. 2(7) as replaced, Q-MC-98).
- **What did not change:**
  - Annex III point 4 is not amended. The Omnibus mentions Annex III only for dates, sandboxes, real-world testing and conformity-body codes (checked by searching the saved text).
  - Article 26 is not amended.
  - The new Article 6(1a) on "safety components" excludes systems used only for "performance optimisation, service efficiency, automation" (Q-MC-99). That paragraph concerns Article 6(1) and Annex I products, not Annex III.
- **The EDPB and EDPS on the proposal (Joint Opinion 1/2026, 20 January 2026):**
  - They opposed deleting the 6(3) registration, saying deletion "would significantly decrease the accountability of providers" (Q-MC-100). The final text kept the registration.
  - They were "sincerely concerned" about the postponement (Q-MC-101).
  - They warned that the longer grandfathering would let more systems count as "‘legacy’ systems" (Q-MC-102).
- **Other 2025–2026 amendments.** The separate Digital Omnibus on the GDPR and data acquis (procedure 2025/0360(COD), "Digital Omnibus (Omnibus VII)", Q-MC-103) is still in Parliament, with status "Awaiting committee decision" (Q-MC-104, page fetched 2026-11-20). Nothing in it applies yet. Its content was not reviewed here.
- **Platform Work Directive (EU) 2024/2831** on algorithmic management: not fetched (see "Not covered").

## Obligations table

| Obligation | Who | Article | Applies from | Quote IDs |
|---|---|---|---|---|
| Ban on inferring workers' emotions (biometric; text sentiment excluded) | Provider and deployer | Art. 5(1)(f) | 2 February 2025 | Q-MC-19, Q-MC-40, Q-MC-41, Q-MC-58 |
| AI literacy (weakened by the Omnibus) | Provider and deployer, any AI system | Art. 4 | 2 February 2025 (duty); enforcement 2 August 2026 (known) | Q-HC-3 (known), Q-HC-6 (known), Q-MC-58 |
| Classification of worker-monitoring AI as high-risk | Provider (self-assessment) | Art. 6(2), Annex III 4(b) | 2 December 2027 | Q-MC-1, Q-MC-2, Q-HC-9 (known) |
| Document a "not high-risk" assessment; not available with profiling | Provider | Art. 6(3)–(4) | 2 December 2027 (Section 1) | Q-MC-5, Q-MC-10, Q-MC-13, Q-MC-97 |
| Register a "not high-risk" Annex III system | Provider | Art. 49(2) | Not settled in the texts (Section 5, but triggered by Art. 6) | Q-MC-14, Q-MC-96 |
| Comply with Section 2 requirements, QMS, documentation | Provider | Art. 16 | 2 December 2027 | Q-MC-42, Q-MC-45 |
| Internal-control conformity assessment, no notified body | Provider | Art. 43(2) | Not settled in the texts (Section 5) | Q-MC-43 |
| Register a high-risk Annex III system | Provider | Art. 49(1) | Not settled in the texts (Section 5) | Q-MC-44 |
| Become provider if a general-purpose system is repurposed to high-risk | Deployer | Art. 25(1)(c) | 2 December 2027 (Section 3) | Q-MC-18 |
| Use per instructions, human oversight, monitoring, logs ≥ 6 months | Deployer | Art. 26(1), (2), (5), (6) | 2 December 2027 | Q-MC-46, Q-HC-8 (known), Q-MC-47, Q-HC-7 (known) |
| Inform workers' representatives and affected workers before use | Deployer that is an employer | Art. 26(7) | 2 December 2027 | Q-MC-48 |
| Use provider information in the GDPR DPIA | Deployer | Art. 26(9) | 2 December 2027 | Q-MC-49 |
| Inform persons subject to decisions | Deployer | Art. 26(11) | 2 December 2027 | Q-MC-50 |
| Fundamental-rights impact assessment | Public-law and public-service deployers only (plus 5(b)–(c)) | Art. 27 | 2 December 2027 | Q-MC-51 |
| Explanation of AI-supported decisions | Deployer (to the affected person) | Art. 86 | Not settled in the texts (Chapter IX) | Q-MC-52 |
| Fines for deployer breaches up to EUR 15 m / 3 % | Member States impose | Art. 99(4) | Penalties chapter from 2 August 2025 (known); duties from 2 December 2027 | Q-MC-55 |
| Grandfathering of systems already on the market | Provider and deployer | Art. 111(2) | Cut-off 2 December 2027 | Q-MC-62, Q-MC-102 |
| GDPR: lawful basis (not consent), least intrusive, DPIA, transparency | Employer as controller | GDPR Art. 6, 35, 88; WP249 | Applies now | Q-MC-63, Q-MC-64, Q-MC-71, Q-MC-75 |
| Consult worker representatives before technical monitoring | Employer | National law (FR Code du travail; FI Act 759/2004; IT Statute Art. 4) | Applies now | Q-MC-81, Q-MC-87, Q-MC-89, Q-MC-90 |

## What this means

- **The legal texts that bind the design cover only the general category.** In the AI Act's own text, Annex III 4(b) says "monitor and evaluate the performance and behaviour" (Q-MC-2) and nothing narrower. The only text that draws a finer line is the Commission's **draft** guidance, and it is not final. That draft puts tools that flag issues "only ... to the worker, not to the employer" outside the high-risk class (Q-MC-35). Tools that score or rank workers for the employer are inside it (Q-MC-31, Q-MC-36). No official text mentions coding agents, developer tools or code-review watchers.
- **Profiling can't be designed out with a human in the loop.** Profiling (which in the GDPR definition starts with "performance at work") always makes an Annex III system high-risk (Q-MC-10, Q-MC-12). The draft says adding human involvement does not change the classification (Q-MC-26, Q-MC-27). Split or agentic architectures are judged as a whole (Q-MC-28).
- **The dates moved; the substance did not.** The Omnibus is in force and moved Annex III duties to 2 December 2027 (Q-MC-59, Q-HC-9). It left Annex III point 4 and Article 26 unchanged. It also kept registration for self-assessed "not high-risk" systems, against the Commission's proposal to delete it and in line with the EDPB/EDPS objection (Q-MC-96, Q-MC-100). The Article 6 guidelines due in February 2026 were still a draft (Q-MC-21, Q-MC-22).
- **The GDPR and labour-law duties apply today, whatever the AI Act says.** The data protection texts already give a design-level preference:
  - blocking with a route to review rather than permanent logging (Q-MC-67);
  - warning the person before the action (Q-MC-70);
  - transparent rules and awareness of false positives (Q-MC-68, Q-MC-69);
  - prevention over detection (Q-MC-73).

  National authorities treat continuous monitoring as excessive (Q-MC-78), keyloggers as disproportionate (Q-MC-79) and idle-time counting as unreliable (Q-MC-83). Low-frequency, transparent counts can be proportionate (Q-MC-80). Logging tool usage by default for long periods needs labour-law safeguards (Q-MC-87).
- **Gaps:**
  - No EDPB guideline on employee monitoring since the WP29's 2017 opinion was found.
  - No DPA opinion on logging developer or AI-agent activity was found.
  - No final Commission guidance on Article 6 or Article 26 was found.
  - The UK ICO's guidance could not be reached.

## Quote table

| ID | Claim | Quote | Slug | URL |
|---|---|---|---|---|
| Q-MC-1 | Annex III systems are high-risk | In addition to the high-risk AI systems referred to in paragraph 1, AI systems referred to in Annex III shall be considered to be high-risk. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-2 | Annex III point 4(b) in full | AI systems intended to be used to make decisions affecting terms of work-related relationships, the promotion or termination of work-related contractual relationships, to allocate tasks based on individual behaviour or personal traits or characteristics or to monitor and evaluate the performance and behaviour of persons in such relationships. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-3 | Recital 57: why employment AI is high-risk | since those systems may have an appreciable impact on future career prospects, livelihoods of those persons and workers’ rights | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-4 | Recital 57: monitoring and privacy | AI systems used to monitor the performance and behaviour of such persons may also undermine their fundamental rights to data protection and privacy. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-5 | Art. 6(3) filter | an AI system referred to in Annex III shall not be considered to be high-risk where it does not pose a significant risk of harm to the health, safety or fundamental rights of natural persons, including by not materially influencing the outcome of decision making | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-6 | Art. 6(3)(a) narrow procedural task | the AI system is intended to perform a narrow procedural task; | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-7 | Art. 6(3)(c) pattern or deviation detection | the AI system is intended to detect decision-making patterns or deviations from prior decision-making patterns and is not meant to replace or influence the previously completed human assessment, without proper human review | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-8 | Art. 6(3)(d) preparatory task | the AI system is intended to perform a preparatory task to an assessment relevant for the purposes of the use cases listed in Annex III. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-9 | Recital 53 example of deviation detection | given a certain grading pattern of a teacher, can be used to check ex post whether the teacher may have deviated from the grading pattern so as to flag potential inconsistencies or anomalies | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-10 | Profiling is always high-risk | Notwithstanding the first subparagraph, an AI system referred to in Annex III shall always be considered to be high-risk where the AI system performs profiling of natural persons. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-11 | Recital 53 on profiling | AI systems used in high-risk use-cases listed in an annex to this Regulation should be considered to pose significant risks of harm to the health, safety or fundamental rights if the AI system implies profiling | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-12 | GDPR profiling covers performance at work | ‘profiling’ means any form of automated processing of personal data consisting of the use of personal data to evaluate certain personal aspects relating to a natural person, in particular to analyse or predict aspects concerning that natural person's performance at work | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32016R0679 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32016R0679 |
| Q-MC-13 | Art. 6(4) document the assessment | A provider who considers that an AI system referred to in Annex III is not high-risk shall document its assessment before that system is placed on the market or put into service. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-14 | Art. 49(2) register a not-high-risk system | Before placing on the market or putting into service an AI system for which the provider has concluded that it is not high-risk according to Article 6(3), that provider or, where applicable, the authorised representative shall register themselves and that system in the EU database | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-15 | AI system definition, inference | infers, from the input it receives, how to generate outputs such as predictions, content, recommendations, or decisions that can influence physical or virtual environments | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-16 | Recital 12 excludes human-defined rules | should not cover systems that are based on the rules defined solely by natural persons to automatically execute operations | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-17 | Intended purpose definition | ‘intended purpose’ means the use for which an AI system is intended by the provider, including the specific context and conditions of use, as specified in the information supplied by the provider in the instructions for use, promotional or sales materials and statements | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-18 | Art. 25(1)(c) repurposing makes a provider | they modify the intended purpose of an AI system, including a general-purpose AI system, which has not been classified as high-risk and has already been placed on the market or put into service in such a way that the AI system concerned becomes a high-risk AI system in accordance with Article 6. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-19 | Art. 5(1)(f) workplace emotion ban | the use of AI systems to infer emotions of a natural person in the areas of workplace and education institutions, except where the use of the AI system is intended to be put in place or into the market for medical or safety reasons | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-20 | Art. 6(5) guideline deadline | and no later than 2 February 2026, provide guidelines specifying the practical implementation of this Article | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-21 | Draft guidelines published 19 May 2026 | Publication 19 May 2026 | digital_strategy.ec.europa.eu_en_library_draft_commission_guidelines_classification_high_risk_ai_systems | https://digital-strategy.ec.europa.eu/en/library/draft-commission-guidelines-classification-high-risk-ai-systems |
| Q-MC-22 | Guidelines still a draft | These Guidelines are still a draft document. | ec.europa.eu_newsroom_dae_redirection_document_128559 | https://ec.europa.eu/newsroom/dae/redirection/document/128559 |
| Q-MC-23 | Not all software is an AI system | not every software application or automated decision-making system falls within the scope of the AI Act | ec.europa.eu_newsroom_dae_redirection_document_128559 | https://ec.europa.eu/newsroom/dae/redirection/document/128559 |
| Q-MC-24 | Broad general-purpose framing includes high-risk uses | and do not consistently limit its application or exclude high-risk uses, the system’s intended purpose will be deemed to also encompass high-risk use cases and therefore qualify as high-risk | ec.europa.eu_newsroom_dae_redirection_document_128559 | https://ec.europa.eu/newsroom/dae/redirection/document/128559 |
| Q-MC-25 | Terms-of-service exclusion not enough | merely asserting (for example in the terms of service) that high-risk uses are excluded is insufficient to avoid the system from being considered high-risk, where the provider’s overall presentation, examples, or product positioning effectively provides for or promotes such uses | ec.europa.eu_newsroom_dae_redirection_document_128559 | https://ec.europa.eu/newsroom/dae/redirection/document/128559 |
| Q-MC-26 | Human involvement does not change classification | Since human involvement cannot change the purpose and area in which a system is intended to be used, it has no effect on the classification of the system as high-risk under Article 6(2) AI Act. | ec.europa.eu_newsroom_dae_redirection_document_128561 | https://ec.europa.eu/newsroom/dae/redirection/document/128561 |
| Q-MC-27 | Adding human review cannot exempt | The provider cannot exempt and categorise an AI system as ‘low risk’ simply by adding to it a requirement for human involvement | ec.europa.eu_newsroom_dae_redirection_document_128561 | https://ec.europa.eu/newsroom/dae/redirection/document/128561 |
| Q-MC-28 | Agentic setups assessed as a whole | This principle also extends to complex, interconnected setups like agentic AI systems that coordinate and interact through linked actions as long as these linked actions or components serve in conjunction an intended high-risk purpose. | ec.europa.eu_newsroom_dae_redirection_document_128561 | https://ec.europa.eu/newsroom/dae/redirection/document/128561 |
| Q-MC-29 | Monitoring not per se unlawful | The deployment of such systems is not per se unlawful: managerial oversight is inherent in the employment relationship | ec.europa.eu_newsroom_dae_redirection_document_128561 | https://ec.europa.eu/newsroom/dae/redirection/document/128561 |
| Q-MC-30 | 4(b) applies without effect on formal terms | regardless of whether this affects a formal term contractually established, such as pay or working time | ec.europa.eu_newsroom_dae_redirection_document_128561 | https://ec.europa.eu/newsroom/dae/redirection/document/128561 |
| Q-MC-31 | Performance includes output and quality | The notion of ‘performance’ includes quantitative productivity measures, such as the number of tasks completed or output speed. It also includes qualitative productivity measures such as the quality of work | ec.europa.eu_newsroom_dae_redirection_document_128561 | https://ec.europa.eu/newsroom/dae/redirection/document/128561 |
| Q-MC-32 | Behaviour includes rule adherence and interaction | The notion of ‘behaviour’ may encompass punctuality, adherence or potential adherence to workplace rules (e.g., employee risk profiling), responsiveness to clients, patterns of interaction with colleagues | ec.europa.eu_newsroom_dae_redirection_document_128561 | https://ec.europa.eu/newsroom/dae/redirection/document/128561 |
| Q-MC-33 | Safety and asset protection out of scope | out of scope of the notions monitoring or evaluating an individual’s performance or behaviour for employment purposes are AI systems deployed purely and exclusively for medical and safety reasons or to protect property and company assets | ec.europa.eu_newsroom_dae_redirection_document_128561 | https://ec.europa.eu/newsroom/dae/redirection/document/128561 |
| Q-MC-34 | Supporting workers not high-risk | AI systems that monitor the behaviour or performance of workers in order to support them in the performance of their tasks without being designed to pressure workers to achieve additional productivity | ec.europa.eu_newsroom_dae_redirection_document_128561 | https://ec.europa.eu/newsroom/dae/redirection/document/128561 |
| Q-MC-35 | Only if flags go to the worker alone | should not be classified as high-risk, provided the AI system only flags potential issues to the worker, not to the employer or any other person within the employer organisation | ec.europa.eu_newsroom_dae_redirection_document_128561 | https://ec.europa.eu/newsroom/dae/redirection/document/128561 |
| Q-MC-36 | Example in scope: behaviour-based task allocation | Since the system allocates tasks based on the individual behaviour of associates, materially affecting both present work conditions and long-term career trajectories, it falls within the use case of point 4(b) of Annex III. | ec.europa.eu_newsroom_dae_redirection_document_128561 | https://ec.europa.eu/newsroom/dae/redirection/document/128561 |
| Q-MC-37 | Example out of scope: informs only the employee in charge | If the AI system detects deviations, it will inform only the employee in charge. | ec.europa.eu_newsroom_dae_redirection_document_128561 | https://ec.europa.eu/newsroom/dae/redirection/document/128561 |
| Q-MC-38 | Condition on the out-of-scope example | Provided that it is not intended to be used also for performance assessment. | ec.europa.eu_newsroom_dae_redirection_document_128561 | https://ec.europa.eu/newsroom/dae/redirection/document/128561 |
| Q-MC-39 | Example exempt under 6(3)(d) | it merely consolidates existing information that was entered by employees in the timekeeping application | ec.europa.eu_newsroom_dae_redirection_document_128561 | https://ec.europa.eu/newsroom/dae/redirection/document/128561 |
| Q-MC-40 | Text sentiment outside the emotion ban | An AI system inferring emotions from written text (content/sentiment analyses) to define the style or the tone of a certain article is not based on biometric data and therefore does not fall within the scope of the prohibition. | ai_act_service_desk.ec.europa.eu_sites_default_files_2026_01_guide_prohibited_en.pdf | https://ai-act-service-desk.ec.europa.eu/sites/default/files/2026-01/guide-prohibited_en.pdf |
| Q-MC-41 | Keystroke-based emotion inference inside the ban | An AI system inferring emotions from key stroke (way of typing), facial expressions, body postures or movements is based on biometric data and falls within the scope of the prohibition. | ai_act_service_desk.ec.europa.eu_sites_default_files_2026_01_guide_prohibited_en.pdf | https://ai-act-service-desk.ec.europa.eu/sites/default/files/2026-01/guide-prohibited_en.pdf |
| Q-MC-42 | Art. 16(a) provider compliance | ensure that their high-risk AI systems are compliant with the requirements set out in Section 2; | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-43 | Art. 43(2) internal control for points 2 to 8 | providers shall follow the conformity assessment procedure based on internal control as referred to in Annex VI, which does not provide for the involvement of a notified body | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-44 | Art. 49(1) registration of high-risk systems | the provider or, where applicable, the authorised representative shall register themselves and their system in the EU database referred to in Article 71 | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-45 | Omnibus: simplified technical documentation for SMEs | SMEs, including start-ups, and SMCs, may provide the elements of the technical documentation specified in Annex IV in a simplified manner. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202601744 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202601744 |
| Q-MC-46 | Art. 26(1) use per instructions | Deployers of high-risk AI systems shall take appropriate technical and organisational measures to ensure they use such systems in accordance with the instructions for use accompanying the systems | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-47 | Art. 26(5) monitor operation | Deployers shall monitor the operation of the high-risk AI system on the basis of the instructions for use | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-48 | Art. 26(7) inform workers before use | Before putting into service or using a high-risk AI system at the workplace, deployers who are employers shall inform workers’ representatives and the affected workers that they will be subject to the use of the high-risk AI system. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-49 | Art. 26(9) DPIA | deployers of high-risk AI systems shall use the information provided under Article 13 of this Regulation to comply with their obligation to carry out a data protection impact assessment under Article 35 of Regulation (EU) 2016/679 | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-50 | Art. 26(11) inform affected persons | deployers of high-risk AI systems referred to in Annex III that make decisions or assist in making decisions related to natural persons shall inform the natural persons that they are subject to the use of the high-risk AI system | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-51 | Art. 27 FRIA scope | deployers that are bodies governed by public law, or are private entities providing public services, and deployers of high-risk AI systems referred to in points 5 (b) and (c) of Annex III, shall perform an assessment of the impact on fundamental rights | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-52 | Art. 86 right to explanation | shall have the right to obtain from the deployer clear and meaningful explanations of the role of the AI system in the decision-making procedure and the main elements of the decision taken | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-53 | Art. 2(11) more favourable worker rules allowed | This Regulation does not preclude the Union or Member States from maintaining or introducing laws, regulations or administrative provisions which are more favourable to workers in terms of protecting their rights in respect of the use of AI systems by employers | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-54 | Recital 92 worker consultation unaffected | This Regulation is without prejudice to obligations for employers to inform or to inform and consult workers or their representatives under Union or national law and practice | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-55 | Art. 99(4) fine level | shall be subject to administrative fines of up to EUR 15 000 000 or, if the offender is an undertaking, up to 3 % of its total worldwide annual turnover for the preceding financial year, whichever is higher | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-56 | Omnibus: guidelines on Arts 25 and 26 | the application of the requirements and obligations referred to in Articles 8 to 15 and in Articles 25 and 26; | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202601744 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202601744 |
| Q-MC-57 | Original general date | It shall apply from 2 August 2026. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-58 | Chapters I and II from Feb 2025 | Chapters I and II shall apply from 2 February 2025; | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202401689 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202401689 |
| Q-MC-59 | Omnibus: Sections 1 to 3 postponed, except 6(5) | Chapter III, Sections 1, 2, and 3, with the exception of Article 6(5), shall apply from: | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202601744 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202601744 |
| Q-MC-60 | Omnibus: Annex I date | 2 August 2028 as regards AI systems classified as high-risk pursuant to Article 6(1) and Annex I | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202601744 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202601744 |
| Q-MC-61 | Draft guidance confirms postponement | These dates are now postponed with the AI Omnibus to 2 December 2027 and 2 August 2028 respectively. | ec.europa.eu_newsroom_dae_redirection_document_128559 | https://ec.europa.eu/newsroom/dae/redirection/document/128559 |
| Q-MC-62 | Omnibus: grandfathering of systems on the market | that have been placed on the market or put into service before the date of application of Chapter III referred to in Article 113, only if, as from that date, those systems are subject to significant changes in their designs | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202601744 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202601744 |
| Q-MC-63 | WP249: consent unlikely | consent is highly unlikely to be a legal basis for data processing at work, unless employees can refuse without adverse consequence | ec.europa.eu_newsroom_article29_redirection_document_45631 | https://ec.europa.eu/newsroom/article29/redirection/document/45631 |
| Q-MC-64 | WP249: least intrusive | Data processing at work should be carried out in the least intrusive manner possible and be targeted to the specific area of risk. | ec.europa.eu_newsroom_article29_redirection_document_45631 | https://ec.europa.eu/newsroom/article29/redirection/document/45631 |
| Q-MC-65 | WP249: unseen usage tracking | tracking of application and device usage via unseen software, either on the desktop or in the cloud | ec.europa.eu_newsroom_article29_redirection_document_45631 | https://ec.europa.eu/newsroom/article29/redirection/document/45631 |
| Q-MC-66 | WP249: cloud office logging | the use in the workplace of office applications provided as a cloud service, which in theory allow for very detailed logging of the activities of employees | ec.europa.eu_newsroom_article29_redirection_document_45631 | https://ec.europa.eu/newsroom/article29/redirection/document/45631 |
| Q-MC-67 | WP249: block and offer review, no permanent logging | the appliance should be configured in a way to prevent permanent logging of employee activity, for example by blocking suspicious incoming or outgoing traffic and redirecting the user to an information portal where he or she may ask for review of such an automated decision | ec.europa.eu_newsroom_article29_redirection_document_45631 | https://ec.europa.eu/newsroom/article29/redirection/document/45631 |
| Q-MC-68 | WP249: false positives | a “false positive” alert might result in unauthorized access of legitimate e-mails that have been sent by employees | ec.europa.eu_newsroom_article29_redirection_document_45631 | https://ec.europa.eu/newsroom/article29/redirection/document/45631 |
| Q-MC-69 | WP249: transparent rules | the rules that the system follows to characterize an e-mail as potential data breach should be fully transparent to the users | ec.europa.eu_newsroom_article29_redirection_document_45631 | https://ec.europa.eu/newsroom/article29/redirection/document/45631 |
| Q-MC-70 | WP249: warn before the action | a warning message should inform the sender of the e-mail prior to the e-mail transmission, so as to give the sender the option to cancel this transmission | ec.europa.eu_newsroom_article29_redirection_document_45631 | https://ec.europa.eu/newsroom/article29/redirection/document/45631 |
| Q-MC-71 | WP249: DPIA before monitoring | this consideration could be undertaken via a DPIA prior to the introduction of any monitoring technology | ec.europa.eu_newsroom_article29_redirection_document_45631 | https://ec.europa.eu/newsroom/article29/redirection/document/45631 |
| Q-MC-72 | WP249: involve employees | WP29 recommends that in all cases a representative sample of employees is involved in assessing the necessity of the monitoring | ec.europa.eu_newsroom_article29_redirection_document_45631 | https://ec.europa.eu/newsroom/article29/redirection/document/45631 |
| Q-MC-73 | WP249: prevention over detection | prevention should be given much more weight than detection | ec.europa.eu_newsroom_article29_redirection_document_45631 | https://ec.europa.eu/newsroom/article29/redirection/document/45631 |
| Q-MC-74 | WP249: blocking over monitoring | If it is possible to block websites, instead of continuously monitoring all communications, blocking should be chosen in order to comply with this requirement of subsidiarity. | ec.europa.eu_newsroom_article29_redirection_document_45631 | https://ec.europa.eu/newsroom/article29/redirection/document/45631 |
| Q-MC-75 | GDPR Art. 88(2) workplace monitoring safeguards | with particular regard to the transparency of processing, the transfer of personal data within a group of undertakings, or a group of enterprises engaged in a joint economic activity and monitoring systems at the work place | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_32016R0679 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:32016R0679 |
| Q-MC-76 | C-34/21: more specific rules must meet Art. 88(2) | must be interpreted as meaning that national legislation cannot constitute a ‘more specific rule’, within the meaning of paragraph 1 of that article, where it does not satisfy the conditions laid down in paragraph 2 of that article. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_62021CJ0034 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:62021CJ0034 |
| Q-MC-77 | C-65/23: works agreements under full review | the margin of discretion that the parties to that agreement have to determine whether the processing of personal data is ‘necessary’, within the meaning of Article 5, Article 6(1) and Article 9(1) and (2) of that regulation, does not prevent the national court from carrying out a full judicial review in that regard | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_CELEX_62023CJ0065 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:62023CJ0065 |
| Q-MC-78 | CNIL: permanent surveillance excessive | placer les membres du personnel sous surveillance permanente est en général considéré comme une atteinte excessive à leurs droits et libertés | cnil.fr_fr_controle_de_lactivite_des_personnes_employees | https://www.cnil.fr/fr/controle-de-lactivite-des-personnes-employees |
| Q-MC-79 | CNIL: keylogger disproportionate | un logiciel d’enregistrement de frappe au clavier ou « keylogger » en anglais (dispositif qui enregistre l’ensemble des touches tapées sur un clavier) pour surveiller un salarié ou une salariée en télétravail est disproportionné | cnil.fr_fr_controle_de_lactivite_des_personnes_employees | https://www.cnil.fr/fr/controle-de-lactivite-des-personnes-employees |
| Q-MC-80 | CNIL: quarterly count can be proportionate | un logiciel qui compte et transmet à l’encadrant (de façon transparente) le nombre de dossiers traités par trimestre par salarié/agent semble proportionné | cnil.fr_fr_controle_de_lactivite_des_personnes_employees | https://www.cnil.fr/fr/controle-de-lactivite-des-personnes-employees |
| Q-MC-81 | CNIL: no CSE consultation is unlawful | l’installation d’une badgeuse ou de système de vidéosurveillance des salariés sans consultation préalable du CSE dans une entreprise de 50 salariés ou plus | cnil.fr_fr_controle_de_lactivite_des_personnes_employees | https://www.cnil.fr/fr/controle-de-lactivite-des-personnes-employees |
| Q-MC-82 | CNIL SAN-2024-021 fine | la CNIL a sanctionné une société d’une amende de 40 000 euros en raison d’une surveillance disproportionnée de l’activité de ses salariés | cnil.fr_fr_surveillance_excessive_des_salaries_sanction_de_40_000_euros_entreprise_secteur_immobilier | https://www.cnil.fr/fr/surveillance-excessive-des-salaries-sanction-de-40-000-euros-entreprise-secteur-immobilier |
| Q-MC-83 | CNIL: idle-time count unreliable | Un tel dispositif ne permet pas un décompte fiable des heures de travail, contrairement à sa finalité annoncée. | cnil.fr_fr_surveillance_excessive_des_salaries_sanction_de_40_000_euros_entreprise_secteur_immobilier | https://www.cnil.fr/fr/surveillance-excessive-des-salaries-sanction-de-40-000-euros-entreprise-secteur-immobilier |
| Q-MC-84 | CNIL: screenshots intrusive | Ce dispositif, tel que paramétré, constitue une surveillance particulièrement intrusive | cnil.fr_fr_surveillance_excessive_des_salaries_sanction_de_40_000_euros_entreprise_secteur_immobilier | https://www.cnil.fr/fr/surveillance-excessive-des-salaries-sanction-de-40-000-euros-entreprise-secteur-immobilier |
| Q-MC-85 | Garante: cloud services collect metadata by default | possano raccogliere per impostazione predefinita, in modo preventivo e generalizzato, i metadati relativi all’utilizzo degli account di posta elettronica in uso ai dipendenti | garanteprivacy.it_home_docweb_docweb_display_docweb_10026277 | https://www.garanteprivacy.it/home/docweb/-/docweb-display/docweb/10026277 |
| Q-MC-86 | Garante: 21-day guide value | a titolo orientativo, tale conservazione non dovrebbe comunque superare i 21 giorni. | garanteprivacy.it_home_docweb_docweb_display_docweb_10026277 | https://www.garanteprivacy.it/home/docweb/-/docweb-display/docweb/10026277 |
| Q-MC-87 | Garante: longer retention needs Art. 4 safeguards | potendo comportare un indiretto controllo a distanza dell’attività dei lavoratori, richiede l’esperimento delle garanzie previste dall’art. 4, comma 1, della predetta L. n. 300/1970 | garanteprivacy.it_home_docweb_docweb_display_docweb_10026277 | https://www.garanteprivacy.it/home/docweb/-/docweb-display/docweb/10026277 |
| Q-MC-88 | Finnish DPO: no monitoring via internet-use data | However, this right does not entitle the employer to monitor the employee by collecting or viewing the identifying data accumulated through the employee’s use of the internet. | tietosuoja.fi_en_faq_working_life | https://tietosuoja.fi/en/faq-working-life |
| Q-MC-89 | Finland: cooperation cannot override necessity | The cooperation procedure cannot be used to agree on the collection of data that do not meet the necessity requirement of the Act on the Protection of Privacy in Working Life. | tem.fi_documents_1410877_2947153_Data_Protection_in_Working_Life_709276ad_696d_41b3_aa31_a080116c4f5e_Data_Protection_in | https://tem.fi/documents/1410877/2947153/Data+Protection+in+Working+Life/709276ad-696d-41b3-aa31-a080116c4f5e/Data+Protection+in+Working+Life.pdf |
| Q-MC-90 | Finland: fix purpose and methods after cooperation | After the cooperation or consultative procedures, the employer must determine both the purpose of the monitoring and the surveillance methods used in it | tem.fi_documents_1410877_2947153_Data_Protection_in_Working_Life_709276ad_696d_41b3_aa31_a080116c4f5e_Data_Protection_in | https://tem.fi/documents/1410877/2947153/Data+Protection+in+Working+Life/709276ad-696d-41b3-aa31-a080116c4f5e/Data+Protection+in+Working+Life.pdf |
| Q-MC-91 | Finland: necessity requirement ground | relate to the management of the rights and obligations of the parties to the employment relationship | tem.fi_documents_1410877_2947153_Data_Protection_in_Working_Life_709276ad_696d_41b3_aa31_a080116c4f5e_Data_Protection_in | https://tem.fi/documents/1410877/2947153/Data+Protection+in+Working+Life/709276ad-696d-41b3-aa31-a080116c4f5e/Data+Protection+in+Working+Life.pdf |
| Q-MC-92 | Omnibus title | REGULATION (EU) 2026/1744 OF THE EUROPEAN PARLIAMENT AND OF THE COUNCIL | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202601744 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202601744 |
| Q-MC-93 | Omnibus legislative steps | Position of the European Parliament of 16 June 2026 (not yet published in the Official Journal) and decision of the Council of 29 June 2026. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202601744 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202601744 |
| Q-MC-94 | Omnibus entry into force | This Regulation shall enter into force on the third day following that of its publication in the Official Journal of the European Union | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202601744 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202601744 |
| Q-MC-95 | Omnibus reason for delay | the delayed availability of standards, common specifications, and alternative guidance and the delayed establishment of national competent authorities lead to challenges | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202601744 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202601744 |
| Q-MC-96 | Omnibus keeps 6(3) registration, simplified | While it remains crucial for effective market surveillance and public accountability that such AI systems are registered in the EU database, the registration requirements should be simplified and made more proportionate. | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202601744 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202601744 |
| Q-MC-97 | Omnibus: assessment still documented | a provider applying Article 6(3) of Regulation (EU) 2024/1689 remains obligated to document its assessment before that AI system is placed on the market or put into service | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202601744 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202601744 |
| Q-MC-98 | Omnibus: GDPR not affected | this Regulation shall not affect Regulation (EU) 2016/679 or (EU) 2018/1725, or Directive 2002/58/EC or (EU) 2016/680 | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202601744 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202601744 |
| Q-MC-99 | Omnibus Art. 6(1a) safety-component carve-out | AI systems that are solely used for non-safety related aspects of user assistance, performance optimisation, service efficiency, automation or convenience or quality control shall not qualify as safety components | eur_lex.europa.eu_legal_content_EN_TXT_HTML_uri_OJ_L_202601744 | https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:L_202601744 |
| Q-MC-100 | EDPB/EDPS: keep 6(3) registration | The proposed deletion of such registration obligation would significantly decrease the accountability of providers of AI systems and would provide an undesirable incentive for providers to unduly invoke this exemption. | edpb.europa.eu_system_files_2026_04_edpb_edps_jointopinion_202601_proposal_ai_omnibus_en.pdf | https://www.edpb.europa.eu/system/files/2026-04/edpb_edps_jointopinion_202601_proposal_ai-omnibus_en.pdf |
| Q-MC-101 | EDPB/EDPS concerned about postponement | they are nevertheless sincerely concerned about the potential impact on the protection of fundamental rights in the fast-evolving and transformative AI landscape | edpb.europa.eu_system_files_2026_04_edpb_edps_jointopinion_202601_proposal_ai_omnibus_en.pdf | https://www.edpb.europa.eu/system/files/2026-04/edpb_edps_jointopinion_202601_proposal_ai-omnibus_en.pdf |
| Q-MC-102 | EDPB/EDPS: more legacy systems | thus allowing an increased number of high-risk AI systems to benefit from the exception as ‘legacy’ systems | edpb.europa.eu_system_files_2026_04_edpb_edps_jointopinion_202601_proposal_ai_omnibus_en.pdf | https://www.edpb.europa.eu/system/files/2026-04/edpb_edps_jointopinion_202601_proposal_ai-omnibus_en.pdf |
| Q-MC-103 | GDPR Digital Omnibus procedure title | Simplification of the digital legislative framework – Digital Omnibus (Omnibus VII) | oeil.secure.europarl.europa.eu_oeil_en_procedure_file_reference_2025_0360_COD_ | https://oeil.secure.europarl.europa.eu/oeil/en/procedure-file?reference=2025/0360(COD) |
| Q-MC-104 | GDPR Digital Omnibus status | Awaiting committee decision | oeil.secure.europarl.europa.eu_oeil_en_procedure_file_reference_2025_0360_COD_ | https://oeil.secure.europarl.europa.eu/oeil/en/procedure-file?reference=2025/0360(COD) |

## New primary sources

- Draft Commission guidelines on the classification of high-risk AI systems: library page (publication 19 May 2026, last updated 23 July 2026), European Commission. https://digital-strategy.ec.europa.eu/en/library/draft-commission-guidelines-classification-high-risk-ai-systems
- Draft guidelines: General principles. European Commission, draft (2026). https://ec.europa.eu/newsroom/dae/redirection/document/128559
- Draft guidelines: Annex III of the AI Act. European Commission, draft (2026). https://ec.europa.eu/newsroom/dae/redirection/document/128561
- Commission Guidelines on prohibited artificial intelligence practices, C(2025) 5052 final, 29 July 2025. European Commission (AI Act Service Desk copy). https://ai-act-service-desk.ec.europa.eu/sites/default/files/2026-01/guide-prohibited_en.pdf
- Article 29 Working Party, Opinion 2/2017 on data processing at work (WP249), adopted 8 June 2017. European Commission archive. https://ec.europa.eu/newsroom/article29/redirection/document/45631 (item page: https://ec.europa.eu/newsroom/article29/items/610169)
- EDPB-EDPS Joint Opinion 1/2026 on the Digital Omnibus on AI proposal, adopted 20 January 2026. https://www.edpb.europa.eu/system/files/2026-04/edpb_edps_jointopinion_202601_proposal_ai-omnibus_en.pdf
- CJEU, Case C-34/21, Hauptpersonalrat der Lehrerinnen und Lehrer, judgment of 30 March 2023. https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:62021CJ0034
- CJEU, Case C-65/23, K GmbH, judgment of 19 December 2024. https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=CELEX:62023CJ0065
- CNIL, "Travail, ressources humaines : le contrôle de l'activité des personnes employées" (guidance page). https://www.cnil.fr/fr/controle-de-lactivite-des-personnes-employees
- CNIL, "Surveillance excessive des salariés : sanction de 40 000 euros…" (press release on SAN-2024-021 of 19 December 2024, dated 4 February 2025 on the page). https://www.cnil.fr/fr/surveillance-excessive-des-salaries-sanction-de-40-000-euros-entreprise-secteur-immobilier
- Garante per la protezione dei dati personali, Provvedimento del 6 giugno 2024, documento di indirizzo on e-mail metadata at work [doc. web 10026277]. https://www.garanteprivacy.it/home/docweb/-/docweb-display/docweb/10026277
- Office of the Data Protection Ombudsman (Finland), FAQ "Working life". https://tietosuoja.fi/en/faq-working-life
- Ministry of Economic Affairs and Employment (Finland), "Act on the Protection of Privacy in Working Life", MEAE brochures 6/2019. https://tem.fi/documents/1410877/2947153/Data+Protection+in+Working+Life/709276ad-696d-41b3-aa31-a080116c4f5e/Data+Protection+in+Working+Life.pdf
- European Parliament Legislative Observatory, procedure 2025/0360(COD), Digital Omnibus (Omnibus VII) (fetched 2026-11-20). https://oeil.secure.europarl.europa.eu/oeil/en/procedure-file?reference=2025/0360(COD)

The AI Act, the Digital Omnibus on AI and the GDPR are already in evidence.md. They are cited here for provisions r13 did not quote.

## Unreachable

- ICO, "Data protection and monitoring workers" and "Specific data protection considerations for different ways or methods of monitoring workers" (October 2023), and the ICO's monitoring-at-work impact assessment PDF: 403 to automated requests. Unverified. Their content is known only from search snippets and is not used.
- Légifrance, CNIL deliberation SAN-2024-021 full text: 403. The CNIL press release is used instead.
- EDPB-EDPS Joint Opinion 1/2026, January 2026 file copy (`/2026-01/…`): 403. The April 2026 copy of the same opinion (`/2026-04/…`) was reachable and is used.
- Finlex English translation of Act 759/2004: the page returned only a site shell, and both PDF links returned 404. The Act's own wording is not quoted. The ministry brochure is used instead.
- CNIL press release on the Amazon France Logistique sanction (guessed URL): 404. Not searched further.

## Not covered

- **Quotes from known sources.** The prompt asks for exact quotes of Article 6, Annex III point 4 and the related recitals. The AI Act and the Omnibus are known sources (r13 part HC), so I reused r13's quotes (Q-HC-3, Q-HC-6 to Q-HC-10) where they cover a provision. Everything else I quoted from the same saved texts as new quotes.
- **Commission Guidelines on the AI system definition (C(2025) 5053):** not fetched. The draft classification guidelines point to them (Q-MC-23). Recital 12 (Q-MC-16) is quoted instead. They would matter for whether the rule-based parts of a watcher are an "AI system" at all.
- **Final Article 6 guidelines and Commission guidelines on Articles 25–26:** not found. I did not search after the library page's last update (23 July 2026) beyond one web search.
- **Joint EDPB–Commission guidelines on the AI Act and GDPR interplay:** announced for 2026 (search lead only). Not found as published, and no primary source fetched.
- **EDPB-EDPS Joint Opinion 2/2026 on the GDPR Digital Omnibus:** not fetched. That Omnibus is not adopted (Q-MC-104), so it changes no current obligation.
- **Platform Work Directive (EU) 2024/2831** (algorithmic management; transposition date not checked): not fetched. It applies to platform work, not ordinary employment.
- **ECtHR Bărbulescu v. Romania (Grand Chamber, 2017):** not fetched. It is cited only inside WP249, and only in the earlier chamber ruling (Q-MC-63 context).
- **German, Dutch, Spanish, Nordic (other than Finnish) and Irish DPAs:** not checked, for budget.
- **Works-council co-determination in Germany (BetrVG §87(1) no. 6):** not checked in a primary source.
- **Whether WP249 was endorsed by the EDPB in May 2018:** not verified. The text is quoted as a WP29 opinion.
- **No rates.** This area has no measured rates. The Garante's 21 days is a guide value, not a measurement.
