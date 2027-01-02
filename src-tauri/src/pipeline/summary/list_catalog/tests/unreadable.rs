use super::*;
use crate::pipeline::{
    chunk::DeterministicDocumentChunker,
    contracts::{
        DocumentChunker, DocumentNormalizer, ParsedDocument, ParsedPage, SourceType,
        StructureInterpreter,
    },
    normalize::CanonicalNormalizer,
    structure::DeterministicStructureInterpreter,
};

pub(in crate::pipeline::summary::list_catalog) fn from_pages(
    texts: &[&str],
) -> (NormalizedDocument, ChunkedDocument) {
    let parsed = parsed_pages(texts);
    let doc = CanonicalNormalizer::new().normalize(&parsed).unwrap();
    let structure = DeterministicStructureInterpreter::new()
        .interpret(&doc)
        .unwrap();
    let chunks = DeterministicDocumentChunker::new()
        .chunk(&doc, &structure)
        .unwrap();
    (doc, chunks)
}

pub(in crate::pipeline::summary::list_catalog) fn parsed_pages(texts: &[&str]) -> ParsedDocument {
    ParsedDocument {
        document_id: "public-estimate".into(),
        parser_id: "fixture".into(),
        parser_version: "1".into(),
        source_type: SourceType::NativeText,
        pages: texts
            .iter()
            .enumerate()
            .map(|(i, text)| ParsedPage {
                page_number: i as u32 + 1,
                text: text.to_string(),
                requires_visual_processing: text.trim().is_empty(),
                warnings: if text.trim().is_empty() {
                    vec![PipelineWarning {
                        code: "NO_NATIVE_TEXT".into(),
                        message: "No native text.".into(),
                        stage: Some(PipelineStage::Parse),
                    }]
                } else {
                    vec![]
                },
            })
            .collect(),
        warnings: vec![],
    }
}

#[test]
fn catalog_preserves_unreadable_reason() {
    let (doc, chunks) = from_pages(&["Payment Terms Net 30", "", "The buyer shall pay."]);
    let catalog = CatalogV2::build(&doc, &chunks).unwrap();
    let page = &catalog.pages[1];
    assert_eq!(page.number, 2);
    assert_eq!(
        serde_json::to_value(page).unwrap()["reason"],
        "NoReadableText"
    );
    assert!(page.spans.is_empty());
    assert!(!page.furniture_only);
    assert!(!page.heading_eligible);
    assert_eq!(page.eligibility_loss, None);
    catalog.validate(&doc, &chunks).unwrap();
}

#[test]
fn reject_missing_routing() {
    for flag in [false, true] {
        let (mut doc, chunks) = from_pages(&["Payment Terms Net 30", ""]);
        if flag {
            doc.pages[1].warnings.clear();
        } else {
            doc.pages[1].requires_visual_processing = false;
        }
        let expected = DeterministicStructureInterpreter::new()
            .interpret(&doc)
            .unwrap_err();
        assert_eq!(CatalogV2::build(&doc, &chunks).unwrap_err(), expected);
    }
}

#[test]
fn all_unreadable_retains_warning() {
    let (doc, chunks) = from_pages(&["", "  "]);
    let failure = CatalogV2::build(&doc, &chunks).unwrap_err();
    assert_eq!(failure.code, "NO_NATIVE_TEXT_FOR_SUMMARY");
    assert!(
        failure.message.ends_with("No readable text (pp. 1, 2)."),
        "{failure:?}"
    );
}

#[test]
fn no_text_never_supplies_a_candidate_or_coverage() {
    let (doc, chunks) = from_pages(&["", "Payment Terms Net 30", "", "The buyer shall pay.", ""]);
    let catalog = CatalogV2::build(&doc, &chunks).unwrap();
    let evidence = catalog.evidence(&doc, &chunks).unwrap();
    assert_eq!(
        catalog.pages.iter().map(|p| p.number).collect::<Vec<_>>(),
        [1, 2, 3, 4, 5]
    );
    let pages = evidence
        .candidates()
        .map(|(page, _, _)| page)
        .collect::<Vec<_>>();
    assert_eq!(pages, [2, 4]);
    let native = native_text_pages(&doc);
    assert_eq!(native, HashSet::from([2, 4]));
    assert!(delivery_page_coverage_satisfied(&native, &[], &doc));
    assert!(!delivery_page_coverage_satisfied(
        &HashSet::from([2, 3, 4]),
        &[],
        &doc
    ));
    assert_eq!(
        evidence.technical_line().as_deref(),
        Some("No readable text (pp. 1, 3, 5).")
    );
    assert_ne!(
        catalog.page_identity(0).unwrap(),
        catalog.page_identity(2).unwrap()
    );
}

#[test]
fn a_visual_marker_cannot_erase_text_or_invent_a_loss() {
    let (mut doc, chunks) = from_pages(&["The buyer shall pay.", "", "Payment Terms Net 30"]);
    doc.pages[0].requires_visual_processing = true;
    doc.pages[0].warnings = doc.pages[1].warnings.clone();
    let catalog = CatalogV2::build(&doc, &chunks).unwrap();
    let evidence = catalog.evidence(&doc, &chunks).unwrap();
    assert_eq!(quotes(&catalog.pages[0]), ["The buyer shall pay."]);
    assert_eq!(
        evidence.candidates().map(|(n, _, _)| n).collect::<Vec<_>>(),
        [1, 3]
    );
    assert_eq!(
        evidence.technical_line().as_deref(),
        Some("No readable text (p. 2).")
    );
    evidence
        .verify_line(Some("No readable text (p. 2)."))
        .unwrap();
    for line in [
        None,
        Some(""),
        Some("No readable text (p. 1)."),
        Some("No readable text (pp. 2, 2)."),
        Some("Some text could not be assessed (p. 2)."),
    ] {
        assert_eq!(
            evidence.verify_line(line).unwrap_err().code,
            "INVALID_LIST_DISCLOSURE"
        );
    }
}

#[test]
fn disclosure_separates_unreadable_incomplete_and_oversize() {
    let long = format!("{}.", "a".repeat(MAX_CLAIM_CHARACTERS));
    let (doc, chunks) = from_pages(&["", "Payment Terms", "", &long, "The buyer shall pay."]);
    let catalog = CatalogV2::build(&doc, &chunks).unwrap();
    assert_eq!(catalog.pages[1].spans[0].content, Content::Incomplete);
    assert_eq!(catalog.pages[3].spans[0].content, Content::Oversize);
    let evidence = catalog.evidence(&doc, &chunks).unwrap();
    assert_eq!(
        evidence.candidates().map(|(n, _, _)| n).collect::<Vec<_>>(),
        [5]
    );
    let line = "No readable text (pp. 1, 3). Some text could not be assessed (pp. 2, 4).";
    assert_eq!(evidence.technical_line().as_deref(), Some(line));
    evidence.verify_line(Some(line)).unwrap();
    assert!(evidence
        .verify_line(Some("Some text could not be assessed (pp. 2, 4)."))
        .is_err());
    let (doc, chunks) = from_pages(&["Payment Terms"]);
    let catalog = CatalogV2::build(&doc, &chunks).unwrap();
    assert_eq!(
        catalog
            .evidence(&doc, &chunks)
            .unwrap()
            .technical_line()
            .as_deref(),
        Some("Some text could not be assessed (p. 1).")
    );
}

#[test]
fn furniture_and_ineligible_pages_never_become_unreadable() {
    let (doc, chunks) = from_pages(&[
        "DRAFT",
        "DRAFT",
        "03/10/03  A-4",
        "....a",
        "The buyer shall pay.",
    ]);
    let catalog = CatalogV2::build(&doc, &chunks).unwrap();
    assert!(catalog.pages[0].furniture_only);
    assert_eq!(
        catalog.pages[2].eligibility_loss,
        Some(eligibility::Omission::DatePageStamp)
    );
    assert_eq!(
        catalog.pages[3].eligibility_loss,
        Some(eligibility::Omission::ScanNoise)
    );
    let evidence = catalog.evidence(&doc, &chunks).unwrap();
    assert_eq!(
        evidence.candidates().map(|(n, _, _)| n).collect::<Vec<_>>(),
        [5]
    );
    assert_eq!(evidence.technical_line(), None);
    evidence.verify_line(None).unwrap();
    assert!(evidence
        .verify_line(Some("No readable text (p. 1)."))
        .is_err());
    assert_eq!(native_text_pages(&doc).len(), 5);
}

#[test]
fn reconstruction_rejects_removed_or_forged_page_evidence() {
    let (doc, chunks) = from_pages(&["Payment Terms Net 30", "", "The buyer shall pay."]);
    let fresh = || CatalogV2::build(&doc, &chunks).unwrap();
    let mut altered = fresh();
    let id = altered.page_identity(1).unwrap();
    altered.pages[1].availability = Availability::Readable;
    assert_ne!(id, altered.page_identity(1).unwrap());
    assert!(altered.evidence(&doc, &chunks).is_err());
    let mut removed = fresh();
    removed.pages.remove(1);
    assert!(removed.evidence(&doc, &chunks).is_err());
    let mut tampered = fresh();
    tampered.pages[0].availability = Availability::NoReadableText;
    assert!(tampered.evidence(&doc, &chunks).is_err());
    let mut swapped = fresh();
    swapped.pages.swap(1, 2);
    assert!(swapped.evidence(&doc, &chunks).is_err());
    let mut fabricated = fresh();
    let span = fabricated.pages[0].spans.remove(0);
    fabricated.pages[1].spans.push(span);
    assert!(fabricated.evidence(&doc, &chunks).is_err());
}

#[test]
fn legacy_page_bytes_and_all_blank_error_are_unchanged() {
    let (doc, chunks) = from_pages(&["The buyer shall pay.", ""]);
    let old = CatalogV1::build(&doc, &chunks).unwrap();
    let new = CatalogV2::build(&doc, &chunks).unwrap();
    assert_eq!(
        serde_json::to_string(&old.pages[1]).unwrap(),
        r#"{"number":2,"eligibility_loss":null,"furniture_only":false,"heading_eligible":false,"spans":[]}"#
    );
    assert_eq!(
        serde_json::to_vec(&old.pages[0]).unwrap(),
        serde_json::to_vec(&new.pages[0]).unwrap()
    );
    let (doc, chunks) = from_pages(&[""]);
    assert_eq!(
        CatalogV1::build(&doc, &chunks).unwrap_err(),
        validate_chunked_document(&chunks).unwrap_err()
    );
    let failure = CatalogV2::build(&doc, &chunks).unwrap_err();
    assert!(failure.message.ends_with("No readable text (p. 1)."));
}

#[test]
fn known_evidence_needs_a_readable_alternative_not_a_successful_selection() {
    use super::super::unreadable::Requirement::*;
    use std::collections::BTreeSet;

    let long = format!("{}.", "a".repeat(MAX_CLAIM_CHARACTERS));
    let (doc, chunks) = from_pages(&[
        "",
        "Payment Terms",
        &long,
        "DRAFT",
        "DRAFT",
        "03/10/03  A-4",
        "....a",
        "The buyer shall pay.",
        "",
        "",
    ]);
    let catalog = CatalogV2::build(&doc, &chunks).unwrap();
    let evidence = catalog.evidence(&doc, &chunks).unwrap();
    assert_eq!(evidence.requirement(&BTreeSet::new()).unwrap(), Unknown);
    let only = BTreeSet::from([10, 1, 10]);
    assert_eq!(
        evidence.requirement(&only).unwrap(),
        TechnicallyUnavailable(only)
    );
    for readable in 2..=8 {
        for known in [
            BTreeSet::from([readable]),
            BTreeSet::from([1, readable, 10]),
        ] {
            assert_eq!(evidence.requirement(&known).unwrap(), Required);
        }
    }
    for bad in [0, 11, u32::MAX] {
        assert_eq!(
            evidence
                .requirement(&BTreeSet::from([8, bad]))
                .unwrap_err()
                .code,
            "INVALID_LIST_EVIDENCE_PAGE"
        );
    }
    assert_eq!(
        evidence.technical_line().as_deref(),
        Some("No readable text (pp. 1, 9, 10). Some text could not be assessed (pp. 2, 3).")
    );
}

#[test]
fn candidate_positions_retain_gaps_and_original_span_indices() {
    let (doc, chunks) = from_pages(&[
        "",
        "DRAFT\nThe buyer shall pay.",
        "DRAFT\nThe seller must ship.",
    ]);
    let catalog = CatalogV2::build(&doc, &chunks).unwrap();
    let evidence = catalog.evidence(&doc, &chunks).unwrap();
    assert_eq!(catalog.pages[1].spans[0].content, Content::Furniture);
    assert_eq!(
        evidence
            .candidates()
            .map(|(n, i, _)| (n, i))
            .collect::<Vec<_>>(),
        [(2, 1), (3, 1)]
    );
}

#[test]
fn keep_invalid_routing_distinct_from_invalid_chunk_evidence() {
    let (mut doc, mut chunks) = from_pages(&["Payment Terms Net 30", ""]);
    doc.pages[1].warnings[0].code.push_str("_OTHER");
    assert_eq!(
        CatalogV2::build(&doc, &chunks).unwrap_err().code,
        "INVALID_NORMALIZED_DOCUMENT"
    );
    // Historical catalogs predate this routing check.
    assert!(CatalogV1::build(&doc, &chunks).is_ok());
    doc.pages[1].warnings[0].code = "NO_NATIVE_TEXT".into();
    chunks.document_id.push_str("-other");
    let failure = CatalogV2::build(&doc, &chunks).unwrap_err();
    assert_eq!(failure.code, "INVALID_NORMALIZED_CHUNK_BOUNDARY");
    assert!(failure.message.ends_with("\nNo readable text (p. 2)."));
    let (mut doc, chunks) = from_pages(&[""]);
    doc.pages[0].warnings.clear();
    assert_eq!(
        CatalogV2::build(&doc, &chunks).unwrap_err().code,
        "INVALID_NORMALIZED_DOCUMENT"
    );
}
