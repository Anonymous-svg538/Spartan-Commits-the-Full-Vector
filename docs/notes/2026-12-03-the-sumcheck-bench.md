# The sum-check bench, written for real

`benches/sumcheck.rs` was a nine-line stub that printed "not written yet", and nothing in the repository referred to
it -- not the plan, not `docs/`, not the README. `cargo bench` ran it anyway, because `Cargo.toml` registers it. A
stub that answers no question is worse than no bench.

## What it measures now

Per size `k = 10 ... 18`: one round of the degree-3 shape, the whole invocation for `G`, the whole invocation for
`M`, and nanoseconds per cube entry. Two shapes, matching §5.1:

| invocation | factors | `(deg + 1) / 2 + 1` passes | product |
|---|---|---|---|
| `G`: `(Az)~(Bz)~eq~(tau,.) - (Cz)~eq~(tau,.)` | 5 (3 plus, 2 minus) | 3.0 | 15.0 |
| `M`: `w~ * Z~` | 2 (both plus) | 2.5 | 5.0 |

```
    k      cube    one round   invocation G   invocation M   ns/entry G
   10      1024       2.22ms         4.51ms         1.43ms       4404.6
   14     16384      36.46ms        77.32ms        22.65ms       4719.5
   18    262144     570.80ms          1.16s       383.42ms       4437.0
```

The last column is flat, which is the point: an invocation is **linear** in the cube, not `m log m`, because each
round halves the table. The G/M gap is 3.0x and comes from `factors * ((deg + 1) / 2 + 1)` -- the first draft of the
closing line said "the gap is the degree", which the measured 3.1x contradicts: two factors against five is most of
it.

The round message itself is `deg + 1` field elements at every size; what costs anything is producing each sample,
which is a sum over half the remaining cube.

## Two things worth remembering

The first draft of the doc claimed the bench would contrast "O(cube size) evaluation per round" with "O(ell) message
construction". There is no such contrast: the message *is* `deg + 1` elements, and the cost is entirely in the
`round_sum` calls that fill them. The rewritten doc says that instead of repeating the stub's promise.

Absolute numbers drift between sessions -- the same loop measured 3.0 then 4.4 ns per entry, with the loop itself
unedited. Shape and ratio hold (flat, 3x); the level does not, and `docs/acceptance.md` already requires an
environment line before any timing is quoted. The bench says so in its own header.

## Files touched

| File | Change |
|---|---|
| `benches/sumcheck.rs` | nine-line stub replaced: two shapes, per-round and whole-invocation timings, corrected model |

## Why the table entries were `((7i + 13c) mod 1009)`, and why that was wrong to write down

Asked what 1009 had to do with our field: nothing. `F::from_u64` reduces modulo the scalar field's order, so any
`u64` is a legal entry, and a small prime was chosen only so the constants read easily. Using the field order would
be *worse*, since a constant near the modulus reduces to `x - modulus` and stops being a number anyone can check by
eye.

But the comment said the tables were "filled with distinct values so nothing folds together", and that was false:
`7i mod 1009` repeats every 1009 entries, so at `2^18` each value appeared about 259 times.

Before changing it, the assumption underneath the whole bench was measured -- does the magnitude of an entry affect
the timing? One `round_sum` over `2^16` entries, four fillings:

```
small: (7i + 13c) mod 1009     133.7 ns/entry
all ones                       133.1
one limb: (7i + c) | 1         133.2
near modulus: -1 - i           133.1
full width: splitmix-ish       132.8
```

Under one percent across the lot, so ristretto255's scalar arithmetic is constant-time and data-independent here,
and the fill choice cannot bias the numbers. The tables now mix the index and the factor with splitmix constants, so
every entry really is distinct, and the comment says the values are arbitrary *and* why that was checked rather than
assumed.

## What the bench does not measure, and why the fixture looks the way it does

Two notes added to the file after the numbers were in.

**The boundary.** The measurement starts from tables that already exist. In the real prover those tables --
`(Az)~, (Bz)~, (Cz)~, eq~(tau, .)` -- are built by `encoding` from the R1CS instance, an `O(n)` sparse
matrix-vector cost that is nowhere in this bench. So the table is "the cost of the sum-check given its factors",
not "sum-check's share of the end-to-end prover"; reading it the second way would quietly drop the part that
scales with the non-zeros.

**The mixer.** The fixture multiplies by splitmix constants and XOR-shifts, and the question "why does a table
fixture need bit tricks" is fair. It does not: the requirements are two -- legal field elements, and no repeats or
obvious pattern. The second one guards two things: a repeated value invites the reading that an accidental
cancellation is hiding a loop bug, and a smooth ramp like `F::from_u64(i)` would give an optimistically small
timing if the field arithmetic were ever swapped for a variable-time implementation. `rand::StdRng` seeded per
factor would satisfy both as well; the constants were chosen because they need no RNG and no seed choice in a
fixture. Nothing in the timing depends on either decision -- that was measured, see above.

## Both shapes get a round, since both get an invocation

The first version reported one round of the degree-3 shape and whole invocations of both. Asymmetric for no
reason: with two shapes in the table, a single round for one of them invites the question "what about the other".
Both are measured now.

```
    k      cube      round G      round M   invocation G   invocation M   ns/entry G
   18    262144     397.83ms     124.52ms       807.59ms       263.83ms       3080.7
```

Two checks the extra column makes possible, neither of which needed a separate experiment: `round G / round M`
is 3.19, the same ratio as the invocations, because a single round carries the same
`factors * ((deg + 1) / 2 + 1)`; and one round is about half of its invocation (49% here), because every later
round halves the table -- a geometric series, which is also why the whole thing is linear rather than
`m log m`.

## `ns/Z` for both shapes

The last column was `ns/entry G`: whole-invocation nanoseconds divided by `m`, the normalization that makes
linearity visible. Only one shape had it, although both had invocation times -- the same asymmetry as the round
column, and the same fix. Both are there now, and the name follows `benches/snark.rs`, which reports `bytes/Z`: the
denominator is `|Z| = m`, and `entry` was doing the work of `Z` without saying so.

The table as it stands at the end of the day:

```
    k      cube      round G      round M   invocation G   invocation M     ns/Z G     ns/Z M
   18    262144     404.34ms     125.54ms       823.07ms       258.61ms     3139.8      986.5
```

Both normalization columns are flat to within a few percent across `2^10 ... 2^18` (3,064-3,140 and 981-1,014), and
their ratio is the same 3x as the invocations. Flat per-entry cost plus a fixed ratio is the whole claim of this
bench: the invocation is linear in the cube, and the shape difference is the factor count times the degree, not the
size.

## A hypothesis that the measurement killed

I expected the sum-check loop to be leaving 5-10x on the table: `round_sum`'s inner body does
`t[i0] + alpha * (t[i1] - t[i0])` through `&[Vec<F>]`, with bounds checks and pointer chasing, and the
per-element cost implied by the bench (about 100 ns per multiply-add) looked far above what a Montgomery
multiplication should cost.

Measured directly:

```
mul + add                      62.10 ns/entry
sub + mul + add (1 factor)     85.87 ns/entry
5-factor product, 1 sample    653.63 ns/entry(pair)

=> one sample over the cube    326.8 ns/entry
=> invocation (2 x 4 samples)  2,615 ns/Z predicted, against the bench's 3,100 -- ratio 1.2x
```

So the loop runs within 20 percent of the cost of the arithmetic it performs. The surprise is the
arithmetic: 62 ns for one scalar multiply-and-add is about 300 cycles, far above a textbook four-limb
Montgomery step. That is dalek's scalar backend, not this crate's loop, and it is not something the bench
can fix.

Consequence for what to say publicly: the sum-check cannot be the place a big speedup comes from -- it is
about 4.3 s of a 23.4 s prover (3.29 s for `G`, 1.03 s for `M`, scaling the measured law to `2^20`). The
other ~19 s is the commitment layer and the two evaluation arguments. So the README now says where the time
goes instead of implying everything is uniformly slow, and the bench's own header gives the same scaling so
nobody reads its numbers as a share of the end-to-end cost.

## The model was off by a factor of two

The closing line of the bench printed `factors * ((deg + 1) / 2 + 1)` = 15.0 against 5.0, and said the G/M gap
was 3.0x. The `/2` came from reading `round_sum` as "a sum over half the cube". It iterates over half the *pairs*,
but each iteration reads `t[i]` and `t[i + half]` -- both halves -- so one sample is a full traversal of every
factor's table, not half of one. Per round: `deg + 1` samples plus one `bind`, i.e. `deg + 2` traversals per
factor. G is 25, M is 8, ratio 3.12.

The measurement decides between the two, because both models can be checked against the independent
`mul + add` probe:

| model | traversals in round one | whole invocation | implied cost per traversal at 3,140 ns/Z | bare `mul + add` |
|---|---|---|---|---|
| `(deg+1)/2 + 1` -> 15 | 15 | ~30 | 105 ns | 62 ns -- off by 70% |
| `deg + 2` -> 25 | 25 | ~50 | 63 ns | 62 ns -- agrees |

And the ratios: measured `round G / round M` is 3.19 and `ns/Z G / ns/Z M` is 3.18; the corrected model says 3.12,
the old one said 3.00. The plan's §0 entry carried the same wrong formula and has been corrected; the README's
4.3 s figure never depended on it, since that came from `ns/Z` directly.

## Three levels, which the model line invites you to confuse

`factors * (deg + 2)` is one **round**, not one `round_sum` call. The three levels, and what each predicts with a
62 ns traversal-entry:

| level | traversals per factor | G (5 factors, deg 3) | predicted | measured |
|---|---|---|---|---|
| one `round_sum` (one sample) | 1 | 5 | 81.3 ms | (round G - bind) / 4 = 81.9 ms |
| one round (`deg+1` samples + bind) | `deg + 2` | 25 | 406.3 ms | 404 ms |
| whole invocation (~2x one round) | ~`2(deg + 2)` | ~50 | 812.6 ms | 823 ms |

For `M`: one round is 8 traversals, predicted 130.0 ms against 125 ms measured -- the 4 percent gap is the same
kind of drift the header warns about.

The distinction matters for reading the table: the `round G` column is the middle row, `ns/Z` is the bottom row, and
a single `round_sum` is not printed at all. Started as a reply to "is `factors * (deg + 2)` the cost of one
`round_sum`?" -- it is not, and the model line now says `round_sum` is `factors` traversals so the question answers
itself next time.

## `deg + 3`, a leftover from the model that was wrong

The module header said "an invocation over `k` variables costs about `deg + 3` times `2^k`". That coefficient
belongs to the old per-round count: `2 * ((deg + 1) / 2 + 1) = deg + 3`. Once the round became `factors * (deg + 2)`,
the invocation is `2 * factors * (deg + 2)` traversals of `2^k` entries -- for `G` that is 10 per factor, not 6.

The measurement picks the same winner it did for the round constant:

```
old, 6 traversals per factor   ->  488 ms
new, 10 traversals per factor  ->  813 ms      (measured: 823 ms)
```

Fixed in the header. It is the second arithmetic slip in the same paragraph, which is worth noting for what it
says about prose-carried formulas: the model line is computed and printed, so a wrong model there shows up in the
output; the prose was not, so it kept the old constant after the code moved on. Anything that must stay true should
either be computed or be checked against a measurement, not restated in a comment.

## Where the leading two comes from

The rounds visit `2^k, 2^(k-1), ..., 2` entries, a geometric series summing to `2^(k+1) - 2`, which is `2 * 2^k` to
within two entries. So the two is not a fudge: the first round is 50.0% of the invocation's traversal count from
`k = 14` up (50.05% at `k = 10`), and the table shows it -- round `G` at `2^18` is 404 ms of an 823 ms invocation.

That also means the whole thing is linear in `m` with the coefficient `2 * factors * (deg + 2)`: 50 traversal-entry
units for `G`, 16 for `M`. The header now carries the exact sum instead of saying "the geometric series" and leaving
the reader to reconstruct it.

