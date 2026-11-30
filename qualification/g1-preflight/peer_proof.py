"""Independent observer for the public worked example. Requires separately authorized binaries."""
import argparse
from contextlib import ExitStack
import importlib.util
import json
import os
from pathlib import Path
import socket
import subprocess
import tempfile
import time
import tomllib

HERE = Path(__file__).resolve().parent
CLIENT_TRIALS = ("completion", "repeated", "wrong-order", "changed-body", "incomplete")
CASES = ("cold", "release-key", "old-annex", "oversized-identity", "changed-reply", "wrong-status",
         "cancel-before", "cancel-after", "deadline-after", "disconnect", "socket-gone") + CLIENT_TRIALS


def check_observed_attempts(exchanges, observed):
    attempted = [row for row in exchanges if row["http_send_attempted"]]
    assert [row["request_sha256"] for row in attempted] == [row["sha256"] for row in observed], (
        "HTTP attempt digests differ from peer captures")
    return attempted


def run(peer, client, template, case, result):
    with ExitStack() as stack:
        root = Path(stack.enter_context(tempfile.TemporaryDirectory(prefix="docsum-g1-")))
        raw_dir = peer.HERE / "fixtures/native-wire"
        bodies = [(raw_dir / f"{n:03}.json.raw").read_bytes() for n in range(54, 59)]
        replies = [peer.compact({"tokens": list(json.loads(row)["content"].encode())}) for row in bodies]
        sequence = [peer.wire(reply) for reply in replies]
        if case == "changed-reply":
            sequence[2] = peer.wire(b'{"tokens":[-1]}')
        if case == "wrong-status":
            sequence[2] = peer.wire(replies[2], "201 Created")
        if case == "disconnect":
            sequence[0] = {"wire": []}
        held = case in ("cancel-after", "deadline-after")
        reg, sock, target, gate = peer.setup_peer(stack, root, template,
            tokenizer_sequence=sequence, hold_tokenizer_reply=held, oversized_models=case == "oversized-identity")
        mode = case if case in ("cancel-before", "cancel-after", "deadline-after") + CLIENT_TRIALS else "normal"
        proc = peer.owned(stack, [str(client), str(root), mode], stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        proposal = peer.request_reply(proc, peer.compact(target))
        assert not (root / "accepted.txt").exists() and not (reg / "clients.lock").exists()
        legacy = peer.frozen_claims(client, target, sock, proposal["challenge"])
        substituted = dict(proposal, limits=legacy["limits"], annex_sha256=legacy["annex_sha256"])
        try:
            peer.sign_docsum_proposal(client, target, sock, substituted)
        except ValueError:
            pass
        else:
            raise AssertionError("signer accepted the old numeric annex")
        envelope = (peer.make_permit(substituted, "valid") if case == "old-annex"
                    else peer.sign_docsum_proposal(client, target, sock, proposal))
        observer_socket = sock
        if case == "socket-gone":
            # Withhold the fixture address from connect(), keeping the peer alive for the barrier.
            observer_socket = sock.rename(sock.with_name("observer.sock"))
        peer.send_line(proc, envelope)
        if held:
            until = time.monotonic() + 2
            while len(peer.capture(root)) < 3:
                if time.monotonic() >= until or proc.poll() is not None:
                    raise AssertionError("first tokenizer body did not reach the peer")
                time.sleep(.002)
            if case == "cancel-after":
                with socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM) as signal:
                    signal.sendto(b'C', str(root / "cancel.sock"))
        received = peer.read_reply(proc)
        if held:
            os.write(gate, b'R')
        peer.barrier(observer_socket)
        capture = peer.capture(root)
        pids = [json.loads(x) for x in (root / "pids.jsonl").read_text().splitlines()]
        assert pids[-1] == os.getpid() and pids[:-1] == [proc.pid] * len(capture)
        observed = [{"method": row["method"], "path": row["path"],
                     "sha256": peer.sha(bytes(row["body"])), "authenticated": row["authorized"]} for row in capture]
        lease = None
        if (reg / "clients.lock").exists():
            with (reg / "clients.lock").open("rb") as lock:
                lease = peer.probe_lease(lock, reg / "clients.lock", "after-return-before-exit")
        peer.send_line(proc, b"finish")
        assert proc.wait(3) == 0
        result.write_text(json.dumps({"scenario": case, "received": received, "observer": observed,
                                     "lease": lease}, indent=2) + "\n")
        assert lease is None or lease["exclusive"] == 0
        if case in CLIENT_TRIALS:
            count = 3 if case in ("repeated", "incomplete") else 2
            assert [r["path"] for r in observed] == (["/v1/models", "/props", "/tokenize"])[:count]
            assert [r["sha256"] for r in observed] == [peer.sha(b) for b in ([b"", b"", bodies[0]])[:count]]
            assert all(r["authenticated"] for r in observed)
            check_observed_attempts(received["exchanges"], observed)
            trial = received["client_trial"]
            assert trial["refusal"] == ("G1CompletionForbidden" if case == "completion" else "G1Step")
            assert trial.get("consumed") is True if case == "incomplete" else trial["reuse"] == "SessionSpent"
            return
        receipt = received["record"]["receipt"]
        assert received["record"]["reservation"] == 1 and receipt["cleanup"] == "Joined"
        count = {"cold": 7, "oversized-identity": 1, "changed-reply": 5, "wrong-status": 5,
                 "cancel-after": 3, "deadline-after": 3, "disconnect": 3}.get(case, 0)
        paths = ["/v1/models", "/props"] + ["/tokenize"] * 5
        assert [x["path"] for x in observed] == paths[:count]
        assert [x["method"] for x in observed] == (["GET", "GET"] + ["POST"] * 5)[:count]
        assert [x["sha256"] for x in observed] == [peer.sha(x) for x in ([b"", b""] + bodies)[:count]]
        assert all(row["authenticated"] for row in observed)
        attempted = check_observed_attempts(receipt["exchanges"], observed)
        assert receipt["bindings"] == proposal
        if case == "socket-gone":
            row, = receipt["exchanges"]
            assert row["operation"] == "verify_models" and row["http_send_attempted"] is False
            assert row["status"] is None and row["response_sha256"] is None and row["received_octets"] == 0
            assert lease is not None
        if case == "cold":
            assert received["error"] is None and receipt["prompt_tokens"] == 142
            assert receipt["client_cause"] is None and receipt["code"] is None
            rows = attempted[2:]
            assert [r["response_sha256"] for r in rows] == [peer.sha(b) for b in replies]
            assert [r["checked_input_tokens"] for r in rows] == [19, 28, 52, 17, 26]
            assert sum(r["received_octets"] for r in rows) == 583
            assert sum(r["request_octets"] for r in rows) == 528
            assert all(r["received_octets"] > 0 for r in attempted[:2])
        else:
            code, cause = {
                "oversized-identity": ("G1_TRANSPORT_FAILED", "ExchangeFailed"),
                "release-key": ("G1_PERMIT_REFUSED", "G1Permit"), "old-annex": ("G1_PERMIT_REFUSED", "G1Permit"),
                "changed-reply": ("G1_CHECKER_FAILED", "G1Checker"), "wrong-status": ("G1_CHECKER_FAILED", "G1Checker"),
                "cancel-before": ("G1_CANCELLED", "ExchangeCancelled"), "cancel-after": ("G1_CANCELLED", "ExchangeCancelled"),
                "deadline-after": ("G1_DEADLINE", "ExchangeDeadline"), "disconnect": ("G1_TRANSPORT_FAILED", "ExchangeFailed"),
                "socket-gone": ("G1_TRANSPORT_FAILED", "Io"),
            }[case]
            assert received["error"] == {"code": code, "recoverable": False} and receipt["code"] == code
            assert receipt["client_cause"]["type"] == cause
            if case in ("cancel-before", "cancel-after", "deadline-after", "disconnect", "oversized-identity"):
                assert receipt["client_cause"]["delivery_unknown"] is (case != "cancel-before")
            else:
                assert "delivery_unknown" not in receipt["client_cause"]
            if case in ("changed-reply", "wrong-status"):
                assert attempted[-1]["received_octets"] == (len(b'{"tokens":[-1]}') if case == "changed-reply" else len(replies[2]))
                assert attempted[-1]["checked_input_tokens"] is None


def main():
    parser = argparse.ArgumentParser()
    for name in ("client-source", "synthetic", "release", "template", "results"):
        parser.add_argument("--" + name, required=True, type=Path)
    args = parser.parse_args()
    if not __debug__:
        parser.error("observer assertions require a non-optimized Python interpreter")
    os.umask(0o077)
    pin = tomllib.loads((HERE / "Cargo.toml").read_text())["dependencies"]["local-connect-model-client"]["rev"]
    actual = subprocess.check_output(["git", "-C", args.client_source, "rev-parse", "HEAD"], text=True).strip()
    if actual != pin or subprocess.check_output(["git", "-C", args.client_source, "status", "--porcelain"]):
        raise SystemExit("observer requires the clean pinned client checkout")
    module = args.client_source / "crates/model-client/tests/g1_peer_proof.py"
    spec = importlib.util.spec_from_file_location("g1_peer", module)
    peer = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(peer)
    args.results.mkdir(mode=0o700, exist_ok=False)
    for case in CASES:
        run(peer, args.release if case == "release-key" else args.synthetic,
            args.template.read_bytes(), case, args.results / (case + ".json"))


if __name__ == "__main__":
    main()
