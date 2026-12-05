# What the fold costs, and the correction it forces

The question this note answers: the sum-check's per-round fold allocates a fresh table for every factor on every
round (`mle::bind` returns a `Vec`, `ProductSum::bind` calls it per table). Was that allocation, or its write
traffic, the cost? Measured at `2^20`: **no, on both counts** -- and the measurement also falsifies what two earlier
notes concluded about the sum-check being arithmetic-light.

## Allocation is 6% of the fold

One `2^20` table, twenty folds (the shape one factor sees over a whole run):

| | time | per entry |
|---|---|---|
| `mle::bind`, allocating a new `Vec` per fold | 0.082 s | 78.3 ns |
| the same fold in place (`q[i] = q[i] + r*(q[i+half]-q[i])`, then `truncate`) | 0.077 s | 73.8 ns |
| ratio | **1.06x** | |

A whole proof at `2^20` makes **1,499 allocations totalling 1,081 MB** (2 allocations and 10.6 MB of that are
`encode`), peak live 514 MB. The fold is 7 tables x 20 rounds = 140 of those allocations. Removing them entirely
buys 6%.

Write traffic is not the limit either: the fold moves about 7.3 M entries, some 700 MB counting the reads, in
0.48 s -- roughly 1.5 GB/s on a machine whose memory is an order of magnitude faster than that.

## Multiplication is 100% of it

`round_samples` on a `2^20` table, timed against the number of multiplications the summand actually performs per
index:

| summand | ns per index-visit | multiplications per visit | ns per multiplication |
|---|---|---|---|
| one factor | 260 | 4 | 65 |
| two factors, multiplied | 387 | 6 | 65 |
| `eq * (az*bz - cz)`, the shape of `G` | 608 | 9 | 65 |

Exactly proportional, and the slope is the cost of one field multiplication. Measured on its own, `F * F + F`
is **59.7 ns**, and raw `curve25519_dalek::Scalar` is **59.5 ns**: the newtype adds nothing, dalek's
constant-time Montgomery multiplication is simply that expensive on this machine relative to a 4-limb
schoolbook multiply with lazy reduction (single-digit nanoseconds).

## The correction

`docs/notes/2026-12-03-the-sumcheck-single-pass.md` recorded that cutting the written products from 20 to 8 per
entry moved the clock by 0.8%, and concluded the sum-check was not multiply-bound. The per-visit measurement above
says the opposite: the cost is multiplications, at 65 ns each. Both measurements are right; the interpretation of
the first was wrong. "Twenty multiplications per entry" counted products in the source expression, not the
multiplications the compiled loop performs -- the compiler shares subexpressions across the five samples and the
factorised form did not actually remove 60% of executed multiplies. The lesson: count what the machine does, or
time the slope, not what the source appears to say.

## Where the prover's time goes, in these terms

At `2^20`, of 7.25 s: commitment 2.95 s (field arithmetic inside dalek's MSM, not counted here), sum-check #1
build 0.88 s + sample 1.27 s + fold 0.32 s, `v_abc` 0.26 s, sum-check #2 build 0.38 s + sample 0.59 s + fold
0.16 s, the two evaluation arguments 0.35 s. Roughly **3.9 s of the 7.25 s is this crate's own field arithmetic**
at 65 ns a multiplication.

The 0.88 s of "build" above included a 0.61 s refusal traversal that has since been removed -- the claim
`sum G = 0` is `g_1(0) + g_1(1)`, already in round 1's message
(`docs/notes/2026-12-03-the-check-that-was-a-second-traversal.md`) -- so the build is now 0.27 s
(`mac_vecs` 0.20 s + `eq_evals` 0.08 s) and the prover is 6,606 ms.

That makes the remaining lever the field layer, not the sum-check's loops: a 4x64-bit representation with lazy
reduction (the Radix-51 style the modern proof systems use) is single-digit nanoseconds per multiply, which would
take that 3.9 s to well under a second. It is also a rewrite of `field.rs` that every module depends on, and the
group layer still needs canonical scalars for the curve operations, so it is a project rather than an afternoon.
