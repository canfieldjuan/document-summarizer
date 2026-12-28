# General summary recovery for repeated and unfinished paragraphs

**Proposed contract only.** Juan's acceptance is required before implementation.
The goal is to preserve usable, supported General prose when a draft contains
an exact repeat or an unfinished paragraph. A recovered draft still has to
earn delivery through the existing verification and page coverage checks.

## Root cause and baseline

The Linux 9B trial returned verified claim lists for both documents. Offline
replay reproduced both deliveries. The recorder revision `3e345a4` and the
base of this proposal `183f692` have the same Git tree. Locations below are
relative to `src-tauri/src/pipeline/` at that base.

| Saved draft | First failure | Consequence |
| --- | --- | --- |
| A | Paragraphs 6–8 repeat paragraph 5 verbatim with the same ordered source IDs. `summary/coherent.rs:6899–6919` rejects the first duplicate after sorting sources and rendering framing. | The five distinct paragraphs never reach coverage feedback. |
| B | Paragraphs 2–6 are unfinished at 1200, 1200, 1197, 1194 and 1199 characters. `summary/coherent/trim.rs:19–24,83–99` recognizes only exact equality with the ceiling. | Recovery handles 2 and 3, then the ordinary completeness check at `summary/coherent.rs:6858–6863` rejects 4 and stops before 5 and 6. |

The reference is the production General request, Qwen3.5 9B Q4_K_M,
32,768 context, closed thinking, tokenizer `qwen35-pre-cc5fb918-v2`.
Preserve the production prompt and framing, schema, seed and ordinal rules,
source selection and admitted budgets. The private packets are identified by
SHA-256 of their manifests. Only synthetic examples belong in this repository.

- R2 run A/B and Verify — `a5f2a2bbf4594742f87d050332175eb7989cb68319e4df4c1f86b45e6add4838`
- R2 frozen replay — `5df2f6e37bce91fb60a60cd84b1b4f8a724152fa7da8b488c49a454d0b502dd3`
- R2 diagnosis — `cb91113477b61983913a0fee96ff4409b4a7e11f081e87ac7bc2238467086919`
- R2 model, runtime, libraries and input pins (file SHA-256) — `84073b0b7acf0b53a07a754b819803bf3d0be9a741fd27c909eea6d171d9baf6`

## Required change surface

Apply these rules only to new General synthesis responses, including corrections,
in both windowed and unwindowed catalogs. A paragraph is one decoded `RawUnit`.
Keep the existing runtime and transport checks. Validate the original JSON shape,
unit count, request-specific character bound and source metadata before any
removal can hide a violation. Use the current request's offered IDs, source count
and uniqueness rules, window and framing checks. A malformed reply, invalid
sibling or over-budget field cannot become valid by dropping or shortening it.
Preserve existing handling of mixed windows and framing.

### A. Keep the first exact copy

In `summary/coherent.rs`, at the General response boundary shared by
`parse_response_with_limits` and `trim::recover`, compare the decoded
`text` and the original ordered `source_ids` array within each response.
Keep the first occurrence of each valid pair in encounter order. Drop later
identical copies, including nonadjacent ones. Do this once before sorting IDs,
adding framing, shortening text or assigning claim IDs. Each copy must pass
the same original metadata checks. A repeated ID inside one array is invalid.

For example, two copies of “The gate opens at noon.” with `[s1, s2]` yield
one paragraph. A wording, whitespace, case, source or source-order difference
makes a distinct input. Do not fold, paraphrase, merge citations or deduplicate
across responses. Keep the existing final signature check for collisions that
arise only after sorting, framing or trimming. Reversed IDs that sort to the
same evidence, or different tails that yield the same cited prefix, still
fail that check. This protects against silently collapsing distinct inputs.

Use the same retained sequence for parsing, sibling preservation, evidence,
claim IDs and coverage. For complete prose, continue through ordinary validation
and `GeneralCoverage::feedback` (`summary/coherent.rs:3896–3930,4406–4495`).
A sufficient, otherwise valid draft needs no correction. An undercovered one
can use only the existing shared validation allowance of at most one General
correction, subject to context admission. Keep the prior valid draft if the
correction is inadmissible, invalid or still deficient. No repeat-specific retry.

### B. Recover unfinished text within the admitted bound

In `summary/coherent/trim.rs`, replace the equality test in `clipped` for
deterministic recovery. Use one predicate for discovery and per-unit handling.
Use the positive `maxLength` admitted by `summary/coherent/budget.rs:171–195`.
A field qualifies when it has nonblank text without leading whitespace,
its Unicode character count is at or below that bound and the original text
fails `pages::completion_valid`. Include trailing whitespace in the count and
the completeness check. A complete field at the bound stays unchanged.
An overlong field is invalid even if a short prefix would fit.

The observable fact is an incomplete field in a complete structured response.
We cannot infer exactly why the decoder stopped. Apply the same rule even to
a short fragment. A fixed distance from 1200 would miss legitimate incomplete
fields and would vary with the actual budget. Keep the strict parser's complete
text requirement for every retained unit.

- Reuse `trim::prefix` and its existing sentence and qualification rules.
  Keep the longest safe complete prefix byte for byte with its original
  sources. Never finish a word, append punctuation or generate a replacement.
  “The gate opens at noon. Visitors must br” can retain the first sentence.
  “The gate opens at noon. Unless the road” loses the entire unit because
  the tail may qualify the statement. Withhold a unit with no safe sentence.
- Keep complete siblings unchanged and in order. Reparse survivors. Preserve
  the existing trimmed and withheld warnings. Bind each trim warning to the
  **final** claim ID after removal, including when a repeat precedes the trim.
  If nothing survives, take the existing disclosed fallback or fail closed.
- When both defects occur, remove only original exact repeats first, then
  follow deterministic trim. Preserve the no-rewrite path and prior draft and
  sibling protections in `summary/coherent.rs:4069–4124`. A clipped correction
  cannot replace a valid coverage draft. No generation to repair clipping,
  including after a window or framing correction.

### Verification and delivery stay authoritative

Run normal grounding, semantic fidelity and final presented-page coverage.
For every trimmed claim, keep the existing material-contribution check on
**each** source (`summary.rs:1371–1386`, `summary/coherent/trim.rs:155–229`).
A source supporting only discarded text or an uncertain contribution cannot
earn credit. Withhold the affected claim without penalizing a complete sibling
sharing that source. Count only surviving verified citations. Keep the current
disclosed verified claim-list fallback and failure if coverage is inadequate.
See [General coverage](PR-GENERAL-SUMMARY-COVERAGE.md) and
[deterministic trim](PR-GENERAL-DETERMINISTIC-TRIM.md).

## Explicit non-scope

No change to Story or Contract, the model, prompts, schemas, character or token
limits, selection, repair budgets, support criteria, coverage thresholds,
saved results, storage, APIs, UI, dependencies or installed settings. Any prompt
or length experiment is a separate decision. This PR authorizes no live run.

## Verification plan for the implementation PR

1. **Reproduce first.** Use synthetic responses through
   `generate_summary_with_coverage_repair` and the General delivery tests in
   `summary.rs`. Show the current duplicate rejection and the mixed-length
   failure in B before the fix. Also isolate a lone under-limit cut with a
   safe prefix so discovery cannot depend on an exact-limit sibling.
2. **Repeat cases.** Assert first-copy order, all-identical and interleaved
   repeats, distinct text or sources, reversed IDs and post-trim collisions.
   Check the raw count at and above the limit even if every unit repeats.
   Exercise adequate and inadequate coverage, accepted, invalid and still
   deficient corrections, budget refusal and loss of coverage after Verify.
   Assert request counts and the exact claims, evidence and fallback warnings.
3. **Cut cases.** Replace the exact-only expectation in
   `trim.rs::tests::only_admitted_ceiling_is_recoverable`. Test discovery and
   recovery just below, at and above reduced and full bounds through the
   production caller in `coherent.rs`. Cover multibyte text, trailing and
   leading spaces, empty and blank fields, short fragments, abbreviations,
   decimals, qualifying tails, no survivors and complete siblings. Test both
   orders of repeats and cuts, warning-to-claim identity, shared sources,
   rejected or uncertain contributions and zero extra synthesis for trimming.
4. **Isolation.** Probe malformed JSON, missing or extra fields, duplicate,
   foreign and unoffered IDs even on discarded units, mixed windows and
   framing, corrections that lose siblings, and unchanged Story and Contract
   behavior. Exercise both catalog shapes. Run focused Rust regressions,
   adjacent coverage and verification tests, formatting, strict Clippy and
   bounded neutralizing mutations for each changed guard.
5. **Private offline replay.** Reuse the R2 fixture on the base and candidate.
   Reproduce the saved fallback on the base. Compare the candidate's requests
   with the control through synthesis, including prompts, schema, sources,
   seed, ordinal and budget under identical replay inputs. Treat the frozen
   drafts as explicit parser inputs if original request identity is unknown.
   A must retain the first five distinct units and reach the existing coverage
   decision. B must assess every unfinished unit, recording the exact prefix
   or withholding reason for each. Report siblings, source bindings, warnings,
   coverage and the next requested operation. Stop before answering a new or
   unproven correction or verification request. The original replay matched
   request order and prompt lengths. Those alone cannot establish byte parity.

## Assumptions and acceptance

Offline replay establishes deterministic recovery decisions. It cannot supply
a new correction or verification verdict, establish improved writing or qualify
a release. Only a later live comparison can show what the model returns and
which verified prose reaches delivery. Human review still decides usefulness.
Implementation, tests and any fresh qualification remain pending. Oversight
reviews this proposal. Juan accepts the contract before any code changes.
