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

fn block_pair(first: &str, second: &str) -> (NormalizedDocument, ChunkedDocument) {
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
