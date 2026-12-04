# Canic retained-record admission

## Current Process qualification

`make test-canic-process` captures the current Canic workspace and admits the
candidate Process dependency of both Host and CLI. It runs Canic-owned artifact,
process, signer transcript and viewer tests. Use `make test-canic-sidecar-lock`
for filesystem lock behavior and `make test-process-terminal` for Tooling's
controlling-terminal fixture on Linux.

## Current Foundation qualification

Run `make test-canic-consumer` for retained records, `make test-canic-filesystem`
for filesystem callers, or `make test-canic-runtime` to include locks, parent
preparation and the CLI report/viewer tests. Each run captures the current Canic
working tree and uses its own source, manifests and tests. Cargo command-line
overrides select FS and Artifacts from this checkout or from an explicit
`IC_TOOLING_CANDIDATE_ROOT`. Metadata must show both normal, unconditional
edges from Canic Host to the selected local manifests. Every named test must
report a pass. The capture, lock, graph, supplier hashes and test output remain
under `target/canic-consumer.*/`.

The updated Linux runtime selection passed 53 Host and three CLI tests, Wasm
publication and symlink refusal. It uses the current observation and stored-fleet
contracts, retains approval identity and rejects child-slot reassignment. The
capture at `target/canic-consumer.8o81UKmt/` records Canic HEAD
`feee737ea92405e1fda60ee6589d0c24d1531135` and source tar SHA-256
`52095b9116ad3899ea129e60277fa35fabfcb6f43096cefea8dac1656f76300b`.
The exact-selector refusal passed in `target/canic-selector-refusal.0DTBOpUM/`.
[#24 — Remove stale Canic host test selectors from consumer qualification](https://github.com/dragginzgame/ic-tooling/issues/24).

The earlier Linux runtime selection passed 54 Host and three CLI tests, published a
Wasm artifact with its verified digest and permissions, and refused a symlinked
parent without creating the destination. Canic HEAD was
`dd44ddcf2ffcc3f8ba693237ea176c3ad14eff18` including local edits, with source
archive SHA-256 `c88a401210dd1354ac387773be06ec0ddafef48005e9972723a8c49dc28fc6bd`.
See `target/canic-consumer.JlzUNrQn/`. The records selection passed 19 cases and
the retained-read entrypoint passed 15 on the same source. The filesystem
selection passed 39 against the extracted FS and Artifacts 0.80.5 manifests
in `target/build-release.kNWOlSyD/candidate/` (`target/canic-consumer.JmCCLKyF/`).
A missing exact name alongside a passing case was rejected.

Canic owns Store, filesystem publication and the corresponding regression tests.

## Current build, metadata and presentation checks

`make test-canic-build`, `make test-canic-app-build` and
`make test-canic-build-metadata` exercise the captured Canic CLI against local
Artifacts, FS and Process. They cover Wasm publication, serial partial failure
and Cargo metadata refusals. `make test-canic-text` selects local Text and
runs Canic-owned presentation and configuration tests.

The [earlier qualification record](https://github.com/dragginzgame/ic-tooling/blob/da6b92a06607ada64fda9910c05a3d731e116d61/qualification/canic/README.md)
preserves the source identities, results and migration experiments.
