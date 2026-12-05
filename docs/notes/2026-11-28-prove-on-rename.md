# `protocol::prove_with` -> `protocol::prove_on`

Situation: two functions called `prove_with` lived one import apart. `sumcheck::prove_with(summand,
ell, next)` takes the source of the challenges; `protocol::prove_with(t, pp, inst, w)` takes a
transcript and runs the whole 17 steps. Nothing failed to compile -- `protocol` calls the sum-check one
qualified -- but inside `protocol.rs` the two differ only by the `sumcheck::` prefix, and a reader
meeting `prove_with(` has to check which one it is.

Not a collision at the type level: `prove` also exists in both modules (`sumcheck::prove` is one
sum-check with pre-drawn challenges, `protocol::prove` is the protocol's public entry), and module
paths keep them apart. The problem is the reading, not the resolution.

Decision: the protocol-layer one is now `prove_on(t, pp, inst, w)` -- "prove on this transcript". The
name states what the extra argument does, and the pair `prove` / `prove_on` no longer looks like the
pair `prove` / `prove_with` in `sumcheck`.

Call sites: `prove` (line 366) and the absorption-order test. The two sum-check names are unchanged:
inside `sumcheck`, `prove` and `prove_with` are the same operation with two sources of challenges, which
is exactly what their docs say.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | `prove_with` renamed `prove_on` (definition, its doc's first line, two call sites) |
