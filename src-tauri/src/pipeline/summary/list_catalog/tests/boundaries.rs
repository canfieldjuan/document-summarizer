use super::{unreadable::from_pages, *};

const FIRST: &str = "Payment Terms Net 30";
const LAST: &str = "Seller North River Ltd";
const PRICE: &str = "Total Price $1,680.00";

fn catalog(inputs: &[&str]) -> CatalogV2 {
    let (doc, chunks) =
        materiality_fixture(&inputs.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    let result = CatalogV2::build(&doc, &chunks).unwrap();
    result.validate(&doc, &chunks).unwrap();
    result
}

#[test]
fn printed_occurrences() {
    let mut missing = Vec::new();
    for row in [
        "Monthly Rent $2,500 per month",
        "Retainage 5%",
        "Price $12,500.00 USD",
        "Start Date January 1st, 2027",
        "Term one (1) year",
        "Owner’s Deposit $500",
        "Sub-Contract Price $500",
        "Not-To-Exceed Price $500",
        "Interest Rate 1.5% per month",
    ] {
        let text = [FIRST, row, row, LAST].join("\n\n");
        let cat = catalog(&[&text]);
        let page = &cat.pages[0];
        if quotes(page) != [FIRST, row, row, LAST] {
            missing.push((
                row,
                quotes(page)
                    .into_iter()
                    .map(str::to_owned)
                    .collect::<Vec<_>>(),
            ));
            continue;
        }
        let mut start = 0;
        for (span, value) in page.spans.iter().zip([FIRST, row, row, LAST]) {
            assert_eq!(span.bytes, start..start + value.len());
            assert_eq!(&text[span.bytes.clone()], value);
            start = span.bytes.end + 2;
        }
    }
    assert!(missing.is_empty(), "{missing:?}");
}

#[test]
fn neighbors_of_unlabelled_date() {
    let mid = "January 1st, 2027";
    let text = [FIRST, mid, LAST].join("\n\n");
    let c = catalog(&[&text]);
    let page = &c.pages[0];
    assert_eq!(quotes(page), [FIRST, LAST]);
    assert_eq!(page.spans[0].bytes, 0..FIRST.len());
    assert_eq!(page.spans[1].content, Content::Incomplete);
    assert_eq!(page.spans[2].bytes, text.len() - LAST.len()..text.len());
}

#[test]
fn ordinary_statement_after_price() {
    let statement = "The buyer agrees to pay each invoice promptly.";
    let text = format!("{PRICE}\n{statement}");
    assert_eq!(quotes(&catalog(&[&text]).pages[0]), [PRICE, statement]);
    let (doc, chunks) = block_pair(PRICE, statement);
    let split = CatalogV2::build(&doc, &chunks).unwrap();
    assert_eq!(quotes(&split.pages[0]), [PRICE, statement]);
    let c = catalog(&[PRICE, statement]);
    assert_eq!(quotes(&c.pages[0]), [PRICE]);
    assert_eq!(quotes(&c.pages[1]), [statement]);
}

fn missing_intro(opening: &str) {
    let (doc, chunks) = from_pages(&["", opening]);
    let c = CatalogV2::build(&doc, &chunks).unwrap();
    let page = &c.pages[1];
    assert_eq!(page.spans[0].content, Content::Incomplete);
    assert_eq!(page.spans[0].bytes, 0..opening.len());
    assert_eq!(c.pages[0].availability, Availability::NoReadableText);
    let evidence = c.evidence(&doc, &chunks).unwrap();
    assert_eq!(evidence.candidates().count(), 0);
    assert_eq!(
        evidence.technical_line().as_deref(),
        Some("No readable text (p. 1). Some text could not be assessed (p. 2).")
    );
}
#[test]
fn missing_conjunction_context() {
    missing_intro("and deliver goods on Friday.");
}
#[test]
fn missing_item_context() {
    missing_intro("(b) Deliver goods on Friday.");
}

#[test]
fn terminal_company() {
    for tail in [
        "The guarantor is River Ltd.",
        "The guarantor is North River Ltd.",
    ] {
        let c = catalog(&["The seller ships.", tail]);
        assert_eq!(quotes(&c.pages[1]), [tail]);
        assert_eq!(c.pages[1].spans[0].bytes, 0..tail.len());
        assert_eq!(
            build(&[tail]).pages[0].spans[0].content,
            Content::Incomplete
        );
    }
}

#[test]
fn malformed_fields_stay_unquoted() {
    let bad = [
        "Retainage",
        "Not-To-Exceed Price",
        "Owner’s Deposit",
        "Start Date February 29th, 2027",
        "Start Date April 31st, 2027",
        "Start Date January 11st, 2027",
        "Start Date 1th January 2027",
        "Start Date January 21st, 2027 if approved",
        "Term two (1) years",
        "Term twenty one (20) days",
        "Notice one (1.0) day",
        "Term three (3 months",
        "Term three 3) months",
        "Term 1.5 (1.5) years",
        "Term twelve, (12) days",
        "Term one (1) or more years",
        "Term One Hundred (100) and",
        "Charge 20% USD",
        "Price $500 EUR",
        "Fee €200 USD",
        "Fee $2,300.500 USD",
        "Fee 1,2,3 USD",
        "Fee #25",
        "Fee7 $25",
        "Rent $10 each month",
        "Rent $10 per suite",
        "Term one (1) installment",
        "Price USD 500 GBP",
        "Price $200 $201",
        "Price $1,200,00 USD",
        "Fee 2.5.%",
        "Fee 5,%",
        "Fee 5, %",
        "Fee bad %",
        "Fee 10%%",
        "Price 500 per hour",
        "Monthly Rent $2,500 per",
        "Rent $500 per month except",
        "Rent $12, per week",
        "Fee $500 plus tax",
        "Owner’s- Deposit $500",
        "Sub--Contract Price $50",
        "Owner’’s Deposit $50",
        "Owner'-s Deposit $50",
        "Owner ’s Deposit $50",
        "Subject-To Approval $100",
        "Only-If Paid $100",
        "If-Approved Fee $100",
        "When-Approved Price $500",
        "Fee If Approved $100",
        "Rate Subject-To Approval 10%",
        "After Delivery $100",
    ];
    let got = bad
        .iter()
        .copied()
        .filter(|text| !quotes(&catalog(&[text]).pages[0]).is_empty())
        .collect::<Vec<_>>();
    assert!(got.is_empty(), "erroneously quoted {got:?}");
    assert!(quote_segments::continues_field(
        "Subject-To Approval: $100",
        false
    ));
}

#[test]
fn valid_sibling_values() {
    for row in [
        "Advance 0%",
        "Rate 1.25% per year",
        "Rate 10 %",
        "Rent £8 GBP per day",
        "Dues 40 EUR",
        "Price €1.250,00 EUR",
        "Term twenty one (21) business days",
        "Notice One (1) calendar month",
        "First Date 2nd March 2027",
        "Start Date February 29th, 2028",
        "Due Date 11th June 2027",
        "Service Date January 23rd, 2027",
        "End Date July 22nd, 2027",
        "Owner's Fee $20",
        "Tax-Adjusted Fee $75",
        "Monthly Rent $2,500 per month",
        "Sub-Contract Fee €20 per hour",
    ] {
        let c = catalog(&[row]);
        assert_eq!(quotes(&c.pages[0]), [row], "{row}");
        assert_eq!(c.pages[0].spans[0].bytes, 0..row.len());
    }
}

#[test]
fn isolated_gap_only_affects_the_opening() {
    for next in [
        "The buyer agrees to pay promptly.",
        "Owner’s Deposit $500",
        "Payment Terms Net 30",
        "(a) Pay on receipt.",
    ] {
        let (doc, chunks) = from_pages(&["Unfinished work must", "", next]);
        let c = CatalogV2::build(&doc, &chunks).unwrap();
        assert_eq!(quotes(&c.pages[2]), [next], "{next}");
        assert_eq!(c.pages[2].spans[0].bytes, 0..next.len());
    }
    let (doc, chunks) = from_pages(&[
        FIRST,
        "",
        "",
        "and deliver goods on Friday. The buyer agrees to inspect them.",
    ]);
    let c = CatalogV2::build(&doc, &chunks).unwrap();
    assert_eq!(quotes(&c.pages[0]), [FIRST]);
    assert_eq!(quotes(&c.pages[3]), ["The buyer agrees to inspect them."]);
    for next in [
        "and deliver goods on Friday.",
        "(b) Deliver goods on Friday.",
    ] {
        let c = catalog(&["The seller ships.", next]);
        assert_eq!(quotes(&c.pages[1]), [next]);
    }
}

#[test]
fn company_requires_true_document_end() {
    let name = "The guarantor is River Ltd.";
    for continuation in ["and its successors.", "Holdings Inc. guarantees payment."] {
        let text = format!("{name} {continuation}");
        assert_eq!(quotes(&catalog(&[&text]).pages[0]), [text.as_str()]);
        let c = catalog(&[name, continuation]);
        assert!(quotes(&c.pages[0]).is_empty());
        let (doc, chunks) = block_pair(name, continuation);
        let c = CatalogV2::build(&doc, &chunks).unwrap();
        assert!(c.pages.iter().all(|p| !quotes(p).contains(&name)));
    }
    for text in [
        "River Ltd. guarantees payment.",
        "The guarantor is River Limited.",
        "The guarantor is Acme Inc.",
    ] {
        assert_eq!(quotes(&catalog(&[text]).pages[0]), [text]);
    }
    for text in [
        "River Ltd.",
        "Delivery by North River Ltd.",
        "For the benefit of River Ltd.",
        "The guarantor is Ltd.",
        "The guarantor is North Dept.",
        "The guarantor is part of the Dept.",
    ] {
        assert!(quotes(&catalog(&[text]).pages[0]).is_empty(), "{text}");
    }
    let (doc, chunks) = from_pages(&[name, ""]);
    assert!(quotes(&CatalogV2::build(&doc, &chunks).unwrap().pages[0]).is_empty());
}

#[test]
fn unsupported_value_preserves_both_neighbors_across_pages() {
    for mid in [
        "January 1st, 2027",
        "Monthly Rent $2,500 per furnished suite",
        "Interest Rate 1.5% per billing cycle",
    ] {
        let c = catalog(&[FIRST, mid, LAST]);
        assert_eq!(quotes(&c.pages[0]), [FIRST], "{mid}");
        assert!(quotes(&c.pages[1]).is_empty(), "{mid}");
        assert_eq!(quotes(&c.pages[2]), [LAST], "{mid}");
        assert_eq!(c.pages[2].spans[0].bytes, 0..LAST.len());
    }
}

#[test]
fn final_company_after_a_field_keeps_both() {
    let name = "The guarantor is River Ltd.";
    let c = catalog(&[FIRST, name]);
    assert_eq!(quotes(&c.pages[0]), [FIRST]);
    assert_eq!(quotes(&c.pages[1]), [name]);
    let text = format!("{FIRST}\n{name}");
    assert_eq!(quotes(&catalog(&[&text]).pages[0]), [FIRST, name]);
}

#[test]
fn partial_retained_range_is_not_document_end() {
    let name = "The guarantor is River Ltd.";
    let (doc, _) = materiality_fixture(&[format!("{name} Holdings Inc. guarantees payment.")]);
    let mut state = quote_segments::ListBoundaries::new(&doc);
    let unit = state
        .units::<true>(&doc.pages[0].content[0], 0..name.len(), 1, true)
        .next()
        .unwrap();
    assert!(!unit.complete);
    assert!(!unit.document_end);
    assert!(!eligibility::heading_admitted("Sub-Contract Price"));
}

#[test]
fn earlier_list_cannot_span_an_unreadable_page() {
    let (doc, chunks) = from_pages(&["Exclusions:", "", FIRST]);
    let c = CatalogV2::build(&doc, &chunks).unwrap();
    assert_eq!(quotes(&c.pages[2]), [FIRST]);
}

#[test]
fn conditional_unquoted_value_cannot_release_next_field() {
    for text in [
        "Fee $50 plus,",
        "Fee $50 without tax",
        "After Delivery $50 per suite",
    ] {
        let c = catalog(&[text, LAST]);
        assert!(quotes(&c.pages[1]).is_empty(), "{text}");
    }
}

#[test]
fn another_count_cannot_be_reparsed_as_a_title() {
    for row in [
        "Term Twenty One (1) days",
        "Term One Hundred Two (2) days",
        "Term Twenty (30) days",
        "Cost $2.300,500 USD",
        "Rate 10 between months",
        "Rate 10 each month",
    ] {
        assert!(quotes(&catalog(&[row]).pages[0]).is_empty(), "{row}");
    }
}

#[test]
fn full_field_conditions_and_history() {
    for row in [
        "Price $500 USD",
        "Term one (1) year",
        "Owner’s Deposit $500",
        "Retainage 5%",
    ] {
        assert_eq!(build(&[row]).pages[0].spans[0].content, Content::Incomplete);
        for note in [
            "Due when the work is complete.",
            "Payment that is late will incur a fee.",
            "unless the invoice is disputed.",
        ] {
            let text = format!("{row}\n{note}");
            assert_eq!(quotes(&catalog(&[&text]).pages[0]), [text.as_str()]);
            assert!(catalog(&[row, note])
                .pages
                .iter()
                .all(|p| quotes(p).is_empty()));
        }
        assert!(quotes(&catalog(&["Which terms apply?", row]).pages[1]).is_empty());
    }
}
