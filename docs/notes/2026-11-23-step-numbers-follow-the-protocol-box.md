# Step numbers follow the protocol box

The `protocol` module header used to group the steps its own way:

```
1-4   the verifier samples r_x and r_A, r_B, r_C; the initial claim is T_1 = 0
6-10  that value splits into the three terms A, B, C at (r_x, r_y)
```

The paper's box has 18 steps and samples the challenges in three separate places: `tau` at step 2,
`r_x` at step 4, `r_A, r_B, r_C` at step 8, `r_y` at step 10. The old grouping folded the
commitment (step 1) into the sampling steps and pulled `r_A, r_B, r_C` forward past steps 6-7.
Both are the load-bearing part of the protocol:

- the commitment (step 1) precedes `tau` (step 2); reversed, the prover picks the witness after
  seeing the point at which its zero-test is evaluated;
- the claimed evaluations `v_A, v_B, v_C` (steps 6-7) precede `r_A, r_B, r_C` (step 8); reversed,
  the prover chooses them knowing the linear combination that will merge them, and the argument of
  Lemma 5.1 no longer applies.

A reader who takes "1-4" seriously concludes the challenges may be sampled up front. The header
now carries the paper's 18 steps, one row each, with each sample in its own place:

| Paper step | What happens | Code today |
|---|---|---|
| 1 | `P` commits to `w~`, sends `C` before seeing any challenge | -- |
| 2-4 | the verifier samples `tau`, then `r_x`; `T_1 = 0`, `mu_1 = log m`, `l_1 = 3` | `tau`, `rx` are parameters |
| 5 | sum-check #1 over `G_{io,tau}` | `g_summand`, `prove_g_is_zero`, `check_g_is_zero` |
| 6-7 | `P` reports `v_A, v_B, v_C`; `V` checks `e_x = (v_A v_B - v_C) eq~(r_x, tau)` | -- |
| 8-10 | the verifier samples `r_A, r_B, r_C`, then `r_y`; `T_2 = r_A v_A + r_B v_B + r_C v_C`, `l_2 = 2` | `merged_claim` |
| 11 | sum-check #2 over `M_{r_x}` | `m_summand`, `prove_m_sum`, `check_m_sum` |
| 12-14 | `P` reports `w~(r_y[1..])`; the commitment settles it against `C` | -- |
| 15-17 | `V` computes `Z(r_y)` and `A/B/C` at `(r_x, r_y)`, checks `e_y = (r_A v_1 + r_B v_2 + r_C v_3) Z(r_y)` | `Matrix::eval` exists; the check does not |
| 18 | output 1 | -- |

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | module header: the paper's 18 steps, `tau` at 2, `r_x` at 4, `r_A, r_B, r_C` at 8, `r_y` at 10 |
