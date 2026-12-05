# A second field, measured at 4.6x

`src/field2.rs`, compiled only under `#[cfg(test)]`: four 64-bit limbs, Montgomery reduction by CIOS, compared
operation by operation against `curve25519_dalek::Scalar`. It is not wired into the protocol -- `field::F` is still
what the prover uses -- because the decision to switch should be made on numbers, and now there are numbers.

## The measurement

Same loop for both fields, `acc = acc * a[i] + b[i]` over 4.2 M entries, and the final values are asserted equal
so this is not a benchmark of two different computations:

| | per `mul + add` |
|---|---|
| `field::F` (dalek, 5x52 limbs, constant time) | 66.5 ns |
| `field2::M` (4x64, CIOS, no constant-time requirement) | **14.6 ns** |
| ratio | **4.56x** |

Better than the 25--35 ns estimated when the plan was written. The estimate assumed two full carry chains per limb;
what the compiler actually does with `u128` accumulators is closer to one.

## What the two implementations differ in

- **Four limbs instead of five.** dalek uses 52-bit limbs so that partial products can accumulate in `u64` without
  overflow; `2^52 * 2^52 = 2^104` leaves twelve bits of headroom. Four 64-bit limbs need `u128` accumulators but do
  16 products where five limbs do 15 plus a longer reduction, and the shift is a whole word instead of 52 bits.
- **The modulus is sparse in a way the reduction uses.** `ell = 2^252 + delta` has `ELL[2] == 0` and
  `ELL[3] == 0x1000000000000000`, so one of the four limbs contributes nothing to the `m * ell` step.
- **No constant-time structure.** dalek's reduction is written to take the same path for every input; this one
  branches on nothing either, but it does not have to prove that, and it is allowed to use the operand values.
- **`R^2` and `N0` are computed, not typed.** `R^2 mod ell` comes from doubling `1` five hundred and twelve times
  in a `const fn`; `N0 = -ell^{-1} mod 2^64` comes from a Newton iteration in another. After the golden-bytes note
  (where two hand-typed bytes of the modulus were wrong) this seemed like the right rule for the rest of the
  constants too.

## Two bugs, one of them in the test

1. `to_bytes` was multiplying the limbs out and printing them, which returns `a * R mod ell` rather than `a`.
   Leaving Montgomery form is one multiply by `1`: `a*R*1/R = a`. Every test that compared against dalek failed
   until that line changed, which is what the comparison is for.
2. Then the `2^256` case failed and the *test* was wrong: `from_wide(2^256)` reduces to `2^256 mod ell`, whose
   Montgomery form happens to be `R^2` -- but `as_scalar` divides the `R` back out, so the expected value is
   `2^256 mod ell`, not `2^512 mod ell`. The code was right and the expectation was wrong; the assertion now prints
   both values in hex, and `R^2` is checked against dalek's `2^512 mod ell` separately.

## What is covered

- `add`, `sub`, `mul` on every pair drawn from 209 inputs (nine edge values plus two hundred digests): zero, one,
  two, three, `u64::MAX`, `2^252`, `ell-1`, `ell-2`.
- `sq`, `neg`, `pow` for exponents `0, 1, 2, 3, 64, 1000, u64::MAX`, `inv` (including zero, which has none) and
  `batch_inv` on 64 entries with zeros mixed in.
- Decoding: canonical bytes round-trip; `ell` itself and all-ones are refused, exactly as dalek refuses them.
- `from_wide` on 500 random 512-bit inputs, `0`, `1` and `2^256`.
- A 1000-step mixed chain (`(acc*x + y)^2 - (acc-y)*x`) evaluated by both implementations: this is the test that
  would catch a lazy representation drifting by one `ell`, which is the failure mode the whole rewrite risks.

## Projection, not a result

The sum-check's 3.06 s is multiplication at 65 ns each, measured to be exactly proportional to the multiplication
count (`docs/notes/2026-12-03-what-the-fold-actually-costs.md`). At 14.6 ns the same work is about 0.7 s, which
would put the prover near 4.2 s -- inside the paper's own 4.5 s. That is a projection off one micro-benchmark and
the prover's stage split; it becomes a result only after the switch and a full measurement.

## What is left before it can be switched

`field::F`'s public surface has to be reproduced on top of `M`: `from_u64`, `from_bytes`, `to_bytes`, `from_wide`,
`rand`, `sq`, `pow`, `inv`, `batch_inv`, `is_zero`, the four operators, and `inner()` (which hands a canonical
`Scalar` to the group layer -- one conversion per group operation, about 1 M times at `2^20`, so it has to be
cheap). Then the golden bytes decide: they must not move.
