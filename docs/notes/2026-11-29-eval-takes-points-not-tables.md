# `Matrix::eval` takes points; `col_weights` takes a table

Situation: the comment above steps 16-17 warned that `Matrix::eval` "takes the two points -- it builds
their evaluation tables internally -- not the tables". True, but "the tables" had no referent: a reader
cannot tell which tables, nor what happens if you pass one.

The two neighbouring APIs differ in exactly this:

| call | argument | length | builds a table inside? |
|---|---|---|---|
| `Matrix::eval(tx, ty)` | two points `r_x`, `r_y` | `log m` each | yes, via `mle::eq_evals` |
| `Matrix::col_weights(eq_x, m)` | one table | `m` | no, it uses the table as given |

Why that is worth a comment rather than a name change: both parameters are `&[F]`, so a table passed to
`eval` compiles. What follows depends on the size. At test sizes (`m = 8`, a table of 8 entries) the
eight entries are read as eight coordinates and expanded into 256, producing a wrong number that shows up
only at the identity check. At real sizes the table has `2^20` entries, so `eq_evals` is asked for
`2^(2^20)` of them -- an allocation that does not happen, and does not politely fail.

This was an actual mistake in this crate: `protocol.rs` called `inst.a.eval(&ex, &ey)` with the tables it
had just built, and was corrected to `inst.a.eval(&rx, &ry)`.

Decision: the comment now names the sibling that takes a table and says what the mistake costs.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | comment above steps 16-17 in `verify_on` |
