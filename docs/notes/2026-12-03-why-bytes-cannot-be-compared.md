# Why the proof bytes cannot be compared, and why the size gap is not a defect

The module comment in `difftest/tests/diff.rs` gave one reason for not comparing proof bytes: the transcript
differs. That reason is true and insufficient. Reading upstream's randomness settled it:

```rust
// src/random.rs, upstream d62b961
pub fn new(name: &'static [u8]) -> Self {
  let tape = {
    let mut csprng: OsRng = OsRng;
    let mut tape = Transcript::new(name);
    tape.append_scalar(b"init_randomness", &Scalar::random(&mut csprng));
```

Blinders come from `OsRng`, so every proof upstream produces differs from the last one, even on the same instance
with the same transcript. Two consequences:

1. **There is no byte string to compare**, not even upstream's against itself. Two implementations whose outputs are
   unrelated random variables cannot be checked byte-wise, whatever the transcript does.
2. **The transcript reason is still worth stating**, because it explains why the *first* message differs for a reason
   that is not a bug -- a reader who has not thought about the randomness would otherwise guess the hashing first.

## The size gap is a different fact

| | this crate | upstream | gap |
|---|---|---|---|
| `2^16` | 14,084 B | 20,896 B | +6,812 B |
| `2^20` | 40,100 B | 48,352 B | +8,252 B |

That gap is the `§8` zero-knowledge layer, which this crate does not implement (`docs/zk-gap.md`). It is not evidence
that something is missing, and it must not be read as one: a larger proof is what zero-knowledge costs, not what
correctness adds.

## Wording rule this produced

When a comparison is impossible, say *why in the strongest available form* -- here "we cannot compare bytes" is weaker
than "there is no byte string, because the producer's output is random". The second form also tells the reader what
would have to change for a comparison to become possible: a deterministic proof system on both sides.
