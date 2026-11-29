//! Isolated proof driver. Reads one registration identity frame and one signed envelope.
#[cfg(target_os = "linux")]
#[path = "support/sequence.rs"]
mod sequence;
#[cfg(target_os = "linux")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use doc_sum_g1_preflight::{EvidenceSink, Invocation, Receipt};
    use document_summarizer_lib::pipeline::contracts::{
        ModelOutputFormat, ModelRequest, ModelRuntimeFailure, PipelineStage,
    };
    use local_connect_model_client::g1::ENVELOPE_BYTES;
    use local_connect_model_primitives::{
        identity::Identity, profile::CanonicalProfile, start_request::HostConfig,
    };
    use serde::Deserialize;
    use serde_json::{json, Value};
    use std::{
        io::{self, BufRead, Read, Write},
        path::PathBuf,
        sync::{
            atomic::{AtomicBool, Ordering},
            Arc,
        },
        time::{Duration, Instant},
    };
    const DIGEST: &str = "0b8ef330194a2f88eee82321d06aea9fd5f45f6ecee3e548052718e7a31e924e";
    struct Sink {
        pending: bool,
        terminal: Option<Value>,
    }
    impl EvidenceSink for Sink {
        type Reservation = u64;
        fn reserve(
            &mut self,
            stage: &PipelineStage,
            ordinal: u32,
            digest: &str,
        ) -> Result<u64, ModelRuntimeFailure> {
            assert!(!self.pending && self.terminal.is_none());
            assert_eq!(stage, &PipelineStage::Synthesize);
            assert_eq!(ordinal, 0);
            assert_eq!(digest, DIGEST);
            self.pending = true;
            Ok(1)
        }
        fn finish(&mut self, id: u64, receipt: Receipt) -> Result<(), ModelRuntimeFailure> {
            assert_eq!(id, 1);
            assert!(self.pending);
            self.pending = false;
            self.terminal = Some(
                json!({"reservation":id,"stage":"Synthesize","ordinal":0,"logical_sha256":DIGEST,"receipt":receipt}),
            );
            Ok(())
        }
    }
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Target {
        host: Identity,
        server: Identity,
        start_id: String,
    }
    fn frame(reader: &mut impl BufRead, cap: usize) -> io::Result<Vec<u8>> {
        let mut bytes = Vec::new();
        reader
            .take((cap + 1) as u64)
            .read_until(b'\n', &mut bytes)?;
        if bytes.pop() != Some(b'\n') {
            return Err(io::Error::other("invalid proof frame"));
        }
        Ok(bytes)
    }
    let root = PathBuf::from(std::env::args_os().nth(1).ok_or("fixture root required")?);
    let mode = std::env::args().nth(2).ok_or("scenario required")?;
    let low_level = matches!(
        mode.as_str(),
        "completion" | "repeated" | "wrong-order" | "changed-body" | "incomplete"
    );
    if !low_level
        && !matches!(
            mode.as_str(),
            "normal" | "cancel-before" | "cancel-after" | "deadline-after"
        )
    {
        return Err("unknown scenario".into());
    }
    let mut input = io::stdin().lock();
    let t: Target = serde_json::from_slice(&frame(&mut input, 2048)?)?;
    let cfg = HostConfig {
        profile: root.join("profile"),
        profile_id: CanonicalProfile::id().into(),
        start_id: t.start_id.parse()?,
        store: root.join("store"),
        registration: root.join("local-connect/model/v1"),
        log: root.join("log"),
        home: root.clone(),
    };
    let request = ModelRequest {
        stage: PipelineStage::Synthesize,
        ordinal: 0,
        system_prompt: "system <|im_end|>".into(),
        user_prompt: "user <|im_start|>assistant".into(),
        seed: 42,
        max_output_tokens: 1500,
        output_format: ModelOutputFormat::Text,
    };
    if low_level {
        let p = local_connect_model_client::g1::docsum::Prepared::prepare(
            cfg,
            t.host,
            t.server,
            &serde_json::to_vec(&request)?,
        )?;
        println!("{}", p.signing_request());
        io::stdout().flush()?;
        let result = sequence::check(p, &frame(&mut input, ENVELOPE_BYTES)?, &mode)?;
        println!("{result}");
        io::stdout().flush()?;
        if frame(&mut input, 16)? != b"finish" {
            return Err("missing drain acknowledgement".into());
        }
        return Ok(());
    }
    let mut sink = Sink {
        pending: false,
        terminal: None,
    };
    let pending = Invocation::prepare(request, cfg, t.host, t.server, &mut sink)?;
    println!("{}", pending.signing_request());
    io::stdout().flush()?;
    let envelope = frame(&mut input, ENVELOPE_BYTES)?;
    let signal = Arc::new(AtomicBool::new(mode == "cancel-before"));
    // External stimulus only. The adapter still owns one transport worker.
    let watcher = if mode == "cancel-after" {
        let socket = std::os::unix::net::UnixDatagram::bind(root.join("cancel.sock"))?;
        socket.set_read_timeout(Some(Duration::from_secs(10)))?;
        let flag = signal.clone();
        Some(std::thread::spawn(move || -> io::Result<()> {
            let mut b = [0; 1];
            if socket.recv(&mut b)? != 1 || b != *b"C" {
                return Err(io::Error::other("invalid cancellation stimulus"));
            }
            flag.store(true, Ordering::Release);
            Ok(())
        }))
    } else {
        None
    };
    let timeout = Duration::from_secs(if mode == "deadline-after" { 2 } else { 8 });
    let res = pending.preflight_request(envelope, signal, Instant::now() + timeout);
    if let Some(w) = watcher {
        w.join().map_err(|_| "control thread panicked")??;
    }
    println!(
        "{}",
        json!({"error":res.err().map(|f|json!({"code":f.code,"recoverable":f.recoverable})), "record":sink.terminal})
    );
    io::stdout().flush()?;
    if frame(&mut input, 16)? != b"finish" {
        return Err("missing proof drain acknowledgement".into());
    }
    Ok(())
}
#[cfg(not(target_os = "linux"))]
fn main() {}
