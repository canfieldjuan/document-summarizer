//! Inactive General result. Only the original decisions are replay inputs.
//! Stored output is an assertion to check, never an authority for a quote.
use super::*;
use crate::connect::contracts::{self as wire, InputArtifact, JobResult};
use crate::pipeline::workspace::{self, SummaryView};
use chrono::DateTime;

#[derive(Debug, Error)]
enum Rejection {
    #[error("This source is not the admitted General run")]
    Source,
    #[error("The classification does not match the source and original receipt")]
    Classification,
    #[error("The saved delivery differs from source replay")]
    Changed,
    #[error("The Connect input does not match the ingested document")]
    Input,
    #[error("The Connect result differs from the complete delivery")]
    Wire,
    #[error(transparent)]
    Database(#[from] rusqlite::Error),
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error(transparent)]
    Workspace(#[from] workspace::WorkspaceError),
    #[error(transparent)]
    Serialization(#[from] serde_json::Error),
    #[error(transparent)]
    Connect(#[from] wire::ContractBuildError),
}

type Checked<T> = Result<T, Rejection>;

// The original receipt belongs to the input checkpoint. Never use the
// copy inside the proposed plan as the reference for classification replay.
#[derive(Debug, Serialize)]
struct Receipt {
    run: String,
    classification: String,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct Omission {
    count: usize,
    pages: BTreeSet<u32>,
    items: Vec<Passage>,
}

impl From<&Group<'_>> for Omission {
    fn from(group: &Group<'_>) -> Self {
        Self {
            count: group.items.len(),
            pages: group.pages.clone(),
            items: group.items.iter().copied().cloned().collect(),
        }
    }
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct MustSeeWarning {
    count: usize,
    pages: BTreeSet<u32>,
    ids: Vec<String>,
}

#[derive(Debug, Serialize)]
struct SourceChecked {
    citations: Vec<Passage>,
    measure: Measure,
    must_see: Omission,
    important: Omission,
    supporting: Omission,
    reasons: BTreeMap<String, Limit>,
    warning: Option<MustSeeWarning>,
}

#[derive(Debug, Serialize)]
struct Delivery {
    input_bytes: u64,
    input_sha256: String,
    failure: Option<FailureReason>,
    summary: Option<SummaryArtifact>,
    source_checked: Option<SourceChecked>,
    technical: Option<String>,
}

#[derive(Serialize)]
struct Plan<'a> {
    version: &'static str,
    receipt: &'a Receipt,
    document: &'a str,
    chunks: String,
    prose: Option<&'a SummaryView>,
    native: usize,
    adjusted: usize,
    reference_fit: bool,
    attempts: &'a [Attempt<'a>],
    turns: &'a [(&'a str, Option<Limit>)],
    delivery: &'a Delivery,
}

impl Fit<'_> {
    fn materialize(
        &self,
        document: &crate::pipeline::contracts::IngestedDocument,
        prose: Option<&SummaryView>,
        created_at: DateTime<Utc>,
    ) -> Checked<Delivery> {
        let technical = self.plan.basis.technical.clone();
        let mut warnings = prose.map(|p| p.warnings.clone()).unwrap_or_default();
        let mut sections = Vec::new();
        if let Some(prose) = prose {
            sections.push(prose.text.as_str());
        }
        let source_checked = self.list.as_ref().map(|list| {
            sections.push(&list.text);
            let warning = list.warning().map(|group| {
                let count = group.items.len();
                warnings.push(PipelineWarning {
                    code: "GENERAL_LIST_MUST_SEE_OMITTED".into(),
                    message: format!("Must-see omissions due to space ({count}). See the list for affected pages."),
                    stage: Some(PipelineStage::Analyze),
                });
                MustSeeWarning {
                    count,
                    pages: group.pages.clone(),
                    ids: group.items.iter().map(|p| p.id.clone()).collect(),
                }
            });
            let [must_see, important, supporting] = list.omitted.each_ref().map(Omission::from);
            SourceChecked {
                citations: list.selected.iter().copied().cloned().collect(),
                measure: list.measure,
                must_see,
                important,
                supporting,
                warning,
                reasons: self.reasons().into_iter().map(|(id, limit)| (id.to_owned(), limit)).collect(),
            }
        });
        let failure = self.attempts.last().and_then(|attempt| attempt.failure);
        if let Some(reason) = failure {
            let why = match reason {
                FailureReason::EmptySource => "there was no readable source text",
                FailureReason::Coverage => "too few pages were represented",
                FailureReason::Size(Limit::Items) => "the list would exceed the item limit",
                FailureReason::Size(Limit::Bytes) => "the summary would exceed the byte limit",
                FailureReason::Size(Limit::Length) => "the list would exceed the length limit",
            };
            warnings.push(PipelineWarning {
                code: "GENERAL_LIST_WITHHELD".into(),
                message: format!("Source-checked list withheld because {why}."),
                stage: Some(PipelineStage::Analyze),
            });
        }
        if let Some(line) = &technical {
            // The list already carries the full page sets. Keep them with
            // prose when coverage fails, never in a bounded wire message.
            if let (Some(_), None) = (prose, &source_checked) {
                sections.push(line);
            }
            warnings.push(PipelineWarning {
                code: "GENERAL_LIST_TECHNICAL_LOSS".into(),
                message: "Some source text was unavailable for the list. See the affected pages in the result.".into(),
                stage: Some(PipelineStage::Analyze),
            });
        }
        let summary = if sections.is_empty() {
            None
        } else {
            let mut summary = SummaryArtifact {
                document_id: document.document_id.clone(),
                summary_version: SELECTION_VERSION.into(),
                text: sections.join(SEPARATOR),
                warnings,
                created_at,
                integrity_hash: String::new(),
                contract_extraction: None,
            };
            summary.integrity_hash = summary.calculate_integrity_hash()?;
            Some(summary)
        };
        Ok(Delivery {
            input_bytes: document.byte_size,
            input_sha256: document.content_hash.clone(),
            failure,
            summary,
            source_checked,
            technical,
        })
    }
}

const SEPARATOR: &str = "\n\n";

fn rebuild(
    conn: &Connection,
    receipt: &Receipt,
    raw: &str,
    prose: Option<&SummaryView>,
) -> Checked<(Delivery, Vec<u8>)> {
    let run = &receipt.run;
    if db::get_run_summary_profile(conn, run)? != Some(SummaryProfile::General) {
        return Err(Rejection::Source);
    }
    let doc = db::get_normalized_document(conn, run)?.ok_or(Rejection::Source)?;
    let chunks = db::get_chunked_document(conn, run)?.ok_or(Rejection::Source)?;
    let catalog = CatalogV2::build(&doc, &chunks).map_err(|_| Rejection::Source)?;
    let questions =
        QuestionPlan::from_receipt(raw, &receipt.classification, &catalog, &doc, &chunks)
            .ok_or(Rejection::Classification)?;
    let shared = prose.map_or(0, |p| p.text.len() + SEPARATOR.len());
    let fit = questions.fit(shared);
    let document = db::get_document(conn, &doc.document_id)?.ok_or(Rejection::Source)?;
    let delivery = fit.materialize(&document, prose, receipt.created_at)?;
    let canonical = serde_json::to_vec(&Plan {
        version: SELECTION_VERSION,
        receipt,
        document: &doc.document_id,
        chunks: pages::fingerprint(&chunks).map_err(|_| Rejection::Source)?,
        prose,
        native: questions.basis.native,
        adjusted: questions.basis.adjusted,
        reference_fit: fit.reference_fit,
        attempts: &fit.attempts,
        turns: &fit.turns,
        delivery: &delivery,
    })?;
    Ok((delivery, canonical))
}

// Only an independently verified coherent result can contribute prose. A
// historical ledger has its own renderer and must never be relabelled as prose.
fn verified_prose(conn: &Connection, run: &str) -> Checked<Option<SummaryView>> {
    if !db::summary_artifact_exists(conn, run)? {
        return Ok(None);
    }
    same_run_prose(run, workspace::get_persisted_summary(conn, run)?)
}

fn same_run_prose(run: &str, saved: workspace::PersistedSummary) -> Checked<Option<SummaryView>> {
    if saved.run.run_id != run {
        return Err(Rejection::Source);
    }
    Ok(
        (saved.summary.presentation_mode == SummaryPresentationMode::Coherent)
            .then_some(saved.summary),
    )
}

fn prepare_tables(conn: &Connection) -> rusqlite::Result<()> {
    // Disposable test databases only. No migration or write to historical tables.
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS general_list_receipts (
            run_id TEXT PRIMARY KEY NOT NULL REFERENCES pipeline_runs(run_id),
            fingerprint TEXT NOT NULL, created_at TEXT NOT NULL
        ) STRICT;
        CREATE TABLE IF NOT EXISTS general_list_results (
            run_id TEXT PRIMARY KEY NOT NULL REFERENCES general_list_receipts(run_id),
            classification TEXT NOT NULL, plan BLOB NOT NULL
        ) STRICT;",
    )
}

fn save(
    conn: &mut Connection,
    run: &str,
    classification: &Classification,
) -> Checked<(Receipt, Delivery)> {
    let raw = serde_json::to_string(classification)?;
    let receipt = Receipt {
        run: run.to_owned(),
        classification: pages::fingerprint(&raw).map_err(|_| Rejection::Classification)?,
        created_at: Utc::now(),
    };
    let tx = conn.transaction()?;
    let prose = verified_prose(&tx, run)?;
    let (delivery, canonical) = rebuild(&tx, &receipt, &raw, prose.as_ref())?;
    prepare_tables(&tx)?;
    tx.execute(
        "INSERT INTO general_list_receipts(run_id,fingerprint,created_at) VALUES(?1,?2,?3)",
        rusqlite::params![run, receipt.classification, receipt.created_at.to_rfc3339()],
    )?;
    tx.execute(
        "INSERT INTO general_list_results(run_id,classification,plan) VALUES(?1,?2,?3)",
        rusqlite::params![run, raw, canonical],
    )?;
    tx.commit()?;
    Ok((receipt, delivery))
}

struct Reopened {
    prose: Option<SummaryView>,
    delivery: Checked<Delivery>,
}

fn reopen(conn: &mut Connection, run: &str) -> Checked<Reopened> {
    let tx = conn.transaction()?;
    let prose = verified_prose(&tx, run)?;
    let delivery = (|| {
        let (classification, when, raw, stored): (String, String, String, Vec<u8>) = tx.query_row(
            "SELECT fingerprint,created_at,classification,plan
             FROM general_list_receipts JOIN general_list_results USING (run_id)
             WHERE run_id=?1",
            [run],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )?;
        let receipt = Receipt {
            run: run.to_owned(),
            classification,
            created_at: when.parse().map_err(|_| Rejection::Changed)?,
        };
        let (delivery, canonical) = rebuild(&tx, &receipt, &raw, prose.as_ref())?;
        // This private format has one deterministic encoding. Compare before
        // exposing anything, including when duplicate keys would mask edits.
        if stored != canonical {
            return Err(Rejection::Changed);
        }
        Ok(delivery)
    })();
    tx.commit()?;
    Ok(Reopened { prose, delivery })
}

impl Delivery {
    // The prefix formatter could silently remove the last citation or notice.
    fn connect(&self, input: &InputArtifact) -> Checked<JobResult> {
        if (input.byte_size, &input.sha256) != (self.input_bytes, &self.input_sha256) {
            return Err(Rejection::Input);
        }
        let summary = self.summary.as_ref().ok_or(Rejection::Wire)?;
        Ok(JobResult::from_summary(input, summary)?)
    }

    fn verify_connect(&self, input: &InputArtifact, proposed: &JobResult) -> Checked<()> {
        let mut expected = self.connect(input)?;
        let [output] = proposed.outputs.as_slice() else {
            return Err(Rejection::Wire);
        };
        if !wire::valid_uuid_v4(&output.artifact_id) {
            return Err(Rejection::Wire);
        }
        // Connect assigns an independent output identity on every export.
        expected.outputs[0]
            .artifact_id
            .clone_from(&output.artifact_id);
        if expected != *proposed {
            return Err(Rejection::Wire);
        }
        Ok(())
    }
}

mod tests;
