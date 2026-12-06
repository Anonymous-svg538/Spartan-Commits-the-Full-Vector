# What this crate deliberately does not test

Revised 2026-11-23: the vacuous test named below was replaced by `col_weights_is_the_matrix_factor_on_the_cube` (see `2026-11-23-the-parameter-that-is-a-table-not-a-point.md`), and `row_weights` was renamed `col_weights` (see `2026-11-23-name-the-direction-the-output-is-indexed-by.md`).

Date: 2026-11-21 (policy decided while reviewing the encoding tests)

A test costs maintenance and, worse, it can create the impression that something is guaranteed
when it is only sampled. Two things are therefore not tested on purpose, and the reason is
written down so a later reader does not "fix" them back in.

## The degree bound of `G`

`G` is degree 3 because it is a product of three multilinear factors -- `(Az)~`, `(Bz)~`,
`(eq~(tau, .))`. No choice of instance, witness or `tau` can raise that: a multilinear extension
is degree 1 in each variable, and multiplying three of them gives degree at most 3. Sampling
fourth finite differences at a handful of points cannot confirm a degree bound anyway (over
`F_7`, `x` and `x^7` agree everywhere while having different degrees), so the test would only
have been a change detector for the formula -- and the formula is already pinned, end to end, by

```
g_eval_matches_the_table_on_the_cube_and_the_definition_off_it
```

which compares the closed form against a from-the-definition double sum off the cube. If someone
rewrites `g_eval` to something of higher degree, that test fails. The degree itself stays in the
module documentation and in `protocol::G_DEGREE`, which is what the sum-check reads.

## Anything owned by the caller

`tests/encoding.rs` checks the two contract-level facts (Theorem 4.1's zero/non-zero dichotomy
and the table length the protocol consumes). Per-function properties stay in `mod tests` next to
the code, where they can reach private items. The split is deliberate: the integration test is a
usage example that cannot be satisfied by accident, the unit tests are the detailed ones.

## Known weak spot, resolved 2026-11-23

`r1cs::tests::row_weights_match_eval_on_the_cube` asserted
`sum_j w_j * eq~(a, j) = w_a` for one `a`. That identity holds for any vector `w`, so the test
passed even when `row_weights` was wrong -- it was a vacuous test. It was replaced by
`col_weights_is_the_matrix_factor_on_the_cube`, which compares every entry against `eval(r_x, e_j)`
-- two independent computations -- see `2026-11-23-the-parameter-that-is-a-table-not-a-point.md`.
This section stays as the record of what the weakness was.

## Which assertions stay

The rule above ("do not test what the construction makes impossible") is about tests, but it
also settles most precondition checks: a check whose inputs are compile-time constants is the
same clutter. What survives is a check that depends on runtime data the caller controls. Concretely, in
`sumcheck`:

| Check | Guards against | Kept? |
|---|---|---|
| `prove`/`verify`: `ell >= 1` | a caller passing `ell = 0` | **removed 2026-11-21**: `ell` is only ever `G_DEGREE` (3) or `M_DEGREE` (2), literals two files away, so the check could fire only after someone edited the crate -- and a one-sample message still panics inside `sum_over_bit`, which is the representation's real boundary |
| `prove`: `coins.len() == remaining_vars()` | a mis-wired caller: too few challenges stop the run early, too many are ignored, both silently | yes -- this one depends on runtime data, not on a constant |
| `verify`: `got > ell + 1` | a dishonest prover sending a message of higher degree; without it `at()` interpolates `len - 1` and the bound `ell * mu / \|F\|` no longer applies | never drop this |
| `verify`: `got < ell + 1` | wire-format strictness; a shorter message is a lower-degree polynomial, which is still within the bound | yes, and it also closes the "empty message returns 0" path |

What is deliberately *not* checked, and why:

- **The degree of the polynomial the input produces.** It is 3 by construction (three multilinear
  factors); no choice of matrices, witness or `tau` can raise it, and a sampled degree test cannot
  prove a bound anyway.
- **That `ell` matches the summand's factor count.** Building a `ProductSum` with four factors and
  passing `ell = 3` is the caller's mistake, not a protocol state we detect. Editing
  `protocol::g_summand` is caught elsewhere: injecting a fourth factor makes
  `sumcheck_one_ends_at_g_of_the_point` fail immediately (measured 2026-11-21), because the
  reduction value no longer equals `g_eval`.

The one gap no test closes: someone who adds a factor *and* raises `G_DEGREE` consistently. The
protocol then still works, but the reliability figure `(3 + 2) * log m` no longer describes it.
That is a change to the analysis, and only review catches it.
