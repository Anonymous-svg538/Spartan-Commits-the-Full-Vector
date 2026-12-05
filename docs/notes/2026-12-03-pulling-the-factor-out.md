# Pulling the factor out: the change was right, the reason was wrong

The last note proposed one change with two wins: write `G` the way the paper writes it --
`eq~(tau, x) * (Az~(x) * Bz~(x) - Cz~(x))` -- instead of distributing the `eq` factor into both terms. That would
drop one of five tables (a fold pass per round and 32 MB), and cut the multiplications per entry from 20 to 8.

Both were true. The wall-clock gain was 0.8%.

## What changed

`ProductSum` gained a `common` factor list and a `with_common` constructor, so the type expresses
`prod(common) * (prod(plus) - prod(minus))`. `g_summand_tables` now builds `eq~(tau, .)` once, outside the bracket:

```rust
ProductSum::with_common(vec![mle::eq_evals(tau)], vec![az, bz], vec![cz])
```

`the_common_factor_equals_distributing_it` pins that the two spellings are the same polynomial, since the distributed
one is what the summand used to be.

## What it bought

| `2^20` | before | after |
|---|---|---|
| sum-check #1 (cubic) | 2.754 s | **2.522 s** (-8%) |
| prover, median of five | 10,699 ms | **10,612 ms** (-0.8%) |
| peak memory, timing test | 846 MB | **819 MB** |

The memory gain is real and exactly the predicted one table. The time gain is inside the run-to-run spread (one of the
five runs read 11,814 ms).

## What it falsified

The estimate was that halving the multiplications would take the prover to ~9.6 s. Sixty per cent fewer
multiplications moved it by under one per cent. So the sum-check is **not** multiply-bound, and the "arithmetic
density" explanation in `2026-12-03-the-sumcheck-single-pass.md` was wrong. What is left, in order:

1. **The commitment is now the largest single piece**: 6.20 s of a 10.51 s prover (59%). It is constant-time
   multiscalar multiplication; the variable-time form with precomputation was then adopted (measured 2.04x on
   witness-shaped scalars, `docs/divergences.md` entry 3) -- a security
   decision that is still open.
2. **The folds.** Each round binds every factor (`mle::bind`), which allocates a fresh `Vec` per table and copies
   `m/2` entries. At `2^18` one round measured 221 ms of `round_samples` against a fold of 4 tables; the arithmetic
   is not the cost, so the allocation and the write traffic are the suspects. In-place folding, or reusing one
   buffer per round, has not been tried.
3. Only then the inner loop.

## The lesson, since this is the second wrong estimate in a row

The first estimate said the single-traversal change would reach 8.1 s and it reached 11.1 s; the second said the
factored form would reach 9.6 s and it reached 10.6 s. Both were reasoned from operation counts, and both missed
that the measured cost per operation is not what the count implies. The rule to carry forward: after each change,
re-measure the *split*, not just the total -- the split is what says which estimate was wrong.

Correction, later the same day: the conclusion below that the sum-check is "not multiply-bound" is wrong, and
`docs/notes/2026-12-03-what-the-fold-actually-costs.md` replaces it. Measuring the cost per index-visit against the
multiplications actually executed gives a straight line at 65 ns per multiply (260 ns for one factor, 608 for the
shape of `G`). The 20-to-8 count that this note reasoned from was of products in the source expression; the compiler
shares subexpressions across the five samples, so far fewer than 60% of executed multiplies disappeared.
