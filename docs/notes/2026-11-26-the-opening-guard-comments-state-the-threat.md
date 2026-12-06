# The opening-guard comments state the threat, in order

Two comments above the opening guards argued with themselves. The first explained a message choice
before explaining the guard: "The message therefore names the round count even though what the value
protects is the opening: `s` is the input that is wrong" -- `what the value protects` has no referent,
and the sentence runs backwards. It now says what `m` is, when `checked_shl` fails, and why the
message names `s` (that is the number a forged header got wrong). The second claimed "the same reason
as the round guard" for something else entirely -- a multiply overflow -- and now states its own
threshold: `(m + 1) * 32` overflows at `s = 59` on a 64-bit target, before the shift stops at 64.

Both guards now say that in that order: what is rejected, why it has to be rejected *before* the
allocation, and why the multiply is checked -- "a claimed billion rounds would reserve gigabytes for a
proof that carries a few kilobytes", "a plain `*` would panic in debug or wrap in release, turning the
guard into a pass". The earlier version stated the mechanism first and left the reader to work out
what goes wrong; a guard comment is read by whoever is about to weaken it.

## Files touched

| File | Change |
|---|---|
| `src/proof.rs` | the two comments above the opening guards |
