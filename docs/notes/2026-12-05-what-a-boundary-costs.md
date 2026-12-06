# The two padding asymmetries

Dates: written on 2026-12-04 as four configurations of this crate alone, then rewritten on 2026-12-05 --
each circuit is now measured in both implementations, and the two experiments became a before/after pair
per padding site. The numbers below are from the 2026-12-05 run. Notation aligned with the paper's
(Definition 2.2 and Section 5.1) on 2026-12-06: `Z = (io, 1, w)`, `m = |Z| = 2^s`, and the WLOG
`|w| = |io| + 1` with `|w|` a power of two.

The two implementations pad different things, so their boundaries sit in different places:

- **this crate** pads the public block: `(io, 1)` is rounded up to `2^l = next_pow2(|io| + 1)` and
  `m = next_pow2(2^l + |w|)` follows. A witness does not have to be a power of two long.
- **upstream** pads the witness: `R1CSShape::new` asserts `num_vars` is a power of two, then `z` pads the
  `(1, io)` half with zeros up to `|w|`, so `|Z| = 2 * next_pow2(|w|)`. That is the paper's closed-form
  layout (`docs/divergences.md` entry 1): commit `w~`, the multilinear extension of the witness, and let
  the verifier rebuild `Z(r_y) = (1 - r_y[0]) * w~(r_y[1..]) + r_y[0] * (io,1)~(r_y[1..])`.

Under the paper's Section 5.1 WLOG (`|w| = |io| + 1`, `|w|` a power of two) there is nothing to pad and
both layouts commit `|Z| = 2|w|`; the two experiments below break the WLOG one entry at a time.

Two experiments, each a before/after pair, each circuit measured in both implementations. Median of three for
this crate, one run for upstream, release, `2^18`:

```text
cargo test --manifest-path difftest/Cargo.toml --release --test boundary -- --ignored --nocapture
```

## 1. The public block crosses its boundary

`|w| = 2^18 - 4` fixed, one more public entry at a time. `2^l` jumps 4 -> 8 at `|io| = 4`, and `2^l + |w|` crosses
`2^18` with it. The two `|Z|` columns are the same kind of number -- each side's total committed length (this
crate's is its cube `m`) -- and agree only where the layouts agree.

| |io| | `\|(io,1)\|` | this crate `2^l` | `\|Z\|` | prover | upstream `2^t` | `\|Z\|` | prover |
|---|---|---|---|---|---|---|---|---|
| 2 | 3 | 4 | 2^18 | 1,001 ms | 2^18 | 2^19 | 904 ms |
| 3 | 4 | 4 | 2^18 | 1,002 ms | 2^18 | 2^19 | 884 ms |
| **4** | **5** | **8** | **2^19** | **2,041 ms** | 2^18 | 2^19 | **888 ms** |

One public entry doubles this crate's cube (2.04x prover, proof 21,844 -> 22,268 B) and **upstream does not
move at all**: it only ever looks at `|w|`, and `|io| < |w|` is its only constraint on the public side.

## 2. The witness crosses its boundary

`|io| = 1` fixed, one more private variable at a time. This crate doubles at `|w| = 2^18 - 1` because the block
already spent two slots; upstream, which has already rounded `|w|` up to `2^18`, doubles one entry later.

| |w| | this crate `2^l` | `\|Z\|` | prover | upstream `2^t` | `\|Z\|` | prover |
|---|---|---|---|---|---|---|---|
| 2^18 - 2 | 2 | 2^18 | 1,003 ms | 2^18 | 2^19 | 880 ms |
| **2^18 - 1** | 2 | **2^19** | **2,039 ms** | 2^18 | 2^19 | 876 ms |
| 2^18 | 2 | 2^19 | 2,044 ms | 2^18 | 2^19 | 886 ms |
| **2^18 + 1** | 2 | 2^19 | 2,045 ms | **2^19** | **2^20** | **1,597 ms** |

Read down the columns: **this crate doubles at `-1`, upstream at `+1`.** The offset is exactly the public
block's two slots (`io` plus the constant). Neither layout escapes the boundary; they disagree about which
circuit sits on it.

## What the two together say

1. Each layout charges a factor of two for the single circuit that fills it, and the two circuits are one
   entry apart. A caller who can choose `|io|` and `|w|` can dodge both, but only by knowing which layout it is
   for -- `Shape::for_circuit` exists so that at least one side of that is visible before the memory is spent.
2. Where the cubes are equal (`|w| = 2^18 - 1`, both `2^19`), this crate's prover is **2.3x** slower and its
   proof is 27% smaller (22,268 against 30,528 B). The commitment covers `m` entries instead of `m/2` (the
   paper commits only `w~` and rebuilds `Z(r_y)` from it and the public `(io,1)`) and the public-block check
   needs a second evaluation -- `docs/divergences.md` entry 1's price.
3. Where this crate's cube is half (`|w| = 2^18 - 2`, `2^18` against `2^19`), the prover is +14% (1,003 against
   880 ms) and the proof is 28% smaller. That is the case the layout is for.

The fixtures differ -- this crate's `z[r] * 1 = z[r]` against upstream's synthetic generator -- so these
compare implementations at a scale, not one circuit; sparse mat-vec cost depends on non-zeros per row.
