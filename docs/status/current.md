# Current implementation — 2026-11-29

## Decisions and scope

[Design revision 2](../DESIGN.md) is accepted. Required workflows determine owners
and interfaces; do not restore old exports or architecture to satisfy obsolete
callers. Read the affected [implementation contracts](../DESIGN.md#implementation-contracts)
before changing code. Build does not own archive qualification or release editing.

Stay in this repository on `main`. Ordinary fixes remain local; hosted CI runs
asynchronously. Qualify sibling consumers through [read-only current-source
snapshots](../qualification/local-sources.md), including working edits; refuse
capture drift and stale adapters. Consumer implementation stays with its owner.

Tooling-owned Auth, Storage, Observability and Wire migration lanes remain on
hold; this does not freeze their owning repositories. Backup adoption is
user-owned. Profiler is retired. The [workload register](../workloads.md) retains
historical source identities and consumer boundaries; no current unfrozen caller
justifies a new snapshot-set/cache API without a defined partial-effect contract.

The read-only predecessor is commit `a00369fc29fa837c6deb022cceb7e09aa447292c`
in this repository's history, not the current checkout. Historical inventory and
consumer observations are at `cd9f453ee66565a4feeea10e034f3dd5cb9d61e3` under
`docs/design/consumer-evidence.txt` and `inventory.tsv`. Stage 1's owned-build
checkpoint passed; Stage 2's byte/filesystem slices have qualified Backup uses,
without claiming complete restore adoption. Stage 3's old Scheduling experiments
are historical; the rewrite's own current qualification determines its obligations.
See the [workload dispositions](../workloads.md#legacy-capability-disposition).

## Current dependency adoption

Both workspaces, the installed snapshot and CI select Toko Tooling 0.47.3.
Snapshot admission, locked metadata, prepared-tool admission, formatting,
workflow syntax and setup diagnostic tests passed. The selected executable,
catalog and cache action bytes match 0.47.2. See `target/adopt-toko-0473/`.

The 0.47.0 delivery selected Linux x86-64 and Apple Silicon. The Sign CI job uses
the shared Make installer and receipt check for ICP CLI 1.9.0. Snapshot
admission, prepared-tool checks, formatting, locked metadata, CI workflow
syntax, disposable Linux keyring qualification and the installed Testkit
expiry fixture passed. The Sign fixture refused ICP CLI 1.7.0. Logs are in
`target/adopt-toko-0470/` and `target/sign-keyring.jNMmhCnI/`.
Both hosted signer-provider jobs passed with the managed ICP CLI 1.9.0 path.
See the [provider receipts](../release-ownership.md#toko-0470-release).

The old Canic signer patch refused the read-only capture at
`fab34358b50bc9039db3f5661e4f63ffdd82633d` in
`target/canic-signer.ljXUCF6o/`. The current Canic source owns its stable ICP
CLI version admission.

Protocol 0.3.11 and Types 0.21.6 were qualified with Sign, held-reply fixtures
and the Scheduling drivers at the recorded adoption checkpoint. See the
[Platform adoption record](../qualification/platform-adoption.md#protocol-0311-and-types-0216-adoption).

The Linux Sign provider now selects Secret Service 6.0.0. Clippy and disposable
keyring signing, cancellation and locked refusal passed against the selected
lock. The Linux keyring test dependency still selects Secret Service 5.2.0
through the Keyring backend. Native-run evidence is in
`target/ss.9zsVPp/target/sign-keyring.YAvAcGGk/`.

## Foreground stderr capture

Process now owns the direct-child stderr transport needed by Canic's quiet
signer. The Linux PTY test receives an incomplete prompt before sending
input, then checks stderr bytes, exit status and cleanup. The redirected
path and observer refusal also pass. See the
[execution contract](../process-execution.md#observable-foreground-stderr).
Source and cross-Clippy logs are in `target/issue-21/`. Extracted archive
evidence is in `target/build-release.frdJ9FDq/`. The packaged tests passed
on native Apple Silicon.

Process 0.81.7 preserves Canic's configured signer stdout destination so
signer output stays out of the JSON stream. Linux source and archive tests
verified stdout routing, stderr-only observation and the existing prompt and
pipe cases. The packaged tests also passed on native Apple Silicon. Evidence is in
`target/issue-22/` and `target/build-release.RPczR4OQ/`.
[#22 — Honor configured child stdout in ic-host-process run_foreground](https://github.com/dragginzgame/ic-tooling/issues/22).

## Canic and Scheduling qualification

Canic's current observation refusal, stored-fleet admission and slot-mapping
tests replace stale selectors. Six config selectors now use Cargo's current
`config::edit::tests` path. The captured Canic runtime passed 53 Host and three
CLI cases, Wasm artifact publication and symlink refusal. A missing exact
selector failed before execution. Evidence is in `target/issue-23-24/`,
`target/canic-consumer.8o81UKmt/` and `target/canic-selector-refusal.0DTBOpUM/`.
[#24 — Remove stale Canic host test selectors from consumer qualification](https://github.com/dragginzgame/ic-tooling/issues/24).

Scheduling now runs the rewrite's Once, executor and metrics entrypoints
directly. The locked graph and installed runtime passed with registry
Testkit 0.111.0 and prepared PocketIC 16.0.0. The Once run included held-reply
pressure, held-upgrade refusal and Jobs recovery. See the
[Scheduling capture](../../qualification/scheduling/README.md).
[#23 — Retire the historical Scheduling/Testkit comparison matrix](https://github.com/dragginzgame/ic-tooling/issues/23).

## Consumer fixture retirement

Query's source capture `target/query-consumer.K09OSA9Z/` selected the local
Text crate via Cargo, preserved the external lock and passed 22 presentation
and topology tests. Scheduling's native editor setup and both release group
transactions passed alongside Toko's coordinated and multi-lock fixtures in
`target/cargo-metadata-consumer.gj134Ocw/`.

The current Canic process runner selected local Process for Host and CLI and
passed 21 Host and 44 CLI cases in `target/canic-consumer.UvrJ5AFw/`.
Canic owns transcript policy and viewer tests. Tooling owns the real PTY
fixture and independent HTTP, filesystem and byte-commitment checks.
The Auth package and Backup migration fixtures were retired. Auth's migration
hold remains in effect. Current Query exercised external-lock admission and
the independent validator tests passed. Logs are in `target/issues-25-29/`.

## Current metadata and Testkit checks

Toko's coordinated and multi-lock fixtures passed against the workspace
`ic-cargo-metadata` 0.1.4 binary. The runner rejected wrong and unusable
executables. Scheduling's own release fixtures passed against its pinned
0.1.0 editor and recorded a separate binary identity and hash. The capture
used a shallow clone of Scheduling's current source. See
`target/cargo-metadata-consumer.yi15r6ax/`.

Scheduling graph admission and the installed Once, executor and metrics
checks also passed on that shallow source. All three Scheduling captures
matched byte for byte. Evidence is in `target/scheduling-new.qukziWIN/`
and `target/scheduling-new.Up1XErSB/`.

The Testkit 0.111.1 candidate archive contains both the binary's `main.rs`
and its ordinary `setup` module. The extracted CLI built and passed
the existing setup progress, status and refusal fixture on Linux.
See `target/issues-30-32/`.

The Testkit release gate exercises the packaged CLI, its owned PocketIC
server, and Testkit's own held-reply fixtures. The current Scheduling
qualification continues to exercise its locked Testkit 0.111.0 selection.
Protocol 0.3.12 is deferred to the next Platform dependency update. This
release retains the qualified Protocol 0.3.11 lock.

## PocketIC setup progress

Setup reports download and verification activity on stderr and ends with one
success or failure status. Stdout still supplies the verified executable path.
The CLI creates its download file privately so verification succeeds under a
group-write umask. Linux Clippy, a fresh pinned download, the slow-download
and failure fixtures, and the managed run regression passed. Evidence is in
`target/issue-19/`. See
[#19 — Show live progress while preparing PocketIC with ic-testkit-server setup](https://github.com/dragginzgame/ic-tooling/issues/19).

## Latest delivery

Toko Tooling 0.47.3 and Testkit 0.111.1 shipped, with the metadata and
Scheduling qualification fixes. The Linux archive passed and the registry
readback matched. See the
[release receipt](../release-ownership.md#toko-0473-and-testkit-01111-delivery).

The Canic, Query and Scheduling cutovers and the Auth and Backup fixture
retirements ship through Git. See the
[delivery receipt](../release-ownership.md#consumer-qualification-hard-cut).

Toko Tooling 0.47.1, the Canic selector fixes and Scheduling comparison
retirement ship through Git. Package comparison found no public release
required. See the [delivery receipt](../release-ownership.md#toko-0471-delivery).

Process 0.81.7 shipped with configured foreground stdout. GitHub tag and
crates.io archive verification passed. See the
[release receipt](../release-ownership.md#process-0817-release).

Process 0.81.6 shipped with foreground stderr capture. GitHub tag and
crates.io archive verification passed. See the
[release receipt](../release-ownership.md#process-0816-release).

Sign 0.1.8 and Testkit 0.111.0 shipped with Toko Tooling 0.47.0. Linux archive
qualification passed, including installed PocketIC and disposable ICP CLI 1.9.0
keyring checks. Both GitHub tags and registry archives were verified. See the
[release receipts](../release-ownership.md#toko-0470-release).

Testkit 0.110.7 shipped with live PocketIC setup progress. Linux archive
qualification passed, including the adjusted installed expiry fixture. The
GitHub tag and registry archive were verified. See the
[release receipt](../release-ownership.md#testkit-01107-release).

Sign 0.1.6 and Testkit 0.110.6 shipped with Toko 0.46.8. Linux archive
qualification passed, including installed PocketIC and disposable keyring
checks. Both tags and registry archives were verified. See the
[release receipts](../release-ownership.md#toko-0468-release).

The previous cohort shipped all nine public crates with Toko 0.46.4. Linux archive qualification
passed, including installed Testkit and disposable Secret Service 6.0.0 signer
checks. Registry bytes and all eight GitHub release tags were verified. See the
[verified release receipts](../release-ownership.md#toko-0464-release).

The earlier Toko 0.46.0 cohort included Build 0.87.7. See its
[release receipts](../release-ownership.md#toko-0460-release).

Foundation 0.80.7 and Text 0.77.5 are published. See the
[release receipts](../release-ownership.md#toko-04522-foundation-and-text-releases).
The preceding nine-crate release shipped from `297c304`. See the
[verified publication receipts](../release-ownership.md#toko-04521-hygiene-releases).
The previous hygiene and CI review used
[Toko 0.46.0](../reports/audits/2026/11/21/toko-0.46.0-hygiene-and-ci/01/report.md).
The updated Apple Silicon jobs await hosted confirmation. The
[HTTP adapter](../http-body.md) has the only Rust Wasm target guard. The
unguarded compile reproduced the missing Reqwest method. Artifacts, Text and
the qualification probe build for wasm32; Testkit's generated WAT export test
passes. The repository has no Rust canister endpoint handlers or templates.

Process stdin and Testkit clock cases now share their parent test modules. The
installed clock selector runs exactly one case. Current Canic qualification
uses its own tests and lists each target before running exact selections.
All 11 renamed selectors passed on Canic 0.232.0. These changes ship through
Git because they affect test organization and qualification. See the
[Canic evidence](../../qualification/canic/README.md#current-cli-text).

The preceding tooling delivery selected Toko 0.45.16. Compared with the published cohort, this updates developer tooling,
test code and qualification. Product runtime code and dependencies are unchanged,
so this delivery goes through Git only. Linux passed the process-reaping test
and all three native signer cases with the delivery lock. Locked refusal now
runs in its own disposable session, independent of signing and cancellation
(`target/sign-keyring.o6bw22P1/`). Native macOS qualification runs in CI.

The Toko 0.45.13 rules/hygiene cohort is published: Foundation 0.80.5 (both
members), Process 0.81.2, Sign 0.1.2 and Testkit 0.110.2. All four group tags are
pushed and registry readback matches exact preflight bytes. Linux archive,
installed simulator and disposable provider gates pass. See the
[cohort receipt](../release-ownership.md#toko-04513-ruleshygiene-cohort--2026-11-19).
Build 0.87.5, HTTP 0.80.1, Text 0.77.3 and Metadata 0.1.1 keep their published
versions; their private test/tooling maintenance is delivered through Git.
Earlier [shared-diagnostic](../release-ownership.md#toko-04511-delivery--2026-11-19)
and [hygiene](../release-ownership.md#hygiene-cohort--2026-11-18) receipts retain
their original source/host evidence.

Process 0.81 owns finite pipe input; `Input`/`Policy` are `Clone`, not `Copy`.
Testkit 0.110 shares its report type identity. See the
[feature receipt](../release-ownership.md#signing-cohort--process-0810-first) and
[bounded clock contract](../testkit-held-replies.md#bounded-manual-clock-progression).

[Tooling #12](https://github.com/dragginzgame/ic-tooling/issues/12) is closed.
Sign first shipped with Platform 0.34.15 to authenticate exact updates and independent
original-ID status reads. It removes caller pipe-writer threads and detached
signing workers while retaining original bytes and cancellation/cleanup custody.
The selected profile requires an already-unlocked, OS-authorized credential and
never prompts. Only public `canic-mainnet` metadata was inspected; no operator
secret was accessed or used. See the [signing contract](../sign-only-integration.md).

Unrelated compatible Cargo.lock updates remain uncommitted with the released
local package versions. Recovery and delivery locks are retained under
`.git/release-state/toko-0.45.13/`. Earlier signing evidence remains in the
cohort receipt and `.git/release-state/sign-0.1.0/`. Private Tools 0.1.3 remains
pending; its maintained workflow changes are delivered through Git.

## Blockers and next actions

Qualification inherits Cargo’s network settings. Linux archive runs
verified both the default and caller-selected offline mode. The release-group
catalog declares the Text alias and passes the shared dependency-pin and
Cargo inheritance check. See [release ownership](../release-ownership.md).

The [Canic build and metadata targets](../../qualification/canic/README.md#current-build-and-metadata)
now exercise the captured CLI directly. Real Wasm publication and 17 pre-build
refusals passed against local Artifacts, FS and Process.

Canic owns its Store tests and filesystem publication code. The
[Foundation runner](../../qualification/canic/README.md#current-foundation-qualification)
now verifies local FS/Artifacts dependency edges and exact test outcomes.
The earlier Linux runtime selection passed 54 Host and three CLI tests plus actual Wasm
publication and link refusal. The archive selection passed 39 Host cases.

Producer acceptance has no outstanding blocker. Canic's thin Backup adapter and
installed acceptance remain in [Canic #5](https://github.com/dragginzgame/canic/issues/5).
[Tooling #11](https://github.com/dragginzgame/ic-tooling/issues/11) is closed;
Canic owns its same-receiver adoption of Testkit's bounded clock progression.

Earlier native-host acceptance and Intel's failed provisional timeout remain in
the [measured-budget record](../qualification/ci-setup.md#job-deadlines--2026-11-17).
This delivery's hosted CI runs asynchronously; no fresh macOS or whole-run pass
is claimed. GitHub has no separate application deployment target here.

Further product work needs a demonstrated current caller requirement. Canic's
rewrite owns its Platform adoption; old adapters correctly refuse changed owners.
Scheduling targets the rewrite at `../ic-scheduling` and preserves its Testkit
client/held-reply-fixture boundary. See [current workload decisions](../workloads.md#current-decisions-and-retained-evidence).

## Delivery and evidence boundaries

Earlier publications and CI/cache/setup repairs remain in the owning
[release receipts](../release-ownership.md) and [CI diagnostics](../qualification/ci-setup.md).
Consumer archive/deployment acceptance is separate from supplier qualification.
Async deletion is best-effort; cancellation during creation can leave remote
effects. Custody assumes cooperative writers/groups and exclusive child reaping.
Preserve retained recovery evidence; no fleet-wide completion is claimed.
