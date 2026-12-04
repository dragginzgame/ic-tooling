# Release ownership

## Release groups

Each group owns its packages and changelog. The
[release-group catalog](../ci/cargo-release-groups.json) defines membership and
Cargo manifests define versions. Use `make deps-list` to see the current
selection. The [root changelog](../CHANGELOG.md) indexes the group ledgers.

| Group and ledger | Packages | Responsibility |
| --- | --- | --- |
| [foundation](../releases/foundation/CHANGELOG.md) | `ic-host-artifacts`, `ic-host-fs` | Bounded byte admission and held filesystem custody. |
| [build](../releases/build/CHANGELOG.md) | `ic-build` | Cargo execution and owned Wasm capture. |
| [process](../releases/process/CHANGELOG.md) | `ic-host-process` | Native execution, bounded observation and child cleanup. |
| [http](../releases/http/CHANGELOG.md) | `ic-host-http` | Complete bounded HTTP bodies. Callers own Reqwest selection, requests and TLS. |
| [text](../releases/text/CHANGELOG.md) | `ic-host-text` | Pure escaping and table layouts. |
| [sign](../releases/sign/CHANGELOG.md) | `ic-host-sign` | Sign-only admission and the optional native keyring provider, `ic-sign`. |
| [testkit](../releases/testkit/CHANGELOG.md) | `ic-testkit` | Original PocketIC client types, bounded held-reply fixtures, managed servers and the optional `ic-testkit-server` CLI. |
| [cargo-metadata](../releases/cargo-metadata/CHANGELOG.md) | `ic-cargo-metadata` | Bounded manifest and lockfile rendering. Toko owns the release transaction. |
| [tools](../releases/tools/CHANGELOG.md) | `ic-cargo-qualification` | Private external-lock admission and maintained repository setup and qualification workflows. |

The product packages publish to crates.io. The private `tools` group ships
through Git and its package has `publish = false`. The Wasm probe lives in the
separate [qualification workspace](../qualification/Cargo.toml) as a fixture.

## Next release

1. **Select the affected groups.** Compare the candidate package payloads and
   dependency requirements with the verified releases. For an authorized
   publication, reconcile the selected versions and group changelogs with
   crates.io and verify ownership, version availability and tag availability.
   Git-only changes go through repository delivery.
2. **Qualify the selected candidates.** Use the archive gate below and retain its
   source identity, archive hashes, completion evidence and logs. Reuse matching
   evidence for unchanged inputs. Hosted CI runs asynchronously unless branch
   protection or a named qualification requires waiting. Resolve or explicitly
   disposition known relevant failures.
3. **Deliver from clean final source.** Use the manual Cargo publication path.
   Review the final archives against the qualified inputs and publish selected
   crates with `cargo publish` in dependency order. For example, if both
   Foundation packages ship, publish Artifacts before FS. If Build also ships,
   verify its Foundation and Process suppliers in the registry before publishing
   Build. Associate each release tag with the exact release commit.
4. **Verify delivery and record it.** Check the GitHub commit and tags, then
   compare fresh registry archives and index checksums with the uploaded bytes.
   Record source, versions and verification in this guide.
   If delivery stops partway, inspect the recorded attempt and GitHub and registry
   state before retrying. Preserve original evidence and published versions.
   Production consumer adoption remains a separate owner-side workflow.

## Development, CI and delivery entrypoints

Use `make install-tools` for explicit common-tool preparation, `make tools-check`
to admit prepared tools, and `make check` for the root dependency selection and
installed snapshot. Use `make help` for focused product checks. Cargo commands
inherit the caller's network policy. Use `CARGO_NET_OFFLINE=true` to request
offline execution.

For **Foundation, Process or Build**, run `make test-build-release-candidate`.
The retained gate qualifies all four core package archives and by default
captures current Canic for its filesystem qualification, which includes real
Wasm publication and link refusal. The
[CI workflow](../.github/workflows/build-release-candidate.yml) selects
`BUILD_RELEASE_CONSUMER=none` on hosted runners and runs native archive checks.

For **HTTP, Text, Cargo metadata, Testkit or Sign**, pass the selected group names
explicitly to the library gate. This command selects HTTP and Text.

```sh
make test-library-release-candidate RELEASE_GROUPS="http text"
```

Testkit needs absolute paths in `TESTKIT_SERVER_CLI`,
`TESTKIT_SERVER_DIRECTORY`, `TESTKIT_SERVER_ARCHIVE` and `TESTKIT_GZIP`. See the
[server CLI preparation](simulator-ownership.md#installation-and-explicit-preparation)
and [CI setup](../.github/workflows/build-release-candidate.yml) for how to retain
the pinned archive during setup. Sign needs an absolute prepared ICP CLI 1.9.0
or newer executable in `SIGNER_TEST_ICP`. The gate runs a disposable keyring
check.

The [CI workflow](../.github/workflows/build-release-candidate.yml) admits the
repository, runs a single history secret scan, and qualifies native archives
and signer providers on Linux x86-64 and Apple Silicon. See
[CI budgets and retained failure evidence](qualification/ci-setup.md).

## Toko Tooling 0.47.5 adoption

Both Cargo workspaces and the installed snapshot select the non-yanked
[Toko Tooling 0.47.5 archive](https://crates.io/crates/toko-tooling/0.47.5).
Its source matches the [upstream release commit](https://github.com/dragginzgame/toko-tooling/commit/d7a8a006fe42cac7a38a65724d550affb909b93d).
The CI cache-action references select that commit and its action bytes match
0.47.3. The exporter updated the installed baseline and the two LOC scripts.

Snapshot and prepared-tool admission, locked metadata for both workspaces,
workflow linting and `toko-cloc --docs` passed. Comparison with the nine
checksum-verified crates.io archives found identical product files, excluding
generated Git provenance. Normalized manifests and locks differ only in Toko's
development pin and the compatible Process selections for Build and Sign already
present on main. This adoption ships through Git. Evidence is in
`target/adopt-latest-toko/`.

## Workspace lock and documentation refresh

The workspace lock selects Platform 0.35.2 and Protocol 0.3.12. Sign and
Testkit continue to share Types 0.21.6. Testkit's default graph excludes
Platform and WAT, and its held-reply fixtures select Protocol's `http-request`
feature.

All nine publishable candidates retain their package inventories, normalized
manifest requirements and product files. Eight packaged locks gained compatible
supplier selections. The source and archive comparison is against the Toko
0.47.5 adoption and its checksum-verified registry comparison. This workspace
refresh ships through Git. Existing crates.io archives retain their release
locks.

Linux passed 121 workspace tests and doctests, the disposable signer keyring
checks and all three installed Testkit fixture checks. The simulator reported
all five fixture instances deleted. The documentation link check passed.
Evidence is in `target/deploy-pending/` and `target/sign-keyring.LFKp4m7t/`.

## Current workspace qualification

Toko Tooling 0.47.6 is selected in both workspaces, the managed snapshot and
CI. Snapshot and prepared-tool admission, formatting and workflow lint passed.
The workspace also selects Platform 0.35.3. The Platform patch retains the
previous supplier source and requirements. The additional asynchronous
dependency updates enter Sign through its keyring test dependencies.

All nine candidate inventories and product files match the previous packaged
candidates. Normalized manifest changes are limited to Toko's development pin.
Packaged locks additionally change Sign's Platform and keyring test selections.
Delivery is through Git. Existing registry archives retain their release locks.
On Linux, all 12 Sign library tests and the disposable keyring checks passed.
Comparisons and focused qualification logs are in `target/deploy-toko-0476/`.

## Earlier releases

The [release history through Toko Tooling 0.47.3](https://github.com/dragginzgame/ic-tooling/blob/da6b92a06607ada64fda9910c05a3d731e116d61/docs/release-ownership.md#release-history)
preserves first-publication receipts, completed cutovers and their verification.
