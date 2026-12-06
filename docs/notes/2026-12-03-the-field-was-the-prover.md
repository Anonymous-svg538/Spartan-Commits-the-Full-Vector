# The field was most of the prover, and now it is not

`field::F` was a newtype over `curve25519_dalek::Scalar`. It is now four 64-bit limbs with CIOS Montgomery
reduction, written in this crate (`src/field.rs`), with the old implementation kept in `src/field_legacy.rs` for
cross-checking. The switch moved the prover from 6,606 ms to **3,857 ms** and the verifier from 585 ms to
**210 ms**, with the proof bytes unchanged to the byte.

## The step before it

`docs/notes/2026-12-03-the-golden-bytes-before-the-rewrite.md` pinned the proof bytes at three sizes and the field's
edge-case outputs by digest, and `docs/notes/2026-12-03-a-second-field-that-is-4-5x-faster.md` compared the new
arithmetic against dalek operation by operation (`add`/`sub`/`mul` over every pair of 209 inputs, `pow` at seven
exponents, `inv`, `batch_inv` with zeros, 500 wide reductions, and a 1000-step mixed chain). Both existed before the
production path changed; the switch itself then had one job -- do not move a byte -- and it did not.

## What moved

| at `2^20`, median of five | before | after |
|---|---|---|
| prover | 6,606 ms (1.47x paper) | **3,857 ms (0.86x paper)** |
| verifier | 585 ms (1.60x paper) | **210 ms (0.57x paper)** |
| proof | 40,100 B | 40,100 B |
| same machine vs upstream | 7,353 / 3,319 ms, 2.2x | **4,040 / 3,235 ms, 1.2x** |
| verifier vs upstream | 630 / 334 ms, 1.9x | **214 / 325 ms, 0.7x** |

The prover is now faster than the paper's own number on a machine that would have measured it slower, and the
verifier is faster than the reference implementation on the same machine. Both of those statements are about
implementation, not about a different protocol: the bytes are identical.

## The shape of the prover changed

| stage | before | after |
|---|---|---|
| `commit` | 2.89 s (44%) | 2.88 s (74%) |
| sum-check #1 | 1.90 s (29%) | 0.48 s (12%) |
| `v_abc` | 0.27 s | 0.07 s |
| sum-check #2 | 1.16 s (18%) | 0.31 s (8%) |
| the two evaluation arguments | 0.36 s | 0.16 s |

The commitment is untouched by the field change -- it is dalek's group arithmetic -- so it went from the second
largest piece to three quarters of the prover. That is now the only large piece left, and it is already faster than
the reference's own commitment (2.88 s against upstream's 3.09 s for the same stage), so further work there would
have to beat dalek's curve code rather than this crate's.

## What the switch had to reproduce

`F`'s public surface is identical: `ZERO`, `ONE`, `from_u64`, `from_bytes` (strict), `to_bytes`, `from_wide`,
`rand`, `sq`, `pow`, `inv` (with `None` for zero), `batch_inv` (zeros pass through), `is_zero`, the four operators
with their assignment forms, and `inner()`, which hands a canonical `Scalar` to the group layer. `inner()` goes
through `to_bytes` and `Scalar::from_bytes_mod_order`, about a million times at `2^20` inside the commitment MSMs;
if that had been expensive it would have shown up in the commitment stage, and it did not (2.89 s either side).

## The contract test runs twice now

The behavioural tests that used to pin `F`'s arithmetic (a product that wraps near `ell`, a wide reduction, two
values far above 64 bits, the encoding rules) now live in `field::tests` -- the
`decode_rejects_noncanonical`, `wide_reduction_matches_python_bigint`, `mul_matches_python_bigint` and edge-case
family -- and `field_legacy` keeps its own copy of the same list.
Two implementations, one contract: that is what makes keeping the old file worth its space.

## Mutation coverage of the new code

Five mutants replace the three that targeted the old implementation: a `from_bytes` that accepts non-canonical
bytes, a `batch_inv` that stops passing zeros through, a group multiplication that ignores the scalar, and two on
the Montgomery core (the reduction constant off by one, and multiplying by one limb of `b` every round). All five
are killed, thirty of thirty in total.
