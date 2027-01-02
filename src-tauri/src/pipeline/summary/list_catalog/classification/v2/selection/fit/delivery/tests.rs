use super::super::super::super::tests::classify;
use super::super::tests::sized;
use super::*;
use crate::pipeline::{
    chunk::{chunk_document, DeterministicDocumentChunker},
    contracts::{DocumentParser, IngestedDocument, ParsedDocument},
    ingest::ingest_pdf_with_profiles,
    normalize::{normalize_document, CanonicalNormalizer},
    parser::parse_document,
    structure::{structure_document, DeterministicStructureInterpreter},
    summary::{
        list_catalog::tests::unreadable::parsed_pages,
        tests::{chunked_run, FakeRuntime},
    },
};
use crate::test_store::DatabaseFixture;

struct Pages<'a>(&'a [&'a str]);
impl DocumentParser for Pages<'_> {
    fn id(&self) -> &'static str {
        "fixture"
    }
    fn version(&self) -> &'static str {
        "1"
    }
    fn parse(&self, doc: &IngestedDocument) -> Result<ParsedDocument, PipelineFailure> {
        let mut p = parsed_pages(self.0);
        p.document_id.clone_from(&doc.document_id);
        Ok(p)
    }
}

fn prepare(db: &DatabaseFixture, pages: &[&str], profile: SummaryProfile) -> (Connection, String) {
    let mut c = db::init_db(&db.0).unwrap();
    let (_, run) = ingest_pdf_with_profiles(
        &mut c,
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/structured_report.pdf"
        ),
        None,
        profile,
        None,
    )
    .unwrap();
    let id = run.run_id;
    parse_document(&mut c, &Pages(pages), &id).unwrap();
    normalize_document(&mut c, &CanonicalNormalizer::new(), &id).unwrap();
    structure_document(&mut c, &DeterministicStructureInterpreter::new(), &id).unwrap();
    chunk_document(&mut c, &DeterministicDocumentChunker::new(), &id).unwrap();
    (c, id)
}

fn decisions(c: &Connection, run: &str, labels: Vec<&'static str>) -> Classification {
    let inputs = (
        db::get_normalized_document(c, run).unwrap().unwrap(),
        db::get_chunked_document(c, run).unwrap().unwrap(),
    );
    let (classified, requests) = classify(&inputs, Some("split"), labels);
    assert!(requests
        .iter()
        .all(|request| request.stage == PipelineStage::Analyze));
    classified
}

fn overflow(db: &DatabaseFixture) -> (Receipt, Delivery) {
    let long = sized(800);
    let (mut c, run) = prepare(
        db,
        &[&format!("{long}\n{long}"), &sized(100)],
        SummaryProfile::General,
    );
    let classified = decisions(&c, &run, vec!["q_overall_cap", "q_overall_cap", "term"]);
    save(&mut c, &run, &classified).unwrap()
}

fn bytes(c: &Connection, receipt: &Receipt) -> Vec<u8> {
    c.query_row(
        "SELECT plan FROM general_list_results WHERE run_id=?1",
        [&receipt.run],
        |row| row.get(0),
    )
    .unwrap()
}

fn change(c: &Connection, receipt: &Receipt, value: &[u8]) {
    assert_eq!(
        c.execute(
            "UPDATE general_list_results SET plan=?1 WHERE run_id=?2",
            rusqlite::params![value, receipt.run]
        )
        .unwrap(),
        1
    );
}

#[test]
fn rehashed_missing_warning_fails_reopen() {
    let db = DatabaseFixture::new();
    let (receipt, original) = overflow(&db);
    let mut c = db::init_db(&db.0).unwrap();
    let restored = reopen(&mut c, &receipt.run).unwrap().delivery.unwrap();
    let plan: Value = serde_json::from_slice(&bytes(&c, &receipt)).unwrap();
    assert!(!plan["attempts"][0]["failure"].is_null());
    assert_eq!(restored.failure, None);
    let list = restored.source_checked.as_ref().unwrap();
    let warning = list.warning.as_ref().unwrap();
    assert_eq!(warning.count, 1);
    assert_eq!(warning.pages, BTreeSet::from([1]));
    assert_eq!(warning.ids, [list.must_see.items[0].id.as_str()]);
    assert_ne!(list.citations[0].bytes, list.must_see.items[0].bytes);
    assert_eq!(list.citations[0].quote, list.must_see.items[0].quote);
    assert_eq!(list.reasons[&warning.ids[0]], Limit::Length);
    assert_eq!(restored.summary, original.summary);
    let saved = restored.summary.as_ref().unwrap();
    assert_eq!(saved.warnings.len(), 1);
    assert_eq!(saved.warnings[0].code, "GENERAL_LIST_MUST_SEE_OMITTED");
    assert!(saved
        .text
        .ends_with("1 must-see passage left out for space (p. 1)."));
    reject_removed_warning(&mut c, &receipt, saved);
}

fn reject_removed_warning(c: &mut Connection, receipt: &Receipt, original: &SummaryArtifact) {
    let mut edited = original.clone();
    edited.warnings.pop().unwrap();
    edited.integrity_hash = edited.calculate_integrity_hash().unwrap();
    let old = serde_json::to_string(original).unwrap();
    let plan = String::from_utf8(bytes(c, receipt)).unwrap();
    let altered = plan.replace(&old, &serde_json::to_string(&edited).unwrap());
    assert_ne!(plan, altered);
    change(c, receipt, altered.as_bytes());
    assert!(matches!(
        reopen(c, &receipt.run).unwrap().delivery,
        Err(Rejection::Changed)
    ));
}

#[test]
fn length_failure_reaches_prose_and_connect() {
    check_withheld(
        "q_total_rate",
        FailureReason::Size(Limit::Length),
        "the list would exceed the length limit",
    );
}

#[test]
fn coverage_failure_reaches_prose_and_connect() {
    check_withheld(
        "not_needed",
        FailureReason::Coverage,
        "too few pages were represented",
    );
}

fn check_withheld(last: &'static str, reason: FailureReason, why: &str) {
    let db = DatabaseFixture::new();
    let page = format!("The seller ships on Tuesday.\n{}", sized(1450));
    let (mut c, id) = prepare(
        &db,
        &["The buyer pays on Monday.", &page],
        SummaryProfile::General,
    );
    summarize_chunked_document(&mut c, &FakeRuntime::healthy(), &id).unwrap();
    let labels = decisions(&c, &id, vec!["term", "not_needed", last]);
    let (receipt, first) = save(&mut c, &id, &labels).unwrap();
    drop(c);
    let mut c = db::init_db(&db.0).unwrap();
    let result = reopen(&mut c, &id).unwrap();
    let prose = result.prose.unwrap();
    let d = result.delivery.unwrap();
    assert_eq!(d.failure, Some(reason));
    assert!(d.technical.is_none() && d.source_checked.is_none());
    assert_eq!(d.summary, first.summary);
    let summary = d.summary.as_ref().unwrap();
    assert_eq!(summary.text, prose.text);
    let [warning] = summary
        .warnings
        .strip_prefix(prose.warnings.as_slice())
        .unwrap()
    else {
        panic!(
            "missing single withheld warning for {reason:?}: {:?}",
            summary.warnings
        );
    };
    assert_eq!(warning.code, "GENERAL_LIST_WITHHELD");
    assert_eq!(
        warning.message,
        format!("Source-checked list withheld because {why}.")
    );
    let source = input(&c, &d);
    let job = d.connect(&source).unwrap();
    d.verify_connect(&source, &job).unwrap();
    let wire = &job.outputs[0].content.warnings;
    assert_eq!(wire.len(), summary.warnings.len());
    assert_eq!(wire.last().unwrap().code, warning.code);
    assert_eq!(wire.last().unwrap().message, warning.message);
    reject_removed_warning(&mut c, &receipt, summary);
}

#[test]
fn coherent_prose_survives_a_rejected_list() {
    let db = DatabaseFixture::new();
    let (mut c, run) = chunked_run(&db);
    summarize_chunked_document(&mut c, &FakeRuntime::healthy(), &run).unwrap();
    let old = workspace::get_persisted_summary(&c, &run).unwrap();
    assert!(matches!(
        same_run_prose("different", old.clone()),
        Err(Rejection::Source)
    ));
    let mut other = old.clone();
    other.summary.presentation_mode = SummaryPresentationMode::ClaimLedgerFallback;
    assert!(same_run_prose(&run, other).unwrap().is_none());
    let classified = decisions(&c, &run, vec![]);
    let (receipt, delivered) = save(&mut c, &run, &classified).unwrap();
    drop(c);
    let mut c = db::init_db(&db.0).unwrap();
    let result = reopen(&mut c, &receipt.run).unwrap();
    assert_eq!(result.prose.as_ref(), Some(&old.summary));
    assert_eq!(delivered.summary, result.delivery.unwrap().summary);
    let plan: Value = serde_json::from_slice(&bytes(&c, &receipt)).unwrap();
    assert_eq!(plan["prose"], serde_json::to_value(&old.summary).unwrap());
    let chunks = db::get_chunked_document(&c, &run).unwrap().unwrap();
    assert_eq!(plan["chunks"], pages::fingerprint(&chunks).unwrap());
    let text = delivered.summary.as_ref().unwrap();
    assert!(text.warnings.starts_with(&old.summary.warnings));
    let list = delivered.source_checked.unwrap();
    assert_eq!(list.measure.shared_bytes, old.summary.text.len() + 2);
    assert!(delivered
        .summary
        .unwrap()
        .text
        .starts_with(&format!("{}\n\n{HEADER}", old.summary.text)));
    change(&c, &receipt, b"{}");
    let result = reopen(&mut c, &receipt.run).unwrap();
    assert!(matches!(result.delivery, Err(Rejection::Changed)));
    assert_eq!(result.prose.unwrap(), old.summary);
    assert_eq!(workspace::get_persisted_summary(&c, &run).unwrap(), old);
}

fn input(c: &Connection, delivery: &Delivery) -> InputArtifact {
    input_for(c, &delivery.summary.as_ref().unwrap().document_id)
}

fn input_for(c: &Connection, document: &str) -> InputArtifact {
    let doc = db::get_document(c, document).unwrap().unwrap();
    InputArtifact {
        artifact_id: uuid::Uuid::new_v4().to_string(),
        media_type: wire::INPUT_MEDIA_TYPE.to_string(),
        byte_size: doc.byte_size,
        sha256: doc.content_hash,
        display_name: doc.original_filename,
        source_app_id: "fixture".into(),
    }
}

#[test]
fn connect_binds_the_document_before_export() {
    let db = DatabaseFixture::new();
    let (_, delivery) = overflow(&db);
    let c = db::init_db(&db.0).unwrap();
    let original = input(&c, &delivery);
    assert!(delivery.connect(&original).is_ok());
    let mut other = original.clone();
    other.sha256 = "0".repeat(64);
    assert!(
        delivery.connect(&other).is_err(),
        "unrelated content digest accepted"
    );
    other = original;
    other.byte_size += 1;
    assert!(delivery.connect(&other).is_err(), "unrelated size accepted");
}

#[test]
fn edited_citations_groups_or_warnings_never_supply_the_reopen_result() {
    let db = DatabaseFixture::new();
    let (receipt, delivery) = overflow(&db);
    let mut c = db::init_db(&db.0).unwrap();
    let original = String::from_utf8(bytes(&c, &receipt)).unwrap();
    let plan: Value = serde_json::from_str(&original).unwrap();
    assert_eq!(plan["reference_fit"], false);
    let list = delivery.source_checked.unwrap();
    let left_out = &list.must_see.items[0];
    assert_eq!(plan["turns"], json!([[left_out.id, "Length"]]));
    let id = serde_json::to_string(&left_out.id).unwrap();
    let item = serde_json::to_string(&list.citations[0]).unwrap();
    let wrong = serde_json::to_string(left_out).unwrap();
    let warning = serde_json::to_string(&list.warning).unwrap();
    let clipped = &list.citations[0].quote[..list.citations[0].quote.len() - 1];
    let duplicate = format!("\"ids\":[{id},{id}]");
    let removed = format!(",\"warning\":{warning}");
    for (field, bad) in [
        ("general_list_selection_v1", "general_list_selection_v0"),
        ("\"reference_fit\":false", "\"reference_fit\":true"),
        ("\"native\":2", "\"native\":1"),
        ("\"adjusted\":2", "\"adjusted\":3"),
        ("\"pass\":\"Priority\"", "\"pass\":\"Shortest\""),
        ("\"shared_bytes\":0", "\"shared_bytes\":1"),
        ("\"items\":3", "\"items\":2"),
        ("\"must_see\":{\"count\":1", "\"must_see\":{\"count\":2"),
        ("\"important\":{\"count\":0", "\"important\":{\"count\":1"),
        ("\"supporting\":{\"count\":0", "\"supporting\":{\"count\":1"),
        ("\"warning\":{\"count\":1", "\"warning\":{\"count\":0"),
        (
            "\"warning\":{\"count\":1,\"pages\":[1]",
            "\"warning\":{\"count\":1,\"pages\":[2]",
        ),
        (&removed, ""),
        (&warning, "null"),
        (&format!("\"ids\":[{id}]"), duplicate.as_str()),
        (&format!("{id}:\"Length\""), &format!("{id}:\"Items\"")),
        (&item, &wrong),
        (&item, &item.replace("\"page\":1", "\"page\":2")),
        (&item, &item.replace(&list.citations[0].quote, clipped)),
        ("\"start\":0", "\"start\":1"),
        ("(p. 2)", "(p. 1)"),
        ("\"turns\":", "\"turns\":[],\"turns\":"),
    ] {
        let edited = original.replacen(field, bad, 1);
        assert_ne!(edited, original, "missing {field}");
        change(&c, &receipt, edited.as_bytes());
        assert!(
            matches!(
                reopen(&mut c, &receipt.run).unwrap().delivery,
                Err(Rejection::Changed)
            ),
            "accepted {field}"
        );
    }
    change(&c, &receipt, original.as_bytes());
    assert_eq!(
        reopen(&mut c, &receipt.run)
            .unwrap()
            .delivery
            .unwrap()
            .source_checked
            .unwrap()
            .warning,
        list.warning
    );
}

#[test]
fn technical_pages_survive_success_and_failure_without_space_credit() {
    for fail in [false, true] {
        let db = DatabaseFixture::new();
        let (mut c, id) = prepare(
            &db,
            &[
                "The buyer pays.",
                "",
                "The seller ships.",
                "Work starts Monday.",
            ],
            SummaryProfile::General,
        );
        let last = if fail { "not_needed" } else { "secondary" };
        let classified = decisions(&c, &id, vec!["invalid", "invalid", "term", last]);
        assert_eq!(classified.records[0].attempts, 2);
        let (receipt, _) = save(&mut c, &id, &classified).unwrap();
        drop(c);
        let mut c = db::init_db(&db.0).unwrap();
        let d = reopen(&mut c, &receipt.run).unwrap().delivery.unwrap();
        let expected = "No readable text (p. 2). Some text could not be assessed (p. 1).";
        assert_eq!(d.technical.as_deref(), Some(expected));
        if fail {
            assert_eq!(d.failure, Some(FailureReason::Coverage));
            assert!(d.source_checked.is_none() && d.summary.is_none());
            let doc = db::get_pipeline_run(&c, &id).unwrap().unwrap().document_id;
            assert!(matches!(
                d.connect(&input_for(&c, &doc)),
                Err(Rejection::Wire)
            ));
        } else {
            assert!(d.failure.is_none());
            let list = d.source_checked.unwrap();
            assert!(list.warning.is_none());
            assert_eq!(
                [
                    list.must_see.count,
                    list.important.count,
                    list.supporting.count
                ],
                [0; 3]
            );
            let summary = d.summary.unwrap();
            assert!(summary
                .text
                .ends_with(&format!("Nothing was left out for space.\n{expected}")));
            assert_eq!(summary.warnings[0].code, "GENERAL_LIST_TECHNICAL_LOSS");
            assert_eq!(summary.warnings[0].message, "Some source text was unavailable for the list. See the affected pages in the result.");
            assert_eq!(
                summary
                    .text
                    .lines()
                    .filter(|line| *line == expected)
                    .count(),
                1
            );
        }
        let saved = String::from_utf8(bytes(&c, &receipt)).unwrap();
        let altered = saved.replace("No readable text (p. 2). ", "");
        change(&c, &receipt, altered.as_bytes());
        assert!(matches!(
            reopen(&mut c, &receipt.run).unwrap().delivery,
            Err(Rejection::Changed)
        ));
    }
}

#[test]
fn connect_checks_complete_output_even_with_a_new_hash() {
    let db = DatabaseFixture::new();
    let (receipt, _) = overflow(&db);
    let mut c = db::init_db(&db.0).unwrap();
    let delivery = reopen(&mut c, &receipt.run).unwrap().delivery.unwrap();
    let source = input(&c, &delivery);
    let job = delivery.connect(&source).unwrap();
    delivery.verify_connect(&source, &job).unwrap();
    assert_eq!(job.outputs[0].content.warnings.len(), 1);
    assert_eq!(
        job.outputs[0].content.warnings[0].code,
        "GENERAL_LIST_MUST_SEE_OMITTED"
    );
    assert_eq!(
        job.outputs[0].content.text,
        delivery.summary.as_ref().unwrap().text
    );
    for case in 0..7 {
        let mut edited = job.clone();
        let output = &mut edited.outputs[0];
        match case {
            0 => {
                output.content.text.pop();
            }
            1 => output.content.warnings.clear(),
            2 => output.content.input_artifact.sha256 = "0".repeat(64),
            3 => output.artifact_id.clear(),
            4 => output.media_type.clear(),
            5 => edited.outputs.clear(),
            _ => edited.outputs.push(job.outputs[0].clone()),
        }
        for output in &mut edited.outputs {
            let b = serde_json::to_vec(&output.content).unwrap();
            output.byte_size = b.len() as u64;
            output.sha256 = format!("{:x}", Sha256::digest(b));
        }
        assert!(
            matches!(
                delivery.verify_connect(&source, &edited),
                Err(Rejection::Wire)
            ),
            "case {case}"
        );
    }
}

#[test]
fn long_technical_page_lists_remain_deliverable() {
    let db = DatabaseFixture::new();
    let mut pages = vec![""; 240];
    pages[0] = "The buyer pays.";
    let (mut c, id) = prepare(&db, &pages, SummaryProfile::General);
    let classified = decisions(&c, &id, vec!["scope"]);
    let (receipt, _) = save(&mut c, &id, &classified).unwrap();
    drop(c);
    let mut c = db::init_db(&db.0).unwrap();
    let delivery = reopen(&mut c, &receipt.run).unwrap().delivery.unwrap();
    let line = delivery.technical.as_ref().unwrap();
    assert!(line.len() > 1000);
    assert!(delivery.summary.as_ref().unwrap().text.ends_with(line));
    let result = delivery
        .connect(&input(&c, &delivery))
        .expect("complete list should fit");
    assert!(result.outputs[0].content.text.ends_with(line));
}

#[test]
fn unavailable_list_keeps_the_prose_and_full_technical_line() {
    let db = DatabaseFixture::new();
    let (mut c, run) = chunked_run(&db);
    summarize_chunked_document(&mut c, &FakeRuntime::healthy(), &run).unwrap();
    let old = workspace::get_persisted_summary(&c, &run).unwrap();
    let classified = decisions(&c, &run, vec!["invalid"; 32]);
    let (receipt, _) = save(&mut c, &run, &classified).unwrap();
    drop(c);
    let mut c = db::init_db(&db.0).unwrap();
    let result = reopen(&mut c, &receipt.run).unwrap();
    let d = result.delivery.unwrap();
    assert_eq!(result.prose, Some(old.summary.clone()));
    assert_eq!(d.failure, Some(FailureReason::Coverage));
    let expected = format!("{}\n\n{}", old.summary.text, d.technical.as_ref().unwrap());
    assert_eq!(d.summary.as_ref().unwrap().text, expected);
    let job = d.connect(&input(&c, &d)).unwrap();
    let content = &job.outputs[0].content;
    assert_eq!(content.text, expected);
    let extra = &content.warnings[old.summary.warnings.len()..];
    assert_eq!(extra.len(), 2);
    assert_eq!(extra[0].code, "GENERAL_LIST_WITHHELD");
    assert_eq!(extra[1].code, "GENERAL_LIST_TECHNICAL_LOSS");
}

#[test]
fn classification_receipt_is_independent_and_save_cannot_overwrite_it() {
    let db = DatabaseFixture::new();
    let (receipt, original) = overflow(&db);
    let mut c = db::init_db(&db.0).unwrap();
    let alt = decisions(&c, &receipt.run, vec!["term"; 3]);
    assert!(matches!(
        save(&mut c, &receipt.run, &alt),
        Err(Rejection::Database(_))
    ));
    let again = reopen(&mut c, &receipt.run).unwrap().delivery.unwrap();
    assert_eq!(again.summary, original.summary);
    assert!(matches!(
        reopen(&mut c, "other").unwrap().delivery,
        Err(Rejection::Database(_))
    ));
    c.execute(
        "UPDATE general_list_receipts SET fingerprint='' WHERE run_id=?1",
        [&receipt.run],
    )
    .unwrap();
    assert!(matches!(
        reopen(&mut c, &receipt.run).unwrap().delivery,
        Err(Rejection::Classification)
    ));
    c.execute(
        "UPDATE general_list_receipts SET fingerprint=?1 WHERE run_id=?2",
        rusqlite::params![receipt.classification, receipt.run],
    )
    .unwrap();
    c.execute(
        "UPDATE general_list_results SET classification=?1 WHERE run_id=?2",
        rusqlite::params![serde_json::to_string(&alt).unwrap(), receipt.run],
    )
    .unwrap();
    assert!(matches!(
        reopen(&mut c, &receipt.run).unwrap().delivery,
        Err(Rejection::Classification)
    ));
}

#[test]
fn reject_wrong_profile_version_and_source_before_persistence() {
    let db = DatabaseFixture::new();
    let (mut c, id) = prepare(&db, &["The buyer pays."], SummaryProfile::Contract);
    let labels = decisions(&c, &id, vec!["term"]);
    assert!(matches!(save(&mut c, &id, &labels), Err(Rejection::Source)));
    let db = DatabaseFixture::new();
    let (mut c, id) = prepare(&db, &["The seller pays."], SummaryProfile::General);
    assert!(matches!(
        save(&mut c, &id, &labels),
        Err(Rejection::Classification)
    ));
    let mut labels = decisions(&c, &id, vec!["term"]);
    labels.version = "general_list_classification_v1".into();
    assert!(matches!(
        save(&mut c, &id, &labels),
        Err(Rejection::Classification)
    ));
}

#[test]
fn all_tiers_and_technical_losses_stay_distinct() {
    let db = DatabaseFixture::new();
    let body = [sized(210), sized(40), sized(1400), sized(1400), sized(40)].join("\n");
    let (mut c, id) = prepare(&db, &[&body, ""], SummaryProfile::General);
    let labels = decisions(
        &c,
        &id,
        vec!["pair", "not_needed", "pair", "scope", "secondary"],
    );
    let (receipt, _) = save(&mut c, &id, &labels).unwrap();
    drop(c);
    let mut c = db::init_db(&db.0).unwrap();
    let delivery = reopen(&mut c, &receipt.run).unwrap().delivery.unwrap();
    let list = delivery.source_checked.as_ref().unwrap();
    assert_eq!(list.citations.len(), 1);
    let mut ids = HashSet::new();
    for group in [&list.must_see, &list.important, &list.supporting] {
        assert_eq!(group.count, 1);
        assert_eq!(group.pages, BTreeSet::from([1]));
        assert_eq!(group.items.len(), 1);
        assert!(ids.insert(&group.items[0].id));
        assert_eq!(list.reasons[&group.items[0].id], Limit::Length);
    }
    assert_eq!(list.reasons.len(), 3);
    let summary = delivery.summary.as_ref().unwrap();
    assert_eq!(
        summary.calculate_integrity_hash().unwrap(),
        summary.integrity_hash
    );
    assert_eq!(list.measure.bytes, summary.text.len());
    assert_eq!(list.measure.characters, summary.text.chars().count());
    assert!(summary.text.ends_with("1 must-see passage left out for space (p. 1).\n1 important passage left out for space (p. 1).\n1 supporting passage left out for space (p. 1).\nNo readable text (p. 2)."));
    assert_eq!(summary.warnings.len(), 2);
    let job = delivery.connect(&input(&c, &delivery)).unwrap();
    assert_eq!(job.outputs[0].content.warnings.len(), 2);
}

#[test]
fn exact_multibyte_claim_at_the_envelope_survives_reopen() {
    let db = DatabaseFixture::new();
    let full = format!("{}.", "界".repeat(1999));
    let body = [full.clone(), sized(1600), sized(1600), sized(1600)].join("\n");
    let (mut c, id) = prepare(&db, &[&body], SummaryProfile::General);
    let labels = decisions(
        &c,
        &id,
        vec!["q_total_rate", "not_needed", "not_needed", "not_needed"],
    );
    let (receipt, _) = save(&mut c, &id, &labels).unwrap();
    drop(c);
    let mut c = db::init_db(&db.0).unwrap();
    let d = reopen(&mut c, &receipt.run).unwrap().delivery.unwrap();
    let checked = d.source_checked.as_ref().unwrap();
    assert_eq!(checked.citations.len(), 1);
    assert_eq!(checked.citations[0].quote, full);
    assert_eq!(checked.citations[0].bytes, 0..full.len());
    assert!(checked.warning.is_none());
    let expected = format!("{HEADER}\n“{full}” (p. 1)\nNothing was left out for space.");
    assert_eq!(
        d.connect(&input(&c, &d)).unwrap().outputs[0].content.text,
        expected
    );
}

#[test]
fn failed_result_write_leaves_no_orphan_receipt() {
    let db = DatabaseFixture::new();
    let (mut c, id) = prepare(&db, &["The buyer pays."], SummaryProfile::General);
    let labels = decisions(&c, &id, vec!["term"]);
    prepare_tables(&c).unwrap();
    c.execute_batch(
        "CREATE TRIGGER fail_result BEFORE INSERT ON general_list_results
        BEGIN SELECT RAISE(ABORT,'result insert aborted'); END;",
    )
    .unwrap();
    let err = save(&mut c, &id, &labels).unwrap_err();
    assert!(
        matches!(err, Rejection::Database(rusqlite::Error::SqliteFailure(_,Some(ref msg))) if msg=="result insert aborted")
    );
    drop(c);
    let c = db::init_db(&db.0).unwrap();
    let count: u32 = c
        .query_row("SELECT count(*) FROM general_list_receipts", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(count, 0);
}

#[test]
fn prose_and_successful_list_charge_the_technical_line_once() {
    let db = DatabaseFixture::new();
    let (mut c, id) = prepare(
        &db,
        &[
            "The buyer pays on Monday.",
            "The seller ships on Tuesday.",
            "The buyer inspects goods on Friday.",
        ],
        SummaryProfile::General,
    );
    summarize_chunked_document(&mut c, &FakeRuntime::healthy(), &id).unwrap();
    let labels = decisions(&c, &id, vec!["invalid", "invalid", "term", "term"]);
    save(&mut c, &id, &labels).unwrap();
    drop(c);
    let mut c = db::init_db(&db.0).unwrap();
    let result = reopen(&mut c, &id).unwrap();
    let d = result.delivery.unwrap();
    let text = d.summary.unwrap().text;
    let line = "Some text could not be assessed (p. 1).";
    assert_eq!(text.lines().filter(|s| *s == line).count(), 1);
    let measure = d.source_checked.unwrap().measure;
    assert_eq!(measure.shared_bytes, result.prose.unwrap().text.len() + 2);
    assert_eq!(measure.shared_bytes + measure.bytes, text.len());
}
