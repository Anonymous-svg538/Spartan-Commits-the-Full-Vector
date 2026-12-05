# The proof field's name, settled

Situation: `Proof` carries two evaluation proofs -- one at `r_y` that settles `v_z` (the paper's step 13), one at
the point the transcript picks for the public block (standing in for step 15). The first was called `eval`. The
second had been named `public_block` on 2026-12-01, by the same rename that turned `prefix` into `public_block`
everywhere.

That name pointed at the subject instead of the thing: `proof.public_block` read as the block of `Z`, which is an
entry range, not an `EvalProof`. It also did not match its sibling, which says what the value *is*.

Two steps the same day:

| name | why it moved on |
|---|---|
| `block_eval` | says "proof"; still leans on "block", which names a layout unit rather than the part of `Z` that is public |
| **`public_eval`** | the qualifier people reach for here is "public" -- the part of `Z` that is public, as against the witness |

Rejected along the way: `io_eval` (the object is `(io, 1)`, one entry longer than `io`, and `io` already names the
vector), `public_block_eval` (accurate but lopsided next to `eval`), `eval_public` (reads as "this value is
public").

What did *not* change, because there the object rather than a proof is being named: the functions `public_block`
(entries), `public_block_at` (value), `public_block_point` (point), and the transcript label `public_block`.

The pair now reads `eval` / `public_eval`, and the division of labour is: `public` says which part of `Z`, `eval`
says it is an evaluation proof.

## Files touched

| File | Change |
|---|---|
| `src/proof.rs` | field renamed, doc says the qualifier names the part and the noun the kind |
| `src/protocol.rs` | local binding, the verify-time shape guard, the second `eval_verify` call |
| plan §0, `docs/notes/2026-12-01-prefix-is-not-io.md` | cross-references |
