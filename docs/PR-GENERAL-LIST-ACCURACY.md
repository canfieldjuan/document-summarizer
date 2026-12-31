# General summaries · A short list of exact, consequential passages

**Revision 3 · draft for review.** Juan authorized drafting only. Revision 2 remains the accepted baseline (reviewed file SHA-256 `0f696758f0f55e23dc456bbfd7fc0a5869638b0b31bb1541d8515fc506c2508f`, oversight `cdc7ee58`, recorded at `a52c010`). No classifier change, allocation work or live calls in this draft.

A small business owner should see who is bound, what is at stake and where to check the terms. Use **complete, exact source passages**. Give one answer to each question the readable source answers and name every bound party. Represent enough distinct pages. Use remaining space for other answers and important passages. Tell the reader what was left out for space and which pages could not be assessed.

## Why the coverage rule needs to change

Revision 2 required every critical fact inside a list limited to about one third of its source. Oversight reported these independent inventory totals in `04613276`. Only the totals were used for this draft. The private key stays with the independent reviewers.

| Document | Critical facts | Union of their passages as a share of source | Multiple of the length ceiling | Share of source even without obligations |
| --- | ---: | ---: | ---: | ---: |
| A | 196 | 98% | 2.94× | 67% |
| B | 334 | 88% | 2.65× | 44% |

Even the best fit covered about 42% of critical facts in each. The old calibration ratio `r` is undefined. Retire it, its ordinary budget and the separate reserve. Keep the length ceiling.

### What the independent fit check found

[Oversight’s check of `f05118f`](https://github.com/canfieldjuan/document-summarizer/pull/182#pullrequestreview-6569854882) superseded the design pass. The number of answers within each slot is unbounded. The earlier draft reserved all of them.

| Measurement reported by oversight | A | B |
| --- | ---: | ---: |
| Independently tagged must-see facts | 40 | 68 |
| Answer passages alone as a share of the ceiling | 91%, with 9 facts unquotable | 110% |
| Including every separate governing clause | 176% | 207% |
| Questions answered | 12 | 12 |
| First answers and page coverage, including notices and citations | 39% | 30% |
| Facts shown after turns, assuming the cover rows are available | 37 of 40 | 59 of 68 |

The [independent rerun on `c9bec14`](https://github.com/canfieldjuan/document-summarizer/pull/182#pullrequestreview-6570243989) found that a passage can carry part of an answer or answer two questions. Of 65 facts spread over several passages, 64 occupied consecutive passages. With only one label, even grouping neighbors left A at 11 of 12 complete answers.

| Same frozen tags, simulated cover rows | A | B |
| --- | ---: | ---: |
| One passage and one label, share of ceiling | 30% | 25% |
| Questions answered completely by those reservations | 6 of 12 | 8 of 12 |
| Passages answering two questions | 5 of 51 | 13 of 80 |
| Neighboring passages and two labels, share of ceiling | 39% | 32% |
| Questions answered completely in that simulation | 12 of 12 | 12 of 12 |
| Must-see facts shown after turns | 37 of 40 | 55 of 68 |

These simulations measure fit, including citations, notices and page floors. They assume the printed rows are recoverable. The exact draft still needs an independent rerun. Only aggregate results were supplied. A reader must still check whether any answer is misleading in context.

## Earlier accuracy failures

The saved results on main `8baf6b58a7f1882f43915048f784067dd6aa09da` show what went wrong.

| Delivered list | Fully supported | Incomplete | Changed | Unresolved |
| --- | ---: | ---: | ---: | ---: |
| A | 4 | 4 | 0 | 2 |
| B | 7 | 5 | 1 | 1 |
| Total | 11 | 9 | 1 | 3 |

All 24 citations located their quotes. Verify accepted every statement. In B, a deadline to begin and diligently continue repairs became a deadline to finish them. A damages condition disappeared. Both errors were already present in the paraphrase replies at 34 and 38 words, within the 55-word target. A publisher notice occupied three slots. Separate sampling found 2 passages present, 1 partial, 20 missing and 1 unscorable. This sample cannot estimate recall over every material fact. Oversight verified the seals, counts and repetition. Individual source judgments still belong to the original review.

Unless marked `449522f` or qualified from the repository root, code references below are relative to `src-tauri/src/pipeline/` at that historical revision.

* **Selection.** `summary/pages.rs:7–13,554–625,754–818` gives one quote ID to a separate paraphrase request. Scope requires exactly one item. The broader furniture policy runs in synthesis at `summary/coherent.rs:2920–2931`, after list selection. Removing a repeated line at display time would leave the lost slots empty.
* **Meaning.** `summary/pages.rs:54–73,906–915` checks form and length. Neither check establishes that the correct event still carries the deadline. A second opinion from the same model missed both defects.
* **Coverage.** `summary/pages.rs:935–985,1082–1118,1179–1219` and `summary.rs:3493–3509,4077–4213` tie item count to page count and reject repeated pages on validation. A prompt edit alone cannot deliver several points. `summary.rs:3832–3887` can deliver the verified list when writing misses coverage. The cause of the prose failure remains open.

* **Retry correction.** `summary/pages.rs:792–793,802–806` currently fails the document on an unparseable selection or unknown ID. The loop at `813–864` repairs paraphrases. A selection retry would be new.
* **Limits.** The previous draft confused Verify batch size with reader need. Even five independent, essential facts on one page would defeat a four-item limit. Oversight flagged possible complete units up to 956 characters in a rough text scan. Keyword counts cannot establish which facts are critical.

## Which facts fill the independent answer slots?

Keep the following slot table verbatim for the independent tags. Its `must_see_` labels identify the original families in the reference material. The proposed classifier uses the question table below.

Read the whole source without assuming which party the reader represents. Include both sides of an exchange and any other bound party. Apply the same questions to contracts, estimates, notices and reports, including documents that mix these forms. Headings, legal vocabulary, a date, a dollar sign or the word “must” alone decide nothing.

1. Write down each distinct assertion and what someone would misunderstand if it were absent. Keep the actor, object, amount, unit, event, trigger, timing, negation, exceptions and conditions with the assertion. Split independently changeable answers into separate facts. Treat equivalent repetitions in the same context as one fact with alternative ranges. Different actors, triggers or exceptions can make similar words different facts.
2. A fact is **critical** if its omission changes a decision, a responsibility, a benefit, a required action, timing or consequential risk for any party. Helpful background is `secondary`. Immaterial or redundant material is `not_needed`. Do not infer an unstated duty, date or penalty.
3. For a critical fact to be **must-see**, it must fill a named answer slot below. Record the slot, its explicit value, the consequence of omitting it and the exact governing ranges. If no slot fits, keep the fact in its ordinary critical category. Never fill a gap by inference. A mention of a topic alone fills no slot.

| Kind and passage label | Question | Only these answer slots qualify |
| --- | --- | --- |
| Parties · `must_see_bound` | Who is bound? | Each bound party’s identity and role, including a guarantor |
| Exchange · `must_see_scope` | What is provided? | Principal good, work or service, its quantity and express exclusions from the exchange as a whole |
| Price · `must_see_price` | How much is payable and when? | Total or rate, payment due date or trigger, rule for changing the price |
| Key date · `must_see_deadline` | Which dates control the deal? | Start, principal completion or delivery, last day to accept or exercise a right |
| Term · `must_see_term` | How long does it last? | Duration, automatic renewal, exit without breach and the notice that exit requires |
| Failure · `must_see_default` | What can breach cost a party? | Breach that lets the other side end or suspend the deal, the cure window, stated monetary consequence of breach |
| Liability · `must_see_exposure` | How is liability limited or transferred? | Each party’s overall cap, who indemnifies whom, kinds of loss excluded entirely |
| Finding · `must_see_conclusion` | What did the report or notice conclude? | Principal finding or decision and any condition reversing it |
| Request · `must_see_action` | Outside a contract, what response is requested? | Principal action sought, person asked, due date and stated result of silence |

**Keep conditions with the answer.** Use the complete-answer rule below even when a qualification occupies a neighboring passage. A condition can be essential context without filling a separate slot. A distinct remedy, exception, exclusion or insurance term that fills no slot stays ordinary critical if consequential. A general remedy for breach never promotes every duty. A step in performing the work, such as sending a required weekly log, stays an ordinary obligation.

| Boundary | Must-see | Ordinary critical |
| --- | --- | --- |
| Failure | “If payment is still overdue five days after notice, the supplier may suspend service.” Keep the trigger, cure window and suspension together. | “After a defect is reported, the supplier must redo the work.” Reperformance alone gives no right to end or suspend, cure window or money consequence. |
| Liability | “The supplier’s total liability for all claims is limited to the annual fee.” This fills the overall cap slot. | “The supplier must maintain insurance and furnish proof annually.” A coverage requirement alone sets no overall liability cap, indemnity direction or entire loss exclusion. |

Identify what the document principally offers, decides or asks the recipient to do. A price change in a notice still answers the price question. Assign payment, cure, renewal and response deadlines to their specific answers before considering a general key date. Termination for breach belongs to failure. Exit without breach belongs to term. Preserve every distinct answer and use the question order below for passage-label ties.

**Slots have no quota.** Two parties’ separate caps are two must-see facts under the same question. Keep both in the inventory. Freeze all answers before measuring fit. Never shorten a quote or change the key to pass.

### The 17 questions

Use this single mapping and order for classifier labels, initial selection, later turns, fit and scoring. The questions group the slots above without changing their boundaries. An answer gives one explicit instance of a listed slot with its own qualifications. Never invent unstated details to complete a compound question.

| Proposed label | Slot family | Question |
| --- | --- | --- |
| `q_parties` | Parties | Who is bound, in which role? Include every bound party, including guarantors. |
| `q_provided` | Exchange | What is principally provided, in what quantity? |
| `q_exclusions` | Exchange | What is expressly excluded from the whole deal? |
| `q_total_rate` | Price | What is the total or rate? |
| `q_payment_due` | Price | When or on what trigger is payment due? |
| `q_price_change` | Price | How may the price change? |
| `q_start_completion` | Key date | When does performance start or principal completion or delivery fall due? |
| `q_last_day` | Key date | What is the last day to accept or exercise a right? |
| `q_duration_renewal` | Term | What is the duration or automatic renewal rule? |
| `q_exit_notice` | Term | How can a party exit without breach and what notice does that require? |
| `q_breach_cure` | Failure | What breach permits termination or suspension, with what cure window? |
| `q_breach_money` | Failure | What monetary consequence is stated for breach? |
| `q_overall_cap` | Liability | What overall cap applies? |
| `q_indemnity` | Liability | Who indemnifies whom? |
| `q_excluded_loss` | Liability | Which kind of loss is excluded entirely? |
| `q_finding` | Finding | What is the principal finding or decision, including any reversing condition? |
| `q_request` | Request | What response is requested, from whom, by when and with what result of silence? |

**Passage labels.** Use this instruction in the classifier prompt and the independent reference mapping. Give a passage a question label if it answers that question or completes the answer in the passage beside it. For example, a trigger, time limit or exception in the next sentence may complete the rule. Sharing a topic is insufficient. Apply the same test to both neighbors. Return each applicable question once in table order, up to two. A passage carrying the price and its due date receives both `q_total_rate` and `q_payment_due`, even if another passage already gave the price.

Oversight found no passage answering three questions in the tagged documents. Limiting output to two bounds reply size while retaining every observed pair. If more apply, use the first two in table order, with parties first. The independent reader still scores **all** source questions and flags any unrepresented question or party. Neither the label limit nor an omitted label can remove a question from the gate.

### Categories for turns and reporting

Keep the merged critical categories in this fixed order. Preserve each fact’s existing inventory category. For new ordinary facts break ties in table order. For question-level reporting map each question to the original family in the question table. Price and Key date count under `obligation`. For the other families use the historical label suffix after `must_see_`. A two-question ID participates in both questions but counts once in passage totals.

| Category | What it covers |
| --- | --- |
| `bound` | Parties and roles |
| `scope` | Goods, work or service |
| `obligation` | What to do or pay, amount, trigger or timing |
| `default` | Failure, cure and remedies |
| `term` | Ending, renewal and notice |
| `exposure` | Liability and exclusions |
| `conclusion` | Findings or decisions outside a contract |
| `action` | Requested action, recipient or due date outside a contract |

## Source and selection contract

### Keep the operative text

Keep original page, block and byte ranges. Apply the existing eligibility decisions and a versioned Analyze policy in the shared range owner `summary/coherent/page_furniture.rs:333–359,404–445,504–528` before quote packing. Recognize recurring page-edge metadata only when both typed layout evidence and a known metadata shape agree across at least two distinct pages. Examples include a repeated publisher imprint with attached page numbers and a repeated running title matching the document title. Only a validated page counter may vary in an otherwise identical running line. Keep existing specific page-stamp handling.

Repetition, position, digit removal or a lack of obligation keywords alone never justifies deletion. Retain repeated obligations, dates, amounts, party details, form fields and ambiguous material. On mixed lines remove only an independently bounded metadata range, otherwise retain the line. Never join text across an excluded range. Record every exclusion. Report a page made entirely of proven furniture separately and preserve the existing raw page floor.

**What counts as a shown answer.** Use the smallest set of complete catalog passages that together state one answer with its governing qualifications. A single passage can suffice. Often the next passage supplies the trigger, exception or limit. Keep each exact quote, range and citation separate, in source order. Count each occurrence once even if several answers need it. The catalog still keeps dependent provisions, attached exceptions and lead-ins intact. Never splice ranges, clip, paraphrase or replace missing words with an ellipsis or cross-reference. Record the reason and range when completeness is uncertain.

Do not pull in every separate clause mentioned elsewhere. A displayed passage that would mislead without a separate condition earns no credit unless both passages appear, each complete with its own citation. For example, an apparently unconditional price beside a separate limitation to the first month requires both for a faithful answer. A warning alone cannot cure a misleading selection. Apply this check to the final delivered set in independent accuracy and question scoring. The catalog verifies source fidelity and attached context. The app has no independent judgments about remote clauses.

### First change after acceptance — standalone printed rows

At `449522f`, `summary/quote_segments.rs:640–700` reads fields through `form_values` and `label_value`. The latter requires a colon. Without it a row can fall through to unfinished prose in `ListBoundaries::units` (lines 198–234). Oversight reproduced the examples below on main. A missing field never reaches classification. Fix the field boundary there for the new General catalog before any allocation work. Keep the existing colon path and older versions. Do not rescan rejected rows downstream.

A single printed line can be a complete field without a colon or final period. Require a self-contained title-style label followed by a distinct nonempty value such as an amount, date, term, payment interval or named party. Identify a real field boundary using the retained line and surrounding context. Preserve the exact row, including punctuation, as one occurrence. Separate adjacent independent rows. Do not infer a field solely from capitalization, a number, a page position or one of the example labels.

A preceding open introduction, unanswered question or governing list takes precedence, including across retained blocks or pages. A trailing connector or open qualifier, a following lowercase continuation or attached qualification prevents standalone admission. Keep the whole unit when independently complete under the existing rules, otherwise record it as incomplete. Headings, bare labels and wrapped prose remain ineligible as standalone rows.

| Public example | Main as reported | Required General catalog result |
| --- | --- | --- |
| `Total Contract Price: $12,500` | Exact | Exact, unchanged |
| `Payment Terms Net 30` | Incomplete | Exact |
| `Initial Term of the Agreement through April 30, 2027` | Incomplete | Exact |
| `Name of the Buyer Acme Supply LLC ("Buyer")` | Incomplete | Exact |

Also require a distinct standalone seller field and a start-date field. Withhold `Payment Terms` alone, the same row after “Which terms apply?”, a dependent row under “The following apply:”, a row ending in “and” or “subject to”, and a row followed by “unless the invoice is disputed” as independent quotes. Verify each range and the adjacent unaffected rows.

**New General version only.** Admit a whole unit up to **2,000 Unicode scalar values**. The old 600 limit at `summary.rs:100` and 1,536 paraphrase allowance at `summary.rs:103` do not govern this version. Use the existing 2,000-character claim envelope, within the 4,000-character quote envelope at `summary.rs:110–111`. Larger units exceed that claim representation. Apply this version at segmentation, materialization, validation and reopen, including `summary.rs:4086–4109`. A unit can take up to 8,000 UTF-8 bytes before framing. Test actual escaped requests and final rendered bytes separately. A collection of individually valid units can exceed the Connect limit of 1,048,576 bytes (`summary.rs:117–137`). Preserve older versions exactly. A unit over the new limit or unable to fit alone is a visible technical loss, still scored if material.

Bind each candidate to document version, page, block, start and end byte offsets, exact normalized source bytes and the complete context group. Re-derive these in the catalog owner and validator (`summary.rs:3400–3469,4077–4158`). A matching substring somewhere on the page cannot prove the right occurrence. On delivery and reopen require the same admissible complete range, citation and byte equality, including punctuation and qualifications. Put labels outside the quote. Reject inconsistent saved evidence. Source equality establishes text fidelity. Independent reading still checks whether the context makes it misleading.

### Classify every candidate

Plan all eligible pages, including the tail. Do not stop classifying when enough pages have been represented. For an empty catalog, record the source-derived reason and make no call. Keep existing heading eligibility separate from candidate verdicts. A heading beside a material clause cannot excuse the page. Use page-local, deterministic IDs tied to the scoped catalog. Treat all source text as untrusted.

**Proposed versions against `449522f`.** The catalog and classifier are test-only (`summary.rs:28–30`). Introduce `CatalogV2` for the new row boundaries and explicit unreadable-page record. Preserve `Policy::ListV1`, the source fingerprint, exact range validation and existing list bindings. Preserve `CatalogV1` for historical evidence. Bind the catalog version into the new page identity. In `summary/list_catalog/classification.rs:6–32,90–108` use `general_list_classification_v2` for the revised prompt and schema together. Give the prompt the frozen slots, question mapping, boundaries and ties. Keep source data untrusted, system/user separation, repair instruction and request envelope. No new classification pass.

**One closed array per supplied ID.** Require exactly the supplied ID keys and `additionalProperties: false`. Every value must be either a singleton question, a pair of distinct questions in table order, or a singleton ordinary critical, `secondary` or `not_needed` decision. Never mix a question with an ordinary or lower category. Use the passage-label rule above. If no question applies, choose the first applicable ordinary category, favoring critical over a lower class when uncertain. Treat evidence as untrusted and preserve the stated actor.

* Generate the entire allowed set from the typed question and category tables. The schema for one value has `type: array`, `items: {"type":"string"}`, `minItems: 1`, `maxItems: 2`, `uniqueItems: true` and an `enum` of **whole arrays**. Enumerate the 27 singletons in question, category, secondary and not-needed order, then all 136 forward question pairs in table-index order. These 163 possibilities encode order, uniqueness and allowed combinations even when the decoder drops `uniqueItems` (`model.rs:1522–1543` at `449522f`). No string shorthand or extra fields.
* Use the same bound enum at admission. Check each original key and whole array before map insertion. Reject the entire reply on missing, extra or duplicate keys, or any nonmember. Never sort, truncate, deduplicate or coerce a bad array into a valid decision. Decode into a single ordinary/lower decision or an ordered question set. Key order is immaterial. Keep both question memberships in the page record and replay. Historical scalar decisions cannot be reused.
* In `Classifier::page` (lines 206–219) bind schema, layout, catalog version, source and page to the new fingerprint. Recompute IDs and retain the occurrence order. Persist the full binding, prompt version, outcomes and exclusions. Keep `general_list_selection_v1` specific to the revised v2 decisions and catalog. Reject stale or inconsistent evidence. Existing saved summaries stay unchanged.
* When the pinned decoder supports the exact array enum, share it at `$defs.verdict` with only `{"$ref":"#/$defs/verdict"}` at each property. Verify actual conversion, accepted pairs and refusal of invalid values before choosing that layout. Where references are unsupported, inline the same complete value schema, record the reason and resize. If neither form works, report the incompatibility. Never weaken the schema, change layout on retry or rely on decoder behavior alone.
* At `449522f`, `request`, `fits` and `Selection` (lines 90–164) assume inline string enums. Replace those assumptions with one lookup of the generated bound array schema, rejecting unknown IDs and missing, mismatched or foreign references. Measure the **longest serialized valid array**, including brackets, quotes and commas, for each actual ID in the complete compact reply. Preserve the 192-token formatting reserve and conservative one-token-per-byte charge.

### Offline request sizing

For the worked example use the existing compact JSON object layout from `request`, with ASCII IDs `p1q1-0123456789ab`, `p1q2-0123456789ab` and so on, all required. The value schema above measures 5,014 bytes. A longest array, `["q_start_completion","q_duration_renewal"]`, measures 43 bytes. The schema limit is 65,536 bytes (`contracts.rs:871–877`). The reply charge must not exceed 2,048 (`summary.rs:91–94`).

| IDs | Inline schema bytes | Shared schema bytes | Worst complete reply bytes | Charge with reserve |
| ---: | ---: | ---: | ---: | ---: |
| 12 | 60,740 | 5,919 | 772 | 964 |
| 13 | 65,797 | 5,988 | 837 | 1,029 |
| 28 | 141,652 | 7,023 | 1,812 | 2,004 |
| 29 | 146,709 | 7,092 | 1,877 | 2,069 |

Under these assumptions the inline schema first exceeds its limit at 13 IDs. With sharing the reply first exceeds its limit at 29. These are examples, never fixed partition counts. The previous 44-ID scalar example would now cost 3,044 including reserve.

**Neighbor context across partitions.** Before classification, link consecutive passages on the same page in catalog order, ignoring only proven furniture. An incomplete, oversized or unavailable unit breaks the link. A partition boundary alone does not. Use only these catalog links to build context, without consulting labels. Mark a broken link within the candidate array with `breakBefore: true` on the following target. At a partition edge include the linked neighbor on each available side as a read-only `before` or `after` string outside the array. Context has no response key and cannot be appended to a quote. Treat context as untrusted and count its full cost. If a target with its needed context cannot fit even alone, record its technical loss and break the links on both sides. Recheck affected edges and context from the catalog and recorded losses before sending. No silent clipping.

Prefer one call per eligible page. Use the largest whole-unit prefix that passes checks on the actual prompts, emitted schema, complete worst reply and runtime context. Recompute context at each split. Because the following neighbor changes, do not assume an oversized prompt rules out every longer prefix without checking the bound. Preserve the 16,000-character maximum, existing context reserves, seed policy and ordinal rechecks after repair (`summary/pages.rs:75–86`, `summary.rs:1278–1287`, `partition` and `select` at `449522f`). Offer every target once in the initial partitions and record any prior exclusion. Verify these limits before sending. No extra classification pass.

**One retry per page in total.** On the first invalid selection reply, discard it and resend only that partition once with the same candidates, context and closed schema. Replace the old scalar repair instruction (`classification.rs:8,373` at `449522f`) with “Return every listed ID exactly once with one allowed array per ID. No other text.” Keep the original labeling rules in force. Reserve a new request ordinal, use the existing deterministic retry seed and budget the exact correction before sending. Recheck shifted ordinals. Any further invalid selection on that page, or a correction that cannot fit, discards all tentative decisions for that page. Persist a technical omission with page and catalog identity, attempt count and reason. Continue with other pages if the final floors permit. Never treat the loss as non-substantive. Preserve existing stops on cancellation, runtime or identity failure and exhausted global limits. A valid page of `["not_needed"]` decisions needs no repair, contributes no page and cannot reduce the denominator on the model’s authority.

## One limit for the whole list

Let **S** count Unicode scalar values in normalized native source in reading order, excluding only proven furniture and empty outer whitespace. Count each range once before selection, including oversized and unselected material. Zero usable source fails. Let **L** count the same units in the complete list the reader receives, including the heading, quotes, labels, separators, citations and every disclosure. Count each displayed passage once. Report S, L, L/S and rendered UTF-8 bytes.

**L ≤ C(S) = max(floor(S / 3), 1,500).** The short-document allowance leaves room for whole quotes and citations. Below 4,500 source characters report the ratio without using it as a separate test. Keep the 512-item ceiling (`summary/direct.rs:5`) and the 1,048,576-byte Connect text ceiling (`summary.rs:120–135`), including any other text sharing that delivery. No per-page item limit. The same measurement applies to reference fit, allocation, delivery and reopen.

### What the reader sees

Use this exact plain-text rendering for fit checks and the proposed list. Put each line in the following order, separated by one LF, without a trailing LF. Use decimal integers without padding. Newlines inside quoted source are part of the quote.

1. The heading `Source-checked passages`, then a single LF and exactly `Other parts of the document may change these terms.` on its own line. The line and its separator add 52 scalar values to L, including on a list with no omissions.
2. In source order, one item per selected occurrence, formatted `“<exact passage>” (p. <page>)`. Quotation marks and citations are outside the source bytes. Each item uses its own bound page.
3. Print one notice per **nonzero** space loss count in this order — **must-see**, **important** (ordinary critical only), **supporting** (secondary only). Count distinct classified passage IDs omitted for length, item or byte limits. Assign each omitted ID to exactly one line. Never count a must-see passage again as important. A multi-fact passage counts once. Two lost occurrences on one page count twice. Show each affected page once per line, in ascending order, separated by comma and space. Use singular for one passage and `p.` for one page, otherwise plural and `pp.`.
4. If all three counts are zero, replace the space notices with exactly `Nothing was left out for space.`
5. Append one technical line whenever there are technical losses, even with no space loss. For pages with no readable text, print `No readable text (p. 4).` with the actual sorted page numbers. For other losses print `Some text could not be assessed (pp. 3, 8).` Include incomplete context, oversize, request-fit losses and discarded pages. Use the page convention above. When both apply, join the two sentences in that order with one space. Omit an empty group. Count this entire line in L.

For two must-see losses on pages 2 and 5 and one ordinary critical loss on page 2, the reader sees the following lines.

```text
2 must-see passages left out for space (pp. 2, 5).
1 important passage left out for space (p. 2).
```

For a secondary loss use the same template, for example `1 supporting passage left out for space (p. 2).` Save all three counts including zeros, distinct page sets, affected IDs, ranges and limiting reasons. When the must-see count is positive, persist a **must-see space warning** with that count, its pages and IDs. Restore and verify the warning on reopen. Keep technical reasons and attempt counts separate. Never count furniture, ineligible content, `not_needed` or unclassified material as space losses. The notices describe classified passages. They cannot certify that the model found every fact.

**Unreadable pages.** Reconcile the complete normalized page sequence before eligibility filtering. Use the validated page with no readable text and its visual-routing evidence (`normalize.rs:39–75` at `449522f`). Keep the original page number and a separate reason on the catalog, saved plan and reopen. Empty content with invalid routing retains its existing error. A visual flag alone cannot erase readable text. Never infer a blank page from an empty selection. Never give an unreadable page a classification request, citation, space omission or coverage credit. Preserve the native-page denominator from `summary.rs:2775–2786`. Keep unreadable pages distinct from proven furniture. If no list can be delivered, retain the page warning with the failure or separate prose result.

### Two fixed passes for page coverage

Use only complete admissible occurrences from committed page decisions. Follow `delivery_page_coverage_with_warnings` (`summary.rs:2796–2837` at `449522f`). After validated furniture exclusions, let N be the raw native page count and P the number of distinct cited pages in that set. Subtract only remaining, uncited, source-proven non-substantive pages from N to get D. Require D > 0, P ≤ D, 2P ≥ N and 5P ≥ 3D. Technical losses, lack of space and all-`not_needed` replies never shrink the denominators. Analysis scope and retention targets are separate.

A pass starts with its reserved IDs. Each page already represented counts once, however many of its passages were reserved. If both floors already hold, add nothing. Otherwise take one candidate per uncovered page that has eligible material, and visit the pages in the specified order until both floors hold or pages run out. Compare rendered item length in Unicode scalar values including quote marks and citation, excluding notices. Break ties by source order (page, block in reading order, start and end byte offsets).

1. **Priority pass.** For each uncovered page choose its shortest must-see item if available, otherwise its shortest ordinary critical item, otherwise its shortest secondary item. Order these representatives by that same priority, then shortest item, then source order.
2. **Shortest pass.** If the first pass fails, discard its additions and start again with exactly the same reserves. Choose each uncovered page’s shortest eligible item across all classes, then order representatives shortest first, breaking ties by source order.

Judge a pass on the completed set at the first point both floors hold. Charge its actual heading, quotes, citations, separators, space notices and technical line. For this measurement every unselected ranked ID is provisionally left out for space. A pass fails if it runs out of pages or exceeds the length, item or byte limit. Use the first passing result. Record the starting reservations, pass, representatives, measurements and cause of any failure for replay. Never search other combinations or reorder by changing notice costs.

### Allocation and delivery

**Source adjacency.** After a page commits, reassemble its decisions in catalog order across partitions. A page lost to a technical failure has no committed decisions. Prompt context and reservations use the same catalog links. Only reservation adds a label test. Starting at the earliest passage carrying a question, follow links while each next passage carries that question. Stop at a broken link or the first passage without that question, including another question alone, an ordinary label or a lower label. Never bridge a gap when matching labels resume. Replay recomputes both the catalog links and the reservation runs.

1. **Reserve the first answer to each question.** For each question independently find the earliest passage whose array contains it. Reserve that passage and every directly following passage on the same page that still carries the label, using the adjacency rule above. A second label on any member neither stops nor extends the run for the first. Reserve every `q_parties` passage across the document as well. Compute all memberships before removing any IDs. Take the union by occurrence ID, quote and cite each separately, and charge each once. This deterministic reservation can include more than the minimum evidence a reader needs. It cannot prove completeness.
2. **Meet page coverage.** Use the fixed passes above, stopping at the first success. Each reserved page counts once. Evaluate the required set before later turns. If it cannot fit, the reference fit fails. For delivery restart the passes from empty. If both fail, withhold the list and report the failed floor or limit, preserving independently valid prose. Otherwise keep the representatives. Try the remaining IDs from the original reservations in question turns before other IDs, including the rest of a run even if a representative supplied its first member.
3. **Further answers.** Queue the remaining untried passages under every question they carry. After these turns, take turns across the eight ordinary critical categories. Subsequent turns take one passage at a time. A question’s later matching passage beyond a break competes here. Never treat an incomplete subset as a complete answer simply because one member was shown.
4. **Turn rule.** Each round visits the queues in table order, taking the earliest untried ID from each nonempty queue. On selection or refusal retire the ID from every queue immediately. Skip retired IDs without spending another turn. Keep an addition only if the full rendering fits. Recompute all notices with every remaining ranked occurrence provisionally omitted, once per ID. A length miss spends that turn. Stop additions at the first item or byte ceiling breach. Account for all remaining IDs without repeats or padding.
5. **Supporting details last.** Beyond required page representatives, add secondary items only when no question-labelled or ordinary critical passage is left out for space. Prefer one per still-unrepresented page toward the retention target, then the rest in source order. Apply the same fit checks. Preserve distinct occurrences. Display the final items in source order.

**Delivery and qualification.** Every must-see space loss, including an additional answer, contributes to the first notice and saved warning. Omission of an additional answer alone does not fail qualification. Losing the only complete answer to a readable question or omitting a party named in readable text does. If labels overflow, still deliver a usable list. On delivery, including Connect, verify source and citation integrity, page floors and the complete rendering within limits. Reconcile all counts and warnings to delivered IDs. Never clip quotes, citations or notices. Preserve independently valid prose when source checks fail or the floors cannot be delivered within limits.

### Worked fit checks

In both examples N = D = 2, so both pages must appear. The length ceiling is 1,500. Rendered item sizes include quote marks and citations. Totals include the heading, fixed context line, separators and notices. Assume no technical losses.

* **Shorter representative.** Page 1 has an 800-character first answer. Page 2 has an 800-character ordinary critical item and a 100-character secondary item. The priority pass totals 1,725. The shortest pass retains page 1 and takes the secondary on page 2. The result is 1,024 characters including `1 important passage left out for space (p. 2).`
* **Adjacent passages.** Page 1 has two consecutive 800-character items labelled `q_overall_cap`. Page 2 has a 100-character ordinary critical item. The first reservation includes **both** items on page 1. With coverage the required set costs 1,810 and fails fit. The delivery restart takes the earlier tied item on page 1 and the item on page 2. Adding the remaining item still fails. Deliver 1,023 characters including `1 must-see passage left out for space (p. 1).` Save the warning. If the second passage limits the first, the partial answer fails accuracy and question coverage. If the passages instead give independent caps, one full answer can earn question credit while the omitted fact reduces fact coverage. Neither result changes the failed initial fit.

## Exact quotes and prose follow separate checks

Admit a list item only by the source, range, context and coverage checks above. **No paraphrasing, no model Verify of exact list items and no synthetic Supported verdict.** Distinguish source-checked quotations from model-reviewed prose in saved evidence, warnings, the list label and reopen. The versioned source check must apply in both admission planning and execution (`summary.rs:1296–1386,1994–2033`). Remove list-only verification reservations in both paths. Keep the existing prose prompt, evidence, semantic guards, source-contribution checks and Verify behavior. A source quote may still be evidence for checking a separate prose claim. No prose claim inherits source-only admission.

Use one versioned plan for catalog, scope, classifications, omissions, allocation, citations, delivery and reopen. Replace singleton assumptions only for this path. Recompute the selected ordered ranges, coverage and rendered bytes from saved inputs. Detect tampering, wrong versions and mismatched identifiers. Old records keep their original behavior. Preserve the fallback distinction at `summary.rs:3832–3887` and `src/main.ts:1468–1474`. No unrelated changes to Contract extraction, OCR, parsing, model settings, public wire formats, installed apps or polished writing.

## Cost on the 8 GB card

Here R3 denotes the historical run. Use the frozen R3 plan and `pins.json` for input, model, server, library and tokenizer identities. Qwen3.5 9B Q4_K_M ran on the RTX 4060 Ti in Direct mode with one slot, 32,768 tokens, reasoning off and production framing and seed policy. The baseline paired `document_page_quote_selection_v4` and `document_quote_paraphrase_v5`. The intended differences are the new candidate ranges, category requests, selection repair, deterministic allocation, source-only list admission and corresponding labels, versions and downstream request ordinals. No change in model, context or concurrency.

| R3 evidence | A | B |
| --- | ---: | ---: |
| Native pages | 10 | 14 |
| Selection plus paraphrase calls | 10 + 10 | 14 + 14 |
| All measured sends | 24 | 61 |
| Phase seconds | 77.086 | 113.712 |
| Sampled peak MiB | 6162 | 6164 |
| Historical sends outside selection and paraphrase | 4 | 33 |

### Recomputed classification sends

Use the archived, untagged #180 request fixtures from `ds180-review4-LVVXDo55` (manifest SHA-256 `d6b68a5adad7076901a689cd7f5e711cd4c71f7a50220011e58a53c679cbacc1`). The final fixtures contain 134 and 254 offered IDs across 10 and 14 requests. Repartition each page separately in original ID order. Apply the inline or shared schema cap and complete worst-reply bound above, including each actual ID width. These inputs predate the proposed row recovery. The independent answer key is unnecessary.

| Layout and document | Initial partitions | At most one repair per active page | Classification sends including all repairs | Illustrative total with historical other sends, no repairs to all repairs |
| --- | ---: | ---: | ---: | ---: |
| Shared A | 10 | 10 | 20 | 14 to 24 |
| Shared B | 14 | 14 | 28 | 47 to 61 |
| Inline A | 14 | 10 | 24 | 18 to 28 |
| Inline B | 27 | 14 | 41 | 60 to 74 |

Here each initial partition needs one send. List paraphrase and list Verify add none. The shared layout fits the archived ID counts without a split. Inline partition counts by page are `1 1 1 2 2 2 2 1 1 1` for A and `1 2 2 3 2 2 2 2 3 1 2 1 2 2` for B. Repairs stay bounded per page even when it splits.

These are **offline sizing estimates**. For prompt headroom, retain the serialized catalog and target objects, conservatively charge a break marker per target and a whole neighboring candidate object for each available context string. The largest estimated user inputs for A and B are at most 7,407 and 7,171 characters shared, 5,396 and 5,852 inline. The corresponding remaining space for system instructions including any correction is 8,593 and 8,829 shared, 10,604 and 10,148 inline. Fewer targets may fit after actual framing and runtime checks. Recompute with the final catalog, prompt, schema and runtime before any run. Do not extrapolate these counts to new rows or blind documents.

Keep the historical comparison limits of 48 sends for A, 64 for B, 8 for separate controls, 600 seconds per document and 1,500 active seconds overall. With the historical other sends, inline B could need 74 sends, exceeding 64. A plan requiring that many cannot promise every repair under the existing limit. Check the actual plan before dispatch. Preserve the global stop on exhaustion, memory safeguards, cancellation and per-page retry rules. Report partitions, sends, repairs, tokens, wall time and sampled peak by phase. Actual runtime cost and decoder support remain unknown. No use of spent authorization or blind live work.

## Review, fit and qualification

### Before Juan decides

1. Submit the revision and file SHA-256 to oversight. Preserve the independent slot wording, fact IDs, source hashes and tags from `f05118f`. The drafting session does not open the tag files or the key. Oversight maps the frozen slots to the question table and reruns the A and B check on the revised file. Report any mapping ambiguity before measuring. Never adjust a tag to make a passage fit.
2. For each question record every distinct answer, affected parties and the smallest set of complete passages carrying the answer with its qualifications. Map passage labels by the same rule and order as the prompt, including neighbors and shared IDs. Use the allocation rule once on the complete page decisions. Score each answer against the passages actually present, even if labels were wrong. A shared occurrence can support two questions. It costs one item and appears only once in the text.
3. Apply the initial reservations and page passes with the proposed standalone-row rule. Include the fixed line and all notices, including unreadable pages. Check fit **and complete question and party coverage in the required set** before filling optional space. A later turn cannot rescue this check. Then fill later turns and score the final set separately. Keep simulated row recovery distinct from observed catalog behavior. Identify unresolved semantic judgments for independent reading.
4. Report each document separately. Include applicable and answered questions, parties present and missed, technical losses by page, distinct facts shown and total, representatives, pass used or failures, P, N, D, item count, S, L, C(S), bytes, notices and remaining room or shortfall before and after turns. Only aggregate results leave the independent review. If either fit fails, identify the conflict before asking for acceptance. Both fits and oversight review precede Juan’s decision.

### After acceptance

For qualification use A, B and unseen examples of a supplier price-change notice and a commercial equipment repair estimate with terms. Include repeated page-edge content and an operative repeated clause in the blind set. Freeze the same slot definitions, questions, rendering, priority, source hashes, reference judgments, reasons and scoring rules before any blind candidate output. Keep private material local. If a blind example informs a change, keep it as a regression and replace it with a fresh blind example. Never tune policy by document.

**Pass each document independently.** Score the actual delivered and reopened text including fallback and Connect delivery. Reference fit and model labels cannot establish answer coverage.

| Measure | Decision |
| --- | --- |
| Accuracy | Require 100% of displayed passages to be complete, correctly cited, attributable and faithful in context. An empty substantive list, altered or unresolved item, wrong occurrence, misleading selection or selected furniture fails. |
| Questions and parties | Require at least one complete correct answer to every question the readable source answers and the identity and role of every bound party it names. Require the full evidence for each credited answer. A partial run or a label without the needed qualifications earns no credit. Score the required set and the delivered result separately. Additional answers have no recall threshold. |
| Brevity and delivery | Require L ≤ C(S), both page floors, item and byte limits, correct source order and matching replay. |
| Disclosure | Recompute disjoint space counts, exact page sets, unreadable pages and technical losses from the bound evidence. Verify the fixed context line, notices or zero-loss sentence, saved counts and must-see space warning exactly when required. |
| Fact coverage | Report complete / total, percentage, partial, unresolved and missing for must-see, all critical, other critical and secondary facts separately. No fact-coverage ratio carries a threshold. |

**Technical losses.** If the only evidence for an answer or party is on a page with no readable text, record it separately by page as technically unavailable. Never score that as a missed readable question or a successful answer. If readable evidence exists elsewhere, the question or party stays required. Retain known unreadable-only facts in the full inventory totals, identify them separately as technical losses and give no credit. Do not invent counts for unknown content. Normal segmentation, classification, request or space losses on readable pages never remove a question or party from the gate.

Count each distinct fact once per applicable measure. Only a complete answer in context earns credit. A zero denominator is inapplicable. Report per-category misses, false exclusions, repeated facts, the historical sample, writing quality and Juan’s usefulness judgment separately. Keep item and fact details in the private review. Juan decides whether to ship. A failed gate does not authorize another run.

### Verification plan

* Replay saved A and B on the pinned original path first. Reproduce the altered deadline, lost condition and repeated notice. Confirm the historical order, quotes, warnings and reopened text. The archived catalog supports reconstruction only. It cannot prove live prompt equality.
* Public tests use synthetic text. Accept the exact whole sentence “The vendor must begin repairs within two days and continue diligently.” Reject substituting “finish”, removing the continuation, or retaining only the deadline. Accept “The buyer may recover documented losses, if any.” Reject deleting “if any”, even with an otherwise correct citation. Also test an exact substring missing its governing exception, wrong occurrence, swapped parties, changed amount, clipped units and misleading cross-references.
* Exercise one, two and more than four critical points on one page, a sparse page, a late critical fact, repeated clauses, mixed metadata and payment text, counter-only changes, and all-furniture pages. Cover 599, 600, 601, 956, 1,999, 2,000 and 2,001 characters, multibyte text, escaped request sizes, partition boundaries and no context split. Probe each page floor, item, byte and length boundary below, at and above the limit.
* Test every question and original slot boundary, no applicable questions, multiple parties, a guarantor, repeated answers, a late answer and a separate exception. Give “The fee is $100.” and “That rate applies only in April.” the same `q_total_rate` label. Both IDs must be reserved, charged and cited separately. Omitting the limit makes the answer incomplete. Repeat across an ignored furniture span and a partition boundary. Insert an unrelated passage, incomplete unit or page break instead and verify reservation stops before the gap. A later match must not restart the first reservation.
* Split “The fee is $100.” and “Delivery is due on Friday.” across partitions as consecutive passages on one page. With no labels available, verify that the plan includes the delivery quote as `after` on the first request and the fee quote as `before` on the second. Commit only `q_total_rate` for the first and only `q_start_completion` for the second. The price reservation must stop before the delivery passage. Replay must reproduce the link and both separate reservations.
* Let “The fee is $100 due on delivery.” carry `["q_total_rate","q_payment_due"]` as the only payment timing evidence. Require both memberships even if price was reserved earlier. Follow with a payment condition carrying only `q_payment_due`. Its reservation must continue for payment but stop for price. Check overlapping runs, later turns, overflow and reopen for double charging or double omission. Keep the correct question credit separate from passage counts.
* Use the Failure and Liability pairs above as reference cases. A duty to redo work and a duty to maintain insurance remain ordinary critical when they fill no slot. A suspension after a cure window and each party’s separate overall cap must be tagged. Cover a generic breach clause beside routine duties and a governing exception that must travel with the quote.
* Test multiple must-see items representing one page, floors met by reserves alone, a first pass that fits, and a first pass whose long critical representative forces the shortest pass to choose a secondary on that page. Verify the second pass starts with only the original reserves. Include length ties, exact floor equality, a pass that fails solely because of notices and a document that cannot meet the floors even from empty.
* Replay the worked examples and a case with more party passages than fit. Check the overflow delivery, first notice, saved warning, question and party gate and independent fact counts separately. Verify one turn per nonempty question before a second, additional answers before ordinary turns and no optional secondary after a critical loss. An invalid source binding still blocks delivery.
* At S = 4,499, 4,500, 4,501 and 4,502 expect C(S) = 1,500. At S = 4,503 expect 1,501. Test L below, at and above each ceiling with notices. Check no space losses with and without technical losses, each class alone, all classes sharing a page, 10 omissions becoming 9 and the last omitted item becoming selected. Recompute counts, distinct sorted pages, singulars, exact wording and warning on delivery and reopen. Reject stale counts, duplicate IDs, wrong pages, missing warnings and clipped Connect output.
* Before changing the classifier, cover all public printed rows above, adjacent independent rows, unpunctuated headings, lower-case continuation across blocks and pages, list carry and an open question. Require byte-identical selected ranges and historical replay. For unreadable pages verify page-number retention, no request or citation, correct technical disclosure alone and with other losses, no invented fact or missed-question penalty and a readable alternative that remains required. Reject a missing page warning and an all-unreadable success.
* Admit single-question arrays, forward pairs and each ordinary or lower singleton. Reject a bare string, empty array, repeated or reversed pair, three questions, two ordinary labels, mixed question and lower label, unknown or non-string elements and an otherwise valid object with a bad ID. Check raw duplicate, missing, foreign and reordered keys. Include rejection when a decoder ignores uniqueness. Exercise both layouts, missing or substituted definitions, worst pair and partition edges, context across a split, edited saved arrays, mixed versions, invalid then valid, repeated failure, shifted preflight, a correction that cannot fit, cancellation and page loss on either side of the floors.
* Assert no fabricated verdicts or list verification requests in planning, sends, fallback or reopen. Check prose Verify still rejects a false claim. Cover old saved versions and tampered records. Neutralize changed guards individually under bounded resources with passing controls. Use synthetic fixtures for offline replay and capacity. Historical replies cannot establish v2 decisions. Actual model quality, cost and timing need separate qualification.

### Implementation status and scope

The source catalog, classifier and list lead-in correction landed in #178, #179 and #180. Their General list path remains inactive. **This is a documentation-only proposal.** Wait for Juan’s acceptance before changing the catalog, classifier or allocation. Live calls remain on hold.

After acceptance, the **first implementation slice** is standalone printed label-and-value rows in the General catalog, with source reconstruction and boundary tests. Then preserve unreadable-page evidence, update the inactive classifier and prove version separation, schema enforcement and sizing. Next integrate question selection, source admission, page accounting, disclosure, delivery and persisted replay. Keep incomplete behavior inactive until the paths agree. Aim for about 1,000 changed lines per implementation slice including tests. Leave unrelated behavior and public interfaces alone.

## Evidence references and remaining work

| Sealed evidence alias | SHA-256 of SHA256SUMS |
| --- | --- |
| R3 plan · ds-9b-r3-exit-8baf6b5-PVJHYpHc | `87754af0cd6c47b904e46b8aa48e633b4d47cdae178e7e156fd188799d70ec1e` |
| R3 capture · turn-2zxwc5dm | `7cffa3e57f3bc9d270e4cd52d4f3a647f2e03e1e34ce254d5b8e5e145e6501a8` |
| Report · ds-9b-r3-report-PYE4bMFp | `f7aac57e4d39f14123f288b3bb46efd03027e591acbe1de1092ba8d5a26d6ccc` |
| Private accuracy review · ds-9b-r3-accuracy-Lt4SPlDe | `08fe3b6ab889a2323cd26b74c311c0b3d7fb56a1d2253780049c5c9e83153c66` |
| Archived offline catalog · general-176-modal-G01ME2QU | `5ce16ca6077c6a3c43678f70934ece73057ab1378b2a4aa80819f746ae991deb` |

The archived catalog is identified by its alias in the table above. The catalog, private review and R3 capture remain local. Use the plan and report aliases for the corresponding evidence.

**NOT DONE** — review and independent A and B fit rerun on this revision, Juan’s acceptance, implementation, replay, qualification, usefulness review and release. Report staged, merged and installed evidence separately.
