# Why a round message carries values, and why binding works on factors

Date: decided 2026-11-18 (see the plan §9.2); the note was written on 2026-11-22, which the filename follows.

Two choices in `src/sumcheck.rs` look arbitrary until you try the alternatives. Both were made
while writing the first working sum-check, and both are easy to undo by accident, so they are
written down here.

## A round message stores `[g(0), ..., g(ell)]`, not coefficients

The prover's job in round `i` is to compute

```
g_i(a) = sum over the remaining cube of  p(r_1, ..., r_{i-1}, a, x_{i+1}, ...)
```

for enough values of `a`. With `ell + 1` values in hand, two representations are possible.

By coefficients: the prover interpolates once per round and ships `ell + 1` coefficients. The
verifier's degree check then has content -- it can count non-zero leading coefficients -- but
the verifier needs Horner's rule to get `g(r_i)`.

By values (what this crate does, `RoundPoly::samples`): the prover computes `ell + 1` sums, one
per sample point, which is the work it was going to do anyway. The verifier reads `g(0) + g(1)`
straight off the first two entries and interpolates only for `g(r_i)`, which is one Lagrange
pass over `ell + 1` points.

The cost of the value representation is that the degree bound stops being checkable in the
mathematical sense: any `ell + 1` field elements determine a polynomial of degree at most
`ell`, so nothing can be "of higher degree" once it has been written down this way. That is not
a hole -- the bound is enforced by the representation plus the length check in `verify`, and a
message carrying more than `ell + 1` entries is rejected with `RoundPolyDegreeExceeded` before
any interpolation happens.

## A round message is computed from factors, never from the table of the product

`G = (Az)~ * (Bz)~ * eq~(tau, .) - (Cz)~ * eq~(tau, .)` is a polynomial of degree 3 in each
variable. Its table over the cube holds its values at 0 and 1 only. Two values cannot determine
a cubic, so with the product's table alone the prover cannot answer `g_i(2)` or `g_i(3)`, and
`g_i` would be wrong while still passing `g(0) + g(1) = e` -- the check would pass and the final
comparison would fail for a reason that looks unrelated.

Each factor is multilinear, so its value at an arbitrary point is the affine interpolation of
its two adjacent table entries. `ProductSum` therefore binds the factor tables (each with
`mle::bind`) and evaluates the product pointwise. The two invocations of the protocol both fit:
`#1` has factors `[az, bz, eq]` minus `[cz, eq]`, `#2` has factors `[w, Z]` with nothing
subtracted.

## `mle::bind` returns a new table

`mle::bind` borrows its table (`&[F]`) and returns a new `Vec<F>`; the caller's data is never
modified, so a caller that wants to compare two rounds can. The alternative -- truncating the
table in place -- would save one allocation per round and destroy the only copy of the previous
state, which is exactly what makes an ordering mistake ("bind before the round message is
computed") invisible.

What each caller does with the old table, and the memory account at `m = 2^20`, are in
`2026-11-22-sample-points-and-ownership.md` -- they were settled later, while reading this code.
