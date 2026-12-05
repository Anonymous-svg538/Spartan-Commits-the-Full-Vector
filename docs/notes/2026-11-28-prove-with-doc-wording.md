# The `prove_with` doc needed rewriting, not just editing

Situation: `prove_with`'s first doc read

> The callback is the only difference between the two forms of the protocol: hand out challenges that
> were drawn earlier and this is the interactive protocol; derive each one from the messages so far
> and it is Fiat-Shamir.

Two things are wrong with it, both of them structural rather than stylistic:

- "hand out ... and this is ..." is an imperative addressed to the reader. The reader is not writing a
  prover; the sentence is describing a case, so it should be a statement.
- One colon carries both the claim ("the callback is the only difference") and its two instances, so
  the sentence has to be re-read to see which part is the point.

Decision: state the difference first, then each case, then what both share.

> The two forms of the protocol differ in one place: where the challenge comes from. Challenges drawn
> before the run starts give the interactive protocol; challenges derived from the messages absorbed
> so far give Fiat-Shamir. Sampling `ell + 1` points, emitting the message and binding the variable are
> the same either way.

No behaviour moved: this note records a doc rewrite only. The decision it documents is in
`2026-11-27-prove-with-callback.md`.

## Files touched

| File | Change |
|---|---|
| `src/sumcheck.rs` | `prove_with` doc only: the paragraph above replaced; the following paragraph on the call order untouched |
