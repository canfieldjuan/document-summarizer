# Document Summarizer

A local-first Tauri desktop application that records the source file's path and
identity without copying the PDF, persists pipeline artifacts and results on the
workstation, preserves page provenance, and produces summaries with page-linked
exact source excerpts through the selected inference runtime. The application
also provides the optional local Connect `document.summarize` capability to
installations with an active Connect entitlement while remaining usable on its
own.

Keep the source file readable until parsing completes. Moving, deleting, or
disconnecting it during that interval stops the run because the application
reopens the recorded path instead of maintaining a private PDF copy.

## Inference runtime

The application can use the authenticated Local Inference Gateway for
`document.summary.step@1`. Here, “Local Inference Gateway” is the service name,
not a network-locality guarantee: its administrator-configured HTTPS origin may
be outside this workstation. When selected, the application sends that origin
the complete document-derived model prompts for analysis, synthesis, and
verification. Those prompts can contain extracted document text, selected
source excerpts, task instructions, and response schemas; the original PDF is
not uploaded by the Gateway client. The desktop inference selector accepts the
origin plus an application-specific bearer-token file and issuing-CA file. It
stores only those file paths, verifies the credential-scoped task before
switching, and never asks the user to select the Gateway's private worker or
model. Current Gateway selection is enabled on Unix hosts; Windows continues to
use direct runtimes until owner/DACL validation lands.

The app keeps your saved inference source and direct model choice, including
when you use the Gateway. Changing the default does not change existing runs.

## Direct models

A fresh Linux installation selects **Qwen 3.5 9B Q4_K_M** with a 32,768-token
context for analysis, synthesis and verification. Choose **Add GGUF file** and
select the existing GGUF, then choose **Check again** to refresh readiness.
The qualified file has SHA-256
`cd76ec205963b3b33350093e6904d9de16c4e666fd104e1f632d25c7f15f2a13`.
Until it is registered, the app shows the model as unavailable. You can choose
another source explicitly. The app never switches models on its own.

Direct GGUF execution currently runs on Linux. Other platforms keep the
Qwen 3 30B-A3B Ollama default at 8,192 tokens per request on
`http://127.0.0.1:11434/`. That preset and the Jack Qwen 3.8 27B Coder IQ2_M
GGUF retain their 8,192-token contexts.

For either GGUF, the app records the file's digest and identity without
scanning folders, copying weights or importing them into Ollama. It starts a
private, authenticated llama.cpp child and sends direct `/completion` requests.
The qualified `llama-server` and its llama/ggml libraries must be the exact
tested bundle in one directory, available on `PATH` or through
`DOC_SUM_LLAMA_SERVER_PATH`. Other GGUF or runtime hashes stay visible but
disabled until separately qualified.

Ollama remains managed outside the application. The desktop app checks
readiness, discovers Ollama models, combines them with explicit GGUF
registrations, and shows exact-digest qualified presets with runtime kind, size
and context. Installed but unqualified models remain visible with an unavailable
reason and cannot be selected. The app does not start Ollama or download model
weights. Runtime changes wait for active work to finish. An idle app-managed
direct child is stopped before Ollama use; switching to direct GGUF returns a
recoverable busy result while a qualified Ollama runner remains resident, then
can be retried after its bounded keep-alive expires. The app never unloads an
Ollama runner through a mutable alias. Model-generation requests retain the
900-second deadline; connection, health and direct-child startup keep shorter
fail-fast deadlines.

Direct-runtime deployment overrides remain available through `DOC_SUM_MODEL_BASE_URL`,
`DOC_SUM_MODEL_TIMEOUT_SECONDS`, and optional `DOC_SUM_MODEL_API_TOKEN_FILE`.
The desktop model choice is a persisted application setting, not
`DOC_SUM_MODEL_NAME`. The endpoint admission rule remains exact loopback HTTP
only. Each run durably snapshots its runtime kind, exact model digest, qualified
context and tokenizer version; continuation and retry never silently switch
profiles.

## Connect entitlement

Connect is a paid, failure-isolated capability. Document ingestion, processing,
saved results, and the rest of the standalone application do not require a
Connect entitlement. Connect manifest discovery, new jobs, and job-status API
access require a currently valid signed entitlement containing
`connect.capability_exchange`.

On Linux, the entitlement is read on every Connect request from
`$XDG_CONFIG_HOME/local-connect/entitlement-v1.json`, or from
`$HOME/.config/local-connect/entitlement-v1.json` when `XDG_CONFIG_HOME` is
unset or empty. The directory must be owned by the current user with mode `700`; the
regular, non-symlink entitlement file must be owned by that user with mode
`600`. Expiry is exact and has no hidden grace period. Replacing the file with a
new valid entitlement restores capability availability without restarting the
application.

The desktop header reports only the license state and whether Connect is active;
it does not expose license claims. **Activate** lets the user choose an acquired
license file. The Rust core reads bounded regular-file bytes without following a
final symlink, requires the same signature/feature/time checks as live Connect,
and writes only to the fixed shared path. Document Summarizer and other Connect
apps serialize installation through `.entitlement-v1.lock`; a synced mode-`600`
temporary file is atomically promoted and the installed file is re-evaluated
before success is reported. Invalid or inactive sources and failures before
promotion leave an existing license and the selected source unchanged. If a
post-promotion durability or final-validation step fails, activation restores
the prior license bytes, or removes the promoted candidate when no prior license
existed, before returning a structured install failure.

Issuer public keys are embedded at build time, never loaded from a runtime
environment variable. Set `LOCAL_CONNECT_ENTITLEMENT_KEYRING_FILE` to the
release key-ring JSON when producing an official Connect-enabled build. If no
key ring is supplied, the standalone build remains healthy but Connect fails
closed, advertises no capability, and does not admit license installation.
Private signing keys must never be placed in this repository or application
package.

## Development

Install JavaScript dependencies, make sure the runtime for the preset you want
to use is available, and launch through the Tauri command:

```bash
npm install
npm run desktop:dev
```

Build the frontend alone with:

```bash
npm run build
```

## Production build

Use one of the desktop build scripts so Tauri embeds the production frontend:

```bash
npm run desktop:build:no-bundle
npm run desktop:build
```

The Email Watcher cross-process acceptance uses a separate local-only release
build:

```bash
npm run desktop:build:connect-proof
```

That command compiles the `connect-proof-runtime` feature. The proof runtime is
selected only when the process also receives
`DOC_SUM_CONNECT_PROOF_MODE=local-fixture-v1`,
an explicit exact-loopback `DOC_SUM_MODEL_BASE_URL`,
`DOC_SUM_MODEL_NAME=connect-proof-model`, and a lowercase 64-character
`DOC_SUM_CONNECT_PROOF_MODEL_DIGEST` reported by the fixture's `/api/ps`
endpoint. The ordinary production commands do not compile the proof runtime and
continue to require an admitted persisted model profile. The proof client keeps
the same exact-loopback URL admission, request bounds, and post-generation
execution-digest verification as the product runtime. Its proof-only UTF-8 byte
counter conservatively upper-bounds Qwen BPE tokens without making the fixture
impersonate a qualified tokenizer vocabulary.

On Linux, `desktop:build` produces the currently supported Debian package. The
base Tauri configuration remains cross-platform, while
`src-tauri/tauri.linux.conf.json` deliberately limits this host to the verified
`.deb` target. On Windows, native CI produces MSI and NSIS installers from exact
source revisions; the installed-app lifecycle is proven for the MSI. AppImage,
RPM, macOS, and an installed NSIS lifecycle remain deferred until they can be
built and exercised on their target platforms.

The Debian package installs a disabled systemd user unit for the Connect
provider. Use the application lifecycle controller to keep Connect available
without an open Document Summarizer window:

```bash
document-summarizer --connect-background enable
```

The controller writes an owner-private, crash-recoverable transition record
before stopping a foreground owner or changing the systemd choice. That record
blocks new job admission until the exact generation either publishes its ready
successor or restores the prior choice. The unit runs the package's headless
`--connect-provider` entry point against the same per-user database and provider
identity as the desktop. Enablement also writes an owner-only launch receipt and
systemd environment at the fixed
`$HOME/.local/state/document-summarizer/connect-provider.env` path. The child
fails closed unless that file and receipt retain the exact generation, owner,
mode, XDG configuration, data, runtime, and opened directory identities recorded
by the controller. A headless owner waits for a foreground owner to leave
and takes over without cycling through systemd's restart limit. Terminal server
failure exits nonzero so systemd restarts it. Desktop startup continues in
standalone mode when Connect is unavailable.

Stop the owner and remove automatic startup through the same controller:

```bash
document-summarizer --connect-background disable
```

`document-summarizer --connect-background status` reports the stable manager
choice or an incomplete transition. `recover` resumes the exact incomplete
generation. Debian hooks coordinate through the fixed root-owned package
authority. Each enabled or disabled user records exact XDG runtime, data,
control, and manager paths during the lifecycle operation. Upgrade suppresses
all recorded managers and restores an active user only after authenticated
provider readiness; logged-out enabled users are durably deferred until their
next service session. If that session appears during settlement, the root
controller accepts its new runtime inode only when login and user-manager proofs
bind the exact recorded user and path, then durably updates the same package
generation. Removal preserves choices in a generation-bound receipt.
Reinstall completes any interrupted removal, creates a new install generation
before admission, and settles the preserved choices without starting a provider
against partial package artifacts.
The first upgrade from a package without this controller is closed by a
root-owned, SHA-256-bound preinstall quiesce record. Preinstall validates an
existing record as a no-follow regular 0600 file with exact canonical fields,
versions, generation, phase, and digest. It binds the installed executable by
device, inode, and digest, moves a private verified copy into the package tree,
installs a fail-closed launcher, and stops only matching legacy processes with a
bounded wait. It never executes the legacy desktop binary. After unpack, the new
binary remains barred by the durable record until postinstall adopts the exact
generation into the package record. Adoption durably marks cleanup, removes only
the verified quarantine copy, and can resume before or after that removal.

A raw `cargo build --release` is intentionally rejected because it can produce a
desktop executable that points at the development server instead of embedding
`dist`.

Rust tests and checks run from `src-tauri`:

```bash
cargo test
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
```

Run the opt-in provider conformance check against the pinned canonical Connect
v2 corpus from the repository root:

```bash
CONNECT_CONTRACTS_DIR=/absolute/path/to/connect-contracts \
  cargo test --manifest-path src-tauri/Cargo.toml \
  connect::v2::tests::canonical_v2_provider_contract_fixtures -- --ignored --exact
```

The check reads fixtures from canonical Git revision
`4d46af25ef5112f76daf841c7622987f05d25142`; it does not trust or copy the
contracts checkout's working tree. Updating that pin requires an explicit
compatibility change.

Run the independent signed-entitlement conformance check against its separately
pinned canonical revision:

```bash
CONNECT_CONTRACTS_DIR=/absolute/path/to/connect-contracts \
  cargo test --manifest-path src-tauri/Cargo.toml \
  connect::entitlement::tests::canonical_entitlement_v1_fixtures \
  -- --ignored --exact
```

That check reads entitlement fixtures from canonical Git revision
`c5405935bd1354cf6a4c8539425a53dfd7f52949`, which also contains the accepted
activation contract.
