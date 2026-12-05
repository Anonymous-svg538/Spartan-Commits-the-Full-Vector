# A commitment-collision test that `open` already covered

Situation: `hyrax::tests` carried both

```rust
fn two_different_vectors_do_not_share_a_commitment() {      // commit(a) != commit(b)
fn open_accepts_the_committed_vector_and_rejects_another()  // open(a) true, open(b) false
```

The first is a consequence of the second, because `open` is defined as `commit(pp, values) == *c`: if two vectors
collided under `commit`, the second test's `assert!(!open(&pp, &c, &b))` would fail. So the bare `assert_ne!` on
two commitments could only go red when the second test already had -- it added no failure mode, only an assertion
that restated a property of the survivor.

Both name a real property (distinct vectors must not collide), so the property was not dropped: it moved into a
comment on the surviving test, where the recompute-and-compare definition makes it visible.

Mutation gate re-run after the deletion: 27/27 killed, so no mutation was leaning on the deleted assertion.

## Files touched

| File | Change |
|---|---|
| `src/pcs/hyrax.rs` | deleted `two_different_vectors_do_not_share_a_commitment`; comment on `open_accepts_...` naming the collision property |
