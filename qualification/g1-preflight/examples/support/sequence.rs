//! Negative client-layer offers for the observer. The application adapter has no endpoint argument.
use local_connect_model_client::{g1::docsum::Prepared, Error, ModelEndpoint};
use serde_json::{json, Value};
use std::{
    sync::atomic::AtomicBool,
    time::{Duration, Instant},
};
pub fn check(
    pending: Prepared,
    envelope: &[u8],
    mode: &str,
) -> Result<Value, Box<dyn std::error::Error>> {
    let fixtures: Value = serde_json::from_str(include_str!(
        "../../../../src-tauri/src/pipeline/native_request_fixtures.json"
    ))?;
    let rows = &fixtures["cases"]["qualified_closed-synthesize-text"];
    let body = |i: usize| {
        rows[i]
            .as_str()
            .expect("frozen public body")
            .as_bytes()
            .to_vec()
    };
    let journal = pending.journal();
    let until = pending.deadline(Instant::now() + Duration::from_secs(8))?;
    let cancel = AtomicBool::new(false);
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let mut session = rt.block_on(pending.claim(envelope, &cancel, until))?;
    let captured = match mode {
        "incomplete" => {
            rt.block_on(session.offer(ModelEndpoint::Tokenize, body(0), &cancel))?;
            assert!(matches!(session.finish(), Err(Error::G1Step)));
            json!({"refusal":"G1Step","consumed":true})
        }
        "completion" | "repeated" | "wrong-order" | "changed-body" => {
            let mut bytes = body(0);
            let op = match mode {
                "repeated" => {
                    rt.block_on(session.offer(ModelEndpoint::Tokenize, body(0), &cancel))?;
                    ModelEndpoint::Tokenize
                }
                "wrong-order" => {
                    bytes = body(1);
                    ModelEndpoint::Tokenize
                }
                "changed-body" => {
                    bytes.push(b' ');
                    ModelEndpoint::Tokenize
                }
                _ => ModelEndpoint::Completion,
            };
            let err = rt
                .block_on(session.offer(op, bytes, &cancel))
                .err()
                .expect("unexpected accepted offer");
            let tag = match (mode, err) {
                ("completion", Error::G1CompletionForbidden) => "G1CompletionForbidden",
                ("repeated" | "wrong-order" | "changed-body", Error::G1Step) => "G1Step",
                (_, other) => return Err(other.into()),
            };
            assert!(matches!(
                rt.block_on(session.offer(ModelEndpoint::Tokenize, body(0), &cancel)),
                Err(Error::SessionSpent)
            ));
            json!({"refusal":tag,"reuse":"SessionSpent"})
        }
        _ => return Err("unknown client sequence".into()),
    };
    Ok(json!({"client_trial":captured,"exchanges":journal.snapshot()}))
}
