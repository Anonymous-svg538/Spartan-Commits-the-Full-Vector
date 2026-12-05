# Three cleanups that had been waiting since 2026-11-21

The list was carried as "先不急" (not urgent) for two weeks. Doing it took twenty minutes, which is itself the
lesson: a deferred cleanup list is cheap to hold and expensive to keep, and one of its four items had already been
fixed without the list being updated.

## What was on it

1. **`TripletMat::sorted()` -- dead code.** A `pub fn` with zero callers, six lines, and a doc line on the type
   promising "[`TripletMat::sorted`] gives a canonical order", so a reader would assume it was load-bearing. Deleted,
   and the doc now says what is true: `entries()` yields triplets in stored order, and every consumer (`mac_vec`,
   `col_weights`, `eval`) walks them once without assuming an order.
2. **`mle::bind` had no `#[must_use]`.** The function deliberately returns a new table rather than binding in place
   -- the doc says so, because keeping the old table around makes an ordering mistake visible instead of silent --
   yet `mle::bind(&t, r);` compiled and did nothing visible. It is now the crate's first `#[must_use]`, worded to
   say why: the argument still holds the unbound values. The three real callers assign the result; the one test that
   only checks "does not panic" uses `let _ =`, which stays legal.
3. **`ProductSum::new` recomputed what `fn len` already knew.** The constructor needed the factor length before it
   could build `self`, so it carried its own copy of the `plus.chain(minus).next()` expression. Both now call
   `first_factor_len(&plus, &minus)`, so the validation in `new` and the round count in `prove_with` cannot drift
   apart.

## The fourth item was already gone

The list said `row_weights_match_eval_on_the_cube` passed vacuously (`assert_eq!(acc, weights[5])`). It does not
exist any more: on 2026-12-01 it became `col_weights_is_the_matrix_factor_on_the_cube`, which compares each weight
against `inst.a.eval(&rx, &vertex(j, s))` -- a real cross-check. Repeating the list without re-checking it was a
mistake; the check costs one `grep`.

## Files touched

| File | Change |
|---|---|
| `src/r1cs.rs` | `sorted` removed; the type's doc states the stored-order contract |
| `src/mle.rs` | `#[must_use]` on `bind` |
| `src/sumcheck.rs` | `first_factor_len` helper, called from `new` and `len` |
