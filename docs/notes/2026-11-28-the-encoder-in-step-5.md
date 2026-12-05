# "the encoder guarantees" named the wrong object

Situation: the comment above step 5 read

> Step 5: sum-check #1 from the claim T_1 = 0 the encoder guarantees.

Two readings are possible and both are wrong in their own way:

- `protocol::encode` -- the function that builds `Pp`. It calls `toy::setup` and nothing else; it
  guarantees nothing about any sum.
- "the encoder" as the code that computes `G` -- closer, but the claim is not something any code
  guarantees: it is a theorem about the encoding.

What actually gives `T_1 = 0` is Theorem 4.1 (printed p. 16): there exists a degree-3, `log m`-variate
`G` with `sum over the cube = 0` if and only if the instance is satisfiable. The value is a property of
the §4 encoding of the instance, not of a function that could be pointed at.

What the code does with it is the part the comment should have carried: it recomputes `cube_sum` and
returns `InstanceUnsatisfied` when the sum is non-zero, so on an unsatisfying witness the refusal is
immediate rather than a claim taken on trust.

Decision: the comment now names Theorem 4.1 and says the check refuses rather than assumes.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | one comment above step 5 in `prove_on` |
