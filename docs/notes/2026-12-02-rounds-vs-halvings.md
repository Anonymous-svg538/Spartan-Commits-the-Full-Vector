# Three words that were one word

Situation: "round" was doing three jobs in this crate, and a name like `eval_rounds` could mean any of them.

| job | the word now | where it appears |
|---|---|---|
| the message list sent each round | `rounds_g` / `rounds_m` | `Proof`, `read_rounds`, `write_rounds` |
| how many times the dot-product argument halves | `halvings` | `verify`, counted as `log2(cols)` |
| how many bytes something occupies | `*_bytes` | `byte_len`, `message_bytes`, `BYTES_PER_HALVING` |

What changed:

- `let eval_rounds = cols.trailing_zeros()` -> `let halvings = ...`. The old name sat next to `rounds_g`, which is a
  `Vec<RoundPoly>`; a count and a message list should not share a word.
- `const EVAL_ROUND_BYTES` -> `const BYTES_PER_HALVING`. `EVAL_ROUND_*` reads as a per-message-list quantity.
- `let rounds: usize = ... .sum()` inside `byte_len` -> `let message_bytes`. That one summed *bytes*, so the name was
  wrong in the third way: not a list and not a count, a size.

The word for the halving itself is the one the Hyrax module already uses ("argued by halving: log2(cols) rounds", and
`fold` for the operation). Keeping the count in the same family means `proof.eval.len() != halvings` reads as "the
proof has the wrong number of halvings", which is exactly what the guard means.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | `halvings`, plus a comment saying it counts halvings and not messages |
| `src/proof.rs` | `BYTES_PER_HALVING`, `message_bytes` |
