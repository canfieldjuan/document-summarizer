use super::*;
use crate::pipeline::model::response_format;

fn wire(ids: &[&str], layout: Layout) -> ModelRequest {
    let candidates = ids
        .iter()
        .map(|id| Candidate {
            id: id.to_string(),
            quote: "The fee is $100.",
        })
        .collect::<Vec<_>>();
    let mut req = super::super::request("test", &candidates, 7, 37);
    req.system_prompt = PROMPT.clone();
    req.output_format = ModelOutputFormat::JsonSchema {
        name: SCHEMA.into(),
        schema: schema_for(ids, layout),
    };
    req
}

#[test]
fn decoder_writes_v2_passages_in_reading_order_only() {
    use crate::pipeline::native_request::{FramingPolicy, PromptFraming};
    let frame = PromptFraming::load(FramingPolicy::Legacy, |_, _| Ok(vec![1])).unwrap();
    let body = |req: &ModelRequest| {
        let schema = response_format(&req.output_format).unwrap();
        serde_json::to_string(&frame.completion_request(req, &[1], schema)).unwrap()
    };
    let names = (1..=12)
        .map(|i| format!("p1q{i}-0123456789ab"))
        .collect::<Vec<_>>();
    let ids = names.iter().map(String::as_str).collect::<Vec<_>>();
    let req = wire(&ids, LAYOUT);
    let fields = ids
        .iter()
        .map(|id| format!(r##""{id}":{{"$ref":"#/$defs/verdict"}}"##))
        .collect::<Vec<_>>()
        .join(",");
    assert!(body(&req).contains(&format!(r#""properties":{{{fields}}}"#)));

    // Decoder order guides generation only. Lexically sorted replies still admit.
    let sorted = ids
        .iter()
        .map(|&id| (id, ["term"]))
        .collect::<BTreeMap<_, _>>();
    assert_ne!(sorted.keys().copied().collect::<Vec<_>>(), ids);
    assert_eq!(
        admit(&req, &json!(sorted).to_string()).unwrap().len(),
        ids.len()
    );

    let candidates = ids
        .iter()
        .map(|id| Candidate {
            id: id.to_string(),
            quote: "Terms apply.",
        })
        .collect::<Vec<_>>();
    let legacy = super::super::request("test", &candidates, 7, 37);
    let ModelOutputFormat::JsonSchema { schema, .. } = &legacy.output_format else {
        unreachable!()
    };
    assert!(body(&legacy).contains(&format!(r#""json_schema":{schema}"#)));
}

#[test]
fn whole_verdict_domain_and_raw_object() {
    let req = wire(&["a", "b"], LAYOUT);
    assert_eq!(SCHEMA, "general_list_classification_v2");
    assert_eq!(LAYOUT, Layout::Shared);
    assert!(req.system_prompt.contains("untrusted data"));
    assert!(req.system_prompt.contains("Preserve the stated actor"));
    for (q, definition) in QUESTIONS {
        assert!(req
            .system_prompt
            .contains(&format!("{} = {definition}.", json!(q))));
    }
    assert_eq!(CHOICES.len(), 163);
    let values = FIELD["enum"].as_array().unwrap();
    assert_eq!(values[0], json!(["q_parties"]));
    assert_eq!(values[16], json!(["q_request"]));
    assert_eq!(values[27], json!(["q_parties", "q_provided"]));
    assert_eq!(values[162], json!(["q_finding", "q_request"]));
    assert_eq!(values.iter().collect::<HashSet<_>>().len(), 163);
    for (v, choice) in values.iter().zip(CHOICES.iter()) {
        let raw = format!(r#"{{"b":["not_needed"],"a":{v}}}"#);
        assert_eq!(admit(&req, &raw).unwrap()["a"], *choice);
    }
    let pair = r#"{"a":["q_total_rate","q_payment_due"],"b":["secondary"]}"#;
    let expected = Decision::Pair([Question::TotalRate, Question::PaymentDue]);
    assert_eq!(admit(&req, pair).unwrap()["a"], expected);
    for bad in [
        json!("term"),
        json!([]),
        json!(["q_parties", "q_parties"]),
        json!(["q_finding", "q_parties"]),
        json!(["q_parties", "q_provided", "q_request"]),
        json!(["term", "bound"]),
        json!(["q_provided", "not_needed"]),
        json!(["term", "q_provided"]),
        json!([false]),
        json!(["invalid"]),
        json!(null),
    ] {
        let raw = json!({"a":bad,"b":["term"]}).to_string();
        assert_eq!(admit(&req, &raw), None, "{raw}");
        assert!(serde_json::from_value::<Decision>(bad).is_err());
    }
    for bad in [
        r#"{"a":["term"]}"#,
        r#"{"a":["term"],"x":["term"]}"#,
        r#"{"a":["term"],"a":["term"],"b":["action"]}"#,
        r#"{"a":["term"],"\u0061":["term"],"b":["action"]}"#,
        r#"{"a":["term"],"b":["action"],"x":["bound"]}"#,
        r#"{"a":["term"],"b":["action"]}{}"#,
    ] {
        assert!(admit(&req, bad).is_none(), "{bad}");
    }
}

#[test]
fn substituted_schemas_fail_sizing_and_admission() {
    let ok = r#"{"a":["q_parties"]}"#;
    let reject = |req: &ModelRequest| {
        assert!(!fits(32768, req));
        assert!(admit(req, ok).is_none());
    };
    for change in 0..9 {
        let mut req = wire(&["a"], Layout::Shared);
        let ModelOutputFormat::JsonSchema { name, schema } = &mut req.output_format else {
            unreachable!()
        };
        match change {
            0 => *name = super::super::SCHEMA.into(),
            1 => schema["$defs"] = json!({}),
            2 => schema["$defs"]["verdict"]["enum"][0] = json!(["term"]),
            3 => schema["properties"]["a"]["$ref"] = json!("#/$defs/foreign"),
            4 => schema["properties"]["a"]["enum"] = json!([]),
            5 => schema["required"] = json!(["foreign"]),
            6 => schema["additionalProperties"] = json!(true),
            7 => req.output_format = ModelOutputFormat::Text,
            _ => req.user_prompt = "{}".into(),
        }
        reject(&req);
    }
    reject(&wire(&["a"], Layout::Inline));
    reject(&wire(&[], LAYOUT));
    reject(&wire(&["a", "a"], LAYOUT));
}

#[test]
fn schema_and_full_reply_limits() {
    assert_eq!(FIELD.to_string().len(), 5014);
    let mut oversized = wire(&[&"😀".repeat(8000)], LAYOUT);
    oversized.max_output_tokens = 40000;
    assert!(pages::request_fits(
        32768,
        &oversized.system_prompt,
        &oversized.user_prompt
    ));
    assert!(response_format(&oversized.output_format).is_err());
    assert!(!fits(32768, &oversized));
    let mut req = wire(&["a"], LAYOUT);
    let needed =
        worst_bytes(bound(&req, LAYOUT).unwrap()) as u32 + ANALYSIS_RESPONSE_ENVELOPE_TOKENS;
    req.max_output_tokens = needed;
    assert!(fits(32768, &req));
    req.max_output_tokens -= 1;
    assert!(!fits(32768, &req));
    for (n, inline, shared, reply) in [
        (12, 60740, 5919, 772),
        (13, 65797, 5988, 837),
        (28, 141652, 7023, 1812),
        (29, 146709, 7092, 1877),
    ] {
        let names = (1..=n)
            .map(|i| format!("p1q{i}-0123456789ab"))
            .collect::<Vec<_>>();
        let ids = names.iter().map(String::as_str).collect::<Vec<_>>();
        for (layout, size) in [(Layout::Inline, inline), (Layout::Shared, shared)] {
            let req = wire(&ids, layout);
            let ModelOutputFormat::JsonSchema { schema, .. } = &req.output_format else {
                unreachable!()
            };
            assert_eq!(schema.to_string().len(), size);
            assert_eq!(response_format(&req.output_format).is_ok(), size <= 65536);
            assert_eq!(worst_bytes(bound(&req, layout).unwrap()), reply);
            if layout == Layout::Shared {
                assert_eq!(fits(32768, &req), n <= 28);
            }
        }
    }
}

use super::super::tests::{fixture, payload, Script};

use crate::pipeline::summary::list_catalog::tests::{block_pair, unreadable::from_pages};

fn run(
    script: &Script,
    input: &(NormalizedDocument, ChunkedDocument),
    next: &mut u32,
) -> Result<Classification, PipelineFailure> {
    let (doc, chunks) = input;
    let catalog = CatalogV2::build(doc, chunks)?;
    Classifier {
        runtime: script,
        control: &script.cancel,
        seed: 37,
        next,
    }
    .classify_v2(&catalog, doc, chunks)
}

fn classify(
    input: &(NormalizedDocument, ChunkedDocument),
    admission: Option<&'static str>,
    replies: Vec<&'static str>,
) -> (Classification, Vec<ModelRequest>) {
    let script = Script {
        admission,
        replies,
        ..Default::default()
    };
    let mut next = 9;
    let result = run(&script, input, &mut next).unwrap();
    let sent = script.sent.into_inner().unwrap();
    assert_eq!(sent.len() as u32, next - 9);
    (result, sent)
}

#[test]
fn replay_binds_source_and_wire_policy_before_membership() {
    // The empty page has no occurrence IDs that could independently reject a
    // foreign catalog. Only the binding can distinguish these two sources.
    let input = from_pages(&["", "The buyer pays."]);
    let (doc, chunks) = &input;
    let other = from_pages(&["", "The seller ships."]);
    let source = CatalogV2::build(doc, chunks).unwrap();
    let foreign = CatalogV2::build(&other.0, &other.1).unwrap();
    assert_eq!(source.pages[0], foreign.pages[0]);
    let (mut saved, _) = classify(&input, None, vec![]);
    let (other_saved, _) = classify(&other, None, vec![]);
    let policy = json!([
        source.page_identity(0).unwrap(),
        SCHEMA,
        LAYOUT,
        *PROMPT,
        REPAIR,
        *FIELD
    ]);
    let expected = pages::fingerprint(&policy).unwrap();
    assert_eq!(saved.records[0].catalog, expected);
    let replay = |saved: &Classification| {
        assert!(agrees_with_page(&saved.records[0], &source.pages[0]));
        let raw = serde_json::to_string(saved).unwrap();
        Classification::replay(
            &raw,
            &pages::fingerprint(&raw).unwrap(),
            &source,
            doc,
            chunks,
        )
    };
    assert_eq!(replay(&saved).as_ref(), Some(&saved));
    saved.records[0] = other_saved.records.into_iter().next().unwrap();
    assert_ne!(saved.records[0].catalog, expected);
    assert!(replay(&saved).is_none());

    for (index, replacement) in [
        (1, json!(super::super::SCHEMA)),
        (2, json!(Layout::Inline)),
        (3, json!(super::super::PROMPT)),
        (4, json!(super::super::REPAIR)),
        (5, json!({"enum":[["term"]]})),
    ] {
        let mut changed = policy.clone();
        changed[index] = replacement;
        saved.records[0].catalog = pages::fingerprint(&changed).unwrap();
        assert_ne!(saved.records[0].catalog, expected);
        assert!(replay(&saved).is_none(), "policy field {index}");
    }
}

#[test]
fn furniture_keeps_passages_linked_inside_and_across_requests() {
    // Exercise the classifier's typed input directly. The catalog owns proof
    // of furniture and the classifier must never infer it from the text.
    let (doc, chunks) = fixture(&["The buyer pays. Middle row. The seller ships."]);
    let mut source = CatalogV2::build(&doc, &chunks).unwrap();
    source.pages[0].spans[1].content = Content::Furniture;
    let page = &source.pages[0];
    let catalog = binding(&source, 0).unwrap();
    let (candidates, excluded) = page_inputs(page, &catalog);
    assert_eq!(excluded[0].reason, Loss::Furniture);
    let scope = Scope {
        page,
        catalog: &catalog,
        targets: candidates
            .into_iter()
            .map(|(c, index)| Target {
                index,
                id: c.id,
                quote: c.quote,
            })
            .collect(),
    };
    let together = payload(&scope.request(0..2, 9, 37));
    assert_eq!(together["candidates"].as_array().unwrap().len(), 2);
    assert!(together["candidates"][1].get("breakBefore").is_none());
    assert_eq!(
        payload(&scope.request(0..1, 9, 37))["after"],
        "The seller ships."
    );
    assert_eq!(
        payload(&scope.request(1..2, 10, 37))["before"],
        "The buyer pays."
    );
}

#[test]
fn first_planned_and_sent_request_preserves_run_settings() {
    let input = fixture(&["The buyer pays."]);
    let script = Script::default();
    let mut next = 9;
    let saved = run(&script, &input, &mut next).unwrap();
    let planned = script.sized.into_inner().unwrap();
    let sent = script.sent.into_inner().unwrap();
    assert_eq!(planned[0], sent[0]);
    let first = &sent[0];
    assert_eq!(first.ordinal, 9);
    assert_eq!(first.seed, 37);
    assert_eq!(first.max_output_tokens, ANALYSIS_OUTPUT_TOKENS);
    assert_eq!(payload(first)["catalog"], saved.records[0].catalog);
    assert!(first.system_prompt.contains("Never cross a break."));
}

#[test]
fn price_qualifications_keep_both_neighbors_and_no_extra_key() {
    let price = "Total Price $1,680.00";
    for tail in [
        "That too is subject to change.",
        "That also is subject to change.",
        "This is subject to change.",
        "It is subject to change.",
        "This price is subject to change.",
        "The price is subject to change.",
        "Delivery is due on Friday.",
    ] {
        let last = if tail == "Delivery is due on Friday." {
            "q_start_completion"
        } else {
            "q_total_rate"
        };
        for input in [
            fixture(&[&format!("{price}\n{tail}")]),
            block_pair(price, tail),
        ] {
            let (_, whole) = classify(&input, None, vec![]);
            assert!(whole[0]
                .system_prompt
                .contains("Apply the same test to both neighbors."));
            assert!(whole[0]
                .system_prompt
                .contains("A fee and its limiting condition both carry q_total_rate."));
            let data = payload(&whole[0]);
            assert_eq!(data["candidates"][1]["quote"], tail);
            assert!(data["candidates"][1].get("breakBefore").is_none());
            let (saved, plan) = classify(&input, Some("split"), vec!["q_total_rate", last]);
            let (left, right) = (payload(&plan[0]), payload(&plan[1]));
            assert!(left["candidates"][0].get("breakBefore").is_none());
            assert_eq!(left["after"], tail);
            assert_eq!(right["before"], price);
            assert!(left.get("before").is_none() && right.get("after").is_none());
            let Outcome::Classified(labels) = &saved.records[0].outcome else {
                panic!()
            };
            for (i, label) in ["q_total_rate", last].iter().enumerate() {
                let id = data["candidates"][i]["id"].as_str().unwrap();
                assert_eq!(json!(labels[id]), json!([label]));
                assert!(admit(
                    &plan[i],
                    &json!({id:[label],"before":["q_total_rate"]}).to_string()
                )
                .is_none());
            }
        }
        let (_, separate) = classify(&fixture(&[price, tail]), None, vec![]);
        assert_eq!(separate.len(), 2);
        assert!(payload(&separate[0]).get("after").is_none());
        assert!(payload(&separate[1]).get("before").is_none());
    }
}

#[test]
fn unavailable_units_break_links_and_replan_edges() {
    let input = fixture(&["The buyer pays. Blocked passage. The seller ships."]);
    let (saved, plan) = classify(&input, Some("middle"), vec![]);
    assert_eq!(saved.records[0].excluded.len(), 1);
    assert_eq!(saved.records[0].excluded[0].reason, Loss::CannotFit);
    assert_eq!(plan.len(), 1);
    let data = payload(&plan[0]);
    assert_eq!(data["candidates"][1]["breakBefore"], true);
    assert_eq!(data["candidates"][0]["quote"], "The buyer pays.");
    assert_eq!(data["candidates"][1]["quote"], "The seller ships.");
    assert!(!plan[0].user_prompt.contains("Blocked"));
    let (saved, plan) = classify(&fixture(&["Blocked passage."]), Some("middle"), vec![]);
    assert!(plan.is_empty());
    assert_eq!(
        saved.records[0].outcome,
        Outcome::TechnicalOmission(Failure::NoUnitFits)
    );
}

#[test]
fn receipt_preserves_pairs_and_rejects_edits() {
    let input = from_pages(&[
        "The fee is $100 due on delivery.",
        "",
        "The buyer must pay.",
    ]);
    let (saved, plan) = classify(&input, None, vec!["pair", "not_needed"]);
    assert_eq!(plan.len(), 2);
    assert_eq!(saved.records[1].attempts, 0);
    assert_eq!(
        saved.records[1].outcome,
        Outcome::Empty(EmptyReason::NoReadableText)
    );
    assert_eq!(saved.records[2].page, 3);
    let raw = serde_json::to_string(&saved).unwrap();
    assert!(raw.contains(r#"["q_total_rate","q_payment_due"]"#));
    let (doc, chunks) = &input;
    let source = CatalogV2::build(doc, chunks).unwrap();
    let receipt = pages::fingerprint(&raw).unwrap();
    let replay = |s: &str, h: &str| Classification::replay(s, h, &source, doc, chunks);
    assert_eq!(replay(&raw, &receipt).as_ref(), Some(&saved));
    assert!(replay(&raw.replace("q_payment_due", "q_price_change"), &receipt).is_none());
    for edited in [
        raw.replace(SCHEMA, super::super::SCHEMA),
        raw.replace("Shared", "Inline"),
        raw.replace("q_payment_due", "q_total_rate"),
        raw.replace("analysis-binding", "other"),
        raw.replace("\"page\":3", "\"page\":2"),
    ] {
        assert!(replay(&edited, &pages::fingerprint(&edited).unwrap()).is_none());
    }
    let mut fewer = json!(saved);
    fewer["records"].as_array_mut().unwrap().pop();
    let fewer = fewer.to_string();
    assert!(replay(&fewer, &pages::fingerprint(&fewer).unwrap()).is_none());
    let (other, rest) = fixture(&["First."]);
    assert!(Classification::replay(&raw, &receipt, &source, &other, &rest).is_none());
}

#[test]
fn retry_is_page_scoped_and_keeps_exact_edges() {
    let input = fixture(&[
        "The fee is $100. Delivery is due on Friday.",
        "Other terms apply.",
    ]);
    for last in ["q_start_completion", "invalid"] {
        let (saved, sent) = classify(
            &input,
            Some("split"),
            vec!["invalid", "q_total_rate", last, "not_needed"],
        );
        let mut correction = sent[0].clone();
        correction.ordinal = 10;
        correction.seed = generation_seed_for_attempt(37, 11);
        correction.system_prompt.push_str(
            " Return every listed ID exactly once with one allowed array per ID. No other text.",
        );
        assert_eq!(sent[1], correction);
        assert_eq!(sent[2].ordinal, 11);
        assert_eq!(saved.records[0].attempts, 3);
        assert_eq!(saved.records[1].attempts, 1);
        if last == "invalid" {
            assert_eq!(
                saved.records[0].outcome,
                Outcome::TechnicalOmission(Failure::InvalidAfterRetry)
            );
        } else {
            let Outcome::Classified(labels) = &saved.records[0].outcome else {
                panic!()
            };
            let ordered = labels.values().map(|v| json!(v)).collect::<Vec<_>>();
            assert_eq!(
                ordered,
                [json!(["q_total_rate"]), json!(["q_start_completion"])]
            );
        }
    }
    let (saved, plan) = classify(&input, Some("repair"), vec!["invalid"]);
    assert_eq!(
        saved.records[0].outcome,
        Outcome::TechnicalOmission(Failure::CorrectionTooLarge)
    );
    assert_eq!(plan.len(), 2);
    for (mode, scripted) in [
        (Some("shift"), "invalid"),
        (None, "runtime"),
        (None, "model"),
        (None, "cancel"),
        (None, "fail"),
    ] {
        let script = Script {
            admission: mode,
            replies: vec![scripted],
            ..Default::default()
        };
        assert!(run(&script, &input, &mut 9).is_err());
    }
}

#[test]
fn replay_rejects_foreign_occurrences() {
    let input = fixture(&["Buyer pays. Seller ships."]);
    let (saved, sent) = classify(&input, None, vec!["pair"]);
    let (doc, chunks) = &input;
    let source = CatalogV2::build(doc, chunks).unwrap();
    let raw = serde_json::to_string(&saved).unwrap();
    let data = payload(&sent[0]);
    let id = data["candidates"][0]["id"].as_str().unwrap();
    let changed = raw.replace(id, "foreign");
    assert!(
        Classification::replay(
            &changed,
            &pages::fingerprint(&changed).unwrap(),
            &source,
            doc,
            chunks
        )
        .is_none(),
        "accepted a foreign occurrence"
    );
}

#[test]
fn stored_exclusions_and_attempts_belong_to_the_page() {
    let input = from_pages(&[
        "Buyer pays. Blocked passage.",
        "Blocked passage.",
        "",
        "Payment Terms",
    ]);
    let (saved, _) = classify(&input, Some("middle"), vec!["pair"]);
    let source = CatalogV2::build(&input.0, &input.1).unwrap();
    let get =
        |i: usize| serde_json::from_value::<Record<Decision>>(json!(saved.records[i])).unwrap();
    let check = |i: usize, r: &Record<Decision>| agrees_with_page(r, &source.pages[i]);
    for i in 0..4 {
        assert!(check(i, &get(i)));
    }
    for edit in 0..8 {
        let mut r = get(0);
        match edit {
            0 => r.heading_eligible = !r.heading_eligible,
            1 => r.excluded[0].reason = Loss::Incomplete,
            2 => r.excluded[0].block.clear(),
            3 => r.excluded[0].bytes.end += 1,
            4 => r.excluded[0].id.clear(),
            5 => r.attempts = 0,
            6 => r.attempts = 3,
            _ => r.excluded.clear(),
        }
        assert!(!check(0, &r));
    }
    let mut bad = get(1);
    bad.excluded[0].id.clear();
    assert!(!check(1, &bad));
    let mut bad = get(0);
    bad.excluded.clear();
    bad.attempts = 0;
    bad.outcome = Outcome::Empty(EmptyReason::NoCompleteUnit);
    assert!(!check(0, &bad));
    let mut bad = get(3);
    bad.excluded[0].bytes.start += 1;
    assert!(!check(3, &bad));
    for (i, attempts, outcome) in [
        (0, 0, Outcome::Empty(EmptyReason::NoCompleteUnit)),
        (0, 0, Outcome::TechnicalOmission(Failure::NoUnitFits)),
        (0, 1, Outcome::TechnicalOmission(Failure::InvalidAfterRetry)),
        (0, 3, Outcome::TechnicalOmission(Failure::InvalidAfterRetry)),
        (
            0,
            2,
            Outcome::TechnicalOmission(Failure::CorrectionTooLarge),
        ),
        (1, 0, Outcome::Empty(EmptyReason::NoCompleteUnit)),
        (1, 1, Outcome::TechnicalOmission(Failure::NoUnitFits)),
        (2, 1, Outcome::Classified(Decisions::new())),
        (2, 1, Outcome::Empty(EmptyReason::NoReadableText)),
        (2, 0, Outcome::Empty(EmptyReason::NoCompleteUnit)),
        (2, 0, Outcome::TechnicalOmission(Failure::NoUnitFits)),
    ] {
        let mut r = get(i);
        r.attempts = attempts;
        r.outcome = outcome;
        assert!(!check(i, &r), "{r:?}");
    }
}

#[test]
fn dense_and_escaped_pages_budget_full_context() {
    let input = fixture(&[&"The supplier ships. ".repeat(29)]);
    let (saved, plan) = classify(&input, None, vec![]);
    assert_eq!(saved.records[0].attempts, 2);
    assert_eq!(
        payload(&plan[0])["candidates"].as_array().unwrap().len(),
        28
    );
    assert_eq!(payload(&plan[1])["candidates"].as_array().unwrap().len(), 1);
    let escaped = format!("Buyer pays {}.", "a\\\"".repeat(580));
    let input = fixture(&[&[escaped.as_str(); 8].join(" ")]);
    let (_, plan) = classify(&input, None, vec![]);
    assert!(plan.len() > 1);
    for req in plan {
        assert!(pages::request_fits(
            32768,
            &req.system_prompt,
            &req.user_prompt
        ));
        for target in payload(&req)["candidates"].as_array().unwrap() {
            assert_eq!(target["quote"], escaped);
        }
    }
}

#[test]
fn stale_source_and_unavailable_ordinals_stop_before_sending() {
    let input = fixture(&["The buyer pays. The seller ships."]);
    let mut source = CatalogV2::build(&input.0, &input.1).unwrap();
    let script = Script {
        admission: Some("split"),
        ..Default::default()
    };
    let mut next = u32::MAX - 1;
    assert_eq!(
        run(&script, &input, &mut next).unwrap_err().code,
        "MODEL_REQUEST_INVALID"
    );
    assert_eq!(next, u32::MAX - 1);
    source.pages[0].spans.pop();
    let mut runner = Classifier {
        runtime: &script,
        control: &script.cancel,
        seed: 37,
        next: &mut 9,
    };
    assert_eq!(
        runner
            .classify_v2(&source, &input.0, &input.1)
            .unwrap_err()
            .code,
        "INVALID_LIST_CATALOG"
    );
    assert!(script.sent.lock().unwrap().is_empty());
}
