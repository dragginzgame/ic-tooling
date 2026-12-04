# Current implementation — 2026-12-04

## Active work

- IC Tooling has no active migration program. Producer acceptance has no
  outstanding blocker.
- Canic owns its Backup signer adapter, Platform adoption and same-receiver
  Testkit clock integration. Its signer integration is recorded in
  [Canic #5 — Backup signer integration](https://github.com/dragginzgame/canic/issues/5).
- The [workspace lock](../release-ownership.md#current-workspace-qualification)
  selects Platform 0.35.3 and Protocol 0.3.12. The published Testkit 0.111.1
  archive retains Protocol 0.3.11. Scheduling's own lock selects Testkit 0.111.0 for
  [rewrite qualification](../../qualification/scheduling/README.md).
- Require a demonstrated current caller obligation before expanding the
  product. A shared snapshot-set or cache needs a current unfrozen owner
  with a defined partial-effect contract. Profiler is retired.

## Scope and source selection

Use the [repository scope](../../AGENTS.md) when considering new work.
Use the accepted [revision 2 design index](../DESIGN.md#implementation-contracts)
for the affected families. Qualify consumer workflows through
[read-only current-source snapshots](../qualification/local-sources.md) that
include tracked edits and non-ignored source. Refuse capture drift and stale
adapters. Scheduling qualification targets the rewrite at `../ic-scheduling`,
formerly `../ic-scheduling-new`, with explicitly prepared paths for installed
checks. Preserve its Testkit client and held-reply fixture boundary.

For read-only predecessor research, use commit
`a00369fc29fa837c6deb022cceb7e09aa447292c` in
[ic-tooling-legacy](https://github.com/dragginzgame/ic-tooling-legacy/tree/a00369fc29fa837c6deb022cceb7e09aa447292c).
Historical inventory and consumer
observations are at `cd9f453ee66565a4feeea10e034f3dd5cb9d61e3` under
`docs/design/consumer-evidence.txt` and `inventory.tsv`. See the
[workload register](../workloads.md) for identities and dispositions.

## Acceptance and evidence

- Producer evidence is in the [owned-build contract](../build-owned-artifact.md)
  and [Backup qualification record](../../qualification/backup/README.md).
  Scheduling's [recorded graph and installed checks](../../qualification/scheduling/README.md#current-linux-capture)
  cover its rewrite.
- Canic owns its tests and publication code. Use the captured
  [Foundation](../../qualification/canic/README.md#current-foundation-qualification),
  [Build and metadata](../../qualification/canic/README.md#current-build-metadata-and-presentation-checks)
  and [Process](../../qualification/canic/README.md#current-process-qualification)
  checks for their respective caller boundaries.
- Both workspaces, the installed snapshot and CI select
  [Toko Tooling 0.47.7](https://github.com/dragginzgame/toko-tooling/tree/52f51d71962b98f6fd2e4b01892288ad4a78159b).
  [Release receipts](https://github.com/dragginzgame/ic-tooling/blob/da6b92a06607ada64fda9910c05a3d731e116d61/docs/release-ownership.md#release-history) hold verified
  archive and delivery evidence. [Platform adoption](https://github.com/dragginzgame/ic-tooling/blob/da6b92a06607ada64fda9910c05a3d731e116d61/docs/qualification/platform-adoption.md#protocol-0311-and-types-0216-adoption)
  and [CI diagnostics](../qualification/ci-setup.md) hold their qualification
  records. The [prior handoff](https://github.com/dragginzgame/ic-tooling/blob/d154bcba57aeff275e1703f9a325bac2ee172fe5/docs/status/current.md)
  retains the detailed historical checkpoints.
- Supplier qualification and consumer deployment acceptance are separate.
  Hosted CI runs asynchronously. Preserve the recovery and delivery locks at
  `.git/release-state/toko-0.45.13/` and `.git/release-state/sign-0.1.0/`.
  Async deletion is best-effort, and cancellation during creation can leave
  remote effects. Custody assumes cooperative writers and process groups and
  exclusive child reaping.
