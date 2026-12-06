# The boundary table speaks the paper's notation

Dates: written on 2026-12-06, recording the notation rework of `difftest/tests/boundary.rs` the same day.
The numbers below are the 2026-12-05 run and did not move; the row layout and the legend are what the test
prints since then.

The table used to print implementation shorthands. `k` stood for the number of public entries and `v` for
the number of private variables: `k` collides with this crate's `k = log2(|io| + 1)`
(`Shape::public_block_bits`) and `v` has no source at all. `ours io=3` printed the *padded*
`num_io = 2^l - 1` under the unpadded name, and `upstream |w|=262144` hid its padding behind the unpadded
name the same way. A reader could not tell a circuit count from a padding result, so every column now has
a name a paper-only reader can resolve:

- the circuit's own counts come first, shared by both sides because the two implementations run the same
  circuit: `|(io,1)|` -- the public block's length, the paper's block tuple from `Z = (io, 1, w)` -- and
  `|w|`. Writing `io+1` would read as a vector plus a scalar; `|(io,1)|` is the length of the block;
- each padding prints under the layout's action, not the padded thing's old name: ours `2^l` (the public
  block rounded to a power of two), upstream `2^t` with `t = ceil(log2 |w|)` (the witness rounded to a
  power of two). `n` was upstream's API parameter (`produce_synthetic_r1cs`'s `num_vars`), not paper
  notation; `2^t` parallels `2^l` and makes the doubling visible;
- both totals print under one symbol, `|Z|`: this crate's `m` *is* `|Z|` -- the commitment covers all of
  `Z = (io, 1, w)`, exactly `m` entries -- and upstream's is `2 * 2^t`. The two columns agree exactly
  where the two layouts agree (the `|io| = 4` row and the `|w| = 2^18 - 1`, `2^18` rows) and differ
  everywhere else, which is the experiment.

The legend now leads with the paper's own frame instead of a home-made one. Definition 2.2 and Section 4
give `Z = (io, 1, w)`, `m = |Z| = 2^s`; Section 5.1's WLOG is `|w| = |io| + 1` with `|w|` a power of
two, under which neither layout pads anything and both commit `|Z| = 2|w|`. The experiments break the
WLOG one entry at a time, and the row that jumps is the layout that pays. "Agree only where the layouts
agree" was replaced by that, because the WLOG is the paper's own dividing line between the two layouts.

Grounding the closed form against the printed page caught one transcription error in
`docs/divergences.md`. Its entry 1 quoted `Z(ry) = (1 - ry[0]) * (io,1)~(ry[1..]) + ry[0] * w~(ry[1..])`,
but the page numbered 19 prints `(1 - ry[0]) * w~(ry[1..]) + ry[0] * (io,1)~(ry[1..])` -- the terms the
other way round. The printed form is itself at odds with Definition 2.2's `z = (io, 1, w)` ordering,
which would give the mirror image; upstream follows the printed form by laying its `z` out as
`(vars, 1, inputs)` (`r1csproof.rs`, the `eval_Z` comment line). Both the test's module header and the
divergences row now quote the printed form and carry that parenthetical, so the discrepancy is recorded
rather than silently unified.

One row, debug smoke at `2^10`, to show the layout:

```text
|io|=4       |(io,1)|=5   |w|=1020       ours 2^l=8  |Z|=2048  ...   upstream 2^t=1024  |Z|=2048  ...
```

`|(io,1)| = 5` rounds to `2^l = 8`, ours doubles to `|Z| = 2048` and upstream does not move -- the public
block crossing its boundary, now readable without any implementation vocabulary.
