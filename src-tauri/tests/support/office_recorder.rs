use super::*;
use document_summarizer_lib::pipeline::contracts::{
    ModelRequestAttemptDiagnostic, ModelTransportAttempt,
};
use document_summarizer_lib::pipeline::control::{CancellationToken, ExecutionControl};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::time::Duration;

// A bounded rendezvous lets the caller cancel or complete another request
// after the inner runtime has started waiting, without relying on sleeps.
#[derive(Default)]
struct Probe {
    wait: Option<(SyncSender<()>, Mutex<Receiver<()>>)>,
    calls: Mutex<Vec<ModelRequest>>,
    preflights: Mutex<Vec<ModelRequest>>,
}

fn request(ordinal: u32) -> ModelRequest {
    ModelRequest {
        stage: PipelineStage::Analyze,
        ordinal,
        system_prompt: "fixture".into(),
        user_prompt: json!({"exact_quote": ordinal}).to_string(),
        seed: 42,
        max_output_tokens: 128,
        output_format: ModelOutputFormat::JsonSchema {
            name: "document_quote_paraphrase_v3".into(),
            schema: json!({"type": "object"}),
        },
    }
}

fn cancelled(message: &str) -> ModelRuntimeFailure {
    ModelRuntimeFailure {
        code: "MODEL_REQUEST_CANCELLED".into(),
        message: message.into(),
        recoverable: true,
        request_attempts: Vec::new(),
    }
}

fn attempt(r: &ModelRequest, succeeded: bool) -> ModelRequestAttemptDiagnostic {
    ModelRequestAttemptDiagnostic {
        stage: r.stage.clone(),
        request_ordinal: r.ordinal,
        attempt_ordinal: 1,
        transport_attempt: ModelTransportAttempt::Primary,
        elapsed_milliseconds: 3,
        configured_output_tokens: r.max_output_tokens,
        provider_usage: Default::default(),
        succeeded,
    }
}

impl Probe {
    fn respond(
        &self,
        r: &ModelRequest,
        control: Option<&dyn ExecutionControl>,
    ) -> Result<ModelResponse, ModelRuntimeFailure> {
        self.calls.lock().unwrap().push(r.clone());
        if control.is_some_and(ExecutionControl::cancellation_requested) {
            return Err(cancelled("cancelled at entry"));
        }
        if r.max_output_tokens == 0 {
            return Err(ModelRuntimeFailure {
                code: "MODEL_REQUEST_INVALID".into(),
                message: "empty output budget".into(),
                recoverable: false,
                request_attempts: vec![attempt(r, false)],
            });
        }
        if r.ordinal == 1 {
            if let Some((entered, resume)) = &self.wait {
                entered.send(()).unwrap();
                resume
                    .lock()
                    .unwrap()
                    .recv_timeout(Duration::from_secs(5))
                    .unwrap();
            }
        }
        if control.is_some_and(ExecutionControl::cancellation_requested) {
            return Err(cancelled("cancelled while waiting"));
        }
        Ok(ModelResponse {
            text: json!({"claim_text": if control.is_some() { "controlled" } else { "plain" }})
                .to_string(),
            runtime_id: self.runtime_id_for_stage(r.stage.clone()).into(),
            model_id: self.model_id_for_stage(r.stage.clone()).into(),
            request_attempts: vec![attempt(r, true)],
        })
    }
}

impl ModelRuntime for Probe {
    fn preflight_request(&self, r: &ModelRequest) -> Result<(), ModelRuntimeFailure> {
        self.preflights.lock().unwrap().push(r.clone());
        assert_eq!(r.stage, PipelineStage::Synthesize);
        if r.user_prompt == "too large" {
            Err(ModelRuntimeFailure {
                code: "MODEL_CONTEXT_EXCEEDED".into(),
                message: "exact runtime admission rejected the request".into(),
                recoverable: false,
                request_attempts: Vec::new(),
            })
        } else {
            Ok(())
        }
    }

    fn generate(&self, r: &ModelRequest) -> Result<ModelResponse, ModelRuntimeFailure> {
        self.respond(r, None)
    }

    fn generate_with_control(
        &self,
        r: &ModelRequest,
        control: &dyn ExecutionControl,
    ) -> Result<ModelResponse, ModelRuntimeFailure> {
        self.respond(r, Some(control))
    }

    fn health(&self) -> Result<(), ModelRuntimeFailure> {
        Ok(())
    }
    fn runtime_id(&self) -> &str {
        "base-runtime"
    }
    fn model_id(&self) -> &str {
        "base-model"
    }
    fn runtime_id_for_stage(&self, stage: PipelineStage) -> &str {
        assert_eq!(stage, PipelineStage::Analyze);
        "analysis-runtime"
    }
    fn model_id_for_stage(&self, stage: PipelineStage) -> &str {
        assert_eq!(stage, PipelineStage::Analyze);
        "analysis-model"
    }
    fn context_tokens(&self, stage: PipelineStage) -> u32 {
        assert_eq!(stage, PipelineStage::Analyze);
        32768
    }
}

#[test]
fn recording_runtime_preserves_preflight_without_generating() {
    let inner = Probe::default();
    let recorder = RecordingRuntime::new(&inner);
    for prompt in ["fits", "too large"] {
        let request = ModelRequest {
            stage: PipelineStage::Synthesize,
            ordinal: 0,
            system_prompt: "fixture".into(),
            user_prompt: prompt.into(),
            output_format: ModelOutputFormat::Text,
            seed: 0,
            max_output_tokens: 128,
        };
        assert_eq!(
            recorder.preflight_request(&request),
            Probe::default().preflight_request(&request)
        );
        assert_eq!(
            std::mem::take(&mut *inner.preflights.lock().unwrap()),
            [request]
        );
        assert!(inner.calls.lock().unwrap().is_empty());
        assert!(recorder.requests().is_empty());
        assert!(recorder.responses().is_empty());
        assert!(recorder.failures().is_empty());
    }
}

#[test]
fn preserves_plain_and_controlled_calls_and_stage_identity() {
    let inner = Probe::default();
    let recorder = RecordingRuntime::new(&inner);
    let token = CancellationToken::new();
    let reference = Probe::default();
    let plain = recorder.generate(&request(1)).unwrap();
    let controlled = recorder.generate_with_control(&request(2), &token).unwrap();
    assert_eq!(plain, reference.generate(&request(1)).unwrap());
    assert_eq!(
        controlled,
        reference
            .generate_with_control(&request(2), &token)
            .unwrap()
    );
    assert_eq!(
        recorder.runtime_id_for_stage(PipelineStage::Analyze),
        "analysis-runtime"
    );
    assert_eq!(
        recorder.model_id_for_stage(PipelineStage::Analyze),
        "analysis-model"
    );
    assert_eq!(recorder.context_tokens(PipelineStage::Analyze), 32768);
    assert_eq!(*inner.calls.lock().unwrap(), [request(1), request(2)]);
    assert_eq!(recorder.requests(), [request(1), request(2)]);
    assert_eq!(recorder.responses(), [plain, controlled]);
    assert!(recorder.failures().is_empty());
}

#[test]
fn preserves_inner_cancellation_at_entry() {
    let inner = Probe::default();
    let recorder = RecordingRuntime::new(&inner);
    let token = CancellationToken::new();
    token.request();
    let error = recorder
        .generate_with_control(&request(1), &token)
        .unwrap_err();
    assert_eq!(error, cancelled("cancelled at entry"));
    assert_eq!(*inner.calls.lock().unwrap(), [request(1)]);
    assert_eq!(recorder.requests(), [request(1)]);
    assert_eq!(recorder.failures(), [error]);
    assert!(recorder.responses().is_empty());
    assert_eq!(recorded_attempt_totals(&recorder), (0, 0, 0));
}

fn finish_second_first(cancel: bool) {
    let (entered, waiting) = sync_channel(1);
    let (resume, release) = sync_channel(1);
    let inner = Probe {
        wait: Some((entered, Mutex::new(release))),
        ..Probe::default()
    };
    let recorder = RecordingRuntime::new(&inner);
    let token = CancellationToken::new();
    std::thread::scope(|scope| {
        let first = scope.spawn(|| recorder.generate_with_control(&request(1), &token));
        waiting.recv_timeout(Duration::from_secs(5)).unwrap();
        assert_eq!(recorder.requests(), [request(1)]);
        let second = recorder.generate(&request(2)).unwrap();
        if cancel {
            token.request();
        }
        resume.send(()).unwrap();
        let result = first.join().unwrap();
        assert_eq!(*inner.calls.lock().unwrap(), [request(1), request(2)]);
        assert_eq!(recorder.requests(), [request(1), request(2)]);
        let metrics = recorded_paraphrases(&recorder);
        if cancel {
            assert_eq!(result, Err(cancelled("cancelled while waiting")));
            assert_eq!(recorder.failures(), [cancelled("cancelled while waiting")]);
            assert_eq!(recorder.responses(), [second]);
            assert_eq!(metrics.len(), 1);
            assert_eq!(metrics[0]["request_ordinal"], 2);
        } else {
            assert_eq!(metrics.len(), 2);
            assert_eq!(metrics[0]["request_ordinal"], 1);
            assert_eq!(metrics[0]["claim_characters"], "controlled".len());
            assert_eq!(metrics[1]["request_ordinal"], 2);
            assert_eq!(metrics[1]["claim_characters"], "plain".len());
            assert_eq!(recorder.responses(), [result.unwrap(), second]);
            assert!(recorder.failures().is_empty());
        }
    });
}

#[test]
fn forwards_cancellation_while_waiting() {
    finish_second_first(true);
}

#[test]
fn pairs_out_of_order_successes() {
    finish_second_first(false);
}

#[test]
fn failed_request_does_not_take_the_next_reply() {
    let inner = Probe::default();
    let recorder = RecordingRuntime::new(&inner);
    let bad = ModelRequest {
        max_output_tokens: 0,
        ..request(1)
    };
    let error = recorder.generate(&bad).unwrap_err();
    let response = recorder.generate(&request(2)).unwrap();
    assert_eq!(error.request_attempts, [attempt(&bad, false)]);
    assert_eq!(recorded_attempt_totals(&recorder), (2, 6, 0));
    assert_eq!(recorder.requests(), [bad, request(2)]);
    assert_eq!(recorder.failures(), [error]);
    assert_eq!(recorder.responses(), [response]);
    let metrics = recorded_paraphrases(&recorder);
    assert_eq!(metrics.len(), 1);
    assert_eq!(metrics[0]["request_ordinal"], 2);
}

fn check_last_slot(limit: usize, controlled: bool) {
    use std::panic::{catch_unwind, AssertUnwindSafe};
    let inner = Probe::default();
    let setting = limit.to_string();
    let recorder = RecordingRuntime::new(&inner)
        .with_generation_limit(office_generation_limit(Some(setting.as_ref())));
    let token = CancellationToken::new();
    let probe = ModelRequest {
        stage: PipelineStage::Synthesize,
        ..request(1)
    };
    recorder.preflight_request(&probe).unwrap();
    assert!(recorder
        .preflight_request(&ModelRequest {
            user_prompt: "too large".into(),
            ..probe
        })
        .is_err());
    let bad = ModelRequest {
        max_output_tokens: 0,
        ..request(1)
    };
    recorder.generate(&bad).unwrap_err();
    // A separately dispatched retry with the same ordinal spends another slot.
    for i in 1..limit {
        if i % 2 == 0 {
            recorder.generate(&request(1)).unwrap();
        } else {
            recorder.generate_with_control(&request(1), &token).unwrap();
        }
    }
    assert_eq!(inner.calls.lock().unwrap().len(), limit);
    let last = catch_unwind(AssertUnwindSafe(|| {
        if controlled {
            recorder.generate_with_control(&request(1), &token)
        } else {
            recorder.generate(&request(1))
        }
    }));
    assert_eq!(inner.calls.lock().unwrap().len(), limit, "excess dispatch");
    let stop = last.expect_err("budget stops the test instead of returning a fallback");
    assert_eq!(
        stop.downcast_ref::<&str>(),
        Some(&"office generation limit exhausted")
    );
    assert_eq!(recorder.requests().len(), limit);
    assert_eq!(recorder.responses().len(), limit - 1);
    assert_eq!(recorder.failures().len(), 1);
}

#[test]
fn office_limits_stop_before_extra_generation() {
    for limit in [48, 64, 8] {
        for controlled in [false, true] {
            check_last_slot(limit, controlled);
        }
    }
}

#[test]
fn in_flight_generation_already_owns_the_last_slot() {
    use std::panic::{catch_unwind, AssertUnwindSafe};
    let (entered, waiting) = sync_channel(1);
    let (resume, release) = sync_channel(1);
    let inner = Probe {
        wait: Some((entered, Mutex::new(release))),
        ..Probe::default()
    };
    let recorder = RecordingRuntime::new(&inner).with_generation_limit(1);
    let token = CancellationToken::new();
    std::thread::scope(|scope| {
        let first = scope.spawn(|| recorder.generate_with_control(&request(1), &token));
        waiting.recv_timeout(Duration::from_secs(5)).unwrap();
        let extra = catch_unwind(AssertUnwindSafe(|| recorder.generate(&request(2))));
        resume.send(()).unwrap();
        first.join().unwrap().unwrap();
        assert_eq!(
            inner.calls.lock().unwrap().len(),
            1,
            "second caller overran slot"
        );
        assert!(extra.is_err());
        assert_eq!(recorder.requests(), [request(1)]);
        assert_eq!(recorder.responses().len(), 1);
    });
}

#[test]
fn explicit_zero_never_falls_back_to_unlimited() {
    use std::panic::{catch_unwind, AssertUnwindSafe};
    assert_eq!(office_generation_limit(None), usize::MAX);
    for raw in ["", "false", "-1", "18446744073709551616"] {
        assert!(catch_unwind(|| office_generation_limit(Some(raw.as_ref()))).is_err());
    }
    let inner = Probe::default();
    let limit = office_generation_limit(Some("0".as_ref()));
    let recorder = RecordingRuntime::new(&inner).with_generation_limit(limit);
    assert!(catch_unwind(AssertUnwindSafe(|| recorder.generate(&request(1)))).is_err());
    assert!(inner.calls.lock().unwrap().is_empty());
}
