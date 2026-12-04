# Auth external-lock qualification

Auth owns package admission. Tooling supplies the independent external-lock
validator.

## Contract and owner

`ic-cargo-qualification` is a private development executable. Its operation is
`verify-external-lock ORIGINAL CANDIDATE MAX_BYTES`. Each file is bounded and opened
without following its final symlink. Every candidate external tuple
(name, version, source, optional checksum) must match an original tuple exactly.
Registry checksums are mandatory lowercase 64-character hexadecimal SHA-256.
Duplicate external identities and malformed records refuse, even if identical.
Local table rows are outside this comparison; empty candidates are allowed.
Auth retains independent exact local archive, nonempty graph and dependency-policy
admission. Neither lock is written; this command does not resolve or build packages.

## Historical qualification

The
[historical Auth record](https://github.com/dragginzgame/ic-tooling/blob/356baf529cf82ae86d25b38c55e5b27ef6fe67d9/qualification/auth/README.md#reproduction-and-evidence)
preserves the retired consumer recipe, its exact source and original package and
external-lock acceptance. Current external-lock validation stays with
`ic-cargo-qualification`. Auth owns its package admission.
