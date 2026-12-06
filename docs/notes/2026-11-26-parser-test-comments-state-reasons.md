# Parser-test comments carry their reason, not their conclusion

Two comments in the parser's tests were rewritten to carry their reason instead of their conclusion:

- `a_longer_round_list_parses_but_is_not_the_instance` said only "three rounds parses; rejecting it is
  the verifier's job", which invites the question it was meant to answer. It now states the one check
  the parser *can* make -- the opening must carry `2^s` entries, so three rounds needs eight -- that
  this proof supplies them, and that `verify` owns the disagreement with `log m`. The second comment
  about `2^3` entries went away with it.
- `rejects_noncanonical_field_element` filled 32 bytes with `0xff` without saying why that value is
  guaranteed invalid. It now does: `2^256 - 1` is about sixteen times the field order, so it fails
  `value < ell` outright. A random fill is canonical one time in sixteen (measured 6.22% over 200,000
  draws), and `0x00` is the zero element and parses -- so a test whose input is only *probably*
  invalid would be checking something else.

## Files touched

| File | Change |
|---|---|
| `src/proof.rs` (tests) | the two comments above |
