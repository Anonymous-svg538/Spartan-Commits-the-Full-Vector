# The public-block check was never tested

Situation: `a_tampered_evaluation_proof_is_rejected` tampers `proof.eval` -- the argument at `r_y`, steps 13-14. The
verifier returns `CommitmentMismatch` there, so step 15 (the same argument at `r_pub`, against the value the verifier
computes from `(io, 1)`) never runs in that test. `a_proof_whose_parts_disagree_with_its_header_is_refused` had the
same blind spot: it shortened `eval`'s round list, not `public_eval`'s.

The consequence, checked rather than assumed: disabling the step-15 check (`... ) && false`) left every other test
green. The field could have been dropped from `verify` and the suite would not have noticed -- and that check is the
whole reason the crate cannot commit only part of `Z`.

Two additions:

- `a_tampered_public_block_proof_is_rejected` -- the honest proof, with one scalar of `public_eval`'s first round
  bumped. Steps 1-14 pass, so the rejection has to come from step 15. Re-run with the check disabled: this is the one
  test that goes red, which is what makes it a test of that check.
- the shape test now also shortens `public_eval`, because the guard is a single `||` over both fields and exercising
  half of it exercises the branch, not the field.

One thing the test pinned down: step 15 reports `ClaimMismatch`, not `CommitmentMismatch`. That is the right variant
-- what fails is the claim about the public part's *value*, not the commitment's contents -- but it is easy to guess
wrong, so the test says so in a comment.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | one new test; the shape test extended by one block |

## Two comments that claimed the wrong thing (same day)

The new test's header first read "the other half of the public-block check". There is no such half: the public-block
check has two parts, and neither is another evaluation proof. The other half *of the pair of evaluation proofs* is
what the test covers. Rewritten to name the sibling test and say what the tampering isolates.

The bit-order comment in `the_public_block_point_selects_the_block` said coordinate 0 being the most significant bit
was "the only thing tying the sum below to the block". Two things were wrong with that: the block is selected by the
leading coordinates being zero, not by the bit order, and "tying" stood in for the actual claim -- that `eq_at_index`
and the eq table assign the same weight to the same vertex, which is what lets the rest of the test compare
`public_block_at` against `mle`-style evaluations at all.

