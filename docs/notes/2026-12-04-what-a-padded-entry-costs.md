# What a padded entry costs

Two different questions hide behind "how much does the padding cost", and they have answers three orders
of magnitude apart.

## A zero inside the committed vector is not free, but it is cheap

The commitment is a variable-time multiscalar multiplication (`docs/divergences.md` entry 3), so a zero
scalar selects the identity in every window and the additions it would need are skipped. Measured at
`m = 2^20`, five runs, median:

| committed vector | commit time | per entry |
|---|---|---|
| all 2^20 entries a SHA3 digest | **3,161 ms** | 3.01 us |
| first half digests, second half zero | **1,712 ms** | 1.63 us |

So the zero half costs about 0.25 us per entry against 3.01 us for a real one -- roughly 8%. The five zeros
that padding the public block of ten entries costs are therefore about a microsecond, which no measurement
here can resolve. A constant-time MSM would charge full price for them, which is one more reason entry 3's
choice is defensible for a non-zero-knowledge proving system.

## The zeros are cheaper in exactly one stage

The measurement above is the commitment. The rest of the prover folds the whole cube -- two sum-checks,
the row products, two evaluations -- and those stages do not branch on zero: `bind` interpolates every
pair of entries whether or not one of them is zero. Measured on a `2^20` table, twenty rounds:

| folded table | time |
|---|---|
| dense (SHA3 digests) | 25 ms |
| all zero | **24 ms (0.96x)** |

So a padded entry costs about `0.08` of a real one in the commitment (74% of the prover) and `1.0` in the
folds (26%), which is roughly **a third of a real entry overall**. Two consequences:

- the "2.7x for `2^21`" below is measured on a *dense* fixture, so it is the upper bound. A cube whose
  second half is padding pays about `2 x 0.32 = 0.64` of the dense rate there, i.e. the doubling costs
  that circuit roughly **1.4x**, not 2.7x: the commitment half is nearly free, the folds are not;
- "the cost tracks `m`, not the number of zeros" is true only in the sense that a zero still occupies a
  slot. It is not true that a zero is free, and it is not true that it is as expensive as a value -- the
  answer depends on which stage is doing the reading.

## Crossing a power-of-two boundary is the expensive part

`m` = 2^20 against 2^21, same fixture (`chain_instance(2, m)`), one run each:

| | 2^20 | 2^21 | ratio |
|---|---|---|---|
| prover | 3,848 ms | **10,490 ms** | **2.7x** |
| verifier | 209 ms | 403 ms | 1.9x |
| proof | 38,820 B | 39,244 B | 1.01x |
| peak memory | ~829 MB | ~1.7 GB | ~2x |

The prover is 2.7x for twice the entries, not 2.0x: per entry it goes from 3.67 us to 5.00 us, because the
working set leaves cache. That is the number to keep in mind when a circuit sits on a boundary -- the cost
of `Shape::for_circuit` returning a `2^21` cube instead of a `2^20` one is not "twice the zeros" but "2.7 times the prover and
twice the memory".

The proof grows by only 424 B: the commitment is `sqrt(m)` rows (1,024 points either way at these two
sizes), one more halving round adds 128 B per evaluation, and the two sum-checks add one more round each.
This is the `sqrt(m)` + `log m` structure doing what it says.
