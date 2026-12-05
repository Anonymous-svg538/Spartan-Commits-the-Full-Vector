# Step 12's comment led with the difference instead of the line

Situation: the comment above step 12 opened with what the paper does:

> The paper reports `w~(r_y[1..])` and lets the verifier rebuild `Z~(r_y)` from its own `(io, 1)`
> (step 15); here the commitment covers all of `Z`, so the reported value is `Z~(r_y)` itself and
> there is no step 15. See the module docs.

To read it, one has to hold the paper's variant first and then undo it -- for a line whose whole
content is "report the value of `Z` at `r_y`". The departure is real, but it is a consequence of what
the line does, not its definition.

Decision: state the line, then the difference.

    // Step 12: the claimed value of `Z` at `r_y`. The commitment covers all of `Z`, so it is reported
    // as it is. The paper commits only `w`, reports `w~(r_y[1..])` and rebuilds `Z~(r_y)` from its own
    // `(io, 1)` at step 15 -- a step with no counterpart here. See the module docs, "One departure
    // from the paper's box".

Two smaller repairs: "See the module docs" now names the section it means, and the sentence order is
ours-then-theirs, which also matches how the module header states the departure.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | one comment above step 12 in `prove_on` |

Follow-up, same day: "the claimed value of `Z` at `r_y`" dropped the tilde. `Z` is the vector; the
thing a point can be plugged into is its multilinear extension, and this crate writes that `Z~` (as it
writes `eq~`, `A~`, `B~`, `C~`). The same missing tilde was in two more places -- `proof.rs`'s module
header and the doc on `Proof::v_z` -- so all three now read `Z~(r_y)`, and the paragraph in `proof.rs`
was reflowed after the edit.

Third repair, same line: `(io, 1)` was written without its tilde. In the paper's step 15 the public
half is evaluated, not carried -- `Z~(r_y) = (1 - r_y[0]) w~(r_y[1..]) + r_y[0] (io, 1)~(r_y[1..])` --
so the comment says `(io, 1)~(r_y[1..])`, and the same formula in
`docs/notes/2026-11-16-z-layout-vs-closed-form.md` (which quoted it without tildes while its own
corrected version three lines later had them) now reads the same way.

The bare `(io, 1)` in the module header's discussion of the public half stays: there the vector itself
is meant, not its value at a point.

Kept, and made direct. The check stays because it is the contract between the two layers, but its
message said what the opening claims ("the opening claims Z(r_y)") rather than what the equality
requires. It now reads

    // The commitment layer returns its own claim; it must be the value computed just above, or the
    // proof would carry two different ones.
    assert_eq!(claimed, v_z, "the opening must claim the value computed here");

Worth recording honestly: with `toy`, both sides are the same `mle::eval` call, so this assertion
cannot fail today. It becomes a real cross-implementation check when Hyrax computes its claim from the
matrix layout instead. It stays an `assert_eq!` rather than `debug_assert_eq!` because it costs one
32-byte comparison -- unlike `cube_sum(&sum2) == merged`, whose O(m) cost is why that one is
debug-only.
