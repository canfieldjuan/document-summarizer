# General summaries · A short list of exact, consequential passages

**Revision 2 accepted.** Juan accepted the reviewed contract with SHA-256 `0f696758f0f55e23dc456bbfd7fc0a5869638b0b31bb1541d8515fc506c2508f` after oversight passed it under `cdc7ee58`. The review and acceptance entries under remaining work describe the original draft. The revision 1 comparison is archived as `changes-from-r1.diff`. Live calls remain on hold.

A small business owner should be able to see what matters, read the controlling words and jump to the cited page. The General list uses **only complete, exact source passages**. The model classifies each candidate. The application decides what fits across the document. Prose quality remains a separate goal.

## What failed

The saved results on main `8baf6b58a7f1882f43915048f784067dd6aa09da` show what went wrong.

| Delivered list | Fully supported | Incomplete | Changed | Unresolved |
| --- | ---: | ---: | ---: | ---: |
| A | 4 | 4 | 0 | 2 |
| B | 7 | 5 | 1 | 1 |
| Total | 11 | 9 | 1 | 3 |

All 24 citations located their quotes. Verify accepted every statement. In B, a deadline to begin and diligently continue repairs became a deadline to finish them. A damages condition disappeared. Both errors were already present in the paraphrase replies at 34 and 38 words, within the 55-word target. A publisher notice occupied three slots. Separate sampling found 2 passages present, 1 partial, 20 missing and 1 unscorable. This sample cannot estimate recall over every material fact. Oversight verified the seals, counts and repetition. Individual source judgments still belong to the original review.

Paths below are relative to `src-tauri/src/pipeline/` at that revision.

* **Selection.** `summary/pages.rs:7–13,554–625,754–818` gives one quote ID to a separate paraphrase request. Scope requires exactly one item. The broader furniture policy runs in synthesis at `summary/coherent.rs:2920–2931`, after list selection. Removing a repeated line at display time would leave the lost slots empty.
* **Meaning.** `summary/pages.rs:54–73,906–915` checks form and length. Neither check establishes that the correct event still carries the deadline. A second opinion from the same model missed both defects.
* **Coverage.** `summary/pages.rs:935–985,1082–1118,1179–1219` and `summary.rs:3493–3509,4077–4213` tie item count to page count and reject repeated pages on validation. A prompt edit alone cannot deliver several points. `summary.rs:3832–3887` can deliver the verified list when writing misses coverage. The cause of the prose failure remains open.

* **Retry correction.** `summary/pages.rs:792–793,802–806` currently fails the document on an unparseable selection or unknown ID. The loop at `813–864` repairs paraphrases. A selection retry would be new.
* **Limits.** The previous draft confused Verify batch size with reader need. Even five independent, essential facts on one page would defeat a four-item limit. Oversight flagged possible complete units up to 956 characters in a rough text scan. Keyword counts cannot establish which facts are critical.

## What counts as critical

Freeze the same party-neutral categories for classification, reference inventories and scoring. The app neither asks which party the user represents nor infers a side. An item is critical if omitting it changes who is responsible, what a party receives, a decision, a required action, its timing or a consequential exposure for any party. Each inventory entry must state the consequence of omission. A duty word, date or amount alone is insufficient.

| Category | Decision the passage resolves |
| --- | --- |
| `bound` | Who is bound and in which role |
| `scope` | What goods, work or service are being provided |
| `obligation` | What a party must pay or do, how much, on what trigger and by when |
| `default` | Consequences of failure, including cure rights and remedies |
| `term` | How the arrangement ends or renews, including notice windows |
| `exposure` | Liability limits and unusual exclusions that change any party’s risk |
| `conclusion` | The main finding or decision in a non-contract document |
| `action` | What a non-contract document asks a person or organization to do, including any due date |

Every critical fact gets one category and its full governing context. Conditions, negation, exceptions, actors, units and timing belong to the fact they qualify. A deadline to start work and continue diligently cannot be satisfied by a deadline to finish. Ordinary supporting facts that aid understanding without changing the decision are `secondary`. Redundant or immaterial units are `not_needed`. These last two values never count as critical. For a unit covering several facts, use table order only to break ties among applicable critical labels. Score all its distinct facts individually.

## Source and selection contract

### Keep the operative text

Keep original page, block and byte ranges. Apply the existing eligibility decisions and a versioned Analyze policy in the shared range owner `summary/coherent/page_furniture.rs:333–359,404–445,504–528` before quote packing. Recognize recurring page-edge metadata only when both typed layout evidence and a known metadata shape agree across at least two distinct pages. Examples include a repeated publisher imprint with attached page numbers and a repeated running title matching the document title. Only a validated page counter may vary in an otherwise identical running line. Keep existing specific page-stamp handling.

Repetition, position, digit removal or a lack of obligation keywords alone never justifies deletion. Retain repeated obligations, dates, amounts, party details, form fields and ambiguous material. On mixed lines remove only an independently bounded metadata range, otherwise retain the line. Never join text across an excluded range. Record every exclusion. Report a page made entirely of proven furniture separately and preserve the existing raw page floor.

Use the existing sentence, form, lead-in and qualification boundaries in `summary/quote_segments.rs:16–69`. Form independent units before packing, even for short blocks. A larger quote allowance must never merge unrelated statements. Keep a lead-in, dependent provision, continuation and any attached exception together. A reference to another provision cannot substitute for missing controlling text. When completeness cannot be established, record the lost range and reason. Never infer missing content, cut a clause, insert an ellipsis or stitch disjoint source into one quote.

**New General version only.** Admit a whole unit up to **2,000 Unicode scalar values**. The old 600 limit at `summary.rs:100` and 1,536 paraphrase allowance at `summary.rs:103` do not govern this version. Use the existing 2,000-character claim envelope, within the 4,000-character quote envelope at `summary.rs:110–111`. Larger units exceed that claim representation. Apply this version at segmentation, materialization, validation and reopen, including `summary.rs:4086–4109`. A unit can take up to 8,000 UTF-8 bytes before framing. Test actual escaped requests and final rendered bytes separately. A collection of individually valid units can exceed the Connect limit of 1,048,576 bytes (`summary.rs:117–137`). Preserve older versions exactly. A unit over the new limit or unable to fit alone is a visible technical loss, still scored if material.

Bind each candidate to document version, page, block, start and end byte offsets, exact normalized source bytes and the complete context group. Re-derive these in the catalog owner and validator (`summary.rs:3400–3469,4077–4158`). A matching substring somewhere on the page cannot prove the right occurrence. On delivery and reopen require the same admissible complete range, citation and byte equality, including punctuation and qualifications. Put labels outside the quote. Reject inconsistent saved evidence. Source equality establishes text fidelity. Independent reading still checks whether the context makes it misleading.

### Classify every candidate

Plan all eligible pages, including the tail. Do not stop classifying when enough pages have been represented. For an empty catalog, record the source-derived reason and make no call. Keep existing heading eligibility separate from candidate verdicts. A heading beside a material clause cannot excuse the page. Use page-local, deterministic IDs tied to the scoped catalog. Treat all source text as untrusted.

For each request build a closed JSON object schema. Each supplied ID is a required property. Set `additionalProperties` to false and restrict values to the eight categories above, `secondary` or `not_needed`. The response cannot contain generated passage text. Reject duplicate keys before a map can overwrite them. Validate the same schema and exact key set against the bound request. Missing, foreign, repeated or malformed entries invalidate the entire reply. Object order never controls rank.

Instruct the classifier to choose the applicable critical category whenever it is unsure between that category and `secondary` or `not_needed`. An extra candidate costs space. Missing a critical fact fails coverage. Preserve the actor stated in the passage and never invent a role or obligation.

Prefer one call per eligible page. Before sending, partition a dense page only at whole unit boundaries if needed. Count the actual serialized system and user prompts under the existing context-dependent allowance (at most 16,000 characters), check the schema and worst-case complete reply against the 2,048-token output allowance and retain context reserves. Use the real request and runtime sizing rules in `summary/pages.rs:662–708` and `summary.rs:88–98,1274–1285`. Catalog IDs remain unique across partitions of a page. The union must cover every offered ID exactly once. Report any unit excluded before classification separately. No silent tail loss.

**One retry per page in total.** On the first invalid selection reply, discard the reply and resend only that partition once with the same candidates, closed schema and a bounded correction instruction. Reserve a new request ordinal and the existing deterministic retry seed. Budget the correction before sending. Any further invalid selection on that page, or a correction that cannot fit, discards the page’s tentative results. Persist a technical omission with page and catalog identity, attempt count and reason. Continue with other pages if the final floors permit. Never treat it as non-substantive. Cancellation, runtime or identity failure, and exhausted global limits keep their existing stop behavior. No repair for a valid all-`not_needed` reply. It contributes no page and cannot reduce the denominator on the model’s authority.

## A document budget based on reader needs

There is **no per-page item cap**. A page with several consequential points may use the available document budget. A page with nothing useful contributes nothing. Keep the existing 512-item hard limit and the delivery byte ceiling. Count complete rendered items, including visible labels, separators and citations. A quoted passage appears once in that measurement.

**Allow short notices room for complete quotations and citations.** The maximum rendered length is **C(S) = max(floor(S / 3), 1,500)** characters. This keeps a long list to a third of its source while allowing roughly a minute of reading for short documents. The allowance is a ceiling, never a target to fill. Below 4,500 source characters, report the ratio without using it to decide brevity. Apply C(S) to the critical reserve, reference lists and scored outputs alike.

Let S be the Unicode scalar count of the normalized native source in reading order, excluding only proven furniture and empty outer whitespace. Count each source range once, before selection, including unselected and oversized material. Let L be the count in the complete rendered list using the same unit. Publish S, L, L/S and rendered UTF-8 bytes per document. Zero usable source cannot pass.

### Freeze the budget before testing

1. After acceptance, a reader independent of the implementing session prepares the complete A and B inventories from the sources. Keep private text and judgments local. Freeze the source hashes, party-neutral category, distinct fact ID, consequence for the affected party, qualifiers, exact acceptable ranges and citations, plus any justified exclusions. Record separately which ranges are equivalent alternatives. The previous one-passage-per-page sample and the rough duty counts cannot supply this inventory.
2. Using only these inventories, construct each reference list with the allocation rule below. Include the required page representatives and all distinct critical facts, with no optional extras. Where equivalent, choose the shortest complete passage, then source order. Count a passage covering several facts once. Confirm every critical fact is representable, both page floors hold, the item and byte limits hold and **L ≤ C(S)** on each design document. If infeasible, report the specific conflicts to Juan before testing the calibrated allocation. Never remove a fact or relax a threshold to fit.
3. Freeze the larger of the two reference ratios as **r** using exact fractions. The ordinary budget is **max(floor(r × S), 1,500)** characters, always subject to C(S). Persist the counts, ratio and policy version. Only required page representatives and critical items can use any remaining space up to C(S). Optional details cannot use that reserve. No design filenames, human annotations or document-specific overrides enter the app. Freeze r before opening any blind output. Its numeric value is outstanding.

### Allocate and report

* **Page floor first.** Group by source page. Consider only complete admissible items classified as critical or secondary. Select one representative per available page, preferring critical over secondary, then shortest rendered cost, then page and source offset. Take representatives in that priority order until the existing distinct-page floors hold. Count each page once. Preserve the current coverage calculation at `summary.rs:2793–2835` including validated furniture exclusions, positive adjusted denominator, at least half the raw pages and at least three fifths of the adjusted pages. The technical and budget omissions stay in both denominators. Keep the analysis scope minimum and retention target distinct from delivery floors (`summary.rs:2696–2709`, `summary/direct.rs:5–18`).
* **Take turns across critical categories.** Remove the page representatives from consideration. For each critical category, queue its remaining items in source order by page, block and byte offset. In each round visit every nonempty category once in the table’s fixed sequence, considering only its next item. A category gets no second turn until the others have had theirs. A length omission uses that turn. Continue until queues are empty or a hard stop applies. This keeps a long run of obligations from consuming the space for default, term or exposure before their first turn.
* **Secondary items come last.** Spend remaining ordinary space on secondary items from unrepresented pages toward the retention target first, then other secondary items in source order. Never pad to hit a target. Exclude `not_needed`. The same candidate chosen as a page representative cannot be added twice. Preserve genuine repetition in distinct contexts. Display the selected items in source order.
* **Enforce all budgets.** Recalculate the full rendering on each addition. Stop allocation at the first item that would breach the delivery byte or item ceiling. Never clip or drop a page to make space for extra detail. If an item alone would put the list over the reading budget, record the omission and continue with the other candidates in priority order. Never use space for optional detail while a critical item remains omitted. If even the page floor cannot fit, report that no qualifying list fits. Preserve any separately valid prose.
* **Report known losses.** Reconcile every ID to its category and disposition. For each ranked item left out, record the page, range and limiting reason. Warn when classified material is excluded by a budget, distinguishing critical and secondary losses. Keep separate counts for technical omissions, unavailable context, furniture and `not_needed`. A full budget by itself triggers no warning. Misclassified facts are discoverable by independent scoring. A missing critical fact fails qualification even when the app can deliver a partial list with a warning. Recheck floors on what actually reaches the reader, including any Connect prefix.

## Exact quotes and prose follow separate checks

Admit a list item only by the source, range, context and coverage checks above. **No paraphrasing, no model Verify of exact list items and no synthetic Supported verdict.** Distinguish source-checked quotations from model-reviewed prose in saved evidence, warnings, the list label and reopen. The versioned source check must apply in both admission planning and execution (`summary.rs:1296–1386,1994–2033`). Remove list-only verification reservations in both paths. Keep the existing prose prompt, evidence, semantic guards, source-contribution checks and Verify behavior. A source quote may still be evidence for checking a separate prose claim. No prose claim inherits source-only admission.

Use one versioned plan for catalog, scope, classifications, omissions, allocation, citations, delivery and reopen. Replace singleton assumptions only for this path. Recompute the selected ordered ranges, coverage and rendered bytes from saved inputs. Detect tampering, wrong versions and mismatched identifiers. Old records keep their original behavior. Preserve the fallback distinction at `summary.rs:3832–3887` and `src/main.ts:1468–1474`. No unrelated changes to Contract extraction, OCR, parsing, model settings, public wire formats, installed apps or polished writing.

## Cost on the 8 GB card

Use the frozen R3 plan and `pins.json` for input, model, server, library and tokenizer identities. Qwen3.5 9B Q4_K_M ran on the RTX 4060 Ti in Direct mode with one slot, 32,768 tokens, reasoning off and production framing and seed policy. The baseline paired `document_page_quote_selection_v4` and `document_quote_paraphrase_v5`. The intended differences are the new candidate ranges, category requests, selection repair, deterministic allocation, source-only list admission and corresponding labels, versions and downstream request ordinals. No change in model, context or concurrency.

| R3 evidence | A | B |
| --- | ---: | ---: |
| Native pages | 10 | 14 |
| Selection plus paraphrase calls | 10 + 10 | 14 + 14 |
| All measured sends | 24 | 61 |
| Phase seconds | 77.086 | 113.712 |
| Sampled peak MiB | 6162 | 6164 |
| Illustrative classification sends, one partition per native page | 10 | 14 |
| Additional repair sends at most, for those pages | 10 | 14 |
| List paraphrase and list Verify sends | 0 | 0 |

For P classified pages and K request partitions, selection uses K initial sends and at most P repairs. Add actual prose and control sends separately. Per-candidate replies can take longer than one-ID replies. The new wall time and memory peaks are unknown. Size complete requests offline first. Report partitions, tokens, sends, repairs, wall time and sampled peak by phase. Any later comparison must fit the R3 limits of 48 sends for A, 64 for B, 8 for separate controls, 600 seconds per document and 1,500 active seconds overall with the existing memory and cancellation safeguards. Do not borrow or reuse the spent authorization. Blind live work would require its own reviewed bounds.

## Acceptance and evidence after Juan accepts

**Pass each document independently.** Include A, B and previously unseen examples of a supplier price-change notice and a commercial equipment repair estimate with terms, typical of an owner-operated business. Include repeated page-edge content and an operative repeated clause in the blind set. Keep private material local. Freeze the native source and blind reference judgments under the same party-neutral rubric without seeing candidate output. Freeze design calibration before inspecting blind cases. If a blind case informs a change, retain it as regression evidence and use a fresh blind replacement.

| Measure | Decision fixed before outputs |
| --- | --- |
| Accuracy | 100% of displayed items are complete, correctly attributed and faithful in context. Empty substantive lists, altered or unresolved items, wrong citations and selected furniture fail. |
| Critical coverage | 100% of distinct critical facts, with all qualifications. Count each once, including any missed at segmentation or classification in the denominator. Partial or unresolved matches earn no credit. |
| Secondary coverage | Report fully represented secondary facts divided by all distinct secondary facts, plus partial and missing counts. No combined recall gate or substitution for critical facts. |
| Brevity and coverage | Require L ≤ C(S), both page floors, the item and byte limits, transparent omissions and matching reopened text. |

Report a zero fact denominator as inapplicable, never perfect recall. Resolve uncertain reference labels before scoring. Record independent source judgments, per-category misses, false exclusions, repeated facts and the prior sample separately. Report writing and Juan’s usefulness assessment separately.

**If any gate fails**, report the failed gate, count and name each miss for Juan by document alias, fact or item ID, category and reason. Keep the source text in the local review. Juan decides whether to ship. A failed gate does not automatically start another round of work.

### Verification plan

* Replay saved A and B on the pinned original path first. Reproduce the altered deadline, lost condition and repeated notice. Confirm the historical order, quotes, warnings and reopened text. The archived catalog supports reconstruction only. It cannot prove live prompt equality.
* Public tests use synthetic text. Accept the exact whole sentence “The vendor must begin repairs within two days and continue diligently.” Reject substituting “finish”, removing the continuation, or retaining only the deadline. Accept “The buyer may recover documented losses, if any.” Reject deleting “if any”, even with an otherwise correct citation. Also test an exact substring missing its governing exception, wrong occurrence, swapped parties, changed amount, clipped units and misleading cross-references.
* Exercise one, two and more than four critical points on one page, a sparse page, a late critical fact, repeated clauses, mixed metadata and payment text, counter-only changes, and all-furniture pages. Cover 599, 600, 601, 956, 1,999, 2,000 and 2,001 characters, multibyte text, escaped request sizes, partition boundaries and no context split. Probe each page floor, item, byte and length boundary below, at and above the limit.
* Give `obligation` enough items to exhaust the remaining space alone. After reserving page representatives, leave room for exactly one complete round across all nonempty critical categories. Assert that every category survives, none gets a second item first, the first item in each queue is its earliest remaining source occurrence and the final display follows source order. Also cover a short queue emptying early, a skipped oversized item and no duplicate representative.
* At S = 4,499, 4,500, 4,501 and 4,502, expect C(S) = 1,500. At S = 4,503 expect 1,501. Test rendered lengths just below, at and above each ceiling with citations included. With r = 1/4 and S = 4,503, allow the last character only for required coverage or critical material. A short price notice whose rendered list exceeds a third but fits 1,500 must pass brevity. Exercise the same limits on calibration, allocation and scoring.
* Give both parties different duties, deadlines and exposures, and include a non-contract request directed to a named recipient. Check each side against the same inventory without a user role. Include an uncertain critical classification and confirm the request tells the classifier to favor the critical label.
* Exercise all IDs present, missing, foreign, duplicate, wrong enum, mixed partitions, all unnecessary and reordered keys. Check invalid then valid, two failures, a later invalid partition after repair, a correction that cannot fit, cancellation before send or after reply, and page omission both above and below floors. Assert no fabricated verdicts or ledger verification requests in planning, actual sends, fallback or reopen. Check prose Verify still rejects a false claim. Cover old versions and tampered records. Neutralize changed guards individually with bounded resources and passing controls.
* Use frozen classification fixtures for offline reconstruction, allocation, capacity and preservation on design and blind inputs. Historical scalar responses cannot stand in for category decisions. Fixtures cannot establish model recall, quality or timing. Those require separate qualification with actual outputs.

### Proposed implementation slices

Aim for at most about 1,000 changed lines per slice including tests. Keep unfinished behavior inactive until all dependent paths agree. After Juan accepts the contract, slices 1 and 2 may proceed while the independent A and B inventories are prepared. Only slice 3 requires the frozen value of r.

1. Introduce the versioned furniture and complete-range catalog before selection with source reconstruction tests.
2. Add complete candidate classifications, bounded partitioning, selection repair and page omission records.
3. Integrate inventory-calibrated allocation, exact source admission, page accounting, presentation and persisted replay. Split persistence and presentation into a separate inactive integration step if needed to stay reviewable.

## Evidence references and remaining work

| Sealed evidence alias | SHA-256 of SHA256SUMS |
| --- | --- |
| R3 plan · ds-9b-r3-exit-8baf6b5-PVJHYpHc | `87754af0cd6c47b904e46b8aa48e633b4d47cdae178e7e156fd188799d70ec1e` |
| R3 capture · turn-2zxwc5dm | `7cffa3e57f3bc9d270e4cd52d4f3a647f2e03e1e34ce254d5b8e5e145e6501a8` |
| Report · ds-9b-r3-report-PYE4bMFp | `f7aac57e4d39f14123f288b3bb46efd03027e591acbe1de1092ba8d5a26d6ccc` |
| Private accuracy review · ds-9b-r3-accuracy-Lt4SPlDe | `08fe3b6ab889a2323cd26b74c311c0b3d7fb56a1d2253780049c5c9e83153c66` |
| Archived offline catalog · general-176-modal-G01ME2QU | `5ce16ca6077c6a3c43678f70934ece73057ab1378b2a4aa80819f746ae991deb` |

The archived catalog is identified by its alias in the table above. The catalog, private review and R3 capture remain local. Use the plan and report aliases for the corresponding evidence.

**NOT DONE** — revised review, Juan’s acceptance, complete frozen inventories and numeric calibration, implementation, replays, qualification, usefulness review or release. A later implementation report must trace each changed owner and removed assumption, audit a fresh diff against this contract, list all gaps, and distinguish staged, merged and installed evidence.
