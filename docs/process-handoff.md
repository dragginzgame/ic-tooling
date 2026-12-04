# Background child handoff

Process provides `launch` for caller-owned commands whose children may outlive
the initiating operation. See [owned execution](process-execution.md#owned-execution)
for communication with cleanup on return.

## Required outcome and ownership

Canic's desktop opener must return while its child may still run, pass the URL as
one literal argument, retain original spawn errors and avoid killing a launched
application on return. The worker owns subsequent reaping.

The selected model is a worker that owns exactly one child until wait completes,
plus a caller-held completion observer. Dropping the observer neither signals the
child nor cancels the worker. The caller may observe a terminal status or wait for
it; neither successful spawn nor absence of a status proves readiness. No borrowed
PID, signal handle, retry mechanism, process sampling or global supervisor is added.
This is a separate lifecycle from synchronous `run`, whose close-on-return
guarantee remains intact.

Desktop opening remains consumer policy: executable selection, URL construction,
manual-open fallback and disclosure. Process configures null stdin/stdout and
inherited stderr. It captures no pipes and applies no elapsed kill deadline. The
child remains in the caller's process group; this is not daemonization or a promise
to survive parent/session shutdown. The worker exists only while the host process
is alive. Caller limits govern how many launches may run concurrently.

## Transfer and failure sequence

1. Prepare the worker and startup/completion channels before spawning the child.
   Worker creation failure must return its original error with no child effect.
2. Transfer the command to the worker. The worker attempts exactly one spawn and
   reports the original spawn failure or successful ownership acquisition through
   the startup channel. No failure authorizes a second spawn.
3. On success, return a completion observer. The worker retains the owned `Child`
   and performs the wait even if the observer disappears or startup delivery fails.
   Channel failure must not trigger teardown of a successfully launched child.
4. Deliver exit status or the original wait error to the observer. A wait error
   is not evidence of successful reaping; document the remaining uncertainty.
   Only interruption may be retried as part of the same wait, never as a new spawn.
5. After terminal observation, repeated observation must not wait again on a
   numeric PID or reacquire termination authority. No cleanup signal is issued.

The API is `launch(Command) -> io::Result<Completion>`;
`Completion::try_result(&mut self)` borrows a cached completion result, and
`Completion::wait(self)` consumes the observer and returns the original result.
The implementation adds a separate private worker module; it does not import
the old `OwnedChild` API or change synchronous `run`. Private worker-setup and
spawn/wait seams support failure tests without a public testing API.

## Qualification obligations

- A parent-opened gate proves return precedes child completion; dropping the
  observer still allows the fixture to finish. Use bounded self-expiry, not a
  timing benchmark or an unbounded background process.
- Independently prove eventual reaping on Linux, including after observer drop.
  A child completion file alone is insufficient; a zombie is not reaped. Native
  macOS needs its own applicable evidence, without borrowed-PID signalling.
- Preserve literal argv, original spawn refusal, nonzero exit and wait failure.
  Inject worker-setup and wait failures through a private seam; no public test API.
- Prove one spawn, no cleanup signal and no rewait after a terminal observation.
  Closed startup/completion receivers must not lose an already owned child.
- Qualify the current Canic viewer in a read-only export with harmless opener and
  loopback fixtures. Preserve viewer availability after opener refusal. Never
  launch a real browser or infer browser readiness from process status.
- Recheck synchronous Process and Build acceptance if shared mechanisms change.
  Keep consumer evidence bound to its supplier and captured source.

Use `make test-process` for Process's independent checks and
`make test-canic-process` for [Canic's current Process qualification](../qualification/canic/README.md#current-process-qualification).
The [earlier handoff record](https://github.com/dragginzgame/ic-tooling/blob/356baf529cf82ae86d25b38c55e5b27ef6fe67d9/docs/process-handoff.md)
retains the initial release checkpoint, capture refusal and subsequent viewer
qualification.
