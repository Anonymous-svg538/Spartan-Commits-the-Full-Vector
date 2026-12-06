# Name the direction the output is indexed by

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

## Files touched

| File | Change |
|---|---|
| `src/r1cs.rs` | `row_weights` -> `col_weights`; doc leads with `A^T eq_x` and the column indexing |
| `src/protocol.rs` | `rs` -> `r_abc` in `m_summand`, `merged_claim`, `prove_m_sum`, six test locals; doc says the scalars are sampled after `v_A, v_B, v_C`; local `row` -> `cols`; a test's `m` -> `sum` |
| `scripts/mutate.py` | mutation label: `col_weights: forgets the transpose` |
