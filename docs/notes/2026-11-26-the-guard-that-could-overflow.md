# The guard against a huge allocation must not itself overflow

Removing the opening's length prefix made `m` a derived value, `1 << s`, read off a header that
arrives from whoever sent the proof. The guard against over-allocation then became

```rust
if at.remaining() < (m + 1) * SCALAR_BYTES { ... }
```

which overflows for `s` near 59: `(2^59 + 1) * 32` is just past `u64::MAX`. Measured on a 13,852-byte
input whose header claims `s = 59`:

| Build | Result |
|---|---|
| debug | `panicked at src/proof.rs: attempt to multiply with overflow` |
| release | `ProofMalformed { "proof is truncated" }` -- by luck, because the wrapped product was tiny |

A debug build is what a reviewer runs, so a 14 KB input could take the verifier down. Both guards now
use checked arithmetic (`checked_add` / `checked_mul`), and the round-list guard does too: its
`count * (4 + expected * 32)` has the same shape, with `count` also arriving from the wire. Tests:
`a_header_whose_layout_does_not_fit_is_rejected` (then named
`a_header_whose_length_check_would_overflow_is_rejected`) and the earlier
`a_header_claiming_more_rounds_than_the_bytes_hold_is_rejected`. One mutation covers it (`parse:
unchecked multiply in the opening guard`).

Three guard messages exist for the opening's length, one per failure, and they name different
things on purpose: `"round count too large: 2^s does not fit this platform's usize"` (the shift is
out of range -- `s >= 64` here, `s >= 32` on a 32-bit target; measured), `"the opened vector is too
large for this platform"` (`2^s` exists but `(2^s + 1) * 32` overflows), and `"proof is truncated"`
(the bytes are short). The first names the round count although what it protects is the opening,
because `s` is the input that is wrong.

The lesson generalises past this file: **a guard written to prevent a huge allocation must not itself
overflow**, because the value it guards against is attacker-chosen.

## Files touched

| File | Change |
|---|---|
| `src/proof.rs` | both length guards use `checked_shl` / `checked_add` / `checked_mul` |
| `tests` | `a_header_whose_length_check_would_overflow_is_rejected` |
| `scripts/mutate.py` | mutation `parse: unchecked multiply in the opening guard` |

The guard comments' own wording is a separate record: `2026-11-26-the-opening-guard-comments-state-the-threat.md`.
