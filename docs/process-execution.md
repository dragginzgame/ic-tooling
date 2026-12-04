# Native execution

`ic-host-process` owns native child execution, bounded communication and
cleanup evidence. Callers select the executable, arguments, working directory
and environment. They own decoding, retained output, sink flushing and retry
policy. Build uses this boundary for Cargo execution and owns message decoding
and artifact custody. Sign owns authenticated update and status bytes.
[Build contract](build-owned-artifact.md) · [Sign contract](sign-only-integration.md)

## Owned execution

`run(command, policy, cancelled, observe)` configures the standard descriptors
and process group before spawn. `Ownership::Group` creates a cooperative group
and keeps its leader unreaped until group signalling finishes. Group cleanup
assumes exclusive reaping and descendants that stay in the group.
`Ownership::Direct` retains the caller's group and signals only the owned
child. A descendant that retains a pipe can keep it open until the deadline.
The executor has signal authority only over the selected owned scope.

Input may be null, inherited or finite owned bytes. Finite input uses a
nonblocking pipe and closes stdin after delivery. Refusal or cancellation can
leave a prefix delivered, with the child's effects intact. Debug output shows
the input length. Stdout is captured with a cumulative byte ceiling. Stderr
is either inherited or captured under its own ceiling. Output is delivered
incrementally to the observer, and callers retain any bytes they need.

`Report` preserves optional reaped exit status, primary spawn or communication
failure and cleanup evidence independently. A nonzero exit and a communication
refusal can both be present. The communication deadline includes pipe EOF wait.
Blocking observers and kernel calls can outlast it. Unwind cleanup is a fallback
with no report. The caller determines whether the complete report satisfies
its operation.

## Observable foreground stderr

`run_foreground` keeps the direct child in the caller's group and inherits
stdin. If the caller's stderr is a terminal, the child gets a separate
pseudoterminal with byte-preserving output. Otherwise stderr uses a pipe.
Only bounded stderr reaches the observer, including prompts without newlines.
The command's configured stdout destination is preserved and defaults to
inheritance. An anonymous stdout pipe is drained and discarded within the
deadline. The caller owns prompt relay, transcript filtering and terminal
policy. Observer refusal retains the original error and cleanup evidence.
[Foreground stderr release receipt](https://github.com/dragginzgame/ic-tooling/blob/da6b92a06607ada64fda9910c05a3d731e116d61/docs/release-ownership.md#process-0816-release) ·
[Stdout routing release receipt](https://github.com/dragginzgame/ic-tooling/blob/da6b92a06607ada64fda9910c05a3d731e116d61/docs/release-ownership.md#process-0817-release)

## Darwin group cleanup

Darwin can return `EPERM` for a group containing only zombies: its
[XNU group iteration](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/kern/kern_sig.c)
excludes zombies and returns that error when no eligible member is found. The
native candidate run reproduced this after a successful Cargo exit. Process now
admits this one case only after owned-child fallback and `waitid(WNOWAIT)` prove its leader exited
and a group-filtered libproc query contains no other members. The leader remains
unreaped, pinning identity throughout. A signalling refusal, other group member or query
failure retains the original permission error and ordinary direct-child fallback.
The terminal wait follows successful direct signalling; it also covers Darwin's
transition between excluding an exiting leader and making its status observable.
Like existing cleanup/reaping, this wait is not a hard wall-clock bound.
Cooperative membership and exclusive reaping remain required; this grants no
authority over borrowed PIDs or credential-changing descendants.

Rustix has no group-membership query for macOS. The target-gated libproc dependency
supplies a safe native query; errno is cleared for its documented
zero-result convention. These dependencies and libproc's binding generation are
absent from Linux builds. Native macOS setup requires Xcode/Command Line Tools
and libclang. No observation API, sampler or application policy is added.
The native regression distinguishes an exited solitary leader from an exited
leader with a live child, retaining existing cleanup failure-order tests.

## Background handoff

Use [the handoff contract](process-handoff.md) when the caller must return
while the launched child remains active. The worker retains eventual reaping
even if the caller drops the completion observer.

## Qualification

- `make test-process` checks Process and the affected Build failure cases.
  Process coverage includes an incomplete stderr prompt, redirected stderr,
  configured stdout and refusal with reaping.
- `make test-process-terminal` drives the Linux controlling-terminal fixture
  for inherited input.
- `make test-canic-process` captures the current Canic source, selects the
  candidate Process crate and runs Canic's own artifact, Process, signer
  transcript and viewer tests. The [consumer qualification](../qualification/canic/README.md#current-process-qualification)
  owns the scope and commands.

The [earlier execution record](https://github.com/dragginzgame/ic-tooling/blob/356baf529cf82ae86d25b38c55e5b27ef6fe67d9/docs/process-execution.md)
retains the original reuse decision, dated Canic migration experiments,
retired commands and native evidence.
