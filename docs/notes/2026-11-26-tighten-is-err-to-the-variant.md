# A parse failure must be asserted by its variant, not by `is_err()`

Two parse tests asserted `is_err()` where every other one in the file asserted the variant. That is a
weaker claim than it looks: `is_err()` also passes when the parser rejects for an unrelated reason --
a `RoundCountMismatch` where the test means "trailing bytes are refused" would go unnoticed. Both now
assert `matches!(…, Err(SpartanError::ProofMalformed { .. }))`, which names the class of failure and
still ignores the `reason` string (prose, and platform-dependent). Checked that the tighter form has
teeth: temporarily making that branch return `RoundCountMismatch` turns `rejects_trailing_bytes` red;
restoring it turns the suite green.

## Files touched

| File | Change |
|---|---|
| `src/proof.rs` (tests) | `rejects_trailing_bytes`, `rejects_truncated_input`: `matches!(…, ProofMalformed { .. })` instead of `is_err()` |
