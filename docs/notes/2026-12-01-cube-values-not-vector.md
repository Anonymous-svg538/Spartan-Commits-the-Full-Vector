# `vector` named the type, not the role

Situation: the test helper was

```rust
fn vector(len: usize) -> Vec<F> {
    (0..len).map(|i| F::from_u64(i as u64 + 1)).collect()
}
```

used as the committed data in every Hyrax test. It returns the values at the `len` cube points -- the dense
representation of the multilinear polynomial, which is exactly what a commitment covers and what `mle::eval`
expects. So the argument was never "some vector": it was the cube table.

The name described the container; the other fixtures in this crate describe the role (`chain_instance`,
`two_mul_witness`, `brute_eq`, `eval_point`). Renamed to `cube_values`, with a doc line saying what the values
are and who consumes them, and the test comment that said "the flat vector" now says "the same cube values".

Sixteen call sites, all inside the test module; nothing outside it could see the helper.

## Files touched

| File | Change |
|---|---|
| `src/pcs/hyrax.rs` | test helper `vector` -> `cube_values`, its doc, one test comment |
