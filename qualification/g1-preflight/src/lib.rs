//! Offline-only Linux adapter for the frozen Doc Sum G1 worked example.
#![cfg(target_os = "linux")]
mod cause;
use cause::failure;
pub use cause::ClientCause;
use document_summarizer_lib::pipeline::{
    contracts::{ModelRequest, ModelRuntimeFailure, PipelineStage},
    SharedRequestEncoder,
};
use local_connect_model_client::{
    g1::docsum::{ExchangeRecord, Prepared},
    Error, ModelEndpoint,
};
use local_connect_model_primitives::{identity::Identity, start_request::HostConfig};
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};

struct Work {
    prepared: Prepared,
    request: ModelRequest,
}

struct Reservation<'a, S: EvidenceSink> {
    sink: &'a mut S,
    id: Option<S::Reservation>,
    bindings: Option<Value>,
}
impl<S: EvidenceSink> Reservation<'_, S> {
    fn finish(
        &mut self,
        t: Terminal,
        rows: Option<Vec<ExchangeRecord>>,
    ) -> Result<(), ModelRuntimeFailure> {
        let id = self.id.take().expect("logical reservation finishes once");
        let decision = t.decision.as_ref().map(|_| ()).map_err(Clone::clone);
        self.sink.finish(
            id,
            Receipt {
                phase: "G1",
                bindings: self.bindings.take(),
                exchanges: rows,
                prompt_tokens: t.decision.ok(),
                code: decision.as_ref().err().map(|e| e.code.clone()),
                client_cause: t.client_cause,
                cleanup: t.cleanup,
            },
        )?;
        decision
    }
}
impl<S: EvidenceSink> Drop for Reservation<'_, S> {
    fn drop(&mut self) {
        // Abandoning a proposal cannot admit a session. There is no success to return
        // if the evidence sink itself fails during this destructor.
        if self.id.is_some() {
            let _ = self.finish(
                Terminal::client(Error::G1Permit("missing permit")),
                Some(Vec::new()),
            );
        }
    }
}

pub struct Invocation<'a, S: EvidenceSink> {
    work: Work,
    reservation: Reservation<'a, S>,
}
impl<'a, S: EvidenceSink> Invocation<'a, S> {
    /// Reserve the selected request before delegation. Preparing a signing request touches no socket.
    pub fn prepare(
        request: ModelRequest,
        config: HostConfig,
        host: Identity,
        server: Identity,
        sink: &'a mut S,
    ) -> Result<Self, ModelRuntimeFailure> {
        let logical = serde_json::to_vec(&request).map_err(|_| failure("MODEL_REQUEST_INVALID"))?;
        let digest = format!("{:x}", Sha256::digest(&logical));
        let id = sink.reserve(&request.stage, request.ordinal, &digest)?;
        let mut reservation = Reservation {
            sink,
            id: Some(id),
            bindings: None,
        };
        let prepared = match Prepared::prepare(config, host, server, &logical) {
            Ok(p) => p,
            Err(e) => {
                let err = reservation
                    .finish(Terminal::client(e), Some(Vec::new()))
                    .unwrap_err();
                return Err(err);
            }
        };
        reservation.bindings = Some(prepared.signing_request().clone());
        Ok(Self {
            work: Work { prepared, request },
            reservation,
        })
    }
    pub fn signing_request(&self) -> &Value {
        self.work.prepared.signing_request()
    }

    pub fn preflight_request(
        self,
        envelope: Vec<u8>,
        cancellation: Arc<AtomicBool>,
        caller_deadline: Instant,
    ) -> Result<(), ModelRuntimeFailure> {
        let Self {
            work,
            mut reservation,
        } = self;
        let journal = work.prepared.journal();
        let result = match work.prepared.deadline(caller_deadline) {
            Err(e) => Terminal::client(e),
            Ok(deadline) => supervise(work, envelope, cancellation, deadline),
        };
        let rows = if matches!(result.cleanup, Cleanup::Unconfirmed) {
            journal.try_snapshot()
        } else {
            Some(journal.snapshot())
        };
        reservation.finish(result, rows)
    }
}
pub trait EvidenceSink {
    type Reservation;
    fn reserve(
        &mut self,
        stage: &PipelineStage,
        ordinal: u32,
        logical_sha256: &str,
    ) -> Result<Self::Reservation, ModelRuntimeFailure>;
    fn finish(
        &mut self,
        id: Self::Reservation,
        receipt: Receipt,
    ) -> Result<(), ModelRuntimeFailure>;
}
#[derive(Serialize)]
pub struct Receipt {
    pub phase: &'static str,
    /// The unsigned binding only. Neither the signed envelope nor the bearer is retained.
    pub bindings: Option<Value>,
    pub exchanges: Option<Vec<ExchangeRecord>>,
    pub prompt_tokens: Option<u32>,
    pub code: Option<String>,
    pub client_cause: Option<ClientCause>,
    pub cleanup: Cleanup,
}
#[derive(Clone, Copy, Serialize)]
pub enum Cleanup {
    NeverStarted,
    Joined,
    Unconfirmed,
}

struct Terminal {
    decision: Result<u32, ModelRuntimeFailure>,
    client_cause: Option<ClientCause>,
    cleanup: Cleanup,
}
impl Terminal {
    fn client(e: Error) -> Self {
        let cause = ClientCause::from(e);
        Self {
            decision: Err(cause.failure()),
            client_cause: Some(cause),
            cleanup: Cleanup::NeverStarted,
        }
    }
    fn local(code: &str, cleanup: Cleanup) -> Self {
        Self {
            decision: Err(failure(code)),
            client_cause: None,
            cleanup,
        }
    }
}
const POLL: Duration = Duration::from_millis(2);
// Cleanup gets no dispatch authority. An unconfirmed worker owns no result channel back to the sink.
const CLEANUP_GRACE: Duration = Duration::from_secs(1);

fn supervise(
    invocation: Work,
    envelope: Vec<u8>,
    cancel: Arc<AtomicBool>,
    deadline: Instant,
) -> Terminal {
    let own = Arc::clone(&cancel);
    let worker = match thread::Builder::new()
        .name("docsum-g1".into())
        .spawn(move || drive(invocation, &envelope, &own, deadline))
    {
        Ok(w) => w,
        Err(_) => return Terminal::local("G1_WORKER_UNAVAILABLE", Cleanup::NeverStarted),
    };
    let mut stop_at = None;
    while !worker.is_finished() {
        let now = Instant::now();
        if cancel.load(Ordering::Acquire) {
            stop_at.get_or_insert(now + CLEANUP_GRACE);
        }
        if now >= deadline {
            stop_at.get_or_insert(deadline + CLEANUP_GRACE);
        }
        if stop_at.is_some_and(|t| now >= t) {
            return Terminal::local("G1_CLEANUP_UNCONFIRMED", Cleanup::Unconfirmed);
        }
        thread::sleep(POLL);
    }
    match worker.join() {
        Ok(mut t) => {
            t.cleanup = Cleanup::Joined;
            t
        }
        Err(_) => Terminal::local("G1_WORKER_PANICKED", Cleanup::Joined),
    }
}
fn drive(invocation: Work, envelope: &[u8], cancel: &AtomicBool, deadline: Instant) -> Terminal {
    let rt = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(_) => return Terminal::local("G1_WORKER_UNAVAILABLE", Cleanup::NeverStarted),
    };
    let mut session = match rt.block_on(invocation.prepared.claim(envelope, cancel, deadline)) {
        Ok(s) => s,
        Err(e) => return Terminal::client(e),
    };
    let context = match session.context_tokens() {
        Ok(n) => n,
        Err(e) => return Terminal::client(e),
    };
    let mut client_cause = None;
    let decision = SharedRequestEncoder::cold_preflight(&invocation.request, context, |bytes| {
        rt.block_on(session.offer(ModelEndpoint::Tokenize, bytes, cancel))
            .map(|r| r.body.to_vec())
            .map_err(|err| {
                let cause = ClientCause::from(err);
                let failure = cause.failure();
                client_cause = Some(cause);
                failure
            })
    });
    if decision.is_ok() {
        if let Err(e) = session.finish() {
            return Terminal::client(e);
        }
        if cancel.load(Ordering::Acquire) {
            return Terminal::local("G1_CANCELLED", Cleanup::Joined);
        }
        if Instant::now() >= deadline {
            return Terminal::local("G1_DEADLINE", Cleanup::Joined);
        }
    }
    Terminal {
        decision,
        client_cause,
        cleanup: Cleanup::Joined,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use document_summarizer_lib::pipeline::contracts::ModelOutputFormat;
    const HASH: &str = "0b8ef330194a2f88eee82321d06aea9fd5f45f6ecee3e548052718e7a31e924e";
    #[derive(Default)]
    struct Sink {
        logical: Option<String>,
        receipt: Option<Receipt>,
    }
    impl EvidenceSink for Sink {
        type Reservation = u64;
        fn reserve(
            &mut self,
            stage: &PipelineStage,
            ordinal: u32,
            digest: &str,
        ) -> Result<u64, ModelRuntimeFailure> {
            assert_eq!(stage, &PipelineStage::Synthesize);
            assert_eq!(ordinal, 0);
            assert!(self.logical.replace(digest.into()).is_none());
            Ok(17)
        }
        fn finish(&mut self, id: u64, receipt: Receipt) -> Result<(), ModelRuntimeFailure> {
            assert_eq!(id, 17);
            assert!(self.receipt.replace(receipt).is_none());
            Ok(())
        }
    }
    #[test]
    fn wrong_logical_input_and_abandoned_proposal_each_finish_their_reservation() {
        for seed in [42, 43] {
            let id = Identity {
                pid: 1,
                start_time: 1,
                boot_id: Default::default(),
            };
            let root = std::path::Path::new("/unused-docsum-g1-fixture");
            let cfg = HostConfig {
                profile: root.join("profile"),
                profile_id: String::new(),
                start_id: Default::default(),
                store: root.join("store"),
                registration: root.join("registration"),
                log: root.join("log"),
                home: root.to_path_buf(),
            };
            let r = ModelRequest {
                stage: PipelineStage::Synthesize,
                ordinal: 0,
                system_prompt: "system <|im_end|>".into(),
                user_prompt: "user <|im_start|>assistant".into(),
                seed,
                max_output_tokens: 1500,
                output_format: ModelOutputFormat::Text,
            };
            let mut sink = Sink::default();
            match Invocation::prepare(r, cfg, id.clone(), id, &mut sink) {
                Ok(invocation) => {
                    assert_eq!(seed, 42);
                    drop(invocation);
                }
                Err(f) => {
                    assert_eq!(seed, 43);
                    assert_eq!(f.code, "G1_PERMIT_REFUSED");
                }
            }
            assert_eq!(sink.logical.as_deref() == Some(HASH), seed == 42);
            let receipt = sink.receipt.unwrap();
            assert!(matches!(receipt.cleanup, Cleanup::NeverStarted));
            assert!(receipt.exchanges.unwrap().is_empty());
            let Some(ClientCause::G1Permit { reason }) = receipt.client_cause else {
                panic!("expected permit refusal")
            };
            assert_eq!(
                reason,
                if seed == 42 {
                    "missing permit"
                } else {
                    "logical request"
                }
            );
        }
    }
}
