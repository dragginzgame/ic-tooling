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
   Record source, versions and verification in [release history](#release-history).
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

## Release history

The records below describe the sources, commands and hosts selected for each
delivery. See the [initial independent library publication](#initial-independent-library-publication)
and [first production cutover](#first-production-cutover-scope) for the first
replacement releases. [Unpublished development checkpoints](../releases/history.md)
preserve the earlier Stage 1–2 notes.

The maintainer approved independent group ledgers on 2026-11-15. The
[2026-11-18 hygiene and adoption audit](reports/audits/2026/11/18/code-hygiene-and-tt-adoption/01/report.md)
records checks from the local batch. The authorized delivery selected product
patches where packaged source or development-tool requirements differed from
the published archives.

### Toko 0.47.3 and Testkit 0.111.1 delivery

[`b176dbf`](https://github.com/dragginzgame/ic-tooling/commit/b176dbf6d51331537d3fa9e496d0daafa4f08281)
adopted Toko Tooling 0.47.3 and shipped Testkit 0.111.1. The managed snapshot
and both workspaces select the verified Toko archive. The six cache action
references select `5944f79a6b461cb01ae2aa3fbc227dbb05467ba3`.
The qualification fixes for issues #30 and #31 delivered through Git.

Snapshot admission, locked metadata, prepared-tool admission, formatting,
workflow syntax and setup diagnostics passed. The selected executable, catalog
and cache action bytes matched Toko 0.47.2.

Linux archive qualification passed the packaged CLI setup and cleanup,
installed held-reply and managed-server expiry checks. The extracted CLI from
`target/issues-30-32/` included its ordinary `setup` module and passed the
setup progress, status and refusal fixture. The `testkit-v0.111.1` tag resolves
to the release commit. The published
crate is byte-identical to the clean release preflight and its crates.io
index SHA-256 is `5136072e13e97e9a2f0e8625bbb4d7c7974c809c7f3e70ec765c4bffb05638c9`. Evidence is in
`target/library-release.UqfrzScj/`, `target/deploy-toko-0473/` and
`target/adopt-toko-0473/`.

### Consumer qualification hard cut

The fixes for [#25](https://github.com/dragginzgame/ic-tooling/issues/25),
[#26](https://github.com/dragginzgame/ic-tooling/issues/26),
[#27](https://github.com/dragginzgame/ic-tooling/issues/27),
[#28](https://github.com/dragginzgame/ic-tooling/issues/28) and
[#29](https://github.com/dragginzgame/ic-tooling/issues/29) ship through Git.
The Canic, Query and Scheduling checks run their current consumer entrypoints.
The historical Auth and Backup migration fixtures are retired.

All nine public package payloads, including normalized manifests and locks,
match the verified Toko 0.47.1 delivery after excluding Git provenance. The
batch needs no public version or registry upload. Packaging and final checks
are recorded in `target/deploy-hard-cut-25-29/`. Focused Linux runtime and
consumer evidence is in `target/issues-25-29/`.

The captured Canic Process run passed 21 Host and 44 CLI cases with the local
Process package in `target/canic-consumer.UvrJ5AFw/`. The Query capture
`target/query-consumer.K09OSA9Z/` selected local Text, preserved the external
lock and passed 22 presentation and topology cases. Scheduling's own editor
setup and both group transactions passed alongside Toko's coordinated and
multi-lock fixtures in `target/cargo-metadata-consumer.gj134Ocw/`.

### Toko 0.47.1 delivery

Both Cargo workspaces, the managed snapshot and the six CI cache-action
references select Toko Tooling 0.47.1. The Toko archive matches upstream
commit `39bf820e4e8ba2417fdf857108232c51fcc1a59c` and the crates.io checksum.
This Git delivery also includes the verified Canic selector fixes and
Scheduling comparison retirement.

Package comparison against the pre-delivery checkout and all nine verified
registry archives found unchanged product file inventories and contents. This
batch changes the Toko development dependency and associated packaged lock
record. Build, Sign and Testkit already selected Process 0.81.7 on the
integration branch. Their published requirements remain compatible with it.
No public versions advance in this delivery. Evidence is retained under
`target/deploy-toko-0471/`, `target/adopt-toko-0471/` and
`target/issue-23-24/`.

### Process 0.81.7 release

Process 0.81.7 shipped from
[`2df23bc`](https://github.com/dragginzgame/ic-tooling/commit/2df23bc16922ee599d1036e8f7c9320dfb12ce4f).
The packaged stdout-routing, PTY prompt and redirected stderr cases passed on
[Linux x86-64](https://github.com/dragginzgame/ic-tooling/actions/runs/46300546661/job/141464615273) and
[Apple Silicon](https://github.com/dragginzgame/ic-tooling/actions/runs/46300546661/job/141464615345).
The GitHub tag `process-v0.81.7` resolves to the release commit.

The crates.io archive matches the clean release archive and registry index.
The SHA-256 is `92393f64a4b627e2365e9f5a32bfab21738465a4a704206613a085f215265414`.
Evidence is in `target/deploy-process-0817/` and
`target/build-release.RPczR4OQ/`. Linux source checks are in `target/issue-22/`.

### Process 0.81.6 release

Process 0.81.6 shipped foreground stderr capture from
[`5a67adf`](https://github.com/dragginzgame/ic-tooling/commit/5a67adfa336d44af87900a0b8964f67ec42a1402).
The packaged prompt and pipe fixtures passed on
[Linux x86-64](https://github.com/dragginzgame/ic-tooling/actions/runs/46283041724/job/141409758322) and
[Apple Silicon](https://github.com/dragginzgame/ic-tooling/actions/runs/46283041724/job/141409758350).
The GitHub tag `process-v0.81.6` resolves to the release commit.

The crates.io archive matches the clean release archive and registry index.
The SHA-256 is `729e56f93d892a7de9e5acfb9dd2477d73b96cbf63ae634196bd48da7ca1d1c3`.
Evidence is in `target/deploy-process-0816/` and
`target/build-release.frdJ9FDq/`. Source and cross-Clippy logs are in
`target/issue-21/`.

### Toko 0.47.0 release

[53a2735](https://github.com/dragginzgame/ic-tooling/commit/53a27351ec9ecf6c8fbbb486355ab79946d7dd46)
adopted Toko Tooling 0.47.0 and shipped Sign 0.1.8 and Testkit 0.111.0.
Sign's keyring qualification uses the shared ICP CLI 1.9.0 selection.
Managed Testkit supports Linux x86-64 and Apple Silicon.

Both release tags resolve to the same GitHub commit. Linux archive
qualification passed for the packaged Sign keyring fixture and the Testkit
setup, cleanup, held-reply and expiry cases. The current Scheduling host
drivers passed against local Testkit 0.111.0. Both registry downloads matched
their qualified archives and the crates.io index checksums.
Evidence is in `target/deploy-toko-0470/`. Native Apple Silicon validation
runs asynchronously.

Local tool adoption and signer qualification evidence is retained in
`target/adopt-toko-0470/` and `target/sign-keyring.jNMmhCnI/`. The Sign
fixture refused ICP CLI 1.7.0. The older Canic signer patch refused the
read-only capture at `fab34358b50bc9039db3f5661e4f63ffdd82633d` in
`target/canic-signer.ljXUCF6o/`. Canic owns stable ICP CLI version admission.
The Linux Secret Service 6.0.0 provider passed Clippy and disposable signing,
cancellation and locked refusal. The Linux test dependency retained Secret
Service 5.2.0 through Keyring. See `target/ss.9zsVPp/target/sign-keyring.YAvAcGGk/`.

The signer-provider jobs on `ab89df2` both installed and verified the catalog's
ICP CLI 1.9.0, then passed the disposable credential-provider checks with
`SIGNER_TEST_ICP` set to the installed `.tools/ic/bin/icp` path.
[Linux x86-64 provider job](https://github.com/dragginzgame/ic-tooling/actions/runs/46281290152/job/141404215674)
and [Apple Silicon provider job](https://github.com/dragginzgame/ic-tooling/actions/runs/46281290152/job/141404215655).

| Published archive | Verified registry SHA-256 |
| --- | --- |
| `ic-host-sign-0.1.8` | `3dd5dfd27e2e066e020f82f677dd31ba2ad2f0df6b74e545352107e399d6fade` |
| `ic-testkit-0.111.0` | `5ff89efd9284a1408db549e53ae1068c5dbc6a79f753d953ea20c670508f6176` |

### Sign 0.1.7 release

[39b0c81](https://github.com/dragginzgame/ic-tooling/commit/39b0c8149ad1d08b50a2c9b9ff8c7c7d6848db90)
shipped Sign 0.1.7 with disposable keyring qualification for ICP CLI 1.9.0.
The release tag resolves to that commit on GitHub. At release time, shared CI still selected ICP CLI 1.7.0.

The packaged Linux suite passed all 12 library tests and the disposable
keyring checks with ICP CLI 1.7.0 and 1.9.0. The cancellation test returned
early once in source preflight and passed in isolation and in the archive
suite. The crates.io download matched the qualified archive byte for byte,
with SHA-256 `3cbd8e7a450710a4190f44979825137f72883addc1c9b1bc8dc9308441ae3c37`.
Evidence is in `target/deploy-sign-017/`. Hosted native validation runs
asynchronously.

### Testkit 0.110.7 release

[597af2b](https://github.com/dragginzgame/ic-tooling/commit/597af2b255620ceca5dd89d4fc8b5f4ae4e654a3)
shipped Testkit 0.110.7 with live PocketIC setup progress and explicit terminal
status. The release tag resolves to that commit on GitHub. The repository
adopted Toko Tooling 0.46.10 through the same GitHub delivery.

Linux archive qualification passed, including slow-download and failure
fixtures, managed CLI cleanup, held replies, and the adjusted real-server
expiry fixture. Scheduling's current host drivers passed against local Testkit
0.110.7. The crates.io download matched the qualified archive byte for byte,
with SHA-256 `5463264da5b8f41e3074e337f995348e08e2d450a380538cd6d75e7e96925167`.
Evidence is in `target/deploy-testkit-01107/`. Hosted macOS validation runs
asynchronously.

Linux source qualification passed Clippy, a fresh pinned download, setup
progress and failure fixtures, and the managed-run regression
(`target/issue-19/`).
[#19 — Show live progress while preparing PocketIC with ic-testkit-server setup](https://github.com/dragginzgame/ic-tooling/issues/19).

### Toko 0.46.8 release

[6239de7](https://github.com/dragginzgame/ic-tooling/commit/6239de7bd2e3ad688dc1715ecaa0498deea1ab57)
shipped Sign 0.1.6 and Testkit 0.110.6. Both use Types 0.21.6, and Testkit
uses Protocol 0.3.11 for held replies. The shared Toko Tooling 0.46.8 update
ships through GitHub for the other groups.

Both annotated tags resolve to the release commit on GitHub. Linux archive
qualification passed for both crates, including the installed PocketIC and
disposable Linux keyring checks. The current Scheduling host drivers passed
against local Testkit 0.110.6. Fresh crates.io downloads matched the
clean-source archives and registry index checksums. Evidence is in
`target/deploy-0468/`. Hosted native validation runs asynchronously.

| Published archive | Verified registry SHA-256 |
| --- | --- |
| `ic-host-sign-0.1.6` | `c67989e9298d6f2daf83723938e945fc41d5638604ef6ae0b01ee9a6c931ac46` |
| `ic-testkit-0.110.6` | `28d177dc996b7c6291506e41e3a648e1e517e445e8d9ec693a4968a97a3786c8` |

### Toko 0.46.4 release

All nine public crates shipped from
[496ca76](https://github.com/dragginzgame/ic-tooling/commit/496ca76220cf8e5a2938ec00d413e614b90fed21).
Eight annotated group tags resolve to that commit on GitHub. Sign 0.1.5
selects Platform 0.35.1 and Secret Service 6.0.0 on Linux. Testkit 0.110.5
selects Protocol 0.3.10 and Types 0.21.5 for its held-reply fixtures.

The release lock passed workspace Clippy and tests, Scheduling replacement
driver admission, and all Linux archive gates. The archive gates covered the
core PTY, installed PocketIC fixtures and disposable Linux keyring sessions.
All five PocketIC fixture instances were deleted. Fresh registry downloads
matched the clean-source archives byte for byte and the crates.io index
checksums. Local evidence is in `target/deploy-0464-final/`. Hosted native
validation runs asynchronously.

| Published archive | Verified registry SHA-256 |
| --- | --- |
| `ic-host-artifacts-0.80.9` | `6e4663171264c16016311a52ef2e4da62b653f409c162f45cc1e6812e07601b8` |
| `ic-host-fs-0.80.9` | `e4f8d75874d7320ab50edd12a371e772205403d672865c97976e1307f1d86215` |
| `ic-host-process-0.81.5` | `fd610ee00fe545a9af9fa8b14fc9085ac0cfbe720f82e13046bb31e9f49a37b8` |
| `ic-build-0.87.8` | `8a57ed48d7af7d5136401797b53998308c893e9c1869ac069b535b5c38d20057` |
| `ic-host-http-0.80.4` | `da55127d9c4719f82297600109befb0cadf7d493eed20c46764ae0ba8ccbfa11` |
| `ic-host-text-0.77.7` | `388290635dda1e6ba8cecc93d8fb9eaa7f08cc4051fecaeb50413adbf6ba0606` |
| `ic-cargo-metadata-0.1.4` | `af3c1b88254ce0475b30e68de0c922822932512ae6063b69627d7fa0019f6d3b` |
| `ic-host-sign-0.1.5` | `99824d4117ad3b90916280c509e17009b1bc2eb3eb93e94f01d1a0361ed5a38d` |
| `ic-testkit-0.110.5` | `f72c4ef2bc7cb1244d20e10d64416b8d8da4c5afda5018c476ae8253a75aadc6` |

### Toko 0.46.0 release

All nine public crates shipped from [5a154e3](https://github.com/dragginzgame/ic-tooling/commit/5a154e3777dc88da47d7cb214140c4c8d403ddff).
Eight annotated release-group tags identify this source. Build 0.87.7 keeps
Cargo’s lock constraint and honors the caller’s network mode. The packages
adopt Toko 0.46.0 and its Rust type documentation rules.

Workspace tests and Linux archive qualification passed with the delivery lock.
The installed simulator and disposable Linux keyring checks passed against
the published suppliers. Clean-source preflight archives match fresh registry
downloads byte for byte. Local evidence is under `target/deploy-046/`.

| Published archive | Verified registry SHA-256 |
| --- | --- |
| `ic-cargo-metadata-0.1.3` | `87dbdad5f251e952ed8581bac58f46eadbbc7859e20c008ab1b89f308a225536` |
| `ic-host-artifacts-0.80.8` | `4d8b55a21c287f361bdca10151f5404f5f658024b037284d83f8a7a7e3181041` |
| `ic-host-fs-0.80.8` | `4108c38f5cddb31fb982987a35522608f406a3e2d70d929667a69a391c52c80f` |
| `ic-build-0.87.7` | `7f5b7591e8a5814c48777eb290f71950dbd0eec8e46287f07aeadde9eb529e9c` |
| `ic-host-http-0.80.3` | `783b689bef6a85e345c2d092b0048f29805a737ab51de309d9471224401e14da` |
| `ic-host-text-0.77.6` | `66f7f31f73e23372ac5fb4ee8f429e0e082fe654bea86edbebd6315d20900042` |
| `ic-testkit-0.110.4` | `5617b2cbdc7adf055c6c7f4bdcbca8ad0ef5b367b65996acda10cad7fb79bb13` |
| `ic-host-sign-0.1.4` | `9bf1bb1e02da56e62d354a4bdd9eef8463f2dd39ffc25f478adcbadda4ab5e42` |
| `ic-host-process-0.81.4` | `11ea739ab482b78e71f7f044c8ea29e5225c3b2e751375cf20591de0489bb980` |

### Toko 0.45.23 qualification delivery

Both workspaces and the six CI cache actions select Toko 0.45.23. The verified
52-file snapshot changes the shared policy document. Git delivers the Cargo
network policy and Text release-group catalog fixes for issues #17 and #18.
The product source and public dependency requirements retain their published
versions. Linux core and Text archive qualification, disposable signer tests,
dependency-pin checks and the 13-manifest lint audit passed with the delivery
lock. Evidence is under `target/toko-04523/`.

### Toko 0.45.22 Foundation and Text releases

Foundation 0.80.7 and Text 0.77.5 shipped from [d2bb760](https://github.com/dragginzgame/ic-tooling/commit/d2bb7601d5aba24c0c5afc82bb725abba68dc879).
Both annotated group tags resolve to that commit on GitHub. The other groups
received the Toko development-tool selection through Git.

Linux archive qualification passed the method inventory, core build and foreground
terminal tests, and the Text rounding tests and doctest. A fresh registry consumer
reproduced the 17-method Store 0.1.0 inventory and verified byte-size promotion.
Each registry download matched the clean-source Cargo preflight archive.
Local evidence is under `target/deploy-04522/`.

| Published archive | Verified registry SHA-256 |
| --- | --- |
| `ic-host-artifacts-0.80.7` | `72ce4d058e0c7d95236311ac00bf274feefff7820dcbf70ad9528559db6ca491` |
| `ic-host-fs-0.80.7` | `cbb8bec15385be7577cae7630b6852744c1150993ef56931ec38c763ff1fc90f` |
| `ic-host-text-0.77.5` | `948047dbda816d2ed6dc22a5aef1a0bd4b356b1f007c87b2f48ed92c0904575f` |

### Toko 0.45.21 hygiene releases

All nine public crates shipped from [297c304](https://github.com/dragginzgame/ic-tooling/commit/297c304250c869b03f3de5faec957c1330fec37c).
The release updates packaged Rust layout and the Toko development dependency.
Eight annotated group tags identify the release source. The Canic qualification
runner changes ship through Git. Private Tools remains at 0.1.3.

Linux archive qualification passed for the four core crates, Text and HTTP,
then Cargo Metadata, Testkit and Sign against their published suppliers.
Installed PocketIC tests and disposable locked/unlocked keyring checks passed.
The delivery lock passed 110 workspace tests and one doctest. Each published
archive matches the clean-source Cargo preflight byte for byte. The three archive
gate directories and readbacks are indexed under `target/deploy-04521/`.
[Hosted release CI](https://github.com/dragginzgame/ic-tooling/actions/runs/44576208750)
runs asynchronously.

| Published archive | Verified registry SHA-256 |
| --- | --- |
| `ic-host-artifacts-0.80.6` | `85a2dde3da173216b499a8e272e226207577ef0ee0344e172e3d40b248af8030` |
| `ic-host-fs-0.80.6` | `ee05d23138ab61cb33014fb7d46983f21887e5eec0f9ce9bcf4c712a3643704b` |
| `ic-host-process-0.81.3` | `1b9e94a55e898dc6d6df8b156dd183eb299f136e8f848f139fbfd6151f0e02ed` |
| `ic-host-text-0.77.4` | `cec976fd35c86caa0bef16c93e9a28df5856a90df08d1ff0f86a0af08f3764cb` |
| `ic-host-http-0.80.2` | `053ccca4c99994e2cfa7d6849ac31bf5fe690b075a02beb1e6af3e57a383a7ba` |
| `ic-build-0.87.6` | `852396d507ad6c9c1afe944b2ee0956b85a0219348290ba38a9cc60f387ececc` |
| `ic-cargo-metadata-0.1.2` | `7d0852415b366c827ef7fa681df95dbbbdebd997d1468f76433f686329e84b82` |
| `ic-testkit-0.110.3` | `0b04e07e411ea98842fedb02173150d51869c9c4a6c105dede249369322d7b2c` |
| `ic-host-sign-0.1.3` | `153354139396a93dd725259dd4fc3adfb752cdf6919aa7d6e4f35bfcbabacb01` |

### Toko 0.45.13 rules/hygiene cohort — 2026-11-19

Both workspaces select Toko 0.45.13, published source
`aa962a23937b9daea4b15521b7af7e5c15eac54f`, archive SHA-256
`8e5ed346b3e29656bd1521a24ec326e40236bd1ba9101e807684cfd77d8dcbe9`.
The canonical exporter retains the 50-file selection; only baseline bytes change.
CI's six cache-action references advance to that source with identical action
bytes, and shared diagnostics remain byte-identical to the qualified 0.45.11 helper.

The ordinary tooling dev-dependencies pass the all-target,
all-feature compiler/lint gate without marker exceptions. Each member declares the
intentional cargo-machete exemption. Existing member-manifest values and all
non-Toko lock selections are preserved. Module ordering, typed negative assertions
and the canonical compiled server example are qualified in the
[rules/hygiene report](reports/audits/2026/11/19/toko-0.45.13-rules-and-hygiene/01/report.md).
The maintainer authorized deployment from `main` to `origin/main`. Public source
layout/example changes select Foundation 0.80.5 (both members), Process 0.81.2,
Sign 0.1.2 and Testkit 0.110.2. APIs and runtime function bodies are unchanged;
compatible patches deliver their new packaged source and documentation.
Build and Cargo Metadata have private test/tooling changes only; HTTP and Text
have tooling-only metadata changes. Their runtime source matches the verified
published archives, so those groups and private Tools receive Git delivery only.
The supplier-minimum updates in the workspace qualify its selected graph; they
are not a new publication of an unchanged consumer contract.

Pre-existing external lock updates are retained under
`.git/release-state/toko-0.45.13/` and excluded from the delivery graph. That scoped
graph passes all-feature workspace Clippy and tests, including the compiled
server example. The final Linux core archive gate passes at
`target/build-release.kNWOlSyD`, including native terminal and real-Wasm checks,
Clippy and Rustdoc. Current sibling qualification is not selected for this
body-preserving supplier batch, matching the preceding release boundary.
Original native-host receipts retain their identities; no fresh macOS result is
claimed. The complete Testkit/Sign archive gate passes at
`target/library-release.bP16In3g`: default/feature isolation, compiled example,
installed CLI lifetime/failure cleanup, three held-reply/clock checks with all
five instances deleted, two managed-server cases and three encrypted real-provider
cases with no OS prompts or external sockets.

All five selected versions are published and unyanked from
[`bcb47fe96413ac617be4fd0114fbfc5ab94b0d55`](https://github.com/dragginzgame/ic-tooling/commit/bcb47fe96413ac617be4fd0114fbfc5ab94b0d55).
The four pushed tags `foundation-v0.80.5`, `process-v0.81.2`, `sign-v0.1.2` and
`testkit-v0.110.2` name that source. Build, Metadata, HTTP, Text and private Tools
have no version/tag/publication in this cohort.

| Package | Registry/archive SHA-256 |
| --- | --- |
| `ic-host-artifacts` 0.80.5 | `814abdb7bbdfc539465ae8c2eafdfe07e53b3b4a4a53a96c360f96662dd0aee7` |
| `ic-host-fs` 0.80.5 | `8ead8b959e065345dff20ce129f79af0877b8123a893517a5eec4e3738b93e9f` |
| `ic-host-process` 0.81.2 | `14eb81da7376ef220b5c3c1ba231f5e129de622bea47b977bd734357c2571102` |
| `ic-host-sign` 0.1.2 | `bb94f9580f6e05c91b46293966845e3142713aa09c8453068363fdecda651446` |
| `ic-testkit` 0.110.2 | `a099c0ffe0b615664ad66484e4796e09a574a91153635c93dfa8fc37cec60f31` |

Clean publication dry runs match their qualified source, licences and normalized
manifests. Complete resolved dependency tuples agree after admitting the selected
cohort's same-version local-to-registry source/checksum projection; unused patch
records are not resolved dependencies. Each final archive carries its clean
tagged VCS identity. Fresh registry downloads are byte-identical to the recorded
preflights, and fresh index records match these checksums. Original upload intents
and statuses are retained. External lock updates are restored with only the five
local release identities advanced; locked metadata and snapshot admission pass.
Post-push review found no additional actionable drift in the delivered scope.
[Source-push CI](https://github.com/dragginzgame/ic-tooling/actions/runs/44496986641)
started asynchronously; no whole-run pass is claimed.
Logs, comparisons and preflights live under
`target/deploy-toko-0.45.13/`; source/push/upload custody lives under the recovery
directory above. Hosted CI runs asynchronously.

### Toko 0.45.11 delivery — 2026-11-19

Both maintained workspaces select published Toko 0.45.11, source
`8f88a2e0e223298e0e7d2dda866a69dc32552643`, archive SHA-256
`bf733054c231d91c9260a18f4d160aea4a03b1c7d22940333c3c82f4ac0e4348`.
The canonical exporter retains the 49 existing files and selects the fixed shared
setup module as a fiftieth file. Existing executable, baseline, tool-catalog and
CI cache-action bytes are unchanged from the pending 0.45.10 selection. The six
CI action references select the published 0.45.11 source. All other locked records,
including pre-existing compatible updates, are preserved byte-for-byte.
The [0.45.10 hygiene report](reports/audits/2026/11/19/toko-adoption-and-code-hygiene/01/report.md)
retains the target-guard review and its original findings. The remaining
[Toko Tooling #398](https://github.com/dragginzgame/toko-tooling/issues/398) gap is
now fixed, and the local sanitizer/command-capture copy is replaced by the shared
helper. The 69-check [consumer qualification](qualification/ci-setup.md) covers
redactions, command status, failure custody and both shared-helper call sites.
The maintainer authorized deployment from the normal checkout on `main` to
`origin/main`. This increment uses the private Tools maintenance path. Comparison
against all nine verified published archives admits identical file inventories,
source, tests, licences and original member manifests. Normalized manifests and
complete packaged locks differ only in the disabled `cfg(any())` development-tool
selector; VCS provenance advances independently. No public normal/build dependency,
runtime contract or product version changes. Under the pinned publication-impact
rule this requires Git delivery, with no version bump, release tag or crates.io
upload. Tools 0.1.3's maintenance note remains pending for its next actual release.

The scoped delivery lock changes only Toko from the committed baseline. All
pre-existing compatible lock updates are preserved separately and restored after
the commit. Package comparison evidence is under `target/deploy-toko-0.45.11/`;
source, push and recovery records are under `.git/release-state/toko-0.45.11/`.
The 69-case diagnostic result is reused for unchanged helper/wrapper/fixture and
workflow bytes; snapshot/selection admission is checked with the scoped lock.
No product archive gates or native-provider suites are repeated for this private
maintenance. Hosted CI starts asynchronously after the `main` push.

### Hygiene cohort — 2026-11-18

The maintainer authorized deployment on `main` after the complete hygiene pass.
Fresh registry downloads verify the nine predecessor archives. Their packaged
sources differ; the fixed policy's publication-impact rule therefore selects
Foundation 0.80.4 (both members), Process 0.81.1, Build 0.87.5, HTTP 0.80.1,
Text 0.77.3, Cargo Metadata 0.1.1, Testkit 0.110.1 and Sign 0.1.1.
No public API or runtime behavior changes; the private qualification command's
Clap migration remains private Tools maintenance at 0.1.3.

The delivery lock excludes pre-existing unrelated compatible updates. That exact
dependency graph passes all-feature workspace Clippy and 110 tests, with the
nine opt-in native/installed cases ignored in that selection and run separately
by the archive gates below.
The final Linux core archive gate passes at `target/build-release.MYGN6NGd`,
including real Wasm/foreground-terminal checks, Clippy and Rustdoc. Current
sibling qualification is not selected, matching the preceding supplier release
boundary. No fresh consumer or macOS runtime result is claimed. Body-preserving
AST comparison and prior native receipts support the unchanged runtime paths;
hosted CI remains asynchronous and is not a publication gate added by this batch.
HTTP/Text's archive gate passes at `target/library-release.JhYnepvv`.
The first combined Metadata/Testkit/Sign attempt, `target/library-release.N6AZ9zvI`,
passes installed held-reply/clock checks but then rejects Sign's feature flag in
a Testkit-only Cargo command. That is failed evidence, not a passing gate.
The runner now selects `cli,held-reply-fixtures` for that command alone; both
installed managed-server tests pass in the focused regression. The corrected
complete combined gate passes at `target/library-release.1P6VFR8C`, including
default/feature graph isolation, installed CLI lifetime/failure cleanup, three
held-reply/clock fixtures with all five instances deleted, two managed-server
cases and three encrypted real-keyring cases with no prompts or external sockets.
Its capture records `0b7bc8d` plus the exact runner patch committed as `bbb43fe`;
product package payloads are identical across those commits.

All nine versions are published and unyanked. The five tags
`foundation-v0.80.4`, `process-v0.81.1`, `build-v0.87.5`, `http-v0.80.1` and
`text-v0.77.3` point to
[`0b7bc8d4533cbf3b17012c277a7d3108fac534f7`](https://github.com/dragginzgame/ic-tooling/commit/0b7bc8d4533cbf3b17012c277a7d3108fac534f7).
The three tags `cargo-metadata-v0.1.1`, `testkit-v0.110.1` and `sign-v0.1.1`
point to the runner correction at
[`bbb43fe7bd19844c8b9a432ccc3904d80c56c77e`](https://github.com/dragginzgame/ic-tooling/commit/bbb43fe7bd19844c8b9a432ccc3904d80c56c77e).
Both commits are delivered to `origin/main`.

| Package | Registry/archive SHA-256 |
| --- | --- |
| `ic-host-artifacts` 0.80.4 | `25b9f9af060b2bf848d187c05f2d693f43071fbc83f7fa11f7851bf5aeabf14a` |
| `ic-host-fs` 0.80.4 | `1c71abeb51cc1eeddd16f2d1921681b3c10c7c3ebec650acb3415536acb312db` |
| `ic-host-process` 0.81.1 | `7550c8620d49b27325f8892de9988bc1b958f8d1e1de8e4cd35e5de547d985a8` |
| `ic-build` 0.87.5 | `b38e892aebd7f55f8a56e3e0c7b1859a741c7705d20464235c42bb3c491936c4` |
| `ic-host-http` 0.80.1 | `2254da4d06cb421c2c91f4146d25bb7a9279a856c5404d52d341d7ded896147d` |
| `ic-host-text` 0.77.3 | `766a420ee726425e3a1ae3266ce371f54108f3cad41d2997721f06f41561a2ab` |
| `ic-cargo-metadata` 0.1.1 | `93af1e9fa2f41a5ab668ed1d8721a24e841420337ff26bf2f7a18dc3ac04ef24` |
| `ic-testkit` 0.110.1 | `052af01be87faebce4477a8dcad538601bb2cec70cd8eee13dad4412cc389963` |
| `ic-host-sign` 0.1.1 | `396736fe9e830b17bbaffe385b88b2f0d1de8ea366c5693f00d4d05972e594ee` |

Each clean publication dry run matches its qualified source, licence and
normalized manifest. Dependency records agree after admitting only the published
cohort's same-version local-to-registry source/checksum projection; unused
qualification patch records are not resolved dependencies. Publication archives
carry their clean tagged VCS identity. Fresh registry downloads are byte-identical
to the preflight archives; fresh index records match these checksums. Separate
intents, upload statuses and failed evidence are retained before each upload.
Unrelated compatible lock updates are restored with only local release identities
advanced; locked metadata and snapshot admission pass after restoration.
Post-push review found no further actionable drift in the delivered scope.
[Source-push CI](https://github.com/dragginzgame/ic-tooling/actions/runs/44391538171)
started asynchronously; it is not recorded as a whole-run pass.
Recovery and scoped lock copies live under
`.git/release-state/hygiene-2026-11-18/`; logs and archives are under
`target/deploy-hygiene/` and the named archive-gate attempts.

### Toko 0.45.0 adoption

The maintainer authorized delivery of the developer-tooling adoption on
2026-11-17. Both maintained workspaces select Toko 0.45.0, authenticated registry
archive SHA-256 `3789a925c1165317eff84cc80436195b66c0478b0c2b441bc2f1a755caf6a23a`.
The canonical exporter refreshes the existing 49-file selection; common executable
and catalog bytes are unchanged. CI's cache action selects published source
`53c0eba3b1b207e0cd9e747eece438e21b693261`, with identical action bytes to the
previous pin. Snapshot admission, independent qualification pin admission,
prepared-tool checks, formatting and actionlint pass.

This delivery belongs to the private Tools group and changes no library or
product CLI contract. Existing product versions remain published; a contributor
snapshot refresh does not require their republication. Unrelated compatible lock
updates are preserved separately from the delivered Toko selection and restored
uncommitted. Recovery copies live under `.git/release-state/toko-0.45.0/`.
The adoption's hosted CI runs asynchronously after the `main` push.

### Independent library publication

#### Signing cohort — Process 0.81.0 first

The maintainer authorized deployment on 2026-11-17 from `main`, selecting Process
0.81.0, Build 0.87.4, Testkit 0.110.0 and initial Sign 0.1.0. Process's finite owned
input breaks `Input`/`Policy` Copy. Build erases supplier types and takes a patch;
Testkit exposes the Process report in `Stopped` and therefore takes a minor.

Process 0.81.0 is published from `0908efd0a94e1284f8f79c81902c1ee75db9d497`, tagged
`process-v0.81.0`, with registry/archive SHA-256
`1b81431d49e906feee6812a4fa8539feea57803f9937b926472ae947fa9bf6c5`.
Fresh registry download matches publication preflight exactly. Linux's full
Build/Process archive gate passes at `target/build-release.FtEYRfxL`; the same
native archive phase passes on both macOS hosts in
[candidate CI](https://github.com/dragginzgame/ic-tooling/actions/runs/44173667281).
Those jobs subsequently fail in the separate Sign offline dependency step; this
does not turn that failure into a passing overall job or invalidate Process's phase.

Clean publication admission matches source, licence, normalized manifest and all
resolved dependency records. The gate archive also has three unused patch records
that Cargo omits from the publication lock; its hash is therefore different.
The mismatched comparison and initial intent are retained, the corrected exact
publication identity was recorded before upload, and no tag was rewritten.

Build 0.87.4 and Testkit 0.110.0 are published from
`23f80e236343d7ff8ec070536863daecb89c77ec`, tagged `build-v0.87.4` and
`testkit-v0.110.0`. Fresh registry records and archives match their publication
preflights exactly:

| Package | Registry/archive SHA-256 |
| --- | --- |
| `ic-build` 0.87.4 | `64d0ba66cf80b92d3443fc367f8a9603aea2a1b245985788e41f202dae093efd` |
| `ic-testkit` 0.110.0 | `16709c74c5c169ea786224ea8e10a8b45446219000c18c441e8aa73bd1409252` |

The complete Linux Testkit archive/CLI/installed gate passes at
`target/library-release.14Ds7w3H` against published Process 0.81.0. Source,
normalized manifest and complete dependency lock match its publication archive;
only VCS identity advances. Build's source/manifest also match its gate. Its lock
adds registry source/checksums for the same three qualified local suppliers;
published supplier source matches. Fresh publication preflights compile both
packages against registry dependencies.

Sign's extracted archive/default graph/installed provider gate passes at
`target/library-release.6ZHdt40t`, including all three real Linux keyring cases.
The source-`70008d3` preflight archive is byte-identical to that qualified archive;
the final publication's VCS-only difference is admitted below.
Sign 0.1.0 is published from `4bfc9c484e5e92dbb84848398532b11bab095fdf`, tagged
`sign-v0.1.0`, with fresh registry/archive SHA-256
`12030a41c06a4c26ab0d61ef3dfc6559fde329c10c2bc69e565b27a6b226bff2`.
Fresh download matches the final all-features publication preflight exactly.
The final archive matches qualified source, tests, normalized manifest and the
complete dependency lock; only VCS metadata advances for final notes and the
CI budget correction. All three actual provider jobs pass in
[native CI](https://github.com/dragginzgame/ic-tooling/actions/runs/44178285784)
from `70008d33bc2f9d0822b79a2606d9facf5a9cefca`. Both macOS architectures prove
exact update/status signing, missing/locked refusal, network denial and cleanup.
The fixture preauthorizes only its own empty item before ICP populates it, and
uses the native CLI to delete that legacy item. No operator credentials or ACLs
are accessed. Linux and ARM macOS's separate library jobs also pass. Intel's
separate library compilation exceeds its provisional four-minute limit; the
eight-minute correction is delivered without waiting on broad hosted CI.
Producer [Tooling #12](https://github.com/dragginzgame/ic-tooling/issues/12) is
closed. Consumer implementation and installed Backup acceptance remain in
[Canic #5](https://github.com/dragginzgame/canic/issues/5).

The scoped release graph retains Protocol 0.3.3, Nix 0.31.3 and thiserror 2.0.18;
the concurrent compatible lock updates, including Protocol 0.3.5/Nix 0.31.4,
are restored after delivery with the released member versions and left uncommitted.
Clap 4.6.8 and Zeroize 1.9.2 are needed by the new Sign selection. New first-party
suppliers select published Platform 0.34.15/Types 0.21.2; the admitted new native
suppliers are current. Optional thiserror 2.0.21 refresh is deferred to dependency
maintenance: the existing native PocketIC 16.1.0 graph requires exactly 2.0.18.
This is a release disposition, not a permanent independent-core hold.

Evidence and bounded recovery state live in `target/deploy-sign/` and
`.git/release-state/sign-0.1.0/`. Other published groups are unchanged.

#### Testkit 0.109.0 delivery

The maintainer authorized deployment on 2026-11-17 from this checkout's `main`.
[IC Tooling #11 — Support bounded clock progression with held Testkit replies](https://github.com/dragginzgame/ic-tooling/issues/11)
adds `Fixture::advance_time` at the existing exclusive controller, preserving
immutable replies, original HTTP expiry and consumed-before-dispatch release.
Interrupted clock transitions refuse further control. The new public error
variants require a minor release for exhaustive matches. Other public packages
and dependency requirements are unchanged; private Tools notes remain pending.

The complete Linux Testkit archive gate passes at `target/library-release.ZLBFiAoX`
with committed dependencies: lint, default/optional graph isolation, unit/docs,
CLI setup/lifetime, three installed fixture cases and two installed server cases.
Independent inventory observes all five fixture instances deleted. The clock case
qualifies release across 31 seconds and at original HTTP dispatch + 60 seconds,
then refusal one nanosecond afterward without application bytes. All fixture
source bytes are compared again at versioned publication admission. No new
Canic execution or native macOS acceptance is claimed; hosted CI is asynchronous.

Unrelated dependency lock updates are saved under `target/deploy-clock/` and
excluded from the release selection. Restore them with only Testkit's member
version advanced. Canic owns its same-receiver adoption and application assertions.

Published from `1fdd03705377c1a74211ec1f4ca9a15440adc0a0`. `main` and annotated
`testkit-v0.109.0` were pushed atomically and remote identities verified.
Clean-source Cargo publication preflight and upload passed with all features.
Versioned archive sources match the qualified candidate exactly, the normalized
manifest differs only in package version, and provenance identifies the clean
release commit and package path.

The non-yanked registry archive SHA-256 is
`6405078e5332b34ab898d4c32c41f39b358655bb3d4aae508d3ff17f781cf66c`.
Downloaded bytes match both approved preflight and upload archives. Evidence and
recovery locks remain under `target/deploy-clock/`; unrelated lock updates are
restored with Testkit 0.109.0 and remain uncommitted. Post-push review of the
controller, uncertainty boundary and installed callers found no further defect.

#### Process 0.80.5 and Testkit 0.108.1 delivery

The maintainer authorized deployment on 2026-11-17 from this checkout's `main`.
Moving inline tests and the private fixture constructor changes both package
payloads, so their compatible patch releases are selected. Runtime behavior,
public APIs and dependency requirements are unchanged. Scanner setup diagnostics
ship through Git; the private Tools ledger stays pending.

Release gates use the committed dependency selection. Concurrent Protocol,
Clap/Nix and Zeroize updates are preserved under `target/deploy-scanner/` and
excluded from publication; restore them with the two released member versions.
The native Build/Process archive gate passes at `target/build-release.XWtmn8e5`;
Testkit's complete archive/CLI/installed-simulator gate passes at
`target/library-release.UJu3W7Jy`. Both macOS Process targets pass all-target
Clippy for the relocated tests, without claiming native execution. Scanner setup
has 57 passing failure/redaction/reporting checks and actionlint acceptance.
Hosted native CI remains asynchronous; successful setup runs do not prove a
hosted failure-artifact upload. Final publication admission verifies the versioned
archives against these qualified source trees before upload.

Published from `02ac139f175069e4809c93aab428ddaee30eca17`; `main` and annotated
`process-v0.80.5` / `testkit-v0.108.1` tags were pushed atomically and their remote
identities verified. Clean-source Cargo publication preflight and upload passed
with all features. Extracted source/licence bytes match the qualified candidates;
normalized manifests differ only in the selected package versions. Provenance
identifies the clean release commit and exact package directories.

| Published package | Verified registry/archive SHA-256 |
| --- | --- |
| `ic-host-process` 0.80.5 | `73930a7f8d56062e7fa5c8821b5259b355ea841e9137842644619bfbbe8927b2` |
| `ic-testkit` 0.108.1 | `dae330c65abdc613e8bfdabe5d45bbfcc613c48a1d9f0f250194608f6b1291e9` |

Both registry records are non-yanked; downloaded archives match the verified
preflight/upload bytes. Publication logs, source comparisons, registry records
and recovery locks remain under `target/deploy-scanner/`. The concurrent lock
edits are restored with released member versions and remain uncommitted. The
post-push review of the release and its affected callers found no further defect;
hosted native CI runs asynchronously.

Toko installed the registry Testkit 0.108.1 CLI in release profile. Its version,
offline prepared-tool receipt and prepared-server admission checks pass; the
selected executable and verification output are retained in the same evidence root.

#### Foundation 0.80.3, Process 0.80.4 and Testkit 0.108.0 delivery

The maintainer authorized deployment on 2026-11-17 from this checkout's `main`
to `origin/main` and crates.io. Foundation's module layout changes affect its
package payloads, so both coordinated members advance. Process relaxes its
libproc requirement; Testkit adopts Protocol 0.3 and compatible WAT/validator
requirements, with a minor release for its exposed encoder-error type identity.
Existing compatible foundation/Process dependency minimums remain unchanged;
Build and the other library contracts need no release. Private repository fixes
ship with this commit; the private Tools ledger remains pending.

The module-layout cleanup moved six Rust files into their existing directories
as `mod.rs`, preserving source bytes and module paths. Canic qualification
generators use the same layout and ordinary child discovery; this does not renew
historical consumer acceptance. Focused Clippy/formatting checks and 28 module
tests passed; evidence remains under `target/module-layout-review/`. Qualification
path-resolution acceptance remains with the [source-capture checks](qualification/local-sources.md).

The Build/Foundation/Process archive gate passes at `target/build-release.Q6xVhMK1/`.
Testkit's archive gate at `target/library-release.Ss7XdgVq/` passes package/source,
feature graphs, Clippy, unit/docs, CLI and all four installed fixture/server cases.
Its first CLI attempt was refused by sandbox loopback restrictions; remaining
stages passed with local-port access against the same extracted source and tools.
Versioned Scheduling replacement admission passes at
`target/scheduling-new.6tFpSuVA/`. Version preparation changes package metadata,
not qualified Rust implementation. Native CI remains asynchronous by maintainer
direction; prior native evidence is not relabelled as a new pass.

Cargo selected non-yanked Protocol 0.3.3 during preparation. Its archive SHA-256
is `4676f2fabfff6a9aab9d6cccdf2a5870059e88b21345bc1913818be621dc1f34`;
the HTTP encoder is byte-identical to reviewed 0.3.2. The compatible minimum stays
0.3.2. Concurrent lock selections are retained under `target/deploy-ranges/` for
restoration after publication.

Published from `78f1d2fbfbda6cac3b39f49dfe8aaa3c26472135`. `main` and annotated
tags `foundation-v0.80.3`, `process-v0.80.4` and `testkit-v0.108.0` were pushed
atomically and their remote identities verified. Clean-source Cargo publication
preflight and upload passed with all features. All four non-yanked registry
records and downloaded archives match the preflight/upload bytes:

| Package | Archive SHA-256 |
| --- | --- |
| `ic-host-artifacts` 0.80.3 | `54cd6b9013ecab7db68af690e5c77157289ec007faec965e1d8b1ad1d5f6a43f` |
| `ic-host-fs` 0.80.3 | `90a8189bf22f96b959a03c16c11db97c69032825be4dae8e5078249a17034d41` |
| `ic-host-process` 0.80.4 | `a88492b7a656509c3664f4f4ea68d5cf5303c3ec1c22bc64d6f4c41ded6128a3` |
| `ic-testkit` 0.108.0 | `6fa2e6157d27d15ba1bc93923adc3221e1c09f9f28ec2f8bdde09b04b528cf80` |

Archive provenance identifies the exact clean release commit and package paths.
Evidence is retained under `target/deploy-ranges/`. Post-push review of the
published package boundaries and affected qualification callers found no new
actionable defect. Hosted CI remains asynchronous; sibling delivery is separate.

Toko installed the registry Testkit 0.108.0 CLI in release profile. Its reported
version, offline Toko receipt admission and offline prepared-server check pass.
Pre-existing Clap/Nix lock updates are restored as uncommitted working changes
after delivery, with the released member versions preserved; they are not part
of the release commit or its qualification claim.

#### Process 0.80.3 and Cargo metadata 0.1.0 delivery

The maintainer authorized libproc adoption and deployment with Tooling #8's fix.
The selected publishable groups are Process 0.80.3 and Cargo metadata 0.1.0,
delivered from this checkout's `main` to `origin/main` with annotated tags
`process-v0.80.3` and `cargo-metadata-v0.1.0`, then crates.io publication.
Build/Testkit need no new release: their existing compatible Process requirements
already admit the patch. The inherited Protocol 0.2.8 lock selection is retained;
it is outside these packages' graphs and does not claim new Testkit qualification.

Published from `de86fe21dc746eda79e662008f0d670f20970ac7`; `main` and both annotated
tags were pushed atomically and their remote identities verified. Clean-source
Cargo publication admission passed; source/tests, manifests, licence and clean
VCS provenance match the release. Registry readback is non-yanked and byte-identical
to preflight and uploaded archives:

| Package | Archive SHA-256 |
| --- | --- |
| `ic-host-process` 0.80.3 | `2b473c407b5d0e39597559bb9b506637849c6e7ad540ef45ab3b566b97244f82` |
| `ic-cargo-metadata` 0.1.0 | `5430d9278184df2c90d096712bd44b5dffa5c619dba550a646ee979c13400d0d` |

Toko installed the released metadata command in release profile (17-second
compilation); offline tool admission passed. The installed command passed all
Toko coordinated/multi-lock and Scheduling Timers/Jobs transaction checks under
`target/cargo-metadata-consumer.vDBN9VkA/`. Tooling #8 is closed; adoption and
delivery in receiving repositories remain with their owners.
Post-push review of the delivered package boundaries and directly affected
archive/consumer callers found no actionable defect. No new native runtime CI
pass is claimed. Publication admission was followed by root-lock resolution drift;
both variants are retained in the release evidence. Rechecking the committed
inputs left the root lock unchanged and produced byte-identical archives before
upload. The final checkout retains the committed selection.

The libproc archive and source review are recorded in
[Process execution](process-execution.md). Both macOS targets pass all-target
Process Clippy with libproc 0.15.0. This is cross-compilation evidence, not native
runtime acceptance. Linux packaged Build-stack unit/PTY tests, Clippy and docs
pass at `target/build-release.u9sAKBc9/`; only Process is selected for publication.
The metadata editor's selected Linux archive gate passes at
`target/library-release.xHftYEED/`. Existing actual Toko/Scheduling transaction
acceptance remains bound to its captured sources; registry installation and its
fresh consumer checks are verified above. Logs are under `target/deploy-metadata-libproc/`.
The existing CI matrix owns native runtime acceptance asynchronously, under the
maintainer's explicit direction to push without waiting for CI.

Process qualification adapters select 0.80.3 while retaining their source-drift
refusals. Updating a supplier selection does not claim a new Canic migration;
its earlier source-bound evidence remains historical. The archive gate now runs
Clippy before its expensive runtime checks.

#### Testkit 0.107.4 publication

Published on 2026-11-16 from `67ac61f89a7311e278027bee3078de7e24a0a241`.
`main` and annotated tag `testkit-v0.107.4` were pushed atomically and verified.
Cargo's clean-source, all-feature publication admission passed before upload.
The non-yanked registry archive is byte-identical to both dry-run and uploaded
archives, SHA-256 `8629db43fa7a3e3655184c6173a5ccdecf67a87d29f0c929228bec7f8a1c392b`.
Its clean VCS provenance, source, original/normalized manifests and licence match
the release and qualified candidate. A registry-only consumer resolves exact
Testkit 0.107.4 with exact Protocol 0.2.7 and held-reply fixtures without overrides;
[Tooling #9](https://github.com/dragginzgame/ic-tooling/issues/9) is closed.
Post-push review of the delivered package and directly affected callers found no
actionable defect. No new native macOS pass is claimed.

The maintainer authorized Protocol adoption and deployment on 2026-11-16.
The selected public group is Testkit 0.107.4: the optional setup/check/run CLI and
a compatible Protocol requirement from 0.2.7. Delivery uses this checkout's
`main`, `origin/main`, annotated `testkit-v0.107.4`, and crates.io. Other public
package source/requirements are unchanged; the root's added optional CLI
dependencies are used only by Testkit. Qualification/documentation maintenance
delivers through Git, with the private tools ledger remaining pending.

Protocol archive identity and the unchanged HTTP encoder are recorded in the
[adoption review](qualification/platform-adoption.md#protocol-027-deployment).
The selected complete local gate installs and exercises the extracted Testkit
archive, including feature isolation, lint/docs, managed-server and held replies.
Hosted native CI runs asynchronously; earlier macOS passes are not new CLI or
Protocol acceptance. Registry installation is verified separately from archive
qualification; its receipt is recorded below.

The complete Linux gate passed at `target/library-release.KR6eIDms/`: default
and enabled-feature lint/tests/docs, isolated dependency graphs, installed
archived CLI setup/IO/failure/cleanup, both held-reply checks with three observed
deletions, and both managed-server installed checks. Source/tool hashes remained
stable. Its precommit archive SHA-256 is
`f730d5125d08ff0e006e71f6a87695510323551eb4948ec82f37306c79bc7625`.
The current Scheduling pressure/held-upgrade pass and exact Protocol admission
are retained at `target/scheduling-new.wJUWIZWv/`. Logs, independent lock-drift
refusal and registry observations are under `target/deploy-01074/`.

The existing Toko installer successfully installed the published `cli` binary in
release profile, then admitted that exact selection with offline `--check`.
`--version` reports `ic-testkit-server 0.107.4`; offline prepared-server admission,
piped input/output, preservation of child exit 23 and independent endpoint closure
pass through the registry-installed executable. Installer compilation took 106
seconds; its phase log, selected path and runtime evidence are retained under
`target/deploy-01074/`. Tooling #10's remaining native-host acceptance stays with
asynchronous CI; registry delivery and supported installation are complete.

Subsequent [CI run 43968510609](https://github.com/dragginzgame/ic-tooling/actions/runs/43968510609)
at `a00f69718564c323ac96812c6986a82c8a872533` passed on Linux and both native macOS
architectures. Every library lane passed actual setup, CLI cleanup and packaged
library acceptance; the Build-stack lanes also passed. Tooling #10 is closed.

#### Testkit 0.107.3 publication

Published on 2026-11-16 from `3c3fd63a6c16f4f1c38eef7984d211791022ba37`.
`main` and annotated tag `testkit-v0.107.3` were pushed atomically to the canonical
GitHub repository. Cargo verified the clean committed package before upload.
Registry readback is non-yanked and byte-identical to the uploaded archive, with
SHA-256 `f1abdecdc13e767e8f5f7f83f2c19e48a414d6a7eea2e2ffdbfe95222c56d6c2`.
The index checksum, clean Cargo VCS identity, source/examples, original/normalized
manifests and licence match the release source. Protocol is 0.2.6, Types remains
compatible with 0.21.2, and the optional Host dependencies resolve from crates.io.
Toko 0.44.11 is installed and selected in both maintained workspaces and the
reviewed cache actions. Hosted CI is asynchronous; no new native macOS result is
claimed. Post-push review of the delivered package and its archive/CI callers
found no actionable defect. Canic adoption remains with
[Canic #15](https://github.com/dragginzgame/canic/issues/15).

The maintainer authorized Toko adoption and deployment on 2026-11-16. The selected
public group is Testkit: compatible opt-in managed-server APIs and Protocol 0.2.6.
Other libraries have no changed public source or runtime requirements; the
inactive Toko marker does not require their republication. The private tools
ledger stays pending and its qualification maintenance delivers through Git.
Delivery uses this checkout's `main`, `origin/main` and `testkit-v0.107.3`, with
crates.io publication after local archive qualification and package admission.
Hosted native CI remains asynchronous under the existing patch-release policy.

The Testkit archive gate now selects both optional features and qualifies the
managed-server refusal tests and two installed lifecycle checks from the extracted
archive, alongside the existing held-fixture tests and independent deletion
observation. It additionally requires absolute `TESTKIT_SERVER_ARCHIVE` and
`TESTKIT_GZIP` inputs, whose hashes are retained with the launcher/server hashes.
Hosted setup selects `archive.gz` from the launcher's verified bundle and
`/usr/bin/gzip`; neither ordinary tests nor the archive gate download assets.
The existing bootstrap remains separate from the newly published library API.

Pre-version archive gate `target/library-release.VQtbHJuf` passes ten unit cases,
both installed held-fixture cases with all three deletions observed, and both
managed-server installed cases. Default and feature-enabled lint/docs, graph
isolation and source/tool stability checks pass. The versioned 0.107.3 Cargo
publication dry run also passes. Its source and examples match that qualified
archive exactly; the normalized manifest differs only in package version.
Afterward the runner's comma-containing feature argument was quoted without
changing its value; ShellCheck and Actionlint pass on final wiring. Snapshot,
metadata and formatting admission pass with Toko 0.44.11. Evidence is retained
under `target/deploy-testkit/`; registry publication and readback are recorded above.

#### Initial independent library publication

The maintainer authorized HTTP 0.80.0, Text 0.77.2 and Testkit 0.107.1 publication
after preparation and the Platform/Toko adoption. All three were published on
2026-11-16 from `18198d6cfe6c097ef007a1a6a8b312c0a394e211`. Annotated tags
`http-v0.80.0`, `text-v0.77.2` and `testkit-v0.107.1` were pushed atomically with
`main`. The private tools package and consumer migrations are outside this delivery;
Backup adoption remains maintainer-owned.

Cargo verified each package before upload. Registry readback confirms non-yanked
versions, matching index checksums and byte-identical preflight/upload/download
archives. Their source, original manifests, licence and clean Cargo VCS provenance
match the tagged release. No local dependency override is present in the normalized
manifests. HTTP/Text sources match their qualified archives; their normalized
manifest change is only the inactive Toko marker from 0.44.5 to 0.44.6. Testkit's
source and normalized manifest match its final Protocol-qualified archive; the
commit hook only reformatted the original manifest's feature array.

| Published archive | SHA-256 |
| --- | --- |
| HTTP 0.80.0 | `81c55b5294ff4c4bcab841ca6b72140796abd5c095651bf7e44e77ac2f5f843a` |
| Text 0.77.2 | `421d01724ce7a61567333c6fd1a18ccf7878958cff441729581f69959a2389bb` |
| Testkit 0.107.1 | `a4fe4ea7882118e731ef1ebe8c668fc5dfa5252c1c972b1de68bc444868fae42` |

The [library readiness matrix](https://github.com/dragginzgame/ic-tooling/actions/runs/43899230778)
passed on Linux, Apple Silicon macOS and Intel macOS at `0329953`, before the
Protocol migration. Migrated Testkit's final local archive acceptance is recorded
below. Hosted checks for the newer adoption/release source remain asynchronous
under the maintainer's direction; the earlier matrix is not represented as new
Protocol qualification. Publication logs, registry records, archives and provenance
checks remain under `target/publication-libraries-2026-11-16/`.

### Independent library readiness

The initial preparation request selected HTTP, Text and Testkit independently;
the later publication authorization and receipts are recorded above. Preparation
did not include the private tools package. The Canic source-review documentation
is recorded in a separate documentation commit. No Backup or other sibling source is changed.

| Group | Candidate | Latest registry release at review |
| --- | --- | --- |
| http | `ic-host-http` 0.80.0 | 0.79.0 |
| text | `ic-host-text` 0.77.2 | 0.76.0 |
| testkit | `ic-testkit` 0.107.1 | 0.106.0 |

Pre-publication registry review on 2026-11-16 confirmed all three candidate versions
were absent; their new minor lines carry the incompatible replacement APIs. At the initial
review, first-party selections were current stable, non-yanked releases: Platform
0.33.7, Platform Types 0.20.4 and Toko Tooling 0.44.5. Subsequent maintenance adopts
Toko 0.44.6. The [Platform migration](testkit-held-replies.md#platform-034-migration-review)
now adopts Protocol 0.2.3's published HTTP encoder and Types 0.21.1, removing
Platform 0.33.7 and its internal Types 0.20.4 edge. The certificate-only Platform
0.34.3 package has no role in Testkit's fixture graph.
[Platform #5](https://github.com/dragginzgame/ic-platform/issues/5) supplied the
missing capability. Final publication admission must use this current selection.
The original installed-test bootstrap used released `ic-testkit-server` 0.106.0
with PocketIC 16.1.0. Current Tooling qualification replaces that external tool
with the optional [Testkit CLI](simulator-ownership.md). The gate installs it from
the extracted candidate and tests that exact executable. Historical receipts retain their inputs.

`make test-library-release-candidate RELEASE_GROUPS='http text testkit'` selects
only these groups; either an individual group or a subset is supported. Testkit
requires absolute `TESTKIT_SERVER_CLI`, `TESTKIT_SERVER_DIRECTORY`,
`TESTKIT_SERVER_ARCHIVE` and `TESTKIT_GZIP` paths. The runner admits prepared assets
offline, never downloads tools implicitly, and records hashes before and after use.
Cargo follows the caller’s environment and configuration when resolving these dependencies.

The gate runs warning-denied Clippy before packaging, compares packaged source
and licence bytes, then tests the extracted archives and builds warning-denied
Rustdoc. Testkit's default graph must exclude fixture-only WAT/Platform edges;
default and feature-enabled configurations are checked separately. Installed
module and controller tests run against the candidate on an externally owned
server, followed by independent observation of all three deleted instances.
Logs, archives, checksums, source capture and the candidate lock remain under
`target/library-release.*`; changed source refuses completion. No sibling migration
or older consumer test run substitutes for this archive gate.

Both archive runners retain fresh evidence while reusing disposable dependency
compilation output. See the [cache contract, invalidation regression and local
measurements](qualification/archive-cache.md); use
`ARCHIVE_QUALIFICATION_CACHE=false` to request a fresh compilation directory.

The existing GitHub workflow now has a separate `libraries` matrix for Linux,
Apple Silicon macOS and Intel macOS, sharing the single repository secret scan.
The initial incompatible HTTP, Text and Testkit publications retain this specific
new-host-matrix qualification requirement. It applies to these first replacement
releases, not subsequent routine patches or unrelated groups. Routine patches
proceed after their required local archive gates and publication admission; hosted
CI is asynchronous unless an enforced protection or a maintainer-selected, named
qualification requires waiting. Known relevant failures still need resolution or
explicit disposition. Report the requirement and its source before waiting.
Readiness alone does not authorize tags or uploads; release notes remain undated
until authorized delivery.

Linux archive run `target/library-release.vBZQpJd2` passes two HTTP tests, three
Text tests, six Testkit unit tests and both explicitly selected installed tests.
All three server instances are independently observed as deleted. Both Testkit
feature configurations pass Clippy/Rustdoc and default graph isolation. Archive
source matches the linted source; source/tool hashes remain unchanged throughout.
Formatting, ShellCheck, Actionlint and missing-group/tool refusals pass. Registry
ownership confirms `borovan` for all three names. The library native matrix later
passed at `0329953`; prior four-crate results do not qualify these libraries.
All three `cargo publish --dry-run --allow-dirty --locked` checks pass, with
verification enabled and no uploads. Their generated archives exactly match
the qualified archives. Cargo's registry preflight requires network access even
for a dry run; the refused offline attempt is retained beside the passing logs.
The final Protocol 0.2.3 / Types 0.21.1 adoption requalifies only Testkit in
`target/library-release.sCTEKGgV`: six unit tests, both installed tests, deleted
instance observation, lint/docs and default-graph isolation pass. The feature
graph excludes the old Platform/Types packages. Earlier Testkit archive/dry-run
receipts retain their older selections and are superseded for this candidate.
The refreshed Testkit publication dry run passes with verification enabled;
its archive exactly matches the final qualified archive. These readiness checks
performed no uploads; subsequent authorized publication is recorded above.

### First production cutover scope

#### Foundation 0.80.2 follow-up

The maintainer authorized publication of foundation 0.80.2 on 2026-11-16,
excluding Backup migration. Artifacts and FS remain one coordinated group;
Artifacts was published first, then FS verified against that registry supplier. Artifacts
has no runtime change. FS adds original retained-file admission for create-only
publication; no existing byte or persistence format changes. Other package
versions and all external dependency selections remain unchanged.

Product source is unchanged from `0ace03b62684b876c3dc43cdb7280bbc980fa58c`, whose
[hosted acceptance](https://github.com/dragginzgame/ic-tooling/actions/runs/43858852879)
passes repository admission, the single history secret scan and packaged native
tests/Clippy/Rustdoc on Linux and both macOS architectures. Early foundation
Clippy also passes locally. Final versioned archives pass
[run 43862099971](https://github.com/dragginzgame/ic-tooling/actions/runs/43862099971)
at release commit `828c2692523a7a906188c111c9b58f30d0f52468` on all three native
hosts, including repository admission and the single secret scan.
The required first-party product supplier is Artifacts in this same cohort;
Toko 0.44.4 was the reviewed qualification supplier. Registry review found
stable non-yanked Toko 0.44.5; its refresh was deferred during publication and
subsequently adopted in the next tooling-maintenance increment. No freshness
claim is made for unrelated product or qualification graphs.

Both 0.80.2 packages were published on 2026-11-16 from release commit `828c269`;
the annotated `foundation-v0.80.2` tag and `main` were pushed atomically.
Downloaded registry archives are non-yanked, match uploaded bytes and index
checksums, and contain the release commit's exact source and licence. Cargo
verified FS against registry Artifacts 0.80.2 without local overrides.
The final normalized manifests match the CI candidates. Qualification-only
unused patch records are absent from the publication locks, and FS's publication
lock identifies Artifacts by its registry source/checksum.

| Published archive | SHA-256 |
| --- | --- |
| Artifacts 0.80.2 | `f8645c876c9f26469c46e0ec764b639b192d2f2336d71815a2fd11d4c86b6f1e` |
| FS 0.80.2 | `81c73a53b929355c2056a2783c0f61676251c0ddba2d6e0109c3ac53841b396b` |

Publication logs, downloaded archives, source/provenance checks and Linux CI
evidence remain under `target/publication-foundation-0.80.2/`. Backup was not
modified or migrated; the maintainer owns that next step.

#### Initial four-crate publication

The maintainer selected first production adoption as the next milestone, ahead
of completing every legacy workload. The initial publication on 2026-11-16 consists
of the dependency-complete owned-build stack:

| Package | Published version |
| --- | --- |
| `ic-host-artifacts` | 0.80.1 |
| `ic-host-fs` | 0.80.1 |
| `ic-host-process` | 0.80.2 |
| `ic-build` | 0.87.3 |

Artifacts, FS, Process and Build were published in that order from commit
`ca0bef0cd29ab272c3e3419d28292ca83ecff875`. The public canonical repository is
[dragginzgame/ic-tooling](https://github.com/dragginzgame/ic-tooling); the legacy
repository had already moved to `dragginzgame/ic-tooling-legacy`. Release tags
are `foundation-v0.80.1`, `process-v0.80.2` and `build-v0.87.3`.
All four versions were absent before upload and are now available, not yanked.
Cargo package verification ran for every upload; Build resolved its three
suppliers from crates.io without local overrides. Downloaded archives match
the uploaded bytes, index checksums and committed product source. Receipts are
under `target/publication-2026-11-16/`.

| Published archive | SHA-256 |
| --- | --- |
| Artifacts 0.80.1 | `b9083e3927eb9649c429a1c8dfeb5b7be844cebf1596e93b077f9908d6289dcc` |
| FS 0.80.1 | `6dfb8ed3f645487c12ec0f7a8384bc1750e67649bdf7062bb12f136b3384e461` |
| Process 0.80.2 | `d4189c2a9262d34336c59ca7b22851cab1c629cd9afa98cd28a878e124d2e6d1` |
| Build 0.87.3 | `dfaf7d08e0033e1a245fa84f87098bb1fd7229947183e5a47f6e0f1b957ca433` |

Current Canic owned-build qualification is the starting consumer evidence;
production adoption must use its then-current source and account for its ongoing
rewrite. Native macOS acceptance is required by the adopted baseline; the first
four-crate candidate now satisfies that gate on both supported architectures.

Text 0.77.2, HTTP 0.80.0 and Testkit 0.107.1 are independent later adoption batches;
they are not dependencies of this first stack. The private qualification executable
0.1.3 remains unpublished. Backup restore failures and frozen/on-hold consumers
do not block this scoped build release. Publication is complete; consumer
cutover remains separate. No sibling source or deployment was changed.

### Candidate qualification and delivery boundary

The first four-crate stack passed readiness before publication. [Run 43841772100](https://github.com/dragginzgame/ic-tooling/actions/runs/43841772100)
passed at `6541ba0d53bb4d99fc358fbed5850f0f5cc2df8b` on
`release/build-readiness`: Ubuntu 24.04, macOS 15 Apple Silicon, macOS 15 Intel
and the full-history secret scan. Extracted archives pass 61 Linux unit cases
or 60 macOS unit cases, plus the foreground-terminal case on each host,
warning-denied Clippy and Rustdoc. The run retains each host's archives, hashes,
source identity and logs. The publication commit changes repository metadata,
release notes and the CI branch trigger; product source and Cargo.lock are
unchanged from this qualified commit. Runtime evidence is retained, with fresh
Cargo package verification and registry archive admission at publication.

The latest local complete candidate run is `target/build-release.1XQOqMeC` at
`076d33dfab15ceb14282be0a0efed54ff6e4f8f2`, before the terminal fixture/driver
correction in the passing CI commit; product runtime code is unchanged between
these commits. Its current Canic export `target/canic-build.IANsOjKU` has HEAD
`2ee4add03126aa2f5259c609fa05eae8a14bcd14` plus working edits, source archive
SHA-256 `7547a001603207db3b2a2ab87c051e1c07f04478784a7a07274a7c3b80987056`.
The real Wasm build and 20 metadata/tool refusals pass with all four extracted
candidate paths admitted. This is Linux consumer evidence; hosted native jobs
qualify the four-crate core, not a macOS Canic migration.

`make test-build-release-candidate` creates four Cargo archives under a fresh
`target/build-release.*`, records hashes, extracts them, and qualifies only those
four packages. Normalized manifests retain registry dependency requirements.
Local registry overrides supply the unpublished candidate dependencies during
qualification; they are not a claim that crates.io can already resolve them.
Tests run against extracted source, not product checkout paths. Build's separate
owned-Wasm probe is copied as qualification input; it is not shipped in Build.

The command runs native unit and foreground-terminal tests, warning-denied Clippy
and Rustdoc, then captures current Canic read-only for its real Wasm build and
20 metadata/tool refusal cases. Dependency admission requires the extracted
candidate paths. It does not expand this first cutover to the whole CLI migration.
Existing deployment, signing and application data remain untouched.

Linux archive evidence: `target/build-release.xrogPDbD` passed 61 unit cases,
Clippy, Rustdoc and the current Canic capture `target/canic-build.QveKsBGz`.
That consumer capture has HEAD `2ee4add03126aa2f5259c609fa05eae8a14bcd14`
plus local edits, source archive SHA-256
`fc0d640b0caa0a5a9e0122bca15810968b8ab09123d19d9a07fa8754ecd03ef6`.
The later native-only run `target/build-release.asOphwy1` also passes the explicit
foreground-terminal case (62 cases total). The first terminal evidence parser
refused colored output; selecting libtest `--color never` corrected the parser,
without weakening the test. Archive hashes and per-command logs live with each run.

The GitHub `Build release candidate` workflow checks Ubuntu 24.04, macOS 15 Apple
Silicon and macOS 15 Intel after one repository job runs `make check` and
`make fmt-check`. That job explicitly prepares Rustfmt, Clippy and the common tools using
the shared installers and pinned download cache. Pull requests have no path
filter, so documentation and tooling changes receive repository admission and
the single history secret scan too. [Run 43858083308](https://github.com/dragginzgame/ic-tooling/actions/runs/43858083308)
at `a66eae8` passes repository admission, formatting, the secret scan and all three
native jobs. Its setup log exposed implicit Clippy preparation during admission;
the follow-up selects both repository-required Rust components in explicit setup.

The native matrix checks Ubuntu 24.04, macOS 15 Apple
Silicon and macOS 15 Intel. It prepares Rust 1.100.0, Clippy and the Wasm target;
Cargo prepares the locked probe dependencies using the caller’s network policy. `BUILD_RELEASE_CONSUMER=none` explicitly excludes the unavailable sibling
on hosted runners; the Linux current-consumer evidence is separate. It uploads
archives, source identity, logs and completion evidence even after failure.
The first hosted run exposed four Linux-sized mode assumptions in FS creation;
the shared permission validator now returns Rustix's native mode after rejecting
bits outside 0777. It also exposed missing ripgrep on the Linux runner; the single
native log assertion uses standard grep. The next native run found that Rustix
does not expose `mkfifoat` on macOS; the lock refusal fixture now creates its FIFO
using native `mkfifo`, retaining the same product assertion. The passing run
above includes these fixes.
An executing macOS run also reproduced concurrent sidecar creation returning
`ENOENT` from `openat(O_CREAT)`. Sidecars now use exclusive creation, opening an
existing entry only after `EEXIST`; no missing-name retry or repair is introduced.
The first executing macOS tests also found Darwin's zombie-only group `EPERM`
behavior. Process now proves exited-leader/no-other-member state before treating
that specific refusal as complete; uncertain or live groups retain cleanup errors.
See the [native execution contract](process-execution.md) for the dependency and
custody boundaries. Xcode/Command Line Tools with libclang are required on macOS.
The required Gitleaks history scan runs once outside the host matrix using the
installed pinned shared installer. Native jobs need Bash, Git, jq, grep, Perl,
tar, shasum and mkfifo. Linux uses util-linux script for its PTY; macOS uses native
Expect to wait for the child's readiness prompt before sending input. BSD script
injected EOF ahead of piped input in the first terminal run. The fixture still
requires terminal stdin/stderr and the exact answer; it does not skip the contract.

Before publishing: require the selected commit's native jobs to pass, review the
archive inventory and candidate hashes, and recheck registry versions and owner
credentials. Publish in dependency order, verifying each supplier's registry
checksum before resolving and publishing its dependent. A publication request
remains separate from this readiness work. Current source is intentionally
incompatible with legacy APIs; consumers need the explicit Build adapter before
changing versions. After publication, rerun the selected consumer against registry
packages without local overrides before production adoption.
