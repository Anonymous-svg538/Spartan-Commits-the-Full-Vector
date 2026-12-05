# `trailing_zeros` answers even when the answer is wrong

Situation: three places needed `k = log2(num_io + 1)` -- `Instance::new`, `public_block_point` and the
`debug_assert` in `public_block_at` -- and each spelled it as `(num_io + 1).trailing_zeros()`.

On a power of two that is right. On anything else it is silently wrong: `6.trailing_zeros() == 1`, so the point
would be built for a two-entry block while the instance has six public entries. The check would then pin entries 0
and 1 and leave 2..5 unconstrained -- not a crash, a soundness hole with no symptom.

`Instance::new` did assert the invariant, but `Instance`'s fields are `pub`, so a literal can be built without
going through it. The invariant was therefore a convention, not a property.

What changed: one method, `Shape::public_block_bits()`, holds the assertion and the reasoning; `Instance::new`,
`public_block_point` and `public_block_at` all call it, so there is one definition of `k` and one refusal. A
`#[should_panic]` test pins the six-entry case.

The stronger fix, not taken: making `Instance`'s fields `pub(crate)` with accessors would make the invariant
structural, since `new` would be the only constructor. It would also touch every integration test that reads
`inst.shape` / `inst.io`. Worth revisiting if the crate ever ships to outside users.

## Files touched

| File | Change |
|---|---|
| `src/r1cs.rs` | `Shape::public_block_bits`, `Instance::new` calls it, one `should_panic` test |
| `src/protocol.rs` | `public_block_point` and `public_block_at` call it instead of spelling `trailing_zeros` |
