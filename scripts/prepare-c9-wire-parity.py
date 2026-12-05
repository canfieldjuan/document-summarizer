"""Prepare the offline C9 wire test from immutable archive records.

Run with the gateway-restored directory, the handoff's offline-evidence.json,
and a fresh private output directory. Set DOC_SUM_C9_WIRE_CASES to the resulting
cases.json and run the ignored archived_structured_c9_wire_parity Rust test.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def checked_json(path, expected):
    data = path.read_bytes()
    if sha256(data) != expected:
        raise ValueError(f"Digest mismatch for {path.name}")
    return json.loads(data)


def compact(value):
    return json.dumps(value, ensure_ascii=False, separators=(",", ":"), allow_nan=False).encode()


def prepare(archive, handoff, output):
    pins = checked_json(
        archive / "receipt.json",
        "54977626b64ee78505f49d26e07b99c2d1e5655bcba8c67fc0eb11bc61e3cd47",
    )["artifacts"]
    refs = checked_json(handoff, "80c5124f7acd731a9149c04ffbead4504579f7207c04607864ae4768202b19e5")
    references = {row["alias"]: row["decoder_schema_sha256"] for row in refs["c9_saved_decoder_strings"]}
    framing = Path(__file__).resolve().parents[1] / "src-tauri/src/pipeline/native_request_fixtures.json"
    controls = checked_json(framing, "529574b1a65bb0ea26d254178f3ce5af715fd0078b8018e4a7109f01ae2126d5")
    wire = [json.loads(body) for body in controls["cases"]["qualified_closed-verify-text"]]
    vectors = []
    for ordinal in range(30):
        alias = f"request-{ordinal}"
        name = f"{alias}.json"
        captured = checked_json(archive / name, pins[name])
        plan = f"planned-{ordinal}.json"
        if captured != checked_json(archive / plan, pins[plan]) or captured["ordinal"] != ordinal:
            raise ValueError(f"Plan and captured request differ at {ordinal}")
        schema = captured["decoder_schema_json"].encode()
        if sha256(schema) != references[alias]:
            raise ValueError(f"Historical decoder bytes differ at {ordinal}")

        request = {k: captured[k] for k in ("stage", "ordinal", "system_prompt", "user_prompt", "seed", "max_output_tokens")}
        request["output_format"] = {"JsonSchema": {"name": captured["schema_name"], "schema": captured["schema"]}}
        # The frozen peer tokenizes each UTF-8 byte as a token. Compose only its
        # three recorded control fragments with the two original prompt fields.
        prompt = (wire[0]["content"] + request["system_prompt"] + wire[1]["content"]
                  + request["user_prompt"] + wire[2]["content"]).encode()
        envelope = dict(wire[-1], prompt=list(prompt), seed=request["seed"], n_predict=request["max_output_tokens"])
        case = {"request": request}
        for route, cache in (("standalone", True), ("shared", False)):
            envelope["cache_prompt"] = cache
            # The archived schema is already serialized. Never round-trip it through a map.
            body = compact(envelope)[:-1] + b',"json_schema":' + schema + b'}'
            case[route] = sha256(body)
        vectors.append(case)
    output.mkdir(mode=0o700)
    with (output / "cases.json").open("xb") as stream:
        stream.write(compact(vectors))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("handoff", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    os.umask(0o077)
    prepare(args.archive, args.handoff, args.output)
