# The verifier rejects an extra round; the parser-only test went away

`a_longer_round_list_parses_but_is_not_the_instance` had an unproven half. Its comment said `verify`
rejects a round count that disagrees with `log m`, but nothing checked it: the test only asserted that
the parser accepts. The shape is forced, too, and worth recording -- `s` is derived from the number of
round messages, so an eight-entry opening with two rounds is `trailing bytes`, not a longer opening.
Three rounds and eight entries is the only self-consistent shape. The verifier's half now lives at its
own layer: `protocol::tests::a_proof_with_more_rounds_than_the_instance_is_refused` builds an honest
proof, adds a round to both lists, grows the opening to `2^(s+1)`, checks that it still parses, and
then that `verify` answers `RoundCountMismatch`. The parse test's comment points at it.

`a_longer_round_list_parses_but_is_not_the_instance` was then deleted, not kept as a pair with the new
protocol test. Everything it asserted already existed: a three-round proof parses (the hand-built
byte test covers `s` in `1..=3`, `roundtrips` covers the fixture's `s = 2`, and the protocol test parses
a four-round one), the opening length follows from `s` (the same inputs), and the layering it was named
after is stated in the module header -- "`s` is carried rather than derived so that parsing needs no
instance" -- with the verifier's half now proven by the protocol test. A test that repeats an assertion
makes the suite look broader than it is.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` (tests) | `a_proof_with_more_rounds_than_the_instance_is_refused` |
| `src/proof.rs` (tests) | `a_longer_round_list_parses_but_is_not_the_instance` deleted; the parse test's comment points at the protocol test |
