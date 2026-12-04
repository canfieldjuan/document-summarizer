//! One public, synthetic cold preflight through the held writer's reservation owner.
#[cfg(target_os = "linux")]
use document_summarizer_lib::pipeline;
#[cfg(target_os = "linux")]
#[allow(dead_code)]
#[path = "../../../src-tauri/tests/support/live_runtime.rs"]
mod live_runtime;

#[cfg(target_os = "linux")]
#[path = "support/protocol.rs"]
mod protocol;
#[cfg(target_os = "linux")]
#[path = "support/writer_row.rs"]
mod writer_row;

#[cfg(target_os = "linux")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use doc_sum_g1_preflight::Invocation;
    use local_connect_model_client::g1::ENVELOPE_BYTES;
    use local_connect_model_primitives::{profile::CanonicalProfile, start_request::HostConfig};
    use pipeline::contracts::ModelRequest;
    use protocol::{finish, frame, Target};
    use serde_json::json;
    use std::{
        io::{self, Write},
        path::PathBuf,
        sync::{atomic::AtomicBool, Arc},
        time::{Duration, Instant},
    };
    use writer_row::{failure, WriterRow};

    let root = PathBuf::from(std::env::args_os().nth(1).ok_or("fixture root required")?);
    let mut input = io::stdin().lock();
    let target: Target = serde_json::from_slice(&frame(&mut input, 2048)?)?;
    let cfg = HostConfig {
        profile: root.join("profile"),
        profile_id: CanonicalProfile::id().into(),
        start_id: target.start_id.parse()?,
        store: root.join("store"),
        registration: root.join("local-connect/model/v1"),
        log: root.join("log"),
        home: root,
    };
    let request: ModelRequest = serde_json::from_slice(include_bytes!(
        "support/qualified_closed-synthesize-text.json"
    ))?;
    let budget = live_runtime::QualificationBudget::single_writer_preflight(&request)?;
    let decision = budget.preflight_reserved(&request, |selected, id, row| {
        let mut sink = WriterRow {
            id,
            pending: Some(row),
        };
        let pending =
            Invocation::prepare(selected.clone(), cfg, target.host, target.server, &mut sink)?;
        println!("{}", pending.signing_request());
        io::stdout()
            .flush()
            .map_err(|_| failure("QUALIFICATION_SIGNER_IO"))?;
        let envelope =
            frame(&mut input, ENVELOPE_BYTES).map_err(|_| failure("QUALIFICATION_SIGNER_IO"))?;
        pending.preflight_request(
            envelope,
            Arc::new(AtomicBool::new(false)),
            Instant::now() + Duration::from_secs(8),
        )
    });
    let mut writer = budget.observation();
    // The observer frame carries the writer row once, alongside its budget counters.
    let preflights = writer
        .as_object_mut()
        .expect("budget observation")
        .remove("preflights")
        .expect("writer preflight rows");
    println!(
        "{}",
        json!({"error":decision.err().map(|e| json!({"code":e.code,"recoverable":e.recoverable})),
        "record":preflights[0], "writer":writer})
    );
    io::stdout().flush()?;
    finish(&mut input)?;
    Ok(())
}
#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::{
        live_runtime::QualificationBudget, pipeline::contracts::ModelRequest, writer_row::failure,
    };
    #[test]
    fn writer_records_a_capacity_refusal_and_keeps_the_single_preflight_spent() {
        let r: ModelRequest = serde_json::from_slice(include_bytes!(
            "support/qualified_closed-synthesize-text.json"
        ))
        .unwrap();
        let budget = QualificationBudget::single_writer_preflight(&r).unwrap();
        let res = budget.preflight_reserved(&r, |_, id, row| {
            row["reservation"] = id.into();
            Err(failure("MODEL_CONTEXT_EXCEEDED"))
        });
        assert_eq!(res.unwrap_err().code, "MODEL_CONTEXT_EXCEEDED");
        let state = budget.observation();
        assert_eq!(state["completion_limit"], 0);
        assert_eq!(state["preflights"][0]["decision"], "MODEL_CONTEXT_EXCEEDED");
        assert_eq!(state["preflights"][0]["reservation"], 1);
        assert!(state["stopped"].is_null());
        assert_eq!(
            budget
                .preflight_reserved(&r, |_, _, _| panic!("second send"))
                .unwrap_err()
                .code,
            "QUALIFICATION_PREFLIGHT_CEILING"
        );
        assert_eq!(budget.observation()["delegated_preflights"], 1);
    }
}

#[cfg(all(test, target_os = "linux"))]
#[test]
fn selection_is_bound_to_the_frozen_request_before_the_peer_can_run() {
    use live_runtime::QualificationBudget;
    use pipeline::contracts::ModelRequest;
    let request: ModelRequest = serde_json::from_slice(include_bytes!(
        "support/qualified_closed-synthesize-text.json"
    ))
    .unwrap();
    let budget = QualificationBudget::single_writer_preflight(&request).unwrap();
    let mut other = request;
    other.ordinal += 1;
    let err = budget
        .preflight_reserved(&other, |_, _, _| panic!("unplanned request delegated"))
        .unwrap_err();
    assert_eq!(err.code, "QUALIFICATION_REQUEST_CHANGED");
    let state = budget.observation();
    assert_eq!(state["stopped"], err.code);
    assert_eq!(state["delegated_preflights"], 0);
}
