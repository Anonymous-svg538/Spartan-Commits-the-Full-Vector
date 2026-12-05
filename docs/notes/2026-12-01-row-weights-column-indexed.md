# Row weights, column-indexed result

Situation: the comment above the verifier's squash said "commits to `u`, the row-weighted vector". Read next to
`Matrix::col_weights` in `r1cs.rs`, that invites the question the crate has now been asked: is `u` weighted by
rows or by columns?

Both words describe different halves of the same contraction:

| | weights taken from | result indexed by |
|---|---|---|
| `u[j] = sum_i chi_hi[i] * Z[i][j]` | one weight per **row** | **column** |
| `Matrix::col_weights(eq_x, m)` | `eq_x`, one entry per **row** | **column** |

So `col_weights` is named after the *output* indexing, not after the weights, and its own doc says exactly that
("this is `A^T eq_x`, so the output is indexed by **column**"). The hyrax comment said only "row-weighted",
which is true of the sum and silent about the index -- enough to make a reader who knows `col_weights` think the
two disagree.

The comment now states both halves, and points at `col_weights` as the same convention on values rather than on
commitments.

## Files touched

| File | Change |
|---|---|
| `src/pcs/hyrax.rs` | comment above the squash in `eval_verify` |

## Shortened again

The version above spelled out the contrast ("not to anything indexed by row") and pointed at
`Matrix::col_weights` from a module that does not depend on `r1cs`. Both were dropped; the comment now says
only what the sum is and what it commits to:

```rust
// The squashed commitment: `sum_i chi_hi[i] * C_i`, one weight per row commitment. It commits to
// `u`, whose `j`th entry is column `j` of `Z` summed with those weights.
```

The contrast was answering a question the reader had not yet asked, and the cross-module pointer made the
comment depend on a file the reader of this one may never open. `col_weights` still documents its own
convention where the function is defined.

## "fold" was doing two jobs

Not the same comment, but the same kind of collision, found a few minutes later: the zero-challenge comment said
"A zero challenge makes the fold undefined", and the transcript already uses `fold` for its own
squeeze-and-reabsorb step (`transcript::FOLD`, `Step::Fold`, "the fold is internal"). A reader of that sentence
had to work out which fold was meant, in a file that calls the same challenge both `challenge` and `Fold`.

Settled vocabulary in this module: **halving** for the `log2(cols)` rounds, and `fold` for nothing except
`Iterator::fold`. The module header now says so, and the two comments that used the other word were reworded:

| before | after |
|---|---|
| "A zero challenge makes the fold undefined" | "A zero challenge has no inverse, so this round cannot combine the two halves of `u`, `a` and `g`" |
| "then folds its single commitment through the rounds" | "then carries that single commitment through the rounds" |

## What `point` is

Same indexing question, asked of the API: `eval_prove` / `eval_verify` take `point: &[F]`. That is the evaluation
point in `F^log2(len)` -- one coordinate per cube bit -- not a column of the matrix and not a single element. The
split follows the layout:

| n | rows x cols | coordinates | rows / columns |
|---|---|---|---|
| 2^6 | 8 x 8 | 6 | 3 + 3 |
| 2^7 | 8 x 16 | 7 | 3 + 4 |
| 2^20 | 1024 x 1024 | 20 | 10 + 10 |

`split_weights` asserts exactly that length, and the two docs now say so where the parameter is declared.

