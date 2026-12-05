# The golden bytes, written down before the field is replaced

The field rewrite (`F` from dalek's 5x52-limb `Scalar` to a hand-written 4x64 Montgomery multiply with lazy
reduction) is the last large lever on the prover, and the one with the worst failure mode: a reduction bug does
not crash, it makes a proof fail *sometimes*. So the constraint goes in first, while the current code is still
the reference.

## What `tests/golden.rs` pins

1. **Proof bytes at 2^8, 2^10 and 2^12**: SHA3-512 over `Proof::to_bytes()`, plus the expected length. The prover
   is deterministic here -- `prove` seeds its transcript from the shape and the instance and draws every
   challenge from it, so there is no randomness to make the digest unstable -- and each pinned blob is also fed
   back through `from_bytes` and `verify`, so the fixture cannot drift into "stable but wrong".
2. **Field outputs for the operations the rewrite replaces**: `from_bytes` at the edges (`0`, `ell - 1`, and
   `ell` itself, which must be refused), `from_wide` on `0`, `1`, `ell`, `ell - 1 + 1` and an all-ones 512-bit
   input, `sq`, `pow`, `inv` (including `0`, which has none), `batch_inv` with a zero in the middle, and a
   64-step chain of `a * i + i^2` so that a change in associativity or in when reduction happens has somewhere
   to show up.

A digest that moves is either a deliberate format change -- update the constant in the same commit and say why --
or a bug.

## The module had to be debugged before it could guard anything

The first version failed on its own constants: the modulus was written out by hand and two bytes were wrong
(`0x12 0x58` and `0xf9 0xde` were typed as `0x12 0x65` and `0xf9 0xef`). `F::from_bytes(ell - 1)` returned
`None`, which is exactly what a hand-written constant deserves. The bytes are now taken from
`7237005577332262213973186563042994240857116359379907606001950938285454250989` printed in little-endian, and the
test asserts `max + 1 == 0` so the same typo cannot pass again.

## Two red checks

- Change the top byte of `ell - 1` from `0x10` to `0x11`: the fixture fails immediately, because the value stops
  being canonical.
- Change `pow(1000)` to `pow(999)` -- an input that is perfectly legal, so only the *output* differs: the digest
  differs and the comparison fails. That is the check that matters for a rewrite, since a lazy representation
  produces different internal values for the same element without producing invalid ones.

## Cost

`cargo test` in debug went from 0.33 s of unit work to about 8 s in total, 5.2 s of it the three proofs. The
`2^16` variant stays out of the default run (`#[ignore]`), as before. Release: 0.06 s.

## What it does not cover

`F::inv`, `pow` and `batch_inv` are pinned at three inputs each, not exhaustively; a rewrite that is correct on
those and wrong on others would pass. That gap is filled by the differential layer against dalek in the next step
(`field2` compared operation by operation), not by more golden values -- the golden file's job is to catch a
change that the differential test's own arithmetic could also get wrong.
