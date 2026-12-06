# The attacks the suite never named

The red-team suite pinned the byte-level surface (truncation, non-canonical scalars, shape
confusion) and the binding surface (replay, the 64-flip sweep). A review pass over what a
"mainstream" adversarial suite covers found three classes it did not name, and they turned out to
be three different kinds of gap.

## The algebraic transforms (malleability)

Every test in `tests/tamper.rs` *replaces* one component with another value. None *transforms* a
valid proof, which is the classic SNARK attack surface: with homomorphic commitments, sums and
multiples of valid parts are again well-formed parts. Five cases added to `tests/redteam.rs`:

- scaling every scalar component by 2 -- rejected at sum-check #1's final comparison
  (`ClaimMismatch`);
- shifting every commitment row by one fixed point -- a *valid* commitment to a shifted vector,
  rejected at the same comparison (the commitment is absorbed first, so `r_x` moved);
- exchanging the two evaluation proofs -- rejected at the `v_Z` evaluation
  (`CommitmentMismatch`), which runs first against the swapped-in rounds;
- swapping two same-degree round messages (`rounds_g[0] ↔ [1]`, `rounds_m[0] ↔ [1]`) -- the one
  shape check that cannot help, because every round of one list carries the same sample count.
  `rounds_g` dies at the final comparison (`ClaimMismatch`), `rounds_m` at the `v_Z` evaluation
  (`CommitmentMismatch`);
- a non-canonical **point** encoding in a commitment slot (`0xff..ff >= p`), the group-side
  analogue of the existing scalar test.

What "sum of two proofs" adds: nothing new. The prover is deterministic, so two honest proofs of
one instance are equal and their sum is the scaled proof; proofs of *different* instances are the
replay case. That is stated in the audit report rather than tested a third way.

## The round index (F5, now pinned)

The transcript does not absorb the round index, and the audit recorded that as harmless because
the challenge chain orders the rounds. The reordering test above is the case that makes the
reasoning visible instead of asserted: the swap parses, passes every degree bound, and is
rejected by the chain's own comparisons. F5 stays "no action" -- but the sentence in the report
now names a test that would catch a regression, which a bare inference never could.

## The instance dimension (F8, fixed in code)

`TripletMat` checked its indices against the `m` it was *built* with but did not store `m`, so
`Instance::new` accepted a matrix built for `m = 4` (or `16`) inside a shape declaring
`num_vars = 8`. `verify` trusts the instance, and the threat model hands the instance to the
attacker, so this was an unchecked input. `TripletMat` now stores `m`, and `Instance::new`
compares it against `shape.num_vars` for all three matrices; two should-panic unit tests pin
both directions (the larger-`m` one carries an entry indexable only if `m` really were 8, which
would be an out-of-bounds read in `mac_vec`). Mutation #37 disables the comparison and dies on
the new tests.

The matrix digest does **not** hash `m`: the new check ties `m` to `shape.num_vars`, and the
shape is already absorbed into the transcript, so the dimension is bound through the shape.
Hashing it again would move every golden digest for no new binding.

## What moved and what did not

| | |
|---|---|
| golden digests | unchanged -- the digest reads `entries()`, and `m` is not hashed (see above) |
| proof bytes | unchanged |
| measured prover / verifier | re-measured: 3,951 ms `[3,924, 3,965]` and 217 ms `[216, 217]` against the previous 3,934 / 215 -- inside the machine's spread; the new assert runs once per `Instance`, outside both paths |
| mutation list | two new entries: #37 (matrix dimension) and #38 (the checked shift in the parser), both killed |
| redteam suite | 12 -> 17 tests; the audit table gains rows 19-24 |

## A named reason, not just "some Err" (row 5 tightened)

The same review pass tightened an existing case: `a_round_count_larger_than_the_buffer_is_an_error`
fed only the 4-byte header and asserted `is_err()`. Four bytes is the right input, not a weak one --
the guard must fire *before* anything is allocated, and a complete proof for `2^32 - 1` rounds
cannot exist in a test, which is the point of the guard. The weakness was the assertion: the same
four bytes also fail the truncation check, so the test could not tell which guard fired. It now
pins the exact reason (`round count too large: 2^s does not fit this platform's usize`), and
mutation #38 replaces the checked shift with a saturating fallback -- under the old `is_err()` that
mutant survived (the truncation check still refused the input); under the pinned reason it dies.
The comment's old claim, that the firing guard was the checked multiply, was wrong on two counts:
at `s = 2^32 - 1` the shift overflows first, and on 64-bit the multiply can never overflow for a
wire-representable count -- that guard exists for 32-bit platforms only.
