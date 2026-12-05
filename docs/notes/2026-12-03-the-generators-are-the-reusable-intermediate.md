# The commitment layer's reusable intermediate is the generator set, and it is vartime property

After the sum-check work the commitment became the largest piece of the prover (6.20 s of 10.51 s), so the question
was what it recomputes. It recomputes nothing per call that could be shared *inside* one proof -- the rows are
independent, `u` in `eval_prove` depends on the point -- but it does something worse: it recomputes the same
generator multiples on every one of the 1024 row MSMs, and on every round of both evaluation arguments.

## Measured, three ways

64 rows x 1024 points, same generators throughout (the shape `commit` has at `2^20`), in a scratch crate so no
dependency was added to the project:

| | time | against dalek constant-time |
|---|---|---|
| dalek `MultiscalarMul` (constant-time Straus) -- what the crate uses | 0.379 s | 1.0x |
| dalek `VartimeMultiscalarMul` (vartime, no precomputation) | 0.053 s | 7.2x |
| dalek `VartimeRistrettoPrecomputation` (precompute once, then vartime) | **0.031 s** | **12.2x** -- sparse scalars, see below |
| hand-written constant-time, 4-bit windows over precomputed multiples | 0.244 s | **0.42x -- slower** |

Precomputation itself is cheap: 0.005 s for 1024 generators, about 12 MB of tables.

**Correction: the 12.2x was an artifact of the test scalars.** Those scalars were built from small counters
(`r * cols + j`), so most of their windows are zero and the variable-time algorithm skips most of its additions.
With dense scalars -- a SHA3 digest per entry, the way a field element looks -- the same benchmark at the real
shape (1024 rows by 1024 points) reads:

```
constant-time Straus   6.057 s
vartime + precomputed  2.974 s   2.04x
```

which matches what `commit` does in situ: **6.20 s -> 3.06 s, 2.03x**. The lesson is on the record now: a timing
benchmark for a variable-time algorithm must use scalars of the same density as the real inputs, or it measures the
benchmark rather than the algorithm.

## The decision, taken

`2026-12-03` accepted the variable-time path for the commitment, with precomputation, and recorded the reasoning in
`docs/divergences.md` entry 3: this crate is not zero-knowledge, its proof already hands the verifier linear
functionals of `w` (`docs/zk-gap.md`), so constant-time MSM was protecting a secret the artifact gives away --
against an observer who never sees the proof. Implementing the zero-knowledge transform (sec. 8) makes constant
time mandatory again, and that is written into the entry as the condition for revisiting the choice.

## What this changes

Originally this note extrapolated 12.2x from sparse benchmark scalars and predicted a 0.5 s commitment; the dense
measurement below puts the real ratio at **2.04x**, and the commitment in situ went 6.20 -> 2.95 s. The prize is
smaller than that extrapolation but it is what carried the prover inside the 9 s bound (10,612 -> 7,187 ms).

## Why the constant-time version does not exist

dalek offers no constant-time precomputed MSM, so one was written and measured: 16 precomputed multiples per
generator, a 4-bit window, and `conditional_assign` over all 16 candidates for every point and every window. It is
2.4x **slower** than dalek's constant-time Straus. The selection scan costs more than the additions it saves, which
is the general reason constant-time table lookup does not pay at this table size -- it is not an implementation
detail that a better loop would fix.

So the reusable intermediate is real, its value is an order of magnitude, and it is inseparable from the side
channel. The honest options are the two the decision already names: keep 6.2 s, or take 0.5 s and let the witness
reach the timing.

## One place where vartime costs nothing

The verifier's MSMs (`squash` and the halving rounds in `eval_verify`) multiply by scalars derived from the
transcript -- public values, not witness entries. Variable-time there leaks nothing secret, so that path is a
straight improvement whenever it is measured to matter. It has not been measured yet; the verifier's 587 ms is
dominated by the two `eq` tables and the sparse matrix evaluation, so the MSM share is probably small.
