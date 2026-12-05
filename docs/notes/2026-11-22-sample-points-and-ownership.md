# Sample points, who keeps the previous table, and one convention kept

Date: 2026-11-22

Three follow-ups that came out of reading the sum-check code line by line. They are separate from
the decisions of 2026-11-18 (`2026-11-18-round-messages-and-folding.md`), which cover why a
message carries values and why binding works on factors.

## The sample points are fixed at `0..ell`

A round message is sampled at `0, 1, ..., ell` -- field elements, not cube points. Only `0` and
`1` coincide with vertices; `2` and `3` exist so that `ell + 1` points pin a cubic.

Any `ell + 1` distinct field elements would work mathematically. `0..ell` was chosen because
`g(0) + g(1)` then sits in the first two entries, so the per-round check needs no interpolation.

The convention is implicit: nothing stores the points, and `RoundPoly::at` derives them from the
index (`F::from_u64(j)`). Because of that, `RoundPoly`'s own doc states it, together with the
failure mode: `prove` samples at `0..=ell`, `at` interpolates over the same set, and changing one
side alone changes which polynomial every message describes -- with no error until the final
comparison.

Vertices appear elsewhere, and mixing the two up is the easiest way to misread the module: the
sum ranges over `{0,1}^s` (`round_sum(0)` and `round_sum(1)` are the two halves), the tables are
indexed by cube points, and binding pairs entry `i` with entry `i + half`. The challenges `r_i`,
`r_x`, `r_y`, `tau` are random field elements, never vertices -- otherwise Schwartz-Zippel would
say nothing.

## Who keeps the previous table

`mle::bind` borrows its table (`&[F]`) and returns a new `Vec<F>`; the caller's data is never
modified. What happens to the old table is a separate decision, and the two callers make
different ones:

- the tests keep both, so a binding mistake shows up as a difference between two tables;
- `ProductSum::bind` assigns over the field (`*t = mle::bind(t, r)`), so the previous round's
  table is released as soon as the new one is in place.

The memory account at `m = 2^20` with 32 bytes per field element: one table is 32 MiB, and
sum-check #1 holds five of them (az, bz, cz, and `eq` once per group, so the `eq` table is
cloned) -- about 160 MiB. During the call one extra table exists transiently (+32 MiB). Keeping a
history of every round would hold `m + m/2 + ...` (about `2m`) entries per factor, roughly
320 MiB, all of it for tables no later round reads. An in-place version would save only the
transient copy, which is why the loss of a previous state that a debugger or a test can compare
was not worth it.

## Why the bit order stayed big-endian

The bit extraction in the test helper `coord` reads `(i >> (s - 1 - k)) & 1`, and the `s - 1 - k`
is the one offset that has to be computed backwards. A little-endian layout would simplify it to
`(i >> k) & 1`, and would make binding pair adjacent entries (`p[2i]`, `p[2i+1]`) instead of
entries `half` apart -- better for the cache. It was still rejected:

| | big-endian (kept) | little-endian |
|---|---|---|
| bit extraction | `s - 1 - k` | `k` |
| `eq_evals` doubling | appends the new variable as the low bit, so `r[0]` lands on the MSB | would have to be reversed |
| binding | pairs `i` with `i + half` | pairs `2i` with `2i + 1` |
| what switching costs | -- | eq_evals, vertex, coord, every expected value, notes, the differential test |

The awkward offset lives only in test helpers; production code never writes an index-to-vertex
map by hand. And a mismatch between the three conventions does not fail loudly: reversing the
bit order permutes the table, every entry is still a legal value, and only the final equality
notices. That asymmetry is what settled it.

## The off-node assertion message

`a_round_message_reproduces_the_polynomial_it_samples` compares `at()` with a cubic written in
coefficient form -- an independent oracle -- first at the four nodes, then at a point far from
them. The off-node comparison is the one that carries a message, because the nodes pass under
almost any implementation: only evaluation away from them distinguishes real interpolation from
returning stored values. The message used to read "interpolation must extend past the samples",
which suggested too few samples; it now reads "at() must reproduce the polynomial away from its
nodes, not just return the stored values".

Correction, 2026-12-04: the convention changed. A round message now carries `g(0), g(2), ..., g(ell)` --
`ell` values, with `g(1)` left out, because the claim the round starts from determines it (`g(0) + g(1) = e`)
and the verifier derives it. The reasoning below about which sample is "owned" by the prover and which by the
verifier still holds; only the set of points on the wire changed. See
`docs/notes/2026-12-04-the-value-the-verifier-can-compute.md`.
