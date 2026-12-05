# The closing check is one equation, not two

Situation: after `log2(cols)` halvings both vectors are one entry long, `u_0` and `a_0`, and the verifier's
folded commitment is `T'`. The comment said the check `v * g_0 == a_0 * T'` covers `v = u_0 a_0` and
`T' = u_0 g_0` -- which reads as if the verifier knows `u_0` and confirms two separate facts.

It does not know `u_0`. Neither does it compute a discrete log. What the equation pins is the relation between
the two public objects it does have:

| step | statement |
|---|---|
| divide by `a_0` (when `a_0 != 0`) | `T' = (v / a_0) * g_0` |
| uniqueness | `g_0` has prime order `ell`, so `T'` has exactly one discrete log `u_0 := v / a_0` |
| consequence | `v = u_0 a_0` **and** `T' = u_0 g_0`, for that one `u_0` |

So it is an equivalence, not an implication from one equation to two facts: the second equality is the
*definition* of `u_0`, and the first comes out of it. The equation says the two halves are consistent with a
common `u_0`; it cannot say `v` equals the honest prover's product, because the verifier never learns what the
prover's `u_0` was.

Measured, with `u_0 = 7`, `a_0 = 11` and one generator:

```
honest                                         passes
squashed replaced by the one encoding u_0 = 9  fails
claim changed to u_0*a_0 + 1                   fails
a_0 = 0, claim = 0, any squashed               passes (degenerate)
a_0 = 0, claim = 1                             fails
u_0 = claim / a_0 equals the log of squashed   true
```

The degenerate row is the price of avoiding the inverse: at `a_0 = 0` the equation becomes `claim == 0` and
says nothing about `T'`. That is not a hole, because `claim` is forced by the challenges of the earlier rounds
-- a prover holding a false statement has to land exactly on zero, which costs about `1/|F|`.

What actually pins `v` is elsewhere, and the comment now says so implicitly by naming the one thing this
equation settles:

1. `T'` is computed by the verifier alone -- squashed commitment plus each round's `l`, `r`;
2. every round's message precedes the challenge that folds it;
3. each round checks `l + r == v_in` and `v_out == l + c^2 r + c^-2 r'`.

## Files touched

| File | Change |
|---|---|
| `src/pcs/hyrax.rs` | comment above the closing equation in `eval_verify` |
