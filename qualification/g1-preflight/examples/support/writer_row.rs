use doc_sum_g1_preflight::{EvidenceSink, Receipt};
use document_summarizer_lib::pipeline::contracts::{ModelRuntimeFailure, PipelineStage};
use serde_json::{json, Value};

pub(super) struct WriterRow<'a> {
    pub(super) id: usize,
    pub(super) pending: Option<&'a mut Value>,
}
impl<'a> EvidenceSink for WriterRow<'a> {
    type Reservation = &'a mut Value;

    fn reserve(
        &mut self,
        _stage: &PipelineStage,
        _ordinal: u32,
        digest: &str,
    ) -> Result<Self::Reservation, ModelRuntimeFailure> {
        let row = self
            .pending
            .take()
            .ok_or_else(|| failure("QUALIFICATION_REQUEST_REPLAY"))?;
        // The canonical request digest also binds the stage and ordinal.
        if row["request_sha256"] != digest {
            return Err(failure("QUALIFICATION_REQUEST_CHANGED"));
        }
        row["reservation"] = json!(self.id);
        Ok(row)
    }

    fn finish(
        &mut self,
        row: Self::Reservation,
        receipt: Receipt,
    ) -> Result<(), ModelRuntimeFailure> {
        row["receipt"] = json!(receipt);
        Ok(())
    }
}

pub(super) fn failure(code: &str) -> ModelRuntimeFailure {
    ModelRuntimeFailure {
        code: code.into(),
        message: "Offline writer preflight failed".into(),
        recoverable: false,
        request_attempts: vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sink_rejects_a_different_request_and_spends_the_bound_row_once() {
        let mut row = json!({"request_sha256":"planned"});
        let mut sink = WriterRow {
            id: 1,
            pending: Some(&mut row),
        };
        assert_eq!(
            sink.reserve(&PipelineStage::Synthesize, 0, "other")
                .unwrap_err()
                .code,
            "QUALIFICATION_REQUEST_CHANGED"
        );
        assert!(row.get("reservation").is_none());
        let mut sink = WriterRow {
            id: 1,
            pending: Some(&mut row),
        };
        assert_eq!(
            sink.reserve(&PipelineStage::Synthesize, 0, "planned")
                .unwrap()["reservation"],
            1
        );
        assert_eq!(
            sink.reserve(&PipelineStage::Synthesize, 0, "planned")
                .unwrap_err()
                .code,
            "QUALIFICATION_REQUEST_REPLAY"
        );
    }
}
