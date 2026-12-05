# "unless the scalars happen to cancel the error" says what could go wrong, not when

Situation: the comment on `the_merged_claim_matches_a_wrong_triple_only_by_accident` read

> Step 9 with Lemma 5.1: with one claimed evaluation off, the merged claim differs from the true sum
> unless the scalars happen to cancel the error.

"happen to cancel the error" describes a coincidence without saying what would have to hold, so a reader
cannot tell whether the exception is negligible or reachable. The condition is a single linear equation:

    r_A d_A + r_B d_B + r_C d_C = 0

where `d` is the three discrepancies between the claimed and the true evaluations. For a random
`r_abc = (r_A, r_B, r_C)` that holds with probability `1/|F|`, which is what Lemma 5.1 buys.

The test itself fixes `r_abc = (6, 13, 2)`, so it demonstrates the mismatch for that one choice and says
nothing about the probability; the comment now says so, instead of leaving the reader to wonder which of the
two claims (always, or with probability `1/|F|`) the test is standing behind.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | comment in `the_merged_claim_matches_a_wrong_triple_only_by_accident` |
