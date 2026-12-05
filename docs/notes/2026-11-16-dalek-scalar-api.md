# dalek 4.1 scalar API: three things that differ from expectation

Recorded while writing `src/field.rs` (M1). Type: API fact, saves a re-discovery.

## Symptom

Not a bug — a set of guesses that would have been wrong if written from memory:

1. `Scalar::invert()` returns **`Scalar`, not `Option<Scalar>`**; zero maps to zero.
   A wrapper that trusts it will silently propagate a wrong value when a zero slips in.
2. `Scalar::batch_invert(&mut [Scalar])` exists but its docs say every input **must be
   nonzero**, otherwise the whole batch is garbage.
3. `Scalar::random<R>(rng)` requires `CryptoRngCore`, which is a `rand_core` trait and is
   not re-exported by `rand` under that name.

## Cause

The 4.x rewrite moved to a canonical-bytes representation with `fiat-crypto`; the
"returns Option" habit comes from `ark-ff` and older dalek versions.

## Conclusion and guard

- `field::F::inv` checks `is_zero` first and returns `Option<F>`, so the zero-to-zero
  behaviour never escapes. Test: `inv_roundtrip` asserts `ZERO.inv().is_none()`.
- `field::F::batch_inv` is written here rather than delegating to dalek: it substitutes
  ONE for zeros while accumulating prefix products, so zeros come back as zero instead of
  poisoning the batch. Test: `batch_inv_matches_individual` includes a zero element.
- `F::rand` takes `RngCore` (from `rand`) and does a 64-byte wide reduction itself.
  Test: `rand_is_canonical_and_varies`.

Also useful: `Scalar::from_canonical_bytes([u8; 32]) -> CtOption<Scalar>` **is** the strict
decode now used — `Option::<Scalar>::from(...)` compiles because `subtle` provides
`impl From<CtOption<T>> for Option<T>`, so no `subtle` type appears in this crate's API.
An earlier revision kept a hand-copied `MOD: [u8; 32]` byte array and compared against it
by hand; that was dropped. The modulus is dalek's business, not ours, and a second copy is
a second thing to get wrong. `neg_one_is_minus_one` still cross-checks dalek's `-ONE`
against a hardcoded ell - 1 test vector, and `decode_rejects_noncanonical` builds ell
in-test as `(-ONE) + 1`.

Resolved versions: `curve25519-dalek 4.1.3`, `rand 0.8.8` (the reference implementation
pins 4.1.1; the patch difference is not behaviourally relevant).
