# The parser's test fixtures, named for what they build

Naming inside the parser's own tests: the fixture that builds an example `Proof` was called
`sample()`, which in this file already means one evaluation of a round polynomial (`samples()`); it is
`minimal_proof()` now. Its two closures were `g` and `m` -- `m` is the instance size everywhere else in
the crate -- and are `round_g` / `round_m`, named after the lists they fill. Both are the same rule as
`blind`/`h`, `values`/`gens` and `at`/`cur`: one name, one object, at one level.

## Files touched

| File | Change |
|---|---|
| `src/proof.rs` (tests) | `sample()` -> `minimal_proof()`; closures `g`/`m` -> `round_g`/`round_m` |
