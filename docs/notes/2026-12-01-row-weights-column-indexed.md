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

The same-day `fold` vocabulary and `point` documentation records live in their own notes,
`2026-12-01-fold-means-the-transcripts-fold.md` and `2026-12-01-the-eval-point-docs-say-what-a-point-is.md`.

## Files touched

| File | Change |
|---|---|
| `src/pcs/hyrax.rs` | comment above the squash in `eval_verify` |

