# Scheduling rewrite qualification

`make test-scheduling-consumer` checks the locked Once and executor host-driver
graphs and compiles both drivers. It captures the current `../ic-scheduling`
working tree, including tracked edits and non-ignored new source, and refuses
capture drift. `SCHEDULING_SOURCE` can select a shallow checkout of that source. Both
drivers use the same registry Testkit through the consumer lock. Once enables
held-reply fixtures. The executor uses the default Testkit dependency graph.

Run `make test-scheduling-installed` with an absolute
`SCHEDULING_POCKET_IC_BIN` path to Scheduling's prepared PocketIC server. The
runner records the server version and hashes the server and both locks, then
rechecks those hashes after running the captured Scheduling entrypoints.

| Scheduling entrypoint | Required behavior |
| --- | --- |
| `check-once` | Full Once roster, including held-reply pressure, held-upgrade refusal, retained callbacks, watchdog pressure, Jobs recovery, unresolved work, completion and diagnostics. |
| `check-executor` | Initial and post-await trap handling, completion and invalid or unauthenticated ingress refusal. |
| `check-metrics` | Paired metrics feature behavior and cost observations. |

The drivers own their simulator instances and assertions. The installed
entrypoints use Scheduling's supplied binary directly. Testkit supplies the
client identity and held fixtures from the consumer's lock.

## Current Linux capture

Installed evidence at `target/scheduling-new.uFuJJSYd/` records rewrite HEAD
`1eded00e1508344e1956d0372fb3482fcc77fa66` and source tar SHA-256
`e836e82ef2c0682ce3aeb7c1815a2ea323f7ca53673b300234c72839fb295423`.
The lock selected registry Testkit 0.111.0 and PocketIC client 16.1.0. All
three installed entrypoints passed with the prepared PocketIC 16.0.0 server.
The server and both lockfile hashes matched after the run. Graph admission
and both host-driver checks passed in `target/scheduling-new.xOR1uNHy/`.

Later shallow captures passed graph admission and installed Once, executor and
metrics checks in `target/scheduling-new.qukziWIN/` and
`target/scheduling-new.Up1XErSB/`. Both captures matched the shallow source
used for the [metadata editor qualification](../../docs/cargo-metadata.md#local-use-and-installation-boundary)
byte for byte.

See the [historical captures](https://github.com/dragginzgame/ic-tooling/blob/da6b92a06607ada64fda9910c05a3d731e116d61/qualification/scheduling/README.md#historical-captures)
for earlier source identities and comparison results.
