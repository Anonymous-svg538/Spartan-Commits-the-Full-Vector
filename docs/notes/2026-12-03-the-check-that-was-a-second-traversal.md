# The refusal check was a second traversal of the whole cube

Step 5 of the protocol has two jobs: run sum-check #1, and refuse to prove an instance whose claim is not zero
(`sum G = 0` is Theorem 4.1's statement for a satisfying witness). The code did them with two separate passes --
`cube_sum(&sum)` walked all `2^20` entries twice (once at `alpha = 0`, once at `alpha = 1`) before the sum-check
began. Measured at `2^20`: **0.611 s**, 8% of the prover.

## Why it was free

Round 1's message is the first `ell + 1` samples of `g_1(X_1) = sum over the other variables of G(X_1, .)`. The
sum over the whole cube is `g_1(0) + g_1(1)` -- the first two samples of that message, which the prover computes
anyway. So the check is one field addition, and it can be made on `rounds_g[0]` after the run instead of on the
unbound summand before it.

```rust
let (rounds_g, rx) = run_prover(&mut sum, G_DEGREE, t, labels::SUMCHECK1);
if rounds_g[0].samples()[0] + rounds_g[0].samples()[1] != ZERO {
    return Err(SpartanError::InstanceUnsatisfied);
}
```

The error is still raised before anything is returned to the caller; the transcript that was fed in the meantime is
local to the aborted run. `tests` cover both directions: `a_wrong_witness_is_refused` (existing) and the new
`the_first_message_carries_the_cube_sum`, which pins that `g_1(0) + g_1(1)` equals the traversal's value on a
satisfying witness and differs from zero on a perturbed one -- otherwise the check would either refuse honest work
or pass false work. (That test is gone since 2026-12-04, when the prover-side refusal moved to the row check
`the_refusal_is_the_row_check`; the fact it pinned still holds, and `cube_sum` remains sum-check #2's starting
claim.)

## What it changed

| | before | after |
|---|---|---|
| sum-check #1 stage at `2^20` | 2.472 s | **1.895 s** |
| prover, median of five | 7,187 ms (1.60x paper) | **6,606 ms (1.47x paper)** |
| verifier | 587 ms | 585 ms |
| proof | 40,100 B | 40,100 B |
| same machine against upstream | 7,482 / 3,230 ms, 2.3x | 7,353 / 3,319 ms, 2.2x |

The prover's split is now commitment 2.89 s (44%), sum-check #1 1.90 s (29%), `v_abc` 0.27 s, sum-check #2 1.16 s
(18%), the two evaluation arguments 0.36 s. Both sum-checks together are 46% -- more than the commitment for the
first time -- and both are multiplication-bound at 65 ns a multiply
(`docs/notes/2026-12-03-what-the-fold-actually-costs.md`).

## The general shape

A self-check that recomputes what the next step already computes is worth looking for before optimising anything
below it: this one cost 8% of the prover and its removal needed no arithmetic work at all. The same question applied
to sum-check #2 is answered differently -- its claim is `r_A v_A + r_B v_B + r_C v_C`, not zero, so the comparison
is a `debug_assert` against a value the run does produce, and it costs nothing in a release build.
