# Three slices, taken two ways -- and a fix that went the wrong way

Situation: `Proof::from_bytes` reads three length-delimited pieces in a row -- the commitment, the first evaluation
proof, the second. The commitment was bound to a name before being parsed; the two evaluation proofs were not:

```
let commitment_bytes = cur.take(rows * POINT_BYTES)?;
let commitment = hyrax::Commitment::from_bytes(commitment_bytes).ok_or(...)?;
...
let eval = hyrax::EvalProof::from_bytes(cur.take(eval_bytes)?, cols).ok_or(...)?;
```

Both shapes work. Two shapes for one job is what a reader trips on, because it invites a reason that is not there --
the name was only an anchor for the comment above it.

The first fix went the wrong direction: it deleted `commitment_bytes` and inlined that call, so all three were
inline. That removed the difference on paper and left the actual complaint in place -- the two evaluation takes still
sat inside their parse calls, one of them feeding a length that had been computed three lines earlier. Removing a
name is not the same as giving the other two one.

Final shape, all three identical:

```
let <what>_bytes = cur.take(<length>)?;
let <what> = <Type>::from_bytes(<what>_bytes, ...).ok_or(...)?;
```

`eval_len` names the byte count, `eval_bytes` and `public_bytes` name the slices, so no name stands for two kinds of
thing. `cur.take` returns a slice of the input rather than of the cursor, which is why the two evaluation slices can
be alive at once -- that design is what makes this shape available at all.

Order matters and is now stated once, above the three: `take` compares against the bytes actually present before
anything is allocated, so a forged header costs one comparison rather than a reservation.

Lesson: when two places disagree in style, decide which one is the reference *before* editing. Deleting the odd one
out is a real option, but it is a choice, not a cleanup -- and here it was the wrong half to delete.

## Files touched

| File | Change |
|---|---|
| `src/proof.rs` | `commitment_bytes`, `eval_bytes`, `public_bytes` all bound before parsing; `eval_len` for the count |
