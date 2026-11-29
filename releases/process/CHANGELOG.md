# Process changelog

Package: `ic-host-process`. Earlier unreleased headings retain development history.

## [0.81.7] - 2026-11-29

### 🩹 Fixed

- Preserve the child stdout destination configured by callers of
  `run_foreground`. Stdout still inherits by default and the observer receives
  only stderr. [#22 — Honor configured child stdout in ic-host-process run_foreground](https://github.com/dragginzgame/ic-tooling/issues/22).

## [0.81.6] - 2026-11-29

### ➕ Added

- Observe bounded foreground child stderr through a pseudoterminal when the
  caller's stderr is a terminal, or through a pipe when redirected. Deliver
  partial-line prompts while stdin and stdout stay inherited.
  [#21 — Support interactive child stderr capture with inherited foreground input](https://github.com/dragginzgame/ic-tooling/issues/21).

## [0.81.5] - 2026-11-25

### 🔧 Changed

- Select Toko Tooling 0.46.4 for package development and validation.

## [0.81.4] - 2026-11-21

### 🔧 Changed

- Adopt Toko Tooling 0.46.0 and document the roles of packaged Rust types.

## [0.81.3] - 2026-11-19

### 🔧 Changed

- Adopt Toko Tooling 0.45.21 and its Rust source layout in the packaged crate.

## [0.81.2] - 2026-11-19

### 🔧 Changed

- Use the ordinary Toko Tooling 0.45.13 development dependency with its
  intentional dependency-scan exemption. Public execution and cleanup contracts
  remain unchanged.

## [0.81.1] - 2026-11-18

### 🔧 Changed

- Refresh the package development tooling selection to Toko Tooling 0.45.8.
  Public APIs, persisted bytes and runtime behavior remain unchanged.

## [0.81.0] - 2026-11-17

### ⚠️ Breaking

- `Input` and `Policy` now own finite pipe input and no longer implement `Copy`;
  callers needing another owned policy must clone explicitly. Input Debug output
  reports its length without exposing the payload.

### ➕ Added

- Send `Input::Bytes` while fairly draining both output pipes, with EOF,
  cancellation, deadlines, partial-input refusal and owned cleanup. This removes
  the need for writer threads or request scratch files for the process prerequisite
  of [IC Tooling #12 — Provide bounded external sign-only integration with exact expiry and existing identity custody](https://github.com/dragginzgame/ic-tooling/issues/12).
  The external keyring signer has its own pending Sign group; standalone status
  admission and native macOS acceptance remain outstanding there.

## [0.80.5] - 2026-11-17

### 🧪 Testing

- Separate macOS process-group regression tests from production source using
  ordinary directory modules, preserving test behavior and the public API.

## [0.80.4] - 2026-11-17

### 🔧 Changed

- Permit compatible libproc 0.15 patch updates instead of requiring exactly
  0.15.0. The locked dependency, macOS-only graph and cleanup behavior are unchanged.

## [0.80.3] - 2026-11-16

### 🔧 Changed

- Adopt macOS-only libproc 0.15.0 with bindgen 0.73 and SDKROOT-aware binding
  generation. Preserve the process-group API, zero-result errno handling and
  cleanup guarantees; no Process API or Linux runtime dependency changes.

## [0.80.2] - 2026-11-16

### 🔧 Changed

- Resolve Darwin's zombie-only group `EPERM` only after confirming the owned
  leader exited and no other group members remain. Preserve genuine or uncertain
  cleanup failures and direct fallback. Add macOS-only safe libproc admission
  and a native live-descendant regression case.
- Prepare crates.io-only candidate metadata. Extracted-archive unit and explicit
  foreground-terminal acceptance pass on Linux; native macOS CI remains required.
- Compose current Canic Host's Process and filesystem adapters: nine focused
  Process checks pass alongside 52 paired filesystem cases and two custody tests.
  Its native normal/build graph excludes legacy FS/Process; CLI/runtime and native
  macOS qualification remain separate. No Process API change is introduced.
- Start the next unpublished line after GitHub checkpoint `607ff8a`. Update local
  Process selections without changing its synchronous API or implementation.
- Define [desktop-opener handoff](../../docs/process-handoff.md): the worker keeps
  child/reaping ownership while the caller observes completion. Observer drop
  must not kill the child or abandon reaping. Implementation and native acceptance
  remain pending; prior consumer runtime evidence stays tied to 0.80.1.
- Implement `launch` and `Completion`: return after spawn, retain worker reaping
  custody after observer drop, and preserve cached status or original wait error.
  Six new tests include independent Linux reaping evidence and injected setup,
  interruption and channel failures. All 14 Process and 19 Build tests, Clippy
  and Rustdoc pass. Synchronous execution remains unchanged.
- Prepare export-only viewer migration. Current Canic metadata refuses an
  incomplete `ic-wasm-store-protocol` workspace rename, so replacement consumer
  qualification remains pending; no historical fallback or sibling repair.
- Qualify current Canic 0.214.0 viewer replacement after the workspace rename
  settles, including Linux reaping after observer drop and CLI Clippy.
- Integrate handoff with the combined execution recipe: 52 selected tests, 20
  metadata/tool refusals, real app builds and Clippy pass with only local Process
  in the resolved graph. Preserve the new locked Store-source selection and
  consumer-owned output location; a tiny borrowed-source fixture stays unchanged.

## [0.80.1] - Unreleased

- Start the next unpublished line after GitHub checkpoint `f086547`; the public
  Process API and implementation are unchanged.
- Migrate current Canic signer version/principal capture in a read-only export.
  Replace legacy capture/success/completeness calls with one bounded group run
  and a private consumer adapter retaining status, failure, cleanup and bytes.
  Preserve exact version admission, principal parsing, limits and no retry.
- `make test-canic-signer` uses harmless local fixtures for arguments, version
  refusal, invalid replies, output limits, nonzero exit and deadline. It checks
  the local supplier edge and external lock, then runs consumer Clippy and tests.
  No keys, network calls, sibling edits or native macOS acceptance are implied.
- Strengthen signer capture qualification on current Canic 0.213.0: distinguish
  exact stdout/stderr limit failures, deadline and missing-executable failures;
  verify original nonzero status, retained bytes and cleanup evidence independently.
  Four focused tests and consumer Clippy pass. No Process API change is needed.
- Qualify Cargo lock initialization through the group owner in a current Canic
  export. Retain bounded escaped Cargo diagnostics, exact status and cleanup
  evidence, absent-lock initialization and existing-lock preservation. Two
  diagnostic tests, all-target Host Clippy and real app-build/refusal checks pass.
  The export retains other Build suppliers; combined migration remains separate.
- Follow up with combined current Canic qualification: Build 0.87.3, Text 0.77.2
  and Process 0.80.1 pass app builds, lock refusal/preservation, diagnostic and
  display checks in one captured working tree. Keep the standalone evidence tied
  to its earlier inputs; no production cutover or complete legacy removal claimed.
- Include all four signer fixture tests in that same combined export. Standalone
  and combined recipes share fixture preparation and test invocation, removing
  duplicate wiring while retaining separate source/graph admission for each run.
- Add Linux `make test-canic-process` for same-capture group and direct-child
  qualification. Refresh the foreground migration for Canic's package-directory
  rename and share its fixture runner. The combined run passes 44 tests including
  a real PTY interaction, real app-build/refusal checks and Host/CLI/client Clippy.
  Ordinary app qualification retains its platform scope; macOS remains open.
- Migrate prepared Cargo metadata capture in the combined Process export. Share
  one private Cargo adapter with lock initialization, preserving separate stdout
  budgets, diagnostic rendering and failure evidence. Remove Host's direct legacy
  Process dependency and obsolete evidence conversions. Forty-seven tests, all
  20 metadata/tool refusals, real app builds and Clippy pass; no new public API.
- Record the remaining CLI desktop-opener boundary with four current-source
  fixture/viewer tests and Clippy. Running-child relinquishment is distinct from
  synchronous close; no replacement handoff API or reaping guarantee is claimed.

## [0.80.0] - Unreleased

- Introduce one synchronous execution owner with explicit group/direct-child
  authority, null/inherited stdin, bounded stdout and captured/inherited stderr.
  Deliver bounded chunks to caller observers; retain status, communication failure
  and cleanup errors independently. No tool installation, sampling or IC policy.
- Move Build onto this owner, retaining its Cargo decoder, fallible diagnostic
  retention, sink errors and public failure categories in its private adapter.
  Reuse is limited to the reviewed replacement Build lifecycle/draining mechanism;
  no legacy process crate or old test tree was imported.
- Five independent process tests and the 19 existing Build tests pass. A separately
  selected Linux PTY test checks real inherited terminal input and stderr while
  preserving foreground process-group membership. Clippy and Rustdoc pass.
- Native macOS and current Canic signer group-capture migration remain gates.
  No performance or production-cutover
  claim is made. The crates.io sparse index selected published baseline 0.79.0.

### Cleanup and current Build qualification

- Add a private close-operation fault seam; no public testing API. Verify ordered
  group/direct/reap failure evidence, retained natural status, successful direct
  fallback with group refusal still visible, and no second signal after close.
- Independently observe Linux descendant identity/lifetime: owned-group cleanup
  stops its descendant; direct-child cleanup permits a descendant to complete only
  after the parent has closed. No borrowed PID receives a signal.
- Eight process tests, 19 Build tests and the separately selected PTY case pass.
  Current Canic artifact/metadata qualification also passes through the shared
  core; its changed diagnostic presentation is retained in the consumer adapter.

### Foreground consumer qualification

- Qualify the current Canic profile client's Direct-child invocation through a
  read-only export. Preserve inherited terminal input/stderr, the 16 KiB stdout
  ceiling, 300-second deadline, argument construction, reply decoding and no retry.
- Three ordinary fixture tests and one Linux PTY test pass, covering exact argv,
  binary argument-file choice, exact/over limits, nonzero status, invalid replies
  and one invocation per attempt. No credentials or network calls are used.
  Client Clippy, local supplier-edge and external-lock checks pass without a new
  product API or any sibling modification.
