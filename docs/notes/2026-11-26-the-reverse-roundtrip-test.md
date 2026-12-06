# The reverse round-trip test

The round-trip tests only covered one direction -- `Proof -> bytes -> Proof` -- which leaves the other
open: a parser that accepted some representation and an encoder that normalised it on the way out
would hash one byte string on the prover's side and another on the verifier's, with the values still
equal.

The first attempt at the second direction was `to_bytes(from_bytes(proof.to_bytes())) == proof.to_bytes()`,
which is circular: the input was already in the encoder's image, so it could only show the pair agrees
with itself. `to_bytes_reproduces_the_bytes_it_parsed` builds the byte string by hand instead --
`s` in `1..=3`, a real generator as the commitment, and field values the fixtures never use -- and
asserts that parsing and re-encoding gives those exact bytes back. It sits with `minimal_proof` at the
top of the test module rather than next to its only caller: items in a Rust module are visible in any
order, so placement is readability only, and the two fixtures read better together than interleaved
with tests.

Honest about its strength: with every component canonical the parser's accepted set equals the
encoder's image, so this test cannot fail while `Proof -> bytes -> Proof` passes. It becomes decisive
the moment the parser accepts something the encoder does not emit -- which is exactly the change it is
there to stop.

## Files touched

| File | Change |
|---|---|
| `src/proof.rs` (tests) | `to_bytes_reproduces_the_bytes_it_parsed`, with `hand_built_bytes(s)`; the fixtures sit at the top of the test module |
