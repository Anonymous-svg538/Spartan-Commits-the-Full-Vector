# A swapped commitment is caught by the round check, not by the opening

Situation: `a_tampered_commitment_is_rejected` said only that "the rejection therefore comes from the
sum-check, not from the opening check". Accurate, but it left the reader to work out which of the two
sum-checks and which part of it -- and "the sum-check" is three blocks of code in `verify`.

Measured instead of argued: with the commitment replaced by one blind to `1`, `verify` returns

    Err(RoundCheckFailed { round: 1 })

That is `sumcheck::verify`'s per-round check `g_i(0) + g_i(1) = e`, raised in `check_g_is_zero` -- the
"Steps 5 and 7" block. Why it is not the opening check: the stored messages were built for the original
challenge sequence. Round 0 still passes (`g_1(0) + g_1(1) = T_1 = 0` holds for any `tau` on a satisfiable
instance), but from round 1 on, each message claims the sum of a message that was never re-derived, so the
chain breaks before the protocol ever reaches steps 12-14.

Decision: the comment names the block, the error, and which part of the answer is not contractual (the
round index depends on the instance).

Rule this is an instance of: "where it is rejected" is not a contract for tamper tests -- only "it is
rejected". A comment that says where should either be measured or not name a place at all.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | comment in `a_tampered_commitment_is_rejected` |
