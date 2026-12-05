# `Commitment::to_bytes` grew its output instead of sizing it

Situation: the function read

```rust
pub fn to_bytes(&self) -> Vec<u8> {
    self.0.iter().flat_map(|p| p.to_bytes()).collect()
}
```

`flat_map` is there for a type reason, not a stylistic one: `Point::to_bytes` returns `[u8; 32]`, an array
that is `IntoIterator<Item = u8>`, so flattening is what turns a sequence of arrays into a sequence of
bytes. Without it the same chain collects a `Vec<[u8; 32]>`.

What the flattening costs: `FlatMap` has no usable `size_hint` (the total is the sum over the inner
iterators, which it does not compute), so `collect` starts empty and doubles. The output is 32 bytes per row,
32 KiB at 2^20 -- small in absolute terms, but it is the same shape of mistake as the opening encoder
(`docs/notes/2026-11-27-opening-bytes-preallocates.md`), and the neighbouring `EvalProof::to_bytes` already
does it the other way:

```rust
let mut out = Vec::with_capacity(self.rounds.len() * 128);
for round in &self.rounds { ... out.extend(...) }
```

Decision: `Commitment::to_bytes` now matches -- `Vec::with_capacity(len * 32)` and `extend`. One allocation,
no reallocation chain, and the two encoders in the module read the same way.

The type reason for `flat_map` is still worth knowing: it is the shortest way to flatten a sequence of
fixed-size arrays, and it is used deliberately where the output size is unknown.

## Files touched

| File | Change |
|---|---|
| `src/pcs/hyrax.rs` | `Commitment::to_bytes` |
