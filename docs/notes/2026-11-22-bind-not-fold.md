# `mle::bind`, not `mle::fold`

Dates: the rename happened 2026-11-21; the note was finalized the next morning (2026-11-22), which the
filename follows.

Date: 2026-11-22

The function that halves a cube table by fixing its first variable used to be called
`mle::fold`. It was renamed to `mle::bind`. This note records why, so a later reader does not
rename it back.

## The collision

Two unrelated operations were called "fold" within a few lines of each other:

| | what it is | signature | what it does |
|---|---|---|---|
| `Iterator::fold` | standard library | `iter.fold(init, f) -> T` | accumulates a sequence into one value (here: a product) |
| `mle::fold` (now `bind`) | this crate | `(p: &[F], r: F) -> Vec<F>` | fixes one variable, halving the table |

`ProductSum::bind` contains both in adjacent lines:

```rust
*t = mle::bind(t, r);                                     // our function
... .fold(ONE, |acc, t| acc * (...))                      // std, inside `product`
```

A reader meeting `.fold(` inside a sum-check module has to stop and work out which one it is.
That is exactly the kind of hesitation the paper's own vocabulary avoids.

## Why `bind` is the better word

- The paper describes this step as binding a variable, and the reference implementation names
  the routine `bind_poly_var_top`.
- `ProductSum::bind` already used the word for the same step, so the crate now has one verb for
  one operation: the method and the free function that implements it.
- Sum-check literature does say the prover "folds" the table, so the old name was not wrong --
  it was ambiguous. Prose in the notes still uses "binding" for consistency; "folding" survives
  only where it means something else (`docs/scope.md`'s description of the Hyrax inner-product
  argument, which folds vectors in a different sense).

## What changed

| File | Change |
|---|---|
| `src/mle.rs` | `pub fn bind`; assertion message; module header gained a paragraph explaining the name; three tests renamed (`bind_fixes_the_first_variable`, `binding_every_variable_reaches_the_value_at_the_point`, `bind_rejects_a_table_that_is_not_a_power_of_two`) |
| `src/sumcheck.rs` | `ProductSum::bind` calls `mle::bind`; the doc no longer says "which is why `bind` mutates" |
| `src/lib.rs`, `src/encoding.rs`, `docs/scope.md` | prose "folding" → "binding" where it meant this operation |
| `scripts/mutate.py` | mutation description renamed; the mutated source line is unchanged |
| `docs/notes/2026-11-22-round-messages-and-folding.md` | title and body use "binding"; the file name was left alone so links stay stable (renamed 2026-12-06, when the date was corrected) |

## Still inconsistent

The last paragraph of the `mle::bind` doc still says that returning a new table keeps the old
one around for debugging. `ProductSum::bind` drops it immediately, so the sentence is only true
for callers that keep their own copy (the tests do). The corrected wording is in
`2026-11-22-sample-points-and-ownership.md`; the source comment is waiting on that decision.
