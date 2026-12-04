# External sign-only integration

`ic-host-sign` owns the IC-specific signing protocol, exact output admission
and asynchronous observation. The optional `provider` feature builds
`ic-sign` for existing secp256k1 ICP keyring identities. Platform owns
cryptography and IC envelopes. Process owns pipes and child cleanup. Canic
and Backup own approval, spending, durable signed attempts, submission and
recovery.

## Provider and tool selection

The managed ICP CLI selection is 1.9.0 on Linux x86-64 and Apple Silicon macOS.
The disposable provider fixture admits stable ICP CLI 1.9.0 or later. Prepare
the catalog selection with `make install-ic-tools` and admit it with
`make ic-tools-check`. Use the absolute `.tools/ic/bin/icp` path as
`SIGNER_TEST_ICP` for `make test-sign-keyring`.
[Installed tool catalog](../vendor/toko-tooling/ci/ic-tools.tsv)

Linux uses Secret Service to find the `icp-cli` service and selected username.
It requires a single unlocked item and one explicit local Unix D-Bus session.
macOS uses native Keychain with UI disabled for the provider process. The
helper requires an already-unlocked credential and prior OS authorization.
Qualification creates and deletes disposable identities.

## Client contract

`Signer::new(absolute_helper, trusted_sha256, Configuration)` admits the selected
executable and public ICP manifest. The executable must be regular, nonsymlink,
executable and without group/other write bits; its hash is checked before and
after execution. Paths assume cooperative owners, not a hostile same-user sandbox.
The expected hash comes from a qualified installation, not a version string.
Group-writable Cargo build outputs require an explicitly owned installation copy
with write permissions narrowed before admission; fixtures never chmod Cargo's file.

Configuration binds the canonical self-authenticating sender, existing identity
name and absolute manifest path. Only `keyring`/`secp256k1` records are admitted.
ICP's ordinary public-manifest group-write mode is allowed: selected fields must
match original configuration and the actual key's derived principal. Credential
custody never follows from metadata alone. Linux requires one explicit local Unix
D-Bus address; TCP, autolaunch and fallback lists refuse. macOS uses native
Keychain and requires no bus. The child inherits no environment except the
admitted Linux session address.

The fixed provider profile is **noninteractive**: the credential must already be
unlocked and the qualified helper authorized by the OS. It refuses otherwise;
unlocking/preauthorization stays with existing OS tools before signing. No password
channel, unlock RPC, authentication dialog or automatic retry is supported. The
protocol identifier commits this profile. This removes the external prompt
lifecycle rather than making Canic clean up an OS dialog it does not own.

`Signer::commitment()` binds protocol, public configuration and executable hash.
Each `sign(request, original_commitment)` retains the original sender, recipient
versus effective target, method, raw arguments, absent/present-empty nonce,
absolute nanosecond expiry, completion deadline and envelope cap. Only zero
external network requests are supported. No clock rounding or renewal occurs.
Success retains exact authenticated bytes and their public binding; it grants
neither dispatch authority nor a fresh lifetime.

| Admission limit | Inclusive value |
| --- | --- |
| Complete JSON request/response frame | 32 MiB |
| Complete signed envelope | Caller cap, at most 4 MiB |
| Public ICP manifest | 1 MiB |
| Helper executable hashing | 256 MiB |
| Completion interval at admission | At most 300 seconds |
| Provider stderr | 64 KiB, drained but never returned/logged |
| Retrieved PEM | 16 KiB checked after the OS API allocates its response |

Strict JSON frames travel over stdin/stdout with exact EOF and no request scratch
files or secret argv. The helper checks protocol/commitment/tool/configuration
before key access, parses PEM internally, verifies the derived principal and
uses Platform's constructor. Secret buffers are zeroized; no heap-quota guarantee
is made. Error/panic diagnostics are static; provider stderr and private keyring
errors never cross the client API. The parent independently authenticates the
signature and compares exact content. The helper is selected trusted code, not
a network-egress sandbox.

`Operation::Status` carries only the original update ID. The helper signs exactly
`request_status/<original ID>` through Platform, without retained update bytes.
The parent calls `PreparedRequestStatus::from_signed_bytes(bytes, original_id,
sender, effective, cap)` and compares its authenticated expiry with the exact
approved expiry. Wrong ID/path, sender/key, expiry, malformed signatures, trailing
bytes, operation kind or envelope limit refuse. Returned `Signed::request_id()`
is the original update identity. Original update bytes remain unchanged.

## Cancellation and original-result custody

The signer owns at most one dedicated worker. Its first future poll starts
admitted work; there is no unbounded launch handoff or detached blocking task.
The worker owns execution, output admission and cleanup. Dropping `sign` requests
cancellation while the signer retains the worker/result. `state()` exposes
running, cancelling or awaiting-settlement work. A second invocation refuses
`Busy` until `settle()` joins the original worker and returns its original result.
Completed signed bytes survive observer drop; settlement never signs.

Dropping a settlement future preserves custody. Uncertain cleanup/worker failure
permanently refuses reuse. Dropping the signer cancels and joins; this may block
within the existing native cleanup contract. Cancellation does not prove the key
was unused, undo signing, authorize retry or permit a second owner over live work.

Process uses `Input::Bytes(Vec<u8>)` to deliver finite
nonblocking chunks while draining both outputs and closing stdin at exact EOF.
Short delivery, cancellation, deadline and output limits preserve failure and
cleanup evidence. Debug reports input length only. `Input` and `Policy` are
cloneable. See [owned execution](process-execution.md#owned-execution).

## Qualification

Use `make test-sign` for signer admission and cancellation. Use the separate
`make test-sign-keyring` fixture for actual provider signing, cancellation and
locked refusal on a supported host. The Linux fixture separates locked and
unlocked sessions. The macOS fixture requires a disposable keychain account
and restores the account's keychain preferences. Release archive acceptance
uses the selected packages and prepared tool paths documented in
[release ownership](release-ownership.md#development-ci-and-delivery-entrypoints).

The [earlier provider record](https://github.com/dragginzgame/ic-tooling/blob/ac237229817aca2bf7cde0a04e79bf3088e4c782/docs/sign-only-integration.md)
preserves the initial publication, ICP CLI 1.7.0 investigation, and historical
Intel and Apple Silicon results. Canic owns its [signer integration](https://github.com/dragginzgame/canic/issues/5).
