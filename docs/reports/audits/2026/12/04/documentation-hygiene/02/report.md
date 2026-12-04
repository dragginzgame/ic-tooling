# Documentation hygiene follow-up

**Verdict FAIL.** The main onboarding path now states the active ownership
boundaries and resolves its links and Make targets. The Text guide still
identifies this checkout as the predecessor, and the managed Testkit library
guide gives Cargo commands that omit the required lock constraint.

The audit covered 56 tracked repository-owned Markdown files at
`ac237229817aca2bf7cde0a04e79bf3088e4c782`. The checkout was clean at intake.
Toko Tooling 0.47.7 was adopted in the working tree during this audit. The
baseline archive SHA-256 is
`7c5c3b933f0dfd2991fccb69e2b792f8b5327cc36043deab48564eba64d0b8fb`, at upstream
commit `52f51d71962b98f6fd2e4b01892288ad4a78159b`. The local `AGENTS.md` blob
is `b5a9ee5fbaa80a1b4e725e1ad3f770982205ad5e`. The
[local audit overlay](../../../../../../../audits/code-hygiene.md) selects the
[shared code hygiene method](https://github.com/dragginzgame/toko-tooling/blob/5944f79a6b461cb01ae2aa3fbc227dbb05467ba3/audits/code-hygiene.md).

## Findings

1. **Medium. Text directs predecessor research to the current checkout.**
   The guide identifies read-only `../ic-tooling` as production Text 0.76.0.
   From this repository that path resolves back to the current checkout.
   It also describes a Canic migration patch. The current runner captures
   Canic's local source, selects the candidate crate through Cargo's path
   override and runs Canic-owned tests. The Text owner should lead with the
   current escaping and layout contract, link the pinned predecessor for the
   historical comparison, and direct readers to the current runner.
   [Text guide](https://github.com/dragginzgame/ic-tooling/blob/ac237229817aca2bf7cde0a04e79bf3088e4c782/docs/text-presentation.md#L1-L39) ·
   [Canic Text runner](https://github.com/dragginzgame/ic-tooling/blob/ac237229817aca2bf7cde0a04e79bf3088e4c782/scripts/qualification/canic-text.sh#L4-L31)
2. **Medium. Testkit's manual preparation examples omit locked resolution.**
   The managed-server guide invokes Cargo twice to inspect or prepare assets
   and once to test the lifecycle example without `--locked`. If a lock needs
   resolution, those commands can select dependencies other than the reviewed
   graph. The repository's CLI preparation target already uses `--locked`.
   The Testkit owner should use that guide for executable setup and keep the
   direct library example explicitly locked.
   [Manual preparation](https://github.com/dragginzgame/ic-tooling/blob/ac237229817aca2bf7cde0a04e79bf3088e4c782/docs/testkit-server.md#preparation-and-use) ·
   [Locked CLI preparation](https://github.com/dragginzgame/ic-tooling/blob/ac237229817aca2bf7cde0a04e79bf3088e4c782/Makefile#L81-L83)
3. **Medium. Foundation contracts still read like rewrite status.** The byte
   contract opens by calling its line unpublished. The FS guide calls other
   Canic writers pending and still says a Stage 3 Scheduling capture migration
   requires a Jobs optimizer step. Current Canic qualification covers
   filesystem writers, and the Scheduling rewrite uses the Testkit graph and
   its own installed entrypoints. The Foundation owners should keep the
   producer-completion, retained-file custody and removal guarantees current,
   and move the old release and capture narratives behind a pinned receipt.
   [Byte contract](https://github.com/dragginzgame/ic-tooling/blob/ac237229817aca2bf7cde0a04e79bf3088e4c782/docs/byte-commitments.md#L1-L17) ·
   [Jobs capture narrative](https://github.com/dragginzgame/ic-tooling/blob/ac237229817aca2bf7cde0a04e79bf3088e4c782/docs/filesystem-custody.md#jobs-recovery-file-cleanup) ·
   [Scheduling qualification](https://github.com/dragginzgame/ic-tooling/blob/ac237229817aca2bf7cde0a04e79bf3088e4c782/qualification/scheduling/README.md)
4. **Medium. The local release guide leaves the new delivery order implicit.**
   Toko Tooling 0.47.7 directs operators to push the prepared version to GitHub
   first, then publish that same selected version to crates.io. The local
   procedure jumps from qualification to `cargo publish` and mentions GitHub
   verification afterward. The release guide owner should state when GitHub
   delivery happens and link the shared rule beside the local archive gates.
   [Local release steps](https://github.com/dragginzgame/ic-tooling/blob/ac237229817aca2bf7cde0a04e79bf3088e4c782/docs/release-ownership.md#next-release) ·
   [Toko release contract](https://github.com/dragginzgame/toko-tooling/blob/52f51d71962b98f6fd2e4b01892288ad4a78159b/docs/releases/releases.md)
5. **Low. Sign's first-publication evidence obscures the current host and tool
   selection.** The guide starts with Intel and ARM evidence for 0.1.0 and
   presents ICP CLI 1.7.0 in its provider description. Its later qualification
   instructions correctly require at least 1.9.0. The installed catalog
   selects ICP CLI 1.9.0 for Linux x86-64 and Apple Silicon. Lead with the
   active host and credential requirements, and keep the older provider
   investigation in its verified receipt. The owner is Sign.
   [Sign guide](https://github.com/dragginzgame/ic-tooling/blob/ac237229817aca2bf7cde0a04e79bf3088e4c782/docs/sign-only-integration.md#ownership-and-selected-provider) ·
   [Current Sign qualification](https://github.com/dragginzgame/ic-tooling/blob/ac237229817aca2bf7cde0a04e79bf3088e4c782/docs/sign-only-integration.md#executed-evidence) ·
   [ICP tool catalog](https://github.com/dragginzgame/ic-tooling/blob/ac237229817aca2bf7cde0a04e79bf3088e4c782/vendor/toko-tooling/ci/ic-tools.tsv)

## Verification and retention

The scan checked 240 local or same-repository commit-pinned links and 37
product Make-target mentions, with no unresolved targets in that scope.
Selected Text, Testkit, Foundation and Sign recipes resolved in Make dry
runs. The previously retired Auth, Backup and Canic commands remain absent
from active guides. The predecessor references fixed in run 01 still point
to the immutable legacy repository rather than an inferred sibling path.

Preserve published changelog entries, dated audit records, pinned evidence
needed for recovery and the explicit Tooling/consumer ownership boundary.
This was a documentation audit. Product execution, third-party link
crawling and consumer qualification were outside its verification scope.
