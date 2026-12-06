# The padded path now runs end to end

Nothing in the crate exercised a block that actually needed padding: `chain_instance` and every other fixture
use one public entry, so `(io, 1)` was always two entries and `public_block_at` only ever summed two terms.
`tests/public_block.rs` builds a circuit with ten declared public entries -- block of eleven, padded to fifteen,
`m = 32` -- proves it, verifies it, and then checks that the same proof does **not** verify against (a) a
different value in one of the five padding slots, or (b) a different declared entry. The first of those is
the one that matters: it is a slot the circuit says nothing about, and the statement says it must be zero.

## Files touched

| File | Change |
|---|---|
| `tests/public_block.rs` | new: 10 public entries, padded to 15, `m = 32`; rejects a changed padding slot and a changed declared entry |
