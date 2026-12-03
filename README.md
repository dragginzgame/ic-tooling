# IC Tooling

IC Tooling provides host-side Rust libraries, Cargo build and release tools, and
PocketIC test support for Internet Computer projects.

| Family | What it owns | Guide |
| --- | --- | --- |
| Foundation | `ic-host-artifacts` admits bounded bytes and records content identity. `ic-host-fs` holds directory and file custody through reads and publication. | [Byte commitments](docs/byte-commitments.md) · [Filesystem custody](docs/filesystem-custody.md) |
| Build | `ic-build` runs Cargo and returns owned Wasm bytes from the selected build output. | [Build to owned artifact](docs/build-owned-artifact.md) |
| Process | `ic-host-process` runs native children with bounded observation and explicit cleanup. | [Process execution](docs/process-execution.md) |
| HTTP | `ic-host-http` admits complete bounded response bodies. Callers select Reqwest and own request and TLS policy. | [HTTP body admission](docs/http-body.md) |
| Text | `ic-host-text` provides terminal-safe escaping, display widths and table layouts. | [Text presentation](docs/text-presentation.md) |
| Sign | `ic-host-sign` admits sign-only exchanges for existing ICP keyring identities and offers the optional `ic-sign` provider. | [Sign-only integration](docs/sign-only-integration.md) |
| Testkit | `ic-testkit` preserves PocketIC client types, supplies bounded held-reply fixtures and offers the optional `ic-testkit-server` CLI. | [Held replies](docs/testkit-held-replies.md) · [Server CLI](docs/simulator-ownership.md) |
| Cargo metadata | `ic-cargo-metadata` renders bounded manifest and lockfile candidates for caller-owned release transactions. | [Metadata renderer](docs/cargo-metadata.md) |
| Private tools | `ic-cargo-qualification` checks external Cargo lock admission. The tools group also owns repository setup and qualification workflows. | [Release ownership](docs/release-ownership.md#release-groups) |

See [release ownership](docs/release-ownership.md) for package owners and the next
release procedure, [group changelogs](CHANGELOG.md) for changes, and
[release history](https://github.com/dragginzgame/ic-tooling/blob/da6b92a06607ada64fda9910c05a3d731e116d61/docs/release-ownership.md#release-history) for publication
receipts and completed cutovers.

## Development

Prepare the [pinned Rust toolchain](rust-toolchain.toml) and use the
[repository tooling baseline](TOKO-TOOLING.md). Real Wasm checks also need the
`wasm32-unknown-unknown` target.

```sh
make help
make deps-list
```

Use `make help` to select a focused check. The dependency list reports workspace
package versions and release groups. To list the separate qualification
workspace, run `make deps-list DEPENDENCY_MANIFEST=qualification/Cargo.toml`.

Before implementation, read [AGENTS.md](AGENTS.md) and the
[current handoff](docs/status/current.md). Use the [design index](docs/DESIGN.md#implementation-contracts)
for the affected tool families. Current consumer
checks use [read-only sibling captures](docs/qualification/local-sources.md).
The [workload register](docs/workloads.md) records migration scope and historical
source identities.
