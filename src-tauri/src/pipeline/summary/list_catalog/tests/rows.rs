use super::*;

fn catalog(inputs: &[&str]) -> CatalogV2 {
    let texts = inputs.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let (doc, chunks) = materiality_fixture(&texts);
    let catalog = CatalogV2::build(&doc, &chunks).unwrap();
    catalog.validate(&doc, &chunks).unwrap();
    catalog
}

#[test]
fn standalone_printed_fields_preserve_the_exact_row() {
    for text in [
        "Payment Terms Net 30",
        "Initial Term of the Agreement through April 30, 2027",
        "Name of the Buyer Acme Supply LLC (\"Buyer\")",
        "Seller North River Ltd",
        "Start Date January 2, 2027",
        "Total Contract Price: $12,500",
    ] {
        let result = catalog(&[text]);
        let page = &result.pages[0];
        assert_eq!(quotes(page), [text], "{:?}", page.spans);
        assert_eq!(page.spans[0].bytes, 0..text.len());
    }
}

const NET: &str = "Payment Terms Net 30";
const FEE: &str = "Contract Value $4,000.50";
const FIRST: &str = "Start Date 2028-02-29";
const SELLER: &str = "Seller Société Étoile, Ltd";

#[test]
fn independent_neighbors_keep_original_ranges() {
    for join in ["\n", "\r\n", "\n\n"] {
        let rows = [
            "Total Contract Price: $12,500",
            NET,
            SELLER,
            FIRST,
            FEE,
            "Owner: Sam",
            "Service Interval Monthly",
            "Delivery will begin on Monday.",
        ];
        let text = rows.join(join);
        let result = catalog(&[&text]);
        let page = &result.pages[0];
        assert_eq!(quotes(page), rows, "{text}");
        for (span, row) in page.spans.iter().zip(rows) {
            assert_eq!(&text[span.bytes.clone()], row);
        }
    }
    let text = format!("Responsibility is shared.\n  {NET}   \n\n{SELLER}\nA refund is due.");
    let result = catalog(&[&text]);
    assert_eq!(
        quotes(&result.pages[0]),
        ["Responsibility is shared.", NET, SELLER, "A refund is due."]
    );
}

#[test]
fn whole_values_beyond_the_examples() {
    for row in [
        "Retainer €4.500,00",
        "Balance USD 2,050",
        "Deposit £0",
        "Opening Date 03/01/2027",
        "End Date 2 March 2027",
        "Renewal Term twelve months",
        "Cancellation Notice 10 business days",
        "Renewal Interval 3 calendar years",
        "Billing Frequency Weekly",
        "Vendor Name Ada Lovelace",
        "Due Date March 3, 2027",
        "Name of the Distributor River City Ltd",
        "Name of the Buyer Ana García",
        "Name of the Lessee René Clair",
        "Guarantor María Pérez (“Guarantor”)",
        "Vendor ACME Tools, Inc.",
        "Buyer O’Neil & Sons LLC",
        "Price\t$750",
        "Service Fee  $90",
    ] {
        assert_eq!(quotes(&catalog(&[row]).pages[0]), [row], "{row}");
    }
}

#[test]
fn headings_partial_values_and_wrapped_prose_are_not_fields() {
    for text in [
        "Payment Terms",
        "Name of the Buyer",
        "Seller Responsibilities",
        "Company Name Change Order",
        "Vendor Name Pending and",
        "Buyer Acme LLC And",
        "Pricing Schedule 2027",
        "ARTICLE IV",
        "Net 30",
        "30 days",
        "Payment Terms Net",
        "Payment Terms Net 4x",
        "Invoice 30",
        "Payment Plan 7 days or 30 days",
        "Payment Terms Net 30 and",
        "Payment Terms Net 30 subject to",
        "Payment Terms Net 30 or",
        "Deposit $1,20,",
        "Deposit $",
        "Retainer $1,2,3",
        "Billing Cycle Each Monthly",
        "Billing Cycle of Monthly",
        "Fee for $20",
        "Period 30, days",
        "Period 3 extra months",
        "Start Date 2027-02-29",
        "Payment Date by March 1, 2027",
        "the buyer owes $50",
        "Payment must be made in 30 days",
        "Seller LLC",
        "Seller lower ltd",
        "Seller Corp-1 Ltd",
        "Seller Acme Ltd (Seller)",
        "Seller Acme Ltd (\"Seller\"",
        "Seller Acme Ltd (\"unless signed\")",
        "Seller Acme Ltd and",
        "Buyer Legal Notices",
        "Payment Terms\nNet 30",
        "Annual Report Acme LLC",
        "If payment is late,\nPayment Terms Net 30",
    ] {
        assert!(quotes(&catalog(&[text]).pages[0]).is_empty(), "{text}");
    }
}

#[test]
fn open_context_is_not_a_row_boundary() {
    for intro in [
        "Which terms apply?",
        "Exclusions:",
        "Limitations:",
        "The following apply:",
        "Payment is subject to",
        "The following apply:\n(a) Subject to",
        "1. The following apply:",
    ] {
        for sep in ["\n", "\n\n"] {
            let input = format!("{intro}{sep}{NET}");
            assert!(quotes(&catalog(&[&input]).pages[0]).is_empty(), "{input}");
        }
        let (doc, chunks) = block_pair(intro, NET);
        let result = CatalogV2::build(&doc, &chunks).unwrap();
        for page in &result.pages {
            assert!(!quotes(page).contains(&NET), "{intro} {page:?}");
        }
        let next = format!("{NET}\n{FIRST}");
        let result = catalog(&[intro, &next]);
        assert_eq!(quotes(&result.pages[1]), [FIRST], "{intro}");
    }
    let row = "Seller Acme LLC";
    let next = format!("{row}\n\n{FIRST}");
    let result = catalog(&["Who signed?", &next]);
    assert_eq!(quotes(&result.pages[1]), [FIRST]);
    let finished = catalog(&["Exclusions:\n1. Freight.", NET]);
    assert_eq!(quotes(&finished.pages[1]), [NET]);
    let governed = "The warranty excludes:\n1. Equipment.\n2. Repairs.";
    let next = format!("{governed}\n{FIRST}");
    assert_eq!(quotes(&catalog(&[&next]).pages[0]), [governed, FIRST]);
}

#[test]
fn fields_do_not_release_conditions_across_ranges() {
    for tail in [
        "unless the invoice is disputed.",
        "on receipt of goods.",
        "Except on Sundays.",
        "On request.",
        "If a deposit is made.",
        "(only on approval).",
    ] {
        let text = format!("{NET}\n{tail}");
        let result = catalog(&[&text]);
        assert_eq!(quotes(&result.pages[0]), [text.as_str()], "{text}");
        let following = format!("{tail}\n{FIRST}");
        let result = catalog(&[NET, &following]);
        assert!(quotes(&result.pages[0]).is_empty(), "{tail}");
        assert_eq!(quotes(&result.pages[1]), [FIRST], "{tail}");
        let (doc, chunks) = block_pair(NET, tail);
        let split = CatalogV2::build(&doc, &chunks).unwrap();
        for page in &split.pages {
            assert!(quotes(page).is_empty(), "{tail} {page:?}");
        }
    }
    let tail = format!("{NET}\nunless the invoice is disputed");
    assert!(quotes(&catalog(&[&tail]).pages[0]).is_empty());
    let (doc, chunks) = block_pair(FIRST, NET);
    let rows = CatalogV2::build(&doc, &chunks).unwrap();
    assert_eq!(quotes(&rows.pages[0]), [FIRST, NET]);
    assert_ne!(
        rows.pages[0].spans[0].block_id,
        rows.pages[0].spans[1].block_id
    );
    assert_eq!(
        quotes(&catalog(&["Work begins Monday.", "each morning."]).pages[0]),
        ["Work begins Monday."]
    );
}

#[test]
fn versioned_occurrences_are_rebuilt_from_source() {
    let text = format!("{SELLER}\n{NET}\n{NET}");
    let (doc, chunks) = materiality_fixture(&[text.clone(), text.clone()]);
    let fresh = || CatalogV2::build(&doc, &chunks).unwrap();
    let old = CatalogV1::build(&doc, &chunks).unwrap();
    old.validate(&doc, &chunks).unwrap();
    assert_eq!(old.pages[0].spans.len(), 1);
    assert_eq!(old.pages[0].spans[0].content, Content::Incomplete);
    let v2 = fresh();
    v2.validate(&doc, &chunks).unwrap();
    assert_eq!(v2.source, old.source);
    assert_eq!(v2.source, pages::fingerprint(&doc).unwrap());
    let id = v2.page_identity(0).unwrap();
    assert_eq!(
        id,
        pages::fingerprint(&("general_list_catalog_v2", &old.source, &v2.pages[0])).unwrap()
    );
    assert_ne!(id, v2.page_identity(1).unwrap());
    assert_eq!(quotes(&v2.pages[0]), [SELLER, NET, NET]);
    let mut moved = fresh();
    moved.pages[0].spans[1].bytes = moved.pages[0].spans[2].bytes.clone();
    assert_ne!(id, moved.page_identity(0).unwrap());
    assert!(moved.validate(&doc, &chunks).is_err());
    let mut altered = fresh();
    altered.pages[0].spans[0].content = Content::Exact("Seller Société Étoile".into());
    assert!(altered.validate(&doc, &chunks).is_err());
    let mut swapped = fresh();
    swapped.pages[0].spans[1].block_id = swapped.pages[1].spans[1].block_id.clone();
    assert!(swapped.validate(&doc, &chunks).is_err());
    let mut changed = doc.clone();
    changed.normalization_version.push_str("-new");
    assert!(v2.validate(&changed, &chunks).is_err());
}

#[test]
fn historical_field_and_context_behavior_stays_available() {
    for text in [
        NET,
        FIRST,
        SELLER,
        "Initial Term of the Agreement through April 30, 2027",
    ] {
        let old = build(&[text]);
        assert_eq!(old.pages[0].spans[0].content, Content::Incomplete, "{text}");
    }
    for text in [
        "Name: Ada\nBalance: $30",
        "Owner: Sam\nDelivery begins on Monday.",
        "Terms:\nPayment is due.",
        "Notes: Pay only if",
        "Seller: Acme\nTerm: 30 days",
        "Which terms apply? Yes.",
        "1. Deliver the goods. 2. Receive payment.",
    ] {
        assert_eq!(catalog(&[text]).pages, build(&[text]).pages, "{text}");
    }
}

#[test]
fn exact_length_uses_scalars_and_never_clips_a_field() {
    for n in [1_999, 2_000, 2_001] {
        let row = format!("Seller {} LLC", "É".repeat(n - "Seller  LLC".len()));
        let text = format!("{row}\n{NET}");
        let result = catalog(&[&text]);
        let span = &result.pages[0].spans[0];
        assert_eq!(span.bytes, 0..row.len());
        assert_eq!(
            span.content,
            if n > 2_000 {
                Content::Oversize
            } else {
                Content::Exact(row)
            }
        );
        assert_eq!(
            result.pages[0].spans[1].content,
            Content::Exact(NET.to_owned())
        );
    }
}

#[test]
fn field_title_scope_and_spacing() {
    assert!(!eligibility::heading_admitted("Due Date"));
    assert!(eligibility::field_title("Due Date"));
    assert!(!eligibility::field_title("Payment Must"));
    assert!(quotes(&catalog(&["Payment Must $500"]).pages[0]).is_empty());
    let row = format!("{}Amount $20", "Annual  ".repeat(11));
    assert_eq!(quotes(&catalog(&[&row]).pages[0]), [row.as_str()]);
    let too_many = format!("General {row}");
    assert!(quotes(&catalog(&[&too_many]).pages[0]).is_empty());
    let punctuated = "Seller North River Ltd.";
    assert_eq!(quotes(&catalog(&[punctuated]).pages[0]), [punctuated]);
}

#[test]
fn field_only_carry_preserves_unrelated_prose_and_unfinished_forms() {
    let separate = "Delivery starts tomorrow.";
    let input = ["Exclusions:", separate];
    assert_eq!(quotes(&build(&input).pages[1]), [separate]);
    assert_eq!(quotes(&catalog(&input).pages[1]), [separate]);
    let whole = format!("Terms: Subject to\n{NET}");
    let result = catalog(&[&whole]);
    assert!(quotes(&result.pages[0]).is_empty());
    assert_eq!(result.pages[0].spans[0].bytes, 0..whole.len());
}

#[test]
fn an_explicit_name_label_does_not_complete_a_partial_name() {
    for row in [
        "Buyer Name Acme AND",
        "Name of the Buyer Acme Subject To Approval",
        "Buyer Name Acme &",
        "Seller Name Marie,",
        "Seller & LLC",
        "Seller and LLC",
        "Seller Acme lower LLC",
        "Buyer Name Acme If Approved",
        "Name of the Buyer Acme Must",
        "Name of the Buyer Acme Only If Signed",
        "Buyer Acme LLC and",
        "Buyer Name Acme LLC Except When Requested",
        "Name of the Buyer Acme Subject To",
        "Seller Name Acme Ltd,",
    ] {
        assert!(quotes(&catalog(&[row]).pages[0]).is_empty(), "{row}");
    }
    for row in ["Seller A & B LLC", "Buyer Name Simon and Sons Ltd"] {
        assert_eq!(quotes(&catalog(&[row]).pages[0]), [row]);
    }
}

#[test]
fn title_admission_is_separate_from_effective_field_labels() {
    assert!(!eligibility::heading_admitted("Delivery"));
    assert!(eligibility::heading_admitted("Delivery Terms"));
    assert!(!eligibility::heading_admitted("Terms $500"));
    assert!(!eligibility::field_title("terms"));
    assert!(!eligibility::field_title("First + Last"));
    assert!(!eligibility::field_title(""));
    assert!(eligibility::field_title(&"É".repeat(120)));
    assert!(!eligibility::field_title(&"É".repeat(121)));
    assert!(!eligibility::field_title(&"Title ".repeat(13)));
}

#[test]
fn printed_fields_after_a_blank_form() {
    let parties = [
        "Receiving Party The North Star Group (\"Recipient\")",
        "Legal Name of the Contractor Cedar Grove Services (“Firm”)",
    ];
    for row in parties {
        assert_eq!(quotes(&catalog(&[row]).pages[0]), [row]);
    }
    let text = format!(
        "Reference Number __________\n\n{}\n\n{}",
        parties[0], parties[1]
    );
    let result = catalog(&[&text]);
    assert_eq!(quotes(&result.pages[0]), parties);
    assert_eq!(result.pages[0].spans[0].content, Content::Incomplete);
}

#[test]
fn defined_dates_preserve_the_whole_term() {
    let rows = [
        "Opening Date of Agreement March 7, 2027___ (“Opening Date”)",
        "Service Term From the Opening Date until May 2, 2028",
        NET,
    ];
    let text = rows.join("\n");
    let result = catalog(&[&text]);
    assert_eq!(quotes(&result.pages[0]), rows);
    for row in rows {
        assert_eq!(quotes(&catalog(&[row]).pages[0]), [row]);
    }
}

#[test]
fn date_range_needs_both_ends_and_a_real_start() {
    for row in [
        "Service Term from the Opening Date until May 2, 2028",
        "Service Term from April 1, 2027 to May 2, 2028",
        "Opening Date of Agreement March 7, 2027___",
        "Opening Date of Agreement March 7, 2027 (\"Opening Date\")",
    ] {
        assert_eq!(quotes(&catalog(&[row]).pages[0]), [row]);
    }
    for row in [
        "Service Term from April 1, 2027 and May 2, 2028",
        "Service Term from the Opening Event until May 2, 2028",
        "General Section\nPayment Terms Net 30",
        "Service Term from the next meeting until May 2, 2028",
        "Service Term from when paid Date until May 2, 2028",
        "Service Term from the Opening Date until further notice",
        "Service Term by the Opening Date until May 2, 2028",
        "Opening Date of Agreement ___ (“Opening Date”)",
        "Payment is subject to ___\nPayment Terms Net 30",
    ] {
        assert!(quotes(&catalog(&[row]).pages[0]).is_empty(), "{row}");
    }
}

const PRICE: &str = "Contract Price $5,000";
const VENDOR: &str = "Seller North River Ltd";

#[test]
fn price_modifiers_remain_attached() {
    for tail in [
        "Plus applicable taxes.",
        "For the first month only.",
        "Not including sales tax",
        "Less the deposit paid",
        "As adjusted under Section 4",
        "Per unit",
        "* Estimate only",
        "+ tax",
        ", plus tax",
        "– estimate only",
    ] {
        for join in ["\n", "\n\n"] {
            let text = format!("{PRICE}{join}{tail}");
            let old = build(&[&text]);
            let new = catalog(&[&text]);
            assert_eq!(quotes(&new.pages[0]), quotes(&old.pages[0]), "{text}");
            assert!(!quotes(&new.pages[0]).contains(&PRICE));
        }
        let pages = catalog(&[PRICE, tail]);
        assert!(quotes(&pages.pages[0]).is_empty(), "{tail}");
        let (doc, chunks) = block_pair(PRICE, tail);
        let blocks = CatalogV2::build(&doc, &chunks).unwrap();
        assert!(!quotes(&blocks.pages[0]).contains(&PRICE), "{tail}");
    }
}

#[test]
fn party_headings_need_name_evidence() {
    for row in [
        "DUTIES OF EMPLOYEE TO THE COMPANY",
        "CUSTOMER OBLIGATIONS TO THE COMPANY",
        "OBLIGATIONS OF CONTRACTOR TO ACME LLC",
        "Notice To Customer By Acme Inc.",
        "OWNER AND CONTRACTOR LIABILITY LIMITED",
    ] {
        assert!(quotes(&catalog(&[row]).pages[0]).is_empty(), "{row}");
    }
    let para = "DUTIES OF EMPLOYEE TO THE COMPANY\nThe employee must return the keys.";
    assert_eq!(quotes(&catalog(&[para]).pages[0]), [para]);
    for row in [
        "Buyer Of Acme Inc",
        "Buyer Against Cedar LLC",
        "Buyer For Juniper Ltd",
        "Seller River Company",
        "Seller River Corporation",
        "Seller River Limited",
        "Seller & Sons",
    ] {
        assert!(quotes(&catalog(&[row]).pages[0]).is_empty(), "{row}");
    }
    for row in [
        "Seller Name River Company",
        "Name of the Distributor Pine Corporation",
        "Seller North River Limited (\"Seller\")",
        VENDOR,
    ] {
        assert_eq!(quotes(&catalog(&[row]).pages[0]), [row]);
    }
}

#[test]
fn detached_titles_release_the_following_rows() {
    for (title, a, b) in [
        ("SERVICE AGREEMENT", NET, VENDOR),
        ("REPAIR ESTIMATE", "Customer Pine Hill LLC", "Total $1,000"),
    ] {
        let text = format!("{title}\n\n{a}\n{b}");
        assert_eq!(quotes(&catalog(&[&text]).pages[0]), [a, b]);
    }
    for intro in [
        "Terms: Subject to",
        "Terms: Payment must",
        "Terms: Subject to\nGoverning Law Illinois",
    ] {
        let text = format!("{PRICE}\n{intro}\n{NET}");
        assert!(
            !quotes(&catalog(&[&text]).pages[0]).contains(&NET),
            "{intro}"
        );
    }
    for intro in [
        "AGREEMENT FOR",
        "Terms and",
        "Exclusions:",
        "Subject to",
        "Which terms apply?",
    ] {
        let text = format!("{intro}\n\n{NET}");
        assert!(
            !quotes(&catalog(&[&text]).pages[0]).contains(&NET),
            "{intro}"
        );
    }
}

#[test]
fn unquoted_neighbors_preserve_independent_fields() {
    for mid in [
        "Governing Law Illinois",
        "Monthly Rent $2,500 per month",
        "Work Description of the Project  Replace damaged flooring and sill",
        "Job Description\tRepair loose shingles",
    ] {
        let text = format!("{NET}\n{mid}\n{VENDOR}");
        assert_eq!(quotes(&catalog(&[&text]).pages[0]), [NET, VENDOR], "{mid}");
        let pages = catalog(&[NET, mid]);
        assert_eq!(quotes(&pages.pages[0]), [NET], "{mid}");
        assert!(quotes(&pages.pages[1]).is_empty());
    }
}

#[test]
fn qualified_field_after_blank_lines_keeps_its_exact_range() {
    for sep in ["\n\n", "\n\n\n", "\n \t\n  ", "\r\n\r\n", "\n\u{2003}\n"] {
        let text = format!("{NET}{sep}unless the invoice is disputed.");
        let new = catalog(&[&text]);
        assert_eq!(quotes(&new.pages[0]), [text.as_str()]);
        assert_eq!(new.pages[0].spans[0].bytes, 0..text.len());
        assert_eq!(new.pages, build(&[&text]).pages);
        let more = format!("{text}{sep}{VENDOR}");
        assert_eq!(quotes(&catalog(&[&more]).pages[0]), [text.as_str(), VENDOR]);
    }
}

#[test]
fn require_structural_evidence_at_a_field_boundary() {
    for next in [
        "Handling fees extra",
        "Taxes  excluded",
        "Charges apply later",
        "Freight  plus handling",
        "Base charge only",
        "Subject to audit.",
        "For the first month only.",
        "Plus applicable taxes.",
        "* Estimate only.",
        "on delivery.",
        "Additional Handling required",
        "Additional Handling applies",
    ] {
        assert!(quote_segments::continues_field(next), "{next}");
    }
    for next in [
        "",
        "  \n",
        "1. Deliver Monday.",
        "• Shipping",
        "§ 2",
        "ARTICLE II",
        "Owner: James",
        "Service will begin Monday.",
        "Signature ___",
        VENDOR,
        "Delivery Terms",
        "Fee $100",
    ] {
        assert!(!quote_segments::continues_field(next), "{next}");
    }
}

#[test]
fn title_restart_preserves_governing_labels() {
    for title in ["Exclusions", "LIMITATIONS", "Conditional Terms"] {
        for text in [
            format!("{title}\n\n{NET}"),
            format!("{PRICE}\n{title}\n{NET}"),
        ] {
            assert!(
                !quotes(&catalog(&[&text]).pages[0]).contains(&NET),
                "{text}"
            );
        }
    }
}

#[test]
fn conditional_titles_do_not_release_fields() {
    for opening in [
        "After Delivery",
        "Before Shipment",
        "Upon Receipt",
        "When Approved",
        "AFTER DELIVERY",
        "Where Applicable",
        "Notwithstanding Prior Notice",
        "Until Completion",
        "On Acceptance",
    ] {
        for sep in ["\n\n", "\r\n\r\n", "\n \n"] {
            let text = format!("{opening}{sep}{NET}");
            let old = build(&[&text]);
            let new = catalog(&[&text]);
            assert_eq!(new.pages, old.pages, "{text:?}");
            assert!(quotes(&new.pages[0]).is_empty(), "{text:?}");
        }
        let pages = catalog(&[opening, NET]);
        assert!(quotes(&pages.pages[1]).is_empty(), "{opening}");
        assert!(quote_segments::continues_field(opening), "{opening}");
    }
    let text = format!("Delivery Schedule\n\n{NET}\n{VENDOR}");
    assert_eq!(quotes(&catalog(&[&text]).pages[0]), [NET, VENDOR]);
}

#[test]
fn price_notes_do_not_define_a_boundary() {
    for note in [
        "Excludes sales tax.",
        "Includes delivery.",
        "Exclusive of taxes.",
        "Net of credits.",
        "Minus any deposit.",
        "Due at signing.",
        "Payable in two installments.",
        "Only for new customers.",
        "During the first year.",
        "Tax Extra",
        "Taxes Excluded",
        "Freight Additional",
        "Costs Included",
        "Deposit Only",
        "Labor Estimated",
        "Payment Required",
    ] {
        for sep in ["\n", "\n\n"] {
            let text = format!("{PRICE}{sep}{note}");
            let old = build(&[&text]);
            let new = catalog(&[&text]);
            assert_eq!(quotes(&new.pages[0]), quotes(&old.pages[0]), "{text:?}");
            assert!(!quotes(&new.pages[0]).contains(&PRICE));
        }
        let pages = catalog(&[PRICE, note]);
        assert!(quotes(&pages.pages[0]).is_empty(), "{note}");
        assert!(quotes(&pages.pages[1]).is_empty(), "{note}");
        let (doc, chunks) = block_pair(PRICE, note);
        let result = CatalogV2::build(&doc, &chunks).unwrap();
        assert!(quotes(&result.pages[0]).is_empty(), "{note}");
    }
}

#[test]
fn wrapped_sentences_keep_both_occurrences() {
    for next in [
        "The deposit is due when the work is complete.",
        "That work is excluded from this contract.",
        "That notice must be delivered in writing.",
        "The buyer shall pay when the work is complete.",
        "The buyer shall pay each invoice within\nthirty days after receipt.",
        "The buyer shall pay each invoice within thirty days after receipt.",
        "The buyer\nmust pay on delivery.",
        "The buyer may\ninspect the goods.",
        "Charges are\npayable in full.",
        "Service will start Monday.",
        "A deposit is required.",
    ] {
        let pages = catalog(&[NET, next]);
        assert_eq!(quotes(&pages.pages[0]), [NET], "{next:?} {:?}", pages.pages);
        assert_eq!(quotes(&pages.pages[1]), [next]);
        let (doc, chunks) = block_pair(NET, next);
        let blocks = CatalogV2::build(&doc, &chunks).unwrap();
        assert_eq!(quotes(&blocks.pages[0]), [NET, next]);
        let text = format!("{NET}\n{next}");
        assert_eq!(quotes(&catalog(&[&text]).pages[0]), [NET, next]);
    }
}

#[test]
fn sentence_evidence_stops_at_the_first_boundary() {
    for tail in [
        "Service begins Monday.",
        "Delivery begins on Monday.",
        "Must pay now.",
        "The shall pay now.",
        "A 25% is charged.",
        "the buyer shall pay on receipt.",
        "* Tax is extra.",
        "The buyer shall.",
        "Tax Extra",
        "DUTIES EXCLUDED",
        "Due at signing. The buyer must pay.",
        "Excludes sales tax.\nThe buyer shall pay.",
        "Closing costs\n\nThe buyer shall pay.",
        "The buyer shall pay",
        "For work that is already complete.",
        "Only if the buyer will pay.",
    ] {
        assert!(quote_segments::continues_field(tail), "{tail:?}");
    }
    for tail in ["Delivery begins on Monday.", "Service begins Monday."] {
        let text = format!("{NET}\n{tail}");
        assert_eq!(quotes(&catalog(&[&text]).pages[0]), [text.as_str()]);
        let separated = catalog(&[NET, tail]);
        assert!(separated.pages.iter().all(|page| quotes(page).is_empty()));
    }
    for tail in [
        "Governing Law Illinois",
        "Delivery Terms",
        "Tax: Included",
        "The buyer must pay now. Freight extra.",
    ] {
        assert!(!quote_segments::continues_field(tail), "{tail:?}");
    }
}

#[test]
fn side_clause_verbs_do_not_release_prices() {
    let price = "Total Price $1,680.00";
    for note in [
        "Due when the work is complete.",
        "Payable once the permit is issued.",
        "Valid while materials are available.",
        "Refundable if the order is cancelled.",
        "Excludes work that is not listed.",
        "Excludes parts which are not specified.",
        "Covers workers who must travel.",
        "Nonrefundable unless the job is cancelled.",
        "Valid until the estimate is revised.",
        "Applicable where permits are required.",
        "Reduced because materials are supplied.",
        "Due before work may begin.",
        "Due after the site is cleared.",
        "Payable as work is completed.",
        "Payment that is late will incur a fee.",
        "That is subject to change.",
        "That is not listed.",
        "Which is due on delivery.",
        "Excludes that work is not listed.",
    ] {
        let text = format!("{price}\n{note}");
        assert_eq!(quotes(&catalog(&[&text]).pages[0]), [text.as_str()]);
        let (doc, chunks) = block_pair(price, note);
        let blocks = CatalogV2::build(&doc, &chunks).unwrap();
        assert!(quotes(&blocks.pages[0]).is_empty(), "{note}");
        let pages = catalog(&[price, note]);
        assert!(pages.pages.iter().all(|p| quotes(p).is_empty()), "{note}");
    }
}
