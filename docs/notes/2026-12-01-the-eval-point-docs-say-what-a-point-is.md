# The evaluation-point docs say what a point is

`eval_prove` / `eval_verify` take `point: &[F]`. That is the evaluation point in `F^log2(len)` -- one
coordinate per cube bit -- not a column of the matrix and not a single element. The split follows the
layout:

| n | rows x cols | coordinates | rows / columns |
|---|---|---|---|
| 2^6 | 8 x 8 | 6 | 3 + 3 |
| 2^7 | 8 x 16 | 7 | 3 + 4 |
| 2^20 | 1024 x 1024 | 20 | 10 + 10 |

`split_weights` asserts exactly that length, and the two docs now say so where the parameter is
declared (one says it in full, the other points at it rather than copying the paragraph).

## Files touched

| File | Change |
|---|---|
| `src/pcs/hyrax.rs` | `eval_prove` / `eval_verify` parameter docs |
