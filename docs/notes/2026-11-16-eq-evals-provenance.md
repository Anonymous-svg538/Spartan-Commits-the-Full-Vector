# Provenance of `eq_evals`

Recorded under the "reading upstream versus copying it" rule in `docs/scope.md`.
Type: **provenance disclosure**, not a pitfall note.

## Content

`eq_evals` in `src/mle.rs` (the doubling recursion for the `eq` table) has the
same **structure** as `EqPolynomial::evals()` in
`microsoft/Spartan/src/dense_mlpoly.rs`:

- the same recursion: `evals[i] = evals[i/2] * r[j]`, `evals[i-1] = evals[i/2] - evals[i]`;
- the same traversal direction: high to low, so the lower half is read before the upper
  half is written.

It was derived from the paper's definition in §2.3,
`eq(a,r) = prod_i (a_i r_i + (1-a_i)(1-r_i))`, verified in Python first (see the early
`trace_identity.py` runs and the 4x4 example), and then written in Rust following that
structure.

## Differences from upstream

1. Finishes with `i.saturating_sub(2)` (upstream uses
   `for i in (...) .rev().step_by(2)`, which cannot underflow; a hand-written while loop
   with `i -= 2` panics in debug builds at `i == 1`);
2. operates on `field::F` directly (the skeleton phase used a `u64` toy modulus; that was
   replaced when `field.rs` landed at M1, and `encoding` now reuses this one table
   instead of carrying a second copy);
3. two tests added per public function: `eq_evals` against a per-bit brute force plus the
   partition of unity, and `eval` against the definition of the MLE.

## Conclusion and guard

The recursion is the standard one (it appears in any multilinear IOP implementation), so
there is no borrowing dispute; but since the structure was followed, it is recorded here.
Guard: `eq_known_values` and `eq_matches_brute_force` (then named `eq_evals_known_values` /
`eq_evals_matches_brute_force`) pin the semantics; a
reversed bit order (big-endian is the convention) fails `known_values` immediately.
