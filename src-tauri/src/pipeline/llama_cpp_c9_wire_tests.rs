use super::*;
use crate::pipeline::SharedRequestEncoder;

fn byte_tokens(text: &str, _: bool) -> Result<Vec<u32>, ModelRuntimeFailure> {
    Ok(text.bytes().map(u32::from).collect())
}

#[test]
fn nested_c9_schema_keeps_required_order_on_both_native_wires() {
    let output = ModelOutputFormat::JsonSchema {
        name: "document_claim_comparisons_v5".into(),
        schema: json!({
            "$defs": {"z": {}, "a": {}},
            "properties": {
                "a": {},
                "z": {"anyOf": [{"properties": {"b": {}, "y": {}}, "required": ["y", "b"]}]}
            },
            "required": ["z", "a"]
        }),
    };
    let request = framing_request(PipelineStage::Verify, output);
    let shared = SharedRequestEncoder::load(byte_tokens)
        .unwrap()
        .completion_bytes(&request, byte_tokens)
        .unwrap();
    let received = capture_native_framed_request(
        FramingPolicy::qualified_fixture([0x51; 32], true),
        &request,
        8192,
        Some(&shared),
    );
    let ending = concat!(
        r#","json_schema":{"$defs":{"a":{},"z":{}},"properties":{"z":{"anyOf":["#,
        r#"{"properties":{"y":{},"b":{}},"required":["y","b"]}]},"a":{}},"required":["z","a"]}}"#,
    );
    assert_eq!(received[6], shared);
    for wire in &received[5..] {
        assert!(
            wire.ends_with(ending.as_bytes()),
            "C9 decoder property order changed at the peer"
        );
    }
}

#[derive(serde::Deserialize)]
struct Case {
    request: ModelRequest,
    standalone: String,
    shared: String,
}

#[test]
#[ignore = "requires the frozen C9 request inventory and independent wire digests"]
fn archived_structured_c9_wire_parity() {
    let input = std::env::var_os("DOC_SUM_C9_WIRE_CASES").expect("frozen C9 cases path required");
    let bytes = fs::read(input).unwrap();
    assert_eq!(
        format!("{:x}", Sha256::digest(&bytes)),
        "8e136a2d2424ba9ecba5150a4136ea77600465b3f853f36b23e66595f6386a55",
        "use the pinned requests and wire digests from scripts/prepare-c9-wire-parity.py"
    );
    let cases: [Case; 30] = serde_json::from_slice(&bytes).unwrap();
    let encoder = SharedRequestEncoder::load(byte_tokens).unwrap();
    let mut refused = Vec::new();
    let mut mismatches = Vec::new();
    for (i, case) in cases.iter().enumerate() {
        assert_eq!(case.request.ordinal as usize, i);
        let shared = match encoder.completion_bytes(&case.request, byte_tokens) {
            Ok(bytes) => bytes,
            Err(error) => {
                refused.push((i, error.code));
                continue;
            }
        };
        let wire = capture_native_framed_request(
            FramingPolicy::qualified_fixture([0x51; 32], true),
            &case.request,
            32768,
            Some(&shared),
        );
        for (label, body, expected) in [
            ("standalone", &wire[5], &case.standalone),
            ("shared", &wire[6], &case.shared),
        ] {
            save_capture(&format!("case-{i}/{label}.raw"), body);
            if format!("{:x}", Sha256::digest(body)) != *expected {
                mismatches.push((i, label));
            }
        }
        assert!(wire[6] == shared, "shared encoder/receiver mismatch at {i}");
    }
    assert!(
        refused.is_empty() && mismatches.is_empty(),
        "refused={} {refused:?}; complete wire mismatches={} {mismatches:?}",
        refused.len(),
        mismatches.len()
    );
}
