# Step numbers follow the protocol box, and messages state a requirement

Two fixes from reading `protocol.rs` against printed page 20.

## Number the steps the way the protocol box does

The module header used to group them its own way:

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

## Say what is required, not what is missing

`assert_eq!(tau.len(), inst.shape.s(), "tau needs log m = {} coordinates", ...)` reads as a
shortfall: pass too many coordinates and the message still asks for more. `assert_eq!` prints both
sides already, so the message only has to name the requirement -- `"tau must carry exactly log m =
{} coordinates"`, and the same for `rx` in `g_eval`.

This is the same defect as the earlier "interpolation must extend past the samples" (recorded in
`2026-11-22-sample-points-and-ownership.md`), which also suggested a quantity was too small when
the point was a different one. The rule both times: the message states the property that must
hold, and leaves the arithmetic to the values `assert_eq!` prints.

## Keep the paper's `w` for the witness

`m_summand` built the merged row-weight table in a local called `w`:

```rust
let mut w = vec![ZERO; m];   // (r_A A + r_B B + r_C C)(r_x, .) on the cube, not the witness
```

In the paper `w` is the witness, `z = (io, 1, w)` holds it, and `Z(y)` -- its extension -- is the
other factor of the same product. Three meanings of one letter inside one function is one too
many, and the local one reads like the witness at the call site where it is multiplied by `z`.

It is now `weights`, matching `Matrix::col_weights`, which produces each matrix's share, and the
loop variable is `slot` instead of `wi`. The rule: a letter the paper assigns to a named object
stays reserved for that object, even in a scope where the shadowing would compile.

## A parameter that is a table, not a point

`col_weights` takes the interpolation table, `eval` takes the point -- both as `&[F]`, so the
signature says nothing. The doc said "for `tx = r_x`", which reads as if the point itself were the
argument, and one test believed that: `row_weights_match_eval_on_the_cube` passed a 3-element
point where a `2^s`-entry table was expected and asserted `acc == weights[5]`, which holds for any
`weights` because `ey` is an indicator vector. An empty test covering a mis-documented parameter.

Now: the parameter is `eq_x`, the doc says it holds `eq~(r_x, e_i)` for every cube point (one entry
per row, `2^s` long) and that `eval` is the one to call for a single value; `eval`'s doc says its
arguments are points. The test compares every entry against `eval(r_x, e_j)`, two independent
computations, and a new mutation in `scripts/mutate.py` (`col_weights` forgetting the transpose) is what shows
the comparison has teeth -- 13/13 killed.

## Name the direction the output is indexed by

`row_weights` computed `A^T eq_x` and returned a table indexed by **column**, yet both the function
name and the local at the call site (`let row = mat.row_weights(...)`) said "row". The row index is
the one already contracted by `r_x`; what survives is the column, i.e. the free variable `y`.

The pair is a mirror and now reads as one:

| Function | Computes | Output indexed by |
|---|---|---|
| `mac_vec(z, m)` | `A z` | row |
| `col_weights(eq_x, m)` | `A^T eq_x` | column |

Renamed: the function, the local (`row` -> `cols`), the test (`col_weights_is_the_matrix_factor_on_the_cube`),
and the mutation label (`col_weights: forgets the transpose`). The doc's first line now says `A^T eq_x`
and "indexed by **column**" before it says anything about tables.

The same rule settled `rs` -> `r_abc`. `rs` sat next to `rx` in every signature and differed by one
letter while meaning something else entirely: `rx` is a point of `log m` coordinates, `rs` three
scalars. `r_abc` names the paper's `r_A, r_B, r_C` and reads as a set at the call site.

One more letter settled the same way: uppercase `M` keeps the paper's two meanings (a matrix, and the
summand `M_{r_x}` of step 11), while lowercase `m` stays reserved for the cube size -- the number of
constraints, i.e. `log m` variables. A test had bound `let m = m_summand(...)` to the polynomial; it
is `sum` now.
## Tag every public item with its step

The module header lists the 18 steps, but a reader who lands on `merged_claim` in rustdoc sees the
item, not the header, and has to search the list to find that it belongs to step 9. Every public
item in `protocol` now opens with the step it serves -- `Step 5: ...`, `Step 9: ...`, `Step 11,
verifier side: ...` -- the module's API list names the step on each line, and each test says which
step it checks.

The constants are steps too: `G_DEGREE` is step 3's `l_1` and `M_DEGREE` is step 9's `l_2`. The
bound is fixed before its sum-check starts, not derived from the polynomial, so the doc says so
rather than describing only what the polynomial looks like.

A wrong label is cheap to catch (`merged_claim` tagged "step 11" contradicts the box on p. 20 the
moment anyone compares), which is the point: the tag is a claim about the paper that can be false.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | module header: the paper's 18 steps, `tau` at 2, `r_x` at 4, `r_A, r_B, r_C` at 8, `r_y` at 10; `g_summand` assertion message |
| `src/encoding.rs` | `g_cube` and `g_eval` assertion messages, and the two `should_panic` strings that match them |
| `src/r1cs.rs` (table vs point) | `row_weights`: `tx` -> `eq_x`, doc says table/length/indexing and points at `eval` for a single value; `eval` doc says points; the empty `row_weights_match_eval_on_the_cube` replaced by `col_weights_is_the_matrix_factor_on_the_cube`; one mutation added |
| `src/protocol.rs` (step tags) | module API list with a step per line; `G_DEGREE` = step 3's `l_1`, `M_DEGREE` = step 9's `l_2`; each `pub fn` opens with its step and side; each test names the step it checks |
| `src/protocol.rs` (`rs` -> `r_abc`) | `m_summand`, `merged_claim`, `prove_m_sum`, six test locals; doc says the scalars are sampled after `v_A, v_B, v_C` |
| `src/protocol.rs` (naming) | `m_summand`: the merged weight table `w` -> `weights`, loop variable `wi` -> `slot`, local `row` -> `cols`, with a doc line saying why |
