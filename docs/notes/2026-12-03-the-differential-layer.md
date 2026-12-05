# Layer 3, and what upstream's API refuses to let you compare

`difftest/tests/diff.rs` carried the layer-3 spec as three `#[ignore]` stubs with `unimplemented!()` since the crate
was created. This is the implementation.

## What was reachable

The pinned upstream (`d62b961`) builds on stable 1.98.0 -- the fetch works, `spartan v0.9.0` compiles -- and exposes
exactly: `Assignment::new`, `Instance::new`, `Instance::is_sat`, `Instance::produce_synthetic_r1cs`, `SNARKGens` /
`SNARK::{encode, prove, verify}`, `NIZKGens` / `NIZK::{prove, verify}`. Nothing that returns `z`, the matrices, or
`A(rx, .)`.

So of the three items the plan asked for:

1. **verdict agreement** -- done. The same circuit (`w0 * io = w1`) in both layouts; satisfiable: both accept;
   unsatisfiable: upstream's `is_sat` says false and this crate's `prove` refuses with `InstanceUnsatisfied`, which
   is stronger than "the verifier rejects" -- the prover checks `sum G = 0` before writing a message.
2. **term-by-term data comparison** -- impossible at this revision, for the reason above. Recorded as a limitation of
   the layer, not as pending work: closing it needs an accessor upstream does not have.
3. **proof length at one scale** -- done at `2^16`, on analogous rather than identical instances (upstream's
   synthetic generator against the chain fixture): 14,084 B against 20,896 B, ratio 0.67.

## The layout mapping, which is the part that goes wrong

This crate: `Z = (io, 1, w)`, witness column `j` at `j + 2`.
Upstream: `z = (vars, 1, inputs)`, variable `j` at column `j`, input `i` at `num_vars + 1 + i`.

The sizes were chosen so both layouts are eight columns wide: `m = 8`, `|io| = 1`, `|w| = 6` here; `num_vars = 6`,
`num_inputs = 1`, `num_cons = 8` upstream, whose internal padding then lands on 8 as well. The test builds the two
triplet lists separately and says why, rather than sharing one and hoping.

## Things it needed that the main crate does not have

`difftest` gained `merlin` and `bincode` (upstream's `NIZK::prove` takes a merlin transcript, and the proof derives
`Serialize`, which is how its length is measured), plus `features = ["test-helpers"]` on the `spartan_v1` dependency
so the fixtures are visible. None of that touches the main crate's dependency policy: it is how you *call* upstream,
not how anything is implemented.

## Files touched

| File | Change |
|---|---|
| `difftest/tests/diff.rs` | 3 tests replacing the stubs: verdict agreement, row equations + upstream verdict, proof size at `2^16` |
| `difftest/Cargo.toml` | `test-helpers` feature, `merlin = "3"`, `bincode = "1"` |
| `docs/acceptance.md` | layer 3 rewritten as a per-item table, with the measured numbers and the mapping |
| `README.md` | acceptance table: layer 3 is no longer "not implemented" |

## The data-level item, and why the battery is not a fudge

Asked whether upstream could simply be downloaded and called: it already is. Cargo keeps the pinned checkout at
`~/.cargo/git/checkouts/spartan-01fe02a2a79f7ca6/d62b961` (612 KB) and it compiles on stable 1.98.0. The blocker is
not access to the code but to the values: `Instance.inst` is private and `R1CSShape` is not re-exported, so
`R1CSShape::multiply_vec` and `::evaluate` -- both `pub fn` -- cannot be named from outside.

Two ways round it, and the cheaper one was taken first:

| option | what it gives | cost |
|---|---|---|
| vendor the revision, add a visibility-only patch (`pub use r1cs::R1CSShape`, `Instance::shape()`), `[patch]` the dependency | literal term-by-term equality of `Az/Bz/Cz` and `evaluate(rx, ry)` | +0.6 MB of foreign source in the repo, and the reference becomes "upstream plus our patch", which has to be shown and justified in every review that reads the number |
| keep upstream untouched, compare verdicts on many assignments | catches the failure modes the term-by-term comparison exists for: a transposed or shifted column map, a lost accumulation, the constant column read as data | none, and no doubt about what is being compared |

The battery: a three-row circuit

```
row 0:  w0 * io     = w1
row 1:  w2 * w3     = w4
row 2:  (w0 + w2)*1 = w5
```

over 24 parameter sets, each judged satisfiable and then six more times with one entry perturbed -- 168 pairs, both
sides agreeing on every one. Row 2 is the discriminating part: it accumulates two entries of `A` and multiplies by
the constant column, so a mistake in either shows up as a verdict disagreement instead of hiding inside a single-entry
row.

Red check, run before trusting it: swapping the `io` and constant columns in this crate's triplet list makes the
battery fail on its first case (`disagreement at io=2 w0=3 w2=5 w3=7 broken=None`). Restored, it passes. A test that
cannot be made to fail is not evidence, and this one can.

What the battery still does not cover: `A(rx, .)` and `evaluate(rx, ry)`. Those need the vendored-patch route, which
remains open as a deliberate decision rather than an oversight.

## Does the layer compare time? It should not, but the timing question was real

Differential testing asks whether two implementations agree on the same input; runtime is not part of agreement, and
putting a stopwatch in the test would blur correctness with performance. It belongs in layer 4.

But the question exposed a hole there. Layer 4's ratios are against the paper's published figures, measured on a 15 W
i7-1065G7 -- a cross-machine comparison that understates this crate's gap, since the machine here is faster. Upstream
builds here, so both can be timed on one machine, same toolchain, same scale (`same_machine_timing_at_2_20`,
`#[ignore]`, about 40 s):

| at 2^20 | this crate | upstream | ratio |
|---|---|---|---|
| prover | 24,399 ms | 3,262 ms | 7.5x |
| verifier | 955 ms | 329 ms | 2.9x |
| proof | 40,100 B | 48,352 B | 0.83x |

The honest prover gap is **7.5x**, not the 5.19x the paper baseline gave: the cross-machine number understated it by
about 1.4x. Previous notes inferred "closer to 10x on the paper's hardware"; the measured figure replaces the
inference, and `docs/acceptance.md` layer 4 and `docs/divergences.md` entry 3 now carry it.

Two caveats the printout states rather than hides: the instances differ (this crate's chain fixture against upstream's
synthetic generator, because upstream cannot be handed a matrix), and no assertion is placed on the times -- a bound
would be either trivial or flaky on a busy machine.

