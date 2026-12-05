# Two `absorb_round`s, only one of which is an interface

Situation: `hyrax.rs` had

```rust
fn absorb_round(t: &mut Transcript, round: &Round)
```

and `protocol.rs` has

```rust
fn absorb_round(t: &mut Transcript, label: &str, round: &RoundPoly)
```

Different modules, so nothing breaks: one absorbs a sum-check message (a `RoundPoly`, its samples), the other
absorbs one dot-product round (two points and two field elements). But the names say the same thing about two
different objects.

The crate does tolerate repeated names in one place, and it is worth separating the two cases:

| kind | example | keep? |
|---|---|---|
| interface parity | `setup`, `commit`, `open`, `eval_prove`, `eval_verify` in both `toy` and `hyrax` | yes -- `pcs/mod.rs` says the protocol touches exactly these four points, so a replacement scheme must offer the same names |
| internal helper | `absorb_round` in each module | no -- neither module is a substitute for the other, so the shared name only invites reading the wrong one |

Renamed the helper to `absorb_dot_round`, matching the transcript label `hyrax/dot-product` chosen earlier.
`protocol`'s stays as it is: it absorbs what the paper calls a round polynomial, which is the thing sum-check
has.

## Files touched

| File | Change |
|---|---|
| `src/pcs/hyrax.rs` | `absorb_round` -> `absorb_dot_round`, three sites |
