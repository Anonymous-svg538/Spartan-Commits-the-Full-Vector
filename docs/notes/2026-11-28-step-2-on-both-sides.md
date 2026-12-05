# Step 2 is the prover's line too, and the comments now say why

Situation: `prove_on` had `// Step 2: tau.` and `verify` had `// Step 2.` -- one word each. In the
paper's box, step 2 is a line of the verifier's: `V: tau <- F^{log m} and send tau to P`. Seeing it in
the prover's function therefore raises an obvious question, and neither comment answered it.

Why the prover runs it: in Fiat-Shamir nothing is sampled. `tau` is derived from the transcript, which
by that point holds the statement (shape, `io`) and the commitment `C`; the prover needs `tau` to build
`G_{io,tau} = F~_io * eq~(tau, .)`, so it derives the same value the verifier will. What makes this
sound is the order: `C` is absorbed first, so `tau` is fixed only after the prover has committed.

Decision: both sides carry that, in the form each one needs.

- `prove_on`: derived, not received; same value on both sides; fixed only after `C` was absorbed.
- `verify`: the same draw the prover made, from the same three ingredients.

One comment each rather than one long one in the module doc, because the question arrives at the line,
not at the file header.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | comment above step 2 in `prove_on` and in `verify` |
