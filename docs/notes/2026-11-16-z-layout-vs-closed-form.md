# Z layout vs the §5.1 closed form (settle before M3)

Revised 2026-11-23: settled the other way round. The crate commits to all of `Z` and drops the
closed form, instead of keeping the paper's `|w| = |io| + 1` layout — see "Decision (2026-11-23)"
at the end, which also records the two options and why this is the point where the implementation
starts to differ from the paper.

Type: latent inconsistency, found while cross-checking M1 against the paper. Not a bug yet —
nothing splits `z` today.

## What the paper says

Two statements that do not agree, unless you pick the layout deliberately:

1. Definition 2.1 / §5.1: `z = (io, 1, w)`, so the first `|io| + 1` entries are public.
2. §5.1 steps 13-14 (printed p. 20), with `WLOG |w| = |io| + 1`:

```
Z(ry) = (1 - ry[0]) * w~(ry[1..]) + ry[0] * (io, 1)~(ry[1..])
```

The left half of a multilinear polynomial's cube (the half whose most significant coordinate
is 0, i.e. the *first* `|Z|/2` entries) is the term multiplied by `(1 - ry[0])`. So the
formula puts `w` in the **first** half and `(io, 1)` in the **second**.

Our `Instance::z` builds `(io, 1, w)`, i.e. `(io, 1)` in the first half. The formula's halves
are therefore swapped relative to our storage.

## Why it matters

It cannot be caught by an internal-consistency test: if both sides use the same wrong half,
all tests still pass, and the protocol still "works" on a permuted `z`. It only breaks when
one side follows the paper verbatim and the other follows the storage.

## Decision (to apply at M3) -- superseded 2026-11-23, kept as the record of the finding

Keep `z = (io, 1, w)` — that is the layout every R1CS toolchain hands you, and `F_io` already
consumes it — and adapt the formula:

```
Z(ry) = (1 - ry[0]) * (io, 1)~(ry[1..]) + ry[0] * w~(ry[1..])
```

(equivalently: split on the most significant coordinate of `ry`, and note that with our layout
the `(io,1)` half is the one selected by `1 - ry[0]`).

## Guard -- superseded 2026-11-23; with option B there is no split to get wrong

Add at M3: `split_layout`, evaluating the closed form and comparing it against
`mle::eval(z, ry)` for several random `ry`. That test is layout-sensitive in both directions:
swapping the halves makes it fail.

Related, and a reason to distrust this passage of the text: the same page prints
`r_A * A(rx, ry) + r_B * C(rx, ry) + r_C * C(rx, ry)`, where the middle factor must be `B`
(the translation flags it as a typo). Treat the two `Z` halves as the second suspect here.

## Decision (2026-11-23): commit to all of `Z`

### The fork

The paper's steps 12-14 rest on `WLOG |w| = |io| + 1`, i.e. the public block `(io, 1)` fills the
first half of the cube and `w` the second. Only then does the top coordinate of `r_y` split `Z`
along the block boundary, which is what makes

```
Z(ry) = (1 - ry[0]) * (io,1)~(ry[1..]) + ry[0] * w~(ry[1..])
```

an identity. Two ways to build on that, and they differ in more than style.

### Does the paper's own evaluation satisfy that WLOG? No

Definition 2.1 (printed p. 8) asks only for `m >= |io| + 1`, a witness of length `m - |io| - 1`,
and `n = O(m)`. The half-and-half requirement appears exactly once, in the closed-form passage of
steps 12-14 (printed p. 20).

Section 9.1 (printed p. 32) then states: "In all Spartan experiments `|io| = 10`", with `m` from
`2^10` to `2^20` and `n/m` about 1. So `|w| = m - 11`, which is about `m` and not `m/2`: **the
paper's own benchmarks do not satisfy its WLOG.** Either the reported `m` is not the side of the
cube they commit over (the cube would be `2m`), or the implementation handles the general case in a
way the paper does not describe. The text does not say which; their released code would.

That cuts both ways, and it strengthens B:

- B is not a departure from what the paper *ran* -- their run already violates the assumption that
  passage introduces;
- it changes how a `2^20` comparison has to be stated. Ours will read: `m` = cube side = number of
  constraints, `|io| = 10`, `|w| = m - 11`, commitment over `Z` of length `m`. If their cube was
  `2m`, every number in their table corresponds to an instance twice as large as the constraint
  count suggests, and the two tables are not yet the same object.

### Option A -- keep the paper's layout

Pad `(io, 1)` to `m/2` entries with zeros, pad `w` to `m/2`, commit to `w` only, evaluate `Z(ry)`
by the closed form, and let the verifier recompute the public half from the statement.

What it buys: the commitment covers `m/2` elements rather than `m`, and the public input is pinned
by construction -- the verifier computes `(io,1)~(ry[1..])` itself, so no committed value can
disagree with it.

What it costs:
- the cube must satisfy `|w| <= m/2`. A real circuit has one witness entry per variable, so a
  witness of `2^20` needs `m = 2^21`: twice the paper's cube, hence roughly twice the proving
  time, and the `2^20` comparison would be measuring a pad we added, not an algorithmic difference;
- the R1CS column order becomes part of the interface: witness entries must live in the second
  half, which is a rule any hand-built instance has to follow;
- every fixture has to be rebuilt with an inflated public block (`m = 8` forces `|io| = 3`), so the
  tests would exercise a regime real circuits never have;
- the boundary case "split point is not a bit boundary" is forbidden rather than handled, which
  removes it from test coverage instead of covering it.

### Option B -- commit to `Z`

Commit to `(io, 1, w)` as one vector of `m` entries, have the prover open `Z~(ry)` directly, drop
the closed form and the layout assumption.

What it buys: no padding, no column-order rule, no second copy of the layout invariant, fixtures
stay realistic (`|io| = 1`, `|w| = 6`, `m = 8`), and `|w|` is bounded by `m - |io| - 1` rather than
`m/2`, so the `2^20` figure is not inflated by us.

What it costs: the commitment is `m` entries instead of `m/2`, which for a `sqrt(N)`-sized
commitment is a factor `sqrt 2` on commitment and opening, not 2; and one extra check (below).

### The check that B cannot skip

The closed form is not merely a size trick -- it is the only place where the verifier recomputes
public data. With it gone, nothing ties the committed vector's public part to the statement: a
prover could commit `Z' = (io', 1, w')` satisfying the constraints under some `io'` the verifier
never sees, and every check would still pass. Hashing `C` together with `io` does not help; that
binds the pair `(io, C)`, not the contents of `C`.

So B carries an obligation: prove that the committed vector's public prefix equals `(io, 1)`. One
`PC.Eval` suffices -- the verifier picks a weight vector `a` supported on the public positions,
knows `sum a_i (io,1)_i` itself, and checks the opening of `sum a_i Z_i`. A wrong prefix passes
with probability about `1/|F|`.

### Consequences

- `Spartan::verify` has one more check than the paper's box: the prefix opening at step 12-14.
  Step 17's product identity then uses the opened `Z~(ry)` in place of `v_Z`.
- A tamper test is mandatory: same proof, different `io`, must be rejected. That test is what makes
  B's replacement check load-bearing rather than decorative.
- The `2^20` report has to state the calibration: commitment over `m` rather than `m/2`, one extra
  evaluation proof, so a proof size about `sqrt 2` above the paper's shape and one more `O(sqrt m)`
  object -- and, per the section above, whether the paper's cube was `m` or `2m`. Without those
  sentences, "within 2x of the paper" would be comparing different objects.
- Superseded: the "Decision (to apply at M3)" section above (keep `z = (io,1,w)`, swap the halves
  in the closed form) and its `split_layout` guard. With B there is no split to get wrong.

### Why this is the fork worth recording

Everything up to here implements the paper's protocol without reinterpretation: same encoding,
same 18 steps, same two sum-checks. B is the first place where the implementation deliberately
diverges -- the protocol is still a SNARK for the same relation, but the statement binds through a
different mechanism (a prefix opening instead of a recomputed half). Later deviations should be
recorded the same way: what the paper does, what we do, what replaces the property that the paper
got for free.

## Naming, 2026-11-29

The letters of the fork were used the other way round in conversation on this date (with "A" standing
for committing all of `Z`), which contradicts the definitions above. Nothing about the decision changed:
this project commits `Z` -- Option B here -- and keeps the prefix check.

One claim made in that conversation has to be withdrawn: the paper's protocol box (printed p. 20) commits
only `w` and evaluates `Z~(r_y)` by the closed form, but that says nothing about what its benchmarks ran,
because §9.1's `|io| = 10` with `m` up to `2^20` gives `|w| = m - 11`, not `m/2`. The text does not resolve
which shape the implementation used; only their code would.
