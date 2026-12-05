# The MSM was 70% of the prover, and the constant-time replacement is most of the win

The question was whether the prover's time could be reduced at the root rather than by making the test
smaller. It could, and the first step was to stop guessing where the time went.

## Measure before changing

`prove_on` was instrumented temporarily with `Instant` markers at its stage boundaries (the markers were
reverted; nothing profiling-related stays in `src/`). At `2^18`, one honest proof:

```
      commit  4.110 s    70.5%
   sumcheck1  1.049 s    18.0%
   sumcheck2  0.530 s     9.1%
       eval1  0.084 s     1.4%
       eval2  0.051 s     0.9%
      whole   5.826 s
```

So the commitment layer dominated, and inside it `group::msm` was `acc += s * p` in a loop: one
constant-time scalar multiplication per entry, each 256 doublings-and-additions. At `2^20` that is
`2^20` such multiplications for the commitment alone.

## Three implementations, measured on the same proof

| MSM | `2^18` whole prover | against naive | side channel |
|---|---|---|---|
| `acc += s * p` (current) | 5.879 s | -- | none: constant-time per point |
| `MultiscalarMul::multiscalar_mul` (Straus) | **3.218 s** | **1.83x** | none: the trait is documented constant-time |
| `VartimeMultiscalarMul::vartime_multiscalar_mul` (Pippenger) | 2.385 s | 2.46x | the scalars shape the timing |

The third is fastest and was not taken. Its bucket access pattern depends on the scalars, and every
scalar here is a witness coefficient: buying 1.35x by letting the witness leak through timing is a
security decision, not an optimisation. That decision is still open (`docs/divergences.md` entry 3,
plan sec. 9.3 item 9).

## What was taken, and what it bought

`group::msm` now calls `MultiscalarMul::multiscalar_mul`, which shares the doublings across the points
and stays constant-time. `F` gained one `pub(crate)` accessor (`inner`) so the slice can be handed to
dalek, which takes `Borrow<Scalar>`. Nothing else in the crate changed; all 124 tests pass unmodified,
which is the expected outcome: the group arithmetic is identical, only the schedule differs.

| `2^20`, five runs | before | after |
|---|---|---|
| prover (median) | 23,360 ms | **13,009 ms** [12,888, 13,094] -- 1.80x, 2.89x the paper |
| verifier (median) | 934 ms | 919 ms |
| proof | 40,100 B | 40,100 B |
| same machine against upstream | 7.5x | **4.2x** |

The verifier barely moved, which is itself a measurement: its cost is the `eq` tables it materializes,
not the MSM -- the two causes were already recorded separately in `docs/divergences.md` entry 3.

## Where the lever is now

The same instrumentation after the change, at `2^18`:

```
      commit  1.499 s    46.7%
   sumcheck1  1.060 s    33.1%
   sumcheck2  0.534 s    16.7%
       eval1  0.074 s
       eval2  0.038 s
      whole   3.207 s
```

The commitment went from 70% to a coin-flip with the two sum-checks. So the next large effect is the
sum-check's inner loop -- already at 4.4 ns per entry, which is memory-bound, so it needs an algorithmic
change (fewer passes over the cube, or a different encoding) rather than micro-tuning. That is a
separate piece of work, and the honest state is: the MSM lever has been spent, the sum-check lever has
not been tried.

## Numbers elsewhere that had to follow

Two measured constants moved with this change and were re-measured rather than adjusted by arithmetic:

- the `2^16` differential size test: 1.88 s release (was 2.57 s), 93.09 s debug (was 217 s), so the
  debug guard's message and the module comment now say 1.9 s / 93 s;
- the ignored same-machine timing test: 30.5 s wall and 845 MB peak (was 41.8 s / 866 MB).
