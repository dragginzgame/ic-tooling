# Documentation hygiene audit

**Verdict FAIL.** The current reading path includes instructions that conflict
with active migration boundaries. Three Canic commands in the Process contracts
also fail to resolve, and the predecessor links point to the wrong repository.

The audit covered the 55 tracked, repository-owned Markdown files at
`356baf529cf82ae86d25b38c55e5b27ef6fe67d9`. The checkout was clean at intake.
The installed baseline was Toko Tooling 0.47.5 and the local overlay was
`AGENTS.md` blob `6d6d30c00ab3680ba9575eb207a5c996d2157b13`. The repository
[code hygiene overlay](../../../../../../../audits/code-hygiene.md) selects the
[shared method](https://github.com/dragginzgame/toko-tooling/blob/5944f79a6b461cb01ae2aa3fbc227dbb05467ba3/audits/code-hygiene.md)
at `5944f79a6b461cb01ae2aa3fbc227dbb05467ba3`. This was a documentation
inspection with Make dry runs and historical source readback.

## Findings

1. **Medium. Accepted design reads like an active migration order.** The design
   index sends readers to revision 2, where the stage plan still directs an
   isolated Backup migration, a Scheduling owned-build migration, Auth and Storage
   package work, and Wire implementation. The overlay and handoff assign Backup
   adoption to its owner, qualify Scheduling through its rewrite, and hold the
   Tooling-owned Auth, Storage, Observability and Wire lanes. A model can read
   the stage imperatives as permission to reopen them. Keep the accepted
   invariants and mark the original stage plan as historical, with the active
   scope linked before the milestones. Owner is the design and handoff maintainer.
   [Stage plan](https://github.com/dragginzgame/ic-tooling/blob/356baf529cf82ae86d25b38c55e5b27ef6fe67d9/docs/DESIGN.md#implementation-sequence-and-hard-gates) ·
   [Active scope](https://github.com/dragginzgame/ic-tooling/blob/356baf529cf82ae86d25b38c55e5b27ef6fe67d9/docs/status/current.md#scope-and-source-selection)

2. **Medium. Predecessor research points at the wrong repository.** The workload
   register locates `a00369fc29fa837c6deb022cceb7e09aa447292c` in this checkout's
   history and the design links four files under `dragginzgame/ic-tooling`. The
   checkout is non-shallow and lacks that commit. GitHub returned 404 for the
   Build path in the current repository. All four paths resolved at the same
   commit in `dragginzgame/ic-tooling-legacy`. The separate
   `cd9f453ee66565a4feeea10e034f3dd5cb9d61e3` evidence commit is available locally.
   Give predecessor research an explicit repository and commit, then route the
   handoff, workload register and design to that immutable source. Owner is the
   design and workload maintainer.
   [Workload provenance](https://github.com/dragginzgame/ic-tooling/blob/356baf529cf82ae86d25b38c55e5b27ef6fe67d9/docs/workloads.md#required-workloads-and-migration-boundaries) ·
   [Verified predecessor file](https://github.com/dragginzgame/ic-tooling-legacy/blob/a00369fc29fa837c6deb022cceb7e09aa447292c/crates/ic-build/src/cargo/execution/invocation.rs)

3. **Medium. Process contracts describe retired Canic recipes as current.**
   `test-canic-lock`, `test-canic-viewer` and
   `test-canic-viewer-replacement` each return “No rule to make target”.
   The older combined migration text also describes `test-canic-process` as
   applying an adapter, while today's dispatcher runs Canic-owned tests
   against a selected supplier in a read-only capture. The handoff contract
   calls the initial release unpublished and labels a resolved capture refusal
   a current blocker. An agent can resurrect an old patch or report the wrong
   acceptance scope even when the reused target name executes. Keep the
   current execution and reaping guarantees in the contracts and move the
   old recipes behind immutable history links. Point to current Process and
   Canic qualification for runnable commands. Owners are Process and the
   Canic qualification guide.
   [Archived recipe in the active guide](https://github.com/dragginzgame/ic-tooling/blob/356baf529cf82ae86d25b38c55e5b27ef6fe67d9/docs/process-handoff.md#implementation-evidence-and-current-consumer-blocker) ·
   [Current Canic runner](https://github.com/dragginzgame/ic-tooling/blob/356baf529cf82ae86d25b38c55e5b27ef6fe67d9/qualification/canic/README.md#current-process-qualification)

4. **Medium. Testkit's current setup path selects an old release.** The CLI
   installation recipe pins 0.109.0, while the workspace and deployment receipt
   identify 0.111.1. The current command guide documents setup stage, progress
   and final-status behavior shipped in 0.110.7. The held-reply contract also
   says the Protocol requirement “now starts at 0.2.7” and calls WAT 1.263.0
   the latest locked release. The current requirement is Protocol 0.3.11,
   the workspace lock selects 0.3.12 and WAT 1.264.0, and the published
   Testkit archive retains its own lock. Put one supported installation
   example and the ownership and feature boundaries first. Link each historical
   compatibility claim to its release and keep constraints distinct from
   workspace and published lock selections. Owner is Testkit.
   [CLI setup](https://github.com/dragginzgame/ic-tooling/blob/356baf529cf82ae86d25b38c55e5b27ef6fe67d9/docs/simulator-ownership.md#installation-and-explicit-preparation) ·
   [Old Protocol selection](https://github.com/dragginzgame/ic-tooling/blob/356baf529cf82ae86d25b38c55e5b27ef6fe67d9/docs/testkit-held-replies.md#protocol-027-selection) ·
   [Current lock receipt](https://github.com/dragginzgame/ic-tooling/blob/356baf529cf82ae86d25b38c55e5b27ef6fe67d9/docs/release-ownership.md#workspace-lock-and-documentation-refresh)

5. **Medium. The workload register repeats status that has drifted from its
   owners.** The legacy disposition table says the metadata editor is “not
   implemented here”. Cargo declares publishable `ic-cargo-metadata` 0.1.4,
   and its contract records Toko and Scheduling transaction qualification.
   The same table presents older Canic filesystem comparisons as current,
   and the viewer row identifies a Canic 0.214.0 capture as current. Keep the
   workload requirements and dispositions in the register, with dated
   observations at their evidence owners. A smaller adjacent cleanup is to
   describe the CI helper as supplied by the installed snapshot, since the
   CI guide still calls its selection 0.47.3 after adoption of 0.47.5.
   Owners are the workload register and CI guide.
   [Disposition table](https://github.com/dragginzgame/ic-tooling/blob/356baf529cf82ae86d25b38c55e5b27ef6fe67d9/docs/workloads.md#legacy-capability-disposition) ·
   [Metadata acceptance](https://github.com/dragginzgame/ic-tooling/blob/356baf529cf82ae86d25b38c55e5b27ef6fe67d9/docs/cargo-metadata.md#local-use-and-installation-boundary)

## Verification and retention

The link scan checked 237 local and same-repository immutable links. The four
unresolved predecessor targets are covered above. The retired Auth command
also fails a Make dry run and is explicitly identified as retired. The Backup
guide identifies its four retired targets at the top, but describes some
recipes in present tense deeper in the file. A single archival heading and
past-tense descriptions would keep those passages from being picked up as
runnable instructions. The active Canic Process, app-build and metadata targets
resolved to their current scripts in Make dry runs.

Keep dated release receipts, changelog entries and the migration holds. The
compact handoff and release guide already serve distinct purposes. Installed
vendor policy and old audit reports were treated as managed or historical
records. The link scan did not crawl third-party sites. No product tests,
sibling qualification, deployment or publication ran for this audit.
