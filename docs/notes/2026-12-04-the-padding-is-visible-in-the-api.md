# The padding cost is now a function, not a footnote

`docs/divergences.md` entry 1 records that this crate commits `Z = (io, 1, w)` instead of `w`, which is why the
cube is `m` rather than the paper's `2|w|`. What that entry said only in prose is that the saving is conditional:
`m` must be a power of two, so the cube is `next_pow2(|w| + |io| + 1)`. A circuit whose witness already fills a
power of two gets no saving at all -- it doubles exactly as the paper's layout does.

That asymmetry was worth making executable rather than leaving in a table, so `Shape::cube_for(num_io, w_len)` now
answers it:

```rust
// Ten public entries plus 2^20 - 11 witness entries exactly fill a 2^20 cube.
assert_eq!(Shape::cube_for(10, (1 << 20) - 11), 1 << 20);
// One more witness entry does not fit: the next legal cube is twice the size.
assert_eq!(Shape::cube_for(10, (1 << 20) - 10), 1 << 21);
```

`Instance::z`'s message points at it too, since that is where a caller discovers the witness no longer fills the
cube.

## What the two layouts actually cost

| circuit | this crate's cube | paper's cube (`|Z| = 2|w|`) |
|---|---|---|
| `|w| = 2^20`, `|io| = 10` | `2^21` | `2^21` |
| `|w| = 2^20 - 11`, `|io| = 10` | `2^20` | `2^21` |

Both layouts pad; they pad different things. The paper pads the public half up to `|w|`; this crate pads `(io, 1)` up
to a power of two and lets the caller keep the rest. So the honest statement is not "half the cube" but "no forced
doubling when the sizes leave a little room, and exactly the paper's doubling when they do not".

## A related asymmetry in the recorded comparison

The same-machine table in `docs/acceptance.md` compares two systems at one nominal scale, and the cubes differ: the
chain fixture puts a witness of `m - 2` into a cube of `m`, while upstream's `produce_synthetic_r1cs(m, m, 10)`
builds `z` of length `2m` (`r1csproof.rs:176`). At `m = 2^20` the reference is working over `2^21` entries against
this crate's `2^20`, so per cube entry the reference is the faster implementation and our 1.2x understates the gap.
That is now written under the table, because a reader who finds it themselves would be right to distrust the rest of
the numbers.

## Correction, the same day: there are two pads, not one

`Shape::cube_for(num_io, w_len)` answered the wrong question. The layout has two power-of-two constraints and they
are ordered, not independent:

1. the public block is `(io, 1)`, so `num_io + 1` must be a power of two -- 10 public entries make a block of 11,
   which is padded to 15;
2. the cube is `next_pow2(num_io + 1 + w_len)` with `num_io` already padded.

So a caller holding 10 public entries and `2^20 - 11` witness entries would ask `cube_for(10, …)` and get `2^20` --
a shape `Instance::new` rejects, because the block would be 11 entries. The correct answer is `2^21`: 11 + (2^20 -
11) fills `2^20` exactly, but the aligned layout spends 16 entries on the block and the total becomes `2^20 + 5`.

It is now `Shape::for_circuit(num_io, w_len, num_nonzeros) -> Shape`, which cannot be asked for one half of the
answer, and which `chain_instance`, `examples/cubic.rs` and `tests/public_block.rs` now all call -- the layout is
derived in one place instead of being written by hand in each of them.
doctests in `src/r1cs.rs` carry the pairs: `(1, 2^20 - 2) -> (1, 2^20)`, `(10, 2^20 - 16) -> (15, 2^20)`,
`(10, 2^20 - 15) -> (15, 2^21)`, and `(10, 2^20 - 11) -> (15, 2^21)` for the case where the public pad alone is what
doubles the cube.

The lesson is the one this note started from, one level down: the padding was visible in the API, and the API still
hid half of it behind a function whose arguments looked like the circuit's own counts. The example that looked
harmless -- `cube_for(10, …)` -- was the one that produces a shape nobody can build.

### And the padded path now runs end to end

Nothing in the crate exercised a block that actually needed padding: `chain_instance` and every other fixture
use one public entry, so `(io, 1)` was always two entries and `public_block_at` only ever summed two terms.
`tests/public_block.rs` builds a circuit with ten declared public entries -- block of eleven, padded to fifteen,
`m = 32` -- proves it, verifies it, and then checks that the same proof does **not** verify against (a) a
different value in one of the five padding slots, or (b) a different declared entry. The first of those is the
one that matters: it is a slot the circuit says nothing about, and the statement says it must be zero.
