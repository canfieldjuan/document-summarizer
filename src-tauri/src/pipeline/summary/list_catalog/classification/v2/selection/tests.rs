use super::super::super::tests::fixture;
use super::super::tests::classify;
use super::*;
use crate::pipeline::summary::list_catalog::tests::{block_pair, unreadable::from_pages};

type Input = (NormalizedDocument, ChunkedDocument);

pub(super) fn plan(input: &Input, saved: &Classification) -> QuestionPlan {
    let raw = serde_json::to_string(saved).unwrap();
    let receipt = pages::fingerprint(&raw).unwrap();
    let source = CatalogV2::build(&input.0, &input.1).unwrap();
    QuestionPlan::from_receipt(&raw, &receipt, &source, &input.0, &input.1).unwrap()
}

pub(super) fn split(input: &Input, labels: Vec<&'static str>) -> QuestionPlan {
    let (saved, _) = classify(input, Some("split"), labels);
    plan(input, &saved)
}

const PRICE: &str = "Total Price $1,680.00";
const TOTAL: &str = "q_total_rate";

#[test]
fn first_price_reserves_the_condition_across_requests() {
    let condition = "The price is subject to change.";
    let input = fixture(&[&format!("{PRICE}\n{condition}")]);
    let (saved, requests) = classify(&input, Some("split"), vec![TOTAL, TOTAL]);
    assert_eq!(requests.len(), 2);
    let plan = plan(&input, &saved);
    let mut required = plan.reservations();
    assert_eq!(required.version, "general_list_selection_v1");
    let admitted = plan.admit_reservations(&required).unwrap();
    let lines = admitted.items.iter().map(Passage::line).collect::<Vec<_>>();
    assert_eq!(
        lines,
        [
            "“Total Price $1,680.00” (p. 1)",
            "“The price is subject to change.” (p. 1)"
        ]
    );
    required.items.pop();
    assert!(plan.admit_reservations(&required).is_none());
    assert_eq!(plan.question_turns(&HashSet::new()).len(), 2);
}

// Independent #184 fixture expectation. A source-valid price alone does not
// answer this question, even when automatic reservation ends at a page break.
#[test]
fn price_evidence_requires_both_exact_citations_in_every_layout() {
    for tail in [
        "That too is subject to change.",
        "That also is subject to change.",
        "This is subject to change.",
        "It is subject to change.",
        "The price is subject to change.",
        "This price is subject to change.",
    ] {
        for (input, page, block, start) in [
            (
                fixture(&[&format!("{PRICE}\n{tail}")]),
                1,
                0,
                PRICE.len() + 1,
            ),
            (block_pair(PRICE, tail), 1, 1, 0),
            (fixture(&[PRICE, tail]), 2, 0, 0),
        ] {
            let plan = split(&input, vec![TOTAL; 4]);
            let mut required = plan.reservations();
            assert_eq!(required.items.len(), if page == 1 { 2 } else { 1 });
            let complete = |items: &[Passage]| {
                let expected = [
                    (
                        PRICE,
                        1,
                        &input.0.pages[0].content[0].block_id,
                        0..PRICE.len(),
                    ),
                    (
                        tail,
                        page,
                        &input.0.pages[page as usize - 1].content[block].block_id,
                        start..start + tail.len(),
                    ),
                ];
                items
                    .iter()
                    .take(2)
                    .map(|p| (p.quote.as_str(), p.page, &p.block, p.bytes.clone()))
                    .eq(expected)
            };
            assert_eq!(complete(&required.items), page == 1);
            let selected = required.items.iter().map(|p| p.id.as_str()).collect();
            let mut shown = required.items.clone();
            shown.extend(plan.question_turns(&selected).into_iter().cloned());
            assert!(complete(&shown), "{tail}");
            assert!(!complete(&shown[..1]));
            if page == 1 {
                required.items.truncate(1);
                assert!(plan.admit_reservations(&required).is_none());
            }
        }
    }
}

#[test]
fn attached_qualifications_cannot_be_clipped() {
    for tail in [
        "That is subject to change.",
        "Due when the work is complete.",
    ] {
        let whole = format!("{PRICE}\n{tail}");
        let plan = split(&fixture(&[&whole]), vec![TOTAL]);
        let mut proposal = plan.reservations();
        assert_eq!(proposal.items.len(), 1);
        assert_eq!(proposal.items[0].quote, whole);
        proposal.items[0].quote = PRICE.into();
        proposal.items[0].bytes.end = PRICE.len();
        assert!(plan.admit_reservations(&proposal).is_none());
        for gap in [block_pair(PRICE, tail), fixture(&[PRICE, tail])] {
            assert!(split(&gap, vec![]).entries.is_empty());
        }
    }
}

#[test]
fn runs_keep_both_memberships_and_charge_each_occurrence_once() {
    use Question::*;
    let input = fixture(&[
        "The fee is $100. The fee is $100 due on delivery. Payment applies only in April.",
    ]);
    let plan = split(&input, vec![TOTAL, "pair", "q_payment_due"]);
    assert_eq!(plan.entries[0].reserved_for, [TotalRate]);
    assert_eq!(plan.entries[1].reserved_for, [TotalRate, PaymentDue]);
    assert_eq!(plan.entries[2].reserved_for, [PaymentDue]);
    let required = plan.reservations();
    assert_eq!(required.items.len(), 3);
    let lines = required.items.iter().map(Passage::line).collect::<Vec<_>>();
    assert_eq!(
        lines,
        [
            "“The fee is $100.” (p. 1)",
            "“The fee is $100 due on delivery.” (p. 1)",
            "“Payment applies only in April.” (p. 1)",
        ]
    );
    let later = split(&input, vec![TOTAL, "term", "pair"]);
    assert_eq!(later.entries[2].reserved_for, [PaymentDue]);
    assert_eq!(
        later.entries[2].decision.questions(),
        [TotalRate, PaymentDue]
    );
    assert_eq!(later.reservations().items.len(), 2);
}

#[test]
fn a_different_label_ends_only_its_run_and_never_restarts_it() {
    let input =
        fixture(&["The fee is $100. Delivery is due on Friday. That rate applies only in April."]);
    for middle in [
        "q_start_completion",
        "obligation",
        "secondary",
        "not_needed",
    ] {
        let plan = split(&input, vec![TOTAL, middle, TOTAL]);
        assert_eq!(plan.entries[0].reserved_for, [Question::TotalRate]);
        assert!(plan.entries[1].linked_to_previous);
        assert!(plan.entries[2].linked_to_previous);
        assert!(plan.entries[2].reserved_for.is_empty());
        let required = plan.reservations();
        if middle == "q_start_completion" {
            assert_eq!(plan.entries[1].reserved_for, [Question::StartCompletion]);
            assert_eq!(required.items.len(), 2);
        } else {
            assert_eq!(required.items.len(), 1);
        }
        let selected = required.items.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(plan.question_turns(&selected), [&plan.entries[2].item]);
    }
}

#[test]
fn only_furniture_preserves_the_link_over_an_unclassified_span() {
    let (doc, chunks) = fixture(&["The fee is $100. Middle row. That rate applies only in April."]);
    let mut source = CatalogV2::build(&doc, &chunks).unwrap();
    // Inject each possible gap at the typed boundary. The catalog owns
    // furniture proof. An omitted exact occurrence models a request-fit loss.
    for gap in [
        Content::Incomplete,
        Content::Oversize,
        Content::Exact("Middle row.".into()),
        Content::Furniture,
    ] {
        let linked = gap == Content::Furniture;
        source.pages[0].spans[1].content = gap;
        let catalog = binding(&source, 0).unwrap();
        let page = &source.pages[0];
        let labels = page_inputs(page, &catalog)
            .0
            .into_iter()
            .filter(|(_, index)| *index != 1)
            .map(|(c, _)| (c.id, Decision::Single([Question::TotalRate])))
            .collect();
        let mut entries = Vec::new();
        append_page(&mut entries, page, &catalog, &labels);
        reserve(&mut entries);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[1].linked_to_previous, linked);
        assert_eq!(!entries[1].reserved_for.is_empty(), linked);
    }
}

#[test]
fn no_question_and_failed_pages_supply_no_reservations() {
    let input = from_pages(&[
        "The vendor ships.",
        "",
        "The buyer pays.",
        "The fee is payable.",
    ]);
    let plan = split(&input, vec!["invalid", "invalid", "secondary", TOTAL]);
    assert_eq!(plan.entries.len(), 2);
    assert_eq!(plan.entries[0].item.page, 3);
    assert!(!plan.entries[0].linked_to_previous);
    let items = plan.reservations().items;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].page, 4);
    let other = split(
        &fixture(&["Terms apply. The buyer must pay. Seller ships."]),
        vec!["term", "secondary", "not_needed"],
    );
    assert!(other.reservations().items.is_empty());
    assert!(other.question_turns(&HashSet::new()).is_empty());
}

#[test]
fn every_party_is_reserved_across_gaps_and_pages_in_catalog_order() {
    let input = fixture(&[
        "The buyer pays. The fee is due. The seller ships.",
        "River Ltd. guarantees payment.",
    ]);
    let plan = split(&input, vec!["q_parties", "term", "q_parties", "q_parties"]);
    let items = plan.reservations().items;
    assert_eq!(
        items.iter().map(Passage::line).collect::<Vec<_>>(),
        [
            "“The buyer pays.” (p. 1)",
            "“The seller ships.” (p. 1)",
            "“River Ltd. guarantees payment.” (p. 2)"
        ]
    );
    let repeated = fixture(&[&"A party is bound. ".repeat(12)]);
    let plan = split(&repeated, vec!["q_parties"; 12]);
    let items = plan.reservations().items;
    assert_eq!(items.len(), 12);
    assert_eq!(
        items.iter().map(|p| &p.id).collect::<HashSet<_>>().len(),
        12
    );
    for (i, item) in items.iter().enumerate() {
        let start = i * "A party is bound. ".len();
        assert_eq!(item.bytes, start..start + "A party is bound.".len());
    }
}

#[test]
fn question_turns_skip_retired_pairs_without_spending_a_second_turn() {
    let input = fixture(&[&"The buyer pays. ".repeat(10)]);
    let plan = split(
        &input,
        vec![
            "q_payment_due",
            "term",
            TOTAL,
            "pair",
            "q_parties",
            "pair",
            "q_payment_due",
            TOTAL,
            "q_parties",
            "q_finding",
        ],
    );
    // Reservations in source order are 0,2,3,4,8,9. The representatives
    // have already taken 0 and 4. Price takes 2, payment takes 3, and the
    // next round must skip 3. Later, price takes 5 and payment skips to 6.
    let selected = HashSet::from([
        plan.entries[0].item.id.as_str(),
        plan.entries[4].item.id.as_str(),
    ]);
    let turns = plan.question_turns(&selected);
    let expected = [8usize, 2, 3, 9, 5, 6, 7].map(|i| &plan.entries[i].item);
    assert_eq!(turns, expected);
    let all = plan.reservations();
    let chosen = all.items.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(plan.question_turns(&chosen), &expected[4..]);
}

#[test]
fn every_question_uses_its_first_run_and_turns_follow_table_order() {
    let input = fixture(&[&"A condition applies. ".repeat(QUESTIONS.len())]);
    let (mut saved, _) = classify(&input, None, vec!["term"]);
    let source = CatalogV2::build(&input.0, &input.1).unwrap();
    let record = &mut saved.records[0];
    let Outcome::Classified(labels) = &mut record.outcome else {
        panic!()
    };
    let ids = page_inputs(&source.pages[0], &record.catalog).0;
    assert_eq!(ids.len(), QUESTIONS.len());
    // Assign in reverse order so table-order turns differ from source order.
    for ((unit, _), &(question, _)) in ids.iter().zip(QUESTIONS.iter().rev()) {
        *labels.get_mut(&unit.id).unwrap() = Decision::Single([question]);
    }
    let plan = plan(&input, &saved);
    assert_eq!(plan.reservations().items.len(), QUESTIONS.len());
    for (entry, &(q, _)) in plan.entries.iter().zip(QUESTIONS.iter().rev()) {
        assert_eq!(entry.reserved_for, [q]);
    }
    assert_eq!(
        plan.question_turns(&HashSet::new()),
        plan.entries
            .iter()
            .rev()
            .map(|e| &e.item)
            .collect::<Vec<_>>()
    );
}

#[test]
fn source_admission_checks_complete_quotes_occurrences_and_receipt() {
    let begin = "The vendor must begin repairs within two days and continue diligently.";
    let losses = "The buyer may recover documented losses, if any.";
    let cost = "The fee is €50 per month.";
    let input = fixture(&[&format!("{begin} {losses} {cost} {cost}")]);
    let (saved, _) = classify(
        &input,
        Some("split"),
        vec!["q_start_completion", "q_overall_cap", TOTAL, TOTAL],
    );
    let plan = plan(&input, &saved);
    let good = plan.reservations();
    assert_eq!(
        good.items
            .iter()
            .map(|p| p.quote.as_str())
            .collect::<Vec<_>>(),
        [begin, losses, cost, cost]
    );
    let block = &input.0.pages[0].content[0];
    for item in &good.items {
        assert_eq!(item.page, 1);
        assert_eq!(item.block, block.block_id);
        assert_eq!(item.quote, block.text[item.bytes.clone()]);
    }
    assert_eq!(plan.admit_reservations(&good).unwrap(), good);
    for (index, changed) in [
        (
            0,
            "The vendor must finish repairs within two days and continue diligently.",
        ),
        (0, "The vendor must begin repairs within two days"),
        (0, "within two days"),
        (
            0,
            "The buyer must begin repairs within two days and continue diligently.",
        ),
        (1, "The buyer may recover documented losses"),
        (1, "See Section 2."),
        (2, "The fee is €500 per month."),
        (2, "The fee is €50"),
    ] {
        let mut proposal = good.clone();
        proposal.items[index].quote = changed.into();
        assert!(plan.admit_reservations(&proposal).is_none(), "{changed}");
    }
    for edit in 0..11 {
        let mut proposal = good.clone();
        match edit {
            0 => proposal.version = SCHEMA,
            1 => proposal.classification.clear(),
            2 => proposal.items[0].page += 1,
            3 => proposal.items[0].block.push('!'),
            4 => proposal.items[0].id.push('!'),
            5 => proposal.items[2].bytes = good.items[3].bytes.clone(),
            6 => proposal.items.swap(2, 3),
            7 => proposal.items.push(good.items[0].clone()),
            8 => proposal.items[3] = good.items[2].clone(),
            9 => proposal.items.clear(),
            _ => proposal.items[1].bytes.end -= 1,
        }
        assert!(plan.admit_reservations(&proposal).is_none(), "{edit}");
    }
}

#[test]
fn stale_source_or_altered_classification_cannot_supply_a_plan() {
    let input = fixture(&["The buyer pays."]);
    let (saved, _) = classify(&input, None, vec![TOTAL]);
    let raw = serde_json::to_string(&saved).unwrap();
    let expected = pages::fingerprint(&raw).unwrap();
    let mut source = CatalogV2::build(&input.0, &input.1).unwrap();
    let read = |text: &str, source: &CatalogV2| {
        QuestionPlan::from_receipt(text, &expected, source, &input.0, &input.1)
    };
    let plan = read(&raw, &source).unwrap();
    assert_eq!(plan.reservations().classification, expected);
    assert_eq!(
        read(&raw, &source).unwrap().reservations(),
        plan.reservations()
    );
    assert!(read(&raw.replace(TOTAL, "q_parties"), &source).is_none());
    source.pages[0].spans[0].bytes.end -= 1;
    assert!(read(&raw, &source).is_none());
}

#[test]
fn a_failed_page_or_removed_target_cannot_restore_an_answer_run() {
    let input = fixture(&["The fee is $100. Blocked passage. That rate applies only in April."]);
    let (saved, requests) = classify(&input, Some("middle"), vec![TOTAL]);
    assert_eq!(requests.len(), 1);
    let result = plan(&input, &saved);
    assert_eq!(result.entries.len(), 2);
    assert_eq!(result.reservations().items.len(), 1);
    assert!(!result.entries[1].linked_to_previous);
    let input = fixture(&["The fee is $100. Payment follows.", "The fee is $200."]);
    let result = split(&input, vec![TOTAL, "invalid", "invalid", TOTAL]);
    assert_eq!(result.entries.len(), 1);
    assert_eq!(
        result.reservations().items[0].line(),
        "“The fee is $200.” (p. 2)"
    );
}

#[test]
fn a_refused_pair_retires_from_both_queues_and_later_rounds_continue() {
    let input = fixture(&[&"A condition applies. ".repeat(8)]);
    let plan = split(
        &input,
        vec![
            TOTAL,
            "q_payment_due",
            "term",
            "pair",
            TOTAL,
            "q_payment_due",
            TOTAL,
            "q_payment_due",
        ],
    );
    let required = plan.reservations();
    let selected = required.items.iter().map(|p| p.id.as_str()).collect();
    // No returned addition is marked selected. The first pair still spends
    // only one price turn and payment reaches its next ID in the same round.
    let turns = plan.question_turns(&selected);
    assert_eq!(turns, [3usize, 5, 4, 7, 6].map(|i| &plan.entries[i].item));
}

#[test]
fn unfinished_reservations_precede_any_additional_answer() {
    let input = fixture(&[&"A condition applies. ".repeat(6)]);
    let plan = split(
        &input,
        vec![
            TOTAL,
            TOTAL,
            TOTAL,
            "q_payment_due",
            "term",
            "q_payment_due",
        ],
    );
    // The representatives include the first price and first payment ID.
    // The remaining price run needs two rounds. Combining the two phases
    // would offer a later payment between those two price occurrences.
    let chosen = HashSet::from([
        plan.entries[0].item.id.as_str(),
        plan.entries[3].item.id.as_str(),
    ]);
    assert_eq!(
        plan.question_turns(&chosen),
        [1usize, 2, 5].map(|i| &plan.entries[i].item)
    );
}
