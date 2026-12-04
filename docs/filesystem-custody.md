# Held filesystem custody

`ic-host-fs` owns descriptor-relative access, staging, synchronization and
publication evidence. Callers own data formats, journal interpretation and
recovery decisions.

## Required behavior and selected boundary

Backup stores `ic-backup/local-store/1\n` at `format`, with private `bundles`,
`operations` and `targets` children. `format.pending` claims initialization before
children are created. Interrupted initialization remains occupied; it must never
be silently reset. Payload manifest bytes, exact member hashes and ledger frame
bytes remain unchanged. Held roots survive rename; changed child identities,
symlinks, public permissions, hard-linked files and oversized enumerations refuse.

Two effects are deliberately separate:

- Completed named publication: `Directory::stage(staging, destination, policy)` →
  consuming `write_from(reader, length)` → `seal()` → `commit()`. A failed write
  cannot produce a sealed value. There is no public writable staging handle.
- Retained recovery records: explicit create-new or open-existing-update file
  access, then caller-controlled ordered writes and synchronization. Backup owns
  ledger replay and durable spending. These are not publication-stage aliases.

`CreateNew` uses an atomic create-only hard link followed by stage removal and
parent sync. `Replace` uses descriptor-relative rename without following the final
symlink. Commit returns Committed, NotPublished (with sealed attempt ownership),
or PublishedUnconfirmed (receipt, failed phase and original cause). No retry.
Sealing syncs bytes first. Publication receipts include directory and content
identity, but grant no future immutability. Explicit stage abort reports cleanup
failure. Failure retention is selected before effects: discard owned staging or
retain it for recovery; Backup selects retention for `format.pending`.

Directory creation is explicit and separate from opening. Only single-component
child names are admitted. Root resolution permits normal ancestor aliases but
refuses a final symlink; child operations remain relative to held descriptors.
Every enumeration is bounded and completes before returning entries. A directory
identity comparison replaces callers opening extra synchronization descriptors.
Advisory locks have one owner, nonblocking acquisition and explicit release;
cooperating callers must not infer that locks fence hostile writers.

As in Backup's existing contract, callers exclude concurrent namespace/content
writers while operating on admitted state. Identity checks refuse observed foreign
stage replacements, including cleanup. Unix lacks atomic compare-identity-and-unlink:
checks do not protect against hostile mutation between observation and mutation.
No stronger guarantee is claimed. Required create-only races remain safe atomically.

## Reopening an original publication file

Backup's interrupted manifest publication requires completing publication of the
original `manifest.pending` after reopening, without regenerating bytes or
renewing application authority. `Directory::admit_retained` borrows the caller's
held original file and admits its staging/destination names, private permission
policy, single-link regular-file identity and complete expected length/SHA-256.
It opens its own descriptor at offset zero; the caller's offset is unchanged.
Admission never writes, changes permissions or removes an entry, including on
refusal. Backup supplies the expected identity from its reconciled journal;
Tooling does not interpret the manifest or decide whether to retry.

Success returns the existing `Written` state with create-only destination
authority and explicit retained-recovery semantics: failure or Drop preserves
the original stage. `seal` synchronizes it before `commit` can expose it.
Explicit `abort` remains an intentional removal request. Existing commit phase
outcomes, identity-checked cleanup and held-parent behavior remain unchanged.
Callers exclude namespace/content writers and writable aliases from admission
through commit; borrowing an original descriptor cannot revoke their authority.
This is not recovery of a visible-but-unconfirmed destination, which must first
be reconciled by the consumer.

## Directory preparation and retained file removal

[Directory preparation](directory-preparation.md) creates explicitly named
children through a held root and returns the held leaf. Partial effects remain
visible on failure. File publication leaves parent preparation to its caller.

`Directory::remove_file(child, expected)` checks the named entry against the
caller-held file before descriptor-relative unlink. It refuses observed
replacement and links. The caller owns parent synchronization and excludes
concurrent namespace writers. Identity admission and unlink are separate
operations.

## Qualification

`make test-custody` checks byte admission and disk effects independently,
including parent rename, create-only races, substituted staging entries,
partial writes and visible-but-unconfirmed publication. Private test seams
exercise file-sync, cleanup and parent-sync refusal.

Use the [Canic Foundation qualification guide](../qualification/canic/README.md#current-foundation-qualification)
for current capture and test selection. The
[Backup qualification guide](../qualification/backup/README.md) links the
recorded consumer runs. The [earlier filesystem record](https://github.com/dragginzgame/ic-tooling/blob/ac237229817aca2bf7cde0a04e79bf3088e4c782/docs/filesystem-custody.md)
preserves the Stage 2 checkpoint, released Foundation follow-up and the
historical Jobs recovery example.
