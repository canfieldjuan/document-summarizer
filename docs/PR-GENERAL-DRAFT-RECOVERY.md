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

### A. Keep the first copy of each final paragraph

Use the pair already compared by `parse_response_with_limits` in
`summary/coherent.rs:6899–6919` as the sole definition of a repeat within a
response. The pair is **exact rendered text and evidence IDs sorted by source
catalog position**. This includes application framing and any safe shortening
from section B. Apply the same rule on ordinary parsing and when
`trim::recover` reparses the surviving paragraphs.

Every copy must pass the original shape, length, source, window and framing
checks first. A repeated ID inside one source array is still invalid.
For General, keep the first occurrence of each final pair in encounter order
and skip later matches, even nonadjacent ones, before assigning claim IDs.
Story and Contract still reject a duplicate. Different final text or a
different evidence set always remains distinct. Do not compare raw copies
separately, fold case or whitespace, merge citations or compare across replies.

For example, “The gate opens at midnight.” with `[s1, s2]` and the same text with
`[s2, s1]` resolve to one paragraph. Two different unfinished tails can also
leave that same cited sentence after trimming. Both cases preserve the first
copy and every distinct sibling. Comparing the inputs before recovery would
miss these repeats and leave the final parser rejecting the entire draft.

Use the same retained sequence for sibling preservation, evidence, claim IDs
and coverage, including when a repair collects valid siblings one at a time.
For drafts that need no trimming, continue through ordinary validation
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
  “The gate opens at midnight. Visitors must br” can retain the first sentence.
  “The gate opens at midnight. Unless the road” loses the entire unit because
  the tail may qualify the statement. Withhold a unit with no safe sentence.
- Keep complete siblings unchanged and in order. Reparse the survivors and
  resolve final repeats under A. Preserve the existing withholding warnings.
  If nothing survives, take the existing disclosed fallback or fail closed.
- Carry each surviving paragraph's trim status through that decision. Bind
  warnings to final claim IDs using the **kept copy**. Positions recorded
  before duplicate removal (`summary/coherent/trim.rs:105–129`) can shift or
  disappear. A trimmed first copy keeps exactly one warning and its per-source
  checks even if a later copy is complete. A complete first copy inherits
  neither from a discarded trimmed copy. Other claims keep their own status.
- Preserve prior draft and sibling protections in
  `summary/coherent.rs:4069–4124`. A clipped correction cannot replace a valid
  coverage draft. A repeat-only draft can use the coverage correction in A.
  Once deterministic trim handles a response, no further synthesis is allowed,
  even if a complete copy wins or the response followed a window or framing
  correction. If verified coverage falls short, use the disclosed verified
  claim list when adequate, otherwise fail closed.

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
2. **Repeat cases.** Assert first-copy order for all-identical and interleaved
   repeats. Reversing source order keeps one copy. Different rendered text
   or different evidence keeps both. Story and Contract still reject repeats.
   Check the raw count at and above the limit even if every unit repeats.
   Exercise adequate and inadequate coverage, accepted, invalid and still
   deficient corrections, budget refusal and loss of coverage after Verify.
   Assert request counts and the exact claims, evidence and fallback warnings.
3. **Cut cases.** Replace the exact-only expectation in
   `trim.rs::tests::only_admitted_ceiling_is_recoverable`. Test discovery and
   recovery just below, at and above reduced and full bounds through the
   production caller in `coherent.rs`. Cover multibyte text, trailing and
   leading spaces, empty and blank fields, short fragments, abbreviations,
   decimals, qualifying tails, no survivors and complete siblings. Test shared
   sources, rejected or uncertain contributions and no synthesis after trim.
4. **Combined failures.** Cut the same paragraph at 1200 and 1197 characters
   with different tails but the same safe prefix and evidence. Require one
   retained copy, one trim warning and one contribution check per source.
   Pair a trimmed copy with a complete match in both orders. Expect the warning
   and extra checks only when the trimmed copy comes first. Test a duplicate
   before a distinct trimmed sibling and a duplicate in the last position.
   Assert final claim IDs, no shifted or stray warnings, and verified fallback
   without a correction when coverage falls short.
5. **Isolation.** Probe malformed JSON, missing or extra fields, duplicate,
   foreign and unoffered IDs even on discarded units, mixed windows and
   framing and corrections that lose siblings. Include repeated valid siblings
   in window and framing repairs. Each distinct valid pair must survive once
   in order. Exercise both catalog shapes. Run focused Rust regressions,
   adjacent coverage and verification tests, formatting, strict Clippy and
   bounded neutralizing mutations for each changed guard.
6. **Private offline replay.** Reuse the R2 fixture on the base and candidate.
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
