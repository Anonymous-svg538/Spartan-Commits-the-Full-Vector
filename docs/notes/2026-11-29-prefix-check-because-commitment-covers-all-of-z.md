# The prefix check exists *because* `io` sits inside `Z`

Situation: the comment above the public-prefix check read

> The commitment covers all of `Z = (io, 1, w)`, so without this check a prover could commit to a
> different `io'` and prove that statement instead.

Correct, but the "so" jumped: a reader can finish the sentence as "since `io` is part of what is
committed, the commitment already includes it" -- which is the opposite of the reason. The commitment
includes `io` and therefore ties the vector to no statement in particular: any `io'` can be committed.

Written out:

| fact | consequence |
|---|---|
| `Z` opens with `io` and the constant `1` (the public block, then called `io_prefix`) | the verifier's statement is inside the committed vector, not beside it |
| the commitment is unconstrained until checked | a prover may commit to an `io'` of its choosing and prove that statement |
| the verifier holds only its own `io` | it must compare the visible prefix against its own `(io, 1)` |

That is also why the index is `num_io + 1` and not `num_io`: the constant `1` is part of the public
prefix.

Contrast with the paper: it commits only `w`, reports `w~(r_y[1..])`, and the verifier recombines
`Z~(r_y)` from its own `(io, 1)` -- there `io` enters through the verifier's own arithmetic, so no
separate comparison is needed. Here the commitment covers all of `Z`, so the tie to the statement has to
be checked explicitly instead. This is the same departure `docs/divergences.md` records as "the prefix
check stands in for step 15".

Note on where the rejection actually lands: the test `the_same_proof_under_a_different_io_is_rejected`
takes `is_err()`, and in practice a different `io` already changes the absorbed statement, hence the
challenges, hence the sum-check -- the prefix comparison is the last line of defence, not the first.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | comment above the public-prefix check in `verify_on` |

Tests, same day: `the_same_proof_under_a_different_io_is_rejected` carried the same sentence as the
comment it points at, so it was rewritten the same way rather than left contradicting it. Its second
paragraph (the rejection usually lands earlier, in the challenges -- this comparison is the last line of
defence) is unchanged; it answers a question the first does not.

Name used in both places: "the public-prefix check", matching the heading in `verify_on` and the
"public-prefix comparison" of the test's second paragraph.
