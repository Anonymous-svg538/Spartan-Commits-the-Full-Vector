# A zero challenge: the prover panics, the verifier rejects

Situation: the prover side carried

```rust
let c_inv = c.inv().expect("a challenge is nonzero with overwhelming probability");
```

with no explanation of what the phrase rests on, and the verifier side carried a silent `None => return false`.
The two halves of the same event were documented in one place and not the other, and neither said why the
handling differs.

Why zero is negligible: the challenge is squeezed from the transcript. A 64-byte digest is reduced into a
field of about `2^252` elements, so the probability of landing on 0 is about `2^-252` (the reduction's bias is
around `2^-262.5`, so the honest estimate is not improved by it). To force it, an adversary would have to grind
the transcript until the digest reduces to 0, which costs about `2^252` work.

Why the sides differ:

| side | on `c = 0` | reason |
|---|---|---|
| prover | panic | it runs on our own machine, so the worst outcome is our own crash; and the event costs an adversary the same `2^252` it would cost to break the scheme |
| verifier | return `false` | it consumes untrusted input. A panic reachable from a supplied proof is a denial-of-service surface, while rejecting costs only the `2^-252` chance of refusing an honest proof |

Rejecting is also the correct response on the merits: with `c = 0` the fold needs `c^{-1}`, which does not
exist, so there is no protocol left to run. Both sides now say so where the decision is made.

## Files touched

| File | Change |
|---|---|
| `src/pcs/hyrax.rs` | comments at the prover's `expect` and the verifier's `None` arm |
