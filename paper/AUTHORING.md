# How the review papers are written and built

The papers in this folder are scoping reviews written from the checked claims in `../docs/research/evidence.md`. They follow the structure of PRISMA-ScR, the reporting guideline for scoping reviews. Each statement of evidence in a paper is tied to the claim IDs it rests on, and the build tool refuses to build a paper whose statements aren't backed by those claims.

Build: `cargo run --release --bin build-paper -- review --dir paper` (run from the project folder). It writes `paper/review.html` and `paper/review.pdf`, and prints warnings and errors. Add `--no-pdf` for a faster check.

## Files

| File | What |
| --- | --- |
| `src/<name>.html` | The paper's source: an HTML fragment with the markup below |
| `src/<name>-refs.json` | Its references |
| `style.css` | Shared journal-style layout |
| `<name>.html`, `<name>.pdf` | Built output. Don't edit them by hand |

## Hard rules

1. **Only checked evidence.** Every statement about what a study, product or document found or says goes in an `<ev>` element that names the claim IDs it rests on. A claim whose verdict is Contradicted, Not in source or Unverifiable can't support a statement. It may be cited only in a statement *about* the error, marked `refuted`.
2. **Numbers must be in the cited claims.** Every number inside `<ev>` must appear in the full row of one of the cited claims, including its quote. Years don't need to. A figure you calculate goes in `calc="inputs = result"`, and its inputs must be in the cited claims. Calculate only within one study and one unit.
3. **No pooling across studies.** Report each study separately, with its design, N, setting and vendor tie where it matters. Don't build one conclusion out of separate datasets.
4. **Nothing personal.** A paper, its references and its metadata name no private projects or people other than the cited authors. The build fails if any term listed in the untracked file `.private-terms` at the project root appears.
5. **Public-style main text.** No claim IDs, run numbers (`r7`), or internal file paths before the back matter. Refer to a research report as "Report 7" if needed. The appendix maps every statement to its claim IDs automatically.
6. **No product decisions.** The owner designs the product. Papers can describe a gap or an open design question, but they don't recommend a design.
7. **Say "not found" plainly.** A question with no direct evidence is a result: state it, and list the closest proxies as proxies.
8. **Plain, precise English.** Short sentences. Units and settings on every rate (per task, per pull request; real projects or a constructed benchmark). Quotations only where the claim row has the exact words, and keep them short.
9. **Own measurements stay apart.** Claim rows whose verdict says "Own measurement" (for example the SWE-chat rows, C-3641 to C-3660, C-4415 to C-4419, C-4514, C-4516 to C-4519, C-4526, C-4530 to C-4546, C-4548 to C-4551, C-5083 to C-5095, C-5310 to C-5332, C-5576 to C-5579, and the AIDev rows, C-4400 to C-4414, C-4420 to C-4423, C-4515, C-4520 to C-4525, C-4527 to C-4529, C-4547, C-6468 and C-6469) are the project's own analyses. Cite them only in sections labelled as the authors' supplementary analysis, with that analysis's own Methods paragraph and Limitations. Never mix them into a statement with reviewed evidence, and never present them as a published study.

## Markup

```html
<script type="application/json" id="meta">
{"title": "…", "shortTitle": "…", "kicker": "Working paper · not peer reviewed", "type": "Scoping review",
 "authors": "…", "dateline": "17 November 2026 · Evidence checked 16 November 2026", "description": "one sentence"}
</script>

<section class="abstract">
  <h2 class="unnumbered">Abstract</h2>
  <p><span class="k">Background:</span> …</p>
  <p><span class="k">Objectives:</span> …</p>
  <p><span class="k">Methods:</span> …</p>
  <p><span class="k">Results:</span> …</p>
  <p><span class="k">Conclusions:</span> …</p>
  <p class="keywords"><span class="k">Keywords:</span> …</p>
</section>

<h2 id="intro">Introduction</h2>          <!-- numbered automatically: 1, 1.1 … -->
<h3>Objectives</h3>

<p><ev c="C-001 C-002">Sixteen experienced maintainers forecast a 24% speed-up, felt 20% faster, and took 19% longer
  with AI tools allowed [@becker2025].</ev></p>
<p><ev c="C-1915 C-1916" calc="18 / 12 = 1.5">…</ev></p>

<p>As [[tab-gaps]] shows, …</p>               <!-- becomes "Table 3", linked -->
<table id="tab-gaps"><caption>Evidence gaps by question</caption> … </table>
<p class="note">Note under a table.</p>

<table id="tab-verification"><caption>Claims checked per report, by verdict</caption>{{verdicts:r1-r7}}</table>
<!-- {{claims:r1,r3}} prints the number of claims checked in those runs -->

<section class="backmatter">
  <h2 class="unnumbered">Declarations</h2> …
</section>                                    <!-- References and Appendix A are added here by the build -->
```

Citations are `[@key]` or `[@key1; @key2]`, numbered by first appearance. For each `<ev>`, a cited reference should be the source of at least one of its claims. The build warns when it isn't.

## References (`src/<name>-refs.json`)

```json
{
  "becker2025": {
    "authors": ["J. Becker", "N. Rush", "E. Barnes", "D. Rein"],
    "year": 2025,
    "title": "Measuring the Impact of Early-2025 AI on Experienced Open-Source Developer Productivity",
    "venue": "arXiv preprint arXiv:2507.09089",
    "url": "https://arxiv.org/abs/2507.09089"
  }
}
```

Optional fields are `date` (shown instead of the year, for example "undated" or "2026-07-28"), `note` (for example "Vendor documentation") and `accessed`. The `url` must be the one the claims cite. For arXiv papers, the title and first author are checked against `checks/*-arxiv.tsv`. For other sources, take the title and authors from the saved copy in `sources/`, which `sources/index.tsv` maps from URL to file. Never invent bibliographic details. Use `authors` only for people printed as authors on the source (a byline, author block, or the account that opened an issue), not for names found only in page metadata or for editors who last updated a page. When no person is printed, leave `authors` empty and set `org` to the organisation that published it (corporate authorship, for example "METR" or "GitHub"); the reference list then shows the organisation as the author. For a personal open-source repository with no named author, `authors` is the repository owner's account as shown in the URL.

## Method facts (keep every paper's Methods consistent with these)

- **Questions** were set by the project owner before each search. The review was iterative: after each report, a new angle was added to target the gaps the earlier reports left. No protocol was registered.
- **Reports 1–6** were written by Google Gemini's deep-research mode from fixed prompts (`../docs/research/reports/prompts.md`, which has the prompts in full), all on 16 November 2026. Reports 1 and 2 covered the full base question set (five questions). Report 3: AI agents gaming checks and leaving work unfinished. Report 4: delivering what was asked, in real projects. Report 5: founders and small teams. Report 6: rework and defects traced to specific changes. One report was saved twice: its hash matched an earlier copy, so it is counted once (Report 1).
- **Reports 7–11** were researched by AI agent workers (Anthropic's Claude) when Gemini could not complete the prompts. Report 7: the strongest evidence against claims A–E. Reports 8–10: who already detects which failures, how accurately each can be detected, and how a third-party tool can observe coding agents. Report 11: more products to fill the gaps in Report 8. Workers had to copy every quote from a saved local copy of its source.
- **Prompt rules for every report:** cite only primary sources; quote the source sentence for every number and give its URL; mark calculated figures; never pool studies; give the design, N, population, years, funder and vendor tie; rate strength with a rubric (Strong = randomised or credible quasi-experimental design, N ≥ 200, not run or funded by the tool's vendor, and a significant result; Moderate = one of these missing; Weak = two or more missing, or a survey or anecdote); answer "not found", with proxies, where there is no direct evidence.
- **Verification:**
  - Each report's text was saved and hashed to detect duplicates.
  - Every cited link was checked to resolve. Where a publisher blocked automated access, the DOI was confirmed through Crossref.
  - Every arXiv ID was checked against the arXiv API for title and authors.
  - For Reports 1–6, every claim not already covered by an earlier check was checked against its primary source. It got a verdict (Exact, Roughly right, Not in source, Contradicted, Unverifiable), with the source sentence quoted and the URL, in an append-only claim log.
  - For Reports 7–11, every quote was matched mechanically against its saved source copy (all matched), and key figures were checked by hand. There, "Exact" means the quote is in the source, so build statements on the quote, not on the worker's paraphrase in the Claim column.
  - Checks were carried out by an AI assistant (Claude), with scripts and by reading the sources, under the owner's direction. Verdicts were not independently double-coded.
- **Appraisal:** report-assigned strength ratings were re-examined, not trusted. Vendor ties, small samples, and conclusions built from separate datasets were logged as flags.
- **Deviations from PRISMA-ScR to state in Limitations:** no registered protocol; the search was delegated to AI research tools rather than run as documented database queries with search strings; no screening counts or flow diagram; single-coder verification; grey literature (company reports, vendor documentation) included and labelled.
- **Declarations:** Funding and Competing interests say "To be completed by the author before sharing." The AI-use statement names the tools that produced each report, Claude for the claim checks, the supplementary analysis and the drafting, and says the author is responsible for the content. Data availability: the claim log (verdict, quoted source sentence, URL and date per claim) is published with the paper in `evidence.md`; the saved source copies are held by the project.

## Structure (PRISMA-ScR)

Abstract (structured) · 1 Introduction: rationale, objectives and questions · 2 Methods: questions and protocol; eligibility; information sources and search; selection and verification of claims; data charting; appraisal of evidence; synthesis · 3 Results: the evidence base, with a verification table and a table of study characteristics, then one subsection per question · 4 Discussion: principal findings; evidence gaps (as a table: gap, what exists, what would close it); strengths and limitations; implications for research · 5 Conclusions · Declarations: funding, competing interests, use of AI tools, data availability · References · Appendix A, the evidence map.
