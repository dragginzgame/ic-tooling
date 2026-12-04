# Supported workloads and owners

This register maps supported workflows to their owners. The
[current handoff](status/current.md) records active work and source selection.
Consumer repositories own their adoption and tests.

| Consumer/workflow | Required outcomes and refusals | Owner | Qualification or scope |
| --- | --- | --- | --- |
| Scheduling rewrite | Shared client/type identity and bounded held-reply fixtures for Once/Jobs pressure, watchdog and upgrade refusal | Requirements-driven Testkit; caller-owned policy | Active rewrite source `../ic-scheduling` (formerly `ic-scheduling-new`); [current requirements](../qualification/scheduling/README.md). No demonstrated old build-driver or cached-snapshot requirement; old experiments are historical |
| Backup payload/local publication | Exact persisted bytes/hash, bounded reads/HTTP, original I/O failures, no foreign cleanup, distinguish visible-but-not-durable | Bytes + filesystem custody and bounded HTTP bodies | [Qualified producer boundaries and recorded Backup captures](../qualification/backup/README.md). Backup owns its adoption |
| Canic host/artifact/CLI | Correct build and publication, destination authority, locks and required terminal output | Build/custody plus presentation primitives | [Canic qualification](../qualification/canic/README.md) owns current command selection and links earlier captures |
| Auth / Storage packaging | Exact package/archive and external-lock acceptance, usable released artifacts | Development-plane qualification executable | Auth and Storage own their package admission. Tooling supplies independent external-lock checks |
| DB simulation/snapshots | Explicit server/instance lifetime, caller identity, stable-memory oracle, partial snapshot effects | Simulator session | [DB owns rollback qualification](../qualification/db/README.md); the [Scheduling guide](../qualification/scheduling/README.md) records its separate Jobs recovery checks. Multi-canister snapshot sets require a demonstrated current caller |
| Platform / Query | Supported simulator/Wire behavior and upstream type identity | Simulator / narrow Wire adapter if needed | Platform owns its consumer qualification. See [Testkit and Sign dependency checks](qualification/platform-adoption.md). [Query Text qualification](../qualification/query/README.md) covers the Query caller. [DB owns its console Text checks](../qualification/db/README.md) |
| Profiler observations | Retired by maintainer confirmation on 2026-11-16 | No replacement admitted | The retired workload has no current acceptance obligation |
| Native-tool execution | Bounded capture/deadlines with owned-group cleanup, plus direct-child foreground terminal communication | Process owns execution; callers own signing, decoding and retry policy | [Process contract](process-execution.md) and [Canic qualification](../qualification/canic/README.md#current-process-qualification) |
| Canic exact external signing | Existing secp256k1 keyring sender, exact update/status authorization, no secret export/network/submission, retained cancellation custody | Sign integrates Platform envelopes with Process execution; credentials must already be unlocked/authorized; Backup/Canic keep approval, spending, submission and recovery | [Tooling #12 contract](sign-only-integration.md) is qualified and published: disposable real-provider update/status, cancellation and noninteractive locked refusal pass on Linux and Intel/ARM macOS; [Canic #5](https://github.com/dragginzgame/canic/issues/5) owns consumer cutover |
| Desktop viewer opener | Return while the opener may still run; literal URL argument, original spawn refusal, eventual reaping without forced teardown | Process `launch` keeps worker custody independently of caller completion observation | [Handoff contract](process-handoff.md) and [Canic qualification](../qualification/canic/README.md#current-process-qualification) |
| HTTP and Text | Bounded complete bodies, terminal escaping and Unicode table layout | HTTP and Text own their respective primitives | [HTTP body admission](http-body.md) and [Text presentation](text-presentation.md) |
| Product release | Exact candidate archives, source/tool/host evidence, stage failures and partial publication recovery | Repository release procedures and selected Toko tooling | [Release ownership](release-ownership.md) |

## Deferred capabilities

A shared build target needs a measured current workload. A multi-canister
snapshot operation needs a current owner and a defined partial-effect recovery
contract. The existing DB rollback and Platform codec evidence describe
separate operations.

## Historical evidence

Historical source evidence is
in commit `cd9f453ee66565a4feeea10e034f3dd5cb9d61e3` under
`docs/design/consumer-evidence.txt` and `inventory.tsv`. The reviewed production
baseline is the [pinned predecessor](https://github.com/dragginzgame/ic-tooling-legacy/tree/a00369fc29fa837c6deb022cceb7e09aa447292c).

The [rewrite capability inventory and observations](https://github.com/dragginzgame/ic-tooling/blob/356baf529cf82ae86d25b38c55e5b27ef6fe67d9/docs/workloads.md)
preserve the original dispositions, retained capture identities and dated
acceptance results.
