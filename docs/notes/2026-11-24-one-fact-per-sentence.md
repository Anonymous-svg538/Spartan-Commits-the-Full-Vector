# One fact per sentence, in a five-line test

The corrected comment on the MSM wiring test first came out as three clauses:

```rust
// both sides go through our `Mul` impl, so this pins the accumulation loop and the
// wrapping, not the multiplication itself. `...` is the test that reaches the same claim
// through `Add` alone
```

Precise, and harder to read than the code under it. It is now:

```rust
// Both sides use the same `Mul`, so this only checks the loop in `msm`.
// The test below checks the multiplication itself, through `Add`.
```

and, on the other test, one line:

```rust
// `3 * G` against `G + G + G`: no `Mul` involved, so a wrong `Mul` shows up here.
```

Two principles: a comment states the fact the reader needs at that line and stops; and when a
rewording makes a comment more accurate but longer, rewrite it again -- accuracy is not a licence
for a paragraph in a five-line test.

## Files touched

| File | Change |
|---|---|
| `src/group.rs` | the two scalar-multiplication test comments: one fact per sentence, no unsupported "independent" |
