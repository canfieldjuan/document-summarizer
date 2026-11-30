# Offline Doc Sum G1 preflight

This Linux qualification crate implements the synthesis-text worked example from Connect Contracts PR 118. It is a separate Cargo root. The desktop package uses its existing dependency graph. The `connect-proof-runtime` feature exposes the cold framing helper for this adapter.

`Invocation::prepare` takes the actual typed request, existing-instance identity, and a harness evidence sink. It records the logical reservation and produces an unsigned signing request. The sink receives a terminal record under that reservation even when the request binding fails or the proposal is dropped. `preflight_request` consumes the invocation and signed envelope, takes a per-invocation cancellation flag and monotonic deadline, and returns Doc Sum's synchronous result. The caller sets the flag once to cancel.

Only the client owns the physical budget. The worker checks five native tokenizer requests and replies in order. A receipt distinguishes a reservation, a call to Hyper’s send_request method, bytes received and a checked reply. The peer independently establishes arrival. A worker has up to one second to finish cleanup after cancellation or deadline. On expiry the sink records unconfirmed cleanup. The worker cannot write to the sink or obtain another invocation. This grace period is specific to the offline harness.

## Qualification entry points

The `worked` example is the test driver. The synthetic and unprovisioned binaries must come from the same locked sources using the existing client proof's synthetic-key substitution in an isolated copy. The checked-in release anchor remains unprovisioned. No host discovery or service startup is needed.

`peer_proof.py` takes `--client-source` (the clean pinned observer checkout), `--release`, `--synthetic`, `--template` (the existing pinned template), and `--results` (a fresh directory). It exercises the adapter and separately labels the low-level client refusal trials. Each case uses an owned Unix fixture peer. The observer checks lease availability while the driver is still alive and excludes the drain request from its wire transcript. The preflight fixture also has Rust tests at the Doc Sum framing owner and in the client G1 module.

Source review precedes execution. Native build, peer execution, and the Doc Sum owner's combined held-writer capture are separate qualification steps.
