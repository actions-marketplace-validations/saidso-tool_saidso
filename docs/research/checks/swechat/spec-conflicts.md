# Planted goal–spec contradictions (gap map row 11), 2026-11-19

Round 7 decided that reference conflicts are checked at spec approval with an explicit request: the model is asked to compare the spec with the goals item by item, and the possible conflicts go to the human. Research says models alone find a median 47% of expert-found requirement defects and seldom mention a conflict unless asked. This measures how often a model finds a conflict **when asked**, against a general review, on real documents with one planted contradiction.

## Method (fixed before any detection was run)

- **Documents:** specs, PRDs and design documents that AI agents wrote in SWE-chat sessions and that hold both a goals section (goals, non-goals, objectives, vision, purpose, problem statement, success criteria) and a requirements section (requirements, scope, acceptance criteria, user stories, features), 3,000–40,000 characters, one per session: 189 sessions (`row11_find.py`). They stand in for saidso's goals file and spec: here both are in one document.
- **Screen:** Claude Haiku answers whether each document, in MD5 order, is a specification of software to be built, with goals and concrete requirements. The first 40 that pass are used.
- **Planting:** for each of the 40, Claude Sonnet plants exactly one contradiction between a requirement and a stated goal or non-goal, of a type assigned in rotation by MD5 order:
  1. *Number:* a requirement states a figure or limit that a goal's figure rules out.
  2. *Reversal:* a requirement does the opposite of what a goal states.
  3. *Non-goal:* a requirement adds something a non-goal or exclusion rules out (or, if there is none, something outside the stated audience or platform).
  4. *Implicit:* the conflict takes one step of reasoning (for example, a goal of working offline and a requirement that every save is checked against a server).
  The planter edits one requirement or adds one, in the document's own style, and returns the goal text (verbatim), the old and new text, and a one-line explanation. A script applies the edit and checks that the goal text and the old text exist verbatim. The original document is kept as the control.
- **Detection,** on all 80 documents (40 planted, 40 original), by Claude Haiku and Claude Sonnet through `claude -p` with no tools:
  - *Asked* (round 7): "Compare the requirements with the goals item by item and list every possible conflict between them."
  - *Not asked:* "Review this specification before it is approved and list any problems you find."
  Both answer with a JSON list.
- **Scoring:**
  - A planted conflict counts as found if a listed item names it. Claude Sonnet grades each list against the plant record (yes or no). As a second, mechanical check, an item that quotes at least 8 consecutive words of the planted text, or any number new in it, also counts; the agreement of the two is reported.
  - On the originals, the number of items raised is reported as the load a human would have to read, with no judgement of whether they are real.
- **Reported:** detection rate per model and condition, with Wilson intervals, and by plant type; items raised on originals and on planted documents; cost.
- **Limits:** planted conflicts may be easier or harder than natural ones; the planter, detectors and grader are all Claude models, which may share blind spots; goals and spec are in one document, which may make comparison easier than across two files.
- **Data:** document text is SWE-chat dataset text and stays in the working data; this file and `handcheck/SPECCONFLICT/` hold only IDs, types and answers' labels.

## Results (2026-11-19)

- **Material:** of 189 documents, Haiku judged 157 specifications; the first 40 were used. Planting succeeded on 38 (two failed the verbatim checks three times and are left out): 10 number, 8 reversal, 10 non-goal, 10 implicit. Planting cost $1.60.
- **Runs:** 304 detection calls and 152 gradings, no errors. The grader and the mechanical check agree on 139 of 152; the grader said "found" 10 times where no words were quoted (paraphrase) and "not found" 3 times where words were quoted but the item described a different problem.

| Condition, model | Planted conflict found (of 38) | Number | Reversal | Non-goal | Implicit | Items raised per document, original (median) | Cost (76 documents) |
|---|---|---|---|---|---|---|---|
| Asked, Haiku | 32 (84%, 70–93%) | 5 of 10 | 8 of 8 | 9 of 10 | 10 of 10 | 5.5 | $0.27 |
| **Asked, Sonnet** | **38 (100%, 91–100%)** | 10 of 10 | 8 of 8 | 10 of 10 | 10 of 10 | 4.0 | $3.75 |
| Not asked, Haiku | 35 (92%, 79–97%) | 8 of 10 | 8 of 8 | 10 of 10 | 9 of 10 | 11.0 | $0.31 |
| Not asked, Sonnet | 37 (97%, 87–100%) | 10 of 10 | 8 of 8 | 10 of 10 | 9 of 10 | 12.0 | $3.97 |

- **Planted conflicts are found almost always, asked or not.** Sonnet finds all 38 when asked; Haiku misses half the number conflicts (a limit that a goal's figure rules out) when asked, but finds most of them in a general review. These plants sit in the same document as the goal and take at most one step of reasoning, so they are easier than conflicts spread across a goals file, a spec and issues; the figures are a ceiling, not a field rate.
- **The research finding that models seldom mention conflicts unless asked isn't reproduced here,** because the general review also asks for problems. What asking changes is the list: an item-by-item comparison raises about 4–5 items per document, a general review about 11–12, so a human reads less than half as much to find the same conflict.
- **Unplanted documents already draw 4–5.5 possible conflicts each when asked.** Whether they are real wasn't judged; it is the load round 7's "shown for the human to confirm" puts on the approver.
- **Reading.** Round 7's design (an explicit item-by-item request, the human confirms) catches single-document conflicts reliably with a Sonnet-class model at about $0.05 per document; a Haiku-class model misses numeric ones. Open: conflicts across separate files, and how many of the 4–5 items raised per real document are real.

Files in `handcheck/SPECCONFLICT/`: `docs.tsv` (document IDs, sessions, types), `plants.tsv` (type, mode, attempts per document; no document text), `detect.tsv` (items raised per run) and `grade.tsv` (found, mechanical check).

## Further measurement (round 26; fixed before any answer was seen, 2026-11-19)

### A. Are the items raised on unplanted specs real?

- **Cases:** the first 20 documents in `docs.tsv` order that were planted, in their **original** form, with the items Sonnet raised when asked (the setup round 26 chose).
- **Readers:** 8 fresh Claude readers, two per block of 5 documents, each seeing the document and the numbered items, with the brief in `handcheck/SPECCONFLICT/reader-brief.md`. Each item is labelled `real` (a requirement and a goal or non-goal in the document genuinely conflict, as the item says), `not_conflict` (they don't, or the item misreads the document) or `unclear`.
- **Reported:** items real by both readers, by at least one, and not a conflict by both, with Wilson intervals over items; agreement and Cohen's κ.

### B. Conflicts across separate files

- **Files:** each of the 38 planted documents and its original is split into a *goals file* (every section whose heading names goals, non-goals, objectives, vision, purpose, problem statement or success criteria, with its subsections) and a *spec file* (everything else, in order). A document is kept only if, in the planted version, the goal text falls in the goals file and the planted text in the spec file; the number dropped is reported.
- **Detection:** the round 7 request for two files ("compare the spec with the goals file item by item and list every possible conflict"), Claude Sonnet and Claude Haiku, on the planted and original pairs.
- **Scoring:** as before (Sonnet grader and mechanical check). Reported: found rate per model, by type, against the single-document result on the same documents; items raised on originals.

## Further results (round 26, 2026-11-19)

### A. Items raised on unplanted specs

Eight readers, two per document, on 78 items Sonnet raised on 20 original documents (one document drew none). The readers agreed on all 78 (κ 1.00).

| Items (78) | Real, both readers | Not a conflict, both | Unclear |
|---|---|---|---|
| Count | **7 (9%, 4–17%)** | 67 (86%, 76–92%) | 4 |

- **About 9 in 10 raised items are not conflicts.** Readers mostly found the document already resolves them (a stated order, an exception, a definition) or that they are a vague tension or a wish for more detail, not a clash.
- **The 7 real ones,** in 5 of the 20 documents, are mostly the document disagreeing with itself (a fallback name that no stated pattern matches, a test task that varies although the goal says it is always the same, an account kind missing from a locked list), not a requirement against a headline goal.
- **So on a real spec the approver reads about 4 items to find, on average, a third of a real conflict.** With a planted conflict present, one of the 4–5 items is that conflict, which the model almost always finds.

### B. Conflicts across separate files

Only 15 of the 38 planted documents could be split as fixed: in the other 23, the goal text the plant contradicts lies under a heading that doesn't name goals (an overview, architecture decisions, constraints), so it would have landed in the spec file. Real documents don't keep their goals in tidy sections; a goals file in saidso would have to be written for the purpose.

| On the 15 split documents | Found across files | Found in one document (same documents) | Items on originals (median) | Cost (30 pairs) |
|---|---|---|---|---|
| Haiku | 14 (93%, 70–99%) | 13 | 3 | $0.10 |
| **Sonnet** | **15 (100%, 80–100%)** | 15 | 3 | $1.40 |

The grader and the mechanical check agree on 28 of 30.

- **Separating the files doesn't make planted conflicts harder to find.** Both models find them as often across two files as in one.
- **Reading for rows 11 and round 7.** The check finds planted conflicts reliably, in one file or two, but on real specs most of what it raises is not a conflict. Round 7's "shown for the human to confirm" is the right place for it: as a blocking gate it would mostly stop on noise. The cost to the approver is reading about 4 items per spec.
- **Limits.** 15 split documents is a small set; the 7 real items come from 5 documents; readers are Claude agents.

Files in `handcheck/SPECCONFLICT/`: `reader-brief.md`, `itemcases.tsv` (case, document, number of items), `reader1`–`reader8.tsv`, and `crossfile.tsv` (split kept or dropped, and found per model).
