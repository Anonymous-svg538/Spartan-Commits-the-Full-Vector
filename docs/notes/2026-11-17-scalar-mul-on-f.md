# Scalar multiplication lives on `F`, not on the group layer

Decision: `field.rs` implements `impl Mul<RistrettoPoint> for F`, so `f * point` works and no
dalek type appears in `group.rs` or `pcs/`.

## The problem

A commitment is a sum of `coefficient * generator`, so the group layer must multiply a
`RistrettoPoint` by a field element. dalek's `Mul` for `RistrettoPoint` takes its own `Scalar`;
our `F` is a newtype over it, and Rust has no implicit conversion, so something must convert.

## The three options

| | Where the conversion lives | Consequence |
|---|---|---|
| A | inherent `F::to_scalar(self) -> Scalar`, `pub(crate)` | simplest; every caller in `group`/`pcs` has to name `Scalar` in its signatures |
| B | `impl Mul<RistrettoPoint> for F` in `field.rs` (**chosen**) | call sites read `f * point`; dalek's types stay out of the higher layers |
| C | `impl From<F> for Scalar` | idiomatic (local type in a trait parameter is allowed by the orphan rule), but publishes the conversion as public API |

B wins on the same principle used elsewhere in `field.rs`: the newtype owns the invariants and
the conversions, and everything above it works with `F` only. Changing the curve then means
editing one file.

Note the reverse impl (`impl Mul<F> for RistrettoPoint`) would also compile (the orphan rule is
satisfied by `F` appearing as a trait parameter), but nothing needs `point * f` yet, so it is
not written.

## Why it is safe to have before M3

It has real callers in the test suite, so it is not dead code, and those tests check the
properties that matter rather than the implementation:

- group law: `(a + b) * g == a * g + b * g`, and `a * (b * g) == (a * b) * g`
  (the second ties field multiplication to scalar multiplication -- exactly the identity a
  commitment relies on);
- identities: `0 * g` is the neutral element, `1 * g == g`, and `(-a) * g + a * g` is neutral.

If the conversion were wrong (say it passed the raw bytes instead of the scalar), the field
tests would still pass while these fail.

## Not exposed

`Mul` is implemented for a local type, so it does not widen our public API to include dalek
types; a caller outside the crate can write `f * point` only if they already depend on
`curve25519-dalek` themselves.
