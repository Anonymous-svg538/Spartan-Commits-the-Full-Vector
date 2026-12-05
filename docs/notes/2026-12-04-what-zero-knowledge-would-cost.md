# What zero knowledge would cost

Asked while closing the optimisation work: what did the speed cost, and what would the §8 zero-knowledge
transformation add? The first half turned into a correction (the reference does what we did); the second has
numbers, both from the paper and measured here.

## The correction: the reference's field is ours

`docs/divergences.md` entry 4 was written saying the paper's numbers came from `curve25519-dalek` and ours no longer
do. That was wrong. The pinned crate carries `src/scalar/ristretto255.rs`: four 64-bit limbs, `MODULUS`/`R`/`R2`
constants, Montgomery multiplication, "an adaptation of code from the bls12-381 crate". The paper says the same in
§9 (printed p. 33): the scalar arithmetic was borrowed and measured **10x faster** than dalek's, whose scalars are
kept as bytes for fast curve operations.

So the field rewrite is not a divergence from Spartan. It is the reference's own choice, reproduced: 4.5x here
against dalek's `Scalar`, where they report 10x against theirs. What we gave up -- dalek's documented constant-time
multiplication -- the reference gave up too. Entry 4 now says so, and records that it was first written on a false
premise found on 2026-12-04 while measuring the ZK tier.

## What §8 costs, from the paper

Figure 7 (prover, seconds) and Figure 8 (proof, KB), `2^20`:

| | SpartanNIZK | SpartanSNARK | ratio |
|---|---|---|---|
| prover | 4.5 s | 36.3 s | **8.1x** |
| proof | 48 KB | 142 KB | 3.0x |

At `2^16` the paper reads 0.33 / 2.6 s (7.9x) and 20.7 / 71.6 KB (3.5x), so the ratio is stable across sizes.

`SpartanSNARK` is §6 (a commitment to the instance) plus §8 (the hiding layer). §9.1 notes that on data-parallel
loads the NIZK tier's prover cost is what the SNARK tier achieves, because the computation commitment amortizes
across data-parallel units -- so the 8x is essentially §8: per-round commitments that hide the sum-check's round
polynomials.

## Measured on this machine

Same crate, both tiers, synthetic instance, release:

| | NIZK prove | SNARK prove | ratio | proof |
|---|---|---|---|---|
| `2^16` | 0.31 s | 1.97 s | **6.35x** | 20,896 -> 84,840 B (4.06x) |
| `2^18` | 1.06 s | 6.97 s | **6.57x** | 30,528 -> 120,136 B (3.9x) |

Slightly below the paper's 8x, which is what one expects when the machine changes and the instance does not.

## What it would mean here

A projection, marked as one, and it took two attempts to make it defensible. The first version applied the 6.4x to
this crate's sum-check alone and got 9-10 s; that is wrong, and the reference's own numbers say why. At `2^18` the
SNARK tier adds 5.9 s to a 1.06 s proof, while its sum-check is under 0.2 s of that -- so the added cost is not a
multiple of the sum-check, it is **per-round commitments to polynomials of size `m`**, roughly seven times what a
commitment to `Z` costs (their `polycommit` at `2^18` is about 0.8 s).

So the honest projection scales the *commitment*, not the sum-check:

- prover 3.86 s -> **about 25 s** (6.4x, the measured ratio; also what 2.88 s of commitment x 7.5 gives);
- proof 40 KB -> **about 120-160 KB** (3-4x);
- that is still about 1.4x faster than the paper's `SpartanSNARK` at 36.3 s, and no longer faster than its NIZK.

And with the constant-time field restored -- which entry 4 says the ZK transformation requires, since a hiding proof
makes the witness the thing only a timing observer could recover -- the field-bound part of the prover grows 4.5x
again on top, putting the total well past 30 s. That is the real price of the property, and it is why the entry
records it as mandatory only after §8 exists rather than as a blanket choice.
