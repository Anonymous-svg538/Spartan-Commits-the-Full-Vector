# The opening-length guard: who it is for, and what it replaces

Situation: `verify` starts with a guard that has no analog in the paper:

    if proof.opening.len() != m + 1 { return Err(ProofMalformed { .. }) }

Its comment explained the parser's side at length ("the parser cannot produce a mismatched opening --
its length is `2^s`, read off the same header...") and then compressed the part that matters into "the
commitment's own assertion would panic", which leaves the reader to guess which assertion and why it
would run.

What it means, spelled out:

- `from_bytes` reads `s`, computes `m = 2^s`, and consumes exactly `m + 1` field elements. A parsed
  proof cannot violate the guard: short input is `proof is truncated`, long input is trailing bytes.
- `Proof`'s fields are `pub`, so a caller (or a test) can assemble one in memory whose `opening` has a
  different length. That is the only way in.
- Without the guard, execution reaches `toy::open` / `mle::eval`, which assert on length. On
  caller-supplied data an assertion is a panic, and a library whose verifier panics on malformed input
  hands an attacker a denial of service.

Decision: the comment now leads with who can fail the check, then says what it prevents. Same
information, in the order a reader needs it.

Gap worth naming: no test covers this branch. `grep -rn "opening's length disagrees" src/ tests/` hits
only the source. A hand-built `Proof` with `s = 2` (so `m = 4`, needing `opening.len() == 5`) and three
entries would exercise it.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | comment above the opening-length guard in `verify` |
