# Current implementation — 2026-12-03

## Active work

- Producer acceptance has no outstanding blocker. Private Tools 0.1.3 remains
  pending and its workflow changes ship through Git.
- Canic owns its Backup signer adapter and installed acceptance.
  [Canic #5 — Backup signer integration](https://github.com/dragginzgame/canic/issues/5)
  tracks that work. Backup adoption remains user-owned. Canic also owns its
  Platform adoption and same-receiver Testkit clock progression.
- The [workspace lock](../release-ownership.md#workspace-lock-and-documentation-refresh)
  selects Platform 0.35.2 and Protocol 0.3.12. The published Testkit 0.111.1
  archive retains Protocol 0.3.11. Scheduling's own lock selects Testkit 0.111.0 for
  [rewrite qualification](../../qualification/scheduling/README.md).
- Require a demonstrated current caller obligation before expanding the
  product. A shared snapshot-set or cache needs a current unfrozen owner
  with a defined partial-effect contract. Profiler is retired.

## Scope and source selection

Tooling-owned Auth, Storage, Observability and Wire migration lanes remain on
hold. The holds apply to this repository's migration work. Their owners retain
their own maintainer-authorized work.

Use the accepted [revision 2 design index](../DESIGN.md#implementation-contracts)
for the affected families. Qualify consumer workflows through
[read-only current-source snapshots](../qualification/local-sources.md) that
include tracked edits and non-ignored source. Refuse capture drift and stale
adapters. Scheduling qualification targets the rewrite at `../ic-scheduling`,
formerly `../ic-scheduling-new`, with explicitly prepared paths for installed
checks. Preserve its Testkit client and held-reply fixture boundary.

For read-only predecessor research, use
`a00369fc29fa837c6deb022cceb7e09aa447292c`. Historical inventory and consumer
observations are at `cd9f453ee66565a4feeea10e034f3dd5cb9d61e3` under
`docs/design/consumer-evidence.txt` and `inventory.tsv`. See the
[workload register](../workloads.md) for identities and dispositions.

## Acceptance and evidence

- Stage 1 passed the [owned-build checkpoint](../build-owned-artifact.md#stage-1-architecture-checkpoint--2026-11-15).
  Stage 2 qualified [byte and filesystem operations for Backup](../workloads.md#legacy-capability-disposition).
  Restore adoption remains open. For Stage 3, the Scheduling rewrite's current
  [graph and installed checks](../../qualification/scheduling/README.md#current-linux-capture)
  determine its obligations. Earlier comparisons are historical.
- Canic owns its tests and publication code. Use the captured
  [Foundation](../../qualification/canic/README.md#current-foundation-qualification),
  [Build and metadata](../../qualification/canic/README.md#current-build-metadata-and-presentation-checks)
  and [Process](../../qualification/canic/README.md#current-process-qualification)
  checks for their respective caller boundaries.
- Both workspaces, the installed snapshot and CI select [Toko Tooling 0.47.5](../release-ownership.md#toko-tooling-0475-adoption).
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
