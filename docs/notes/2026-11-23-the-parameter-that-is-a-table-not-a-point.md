# A parameter that is a table, not a point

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

## Files touched

| File | Change |
|---|---|
| `src/r1cs.rs` | `row_weights`: `tx` -> `eq_x`, doc says table/length/indexing and points at `eval` for a single value; `eval` doc says points; the empty `row_weights_match_eval_on_the_cube` replaced by `col_weights_is_the_matrix_factor_on_the_cube` |
| `scripts/mutate.py` | one mutation: `col_weights` forgetting the transpose |
