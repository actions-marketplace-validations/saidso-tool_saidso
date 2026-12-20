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
