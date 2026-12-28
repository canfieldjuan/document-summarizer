// Synthetic transport helper and prompt inputs ported from e12ac4a's framing tests.
// Frozen payloads were captured before extraction, directly from the original wire.
use super::*;
use crate::pipeline::contracts::ModelOutputFormat;
use crate::pipeline::native_request::CompletionResponse;
use serde_json::{json, Value};

#[test]
fn raw_completion_seam_preserves_whitespace() {
    let body =
        br#"{"content":"  ok\n", "tokens_predicted":1, "tokens_evaluated":2, "stop_type":"word"}"#;
    let completed: CompletionResponse = serde_json::from_slice(body).unwrap();
    assert_eq!(completed.validated_content(2, 1).unwrap(), "  ok\n");
}
fn capture_native_framed_request(
    policy: FramingPolicy,
    request: &ModelRequest,
    context_tokens: u32,
    shared_body: Option<&[u8]>,
) -> Vec<Vec<u8>> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let frames = 6 + usize::from(shared_body.is_some());
    let server = thread::spawn(move || {
        let mut wire_bytes = Vec::new();
        for index in 0..frames {
            let deadline = Instant::now() + Duration::from_secs(10);
            let (mut stream, _) = loop {
                match listener.accept() {
                    Ok(peer) => break peer,
                    Err(e)
                        if e.kind() == std::io::ErrorKind::WouldBlock
                            && Instant::now() < deadline =>
                    {
                        thread::sleep(Duration::from_millis(5))
                    }
                    Err(e) => panic!("synthetic capture peer unavailable: {e}"),
                }
            };
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut bytes = Vec::new();
            let (offset, length) = loop {
                let mut b = [0; 4096];
                let n = stream.read(&mut b).unwrap();
                assert!(n > 0);
                bytes.extend_from_slice(&b[..n]);
                if let Some(end) = bytes.windows(4).position(|s| s == b"\r\n\r\n") {
                    let header = String::from_utf8_lossy(&bytes[..end]);
                    assert!(header.starts_with(if index >= 5 {
                        "POST /completion "
                    } else {
                        "POST /tokenize "
                    }));
                    let length = header
                        .lines()
                        .find_map(|l| {
                            l.to_ascii_lowercase()
                                .strip_prefix("content-length: ")
                                .map(|s| s.parse::<usize>().unwrap())
                        })
                        .unwrap();
                    break (end + 4, length);
                }
            };
            while bytes.len() < offset + length {
                let mut b = [0; 4096];
                let n = stream.read(&mut b).unwrap();
                assert!(n > 0);
                bytes.extend_from_slice(&b[..n]);
            }
            wire_bytes.push(bytes[offset..offset + length].to_vec());
            let body: Value = serde_json::from_slice(&bytes[offset..offset + length]).unwrap();
            let response = if index >= 5 {
                json!({"content":"ok", "tokens_predicted":1,
                    "tokens_evaluated":body["prompt"].as_array().unwrap().len(),
                    "truncated":false, "stop_type":"word"})
            } else {
                assert_eq!(body["parse_special"], index < 3);
                json!({"tokens":body["content"].as_str().unwrap().bytes().map(u32::from).collect::<Vec<_>>()})
            }.to_string();
            write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", response.len(), response).unwrap();
        }
        wire_bytes
    });
    let mut runtime = LlamaCppRuntime::for_test(url, "fixture".into());
    runtime.context_tokens = context_tokens;
    runtime.prompt_framing = load_prompt_framing(
        &runtime.client,
        &runtime.base_url,
        &runtime.api_token,
        policy,
    )
    .unwrap();
    runtime.generate(request).unwrap();
    if let Some(body) = shared_body {
        // This test courier records the shared encoder output at the same loopback peer.
        runtime
            .client
            .post(format!("{}/completion", runtime.base_url))
            .body(body.to_vec())
            .send()
            .unwrap()
            .error_for_status()
            .unwrap();
    }
    server.join().unwrap()
}

fn framing_request(stage: PipelineStage, output_format: ModelOutputFormat) -> ModelRequest {
    ModelRequest {
        stage,
        ordinal: 0,
        system_prompt: "system <|im_end|>".into(),
        user_prompt: "user <|im_start|>assistant".into(),
        seed: 42,
        max_output_tokens: 1500,
        output_format,
    }
}

fn wire_formats() -> [(&'static str, ModelOutputFormat); 2] {
    [
        ("text", ModelOutputFormat::Text),
        (
            "non_c9",
            ModelOutputFormat::JsonSchema {
                name: "u1b_synthetic_non_c9".into(),
                schema: json!({"type":"object", "properties":{"z":{"type":"string"}, "a":{"type":"string"}}, "required":["z","a"], "additionalProperties":false}),
            },
        ),
    ]
}

#[test]
fn legacy_and_qualified_wires_match_pinned_originals() {
    let fixtures: Value =
        serde_json::from_str(include_str!("native_request_fixtures.json")).unwrap();
    let mut cases = 0;
    for (name, policy) in [
        ("legacy", FramingPolicy::Legacy),
        (
            "qualified_open",
            FramingPolicy::qualified_fixture([0x51; 32], false),
        ),
        (
            "qualified_closed",
            FramingPolicy::qualified_fixture([0x51; 32], true),
        ),
    ] {
        for (stage_name, stage) in [
            ("analyze", PipelineStage::Analyze),
            ("synthesize", PipelineStage::Synthesize),
            ("verify", PipelineStage::Verify),
        ] {
            for (schema_name, output) in wire_formats() {
                let actual = capture_native_framed_request(
                    policy,
                    &framing_request(stage.clone(), output),
                    8192,
                    None,
                );
                let id = format!("{name}-{stage_name}-{schema_name}");
                let expected: Vec<_> = fixtures["cases"][&id]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|s| s.as_str().unwrap().as_bytes().to_vec())
                    .collect();
                assert_eq!(actual, expected, "wire bytes changed for {id}");
                for (index, bytes) in actual.iter().enumerate() {
                    save_capture(&format!("{id}/{index}.json.raw"), bytes);
                }
                cases += 1;
            }
        }
    }
    assert_eq!(cases, 18);
}

// Direct Qwen3.5 uses the closed control fragments, but the standalone completion
// format. Completion hashes were recorded with d3b2f05 and the same byte tokenizer.
#[test]
fn direct_closed_wires_match_the_9b_reference() {
    use sha2::{Digest, Sha256};
    let fixtures: Value =
        serde_json::from_str(include_str!("native_request_fixtures.json")).unwrap();
    for (stage_name, stage) in [
        ("analyze", PipelineStage::Analyze),
        ("synthesize", PipelineStage::Synthesize),
        ("verify", PipelineStage::Verify),
    ] {
        for (schema_name, output) in wire_formats() {
            let actual = capture_native_framed_request(
                FramingPolicy::DirectClosed,
                &framing_request(stage.clone(), output),
                32_768,
                None,
            );
            let suffix = format!("{stage_name}-{schema_name}");
            let control = &fixtures["cases"][format!("qualified_closed-{suffix}")];
            let completion = match schema_name {
                "text" => "a5e6e16dfa4967723120ceb79707f872a09f4e871829b51c6868edf108dd0324",
                "non_c9" => "83d525a4a9e2087742004cc1f0de3c4e1242b0e5e47b624b3de10c298c94ac5a",
                _ => panic!("missing original 9B capture"),
            };
            assert_eq!(actual.len(), 6);
            for (index, bytes) in actual.iter().enumerate() {
                if index < 5 {
                    assert_eq!(
                        bytes,
                        control[index].as_str().unwrap().as_bytes(),
                        "{suffix}/{index}"
                    );
                } else {
                    assert_eq!(
                        format!("{:x}", Sha256::digest(bytes)),
                        completion,
                        "{suffix}"
                    );
                }
                save_capture(&format!("direct_closed-{suffix}/{index}.json.raw"), bytes);
            }
        }
    }
}

// Expected regular bytes come from the original standalone capture plus the one
// contracted wire delta. The digests were frozen independently in PR 114.
#[test]
fn shared_cuda_profile_and_serialized_requests_disable_prompt_cache() {
    use crate::pipeline::SharedRequestEncoder;
    use sha2::{Digest, Sha256};

    let profile: Value = serde_json::from_slice(native_request::SHARED_PROFILE).unwrap();
    let cuda = profile["tiers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|tier| tier["id"] == "gpu-cuda")
        .unwrap();
    assert!(
        cuda["argv"]
            .as_array()
            .unwrap()
            .iter()
            .any(|arg| arg == "--no-cache-prompt"),
        "selected CUDA profile must disable prompt caching"
    );

    // Byte tokens are the synthetic tokenizer used by the historical capture.
    let byte_tokens = |s: &str| Ok(s.bytes().map(u32::from).collect::<Vec<_>>());
    let literal = |s: &str, special: bool| {
        assert!(
            !special,
            "document and canary content must be tokenized literally"
        );
        byte_tokens(s)
    };
    let encoder = SharedRequestEncoder::load(|s, special| {
        assert!(special);
        byte_tokens(s)
    })
    .unwrap();
    let assert_off = |bytes: &[u8]| {
        let body: Value = serde_json::from_slice(bytes).unwrap();
        assert_eq!(
            body.get("cache_prompt"),
            Some(&Value::Bool(false)),
            "shared request must contain the JSON boolean false"
        );
    };
    let fixtures: Value =
        serde_json::from_str(include_str!("native_request_fixtures.json")).unwrap();
    for (name, stage) in [
        ("analyze", PipelineStage::Analyze),
        ("synthesize", PipelineStage::Synthesize),
        ("verify", PipelineStage::Verify),
    ] {
        for (format, output) in wire_formats() {
            let id = format!("qualified_closed-{name}-{format}");
            let original = fixtures["cases"][&id]
                .as_array()
                .unwrap()
                .last()
                .unwrap()
                .as_str()
                .unwrap();
            let expected =
                original.replacen(r#""cache_prompt":true"#, r#""cache_prompt":false"#, 1);
            let approved_digest = match format {
                "text" => "f3b968744a0fe03ca85776e3b0f5d4e533efca128cd53921be7cfc2f3a9ebccb",
                "non_c9" => "981f2d531e6a1d288bfe3ea7ac8615c4973a9aa01590cb130081724f20e5f081",
                _ => unreachable!(),
            };
            assert_eq!(
                format!("{:x}", Sha256::digest(expected.as_bytes())),
                approved_digest,
                "{id}"
            );
            let bytes = encoder
                .completion_bytes(&framing_request(stage.clone(), output), literal)
                .unwrap();
            assert_off(&bytes);
            assert_eq!(bytes, expected.as_bytes(), "{id}");
            save_capture(&format!("shared/{id}.json.raw"), &bytes);
        }
    }
    // Independent public DS-HOST-CANARY-1 inputs, framed with the frozen byte tokenizer.
    let canary = encoder.canary_bytes(literal).unwrap();
    assert_off(&canary);
    assert_eq!(
        canary,
        include_bytes!("shared_canary_fixture.json.raw").as_slice()
    );
    save_capture("shared/DS-HOST-CANARY-1.json.raw", &canary);
}

#[test]
fn raw_content_and_legacy_final_trim_are_distinct() {
    for (raw, expected) in [("  ok\n", Some("ok")), ("", None), (" \n\t", None)] {
        let body =
            json!({"content":raw,"tokens_predicted":1,"tokens_evaluated":2,"stop_type":"word"})
                .to_string();
        let envelope: CompletionResponse = serde_json::from_str(&body).unwrap();
        assert_eq!(envelope.validated_content(2, 1).unwrap(), raw);
        let result = super::tests::generation_result_for_completion(&body);
        match expected {
            Some(expected) => assert_eq!(result.unwrap().text, expected),
            None => assert_eq!(result.unwrap_err().code, "MODEL_RESPONSE_EMPTY"),
        }
    }
}

#[test]
fn framing_rejects_each_empty_control_fragment_and_preserves_tokenizer_failure() {
    for policy in [
        FramingPolicy::Legacy,
        FramingPolicy::DirectClosed,
        FramingPolicy::qualified_fixture([0x51; 32], false),
        FramingPolicy::qualified_fixture([0x51; 32], true),
    ] {
        for empty in 0..3 {
            let mut index = 0;
            let result = PromptFraming::load(policy, |_, special| {
                assert!(special);
                let tokens = if index == empty { vec![] } else { vec![index] };
                index += 1;
                Ok(tokens)
            });
            let error = result.err().unwrap();
            assert_eq!(
                (
                    error.code.as_str(),
                    error.message.as_str(),
                    error.recoverable
                ),
                (
                    "MODEL_EXECUTION_UNVERIFIED",
                    "Qualified Qwen prompt framing could not be tokenized",
                    false
                )
            );
        }
        let expected = failure("MODEL_RESPONSE_INVALID", "fixture tokenizer failure", true);
        let result = PromptFraming::load(policy, |_, _| Err(expected.clone()));
        assert_eq!(result.err().unwrap(), expected);
    }
}

#[test]
fn bounded_decoder_handles_limits_malformed_and_read_failures() {
    use std::io::{self, Cursor};
    let valid = br#"{"content":"ok","tokens_predicted":1,"tokens_evaluated":2,"stop_type":"eos"}"#;
    for cap in [valid.len() as u64, valid.len() as u64 + 1] {
        let body: CompletionResponse =
            native_request::decode_bounded_json(Cursor::new(valid), cap).unwrap();
        assert_eq!(body.validated_content(2, 1).unwrap(), "ok");
    }
    for cap in [0, valid.len() as u64 - 1] {
        let error =
            native_request::decode_bounded_json::<CompletionResponse>(Cursor::new(valid), cap)
                .err()
                .unwrap();
        assert_eq!(error.code, "MODEL_RESPONSE_TOO_LARGE");
        assert!(error.recoverable);
    }
    for bytes in [
        b"".as_slice(),
        b"{",
        &valid[..valid.len() - 1],
        b"{\"content\":false}",
    ] {
        let error = native_request::decode_bounded_json::<CompletionResponse>(
            Cursor::new(bytes),
            MAX_RESPONSE_BYTES,
        )
        .err()
        .unwrap();
        assert_eq!(error.code, "MODEL_RESPONSE_INVALID");
    }
    struct Broken;
    impl Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("fixture"))
        }
    }
    let error =
        native_request::decode_bounded_json::<CompletionResponse>(Broken, MAX_RESPONSE_BYTES)
            .err()
            .unwrap();
    assert_eq!(
        (error.code.as_str(), error.message.as_str()),
        ("MODEL_RESPONSE_INVALID", "GGUF response could not be read")
    );
}

#[test]
fn cancellation_after_content_tokenization_sends_no_completion() {
    use crate::pipeline::control::CancellationToken;
    for cancel_after in [1, 2] {
        let control = CancellationToken::new();
        let server_control = control.clone();
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        listener.set_nonblocking(true).unwrap();
        let runtime = LlamaCppRuntime::for_test(
            format!("http://{}", listener.local_addr().unwrap()),
            "fixture".into(),
        );
        let server = thread::spawn(move || {
            for index in 1..=cancel_after {
                let deadline = Instant::now() + Duration::from_secs(5);
                let (mut stream, _) = loop {
                    match listener.accept() {
                        Ok(peer) => break peer,
                        Err(e)
                            if e.kind() == std::io::ErrorKind::WouldBlock
                                && Instant::now() < deadline =>
                        {
                            thread::sleep(Duration::from_millis(5))
                        }
                        Err(e) => panic!("synthetic peer missing: {e}"),
                    }
                };
                stream
                    .set_read_timeout(Some(Duration::from_secs(5)))
                    .unwrap();
                let mut bytes = [0; 4096];
                let n = stream.read(&mut bytes).unwrap();
                assert!(bytes[..n].starts_with(b"POST /tokenize "));
                if index == cancel_after {
                    server_control.request();
                }
                let response = r#"{"tokens":[1]}"#;
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    response.len(),
                    response
                )
                .unwrap();
            }
            listener
        });
        let result = runtime.generate_with_control(
            &ModelRequest {
                stage: PipelineStage::Analyze,
                ordinal: 0,
                system_prompt: "system".into(),
                user_prompt: "user".into(),
                seed: 42,
                max_output_tokens: 1,
                output_format: ModelOutputFormat::Text,
            },
            &control,
        );
        assert_eq!(result.unwrap_err().code, "MODEL_REQUEST_CANCELLED");
        let listener = server.join().unwrap();
        assert!(matches!(listener.accept(),Err(e) if e.kind()==std::io::ErrorKind::WouldBlock));
    }
}

#[test]
fn response_results_match_original_typed_errors_and_usage() {
    let fixtures: Value =
        serde_json::from_str(include_str!("native_response_fixtures.json")).unwrap();
    for row in fixtures["responses"].as_array().unwrap() {
        let (actual, mut attempts) = match super::tests::generation_result_for_completion(
            row["input"].as_str().unwrap(),
        ) {
            Ok(response) => (
                json!({"text":response.text,"runtime_id":response.runtime_id,"model_id":response.model_id}),
                response.request_attempts,
            ),
            Err(error) => (
                json!({"code":error.code,"message":error.message,"recoverable":error.recoverable}),
                error.request_attempts,
            ),
        };
        for attempt in &mut attempts {
            attempt.elapsed_milliseconds = 0;
        }
        assert_eq!(actual, row["result"], "result changed for {}", row["input"]);
        assert_eq!(
            serde_json::to_value(attempts).unwrap(),
            row["attempts"],
            "usage changed for {}",
            row["input"]
        );
    }
}

#[test]
fn cache_identity_preserves_legacy_and_separates_qualified_bindings() {
    static LIBRARIES: &[QualifiedRuntimeFile] = &[QualifiedRuntimeFile {
        file_name: "libfixture.so.1",
        digest: "b718f1354f7247312eca086d9a024afe5fa717ddea5adeddd6f12bcf945b2e8c",
    }];
    let config = GgufRuntimeConfig {
        model_path: PathBuf::from("/model.gguf"),
        runtime_parent: PathBuf::from("/runtime"),
        model_digest: "a".repeat(64),
        expected_size_bytes: 1,
        expected_file_identity: FileIdentity {
            device: 1,
            inode: 1,
            size_bytes: 1,
            modified_seconds: 1,
            modified_nanoseconds: 0,
            changed_seconds: 1,
            changed_nanoseconds: 0,
        },
        expected_server_digest: "b".repeat(64),
        expected_runtime_libraries: LIBRARIES,
        context_tokens: 8_192,
        framing_policy: FramingPolicy::Legacy,
    };

    let fixtures: Value =
        serde_json::from_str(include_str!("native_response_fixtures.json")).unwrap();
    let legacy = runtime_cache_key(&config).unwrap();
    assert_eq!(legacy, fixtures["cache_key"].as_str().unwrap());
    let mut keys = std::collections::HashSet::from([legacy]);
    let closed = GgufRuntimeConfig {
        framing_policy: FramingPolicy::DirectClosed,
        ..config.clone()
    };
    assert!(keys.insert(runtime_cache_key(&closed).unwrap()));
    for profile in [[0x51; 32], [0x52; 32]] {
        for disabled in [false, true] {
            let config = GgufRuntimeConfig {
                framing_policy: FramingPolicy::qualified_fixture(profile, disabled),
                ..config.clone()
            };
            let key = runtime_cache_key(&config).unwrap();
            assert_eq!(runtime_cache_key(&config.clone()).unwrap(), key);
            assert!(
                keys.insert(key),
                "different policy/profile reused a native runtime cache key"
            );
        }
    }
}

#[test]
fn response_byte_limits_accept_both_real_caps_and_reject_overread() {
    use std::io::Cursor;
    for cap in [MAX_TOKENIZE_RESPONSE_BYTES, MAX_RESPONSE_BYTES] {
        for length in [cap - 1, cap, cap + 1] {
            let mut bytes = b"{}".to_vec();
            bytes.resize(length as usize, b' ');
            let result = native_request::decode_bounded_json::<Value>(Cursor::new(bytes), cap);
            if length <= cap {
                assert_eq!(result.unwrap(), json!({}));
            } else {
                assert_eq!(result.unwrap_err().code, "MODEL_RESPONSE_TOO_LARGE");
            }
        }
    }
}

// Optional durable qualification receipt; no production path reads this variable.
fn save_capture(name: &str, bytes: &[u8]) {
    let Some(root) = std::env::var_os("DOC_SUM_U1B_WIRE_CAPTURE") else {
        return;
    };
    let path = PathBuf::from(root).join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .unwrap()
        .write_all(bytes)
        .unwrap();
}

#[test]
fn public_g1_preflight_reuses_the_native_wire_rows_and_capacity_boundary() {
    let request = framing_request(PipelineStage::Synthesize, ModelOutputFormat::Text);
    let vectors: serde_json::Value =
        serde_json::from_str(include_str!("native_request_fixtures.json")).unwrap();
    let recorded = &vectors["cases"]["qualified_closed-synthesize-text"];
    let mut rows = Vec::new();
    let mut exchange = |body: Vec<u8>| {
        let parsed: serde_json::Value = serde_json::from_slice(&body).unwrap();
        let response = serde_json::to_vec(
            &serde_json::json!({"tokens": parsed["content"].as_str().unwrap().as_bytes()}),
        )
        .unwrap();
        rows.push(String::from_utf8(body).unwrap());
        Ok(response)
    };
    assert_eq!(
        native_request::SharedRequestEncoder::cold_preflight(&request, 2154, &mut exchange)
            .unwrap(),
        142
    );
    assert_eq!(rows.len(), 5);
    for (row, expected) in rows.iter().zip(recorded.as_array().unwrap()) {
        assert_eq!(row, expected.as_str().unwrap());
    }
    assert_eq!(
        native_request::check_preflight_capacity(142, 1500, 2153)
            .unwrap_err()
            .code,
        "MODEL_CONTEXT_EXCEEDED"
    );
    let bad = native_request::SharedRequestEncoder::cold_preflight(&request, 32768, |_| {
        Ok(br#"{"tokens":[-1]}"#.to_vec())
    })
    .unwrap_err();
    assert_eq!(bad.code, "MODEL_RESPONSE_INVALID");
}

#[path = "llama_cpp_c9_wire_tests.rs"]
mod c9;
