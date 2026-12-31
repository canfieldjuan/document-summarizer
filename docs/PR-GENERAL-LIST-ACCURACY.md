# General summaries · A short list of exact, consequential passages

**Revision 3 · draft for review.** Juan authorized drafting only. Revision 2 remains the accepted baseline (reviewed file SHA-256 `0f696758f0f55e23dc456bbfd7fc0a5869638b0b31bb1541d8515fc506c2508f`, oversight `cdc7ee58`, recorded at `a52c010`). No classifier change, allocation work or live calls in this draft.

A small business owner should see the terms that decide whether to proceed, read the controlling words and jump to the page. Use **complete, exact source passages**. Aim to show every must-see fact while representing enough distinct pages. If the model marks more than will fit, still show a useful list and flag the missing passages. Tell the reader how many passages were left out and where to find them. The classifier labels passages. The app chooses and measures them. Independent readers score facts.

## Why the coverage rule needs to change

Revision 2 required every critical fact inside a list limited to about one third of its source. Oversight reported these independent inventory totals in `04613276`. Only the totals were used for this draft. The private key stays with the independent reviewers.

| Document | Critical facts | Union of their passages as a share of source | Multiple of the length ceiling | Share of source even without obligations |
| --- | ---: | ---: | ---: | ---: |
| A | 196 | 98% | 2.94× | 67% |
| B | 334 | 88% | 2.65× | 44% |

Even the best fit covered about 42% of critical facts in each. Counting shared passages once still leaves the required text over the ceiling. That makes the old calibration ratio `r` undefined. Retire it, its ordinary budget and the separate reserve. Keep the length ceiling. Require full coverage of a narrower, source-defined set and publish measured coverage of the rest. Whether the narrower set fits is still open.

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

## Which facts must the reader see?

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

**Keep the conditions with the answer.** Take the whole controlling passage, including every qualification needed to read the slot correctly. A condition can be essential context without filling a separate slot. A distinct remedy, exception, exclusion or insurance term that fills no slot stays ordinary critical if consequential. A general remedy for breach never promotes every duty. A step in performing the work, such as sending a required weekly log, stays an ordinary obligation.

| Boundary | Must-see | Ordinary critical |
| --- | --- | --- |
| Failure | “If payment is still overdue five days after notice, the supplier may suspend service.” Keep the trigger, cure window and suspension together. | “After a defect is reported, the supplier must redo the work.” Reperformance alone gives no right to end or suspend, cure window or money consequence. |
| Liability | “The supplier’s total liability for all claims is limited to the annual fee.” This fills the overall cap slot. | “The supplier must maintain insurance and furnish proof annually.” A coverage requirement alone sets no overall liability cap, indemnity direction or entire loss exclusion. |

To identify the principal exchange, finding or request, ask what the document offers, decides or asks the recipient to do. A price change in a notice still answers the price question. Assign payment, cure, renewal and response deadlines to their specific answers before considering the general key-date slot. Termination for breach belongs to failure. Exit without breach belongs to term. Break remaining ties in table order. Preserve all distinct answers even where one passage can carry only one label.

**About 15 facts is a planning estimate.** Slots have no quota. Two parties’ separate overall caps are two facts. Keep the sixteenth and every later qualifying fact in the reference set. A document may also have none. Freeze the answers before measuring fit. Never shorten a quote or change the key to pass. Qualification requires every must-see fact. Customer delivery has a separate rule below for more labels than will fit.

### Categories for turns and reporting

Keep the merged critical categories in this fixed order. Preserve each fact’s existing inventory category when tagging its priority. For new ordinary facts break category ties in table order. For passage-level reports map the price and key-date labels to `obligation` and the other must-see labels to their suffix. A passage label never overwrites the categories of the facts inside it.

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

Use the existing sentence, form, lead-in and qualification boundaries in `summary/quote_segments.rs:16–69`. Form independent units before packing, even for short blocks. A larger quote allowance must never merge unrelated statements. Keep a lead-in, dependent provision, continuation and any attached exception together. A reference to another provision cannot substitute for missing controlling text. When completeness cannot be established, record the lost range and reason. Never infer missing content, cut a clause, insert an ellipsis or stitch disjoint source into one quote.

**New General version only.** Admit a whole unit up to **2,000 Unicode scalar values**. The old 600 limit at `summary.rs:100` and 1,536 paraphrase allowance at `summary.rs:103` do not govern this version. Use the existing 2,000-character claim envelope, within the 4,000-character quote envelope at `summary.rs:110–111`. Larger units exceed that claim representation. Apply this version at segmentation, materialization, validation and reopen, including `summary.rs:4086–4109`. A unit can take up to 8,000 UTF-8 bytes before framing. Test actual escaped requests and final rendered bytes separately. A collection of individually valid units can exceed the Connect limit of 1,048,576 bytes (`summary.rs:117–137`). Preserve older versions exactly. A unit over the new limit or unable to fit alone is a visible technical loss, still scored if material.

Bind each candidate to document version, page, block, start and end byte offsets, exact normalized source bytes and the complete context group. Re-derive these in the catalog owner and validator (`summary.rs:3400–3469,4077–4158`). A matching substring somewhere on the page cannot prove the right occurrence. On delivery and reopen require the same admissible complete range, citation and byte equality, including punctuation and qualifications. Put labels outside the quote. Reject inconsistent saved evidence. Source equality establishes text fidelity. Independent reading still checks whether the context makes it misleading.

### Classify every candidate

Plan all eligible pages, including the tail. Do not stop classifying when enough pages have been represented. For an empty catalog, record the source-derived reason and make no call. Keep existing heading eligibility separate from candidate verdicts. A heading beside a material clause cannot excuse the page. Use page-local, deterministic IDs tied to the scoped catalog. Treat all source text as untrusted.

**Proposed classifier delta from main `449522f`.** The catalog and classifier are still test-only (`summary.rs:28–30`). Keep `CatalogV1`, `Policy::ListV1`, the page and span data, completeness rules and source fingerprint unchanged (`summary/list_catalog.rs:8–49,92–109`). In `summary/list_catalog/classification.rs:6–32,90–108` introduce `general_list_classification_v2` for the new prompt and schema together. The v2 prompt must contain the closed answer slots, boundaries, priority and tie rules above, with no quota or preferred party. Keep the same untrusted candidate input, system/user separation, repair instruction and request envelope.

* Keep one closed JSON object per partition, every offered ID required exactly once and `additionalProperties: false`. Each value is one string from the nine literal `must_see_…` labels in the table, the eight ordinary critical labels in turn order, `secondary` or `not_needed`. No wildcard, free text, quote, score, extra flag or generated fact count. Extend the typed `Verdict` and the single `LABELS` list together. Generate the property enums from that list and admit against the same bound schema, including duplicate detection before map insertion (`Selection`, lines 135–176). Reject the entire reply for missing, extra, repeated or invalid entries. Key order never determines priority.
* Choose the highest priority present in a complete candidate. Resolve each answer by the rules above. For several distinct must-see answers use the first applicable kind in table order. If none qualifies, keep the first applicable ordinary category or lower class. If uncertain between an applicable critical category and either lower class, favor critical. Promote only a passage that fills a named slot, including an explicit negative value. Keep the conditions governing that answer together. Judge only the supplied candidates. Never assume that a different partition covers an answer. Keep the actor as stated. One quote can satisfy several independent facts. A label never proves their coverage.
* In `Classifier::page` (lines 206–219), retain the fingerprint of `(SCHEMA, source, page)` and occurrence numbering. The new schema name changes the page binding. Recompute IDs and bind the full fingerprint, schema/prompt version, outcomes and exclusions in saved evidence. Never relabel v1 replies as v2, mix versions or depend on the short ID suffix alone. Keep v1 fixtures readable under their original rules. Give the new allocation, rendering and replay policy its own first version, `general_list_selection_v1`, requiring v2 decisions. Reject missing or inconsistent bindings. No change to existing saved user summaries.
* Recalculate prompt length, schema size, longest serialized enum reply, partitions, correction fit and subsequent ordinals with v2 bytes (`fits`, `partition`, `select` at lines 110–133,282–304,330–383). A repair shifts later ordinals. Recheck each shifted request before sending. Preserve the seed policy, preflight checks, atomic page outcome and loss reasons. The longer labels may change partition counts. No extra classification pass.

Prefer one call per eligible page. Before sending, partition a dense page only at whole unit boundaries if needed. Count the actual serialized system and user prompts under the existing context-dependent allowance (at most 16,000 characters), check the schema and worst-case complete reply against the 2,048-token output allowance and retain context reserves. Use the real request and runtime sizing rules in `summary/pages.rs:662–708` and `summary.rs:88–98,1274–1285`. Catalog IDs remain unique across partitions of a page. The union must cover every offered ID exactly once. Report any unit excluded before classification separately. No silent tail loss.

**One retry per page in total.** On the first invalid selection reply, discard the reply and resend only that partition once with the same candidates, closed schema and a bounded correction instruction. Reserve a new request ordinal and the existing deterministic retry seed. Budget the correction before sending. Any further invalid selection on that page, or a correction that cannot fit, discards the page’s tentative results. Persist a technical omission with page and catalog identity, attempt count and reason. Continue with other pages if the final floors permit. Never treat it as non-substantive. Cancellation, runtime or identity failure, and exhausted global limits keep their existing stop behavior. No repair for a valid all-`not_needed` reply. It contributes no page and cannot reduce the denominator on the model’s authority.

## One limit for the whole list

Let **S** count Unicode scalar values in normalized native source in reading order, excluding only proven furniture and empty outer whitespace. Count each range once before selection, including oversized and unselected material. Zero usable source fails. Let **L** count the same units in the complete list the reader receives, including the heading, quotes, labels, separators, citations and every disclosure. Count each displayed passage once. Report S, L, L/S and rendered UTF-8 bytes.

**L ≤ C(S) = max(floor(S / 3), 1,500).** The short-document allowance leaves room for whole quotes and citations. Below 4,500 source characters report the ratio without using it as a separate test. Keep the 512-item ceiling (`summary/direct.rs:5`) and the 1,048,576-byte Connect text ceiling (`summary.rs:120–135`), including any other text sharing that delivery. No per-page item limit. The same measurement applies to reference fit, allocation, delivery and reopen.

### What the reader sees

Use this exact plain-text rendering for fit checks and the proposed list. Put each line in the following order, separated by one LF, without a trailing LF. Use decimal integers without padding. Newlines inside quoted source are part of the quote.

1. The heading `Source-checked passages`.
2. In source order, one item per selected occurrence, formatted `“<exact passage>” (p. <page>)`. Quotation marks and citations are outside the source bytes. Each item uses its own bound page.
3. Print one notice per **nonzero** space loss count in this order — **must-see**, **important** (ordinary critical only), **supporting** (secondary only). Count distinct classified passage IDs omitted for length, item or byte limits. Assign each omitted ID to exactly one line. Never count a must-see passage again as important. A multi-fact passage counts once. Two lost occurrences on one page count twice. Show each affected page once per line, in ascending order, separated by comma and space. Use singular for one passage and `p.` for one page, otherwise plural and `pp.`.
4. If all three counts are zero, replace the space notices with exactly `Nothing was left out for space.`
5. Independently, when there are technical losses, append `Some text could not be assessed (pp. 3, 8).` with the same page convention. Include incomplete context, oversize, request-fit losses and discarded pages. Keep the technical line even if nothing was lost for space.

For two must-see losses on pages 2 and 5 and one ordinary critical loss on page 2, the reader sees the following lines.

```text
2 must-see passages left out for space (pp. 2, 5).
1 important passage left out for space (p. 2).
```

For a secondary loss use the same template, for example `1 supporting passage left out for space (p. 2).` Save all three counts including zeros, distinct page sets, affected IDs, ranges and limiting reasons. When the must-see count is positive, persist a **must-see space warning** with that count, its pages and IDs. Restore and verify the warning on reopen. Keep technical reasons and attempt counts separate. Never count furniture, ineligible content, `not_needed` or unclassified material as space losses. The notices describe classified passages. They cannot certify that the model found every fact.

### Two fixed passes for page coverage

Use only complete admissible occurrences from committed page decisions. Follow `delivery_page_coverage_with_warnings` (`summary.rs:2796–2837` at `449522f`). After validated furniture exclusions, let N be the raw native page count and P the number of distinct cited pages in that set. Subtract only remaining, uncited, source-proven non-substantive pages from N to get D. Require D > 0, P ≤ D, 2P ≥ N and 5P ≥ 3D. Technical losses, lack of space and all-`not_needed` replies never shrink the denominators. Analysis scope and retention targets are separate.

A pass starts with its reserved IDs. Each page already represented counts once, however many of its passages were reserved. If both floors already hold, add nothing. Otherwise take one candidate per uncovered page that has eligible material, and visit the pages in the specified order until both floors hold or pages run out. Compare rendered item length in Unicode scalar values including quote marks and citation, excluding notices. Break ties by source order (page, block in reading order, start and end byte offsets).

1. **Priority pass.** For each uncovered page choose its shortest must-see item if available, otherwise its shortest ordinary critical item, otherwise its shortest secondary item. Order these representatives by that same priority, then shortest item, then source order.
2. **Shortest pass.** If the first pass fails, discard its additions and start again with exactly the same reserves. Choose each uncovered page’s shortest eligible item across all classes, then order representatives shortest first, breaking ties by source order.

Judge a pass on the completed set at the first point both floors hold. Charge its actual heading, quotes, citations, separators, space notices and technical line. For this measurement every unselected ranked ID is provisionally left out for space. A pass fails if it runs out of pages or exceeds the length, item or byte limit. Use the first passing result. Record the starting reservations, pass, representatives, measurements and cause of any failure for replay. Never search other combinations or reorder by changing notice costs.

### Allocation and delivery

1. **Try the full set.** Reserve all must-see IDs and apply the page passes above. If this fits, keep those selections and go to the ordinary critical turns. Use this full-set test for independent fit. No number of labels alone triggers overflow.
2. **When the full set fails, preserve a useful list.** For customer delivery, clear the reservations and run the same page passes from empty. This gives must-see representatives priority on the first pass. If the floors fit, keep their representatives and take turns across the nine must-see kinds in the order of the answer table. If both passes fail even from empty, withhold the list and record the failed floor or limit. Preserve independently valid prose.
3. **Take turns.** For each kind, queue remaining IDs in source order. Visit each nonempty queue once per round, considering only its first item. Keep an addition only if the resulting full rendering fits, recomputing notices from the remaining IDs each time. Leave a rejected ID out for space and remove it from its queue. A length miss spends that turn. Continue to later items. Stop additions at the first item or byte ceiling breach. Remove all selected IDs from further consideration. When must-see turns finish, apply the same rule to the eight ordinary critical categories in their table order.
4. **Supporting details last.** Beyond required page representatives, add secondary items only when no must-see or ordinary critical passage is left out for space. Prefer one per still-unrepresented page toward the retention target, then the rest in source order. Apply the same fit checks. Never pad or repeat an ID. Preserve different occurrences in distinct contexts. Display the final selection in source order.

**Delivery and qualification have different outcomes.** If must-see labels overflow, deliver the source-checked list with the first notice and saved warning for any must-see loss. The overflow fails qualification even if a reader later finds the labels too broad. Never suppress a usable list solely because of those labels. On actual delivery, including Connect, recheck source and citation integrity, both floors and the complete rendering within limits. Reconcile all counts, pages and warnings to what reaches the reader. Never truncate text, citations or notices. Preserve independently valid prose if source checks fail or the minimum page coverage cannot be delivered within the limits.

### Worked fit checks

In both examples, two native pages remain after exclusions, so N = D = 2 and both pages must appear. The length ceiling is 1,500. Item sizes below include the quote marks and citation. The totals include the heading, separators and notices. Assume no technical losses.

* **A shorter representative.** Page 1 has an 800-character must-see item. Page 2 has an 800-character ordinary critical item and a 100-character secondary item. The priority pass takes the critical item and totals 1,673. The shortest pass retains page 1 and takes the secondary on page 2. The result is 972 characters, including `1 important passage left out for space (p. 2).` Both pages and the must-see item survive.
* **Too many labels.** Page 1 has two different 800-character must-see items. Page 2 has one 100-character ordinary critical item. All three total 1,758. Starting again from empty selects the earlier tied item on page 1 and the sole item on page 2. The remaining must-see item still cannot fit on its turn. Deliver 971 characters including `1 must-see passage left out for space (p. 1).` Save the warning and fail qualification.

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
| Illustrative classification sends, one partition per native page | 10 | 14 |
| Additional repair sends at most, for those pages | 10 | 14 |
| List paraphrase and list Verify sends | 0 | 0 |

For K request partitions, selection uses K initial sends and at most one repair per classified page. Add actual prose and control sends separately. Per-candidate replies can take longer than one-ID replies. The new wall time and memory peaks are unknown. Size complete requests offline first. Report partitions, tokens, sends, repairs, wall time and sampled peak by phase. Any later comparison must fit the R3 limits of 48 sends for A, 64 for B, 8 for separate controls, 600 seconds per document and 1,500 active seconds overall with the existing memory and cancellation safeguards. Do not borrow or reuse the spent authorization. Blind live work would require its own reviewed bounds.

## Review, fit and qualification

### Before Juan decides

1. Submit this documentation-only revision and file SHA-256 to oversight. After review, freeze the definition and rendering by revision. Keep all key files and private judgments with independent readers. No reference labels, document names, calibrated constants or preferred parties enter the application.
2. An independent reader tags A and B from source using the closed slots **before seeing any new output**. For each distinct fact freeze its ID, category, priority, affected party, omission consequence, slot and explicit answer where applicable, qualifications, exact acceptable source ranges, citations and equivalent alternatives. Include misses from segmentation and classification. Preserve original critical and secondary inventories, source hashes and reasons for exclusions. Resolve disputed labels from source before measuring fit. Record the rubric hash.
3. For the reference check, map these judgments to complete admissible occurrences. Freeze one decision per occurrence. Treat interchangeable repetitions of the same complete answer in the same context as alternatives. Retain the shortest complete equivalent, then the earliest in source order, and mark a wholly redundant copy `not_needed`. Never discard a distinct fact or context on that basis. Give each remaining candidate its highest applicable priority. Reserve every must-see passage, counting a passage that answers multiple questions once. A must-see fact without complete admissible evidence fails. Missing ordinary facts stay in the reported denominators. Account for other ranked passages and technical losses using the same rendering. Apply the two fixed page passes with all must-see IDs reserved. Measure the result including the exact notices before filling optional space. If both passes fail, record the failure. The delivery fallback cannot turn it into a fit. This measures feasibility, never model performance.
4. Oversight checks A and B separately. Report must-see fact and passage counts, pass used or both failed attempts, required extra page representatives, P, N, D, item count, S, L, C(S), bytes, disclosure text and remaining room or shortfall. Both documents must fit. If either fails, report the conflict and return the draft for review. Never edit the key to pass. Only after both pass does Juan review the draft for acceptance.

### After acceptance

For qualification use A, B and unseen examples of a supplier price-change notice and a commercial equipment repair estimate with terms. Include repeated page-edge content and an operative repeated clause in the blind set. Freeze the **same** definition, priority order, rendering, source hashes, independent reference judgments and scoring rules for the blind documents before any candidate output. Keep private text local. If a blind example informs a change, keep it as a regression and replace it with a fresh blind example. Never tune policy by document.

**Pass each document independently.** Evaluate delivered and reopened text, including any fallback and Connect delivery. A reference fit or a classifier label cannot substitute for checking the actual result.

| Measure | Decision |
| --- | --- |
| Accuracy | Require 100% of shown passages to be complete, correctly cited, attributable and faithful in context. An empty substantive list, altered or unresolved item, wrong occurrence, misleading omission within a quote or selected furniture fails. |
| Must-see coverage | Require 100% of distinct independently tagged must-see facts with their full qualifications. A missed, partial or unresolved fact fails even if its source was lost, misclassified, too large or technically omitted. Full-set overflow also fails qualification, even with an accurate partial delivery and warning. |
| Brevity and delivery | Require L ≤ C(S), both page floors, item and byte limits, correct source order and matching replay. |
| Disclosure | Independently recompute all three disjoint counts and page sets from decisions and delivered IDs. Require nonzero notices in order or the single no-space-loss sentence, separate technical disclosure, correct saved counts including zeros and a saved warning exactly when must-see IDs were lost for space. Reject silent losses, duplicate counting and stale notices. |
| Critical and secondary coverage | Report complete / total, percentage, partial, unresolved and missing for all critical facts (including must-see), other critical facts alone and secondary facts separately. None of these three ratios has a pass threshold. |

Count each distinct fact once per applicable measure. Give credit only for a complete answer in context. Keep every reference fact in its denominator, even when no candidate exists. A zero denominator is inapplicable, never perfect recall. Report per-category misses, false exclusions, repeated facts, historical sample, writing quality and Juan’s usefulness judgment separately. Report each failure by alias, fact or item ID, category, page and reason, keeping private text local. Juan decides whether to ship. A failed gate does not authorize another run.

### Verification plan

* Replay saved A and B on the pinned original path first. Reproduce the altered deadline, lost condition and repeated notice. Confirm the historical order, quotes, warnings and reopened text. The archived catalog supports reconstruction only. It cannot prove live prompt equality.
* Public tests use synthetic text. Accept the exact whole sentence “The vendor must begin repairs within two days and continue diligently.” Reject substituting “finish”, removing the continuation, or retaining only the deadline. Accept “The buyer may recover documented losses, if any.” Reject deleting “if any”, even with an otherwise correct citation. Also test an exact substring missing its governing exception, wrong occurrence, swapped parties, changed amount, clipped units and misleading cross-references.
* Exercise one, two and more than four critical points on one page, a sparse page, a late critical fact, repeated clauses, mixed metadata and payment text, counter-only changes, and all-furniture pages. Cover 599, 600, 601, 956, 1,999, 2,000 and 2,001 characters, multibyte text, escaped request sizes, partition boundaries and no context split. Probe each page floor, item, byte and length boundary below, at and above the limit.
* Test each must-see question against an included case and a close ordinary duty on either side. Include negation, a conditional remedy, repetitive duties, a price notice, multiple answers in one quote and equivalent ranges. Test zero, 15 and 16 must-see facts, a last-page must-see, a misclassified fact and an unrepresentable one. A missing must-see fact fails qualification even with a zero space count. A disclosed ordinary omission affects measured recall only.
* Use the Failure and Liability pairs above as reference cases. A duty to redo work and a duty to maintain insurance remain ordinary critical when they fill no slot. A suspension after a cure window and each party’s separate overall cap must be tagged. Cover a generic breach clause beside routine duties and a governing exception that must travel with the quote.
* Test multiple must-see items representing one page, floors met by reserves alone, a first pass that fits, and a first pass whose long critical representative forces the shortest pass to choose a secondary on that page. Verify the second pass starts with only the original reserves. Include length ties, exact floor equality, a pass that fails solely because of notices and a document that cannot meet the floors even from empty.
* Over-label a page with multiple long must-see candidates. Make the full set exceed the ceiling while a representative per required page fits. Expect delivery, a must-see notice first, a persisted warning and failed qualification. Check source order, one turn per nonempty kind before any second turn, skipped oversized items, ordinary category turns and no optional secondary after a critical loss. An invalid source binding still blocks delivery.
* At S = 4,499, 4,500, 4,501 and 4,502 expect C(S) = 1,500. At S = 4,503 expect 1,501. Test L below, at and above each ceiling with notices. Check no space losses with and without technical losses, each class alone, all classes sharing a page, 10 omissions becoming 9 and the last omitted item becoming selected. Recompute counts, distinct sorted pages, singulars, exact wording and warning on delivery and reopen. Reject stale counts, duplicate IDs, wrong pages, missing warnings and clipped Connect output.
* Check the exact v2 label set, prompt and tie order, longest label, schema size, changed IDs, mixed versions, all IDs present, missing, foreign, duplicate, wrong enum, mixed partitions, all unnecessary and reordered keys. Exercise invalid then valid, two failures, a later invalid partition after repair, shifted preflight, a correction that cannot fit, cancellation before send or after reply and page loss above and below floors.
* Assert no fabricated verdicts or list verification requests in planning, sends, fallback or reopen. Check prose Verify still rejects a false claim. Cover old saved versions and tampered records. Neutralize changed guards individually under bounded resources with passing controls. Use synthetic fixtures for offline replay and capacity. Historical replies cannot establish v2 decisions. Actual model quality, cost and timing need separate qualification.

### Implementation status and scope

The source catalog, classifier and list lead-in correction landed in #178, #179 and #180. Their General list path remains inactive. This draft changes only the contract. **Wait for Juan’s acceptance** before changing the classifier or starting slice 3. Keep live calls on hold.

After acceptance, first update the inactive classifier and prove version separation and sizing. Next integrate allocation, source admission, page accounting, disclosure, delivery and persisted replay. Keep unfinished behavior inactive until the paths agree. Aim for about 1,000 changed lines per implementation slice including tests. Leave unrelated behavior and public interfaces alone.

## Evidence references and remaining work

| Sealed evidence alias | SHA-256 of SHA256SUMS |
| --- | --- |
| R3 plan · ds-9b-r3-exit-8baf6b5-PVJHYpHc | `87754af0cd6c47b904e46b8aa48e633b4d47cdae178e7e156fd188799d70ec1e` |
| R3 capture · turn-2zxwc5dm | `7cffa3e57f3bc9d270e4cd52d4f3a647f2e03e1e34ce254d5b8e5e145e6501a8` |
| Report · ds-9b-r3-report-PYE4bMFp | `f7aac57e4d39f14123f288b3bb46efd03027e591acbe1de1092ba8d5a26d6ccc` |
| Private accuracy review · ds-9b-r3-accuracy-Lt4SPlDe | `08fe3b6ab889a2323cd26b74c311c0b3d7fb56a1d2253780049c5c9e83153c66` |
| Archived offline catalog · general-176-modal-G01ME2QU | `5ce16ca6077c6a3c43678f70934ece73057ab1378b2a4aa80819f746ae991deb` |

The archived catalog is identified by its alias in the table above. The catalog, private review and R3 capture remain local. Use the plan and report aliases for the corresponding evidence.

**NOT DONE** — oversight review of this revision, independent must-see tagging and fit on A and B, Juan’s acceptance, implementation of the new rules, replay, qualification, usefulness review and release. Report staged, merged and installed evidence separately.
