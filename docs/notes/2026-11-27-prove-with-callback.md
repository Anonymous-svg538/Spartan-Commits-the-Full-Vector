# One sum-check loop, two ways of obtaining the challenge

Dates: `prove_with` was extracted 2026-11-27; the note was written 2026-11-28; the doc rewrite from that
same morning is its own record, `2026-11-28-prove-with-doc-wording.md`.

Situation: `protocol::run_prover` repeated the body of `sumcheck::prove` -- sample `ell + 1` points,
emit the message, bind the variable -- and inserted absorb-then-draw between the message and the
bind. Two copies of the same loop, one of which also carried the Fiat-Shamir ordering.

Why `prove` could not simply be called: it takes `coins: &[F]`, all challenges at once. That is the
interactive form, and it is exactly what Fiat-Shamir forbids -- challenge `i` is derived from the
transcript after message `i` is absorbed, so it cannot exist before the message does. The duplication
was the price of the ordering, not an oversight.

Decision: `sumcheck::prove_with(summand, ell, next)` returns `(rounds, coins)` and takes the
challenge that follows each message from a closure:

    next: impl FnMut(&RoundPoly) -> F

- The protocol passes `|msg| { absorb_round(t, label, msg); t.challenge(label) }` -- `run_prover`
  is now five lines.
- `prove(summand, ell, coins)` remains as the interactive form and walks a pre-drawn slice.
- `next` is called after the message exists and before `bind`, which is the ordering the transcript
  needs; it is stated in the doc so a later edit cannot quietly move the call.

Why the extraction is justified rather than speculative: there are two callers with genuinely
different answers to the same question ("which challenge follows this message?"), and the shared part
is the sampling loop, where the invariants live -- the message must be built from the table before
the table is bound. Written once, that invariant cannot drift between the interactive path and the
Fiat-Shamir path.

One consequence for the gate: a mutation quoted the absorb line inside `run_prover`, which no longer
exists in that shape. Pointing it at the new line made it match twice -- `run_verifier` absorbs the
same way -- so the pattern had to become the two-line sequence `absorb_round(...)` followed by
`t.challenge(label)`, which occurs only where the prover absorbs its own message. The gate then
returns 27/27. A refactor that moves a quoted line is a gate change, and a deletion is not the only
way to make one stale: making the line non-unique is the other.

## Files touched

| File | Change |
|---|---|
| `src/sumcheck.rs` | `prove_with` added: the loop with `next: impl FnMut(&RoundPoly) -> F`, returning `(rounds, coins)` |
| `src/sumcheck.rs` | `prove` modified: the loop body removed; it asserts the challenge count, wraps the slice in an iterator and returns `prove_with(...).0` |
| `src/protocol.rs` | `run_prover` modified: five lines, calling `prove_with` with the absorb-then-draw closure |
| `scripts/mutate.py` | one pattern requoted to the two-line absorb + challenge sequence |
