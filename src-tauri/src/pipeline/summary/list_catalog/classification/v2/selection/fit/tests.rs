use super::super::super::super::tests::fixture;
use super::super::super::tests::classify;
use super::super::tests::{plan, split};
use super::*;
use crate::pipeline::summary::list_catalog::tests::unreadable::from_pages;

const TOTAL: &str = "q_total_rate";
pub(super) fn sized(n: usize) -> String {
    let stem = "Payment covers ";
    format!("{stem}{}.", "a".repeat(n - 10 - stem.len()))
}

#[test]
fn item_only_budget_misses_the_required_notice() {
    let quote = format!("Payment covers {}.", "a".repeat(1375));
    let plan = split(&fixture(&[&quote]), vec![TOTAL]);
    let fit = plan.fit(0);
    let bare = format!("{HEADER}\n{}", plan.entries[0].item.line());
    let complete = format!("{bare}\nNothing was left out for space.");
    assert_eq!(bare.chars().count(), 1476);
    assert_eq!(complete.chars().count(), 1508);
    assert_eq!(fit.attempts.len(), 4);
    for attempt in fit.attempts {
        assert_eq!(attempt.measure.characters, complete.chars().count());
        assert_eq!(attempt.failure, Some(FailureReason::Size(Limit::Length)));
    }
    assert!(!fit.reference_fit);
    assert!(fit.list.is_none());
}

#[test]
fn priority_then_shortest_from_identical_reserves() {
    let long = sized(800);
    let short = sized(100);
    let plan = split(
        &fixture(&[&long, &format!("{long}\n{short}")]),
        vec![TOTAL, "term", "secondary"],
    );
    let fit = plan.fit(0);
    assert!(fit.reference_fit);
    let [first, second] = fit.attempts.as_slice() else {
        panic!()
    };
    assert_eq!(first.pass, Pass::Priority);
    assert_eq!(second.pass, Pass::Shortest);
    assert_eq!(first.start, [plan.entries[0].item.id.as_str()]);
    assert_eq!(first.start, second.start);
    assert_eq!(first.representatives, [plan.entries[1].item.id.as_str()]);
    assert_eq!(second.representatives, [plan.entries[2].item.id.as_str()]);
    assert_eq!(first.measure.characters, 1725);
    assert_eq!(second.measure.characters, 1024);
    let list = fit.list.unwrap();
    assert_eq!(list.text,format!("Source-checked passages\nOther parts of the document may change these terms.\n“{long}” (p. 1)\n“{short}” (p. 2)\n1 important passage left out for space (p. 2)."));
    assert!(list.warning().is_none());
}

#[test]
fn restart_preserves_the_failed_required_set() {
    let long = sized(800);
    let plan = split(
        &fixture(&[&format!("{long}\n{long}"), &sized(100)]),
        vec!["q_overall_cap", "q_overall_cap", "term"],
    );
    let fit = plan.fit(0);
    assert!(!fit.reference_fit);
    let [a, b, c] = fit.attempts.as_slice() else {
        panic!()
    };
    assert_eq!(a.measure.characters, 1810);
    assert_eq!(a.start.len(), 2);
    assert_eq!(a.start, b.start);
    assert!(c.start.is_empty());
    assert_eq!(c.pass, Pass::Priority);
    assert_eq!(c.measure.characters, 1023);
    let missing = &plan.entries[1].item;
    assert_eq!(fit.turns, [(missing.id.as_str(), Some(Limit::Length))]);
    let list = fit.list.unwrap();
    assert_eq!(
        list.selected,
        [&plan.entries[0].item, &plan.entries[2].item]
    );
    assert_eq!(list.warning().unwrap().items, [missing]);
    assert!(list
        .text
        .ends_with("\n1 must-see passage left out for space (p. 1)."));
}

#[test]
fn thresholds_charge_the_final_notice_and_the_original_ranges() {
    for (s, ceiling) in [
        (4499, 1500),
        (4500, 1500),
        (4501, 1500),
        (4502, 1500),
        (4503, 1501),
    ] {
        for length in [ceiling - 1, ceiling, ceiling + 1] {
            let mut body = format!("{}\n{}\n", sized(length - 108), sized(1500));
            body.push_str(&sized(s - body.len() + 9));
            let p = split(&fixture(&[&body]), vec![TOTAL, "not_needed", "not_needed"]);
            let fit = p.fit(0);
            let m = fit.attempts[0].measure;
            assert_eq!((m.source, m.characters), (s, length));
            assert_eq!(m.ratio(), Some(length as f64 / s as f64));
            assert_eq!(fit.list.is_some(), length <= ceiling);
        }
    }
}

#[test]
fn multibyte_and_shared_text_charge_the_connect_budget() {
    let quote = "Café rental costs €200.";
    let p = split(&fixture(&[quote]), vec![TOTAL]);
    let text = format!("{HEADER}\n“{quote}” (p. 1)\nNothing was left out for space.");
    let available = 1_048_576 - text.len();
    for other in [available - 1, available, available + 1, usize::MAX] {
        let fit = p.fit(other);
        let m = fit.attempts[0].measure;
        assert_eq!(m.source, quote.chars().count());
        assert_eq!(m.bytes, text.len());
        assert_eq!(m.characters, text.chars().count());
        assert_eq!(fit.list.is_some(), other <= available);
        if other > available {
            assert_eq!(m.limit(), Some(Limit::Bytes));
        }
    }
}

#[test]
fn proven_exclusions_only_and_both_coverage_floors() {
    assert!(!delivery_page_floors(0, 0, 0));
    assert!(!delivery_page_floors(2, 1, 2));
    assert!(!delivery_page_floors(5, 3, 2));
    assert!(delivery_page_floors(6, 5, 3));
    assert!(!delivery_page_floors(6, 6, 3));
    assert!(delivery_page_floors(6, 6, 4));
    let buyer = "The buyer shall pay.";
    let seller = "The seller shall ship.";
    let input = from_pages(&[
        "DRAFT",
        "DRAFT",
        "03/10/03  A-4",
        "....a",
        buyer,
        seller,
        "",
    ]);
    let p = split(&input, vec![TOTAL, TOTAL]);
    assert_eq!((p.basis.native, p.basis.adjusted), (4, 2));
    let fit = p.fit(0);
    let list = fit.list.unwrap();
    assert_eq!(
        list.measure.source,
        ["03/10/03  A-4", "....a", buyer, seller]
            .iter()
            .map(|s| s.len())
            .sum::<usize>()
    );
    assert_eq!(list.measure.cited, 2);
    assert!(list
        .text
        .ends_with("Nothing was left out for space.\nNo readable text (p. 7)."));
    let empty = split(&from_pages(&["DRAFT", "DRAFT", ""]), vec![]);
    let result = empty.fit(0);
    assert!(result.list.is_none());
    assert_eq!(result.attempts[0].measure.ratio(), None);
    assert_eq!(result.attempts[0].failure, Some(FailureReason::EmptySource));
    assert_eq!(
        result.plan.basis.technical.as_deref(),
        Some("No readable text (p. 3).")
    );
}

#[test]
fn unclassified_not_needed_and_technical_pages_do_not_buy_coverage() {
    let long = format!("{}.", "a".repeat(2000));
    let input = from_pages(&[
        "",
        "The seller shall ship.",
        "The buyer shall pay.",
        "Payment Terms",
        &long,
        "No work is due.",
    ]);
    let p = split(&input, vec!["invalid", "invalid", TOTAL, "not_needed"]);
    let fit = p.fit(0);
    assert!(p.basis.source >= long.len());
    assert_eq!((p.basis.native, p.basis.adjusted), (5, 5));
    assert!(fit.list.is_none());
    assert_eq!(fit.attempts.len(), 4);
    for a in fit.attempts {
        assert_eq!(a.failure, Some(FailureReason::Coverage));
        assert_eq!(a.measure.cited, 1);
    }
    assert_eq!(
        p.basis.technical.as_deref(),
        Some("No readable text (p. 1). Some text could not be assessed (pp. 2, 4, 5).")
    );
}

#[test]
fn request_fit_loss_and_failed_page_get_one_charged_line() {
    let input = from_pages(&[
        "",
        "The buyer pays. Blocked passage.",
        "The seller ships.",
        "The seller shall repair.",
    ]);
    let (saved, _) = classify(
        &input,
        Some("middle"),
        vec!["term", "invalid", "invalid", "action"],
    );
    let p = plan(&input, &saved);
    let list = p.fit(0).list.unwrap();
    let expected=format!("{HEADER}\n“The buyer pays.” (p. 2)\n“The seller shall repair.” (p. 4)\nNothing was left out for space.\nNo readable text (p. 1). Some text could not be assessed (pp. 2, 3).");
    assert_eq!(list.text, expected);
    assert_eq!(list.measure.characters, expected.chars().count());
    assert!(list.omitted.iter().all(|g| g.items.is_empty()));
    assert!(p.fit(1_048_577 - expected.len()).list.is_none());
}

// These public cases provide independent required evidence. A label elsewhere
// or a citation for the amount alone does not answer this particular question.
#[test]
fn price_needs_this_condition_even_after_a_price_change_answer() {
    let price = "Total Price $1,680.00";
    let condition="The price is subject to change if the buyer requests additional services after the start of the term.";
    let change = "The deposit may increase.";
    for across in [true, false] {
        for padding in [100, 1270] {
            let prefix = sized(padding);
            let p = if across {
                split(
                    &fixture(&[
                        &format!("{prefix}\n{price}"),
                        &format!("{condition}\nThe contractor is Apex."),
                    ]),
                    vec!["q_provided", TOTAL, TOTAL, "q_parties"],
                )
            } else {
                split(
                    &fixture(&[&format!("{change}\n{prefix}\n{price}\n{condition}")]),
                    vec!["q_price_change", "q_provided", TOTAL, "q_price_change"],
                )
            };
            let tail = &p.entries[if across { 2 } else { 3 }];
            assert_eq!(tail.linked_to_previous, !across);
            assert!(tail.reserved_for.is_empty());
            let fit = p.fit(0);
            assert!(fit.reference_fit);
            let list = fit.list.as_ref().unwrap();
            let cited =
                |s: &str, page| list.selected.iter().any(|i| i.quote == s && i.page == page);
            let page = if across { 2 } else { 1 };
            assert!(cited(price, 1));
            assert_eq!(cited(price, 1) && cited(condition, page), padding == 100);
            if padding == 1270 {
                let warning = list.warning().unwrap();
                assert_eq!(warning.items, [&tail.item]);
                assert_eq!(warning.pages, BTreeSet::from([page]));
                assert!(list.text.ends_with(&format!(
                    "1 must-see passage left out for space (p. {page})."
                )));
            } else {
                assert!(list.warning().is_none());
            }
        }
    }
}

#[test]
fn party_overflow_and_pair_count_once_per_occurrence() {
    let page = vec![sized(800); 2].join("\n");
    let p = split(
        &fixture(&[&page, "The buyer must pay."]),
        vec!["q_parties", "q_parties", "pair"],
    );
    let fit = p.fit(0);
    assert!(!fit.reference_fit);
    assert_eq!(fit.attempts[0].start.len(), 3);
    assert_eq!(
        fit.list.unwrap().warning().unwrap().items,
        [&p.entries[1].item]
    );

    let rows = vec![sized(60); 10].join("\n");
    let p = split(&fixture(&[&rows]), vec!["pair"; 10]);
    for (take, expected) in [
        (0, "10 must-see passages left out for space (p. 1)."),
        (1, "9 must-see passages left out for space (p. 1)."),
        (10, "Nothing was left out for space."),
    ] {
        let ids = p
            .entries
            .iter()
            .take(take)
            .map(|e| e.item.id.as_str())
            .collect();
        let list = p.render(&ids, 0);
        assert!(list.text.ends_with(expected));
        assert_eq!(list.omitted[0].items.len(), 10 - take);
    }
}

#[test]
fn length_spends_one_turn_and_higher_losses_defer_support() {
    for critical in [TOTAL, "scope"] {
        let page = [sized(200), sized(40), sized(1400), sized(50), sized(35)].join("\n");
        let p = split(
            &fixture(&[&page]),
            vec![TOTAL, "not_needed", critical, "term", "secondary"],
        );
        let fit = p.fit(0);
        let id = |i: usize| p.entries[i].item.id.as_str();
        assert_eq!(fit.turns, [(id(2), Some(Limit::Length)), (id(3), None)]);
        assert_eq!(
            fit.reasons(),
            BTreeMap::from([(id(2), Limit::Length), (id(4), Limit::Length)])
        );
        let list = fit.list.unwrap();
        assert_eq!(list.selected, [&p.entries[0].item, &p.entries[3].item]);
        assert!(list
            .text
            .ends_with("1 supporting passage left out for space (p. 1)."));
    }
}

#[test]
fn questions_then_ordinary_rounds_and_original_display_order() {
    let page = vec![sized(60); 9].join("\n");
    let p = split(
        &fixture(&[&page]),
        vec![
            "term",
            "bound",
            "pair",
            "bound",
            "action",
            "term",
            "pair",
            TOTAL,
            "secondary",
        ],
    );
    let fit = p.fit(0);
    assert!(fit.attempts[0].representatives.is_empty());
    let id = |i: usize| p.entries[i].item.id.as_str();
    assert_eq!(fit.turns, [6, 7, 1, 0, 4, 3, 5, 8].map(|i| (id(i), None)));
    let list = fit.list.unwrap();
    assert_eq!(
        list.selected,
        p.entries.iter().map(|e| &e.item).collect::<Vec<_>>()
    );
    assert!(list.text.ends_with("Nothing was left out for space."));
}

#[test]
fn three_notices_and_the_first_byte_breach_stop_later_turns() {
    let page = [sized(45), sized(50), sized(1400), sized(160), sized(45)].join("\n");
    let p = split(
        &fixture(&[&page, &sized(40), &sized(80)]),
        vec![
            "pair",
            "bound",
            "pair",
            TOTAL,
            "secondary",
            "q_parties",
            TOTAL,
        ],
    );
    let id = |i: usize| p.entries[i].item.id.as_str();
    let base = p.render(&Ids::from([id(0), id(5)]), 0);
    assert!(base.text.ends_with("3 must-see passages left out for space (pp. 1, 3).\n1 important passage left out for space (p. 1).\n1 supporting passage left out for space (p. 1)."));
    let fit = p.fit(1_048_576 - base.measure.bytes);
    assert_eq!(fit.turns, [(id(2), Some(Limit::Bytes))]);
    assert_eq!(fit.reasons().len(), 5);
    assert!(fit.reasons().values().all(|&r| r == Limit::Bytes));
    assert_eq!(fit.list.unwrap().text, base.text);
}

#[test]
fn supporting_prefers_new_pages_until_the_target_then_source_order() {
    let first = "Fee due. Tax due.";
    let mut pages = vec!["Fee due."; 45];
    pages[0] = first;
    let p = split(&fixture(&pages), vec!["secondary"; 46]);
    let fit = p.fit(0);
    assert_eq!(fit.attempts[0].measure.cited, 27);
    // With one spare on the first page, wait for 43 pages before backfill.
    let index = |id: &str| p.entries.iter().position(|e| e.item.id == id).unwrap();
    let turns = fit
        .turns
        .iter()
        .map(|(id, _)| index(id))
        .collect::<Vec<_>>();
    assert_eq!(turns, (28..44).chain([1, 44, 45]).collect::<Vec<_>>());
    assert_eq!(fit.list.unwrap().measure.items, 46);
}

#[test]
fn supporting_retries_the_page_and_stops_at_either_byte_breach() {
    let first = format!("{}\n{}\n{}", sized(100), sized(75), sized(80));
    let last = format!("{}\n{}\n{}", sized(1500), sized(60), sized(65));
    let p = split(
        &fixture(&[&first, &sized(55), &last]),
        vec![
            TOTAL,
            "secondary",
            "secondary",
            "q_parties",
            "secondary",
            "secondary",
            "secondary",
        ],
    );
    let id = |i: usize| p.entries[i].item.id.as_str();
    let fit = p.fit(0);
    assert_eq!(
        fit.turns.iter().map(|t| t.0).collect::<Vec<_>>(),
        [4, 5, 1, 2, 6].map(id)
    );
    assert_eq!(fit.reasons(), BTreeMap::from([(id(4), Limit::Length)]));
    let base = p.render(&Ids::from([id(0), id(3)]), 0);
    assert_eq!(
        p.fit(1_048_576 - base.text.len()).turns,
        [(id(4), Some(Limit::Bytes))]
    );
    let p = split(&fixture(&[&first]), vec![TOTAL, "secondary", "secondary"]);
    let first = p.entries[0].item.id.as_str();
    let base = p.render(&Ids::from([first]), 0);
    let fit = p.fit(1_048_576 - base.text.len());
    assert_eq!(
        fit.turns,
        [(p.entries[1].item.id.as_str(), Some(Limit::Bytes))]
    );
    assert!(fit
        .list
        .unwrap()
        .text
        .ends_with("2 supporting passages left out for space (p. 1)."));
}

#[test]
fn items_stop_before_padding_or_clipping() {
    // Isolate the capacity boundary from request partitioning. The selector
    // already has 511 distinct party occurrences on the same page.
    let mut p = split(&fixture(&["A owes rent."]), vec!["q_parties"]);
    p.basis.source = 60_000;
    for i in 1..514 {
        let mut item = p.entries[0].item.clone();
        item.id = format!("occurrence-{i}");
        item.bytes = item.bytes.start + i * 13..item.bytes.end + i * 13;
        p.entries.push(Entry {
            item,
            decision: if i < 511 {
                Decision::Single([Question::Parties])
            } else {
                Decision::Ordinary([Verdict::Action])
            },
            linked_to_previous: false,
            reserved_for: vec![],
        });
    }
    p.entries[0].reserved_for.clear();
    reserve(&mut p.entries);
    let fit = p.fit(0);
    assert_eq!(fit.attempts[0].measure.items, 511);
    let id = |i: usize| p.entries[i].item.id.as_str();
    assert_eq!(fit.turns, [(id(511), None), (id(512), Some(Limit::Items))]);
    assert_eq!(
        fit.reasons(),
        BTreeMap::from([(id(512), Limit::Items), (id(513), Limit::Items)])
    );
    assert_eq!(fit.list.unwrap().measure.items, 512);
}

#[test]
fn page_choice_uses_tier_then_rendered_size_then_source_order() {
    let rows = [sized(55), sized(43), sized(42), sized(42), sized(41)].join("\n");
    let p = split(
        &fixture(&[&rows, &sized(45), &sized(48), &sized(30), &sized(75)]),
        vec![
            "term",
            "term",
            "term",
            "bound",
            "secondary",
            "bound",
            "scope",
            "secondary",
            "term",
        ],
    );
    let id = |i: usize| p.entries[i].item.id.as_str();
    let (a, _, _) = p.coverage(&[], Pass::Priority, 0);
    let (b, _, _) = p.coverage(&[], Pass::Shortest, 0);
    assert_eq!(a.representatives, [2, 5, 6].map(id));
    assert_eq!(b.representatives, [7, 4, 5].map(id));
    let mut pages = vec!["....a".to_owned(); 10];
    pages[0] = [sized(50), sized(40)].join("\n");
    pages[9] = sized(49);
    let p = split(
        &fixture(&pages.iter().map(String::as_str).collect::<Vec<_>>()),
        vec!["term", "not_needed", "term"],
    );
    let (a, _, _) = p.coverage(&[], Pass::Shortest, 0);
    assert_eq!(
        a.representatives,
        [0, 2].map(|i| p.entries[i].item.id.as_str())
    );
}

#[test]
fn byte_stop_preserves_an_earlier_length_miss() {
    let page = [sized(900), sized(800), sized(1000), sized(55)].join("\n");
    let p = split(&fixture(&[&page]), vec![TOTAL, "bound", "term", "scope"]);
    let id = |i: usize| p.entries[i].item.id.as_str();
    let fit = p.fit(1_048_576 - 1850);
    assert_eq!(
        fit.turns,
        [
            (id(1), Some(Limit::Length)),
            (id(3), None),
            (id(2), Some(Limit::Bytes))
        ]
    );
    assert_eq!(
        fit.reasons(),
        BTreeMap::from([(id(1), Limit::Length), (id(2), Limit::Bytes)])
    );
}

#[test]
fn recovered_values_reach_offline_fit_without_rewriting() {
    let rows = [
        "Not-To-Exceed Price $500",
        "Term one (1) year",
        "Start Date January 1st, 2027",
        "Retainage 5%",
    ];
    let page = rows.join("\n");
    let p = split(&fixture(&[&page]), vec![TOTAL, "term", "term", "term"]);
    let fit = p.fit(0);
    assert!(fit.reference_fit);
    let list = fit.list.unwrap();
    assert_eq!(list.selected.len(), rows.len());
    for (item, row) in list.selected.iter().zip(rows) {
        assert_eq!(&page[item.bytes.clone()], row);
        assert_eq!(item.quote, row);
        assert!(list.text.contains(&format!("“{row}” (p. 1)")));
    }
    assert_eq!(list.measure.characters, list.text.chars().count());
    assert_eq!(list.measure.bytes, list.text.len());
}
