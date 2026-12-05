# The sum-check rewrite: one traversal per round, and why it was worth 1.17x and not 4x

The reference computes a round with one pass over the lower half of four materialised tables. Ours computed
`ell + 1` sample sums and asked the summand for each one separately, so every round read each factor table
`ell + 1` times. That was the change to make; this note records what it bought, what it broke on the way, and why
the estimate in `2026-12-03-why-upstream-is-faster.md` was too optimistic.

## The change

`ProductSum::round_samples(ell)` returns `g(0), ..., g(ell)` from **one traversal**, using the incremental bound
values the reference uses: for a factor with `low` and `high = low + diff` at the current variable, the value at
sample `a` is the value at `a - 1` plus `diff`, so the interpolation multiply becomes an addition. `prove_with`
calls it instead of `(0..=ell).map(|a| round_sum(a))`.

The degrees the protocol actually uses (`G_DEGREE = 3`, `M_DEGREE = 2`) get a fixed-size path returning
`[F; FIXED_CAPACITY]`, so the sample loop unrolls; other degrees keep a generic heap-buffered version. Const
generics cannot express `D + 1` as an array length on stable, hence the named constant.

## The bug it exposed

The first version subtracted the empty product's identity: with no factors on the minus side it computed
`plus - ONE` instead of `plus`. `round_sum` skips the subtraction entirely, so the two disagreed -- and only for
the second invocation, whose summand has no minus side. Every protocol test failed, which is how it was found in
one run. `round_samples_agrees_with_round_sum` now pins the equivalence for both shapes, including the empty-minus
one.

## What it bought

`2^20`, one proof, same machine:

| stage | before | after |
|---|---|---|
| sum-check #1 (cubic) | 4.183 s | **2.756 s** (1.52x) |
| sum-check #2 (quadratic) | 2.121 s | **1.715 s** (1.24x) |
| whole `prove` | 13.194 s | **11.131 s** (1.17x) |

Five-run median after the change: prover **11,132 ms** [11,089, 11,137] -- 2.47x the paper, 3.6x the reference on
this machine. Verifier 910 ms, proof 40,100 B unchanged.

## Why not the ~8 s the estimate predicted

The estimate assumed we would land on the reference's per-entry cost. Two measurements say otherwise:

1. **Arithmetic density.** `G` needs `(deg + 1) * factors = 4 * 5 = 20` multiplications per entry per round, because
   its summand is written with five factors (`az`, `bz`, `t` on the plus side, `cz`, `t` on the minus side). The
   reference writes the same polynomial as `eq * (Az*Bz - Cz)` -- one common factor, four tables -- and combines in
   `comb_func`, so it does ~6. The measured bench ratio on one round is 3.04x against this model's 3.33x, so the
   model is not the problem; the polynomial representation is.

   **This paragraph's conclusion was tested and is wrong.** Pulling the factor out cut the multiplications to 8 per
   entry and moved the prover by 0.8% -- see `2026-12-03-pulling-the-factor-out.md`. The representation was worth
   changing for the table and the fidelity to the paper, not for the clock.
2. **The wrapper is not the cost.** A micro-measurement of 20M `F` mul+add against 20M `Scalar` mul+add gave 1.03x,
   so the newtype is free. What the fixed-size path bought was 4% (2.857 -> 2.756 s), which also rules out bounds
   checks and allocation as the main cost. The remaining shape is a five-deep product chain per sample with four
   independent accumulators, against the reference's two-deep chain with three.

## What would close the rest

| next step | expected | why it was not done here |
|---|---|---|
| express `G` with a common factor (`eq` outside, `Az*Bz - Cz` inside): 20 -> 8 multiplications per entry and four tables instead of five | **done 2026-12-03: sum-check #1 2.75 -> 2.52 s, prover 10,699 -> 10,612 ms. The predicted ~9.6 s was wrong -- the sum-check is not multiply-bound** | the estimate assumed multiplying was the cost; the fold and its allocation are the suspects, untested |
| variable-time MSM | -7.2x on the commitment, -12.2x with precomputation (the 1.35x once recorded was the unprecomputed figure) | security decision, still open (`docs/divergences.md` 3) |
| two accumulation passes with independent accumulators (ILP) | unknown, needs its own measurement | codegen work with no structural payoff |

The honest summary: the traversal count is fixed and the remaining gap is arithmetic per entry, which is a
representation problem before it is an optimisation problem.

Correction, 2026-12-03: the row above that says "the sum-check is not multiply-bound" is wrong.
`docs/notes/2026-12-03-what-the-fold-actually-costs.md` measures the cost per index-visit against executed
multiplications and gets a straight line at 65 ns per multiply; the earlier 20-vs-8 count was of source products,
not of what the compiled loop performs.
