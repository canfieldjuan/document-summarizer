use super::super::{pages, tests::materiality_fixture};

const IMPRINT: &str = "Copyright 2020. All rights reserved.\nLicensed reproduction only.";

#[test]
fn list_catalog_separates_duties_after_removing_publisher_notice() {
    let source = format!("{IMPRINT}\n\nBuyer pays on receipt. Seller ships tomorrow.");
    let (doc, chunks) = materiality_fixture(&[source.clone(), source.clone()]);
    let (_, old, _, _) = pages::page_scope(1, &chunks, &doc).unwrap();
    assert_eq!(old.quote_candidates.len(), 1);
    assert_eq!(old.quote_candidates[0].exact_quote, source);
    let catalog = CatalogV1::build(&doc, &chunks).unwrap();
    catalog.validate(&doc, &chunks).unwrap();
    for page in &catalog.pages {
        assert_eq!(page.spans[0].content, Content::Furniture);
        assert_eq!(
            quotes(page),
            ["Buyer pays on receipt.", "Seller ships tomorrow."]
        );
    }
}

use super::*;

fn quotes(page: &Page) -> Vec<&str> {
    page.spans
        .iter()
        .filter_map(|span| match &span.content {
            Content::Exact(text) => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

#[test]
fn notice_ends_before_real_payment_terms_even_if_they_repeat() {
    let text = format!("{IMPRINT}\nPayment is due Friday.");
    let (doc, chunks) = materiality_fixture(&[text.clone(), text]);
    let catalog = CatalogV1::build(&doc, &chunks).unwrap();
    assert_eq!(quotes(&catalog.pages[0]), ["Payment is due Friday."]);
}

fn build(inputs: &[&str]) -> CatalogV1 {
    let (doc, chunks) =
        materiality_fixture(&inputs.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    let catalog = CatalogV1::build(&doc, &chunks).unwrap();
    catalog.validate(&doc, &chunks).unwrap();
    for (input, page) in inputs.iter().zip(&catalog.pages) {
        let mut cursor = 0;
        for span in &page.spans {
            assert!(input[cursor..span.bytes.start].trim().is_empty());
            assert!(!span.bytes.is_empty());
            if let Content::Exact(text) = &span.content {
                assert_eq!(text, &input[span.bytes.clone()]);
            }
            cursor = span.bytes.end;
        }
        if page.eligibility_loss.is_none() {
            assert!(input[cursor..].trim().is_empty());
        }
    }
    catalog
}

#[test]
fn interrupted_context_never_detaches_exceptions_or_lead_ins() {
    let catalog = build(&[
        "Routine inspections continue. Fees apply.",
        "Except on holidays. Regular hours resume. Subject to:",
        "Prior written consent. Payment is due tomorrow.",
    ]);
    assert_eq!(quotes(&catalog.pages[0]), ["Routine inspections continue."]);
    assert_eq!(quotes(&catalog.pages[1]), ["Regular hours resume."]);
    assert_eq!(quotes(&catalog.pages[2]), ["Payment is due tomorrow."]);
    assert_eq!(
        catalog.pages[0].spans.last().unwrap().content,
        Content::Incomplete
    );
}

fn removed(page: &Page) -> usize {
    page.spans
        .iter()
        .filter(|s| s.content == Content::Furniture)
        .count()
}

#[test]
fn recurring_title_and_matching_page_counters_are_bound_to_the_edge() {
    let doc = build(&[
        "SERVICE AGREEMENT | Page 1 of 3\n\nPayment is due Friday.\nPage 1",
        "SERVICE AGREEMENT | Page 2 of 3\n\nPayment is due Friday.\nPage 2",
        "SERVICE AGREEMENT | Page 8 of 3\n\nPayment is due Friday.\nPage 8",
    ]);
    for page in &doc.pages[..2] {
        assert_eq!(removed(page), 2);
        assert_eq!(quotes(page), ["Payment is due Friday."]);
    }
    assert_eq!(removed(&doc.pages[2]), 0);
    let doc = build(&["DRAFT", "DRAFT"]);
    assert!(doc
        .pages
        .iter()
        .all(|p| p.furniture_only && quotes(p).is_empty()));
}

#[test]
fn repetition_requires_both_typed_shape_and_distinct_pages() {
    let raw = "CONFIDENTIAL\nPayment due Friday.\nCONFIDENTIAL";
    let single = build(&[raw]);
    assert_eq!(removed(&single.pages[0]), 0);
    for raw in [
        "Payment due Friday.",
        "Name: SERVICE AGREEMENT",
        "FEES MUST APPEAR IN THE REPORT",
        "Balance: $77",
        "May 31, 2020",
        "The buyer shall pay.\nDRAFT\nDuties continue.",
        "Notice.\nMAIN AGREEMENT",
        "DRAFT\n\nService continues.\nDRAFT: $90",
    ] {
        let doc = build(&[raw, raw]);
        assert_eq!(
            removed(&doc.pages[0]),
            usize::from(raw.starts_with("DRAFT\n")),
            "{raw}"
        );
    }
    let doc = build(&["Fee due Friday | Page 1", "Fee due Friday | Page 2"]);
    assert!(doc.pages.iter().all(|p| removed(p) == 0));
    let doc = build(&[
        "SERVICE AGREEMENT | Page 1 of 8",
        "SERVICE AGREEMENT | Page 2 of 8",
    ]);
    assert!(doc.pages.iter().all(|p| removed(p) == 0));
    let doc = build(&["DRAFT\nTerms apply.", "Terms apply.\nDRAFT"]);
    assert!(doc.pages.iter().all(|p| removed(p) == 0));
}

#[test]
fn imprint_requires_a_whole_typed_credit_and_exact_repeat() {
    let generic = "Z Document P4 – 2023. Copyright © 2020 and 2023. All rights reserved. Marks are trademarks of Example. This document was electronically produced by Example. License number 45.";
    let doc = build(&[generic, generic]);
    assert!(doc.pages.iter().all(|p| p.furniture_only));
    for raw in [
        generic.replace("2020", "202"),
        generic.replace("2020", "20AB"),
        generic.replace("© 2020 and 2023", "©"),
        generic.replace("Z Document", "Payment due. Z Document"),
        generic.replace("P4", "P4. Fees apply"),
        generic.replace("2023. Copyright", "2023 Copyright"),
        generic.replace("trademarks", "terms"),
        generic.replace("Marks", "Payment due. Marks"),
        generic.replace("electronically produced", "signed"),
        generic.replace("45.", "."),
        generic.replace("45.", "D1."),
        generic.replace("45.", "45. Pay now."),
        generic
            .replace("Marks", "Licensees must retain marks. Marks")
            .replace("marks. Marks", "marks which"),
        format!("{IMPRINT} Fees apply."),
        format!("Body text.\n{IMPRINT}\nMore terms."),
    ] {
        let doc = build(&[&raw, &raw]);
        assert!(doc.pages.iter().all(|p| removed(p) == 0), "{raw}");
    }
    let changed = generic.replace("45.", "46.");
    assert!(build(&[generic, &changed])
        .pages
        .iter()
        .all(|p| removed(p) == 0));
}

#[test]
fn bottom_imprint_and_counter_leave_multibyte_body_unmodified() {
    let texts = [1, 2].map(|n| format!("Échéance demain.\n{IMPRINT}\nPage {n}"));
    let doc = build(&[&texts[0], &texts[1]]);
    for page in doc.pages {
        assert_eq!(quotes(&page), ["Échéance demain."]);
        assert_eq!(removed(&page), 1);
    }
}

#[test]
fn exact_range_limits_and_missing_context_remain_observable() {
    for length in [599, 600, 601, 956, 1_999, 2_000, 2_001] {
        let text = format!("{}.", "é".repeat(length - 1));
        let doc = build(&[&text]);
        let page = &doc.pages[0];
        assert_eq!(page.spans.len(), 1);
        assert_eq!(page.spans[0].bytes, 0..text.len());
        if length <= 2_000 {
            assert_eq!(quotes(page), [&text]);
        } else {
            assert_eq!(page.spans[0].content, Content::Oversize);
        }
    }
    let partial = build(&["Liability applies. Unless the buyer"]);
    assert_eq!(partial.pages[0].spans.len(), 1);
    assert_eq!(partial.pages[0].spans[0].content, Content::Incomplete);
    let text = format!("Fees apply. Unless {}. Payment follows.", "x".repeat(2_000));
    let doc = build(&[&text]);
    assert_eq!(doc.pages[0].spans[0].content, Content::Oversize);
    assert_eq!(quotes(&doc.pages[0]), ["Payment follows."]);
}

#[test]
fn forms_lead_ins_and_exceptions_remain_intact() {
    for source in [
        "Name: Ada\nBalance: $30",
        "Service is due:\n\nWithin ten days of delivery.",
        "Fees apply.\n\nExcept on public holidays.",
        "Dr. Smith owes $18.50 on delivery.",
    ] {
        assert_eq!(quotes(&build(&[source]).pages[0]), [source]);
    }
    let doc = build(&["03/10/03  A-4", ".....a"]);
    assert_eq!(
        doc.pages[0].eligibility_loss,
        Some(eligibility::Omission::DatePageStamp)
    );
    assert_eq!(
        doc.pages[1].eligibility_loss,
        Some(eligibility::Omission::ScanNoise)
    );
    assert!(doc.pages.iter().all(|p| p.spans.is_empty()));
}

#[test]
fn reconstruction_binds_every_occurrence_and_version() {
    let source = "Étude terminée. Étude terminée.";
    let (mut doc, chunks) = materiality_fixture(&[source.to_owned()]);
    let original = || CatalogV1::build(&doc, &chunks).unwrap();
    let mut moved = original();
    assert_eq!(
        quotes(&moved.pages[0]),
        ["Étude terminée.", "Étude terminée."]
    );
    moved.pages[0].spans[0].bytes = moved.pages[0].spans[1].bytes.clone();
    assert!(moved.validate(&doc, &chunks).is_err());
    let mut wrong = original();
    wrong.pages[0].spans[1].content = Content::Exact("Étude.".into());
    assert!(wrong.validate(&doc, &chunks).is_err());
    let current = original();
    doc.normalization_version.push_str("-later");
    assert!(current.validate(&doc, &chunks).is_err());
    doc.pages[0].content[0].text.push('!');
    assert!(CatalogV1::build(&doc, &chunks).is_err());
}

#[test]
fn list_catalog_protects_terms_inside_publisher_credit() {
    let source = "Z Document P4 – 2023. Copyright 2021. All rights reserved. Marks are trademarks of Example. This document was electronically produced by Example. Payment is due Friday. License number 45.";
    let catalog = build(&[source, source]);
    assert_eq!(removed(&catalog.pages[0]), 0);
}

#[test]
fn list_catalog_separates_short_prose_after_label() {
    let catalog = build(&["Fees: Payment is due Friday. Notices are due Monday."]);
    assert_eq!(
        quotes(&catalog.pages[0]),
        ["Fees: Payment is due Friday.", "Notices are due Monday."]
    );
}

#[test]
fn classification_never_depends_on_blank_rows_or_a_lookalike_counter() {
    let doc = build(&[
        "\nDRAFT\n\nServices continue.",
        "\nDRAFT\n\nServices continue.",
    ]);
    assert!(doc.pages.iter().all(|p| removed(p) == 1));
    assert_eq!(doc.pages[0].spans[0].bytes, 1..7);
    for rows in [
        ["Page 3", "Page 4"],
        ["Copyrighted material. Licensed reproduction only."; 2],
        ["Due Friday. Copyright 2020. All rights reserved. Licensed reproduction only."; 2],
        ["Z Document 4. Copyright 2020. All rights reserved. License number 15."; 2],
        ["Work continues.\nZ Document 4. Copyright 2020. All rights reserved. Marks are trademarks of Example. This document was electronically produced by Example."; 2],
        ["Work continues.\nZ Document 4. Copyright 2020. All rights reserved. Marks are trademarks of Example. This document was electronically produced by Example. License number 45"; 2],
        ["Page 4 of 2", "Page 5 of 2"],
        ["PARTY: SERVICE AGREEMENT", "PARTY: SERVICE AGREEMENT"],
        ["Copyright 2023. Unrelated terms. Licensed reproduction only."; 2],
        ["Copyright 2023. All rights reserved. Fees apply. Licensed reproduction only."; 2],
        ["SERVICE REPORT | Amount due", "SERVICE REPORT | Amount due"],
    ] {
        assert!(
            build(&rows).pages.iter().all(|p| removed(p) == 0),
            "{rows:?}"
        );
    }
    let changed = IMPRINT.replace("2020", "2021");
    assert!(build(&[IMPRINT, &changed])
        .pages
        .iter()
        .all(|p| removed(p) == 0));
}

#[test]
fn malformed_source_boundaries_never_reconstruct() {
    let (doc, mut chunks) = materiality_fixture(&["First duty applies.".into()]);
    chunks.chunking_version.clear();
    assert!(CatalogV1::build(&doc, &chunks).is_err());
}

pub(super) fn block_pair(first: &str, second: &str) -> (NormalizedDocument, ChunkedDocument) {
    let (mut doc, mut chunks) = materiality_fixture(&[first.into(), first.into()]);
    let chunk = &mut chunks.chunks[0];
    for (index, page) in doc.pages.iter_mut().enumerate() {
        let mut extra = page.content[0].clone();
        extra.block_id = format!("new-block-{index}");
        extra.text = second.to_owned();
        chunk
            .block_ids
            .insert(index * 2 + 1, extra.block_id.clone());
        chunk
            .source_spans
            .insert(index * 2 + 1, extra.source.clone());
        page.content.push(extra);
    }
    chunk.text = doc
        .pages
        .iter()
        .flat_map(|p| &p.content)
        .map(|b| b.text.as_str())
        .collect::<Vec<_>>()
        .join("\n\n");
    (doc, chunks)
}

#[test]
fn never_use_the_next_blocks_end_offset_for_a_publisher_range() {
    for first in ["Copyright 2020.", "Service continues.\nCopyright 2020."] {
        let (doc, chunks) = block_pair(first, "All rights reserved. Licensed reproduction only.");
        let catalog = CatalogV1::build(&doc, &chunks).unwrap();
        assert!(catalog.pages.iter().all(|p| removed(p) == 0));
    }
}

#[test]
fn retained_ranges_stay_with_the_original_block() {
    let (doc, chunks) = block_pair("Service continues.", IMPRINT);
    let catalog = CatalogV1::build(&doc, &chunks).unwrap();
    for (n, page) in catalog.pages.iter().enumerate() {
        assert_eq!(page.spans.len(), 2);
        assert_eq!(page.spans[1].block_id, format!("new-block-{n}"));
        assert_eq!(page.spans[1].content, Content::Furniture);
        assert_eq!(page.spans[0].block_id, doc.pages[n].content[0].block_id);
    }
}

#[test]
fn list_catalog_unrelated_tail_cannot_swallow_a_bounded_form() {
    for size in [600, 601, 2_000] {
        let form = format!("Item: {}", "x".repeat(size - 6));
        let source = format!("unfinished prose\n\n{form}");
        let doc = build(&[&source]);
        assert_eq!(quotes(&doc.pages[0]).len(), 1, "field size {size}");
        assert_eq!(quotes(&doc.pages[0]), [&form]);
    }
}

#[test]
fn only_a_bounded_form_can_separate_from_an_unpunctuated_heading() {
    let source = "Conditions of payment\n\nThe balance is due Friday.";
    let doc = build(&[source]);
    assert_eq!(quotes(&doc.pages[0]), [source]);

    let oversize = format!("Unfinished heading\n\nItem: {}", "x".repeat(2_001));
    let doc = build(&[&oversize]);
    assert_eq!(doc.pages[0].spans.len(), 1);
    assert!(quotes(&doc.pages[0]).is_empty());
}

const CREDIT: &str = "Z Document P4 – 2023. Copyright 2021. All rights reserved.\nMarks are trademarks of Example. This document was electronically produced by Example, Inc. license number 45. Electronic copying of this Sample is prohibited and\nconstitutes a violation of copyright laws.";

#[test]
fn review_full_credit_counter_and_adjacent_terms() {
    let first = format!("SERVICE AGREEMENT\n\n{CREDIT}  1\n\nPayment is due Friday.");
    let second = format!("{CREDIT}  2\nPayment is due Friday.");
    for page in build(&[&first, &second]).pages {
        assert_eq!(removed(&page), 1);
        assert_eq!(quotes(&page), ["Payment is due Friday."]);
    }
}

#[test]
fn review_counter_shapes_keep_independent_prose() {
    for (one, two) in [
        ("1", "2"),
        ("1/2", "2/2"),
        ("1 / 2", "2 / 2"),
        ("Page 1", "Page 2"),
    ] {
        let due = "Payment is due Friday.";
        let cancel = "Either party may cancel.";
        for rows in [
            [format!("{due}\n{one}"), format!("{cancel}\n{two}")],
            [format!("{one}\n{due}"), format!("{two}\n{cancel}")],
        ] {
            let catalog = build(&[&rows[0], &rows[1]]);
            assert_eq!(quotes(&catalog.pages[1]), [cancel], "{two}");
            assert_eq!(quotes(&catalog.pages[0]), [due]);
            assert!(catalog.pages.iter().all(|p| removed(p) == 1));
        }
    }
}

#[test]
fn review_unrelated_tails_do_not_open_a_sentence() {
    for row in [
        "Example Company 555-0100",
        "Signature __________",
        "COPY",
        "9",
    ] {
        let source = format!("Fees apply.\n{row}");
        let doc = build(&[&source, "Either party may cancel."]);
        assert_eq!(quotes(&doc.pages[1]), ["Either party may cancel."], "{row}");
        assert_eq!(removed(&doc.pages[0]), 0);
    }
    let doc = build(&[
        "The buyer shall",
        "deliver the goods. Regular hours resume.",
    ]);
    assert_eq!(quotes(&doc.pages[1]), ["Regular hours resume."]);
}

#[test]
fn review_clause_heading_governs_first_point_only() {
    for heading in [
        "3. Liability.",
        "Liability.",
        "3.2. Limited Liability.",
        "3.\n\nLiability.",
    ] {
        let clause = format!("{heading} Liability is limited to fees paid.");
        let source = format!("{clause} Notices are due Monday.");
        assert_eq!(
            quotes(&build(&[&source]).pages[0]),
            [&clause, "Notices are due Monday."]
        );
    }
}

#[test]
fn review_unfinished_forms_withhold_both_sides() {
    for text in [
        "Payment: $800\nUnless the buyer",
        "Name: Ada\nBalance: $30\nUnless the buyer",
        "Fee: $30 unless",
        "Fee: $30 unless the buyer",
        "Fee: $30\nSubject to:",
    ] {
        let doc = build(&[text, "obtains a waiver. Notices are due Monday."]);
        assert!(quotes(&doc.pages[0]).is_empty(), "{text}");
        assert_eq!(quotes(&doc.pages[1]), ["Notices are due Monday."]);
    }
    for text in [
        "Fee: $30",
        "Fee: $30 unless waived.",
        "Fee: $30\nUnless the buyer obtains a waiver.",
    ] {
        assert_eq!(quotes(&build(&[text]).pages[0]), [text]);
    }
}

#[test]
fn review_field_labels_are_not_conditions() {
    let source = "Name: Ada\nWhen: Friday";
    assert_eq!(quotes(&build(&[source]).pages[0]), [source]);
    assert!(quotes(&build(&["Fee: $30 unless\nName: Ada"]).pages[0]).is_empty());
}

#[test]
fn review_wrapped_credit_after_license_row() {
    let row = CREDIT.replace("45. Electronic", "45.\nElectronic");
    let source = format!("{row}\nPayment is due Friday.");
    for page in build(&[&source, &source]).pages {
        assert_eq!(quotes(&page), ["Payment is due Friday."]);
        assert_eq!(page.spans[0].bytes, 0..row.len() + 1);
    }
}

#[test]
fn review_label_does_not_bind_the_next_page() {
    let doc = build(&["Terms apply.\nSignature:", "Either party may cancel."]);
    assert_eq!(quotes(&doc.pages[1]), ["Either party may cancel."]);
}

#[test]
fn credit_bounds_preserve_lookalikes_and_interior_lines() {
    for text in [
        CREDIT.replace("rights reserved", "rights reserved here"),
        CREDIT.replace("This document was", "This file was"),
        CREDIT.replace("license number", "reference number"),
        CREDIT.replace("Inc. license", "Inc license"),
        CREDIT.replace("electronically produced", "printed"),
        CREDIT.replace("Electronic copying", "Late payment"),
        CREDIT.replace("is prohibited", "is allowed"),
        CREDIT.replace("copyright laws.", "copyright laws. Fees apply."),
        CREDIT.replace("this Sample", "this $50 Sample"),
        IMPRINT.replace("Copyright ", "Copyrighted "),
        CREDIT
            .replace("Example, Inc.", "Example copyright laws.")
            .split_once("45.")
            .unwrap()
            .0
            .to_string()
            + "45",
    ] {
        assert!(
            build(&[&text, &text]).pages.iter().all(|p| removed(p) == 0),
            "{text}"
        );
    }
    let wrapped = CREDIT.replace("Electronic copying", "Electronic\ncopying");
    assert!(build(&[&wrapped, &wrapped])
        .pages
        .iter()
        .all(|p| p.furniture_only));
    let rows = [1, 2].map(|p| format!("{IMPRINT}\nPage {p} of 5"));
    for page in build(&[&rows[0], &rows[1]]).pages {
        assert_eq!(page.spans[0].bytes.end, IMPRINT.len() + 1);
    }
    for (first, second) in [
        ("Terms apply.", "DRAFT\nFees apply."),
        ("Terms apply.\nDRAFT", "Fees apply."),
        (&*format!("Terms apply.\n{IMPRINT}"), "Fees apply."),
    ] {
        let (doc, chunks) = block_pair(first, second);
        assert!(CatalogV1::build(&doc, &chunks)
            .unwrap()
            .pages
            .iter()
            .all(|p| removed(p) == 0));
    }
}

#[test]
fn heading_and_open_range_limits() {
    let is_heading = |s: &str| eligibility::heading_title(s, 1);
    assert!(!is_heading(&"A".repeat(121)));
    assert!(!is_heading(&"Word ".repeat(13)));
    assert!(!is_heading("Important #1"));
    assert!(!is_heading("Title2"));
    assert!(quotes(&build(&["3. Liability."]).pages[0]).is_empty());
    for (start, keeps_next) in [("The buyer agrees to", false), ("Example 555-0100", true)] {
        let page = &build(&[start, "provide notice."]).pages[1];
        assert_eq!(!quotes(page).is_empty(), keeps_next);
    }
    assert_eq!(
        quotes(&build(&["Unfinished prose\n\nitem: $30"]).pages[0]),
        ["item: $30"]
    );
}

#[test]
fn field_boundaries_preserve_complete_values() {
    for s in ["Fee: $30,", "Terms: Buyer shall"] {
        assert!(quotes(&build(&[s]).pages[0]).is_empty());
    }
    for s in ["Details:\nName: Ada", "Name: Ada\nFee: $30 unless waived."] {
        assert_eq!(quotes(&build(&[s]).pages[0]), [s]);
    }
    assert_eq!(
        quotes(&build(&["Fees apply.\nName: Ada"]).pages[0]),
        ["Fees apply."]
    );
}

#[test]
fn review_interior_credit_is_not_a_page_edge() {
    let body = "Ordinary text.\n".repeat(18);
    let rows = [1, 2].map(|p| format!("{body}{CREDIT}  {p}\nPayment is due Friday."));
    assert!(build(&[&rows[0], &rows[1]])
        .pages
        .iter()
        .all(|p| removed(p) == 0));
    let row = format!("{CREDIT}  1\nMore text.");
    let (mut doc, mut chunks) = block_pair("Terms apply.", &row);
    doc.pages[1].content[1].text = row.replace("  1\n", "  2\n");
    let chunk = &mut chunks.chunks[0];
    chunk.text.truncate(chunk.text.len() - row.len());
    chunk.text.push_str(&doc.pages[1].content[1].text);
    assert!(CatalogV1::build(&doc, &chunks)
        .unwrap()
        .pages
        .iter()
        .all(|p| removed(p) == 0));
}

#[test]
fn second_review_broken_sentences_never_become_independent_quotes() {
    let mut admitted = Vec::new();
    for (before, after) in [
        ("The seller will not be", "Liable for delay."),
        ("The cap in Section 4.2", "does not apply to injury."),
        ("Payment is due within 30", "days of receipt."),
        (
            "The nonrefundable deposit is",
            "$500 and is due at signing.",
        ),
        (
            "Send every cancellation notice to",
            "Acme Supply within ten days.",
        ),
        ("Payment is due on", "June 1 of each year."),
        ("We reimburse 50%", "of travel expenses."),
        (
            "The agent (including affiliates)",
            "is bound by the agreement.",
        ),
        ("Payment is due within", "30 days after signing."),
        ("The price is", "3.25 percent of the total."),
        ("The amount is", "30 Dollars."),
        ("The seller will not be", "Liable."),
        ("The account number is 555-0100", "and must be supplied."),
    ] {
        let tail = format!("{after} Notices are due Monday.");
        let doc = build(&[before, &tail]);
        if quotes(&doc.pages[1]) != ["Notices are due Monday."] {
            admitted.push((before, quotes(&doc.pages[1]).join(" | ")));
        }
    }
    assert_eq!(admitted, Vec::<(&str, String)>::new());
}

#[test]
fn second_review_positive_breaks_preserve_the_next_point() {
    for footer in [
        "- 1 -",
        "Page 1 of 2",
        "Signature __________",
        "COPY",
        "Example 555-0100",
        "Office help@example.org",
    ] {
        let doc = build(&[&format!("Payment applies.\n{footer}"), "provide notice."]);
        assert_eq!(quotes(&doc.pages[1]), ["provide notice."], "{footer}");
    }
    for next in [
        "4. Fees apply.",
        "(b) Payment applies.",
        "Section 3. Term. Fees apply.",
        "TERMS AND CONDITIONS\n\nFees apply.",
    ] {
        assert_eq!(
            quotes(&build(&["The previous text is", next]).pages[1]),
            [next]
        );
    }
}

#[test]
fn second_review_same_edge_only_and_never_delete_on_repetition() {
    let footer = "Printed for internal circulation";
    let end = format!("Terms apply.\n{footer}");
    let doc = build(&[&end, "Fees apply.", &end]);
    assert_eq!(quotes(&doc.pages[1]), ["Fees apply."]);
    assert_eq!(removed(&doc.pages[0]), 0);
    let front = format!("{footer}\nTerms apply.");
    let doc = build(&[&end, "Fees apply.", &front]);
    assert!(quotes(&doc.pages[1]).is_empty());
}

#[test]
fn second_review_clause_markers_belong_to_the_following_point() {
    let mut wrong = Vec::new();
    for label in [
        "4. Fees & Costs.",
        "5. Buyer's Duties.",
        "6. Non-Payment.",
        "(b) Term.",
        "iv. Term.",
        "A. Term.",
        "Section 3. Term.",
        "IV. Term.",
        "(iv) Term.",
        "3.2. Term.",
    ] {
        let point = format!("{label} Service ends tomorrow.");
        let source = format!("Payment is due Friday. {point} Notices are due Monday.");
        let doc = build(&[&source]);
        if quotes(&doc.pages[0]) != ["Payment is due Friday.", &point, "Notices are due Monday."] {
            wrong.push((label, quotes(&doc.pages[0]).join(" | ")));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn second_review_inline_answers_are_not_headings() {
    for heading in ["Term.", "4. Term.", "(b) Term."] {
        let answer = format!("{heading} Yes.");
        let source = format!("{answer} Is it refundable? Yes.");
        assert_eq!(
            quotes(&build(&[&source]).pages[0]),
            [&answer, "Is it refundable? Yes."]
        );
    }
    let doc = build(&["Is a deposit due? Yes. Is it refundable? Yes."]);
    assert_eq!(
        quotes(&doc.pages[0]),
        ["Is a deposit due? Yes.", "Is it refundable? Yes."]
    );
    assert_eq!(
        quotes(&build(&["Work begins.\nTerm. Service ends tomorrow."]).pages[0]),
        ["Work begins.", "Term. Service ends tomorrow."]
    );
}

#[test]
fn second_review_breaks_require_structural_evidence() {
    let mut wrong = Vec::new();
    for (before, after, independent) in [
        ("Subject to:", "Prior written consent.", false),
        ("The price is", "3.25 Dollars per unit.", false),
        ("The customer will", "Acknowledge the invoice.", false),
        (
            "Terms to follow",
            "PAYMENT TERMS: Payment is due tomorrow.",
            true,
        ),
        ("The terms continue", "§ 7. Limits. No fees apply.", true),
        ("The order is", "Acme Supply within ten days.", false),
        ("The buyer shall call 555-0100", "before delivery.", false),
        ("Account 555-0100 remains", "on file.", false),
        ("Office help@example.org remains", "on file.", false),
        ("Account 123", "is overdue.", false),
        ("Account 123 456", "is overdue.", false),
        ("Terms apply. 30", "days remain.", false),
        ("ALPHA\nBETA", "will guarantee payment.", false),
        ("The amount is ___", "per month.", false),
        ("Acme", "will guarantee payment.", false),
        ("Acme Supply", "will guarantee payment.", false),
        ("SUPPLIER SHALL", "provide notice.", false),
        ("unless:", "Prior notice is given.", false),
        ("The amount is", "30 Dollars.", false),
        ("The order ships", "to the buyer\nwithin ten days.", false),
        (
            "The draft ends here",
            "3.2 Payment Terms. Payment is due tomorrow.",
            true,
        ),
    ] {
        let doc = build(&[before, after]);
        if !quotes(&doc.pages[1])
            .into_iter()
            .eq(independent.then_some(after))
        {
            wrong.push((before, after, quotes(&doc.pages[1]).join(" | ")));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn second_review_clause_markers_must_follow_a_sentence_boundary() {
    for sentence in [
        "The cost schedule refers to Sec. (b) of the agreement.",
        "Consult Dr. A. Smith before signing.",
        "The reference is Plan.B. in the appendix.",
    ] {
        assert_eq!(quotes(&build(&[sentence]).pages[0]), [sentence]);
    }
}

#[test]
fn third_review_wrapped_first_lines_need_a_blank_separator() {
    let mut leaked = Vec::new();
    for (before, fragment) in [
        ("The buyer shall notify", "Acme Supply\nbefore delivery."),
        (
            "Send every cancellation notice to",
            "Acme Supply\nwithin ten days.",
        ),
        ("The seller will not be", "Liable\nfor delay."),
        ("The buyer agrees to", "TERMS AND CONDITIONS\nFees apply."),
        ("The buyer shall notify", "Acme Supply\r\nbefore delivery."),
        ("The buyer shall notify", "Acme Supply."),
        (
            "The buyer shall notify",
            "the recipient\n\nbefore delivery.",
        ),
    ] {
        let next = format!("{fragment} Notices are due Monday.");
        if quotes(&build(&[before, &next]).pages[1]) != ["Notices are due Monday."] {
            leaked.push(fragment);
        }
    }
    assert!(leaked.is_empty(), "{leaked:?}");
    for next in [
        "Delivery Terms\n\nNotices are due Monday.",
        "Delivery Terms\r\n \t\r\nNotices are due Monday.",
    ] {
        assert_eq!(quotes(&build(&["The draft ends", next]).pages[1]), [next]);
    }
}

#[test]
fn third_review_capitals_alone_do_not_end_a_clause() {
    for (tail, fragment) in [
        ("THE SELLER DISCLAIMS", "all warranties."),
        ("BUYER WAIVES", "all claims."),
        ("BUYER\tWAIVES", "all claims."),
        ("SHALL", "give notice."),
    ] {
        let next = format!("{fragment} Notices are due Monday.");
        assert_eq!(
            quotes(&build(&[tail, &next]).pages[1]),
            ["Notices are due Monday."],
            "{tail}"
        );
    }
    let footer = "Fee terms apply.\nCUSTOMER COPY";
    let doc = build(&[footer, "Delivery is free.", footer]);
    assert_eq!(quotes(&doc.pages[1]), ["Delivery is free."]);
    assert_eq!(removed(&doc.pages[0]), 0);
}

#[test]
fn third_review_only_a_set_apart_cover_introduces_the_body_across_a_credit() {
    let second = format!("{CREDIT}  2\nPayment is due Friday.");
    for before in ["THE SELLER DISCLAIMS\n\n", "SERVICE AGREEMENT\n"] {
        let first = format!("{before}{CREDIT}  1\n\nall warranties. Work resumes.");
        let doc = build(&[&first, &second]);
        assert_eq!(removed(&doc.pages[0]), 1);
        assert_eq!(quotes(&doc.pages[0]), ["Work resumes."], "{before}");
    }
    let first = format!("SERVICE AGREEMENT\n\n{CREDIT}  1");
    let doc = build(&[&first, &second]);
    assert!(quotes(&doc.pages[1]).is_empty());
}

#[test]
fn third_review_contact_value_must_follow_a_lone_label() {
    let next = "1.1 The buyer must pay within ten days.";
    for tail in [
        "Email:\nhelp@example.org",
        "Contact details\n\nEmail: \r\n  sales12@example.org",
        "Phone:\n(555) 555-0100",
    ] {
        assert_eq!(quotes(&build(&[tail, next]).pages[1]), [next], "{tail}");
    }
    for tail in [
        "Send every notice to\nhelp@example.org",
        "Send every notice to:\nhelp@example.org",
        "Email\nhelp@example.org",
        "Email:\n\nhelp@example.org",
        "Email:\nOffice help@example.org",
        "Email:\nhelp@example.org before",
        "Email:\nhelp@invalid",
        "Phone:\n555-01",
        "Fees apply. Email:\nhelp@example.org",
    ] {
        assert!(quotes(&build(&[tail, next]).pages[1]).is_empty(), "{tail}");
    }
}

#[test]
fn wrapped_contact_requires_a_numbered_capitalized_restart() {
    let before = "If notices are sent to\nEmail:\nhelp@example.org";
    let after = "the seller must respond within ten days.";
    let doc = build(&[before, after]);
    assert!(
        quotes(&doc.pages[1]).is_empty(),
        "{:?}",
        quotes(&doc.pages[1])
    );
    for field in [
        before,
        "If notices are sent to\nPhone:\n(555) 555-0100",
        "Email:\nhelp@example.org",
    ] {
        for continuation in [
            after,
            "The seller must respond within ten days.",
            "Payment Terms\n\nThe seller must respond.",
            "PAYMENT TERMS: The seller must respond.",
            "1.1 the seller must respond.",
            "2. the seller must respond.",
            "1.1 $500 is due.",
            "30 Days remain.",
        ] {
            let next = format!("{continuation} Notices are due Monday.");
            assert_eq!(
                quotes(&build(&[field, &next]).pages[1]),
                ["Notices are due Monday."],
                "{field} / {continuation}"
            );
        }
        for clause in [
            "1.1 The buyer must pay within ten days.",
            "2. Fees apply.",
            "Section 3. Term. Work starts tomorrow.",
            "(b) Payment is due tomorrow.",
        ] {
            assert_eq!(
                quotes(&build(&[field, clause]).pages[1]),
                [clause],
                "{field}"
            );
        }
    }
}

#[test]
fn slice_two_standalone_answers() {
    let q = "Is a deposit due?";
    for answer in ["Yes.", "Not Yet.", "Pending Review."] {
        let pair = format!("{q}\n{answer}");
        let text = format!("{pair}\nIs it refundable? Yes.");
        assert_eq!(
            quotes(&build(&[&text]).pages[0]),
            [pair.as_str(), "Is it refundable? Yes."]
        );
    }
    let doc = build(&[q, "Yes.\nIs it refundable? Yes."]);
    assert_eq!(quotes(&doc.pages[1]), ["Is it refundable? Yes."]);
}

#[test]
fn slice_two_article_headings() {
    for header in [
        "ARTICLE IV. Term.",
        "Article 3. Fees & Costs.",
        "ARTICLE IV.\n\nTerm.",
    ] {
        let clause = format!("{header} Service ends tomorrow.");
        let text = format!("Payment is due Friday. {clause} Notices are due Monday.");
        assert_eq!(
            quotes(&build(&[&text]).pages[0]),
            ["Payment is due Friday.", &clause, "Notices are due Monday."]
        );
    }
}

#[test]
fn slice_two_negative_answer() {
    for divider in ["\n", "\n\n", "\r\n\r\n", "\n  \n"] {
        let pair = format!("Is a deposit due?{divider}No.");
        let source = format!("{pair}{divider}Is it refundable? Yes.");
        assert_eq!(
            quotes(&build(&[&source]).pages[0]),
            [pair.as_str(), "Is it refundable? Yes."]
        );
    }
}

#[test]
fn slice_two_negative_answer_requires_a_question_and_a_whole_row() {
    let split = build(&["Is this approved?", "No.\nWhen does it end? Friday."]);
    assert_eq!(quotes(&split.pages[1]), ["When does it end? Friday."]);
    for source in [
        "No.\nTwelve applies.",
        "See the reference.\nNo.\nTwelve applies.",
    ] {
        let doc = build(&[source]);
        assert_eq!(quotes(&doc.pages[0]).last(), Some(&"No.\nTwelve applies."));
    }
    for row in [" No.\nTwelve applies.", "\nNo. Twelve applies."] {
        let text = format!("Which reference?{row}");
        assert_eq!(quotes(&build(&[&text]).pages[0]), [text.as_str()]);
    }
}

#[test]
fn slice_two_answers_do_not_disable_initials_or_explicit_headings() {
    let text = "Who must sign?\nDr.\nSmith must sign. Who pays?\nARTICLE IV. Fees. Buyer pays.";
    assert_eq!(
        quotes(&build(&[text]).pages[0]),
        [
            "Who must sign?\nDr.\nSmith must sign.",
            "ARTICLE IV. Fees. Buyer pays."
        ]
    );
}

#[test]
fn qa_governing_context() {
    let mut failures = vec![];
    for (source, expected) in [
        ("Is a deposit due?\nNo.", vec!["Is a deposit due?\nNo."]),
        (
            "How long is the warranty?\n30 days.",
            vec!["How long is the warranty?\n30 days."],
        ),
        (
            "Can the buyer cancel? Only with ten days notice.",
            vec!["Can the buyer cancel? Only with ten days notice."],
        ),
        (
            "Is it paid? No. Is it refundable? Yes. The buyer pays.",
            vec!["Is it paid? No. Is it refundable? Yes.", "The buyer pays."],
        ),
        (
            "1. Is it paid?\nNo.\n2. Is it refundable?\nYes.",
            vec!["1. Is it paid?\nNo.", "2. Is it refundable?\nYes."],
        ),
        (
            "Who pays? Who files?\n\nThe buyer. Notices expire.",
            vec!["Who pays? Who files?\n\nThe buyer.", "Notices expire."],
        ),
    ] {
        let catalog = build(&[source]);
        let actual = quotes(&catalog.pages[0]);
        if actual != expected {
            failures.push(format!("{source:?} gave {actual:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn qa_end_of_range() {
    let doc = build(&["Is a deposit due?", "No.\nThe buyer pays rent."]);
    assert_eq!(
        (quotes(&doc.pages[0]), quotes(&doc.pages[1])),
        (vec![], vec!["The buyer pays rent."])
    );
    assert_eq!(doc.pages[0].spans[0].content, Content::Incomplete);
    assert_eq!(doc.pages[1].spans[0].content, Content::Incomplete);
}

#[test]
fn qa_marker_restarts_and_unanswered_tails() {
    for clause in [
        "1. Buyer pays.",
        "(b) Term. Buyer pays.",
        "ARTICLE IV. Fees. Buyer pays.",
    ] {
        let source = format!("Which terms apply?\n{clause}");
        let catalog = build(&[&source]);
        assert_eq!(quotes(&catalog.pages[0]), [clause]);
        assert_eq!(catalog.pages[0].spans[0].content, Content::Incomplete);
        let split = build(&["Which terms apply?", clause]);
        assert_eq!(quotes(&split.pages[1]), [clause]);
    }
    let doc = build(&["Who pays?", "No.\nWho pays?", "No.\nRent is due."]);
    assert!(doc.pages[..2].iter().all(|p| quotes(p).is_empty()));
    assert_eq!(quotes(&doc.pages[2]), ["Rent is due."]);
}

#[test]
fn qa_never_stitches_across_blocks_or_excluded_rows() {
    let (doc, chunks) = block_pair("Is a deposit due?", "No.\nRent is due.");
    let catalog = CatalogV1::build(&doc, &chunks).unwrap();
    for page in &catalog.pages {
        assert_eq!(quotes(page), ["Rent is due."]);
    }
    let first = format!("Is a deposit due?\n{IMPRINT}");
    let second = format!("No.\nRent is due.\n{IMPRINT}");
    let catalog = build(&[&first, &second]);
    assert!(catalog.pages.iter().all(|p| removed(p) > 0));
    assert!(quotes(&catalog.pages[0]).is_empty());
    assert_eq!(quotes(&catalog.pages[1]), ["Rent is due."]);
}

#[test]
fn qa_limit_applies_to_the_whole_pair() {
    for n in [1999, 2000, 2001] {
        let pair = format!("What?\r\n{}.", "é".repeat(n - 8));
        assert_eq!(pair.chars().count(), n);
        let doc = build(&[&pair]);
        let spans = &doc.pages[0].spans;
        assert_eq!(spans.len(), 1);
        assert_eq!(spans[0].bytes, 0..pair.len());
        assert_eq!(
            spans[0].content,
            if n > 2000 {
                Content::Oversize
            } else {
                Content::Exact(pair)
            }
        );
    }
}

#[test]
fn qa_inline_negative_before_numbered_questions() {
    let reference = "Which item? No. 12.";
    assert_eq!(quotes(&build(&[reference]).pages[0]), [reference]);
    for join in [" ", "\n"] {
        let source = format!("1. Is it paid? No.{join}2. Is it refundable? Yes.");
        assert_eq!(
            quotes(&build(&[&source]).pages[0]),
            ["1. Is it paid? No.", "2. Is it refundable? Yes."]
        );
    }
}

#[test]
fn qa_terminal_negative_and_unfinished_text() {
    let pair = "Is a payment due? No.";
    assert_eq!(quotes(&build(&[pair]).pages[0]), [pair]);
    let open = "May I cancel?  Only with";
    let doc = build(&[open]);
    assert_eq!(doc.pages[0].spans.len(), 1);
    assert_eq!(doc.pages[0].spans[0].bytes, 0..open.len());
    assert_eq!(doc.pages[0].spans[0].content, Content::Incomplete);
}

#[test]
fn qa_unfinished_heading_ends_the_question_context() {
    // A new section starts before the break. Its reference is not an
    // answer to the preceding question, so "No." cannot release a fragment.
    let doc = build(&[
        "Who pays?\n2. Fees.",
        "No.\nTwelve applies. The buyer signs.",
    ]);
    assert!(quotes(&doc.pages[0]).is_empty());
    assert_eq!(quotes(&doc.pages[1]), ["The buyer signs."]);
}

#[test]
fn governing_list_keeps_the_intro_and_stops_at_the_next_sentence() {
    let mut failures = Vec::new();
    for list in [
        "The tenant shall not:\n1. Smoke indoors.\n2. Sublet the unit.",
        "The seller is not responsible for:\n(a) Freight charges.\n(b) Sales taxes.",
        "The warranty does not cover:\n- Paint damage.\n- Water damage.",
        "The tenant shall not:\n1. Smoke indoors;\n2. Sublet the unit.",
    ] {
        for tail in ["", "\nRent is due Friday."] {
            let text = format!("{list}{tail}");
            let catalog = build(&[&text]);
            let actual = quotes(&catalog.pages[0]);
            let mut expected = vec![list];
            if !tail.is_empty() {
                expected.push(tail.trim());
            }
            if actual != expected {
                failures.push(format!("{text:?} gave {actual:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn governing_list_does_not_release_a_continuation_on_another_page() {
    let doc = build(&[
        "The tenant shall not:\n1. Smoke indoors.",
        "2. Sublet the unit.\n3. Change locks.\nRent is due Friday.",
    ]);
    assert_eq!(quotes(&doc.pages[1]), ["Rent is due Friday."]);
}

#[test]
fn governing_list_nested_items_and_inline_markers_stay_in_one_range() {
    for list in [
        "The tenant shall not:\n1. Install any of the following:\n(a) Exterior locks.\n(b) Metal doors.\n2. Remove fixtures.",
        "The tenant shall not: 1. Smoke indoors. 2. Sublet the unit.",
        "The tenant shall not:\n\nA. Smoke indoors.\n\nB. Sublet the unit.",
        "The policy excludes:\n• Fire.\n• Flood.",
        "The policy excludes:\n* Fire.\n* Flood.",
        "The policy excludes:\n– Fire.\n– Flood.",
        "The policy excludes:\n— Fire.\n— Flood.",
        "The policy excludes:\n(1) Freight.\n(2) Sales taxes.",
        "The policy excludes:\n1) Freight.\n2) Sales taxes.",
        "The policy excludes: (i) freight. (ii) taxes.",
    ] {
        let source = format!("Fees apply. {list} Rent is due Friday.");
        let doc = build(&[&source]);
        assert_eq!(
            quotes(&doc.pages[0]), ["Fees apply.", list, "Rent is due Friday."], "{source}"
        );
    }
}

#[test]
fn governing_list_limit_counts_the_intro_whitespace_and_all_items() {
    for length in [1999, 2000, 2001] {
        let prefix = "The warranty excludes:\r\n- Fire damage.\r\n- ";
        let list = format!("{prefix}{}.", "é".repeat(length - prefix.len() - 1));
        let text = format!("{list}\nRent is due Friday.");
        let doc = build(&[&text]);
        let page = &doc.pages[0];
        assert_eq!(page.spans[0].bytes, 0..list.len());
        if length > 2000 {
            assert_eq!(page.spans[0].content, Content::Incomplete);
            assert_eq!(quotes(page), ["Rent is due Friday."]);
        } else {
            assert_eq!(quotes(page), [&list, "Rent is due Friday."]);
        }
    }
}

#[test]
fn governing_list_long_neutral_agreement_preserves_each_independent_clause() {
    let clauses = (1..=100)
        .map(|n| format!("{n}. The buyer must pay invoice {n} today."))
        .collect::<Vec<_>>();
    let body = clauses.join("\n");
    assert!(body.chars().count() > 2000);
    for intro in [
        "The parties agree as follows:",
        "THE PARTIES\nHEREBY AGREE AS FOLLOWS:",
    ] {
        let source = format!("{intro}\n{body}");
        let doc = build(&[&source]);
        assert_eq!(quotes(&doc.pages[0]), clauses, "{intro}");
    }
    for intro in [
        "The tenant shall not:",
        "Unless waived, the parties agree as follows:",
        "The parties do not agree as follows:",
    ] {
        let source = format!("{intro}\n{body}");
        let doc = build(&[&source]);
        let page = &doc.pages[0];
        assert!(quotes(page).is_empty(), "{intro}");
        assert_eq!(page.spans[0].content, Content::Incomplete);
        assert_eq!(page.spans[0].bytes, 0..source.len());
    }
}

#[test]
fn governing_list_marker_and_unfinished_item_cannot_close_a_unit() {
    for list in [
        "The tenant shall not:\n1.",
        "The tenant shall not:\n1. Smoke indoors.\n2.",
        "The tenant shall not:\n1. Smoke indoors.\n2. Sublet",
    ] {
        let doc = build(&[list]);
        assert!(quotes(&doc.pages[0]).is_empty(), "{list}");
        assert_eq!(doc.pages[0].spans[0].content, Content::Incomplete);
    }
}

#[test]
fn governing_list_plain_colons_and_new_sections_do_not_create_items() {
    for plain in [
        "Price: 2.50 per unit.",
        "Work begins at 10:30 tomorrow.",
        "The schedule reads: Work resumes tomorrow.",
    ] {
        let source = format!("{plain} Rent is due Friday.");
        assert_eq!(
            quotes(&build(&[&source]).pages[0]),
            [plain, "Rent is due Friday."]
        );
    }
    let list = "The policy excludes:\n- Water damage.";
    let clause = "ARTICLE IV. Payment is due Friday.";
    let source = format!("{list}\n{clause}");
    assert_eq!(quotes(&build(&[&source]).pages[0]), [list, clause]);
}

#[test]
fn governing_list_completed_continuation_ends_at_the_page_edge() {
    let doc = build(&[
        "The policy excludes:",
        "(a) Fire damage.",
        "(b) Water damage.",
        "Rent is due Friday.",
        "2. The seller pays.",
    ]);
    for page in &doc.pages[..3] {
        assert!(quotes(page).is_empty());
        assert_eq!(page.spans[0].content, Content::Incomplete);
    }
    assert_eq!(quotes(&doc.pages[3]), ["Rent is due Friday."]);
    assert_eq!(quotes(&doc.pages[4]), ["2. The seller pays."]);
}

#[test]
fn governing_list_marker_wrap_and_date_boundaries() {
    let pages = build(&[
        "The tenant shall not:\n1.",
        "Smoke indoors.\n2. Sublet the unit.\nRent is due Friday.",
    ]);
    let dated = "The policy excludes:\n1. Losses after June 3, 2024.";
    let wrapped = "The tenant shall not:\n1. Smoke indoors\n2. Sublet the unit.";
    let rent = "Rent is due Friday.";
    let date = build(&[&format!("{dated}\n{rent}")]);
    let lines = build(&[&format!("{wrapped}\n{rent}")]);
    assert_eq!(
        (
            quotes(&pages.pages[1]),
            quotes(&date.pages[0]),
            quotes(&lines.pages[0])
        ),
        (vec![rent], vec![dated, rent], vec![wrapped, rent])
    );
}

#[test]
fn governing_list_state_ends_before_later_independent_text() {
    let list = "The policy excludes:\n(a) Fire damage.";
    let clause = "2. The seller pays.";
    let next = "3. The buyer signs.";
    let rent = "Rent is due Friday.";
    let page = format!("(b) Water damage.\n{rent}\n{clause}");
    let doc = build(&[list, &page, next]);
    assert_eq!(quotes(&doc.pages[1]), [rent, clause]);
    assert_eq!(quotes(&doc.pages[2]), [next]);

    let doc = build(&[
        &format!("{list}\nThe buyer agrees to"),
        "provide notice. Rent is due Friday.",
    ]);
    assert_eq!(quotes(&doc.pages[0]), [list]);
    assert_eq!(quotes(&doc.pages[1]), [rent]);

    let long = format!("{list}\n(b) {}.", "x".repeat(2000));
    let doc = build(&[&long, rent]);
    assert!(quotes(&doc.pages[0]).is_empty());
    assert_eq!(quotes(&doc.pages[1]), [rent]);
}

#[test]
fn governing_list_preserves_inline_semicolons_and_following_dotted_sections() {
    let list = "The policy excludes: 1. Fire damage; 2. Water damage.";
    let section = "3.2 The seller pays.";
    let source = format!("{list}\n{section}");
    assert_eq!(quotes(&build(&[&source]).pages[0]), [list, section]);
}

#[test]
fn governing_list_neutral_inline_bullets_remain_independent_over_limit() {
    let first = format!("• buyer pays for {}.", "x".repeat(1200));
    let second = format!("• seller supplies {}.", "y".repeat(1200));
    let source = format!("The parties agree as follows: {first} {second}");
    let doc = build(&[&source]);
    assert_eq!(quotes(&doc.pages[0]), [first, second]);
}

#[test]
fn sequence_neutral_openings_keep_every_short_and_long_clause() {
    let mut failures = Vec::new();
    for intro in [
        "The parties agree as follows:",
        "NOW, THEREFORE, the parties agree as follows:",
        "The parties hereto agree as follows:",
        "Buyer and Seller agree as follows:",
        "The parties agree to the following terms:",
        "In consideration of the mutual promises, the parties agree as follows:",
        "The following terms apply:",
        "Terms and Conditions:",
        "TERMS:",
        "Terms —",
        "Payment Terms:",
        "General Terms:",
        "The buyer agrees as follows:",
        "Seller agrees to the following:",
        "The following terms and conditions apply:",
    ] {
        for count in [3, 60] {
            let clauses = (1..=count)
                .map(|n| format!("{n}. The buyer must pay invoice {n} today."))
                .collect::<Vec<_>>();
            let text = format!("{intro}\n{}", clauses.join("\n"));
            let doc = build(&[&text]);
            let actual = quotes(&doc.pages[0]);
            if actual != clauses {
                failures.push((intro, count, actual.len()));
            }
        }
    }
    let doc=build(&["Fees apply. The parties agree as follows:\n1. Buyer pays.\n2. Seller ships. Rent is due Friday."]);
    assert_eq!(
        (failures, quotes(&doc.pages[0])),
        (
            vec![],
            vec![
                "Fees apply.",
                "1. Buyer pays.",
                "2. Seller ships.",
                "Rent is due Friday."
            ]
        )
    );
}

#[test]
fn sequence_neutral_terms_do_not_carry_across_pages() {
    let mut failures = Vec::new();
    for intro in [
        "The parties agree as follows:",
        "NOW, THEREFORE, the parties agree as follows:",
        "Terms and Conditions:",
    ] {
        let source = format!("{intro}\n1. Buyer pays.\n2. Seller ships.");
        let doc = build(&[
            &source,
            "3. Fees apply.\n4. Taxes apply.",
            "5. Seller signs.\n6. Buyer accepts.",
        ]);
        for (p, expected) in [
            ["1. Buyer pays.", "2. Seller ships."],
            ["3. Fees apply.", "4. Taxes apply."],
            ["5. Seller signs.", "6. Buyer accepts."],
        ]
        .iter()
        .enumerate()
        {
            let actual = quotes(&doc.pages[p]);
            if actual != *expected {
                failures.push((intro, p + 1, actual.join(" | ")));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn sequence_governed_intervening_text_is_retained_through_the_next_item() {
    let mut failures = Vec::new();
    for list in [
        "The tenant shall not:\n1. Smoke indoors. Violations are fined.\n2. Sublet the unit.",
        "The warranty does not cover:\n- Paint damage. This includes scratches.\n- Water damage.",
        "The policy excludes:\n(a) Fire. This includes sparks. Ash counts too.\n(b) Water.",
    ] {
        let source = format!("{list}\nRent is due Friday.");
        let doc = build(&[&source]);
        let actual = quotes(&doc.pages[0]);
        if actual != [list, "Rent is due Friday."] {
            failures.push(actual.join(" | "));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn sequence_lead_in_before_a_marker_needs_no_colon() {
    let mut failures = Vec::new();
    for list in [
        "The tenant shall not\n1. Smoke indoors.\n2. Sublet the unit.",
        "The tenant shall not -\n(a) Smoke indoors.\n(b) Sublet the unit.",
        "The seller is not responsible for\n\n• Freight.\n• Taxes.",
    ] {
        let source = format!("{list}\nRent is due Friday.");
        let doc = build(&[&source]);
        let actual = quotes(&doc.pages[0]);
        if actual != [list, "Rent is due Friday."] {
            failures.push(actual.join(" | "));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn sequence_nested_exclusion_ends_before_the_parent_resumes() {
    let mut failures = Vec::new();
    for n in [5, 2001] {
        let inner = format!("1. The warranty excludes:\n(a) {}.", "x".repeat(n));
        let payment = "2. The buyer must pay.";
        let source = format!("The parties agree as follows:\n{inner}\n{payment}");
        let doc = build(&[&source]);
        let actual = quotes(&doc.pages[0]);
        let expected = if n > 2000 {
            vec![payment]
        } else {
            vec![inner.as_str(), payment]
        };
        if actual != expected {
            failures.push((n, actual.len(), actual.contains(&payment)));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn sequence_empty_label_does_not_swallow_the_next_page() {
    let payment = "2. Payment is due Friday.";
    assert_eq!(quotes(&build(&["Email:", payment]).pages[1]), [payment]);
    assert!(quotes(&build(&["The policy excludes:", payment]).pages[1]).is_empty());
}

#[test]
fn sequence_restart_and_new_styles_are_independent_on_either_page() {
    let list = "The tenant shall not:\n1. Smoke indoors.";
    let mut failures = Vec::new();
    for restart in [
        "1. Buyer pays.",
        "(a) Service begins.",
        "2) Rent is due.",
        "- Fees apply.",
        "ARTICLE IV. Taxes apply.",
    ] {
        let source = format!("{list}\n{restart}");
        let doc = build(&[&source]);
        let next = build(&[list, restart]);
        if quotes(&doc.pages[0]) != [list, restart] || quotes(&next.pages[1]) != [restart] {
            failures.push((
                restart,
                quotes(&doc.pages[0]).len(),
                quotes(&next.pages[1]).len(),
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn sequence_style_and_nested_ownership_survive_a_page_break() {
    let switched = build(&["The policy excludes:\n(i) Fire damage.", "(2) Buyer pays."]);
    let neutral = build(&[
        "The parties agree as follows:",
        "- Buyer pays.\n- Seller ships.",
    ]);
    let nested = build(&[
        "The tenant shall not:\n1. Make changes:",
        "(a) Change locks.\n2. Sublet the unit.\nRent is due Friday.",
    ]);
    assert_eq!(
        (
            quotes(&switched.pages[1]),
            quotes(&neutral.pages[1]),
            quotes(&nested.pages[1])
        ),
        (
            vec!["(2) Buyer pays."],
            vec!["- Buyer pays.", "- Seller ships."],
            vec!["Rent is due Friday."]
        )
    );
}

#[test]
fn sequence_negation_or_condition_blocks_the_neutral_exception() {
    let mut failures = Vec::new();
    for guard in [
        "No",
        "Not",
        "Never",
        "Cannot",
        "Except",
        "Excluding",
        "Exclude",
        "Excludes",
        "Excluded",
        "Exclusion",
        "Exclusions",
        "Restriction",
        "Restrictions",
        "Prohibited",
        "Limitations",
        "Unless",
        "If",
        "Provided",
        "Conditional",
        "Without",
        "Only",
        "Subject to",
        "Don't",
        "Don’t",
    ] {
        let list = format!(
            "{guard} these provisions, the parties agree as follows:\n1. Buyer pays.\n2. Seller ships."
        );
        let doc = build(&[&list]);
        let page = &doc.pages[0];
        let detached = matches!(guard, "Except" | "Unless" | "Provided" | "Subject to");
        let expected = if detached {
            Content::Incomplete
        } else {
            Content::Exact(list.clone())
        };
        if page.spans[0].bytes != (0..list.len()) || page.spans[0].content != expected {
            failures.push(guard);
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn sequence_same_ordinal_rules_within_and_between_ranges() {
    for (initial, next, continues) in [
        ("(a)", "(b)", true),
        ("(a)", "(B)", false),
        ("(i)", "(II)", false),
        ("(a)", "(e)", true),
        ("(e)", "(a)", false),
        ("(h)", "(i)", true),
        ("(i)", "(j)", true),
        ("1.", "3.", true),
        ("3.", "2.", false),
        ("(a)", "(ii)", false),
        ("(ii)", "(a)", false),
        ("(i)", "(ii)", true),
        ("(I)", "(II)", true),
        ("(X)", "(XI)", true),
        ("(1)", "(a)", false),
        ("(v)", "(vii)", true),
        ("(x)", "(ix)", false),
        ("3.1.", "3.2.", true),
        ("3.1.", "4.2.", false),
        ("2.", "3)", false),
        ("-", "-", true),
        ("-", "*", false),
        ("•", "3.", false),
        ("(1)", "2)", false),
    ] {
        let first = format!("The seller is not responsible for:\n{initial} Delivery delays.");
        let second = format!("{next} Freight charges.");
        let whole = format!("{first}\n{second}");
        let merged = build(&[&whole]);
        let pages = build(&[&first, &second]);
        if continues {
            assert_eq!(quotes(&merged.pages[0]), [whole.as_str()], "{whole}");
            assert!(quotes(&pages.pages[1]).is_empty(), "{whole}");
        } else {
            assert_eq!(quotes(&merged.pages[0]), [&first, &second], "{whole}");
            assert_eq!(quotes(&pages.pages[1]), [second.as_str()], "{whole}");
        }
    }
}

#[test]
fn sequence_named_section_and_heading_are_boundaries() {
    let start = "The tenant shall not:\n1. Smoke indoors.";
    let clause = "ARTICLE IV. Service begins tomorrow.";
    let next = "2. Seller ships.";
    let source = format!("{start}\n{clause}\n{next}");
    assert_eq!(quotes(&build(&[&source]).pages[0]), [start, clause, next]);
    let independent = "1. Buyer pays.\n2. Seller ships.";
    let title = format!("Repair Schedule\n{independent}");
    assert_eq!(quotes(&build(&[&title]).pages[0]), ["1. Buyer pays.", next]);
}

#[test]
fn sequence_grandchildren_end_when_the_parent_resumes() {
    let list="The tenant shall not:\n1. Make changes:\n(a) Attach fixtures:\n(i) Light switches.\n(b) Repaint walls.\n2. Sublet the unit.";
    let other = "(c) Tenant pays.";
    let text = format!("{list}\n{other}");
    assert_eq!(quotes(&build(&[&text]).pages[0]), [list, other]);
    let doc = build(&[
        "The tenant shall not:\n1. Make changes:\n(a) Change locks.",
        "(b) Repaint walls.\n2. Sublet the unit.\nRent is due Friday.",
    ]);
    assert_eq!(quotes(&doc.pages[1]), ["Rent is due Friday."]);
}

#[test]
fn sequence_wrapped_marker_takes_only_its_own_body() {
    let wrapped = "The tenant shall not:\n1.\n\nSmoke indoors.";
    let rent = "Rent is due Friday.";
    let text = format!("{wrapped}\n{rent}");
    assert_eq!(quotes(&build(&[&text]).pages[0]), [wrapped, rent]);
    let new_section = "ARTICLE IV. Service begins tomorrow.";
    let doc = build(&["The tenant shall not:\n1.", new_section]);
    assert_eq!(quotes(&doc.pages[1]), [new_section]);

    let fresh = "(a) The buyer pays.";
    let first = "The tenant shall not:\n1.";
    let text = format!("{first}\n{fresh}");
    assert_eq!(quotes(&build(&[&text]).pages[0]), [fresh]);
    let page = format!("2.\n{fresh}");
    let doc = build(&["The tenant shall not:\n1. Smoke indoors.", &page]);
    assert_eq!(quotes(&doc.pages[1]), [fresh]);
}

#[test]
fn sequence_bare_marker_is_not_an_introduction_and_decimal_is_not_a_bullet() {
    let title = "1.\n\nDelivery Terms.";
    let text = format!("{title} Service begins tomorrow. Fees apply.");
    assert_eq!(
        quotes(&build(&[&text]).pages[0]),
        [&format!("{title} Service begins tomorrow."), "Fees apply."]
    );
    let list = "The tenant shall not:\n* Smoke indoors.";
    let section = "3.2 The buyer pays.";
    let source = format!("{list}\n{section}");
    assert_eq!(quotes(&build(&[&source]).pages[0]), [list, section]);
}

#[test]
fn sequence_unfinished_form_cannot_reach_through_an_independent_sentence() {
    let form = "Payment: $10\nUnless the seller agrees";
    let text = format!("{form}\n\nWork continues.\n1. The buyer pays.");
    let catalog = build(&[&text]);
    assert_eq!(
        quotes(&catalog.pages[0]),
        ["Work continues.", "1. The buyer pays."]
    );
    assert_eq!(catalog.pages[0].spans[0].content, Content::Incomplete);
}

#[test]
fn second_pass_skipped_ordinal_keeps_its_introduction() {
    let first = "The seller is not responsible for:\n(a) Freight charges.\n(b) Sales taxes.";
    let last = "(d) Storage fees.";
    let source = format!("{first}\n{last}");
    let doc = build(&[&source]);
    let split = build(&[first, last]);
    assert_eq!(
        (quotes(&doc.pages[0]), quotes(&split.pages[1])),
        (vec![source.as_str()], vec![])
    );
}

#[test]
fn second_pass_exclusion_heading_governs_its_items() {
    let items = "- Paint damage.\n- Water damage.";
    let mut failures = Vec::new();
    for title in [
        "Warranty Exclusions",
        "EXCLUSIONS",
        "Excluded Work",
        "Exclusion",
        "Restriction",
        "Restrictions",
        "Prohibited",
        "Limitations",
        "EXCLUSIONS:",
    ] {
        let source = format!("{title}\n{items}");
        let doc = build(&[&source]);
        let split = build(&[title, items]);
        let numbered = build(&[title, "1. Paint damage.\n2. Water damage."]);
        if !quotes(&numbered.pages[1]).is_empty()
            || quotes(&doc.pages[0]) != [source.as_str()]
            || !quotes(&split.pages[1]).is_empty()
        {
            failures.push(title);
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn second_pass_unfinished_child_releases_enclosing_payment() {
    let payment = "2. The buyer must pay.";
    let mut failures = Vec::new();
    for damage in ["Fire damage".to_owned(), "x".repeat(2001)] {
        for ending in [";", ""] {
            let first = format!(
                "The parties agree as follows:\n1. The warranty excludes:\n(a) {damage}{ending}"
            );
            let source = format!("{first}\n{payment}");
            let doc = build(&[&source]);
            let split = build(&[&first, payment]);
            if quotes(&doc.pages[0]) != [payment] || quotes(&split.pages[1]) != [payment] {
                failures.push((
                    damage.len(),
                    ending,
                    quotes(&doc.pages[0]).contains(&payment),
                    quotes(&split.pages[1]).contains(&payment),
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn second_pass_empty_label_releases_each_clause() {
    let mut failures = Vec::new();
    for filler in [String::new(), "x".repeat(1050)] {
        let payment = format!("2. Payment is due Friday{filler}.");
        let signature = format!("3. The seller signs{filler}.");
        let source = format!("Email:\n{payment}\n{signature}");
        let doc = build(&[&source]);
        if quotes(&doc.pages[0]) != [payment.as_str(), signature.as_str()] {
            failures.push((filler.len(), quotes(&doc.pages[0]).len()));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn unfinished_item_needs_a_new_style_and_a_first_ordinal_to_nest() {
    for (first, next, nests) in [
        (
            "1. The warranty excludes:\n(a) Fire;",
            "1. New section applies.",
            false,
        ),
        ("1. The warranty excludes:", "(d) Payment is due.", false),
        (
            "The warranty excludes:\n(a) Fire;",
            "2. Payment is due.",
            false,
        ),
        (
            "The warranty excludes:\n(a) Fire;",
            "(a) Fees apply.",
            false,
        ),
        (
            "The warranty excludes:\n(b) Fire;",
            "(a) Fees apply.",
            false,
        ),
        (
            "The warranty excludes:\n2. Fire;",
            "(iii) Fees apply.",
            false,
        ),
        (
            "The warranty excludes:\n(i) Fire;",
            "(i) Fees apply.",
            false,
        ),
        ("The warranty excludes:\n(a) Fire;", "(1) Damage.", true),
        ("The warranty excludes:\n(a) Fire;", "- Damage.", true),
        ("The warranty excludes:\n1. Fire;", "(a) Damage.", true),
        ("The warranty excludes:\n1. Fire;", "(1) Damage.", true),
        ("The warranty excludes:\n1. Fire;", "(A) Damage.", true),
        ("The warranty excludes:\n1. Fire;", "(i) Damage.", true),
        ("The warranty excludes:\n1. Fire;", "(I) Damage.", true),
    ] {
        let source = format!("{first}\n{next}");
        let same = build(&[&source]);
        let split = build(&[first, next]);
        if nests {
            assert_eq!(quotes(&same.pages[0]), [source.as_str()]);
            assert!(quotes(&split.pages[1]).is_empty());
        } else {
            assert_eq!(quotes(&same.pages[0]), [next], "{source}");
            assert_eq!(quotes(&split.pages[1]), [next], "{source}");
        }
    }
}

#[test]
fn complete_continuation_cannot_start_a_child_list() {
    let doc = build(&[
        "The policy excludes:\n1. Paint damage.",
        "2. Water damage.\n(a) Buyer must pay.",
    ]);
    assert_eq!(quotes(&doc.pages[1]), ["(a) Buyer must pay."]);
}

#[test]
fn nested_ordinal_first_roman_item_keeps_its_lettered_introduction() {
    let intro = "(c) The warranty excludes:";
    let damage = "(i) Fire damage.";
    let whole = format!("{intro}\n{damage}");
    let same = build(&[&whole]);
    let split = build(&[intro, damage]);
    assert_eq!(
        (quotes(&same.pages[0]), quotes(&split.pages[1])),
        (vec![whole.as_str()], vec![])
    );
}

#[test]
fn nested_ordinal_children_stay_governed_until_the_parent_returns() {
    let romans = ["(i)", "(ii)", "(iii)", "(iv)", "(v)", "(vi)"];
    let letters = ["(a)", "(b)", "(c)"];
    let mut failures = Vec::new();
    for (parent, children, next) in [
        ("(a)", &romans[..], "(b)"),
        ("(b)", &romans, "(c)"),
        ("(c)", &romans, "(d)"),
        ("(d)", &romans, "(e)"),
        ("(h)", &romans, "(i)"),
        ("(l)", &romans, "(m)"),
        ("3.", &romans, "4."),
        ("(i)", &letters, "(ii)"),
        ("(v)", &letters, "(vi)"),
    ] {
        let intro = format!("{parent} The warranty excludes:");
        let items = children
            .iter()
            .map(|n| format!("{n} Fire damage."))
            .collect::<Vec<_>>();
        let payment = format!("{next} The buyer must pay.");
        let list = format!("{intro}\n{}", items.join("\n"));
        let whole = format!("{list}\n{payment}");
        let doc = build(&[&whole]);
        let first = format!("{intro}\n{}", items[..2].join("\n"));
        let rest = format!("{}\n{payment}", items[2..].join("\n"));
        let split = build(&[&first, &rest]);
        for (part, page, expected) in [
            (
                "whole",
                &doc.pages[0],
                vec![list.as_str(), payment.as_str()],
            ),
            ("first", &split.pages[0], vec![first.as_str()]),
            ("rest", &split.pages[1], vec![payment.as_str()]),
        ] {
            let observed = quotes(page);
            if observed != expected {
                let starts = observed
                    .iter()
                    .map(|s| s.split_whitespace().next().unwrap().to_owned())
                    .collect::<Vec<_>>();
                failures.push((parent, part, starts, observed.contains(&payment.as_str())));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

#[test]
fn nested_ordinal_exact_beats_gap_then_inner_level_wins_ties() {
    // (v) can be Roman five or the letter after (u).
    for (parent, previous, stays_inside) in [
        ("(u)", "(iv)", true),
        ("(a)", "(iv)", true),
        ("(u)", "(ii)", false),
        ("(a)", "(ii)", true),
    ] {
        let first =
            format!("{parent} The warranty excludes:\n(i) Fire damage.\n{previous} Water damage.");
        let next = "(v) Storage costs.";
        let text = format!("{first}\n{next}");
        let whole = build(&[&text]);
        let split = build(&[&first, next]);
        if stays_inside {
            assert_eq!(quotes(&whole.pages[0]), [text.as_str()], "{text}");
            assert!(quotes(&split.pages[1]).is_empty(), "{text}");
        } else {
            assert_eq!(quotes(&whole.pages[0]), [first.as_str(), next], "{text}");
            assert_eq!(quotes(&split.pages[1]), [next], "{text}");
        }
    }
}

#[test]
fn nested_ordinal_settled_kinds_survive_ambiguous_siblings() {
    for (prior, other) in [
        ("(a) Smoke.\n(i) Paint.", "(ii) Rent is due."),
        ("(i) Smoke.\n(j) Paint.\n(v) Fire.", "(vi) Rent is due."),
        ("(i) Smoke.\n(ii) Paint.\n(v) Fire.", "(w) Rent is due."),
        ("(i) Smoke.\n(v) Paint.\n(vi) Fire.", "(w) Rent is due."),
        ("(i) Smoke.\n(v) Paint.\n(w) Fire.", "(vi) Rent is due."),
        ("(x) Smoke.\n(xi) Paint.", "(y) Rent is due."),
        ("(V) Smoke.\n(VII) Paint.", "(x) Rent is due."),
    ] {
        let first = format!("The policy excludes:\n{prior}");
        let text = format!("{first}\n{other}");
        let doc = build(&[&text]);
        assert_eq!(quotes(&doc.pages[0]), [first.as_str(), other], "{text}");
    }
}

#[test]
fn nested_ordinal_completed_unmarked_continuation_ends_the_list() {
    let doc = build(&["The warranty excludes:", "Fire damage.\n1. Payment is due."]);
    assert_eq!(quotes(&doc.pages[1]), ["1. Payment is due."]);
}

fn check_matching_parent_and_roman_child(first: &str, second: &str) {
    let start = format!("{first} The warranty excludes:\n{first} Fire damage.");
    let end = format!("{second} Flood damage.");
    let whole = format!("{start}\n{end}");
    let same = build(&[&whole]);
    let split = build(&[&start, &end]);
    assert_eq!(
        (
            quotes(&same.pages[0]),
            quotes(&split.pages[0]),
            quotes(&split.pages[1]),
        ),
        (vec![whole.as_str()], vec![start.as_str()], vec![]),
    );
}

#[test]
fn matching_parent_and_roman_child_lowercase() {
    check_matching_parent_and_roman_child("(i)", "(ii)");
}

#[test]
fn matching_parent_and_roman_child_uppercase() {
    check_matching_parent_and_roman_child("(I)", "(II)");
}

#[test]
fn open_lettered_item_can_start_a_roman_sublist() {
    let first = "The warranty excludes:\n(c) Damage from:\n(i) Fire.";
    let rest = "(ii) Flood.\n(d) Improper storage.";
    let whole = format!("{first}\n{rest}");
    let same = build(&[&whole]);
    let split = build(&[first, rest]);
    assert_eq!(quotes(&same.pages[0]), [whole.as_str()]);
    assert_eq!(quotes(&split.pages[0]), [first]);
    assert!(quotes(&split.pages[1]).is_empty());
}

mod rows;
pub(super) mod unreadable;

mod boundaries;
