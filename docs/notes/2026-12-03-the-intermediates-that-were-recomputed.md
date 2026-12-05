# The intermediates that were being recomputed, and the 37% they cost

The question was whether the pipeline throws away work it has already done. It did, in two places, and the
cheaper of the two was not in the prover.

## Method: price the primitives, then count the call sites

Measured at `2^20` on one instance, one run each:

| primitive | cost |
|---|---|
| `mle::eq_evals` (one table of `2^20` entries) | 84.2 ms |
| `Instance::mac_vecs` (`Az`, `Bz`, `Cz`) | 221.1 ms |
| `mle::eval(v, r)` -- including the table it rebuilds | 146.6 ms |
| `TripletMat::eval(rx, ry)` -- including two tables | 294.1 ms |
| three `col_weights` | 218.1 ms |

With those prices, the call sites read as a ledger.

## The verifier: six tables where two suffice

`verify_on` evaluated the three matrices at the same point with `inst.{a,b,c}.eval(&rx, &ry)`, and each call built
`eq~(r_x, .)` and `eq~(r_y, .)` from scratch. Three calls, six tables, 504 ms of table construction inside a 910 ms
verifier -- and only two tables are needed, since the point is shared.

`TripletMat::eval_tables(&ex, &ey)` now takes the tables, `verify_on` builds them once, and the numbers are:

| | before | after |
|---|---|---|
| verifier, `2^20`, median of five | 910 ms (2.49x the paper) | **604 ms (1.65x)** |
| same machine against the reference | 2.8x | **1.9x** |

That is 37% of the verifier's run time removed by moving two allocations out of a loop of three. The remaining
1.65x is the two tables themselves, which a sparse evaluation would not need -- still recorded in
`docs/divergences.md` entry 3.

## The prover: the same tables and one matrix-vector product, computed twice

Two duplications, both from the order the proof is built in:

1. `g_summand` called `inst.mac_vecs(&z)` to get the tables the sum-check binds and destroys, and then step 6 called
   `inst.mac_vecs(&z)` again to get `v_abc`. `prove_on` now computes them once and hands copies to
   `g_summand_tables`.
2. `v_abc` was three `mle::eval` calls, each rebuilding `eq~(r_x, .)`, and `m_summand` rebuilt it a fourth time.
   `prove_on` now builds `eq_x` once and uses `mle::eval_tables` and `m_summand_tables`.

| `2^20`, median of five | before | after |
|---|---|---|
| prover | 11,132 ms (2.47x) | **10,699 ms (2.38x)** |
| same machine against the reference | 3.6x | **3.5x** |
| peak memory in the timing test | 783 MB | 846 MB |

The copies cost 63 MB of peak memory for about 430 ms. That is a good trade at this scale, and it is worth saying
plainly that it is a trade: the sum-check destroys its tables, so reuse needs copies rather than borrowing.

## What is still recomputed

`g_summand_tables` used to build `eq~(tau, .)` and put the same table on both sides of the summand (`plus` and
`minus`), so one fold pass per round and 32 MB were duplicated. The factored form `eq * (Az*Bz - Cz)` fixed that on
2026-12-03 -- peak memory in the timing test 846 -> 819 MB -- and cut `G`'s per-entry multiplications from 20 to 8,
which moved the clock by 0.8%: `2026-12-03-pulling-the-factor-out.md`.

## The general shape

Three of the four items in the ledger are "a table someone rebuilt because ownership had moved", not "a loop that
was written slowly". The lesson is worth keeping: before optimising arithmetic, count how many times each table is
constructed, and check who owns it at that moment.
