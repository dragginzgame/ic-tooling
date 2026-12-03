# Platform dependency qualification

Sign and Testkit share Platform Types. Testkit’s held-reply fixtures select Protocol’s `http-request` feature. Check the default Testkit dependency graph separately from its fixture-enabled graph.

From the repository root, use `cargo tree --locked -p ic-testkit -e features` to inspect the default selection. Run `make test-sign` for signer admission and cancellation. With a prepared simulator, run `make test-testkit-module` and `make test-testkit-control` for installed module and controller behavior. See the [Make targets](../../Makefile) for tool inputs and the [group changelogs](../../CHANGELOG.md) for delivered changes.

See the [historical adoption checks](https://github.com/dragginzgame/ic-tooling/blob/da6b92a06607ada64fda9910c05a3d731e116d61/docs/qualification/platform-adoption.md)
for earlier package selections, source identities and native and installed evidence.
