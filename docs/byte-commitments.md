# Complete producer commitments

`ic-host-artifacts` provides `hash_with(Length, producer)` for complete bounded
producer commitments. The producer receives a temporary `dyn Write` and reports
success or its original typed error. Only successful producer completion and
length admission return an `Identity`. No incremental digest snapshot escapes.

This operation owns bounded SHA-256 accumulation, not framing, serialization,
storage or publication. It retains only fixed-size hash state and a byte count;
it does not collect payload bytes or forward them to a sink. `flush` therefore
does no external I/O. `Exactly` checks complete length; `AtMost` checks the ceiling.
An over-limit write admits none of that write and permanently refuses later writes
and flushes. If the producer catches that error and returns success, the operation
still returns a typed limit refusal. If the producer reports an error, its original
value takes precedence; no complete identity is available either way. Producer
panics unwind normally. The operation cannot detect semantic failures that a
producer never reports, nor certify external durability or authenticity.

## Caller policy and qualification

Callers own domain tags, ordering, length encodings, digest representations and
persistence. Qualify those independently of hash accumulation. This synchronous
closure covers one complete producer invocation.

`make test-custody` checks the producer contract with fixed digest vectors,
segmented writes, flush, exact and maximum lengths, short completion, sticky
refusal after an over-limit write, and preservation of the producer's original
error. The [earlier commitment record](https://github.com/dragginzgame/ic-tooling/blob/ac237229817aca2bf7cde0a04e79bf3088e4c782/docs/byte-commitments.md)
preserves the Backup motivation and reuse decision. The
[Backup qualification guide](../qualification/backup/README.md) links the
source-bound consumer evidence.

## Canister method inventory

A host comparing endpoint declarations with its final artifact enables the
`canister-methods` feature of `ic-host-artifacts`. Pass the final raw Wasm
reader and a `Length` to `methods::inventory`. The result pairs the artifact
identity with a sorted map from the exact UTF-8 method name to its execution
kind. Comparing that map with independently collected declarations detects a
missing name, an extra name or a changed kind. The consumer owns its declarations,
protocol schemas and compatibility policy.

Build selects raw `.wasm` cdylibs. Inventory uses the existing bounded byte
reader and validates the entire core module before inspecting its exports.
A gzip stream or component is refused at the header. Public function names
lose exactly one prefix and space. Their remaining bytes, including case and
whitespace, identify the method. Entry points require the Wasm signature
`() -> ()`; two kinds for one name are ambiguous. Lifecycle functions and
non-function exports contribute no methods. See the
[IC canister interface](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/).

For [Tooling #16](https://github.com/dragginzgame/ic-tooling/issues/16), a
separate host consumer inspected the retained Store 0.1.0 release artifact
from supplier commit `541d911410dae0f38eefc371693024bf2068c55b` (501,823 bytes,
SHA-256 `e8a74f2155d91da7964525984c0d4e83d53d037f11190a71ce0c664b5933a3ad`).
Its four queries and thirteen updates matched an independent enumeration with
Node’s WebAssembly module export API. Neither reader instantiated the module.
