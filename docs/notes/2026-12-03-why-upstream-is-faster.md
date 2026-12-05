# Why the reference prover is 3.4x faster: it is the sum-check, not the curve

Measuring our own stages said the commitment used to dominate (70%), and that lever has been pulled. The next
question was where the reference implementation gets its speed, and the answer is not the same place.

## Method

Upstream ships a `profile` feature (`src/timer.rs` is compiled to print when it is on), so its numbers come from
its own instrumentation rather than from a patch of mine. A throwaway crate in `D:/Hermes/cache/scratch/upprof`
depends on `spartan` with `features = ["profile"]`, builds `produce_synthetic_r1cs(2^20, 2^20, 10)`, and proves.
Positional stage timings on our side came from temporary `Instant` markers inside `prove_on`, reverted after the run.

## Both at 2^20, single-threaded, same machine

| stage | this crate | upstream | ratio |
|---|---|---|---|
| commitment | 6.529 s | 3.085 s (`polycommit`) | 2.1x |
| sum-check #1 (cubic) | 4.183 s | 0.294 s (`prove_sc_phase_one`) | **14.2x** |
| sum-check #2 (quadratic) | 2.121 s | 0.343 s (`prove_sc_phase_two`) | **6.2x** |
| evaluation argument(s) | 0.356 s (two) | 0.085 s (`polyeval`, one) | 4.2x |
| whole `prove` | 13.194 s | 3.936 s | 3.4x |

Upstream's whole is *larger* than the sum of its stages by 0.13 s (padding, `multiply_vec`); ours by 0.0 s. And
upstream's figures include the zero-knowledge layer this crate does not implement, so it is doing more work.

## Reason 1: the sum-check recomputes, the reference folds

Our per-round loop calls `ProductSum::round_sum(alpha)` once per sample point -- `ell + 1` times -- and each call
scans the whole remaining cube, computing a product over the factor tables for every index pair:

```rust
for i in 0..half {
    acc += Self::product(&self.plus, i, i + half, alpha);   // 3 factors for G
    acc -= Self::product(&self.minus, i, i + half, alpha);  // 2 factors for G
}
```

For G (`ell = 3`, 3 plus-factors, 2 minus-factors) that is 4 passes x 5 interpolation factors = **20 interpolations
per index per round**, each an interpolation and a multiply, so roughly 40 multiplications per index; plus the fold
of 5 tables. For M (`ell = 2`, 2 factors) it is 3 x 2 = 6 interpolations, roughly 12 multiplications.

The reference materialises `poly_tau`, `poly_Az`, `poly_Bz`, `poly_Cz` once -- four tables of size `m` -- and each
round makes **one pass over the lower half**, computing the values at 0, 2 and 3 in the same loop by carrying the
bound points forward (`A[high] + A[high] - A[low]`, then `+= A[high] - A[low]`), then folds the four tables:

```rust
eval_point_0 += comb_func(&poly_A[i], &poly_B[i], &poly_C_par[i]);
let a2 = poly_A[len+i] + poly_A[len+i] - poly_A[i];        // value at 2, reused for 3
...
```

That is 3 `comb_func` calls (2 multiplications each) plus 4 folds per half-index: about **10 multiplications per
half-index, 5 per index**. Counted from the two sources, the per-index work differs by roughly 8x for G and 2.5x
for M -- the same ordering as the measured 14.2x and 6.2x, with the rest plausibly the `F` newtype and the generic
factor loop, which the reference does not pay because it hard-codes `Scalar` and the combination function.

## Reason 2: the commitment gap is 2.1x, and only part of it is the variable-time MSM

The measured variable-time gain at this scale is 1.35x (see `2026-12-03-the-msm-was-70-percent.md`). Applying it to
our 6.529 s would give about 4.8 s, still 1.6x the reference's 3.085 s. That residue is **not accounted for**: both
sides commit `sqrt(m)` chunks of `sqrt(m)` points, so the shapes match; the candidates are our per-chunk call
overhead and the newtype conversions in the `msm` entry point. It is worth measuring before claiming a cause, and it
is a smaller prize than the sum-check.

## Reason 3: one evaluation argument, not two

The reference runs `polyeval` once (0.085 s) because the paper's step 15 compares the public block `(io, 1)` without an
argument. This crate replaced that with a second evaluation proof against the same commitment
(`docs/divergences.md` entry 2), which costs 0.108 s and 1,280 B. That is a scope decision already taken, not an
inefficiency.

## What closing the gap would take, and what it would be worth

| change | expected prover time at 2^20 | meets the 9 s bound | price |
|---|---|---|---|
| rewrite the sum-check to fold materialised tables (as the reference does) | 13.2 - (4.18 + 2.12) + ~1.2 = **~8.1 s** | yes, just | +3 tables of 32 MB; `ProductSum` becomes concrete per summand |
| same, plus variable-time MSM | ~6.4 s | yes | the side channel, still an open decision |
| same, plus dropping the second evaluation proof | ~6.3 s | yes | rejects the plan's step-15 replacement |

The sum-check rewrite is the only one of the three that is a pure efficiency win: it buys about 4 s with no security
or scope change, and it is where the reference's advantage actually lives. The estimate assumes our per-index cost
lands where theirs does; the `F` newtype may take a bite out of it, which the next measurement would show.
