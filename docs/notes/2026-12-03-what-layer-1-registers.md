# Layer 1 was under-registered, and one of its citations was stale

`docs/acceptance.md` layer 1 listed eight invariants while the crate runs 124 tests. Eight is the right
*form* -- one row per invariant that would make the crate wrong if it failed -- but the selection had a
blind spot: `pcs` (27 tests), `field` (11), `transcript` (13) and `group` (6) had nothing registered,
even though commitment binding and the shape of an evaluation proof are exactly that kind of invariant.

Five rows were added, taking the table from 8 to 13:

| added invariant | test |
|---|---|
| a commitment is one group element per row, and another vector's commitment does not verify | `pcs::hyrax::tests::a_commitment_has_one_element_per_row`, `a_commitment_to_another_vector_is_rejected` |
| the evaluation proof has one round per halving, and a tampered round or wrong value is rejected | `the_proof_has_one_round_per_halving`, `a_tampered_round_is_rejected`, `a_wrong_value_is_rejected` |
| the asserted value is the multilinear extension at the claimed point | `the_claimed_value_is_the_multilinear_extension_at_the_point` |
| field elements decode only from canonical bytes | `field::tests::decode_rejects_noncanonical`, `bytes_roundtrip` |
| a challenge depends on label, boundaries and order | `transcript::tests::domains_are_separated`, `lengths_are_part_of_the_input`, `order_matters` |

`group` and `pcs::toy` stay unregistered on purpose: they are the arithmetic underneath the commitment
and a deliberately simple stand-in, neither of which is load-bearing for "this crate is done".

## The stale citation

Checking every cited name against `cargo test -- --list` turned up
`proof::tests::a_header_whose_length_check_would_overflow_is_rejected`, which does not exist. The test is
`a_header_whose_layout_does_not_fit_is_rejected` -- it rejects a header whose declared layout cannot be
produced on this platform, not one whose arithmetic overflows. Both the name and the row's prose were
corrected.

That check is now the rule for this file: a citation that does not resolve is doc rot, and the way to
find it is to compare the citations against `cargo test -- --list`, not to re-read the prose.

## Phase labels removed

Seven `(M1)`/`(M2)`/`(M3)` markers came out of the table. They recorded when a row was finished, which
says nothing to a reader deciding whether the crate is done today, and they invite the reader to think a
milestone marker means more than a green test. `SPARTAN_PLAN.md` keeps its `M0`-`M4` -- there the labels
are the plan's own index, not a comment on finished code.
