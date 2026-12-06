# Two of six proof fields had no tamper test

Situation: six fields cross the wire, and five tamper tests existed -- but they covered only four of
them:

| field | tampered by a test, before |
|---|---|
| `commitment` | yes |
| `rounds_g` | yes |
| `v_abc` | yes |
| `rounds_m` | **no** |
| `v_z` | **no** |
| `opening` (now `eval` + `public_eval`) | yes |

Neither omission had a reason. It reads like the tests were written as "one of each kind" -- one message
list, one claim, one commitment, one opening -- and the second message list and the second claimed value
were assumed symmetric with the first.

They are not symmetric in one way that matters: where the rejection lands.

Measured (temporary probe, then reverted):

    v_z      += ONE          ->  Err(CommitmentMismatch)
    rounds_m[1] one sample   ->  Err(RoundCheckFailed { round: 1 })

`v_z` is the last value absorbed for which no challenge follows, so a wrong `v_z` moves nothing else and
the rejection is deterministic: it comes from the opening check in steps 12-14. That is why its test can
assert the exact variant, like `a_tampered_evaluation_proof_is_rejected` (then
`a_tampered_opening_is_rejected`) and unlike the message-list tests.

`rounds_m` is the same shape as `rounds_g`: the altered message changes the challenge derived from it,
so which round trips is an implementation detail, and the test asserts only `is_err()`.

Decision: both tests added, each with the comment that says why it asserts what it does. 90 unit tests
become 92.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | `a_tampered_rounds_m_is_rejected`, `a_tampered_v_z_is_rejected` |

Naming, same day: with two message-list tests the family now reads by field, like the rest of the tamper
set (`a_tampered_v_abc_is_rejected`, `a_tampered_evaluation_proof_is_rejected`, then
`a_tampered_opening_is_rejected`):

| before | after |
|---|---|
| `a_tampered_round_polynomial_is_rejected` | `a_tampered_rounds_g_is_rejected` |
| `a_tampered_round_m_polynomial_is_rejected` | `a_tampered_rounds_m_is_rejected` |

The old name said "round polynomial", which could be either list; the field name says which. The
2026-11-26 note that cites the first test was updated in the same pass, since a name that no longer exists
in a table is the same rot as a comment citing a deleted test.

Wording, same day: the comment in `a_tampered_rounds_m_is_rejected` said "same shape as the tampered #1
message", where `#1` could be read as "the first message" rather than "the message of sum-check #1". It now
names the test (`a_tampered_rounds_g_is_rejected`), which has one reading.
