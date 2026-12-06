# The two sample-count failures are different, and the docs say why

The note on the two sample-count failures read "too few is `RoundPolyMalformed` (a message that does
not pin down any polynomial of the bound's degree)" -- "of the bound's degree" and "any polynomial"
say the same thing twice, and neither says why the two errors are separate. The rule now names the
difference: too many samples is a claim of a degree the protocol refuses, too few points cannot
determine a polynomial of that degree at all, because `degree + 1` is the minimum. `errors.rs` said the
same thing less clearly ("does not pin down the polynomial the prover is committing to") and now says
the message cannot say which polynomial of that degree is meant.

## Files touched

| File | Change |
|---|---|
| `src/proof.rs` | `read_rounds`'s doc |
| `src/errors.rs` | `RoundPolyMalformed`'s doc |
