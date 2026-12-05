# The value the verifier can compute is not sent

A round message used to carry `g_i(0), g_i(1), ..., g_i(ell)`. It now carries `g_i(0), g_i(2), ..., g_i(ell)`:
`ell` values instead of `ell + 1`, with `g_i(1)` left out because the claim the round starts from determines it —
the verifier *sets* `g(1) = e - g(0)`, which is exactly the check `g(0) + g(1) = e`.

## What it bought

| | before | after |
|---|---|---|
| proof, `2^20` | 40,100 B | **38,820 B** (0.79x the paper) |
| proof, `2^16` | 14,084 B | 13,060 B (0.62x upstream) |
| sum-check #1 | 0.48 s | 0.44 s |
| sum-check #2 | 0.31 s | 0.29 s |
| prover, median of five | 3,857 ms | 3,848 ms |
| verifier | 210 ms | 209 ms |

The size is the real win: 1,280 B, one field element fewer per round across 40 rounds. The time is not: the
sum-checks fell by 0.06 s together, and the prover's total sits inside the run-to-run noise (3,839--3,863 ms across
five runs either side). That is what a 1.5% saving looks like on a machine whose own variance is 1%.

## What it cost

Two things, both worth stating plainly.

**Detection moved to the end.** The per-round check is now definitional -- the verifier cannot reject a message for
contradicting the claim, because it derives the missing value *from* the claim. Dishonesty therefore surfaces at the
final comparison, where the protocol checks the claim against the evaluation of the committed vector
(`ClaimMismatch`). The soundness error is unchanged (a deviation at any round still propagates to the final value
with probability `1 - ell/|F|` per round), and the reference implementation does the same thing
(`UniPoly::from_compressed` reconstructs the missing evaluation from the claim). `RoundCheckFailed` is gone: nothing
constructs it. The tests that used to assert an early rejection now assert that a tampered message or a wrong claim
moves the final value away from the true one.

One of those tests had a subtlety worth recording. `a_violated_instance_fails_the_first_check` first failed to
detect anything, because its challenges were `(11, 2, 9)` and the error a wrong claim introduces is
`delta * L_1(r)` -- with `L_1` the Lagrange basis of the reconstructed point `1`, which vanishes exactly at
`0, 2, 3`. A challenge landing on one of the sample points hides the error instead of exposing it. The test now uses
`(11, 5, 9)` and says why.

**The prover's own refusal check had to move.** It used to read `g_1(0) + g_1(1)` off the first message, which is
the sum over the cube; that value is no longer on the wire. Rather than compute it a second time, the prover now
checks the rows directly -- `az[i] * bz[i] == cz[i]` for every `i`, given the three products it already has
(`Instance::rows_hold`). That is exact (Theorem 4.1 only says a satisfying witness makes the sum vanish, so the sum
is a consequence, and checking it left the door open to the `1 - log m/|F|` event), and it costs 12 ms at `2^20`
against the 611 ms the original full traversal cost.

## Why this is the last optimisation of its kind

The remaining single-thread opportunities were measured before this one and are all of this size: the `F -> Scalar`
conversions in the commitment cost 50 ms, the second evaluation proof 80 ms, and this change 60 ms. The commitment
is 74% of the prover and dalek's precomputed Straus already runs at `NafLookupTable8` -- 32 additions per point is
near the floor. The next real lever is parallelism (8 cores, roughly 5x on the commitment), which is a different
comparison footing rather than an optimisation, or the §8 zero-knowledge layer, which costs 6.4x.
