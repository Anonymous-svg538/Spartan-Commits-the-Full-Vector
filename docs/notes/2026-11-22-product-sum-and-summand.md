# The summand: a product of factor tables, and what `plus` / `minus` mean

Date: 2026-11-22

`sumcheck::ProductSum` is the only type that plays the role of "the polynomial being summed".
Two things about it get asked every time it is read: why the polynomial is stored as a list of
factors, and what the two lists stand for. Both answers are below, plus the places where the representation is
deliberately narrower than "any polynomial".

## The four methods it exposes

```rust
impl ProductSum {
    pub fn remaining_vars(&self) -> usize;   // variables left to sum over
    pub fn round_sum(&self, alpha: F) -> F;  // g_i(alpha)
    pub fn value(&self) -> F;                // p(r_1, ..., r_mu)
    pub fn bind(&mut self, r: F);            // bind one variable away
}
```

The name is a role, not a type: in `sum_{x in {0,1}^s} p(x)` the polynomial `p` is the summand
(the thing being summed), by analogy with addend. Alternatives were rejected for being
misleading rather than ugly: `Polynomial` suggests a coefficient vector or an expression tree,
neither of which exists in this crate; `Oracle` suggests a fixed function the verifier queries,
while this one mutates as rounds advance; `Prover` names a participant, not the object.
The word does not appear in the paper -- it is a Rust-side role name, and the doc comments tie
it back to `G_{io,tau}` and `M_{r_x}`.

Four methods are the whole surface, because they are the only four questions the protocol asks.

## Why these are inherent methods, not a trait (decided 2026-11-22)

The four methods started life as a `Summand` trait, with `ProductSum` as its only implementation.
It was folded back into an inherent `impl` on 2026-11-22, because a trait with one implementor and
one caller buys nothing:

| | trait | inherent methods |
|---|---|---|
| Replacing the representation | possible | not possible today |
| Consumers | `prove`, and only `prove` (`verify` never holds a polynomial) | same |
| Reader cost | an extra concept to explain | none |
| Cost to reintroduce | -- | ten minutes, two call sites |

Removing the trait left two `impl ProductSum` blocks next to each other in `sumcheck.rs` (the
constructor and its two private helpers in one, the four protocol methods in the other). They were
merged into a single block the same day: same seven methods, ordered construction -> private
helpers -> the four the prover calls. A second inherent block in the same module is legal but
reads as an accident, which is exactly what it was.

The moment to reintroduce the trait is the moment a second representation exists -- a summand
evaluated by a formula rather than by tables, or a sparse one. The name "summand" stays in the
prose: it still names the role, it is just not a type any more.

## Why factors, not the table of the product

`G_{io,tau}` is degree 3 in each variable. Its round message is a sum over the remaining cube
with one variable fixed to `alpha`, and the interpolation needs `alpha = 2` and `alpha = 3`.
The table of the product holds values at `alpha = 0` and `alpha = 1` only, which cannot
determine a cubic -- so a prover holding only that table would produce a message that passes
`g(0) + g(1) = e` and fails the final check.

Each factor is multilinear, so its value at an arbitrary `alpha` is the affine interpolation of
two adjacent entries. `ProductSum` keeps the factors and multiplies pointwise:

```rust
acc += prod of (t[i] + alpha * (t[i + half] - t[i])) over plus factors
```

## What the two lists correspond to in the paper

`ProductSum::new(plus, minus)` denotes `prod(plus) - prod(minus)`.

For sum-check #1 (`protocol::g_summand`), §4 Theorem 4.1's proof (printed p. 17):

```
G_{io,tau}(x) = F_io(x) * eq~(tau, x),      F_io(x) = A(x) * B(x) - C(x)
```

Expanding the one subtraction gives two products, and `eq~` multiplies the whole difference:

```
plus  = [az, bz, eq~]     ->  (Az)~ * (Bz)~ * eq~(tau, .)
minus = [cz, eq~]         ->  (Cz)~ * eq~(tau, .)
```

For sum-check #2 (`protocol::m_summand`), §5.1 (printed pp. 18-19):

```
M_{r_x}(y) = r_A * A~(r_x,y) * Z(y) + r_B * B~(r_x,y) * Z(y) + r_C * C~(r_x,y) * Z(y)
```

The paper writes three products added together. They share `Z(y)`, so they collapse into one:

```
(r_A*A~ + r_B*B~ + r_C*C~) * Z   with the bracket precomputed as `w`

plus  = [w, Z]
minus = []                      -> nothing subtracted
```

`minus` being empty must contribute 0, not the empty product 1. The code branches on
`minus.is_empty()` for exactly this reason; a single `fold(ONE, |acc, t| acc * ...)` would be
wrong for the second invocation.

## Where the representation is narrower than "a polynomial"

- **Two groups only.** Two products, subtracted. Both invocations fit; a polynomial with three
  subtracted products would need `terms: Vec<(bool, Vec<Vec<F>>)>`. Not added until a caller
  exists.
- **One cube for every factor.** `new` asserts that all tables have the same power-of-two
  length. This is a real constraint and it caught a wrong test fixture: representing
  `x1 * x2 * x3` as three length-2 tables reports `remaining_vars() == 1`, because the factors
  are then assumed to live on a one-variable cube. The correct fixture is three coordinate
  tables over `{0,1}^3`, each of length 8.

## Where the length is checked

`ProductSum::new` does not validate the degree bound or the count of samples per round; that is
`sumcheck::verify`'s job, and it has to be, because a verifier must be able to receive a
malformed message in order to reject it. Measured behaviour with `ell = 3`:

| `samples.len()` | `at(7)` | `sum_over_bit()` | `verify` |
|---|---|---|---|
| 0 | returns 0 | panics | `RoundPolyMalformed { expected: 4, got: 0 }` |
| 1 | returns that constant | panics | `RoundPolyMalformed { got: 1 }` |
| 2, 3 | interpolates | fine | `RoundPolyMalformed { got: 2 / 3 }` |
| 4 | fine | fine | per-round checks |
| 5 | fine | fine | `RoundPolyDegreeExceeded { max_degree: 3 }` |

The one soft spot: `at` on an empty message returns 0 instead of failing, which would be silent
if a future caller interpolates before verifying.

## Open questions this note leaves open

1. Add `assert!(!self.samples.is_empty(), ...)` to `RoundPoly::at`.
2. ~~Rename `prove`'s parameter from `poly` to `summand`~~ -- done 2026-11-22, together with
   removing the trait.
3. Drop the duplicated `let len = plus.iter().chain(minus.iter())...` by building the struct
   first and using its own `len()`.
4. The `mle::bind` doc still claims the old table is kept for debugging; `bind` drops it (see
   `2026-11-22-sample-points-and-ownership.md` for the memory numbers).
5. `mle::bind` has no `#[must_use]`, so `mle::bind(t, r);` without an assignment compiles and
   silently discards the new table. The attribute would make it a warning under
   `clippy -D warnings`.
6. ~~The `bind` doc says only "Fixes the current variable to `r`"~~ -- done 2026-11-22: it now
   says the update is in place and that each table is replaced by `mle::bind`.

All six are deferred on purpose: none of them changes behaviour, and the reviewer of this pass
chose to finish reading the rest of the module first.
