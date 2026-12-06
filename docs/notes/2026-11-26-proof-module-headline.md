# The `proof` module headline names what it contains

The module headline said "The proof as it crosses the wire: the fields, and the byte format that
carries them". Two things read wrong: `the fields` is the same finite-field trap again, and the
sentence puts the struct's members on the wire, when what crosses is bytes. It now names the module's
two subjects directly -- the struct, and the format that carries it between a prover and a verifier
that do not share memory -- leaving the paragraph below to enumerate the members, which it already
did.

"The format is written by hand rather than derived" left "the format" unbound, which can be read as the
proof format or the protocol rather than the encoding. It now says the encoding, and says where it
lives: `to_bytes` and `from_bytes`, as opposed to a `#[derive(Serialize)]` on the struct. The last
sentence gained the reason the derive is worse here -- the per-rules could only be exercised through a
whole struct, not one at a time.

Correction, 2026-12-03: the clause "between a prover and a verifier that do not share memory" was wrong
for this crate -- `prove` returns a `Proof` and `verify` borrows it, both in one process, and no code path
here needs the bytes. The module headline now says what the format is for: proof length is a layer-4
acceptance criterion, so the size must belong to the encoding rather than to a struct's in-memory layout,
and the paper's setting is a prover and a verifier exchanging nothing but bytes.

## Files touched

| File | Change |
|---|---|
| `src/proof.rs` | module headline and the "hand-written" sentence |
