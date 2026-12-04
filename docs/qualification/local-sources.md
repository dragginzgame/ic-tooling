# Current local consumer sources

Tooling captures current local working trees for its Canic, Query and
Scheduling qualification. [DB owns its qualification](../../qualification/db/README.md). Scheduling's rewrite moved from `../ic-scheduling-new` to
`../ic-scheduling`. Both Scheduling runners also accept `SCHEDULING_SOURCE`
and qualify the captured tree, including shallow checkouts.
`../ic-scheduling-legacy` is excluded as a consumer source. Use historical exports
only for evidence about their recorded runs. The [current handoff](../status/current.md#scope-and-source-selection)
records current qualification scope. Supplier and consumer source changes belong
to their owners.

`scripts/qualification/local-source.sh` owns capture for the active runners.
It copies tracked files as they currently exist plus non-ignored untracked files,
omits tracked deletions, and preserves file modes and symlink entries. Ignored
build outputs, tool caches and Git metadata are excluded. Submodule directories
and other unsupported entries refuse capture. The sibling is read-only throughout.

Two sorted inventories and tar snapshots must agree, and HEAD must remain unchanged
across capture. Each run retains HEAD, source path, file inventory, original tar and
its SHA-256 alongside the temporary export. This detects observed concurrent edits;
it is not an atomic filesystem snapshot or protection from hostile writers.
If the check fails, wait for the editing session to settle and retry.

Migration patches apply only to that snapshot; a stale patch stops the run rather
than falling back to an old commit. Qualification adapters belong here; consumer
implementation remains owned by the sibling. Never extend Tooling merely to recreate
an obsolete consumer mechanism. Current consumer contracts must justify new APIs.

Each result applies to the captured source. Canic's
[Foundation runner](../../qualification/canic/README.md#current-foundation-qualification)
selects the supplier manifests and executes Canic's own tests. The
[Scheduling rewrite runner](../../qualification/scheduling/README.md)
qualifies its locked Testkit graph and its own installed entrypoints when a
prepared server is supplied. Tooling's retired Backup recipes remain linked
from the [Backup qualification guide](../../qualification/backup/README.md).

Run `bash scripts/qualification/test-local-source.sh` for the capture fixture:
modified binary bytes, new files, deleted tracked files, executable mode, symlinks,
ignored-file exclusion, the recorded snapshot digest and refusal of a file changed
between captures. All capture-fixture checks passed.

Directory changes ignore inherited `CDPATH`: relative source paths resolve from
the caller's working directory, and captured paths contain no `cd` output. The
capture fixture checks both printed-path contamination and a competing search
directory. Run `bash scripts/qualification/test-cdpath.sh` for relative runner
startup checks with empty, current-directory and shadow-directory search paths;
it stops after actual repository resolution, before qualification side effects.
