# The numbers, measured: size passes, time does not

Batch 4's measurement half. Two files, both plain programs: `tests/numbers.rs` (one ignored test that proves at
`2^20` and asserts what holds) and `benches/snark.rs` (`cargo bench --bench snark`, a scaling table).

Dates: written 2026-12-02; the file's mtime (2026-12-03 07:00) marks a later touch that did not move any
section, so the sections below say 2026-12-02.

## What came out

```
cargo test --release --test numbers -- --ignored --nocapture
  instance: m = 2^20, |io| = 1
  proof:    40100 B (paper 49152 B, 0.82x, limit 98304 B)
  prover:   median 23360 ms [23328, 23586] over 5 runs (paper 4500 ms, 5.19x, limit 9000 ms)
  verifier: median 934 ms [927, 1050] (paper 366 ms, 2.55x; no threshold)

cargo bench --bench snark
      m    layout       prover     verifier  proof bytes      bytes/Z
  16384   128x128     377.04ms      29.92ms         9268         0.57
  65536   256x256        1.47s      80.51ms        14084         0.21
 262144   512x512        5.81s     260.14ms        22996         0.09
1048576 1024x1024       23.16s     923.88ms        40100         0.04
```

Proof size passes with room: 0.82x the paper, and the growth is `O(sqrt m)` as the layout predicts (0.57 -> 0.04
bytes per entry of `Z` as the commitment gets amortized).

Prover time does not: 5.19x the paper against a 2x tolerance. The cause is one line, `group::msm` doing one
constant-time scalar multiplication per point, and the trade it protects is real -- a bucket-method MSM is
variable-time and its access pattern follows the scalars, which here are witness coefficients. So it is
`docs/divergences.md` entry 3, not an oversight.

Verifier time, 933 ms against the paper's 366 ms, has a different cause and it is worth naming: this crate
materializes an `eq` table of `2^20` field elements for each point, while a sparse evaluation would touch only the
non-zeros. Plan §7 asks only for `O(n)` here (the NIZK tier claims nothing better), so nothing fails; the ratio is
recorded so the next reader does not assume the gap is the MSM too.

## Why the time is printed and not asserted

An assertion against 9 s would make `tests/numbers.rs` a permanently red test, and a loose ceiling (say 60 s) would
be a number with no meaning. The test asserts the two things that are facts -- the size limit and `byte_len ==
to_bytes().len()` -- and prints the ratio, so the gap stays visible in the output without turning the gate into
noise. Flipping that to an assertion is what the MSM decision would buy.

## Still open

- the MSM decision itself (plan §9.3 item 9): keep the constant-time loop and the 5x, or take the variable-time
  bucket method and record the lost side-channel property;
- plan §7's layer 3, the differential test: `difftest/` has a `Cargo.toml` and no source;
- the red-team report, `audits/self-2026-xx.md`.

## Files touched

| File | Change |
|---|---|
| `tests/numbers.rs` | 92 lines: one ignored measurement test, size asserted, time printed |
| `benches/snark.rs` | 57 lines: `2^14` through `2^20`, prover / verifier / proof bytes / bytes per `Z` entry |
| `docs/divergences.md` | entry 3, the naive constant-time MSM |

## Column names, corrected (2026-12-02)

The table's last two headers were `proof B` and `B/entry`. In this crate `B` is the second R1CS matrix, so a header
using `B` for bytes collides with the vocabulary of the thing being proved, and `entry` did not say which entries --
rows? `Z`? Now `proof bytes` and `bytes/Z`.

The comment above the table names only the denominator (`|Z| = m`). The collision is recorded here rather than
there: a comment in the code would explain why a name that no longer appears was rejected, and the reason to keep the
current name is the denominator, not the rejected alternative.

The widths moved twice for the same reason: they are minimums, and a cell wider than its column shifts everything to
its right. `m` at `2^20` needs 7, and `proof bytes` needs 12.

## Five runs, because the repository's own rule says so (2026-12-02)

`docs/acceptance.md` accepts no single run: a published number needs N >= 5, median and spread, plus
toolchain, CPU model and confirmation of single-threaded. The first version of `tests/numbers.rs` measured once,
which violated the rule the same directory states. It now runs five times and prints median and range, plus the
environment line it can see from inside the process (`PROCESSOR_IDENTIFIER`, OS/ARCH); the toolchain pin lives in
`rust-toolchain.toml` and is quoted in `docs/acceptance.md`.

Spread over five runs: prover [23,328, 23,586] ms, verifier [927, 1050] ms, proof size identical at 40,100 B. A
plus-or-minus one percent spread is what makes the 5x gap a property of the implementation rather than of the
machine's mood.

## The machine, which the ratio hides (2026-12-02)

The 2x tolerance compares two different computers. The paper's 4.5 s comes from a 15 W i7-1065G7 (Ice Lake, 4C/8T,
1.3 GHz base, sustained clocks well below that); these runs are on an AMD Ryzen 7 9700X (Zen 5, 8C/16T, 3.8 GHz base,
5.5 GHz single-core boost, 32 MB L3). Per core that is roughly twice the throughput, so 5.19x is the flattering
number: the same code on the paper's laptop would be near 10x.

None of this changes the conclusion -- the gap is the missing bucket-method MSM, not a constant factor -- but it
changes what "within 2x" is worth as an argument, so `docs/acceptance.md` layer 4 and `docs/divergences.md` entry 3
now say it.

## A word that was doing the wrong job (2026-12-02)

The `byte_len == to_bytes().len()` check in `tests/numbers.rs` was commented as "the invariant, not a recorded
constant". The contrast was right; the noun was not. An invariant is a property of every valid value of a type --
which is what `src/r1cs.rs` means by "the layout's second invariant" (`m` a power of two, `|io| + 1` a power of two).
Here there is no type being constrained: two functions are answering the same question, and the check is that their
answers agree.

Now: "`byte_len` is a prediction of what `to_bytes` writes, so the check is that the prediction holds -- not that the
answer is 40,100, which is only what today's format produces." The relationship has a name in testing -- a
consistency oracle -- and the comment describes the mechanism instead of borrowing a word from type design.

