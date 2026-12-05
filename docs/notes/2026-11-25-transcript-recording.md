# Recording the absorption order

## The question it answers

Can a transcript be audited after the fact -- "what did we actually absorb, in what order?" No: the
state is a `Sha3_512` sponge, and `update` mixes bytes into 200 bytes of internal state
irreversibly. `finalize` consumes even that. There is nothing to read back, so the honest answer is
that the derivation is auditable (anyone re-derives the same challenges from `io` and the proof)
but the *contents* are not.

That gap has two practical costs:

1. When a proof fails to verify, the verifier knows only that a challenge differed. Which message
   diverged, and at which position, stays invisible.
2. When the protocol gains its absorption list (a batch-3 concern), nothing can check that list
   against what the code does: both live in prose.

## What was added

A parallel record, off by default:

```rust
let mut t = Transcript::new(b"...");
t.record();                       // start keeping the order
// ... absorb / challenge as usual ...
t.recorded();                     // Some(&[Step]) -- or None if recording was never on
```

```rust
pub enum Step {
    Message { label: String, data: Vec<u8> },   // mirrors an absorb call
    Fold { label: String, bytes: [u8; 64] },    // a challenge written back into the state
}
```

`Fold` carries the bytes that went into the hash, so `F::from_wide(bytes)` is exactly the challenge
the caller received -- a record that cannot drift from the value it describes.

Two design points worth stating, because both were tempting to do otherwise:

- **Not gated behind `#[cfg(test)]`.** A failing proof in the field is where the record is most
  useful, and `#[cfg(test)]` items are invisible to `tests/*.rs` anyway, so gating it would have
  bought nothing. The cost when off is one `Option` field and a branch per absorb.
- **The record is beside the hash, never inside it.** Recording must not change a single challenge,
  or a proof produced with recording on would fail against a verifier with it off. Pinned by
  `recording_does_not_change_the_challenges`.

## Guards

| Test | What it pins |
|---|---|
| `recording_is_off_by_default` | `recorded()` is `None` until asked |
| `recording_does_not_change_the_challenges` | identical challenges with and without recording, for both a message and a challenge |
| `recording_lists_the_absorption_order` | order, labels, `absorb_field` appearing as a 32-byte message, and `from_wide(fold bytes) == returned challenge` |

Two mutations were added with the code, and both are killed by the third test: logging every
message with empty `data`, and logging a fold of zeros instead of the challenge's bytes.

## Wording of the guards

Comments here state the thing and its consequence, not a metaphor:

| Before | After |
|---|---|
| "bookkeeping beside the hash, not part of it" | "a side channel, not an input" |
| "or a proof made without recording would not verify" | "and the flag would silently become part of the protocol" |
| `expect("recording was turned on")` | `expect("record() was called before recorded()")` -- the panic location already says where; the message has to say which contract broke, so it names both calls. `Option::expect` prints the message alone (no `: None`), so the string must stand on its own |
| "Fold back with its own separator rather than through `absorb`" | "`FOLD`, not `absorb`: the fold is internal, and going through `absorb` would let a caller's message labelled "challenge" write the same bytes as this fold" |

Same pass on the module paragraph and on `record()`: the consequence ("the flag is not part of the
protocol", "recording cannot move a challenge") is stated where the reader meets the decision, and
the mechanism is one clause behind it rather than in front.

## What it is not

It is not a wire format and not part of the proof. Two parties disagreeing about a verification can
each dump their record and diff it -- that is the intended use -- but the record itself proves
nothing; the challenges are what bind.
