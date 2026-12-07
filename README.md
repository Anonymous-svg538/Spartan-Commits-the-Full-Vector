# Spartan V1

A from-the-paper reimplementation of Spartan's **base protocol** (Theorem 5.1):
R1CS encoding -> two sum-check invocations -> polynomial commitment -> Fiat-Shamir.

> **The proof produced here is NOT zero-knowledge.** The round polynomials and
> several opened values are linear functionals of the witness, so repeated
> observations recover `w`. What is missing, where it plugs in, and what it
> costs: see `docs/zk-gap.md`.

Basis: *Spartan: Efficient and General-Purpose zkSNARKs without Trusted Setup*,
[Paper](https://eprint.iacr.org/2019/550.pdf) (ePrint 2019/550 / CRYPTO 2020), Theorem 4.1 +
Theorem 5.1 + Theorem A.1. Reference implementation:
[`microsoft/Spartan`](https://github.com/microsoft/Spartan) (MIT).

With Fiat-Shamir this is a **non-interactive argument (a NIARK)**: not a NIZK (the §8
zero-knowledge transform is not implemented) and not a SNARK (neither is §6's sublinear
verification -- this verifier is `O(n)`). The paper's label for the variant one transform away
is SpartanNIZK; what that transform costs is priced in `docs/zk-gap.md`.

## The one deliberate divergence from the paper

The paper commits to `w~`, the multilinear extension of the witness alone, under the WLOG
`|w| = |io| + 1` (Section 5.1), and rebuilds the assignment's extension by the closed form

```
Z(r_y) = (1 - r_y[0]) * w~(r_y[1..]) + r_y[0] * (io,1)~(r_y[1..])
```

**This crate commits to all of `Z = (io, 1, w)` as one vector of `m = 2^s` entries** -- the
public block `(io, 1)` rounded up to a power of two, then `m` the next power of two. Nothing is
left to rebuild, so the closed form is replaced by a **public-block check**: the verifier
evaluates the committed vector at a transcript-chosen point whose leading coordinates are zero
and compares it with its own `(io, 1)`'s extension, through a second evaluation proof.

The motivation was to lift the paper's restriction on the witness length: the paper's layout needs
`|w| <= m/2`, so a `2^20` witness forces `m = 2^21` there and every fixture has to invent a public
block of size `m/2`; this layout lets `m` follow the circuit as written (`|w| = 2^20 - 16` keeps
`m = 2^20`). The cost is one restriction traded for another, plus one extra step: the commitment
covers `m` entries instead of `m/2`; the public-block check is a second evaluation proof
(+1,280 B at `2^20`); and the block itself must be a power of two -- a constraint on `|io|` where
the paper had none -- which is where the `k/|F|` soundness term (`k = log2(|io| + 1)`) comes from.
The full accounting: `docs/divergences.md` entry 1.

## Cost: this crate against the paper and against upstream

All numbers below are same-machine, release, single-threaded, `-C target-cpu=native` (CPU model
in Environment). Each row carries its date and its harness; the provenance rule is
`docs/acceptance.md`.

**The `2^20` instance** (2026-12-06 UTC+8, `tests/numbers.rs`, median of five):

| | proof | prover | verifier |
|---|---|---|---|
| this crate | **38,820 B** (0.79x) | **4,004 ms** `[3,919, 4,029]` (0.89x) | **215 ms** `[215, 221]` (0.59x) |
| the paper (Figs. 7-8) | 48 KB | 4.5 s | -- |

Against `microsoft/Spartan` at `2^20` on this machine (the difftest run):
prover 4,162 vs 3,258 ms (**1.3x**), verifier 222 vs 326 ms (**0.7x**).

**The same pipeline at four scales** (`benches/snark.rs`, 2026-12-07 UTC+8, one run per size, no
warm-up -- single measurements for the paper's Fig. 7/8 comparison, not medians):

| m | Hyrax layout | prover | verifier | proof | bytes per entry |
|---|---|---|---|---|---|
| 2^14 | 128 x 128 | 70 ms | 13 ms | 8,372 B | 0.51 |
| 2^16 | 256 x 256 | 260 ms | 30 ms | 13,060 B | 0.20 |
| 2^18 | 512 x 512 | 993 ms | 75 ms | 21,844 B | 0.08 |
| 2^20 | 1024 x 1024 | 3.86 s | 212 ms | 38,820 B | 0.04 |

"Bytes per entry" is the proof size divided by the committed length (`m`), the column that
shrinks as the commitment amortizes over more entries. The `2^20` row agrees with the median
table above (38,820 B; 3.86 s against the 4,004 ms median of five -- different harness, both
labeled).

**Where the two layouts part company** (`difftest/tests/boundary.rs`, 2026-12-07 UTC+8; the
`2^18` rows are release, median of three for this crate and one run for upstream; the `2^10`
rows are the same experiments at the cheap scale, measured the same way through the
`BOUNDARY_SCALE=10` override). Both implementations run the same circuit; they differ only in
what each pads, and the cubes follow. The paper's counts `|io|` and `|w|`, and upstream's
total `|Z|`, are spelled without the bars inside the table -- a literal pipe character in a
cell is what splits the row in renderers that do not honour code spans -- but they are the
same quantities:

| scale | circuit | this crate `m` | upstream total | prover, ours / upstream | proof, ours / upstream |
|---|---|---|---|---|---|
| 2^18 | io = 2, w = 2^18 - 4 | 2^18 | 2^19 | 995 / 904 ms | 21,844 / 30,528 B |
| 2^18 | io = 3, w = 2^18 - 4 | 2^18 | 2^19 | 994 / 886 ms | 21,844 / 30,528 B |
| 2^18 | io = 4, w = 2^18 - 4 | 2^19 (block pad doubles the cube) | 2^19 | 2,047 / 882 ms | 22,268 / 30,528 B |
| 2^18 | io = 1, w = 2^18 - 2 | 2^18 | 2^19 | 994 / 875 ms | 21,844 / 30,528 B |
| 2^18 | io = 1, w = 2^18 - 1 | 2^19 | 2^19 | 2,021 / 872 ms | 22,268 / 30,528 B |
| 2^18 | io = 1, w = 2^18 | 2^19 | 2^19 | 2,033 / 871 ms | 22,268 / 30,528 B |
| 2^18 | io = 1, w = 2^18 + 1 | 2^19 | 2^20 | 2,022 / 1,587 ms | 22,268 / 31,280 B |
| 2^10 | io = 2, w = 2^10 - 4 | 2^10 | 2^11 | 7 / 12 ms | 4,116 / 9,408 B |
| 2^10 | io = 3, w = 2^10 - 4 | 2^10 | 2^11 | 7 / 12 ms | 4,116 / 9,408 B |
| 2^10 | io = 4, w = 2^10 - 4 | 2^11 (block pad doubles the cube) | 2^11 | 13 / 12 ms | 4,540 / 9,408 B |
| 2^10 | io = 1, w = 2^10 - 2 | 2^10 | 2^11 | 7 / 12 ms | 4,116 / 9,408 B |
| 2^10 | io = 1, w = 2^10 - 1 | 2^11 | 2^11 | 14 / 12 ms | 4,540 / 9,408 B |
| 2^10 | io = 1, w = 2^10 | 2^11 | 2^11 | 13 / 12 ms | 4,540 / 9,408 B |
| 2^10 | io = 1, w = 2^10 + 1 | 2^11 | 2^12 | 14 / 19 ms | 4,540 / 10,160 B |

Read the pairs as before/after, at either scale. Growing `io` moves only this crate: upstream
never looks at the public side, so its total stays put across each scale's first three rows
while the block pad doubles our cube at `io = 4`. Growing `w` moves both, one entry apart. At
`2^18` (release), equal cubes mean this crate's prover is **2.3x** slower (the `w = 2^18 - 1`
row: 2,021 against 872 ms) and one entry inside the boundary, its cube is half and the prover
is only **+14%** (the `w = 2^18 - 2` row: 994 against 875 ms). The two layouts charge their
factor of two at circuits one entry apart (`2^18 - 1` here, `2^18 + 1` upstream) -- that offset
is the public block's two slots. The same ratios hold at `2^10`: the block pad at `io = 4`
costs 1.9x (7 to 13 ms) while upstream stays at 12 ms, and upstream's own doubling at
`w = 2^10 + 1` costs it 12 to 19 ms. The debug smoke form of the same test prints the pattern
in about 27 s without release timings (Running). The 2026-12-05 run of the same table, with
the two experiments written out:
`docs/notes/2026-12-05-what-a-boundary-costs.md`.

**Why the differences are what they are:**

The comparison above is like for like in one important way: **neither side implements the paper's
§6 computation commitment**, so both verifiers read the whole instance and both verification
times are linear -- that is why they are hundreds of milliseconds rather than microseconds, and
why the tables stop at the paper's SpartanNIZK tier. The sublinear SpartanSNARK tier is what §6
adds, and it is out of scope here (`docs/scope.md`). The remaining differences:

1. **The commitment layout** (the divergence above). Equal cubes mean this crate commits `m`
   entries where the paper's form commits `m/2`, and the commitment is about three quarters of
   the prover -- so it costs twice as much. That is the 2.3x in row 2; its mirror is row 3,
   where the layout halves the cube and only +14% is left.
2. **The public-block check** costs a second evaluation proof: +1,280 B at `2^20` (~3% of the
   proof) and little time.
3. **No §8 zero-knowledge machinery** (blinds, proofs of knowledge) is implemented, so proofs
   are smaller than upstream's NIZK: 22,268 against 30,528 B at equal cubes (27%). What putting
   it back would cost is priced in `docs/zk-gap.md`: the paper's §8 transform multiplies its
   prover by ~8x and its proof by ~3x; measured here, ~6.4x on the prover (about 25 s at `2^20`).
4. **Two security-relevant choices make up the rest of the gap** (`docs/divergences.md` entries
   3 and 4): variable-time MSM over precomputed generator tables, and this crate's own 4x64
   field arithmetic (14.6 ns per multiply against dalek's 66.5). Each entry records the
   condition under which it must be reverted. They are also why the verifier ends up **faster**
   than upstream's (222 vs 326 ms), together with evaluation tables built once and shared.
5. The prover's stages at `2^20` (alongside the 2026-12-03 UTC+8 row): `commit` 2.88 s (74%),
   sum-check #1 0.48 s (12%), `v_abc` 0.07 s, sum-check #2 0.31 s (8%), the two evaluation
   arguments 0.16 s. Getting there took the seven 2026-12-03 changes (dalek's multiscalar
   routine for the commitment, one traversal per sum-check round, shared evaluation tables,
   `eq~(tau, .)` factored out of `G`, vartime MSM, the refusal check read from round 1's
   samples, and the field rewrite) -- one page each in `docs/notes/2026-12-03-*.md`.

## The overlap with the reference implementation

This crate was written from the paper, not from the code, and the overlap is measured rather
than asserted: no comment and no two consecutive lines are common to both, 15 of 3,290
non-trivial lines coincide (`pub fn len(&self) -> usize`, `use core::ops::...`), and after
renaming identifiers the longest identical token run is 29 tokens -- about three lines -- in
two places: the row predicate of Definition 2.2 (`all rows: az[i] * bz[i] == cz[i]`) and the
`eq`-table doubling loop. Both are the one natural transcription of a definition, which is the
kind of structural similarity a reimplementation of a published algorithm cannot avoid. The
reference's `§8` zero-knowledge layer and its merlin transcript are not reproduced here, and
`docs/divergences.md` records every other deviation.

Reference implementation: [`microsoft/Spartan`](https://github.com/microsoft/Spartan) (MIT).
`difftest/` runs that crate at the pinned revision `d62b961` side by side with this one, for the
accept/reject verdicts and for the same-machine timing comparison.

## Try it

From the repository root, with a Rust toolchain installed (`rustup`, version pinned by
`rust-toolchain.toml`):

```bash
cargo test
```

First run also downloads the three direct dependencies (~25 MB, ~10 s), after which everything
is offline. All 13 test targets are green -- 182 tests, 178 passing and four ignored: the `2^20`
measurement (about 25 s in release; in a debug build it runs once at `2^12` and says so,
because five proofs at `2^20` take about 40 minutes there), the golden-digest regenerator
(`-- --ignored regenerate --nocapture` prints the values instead of checking them), the
fuzz-seed writer, and the field micro-benchmark against the arithmetic it replaced.
`tests/golden.rs` takes about 5 s of the default run, because it produces three real proofs;
that is the price of pinning bytes.

```bash
cargo test -- --list --ignored     # what it is, without running it
```

No configuration, no keys, no data files: a clean clone plus `cargo test` is the whole setup.

## Status

Done, stated as claims a stranger can check rather than as a green badge:

- **Unit and adversarial coverage.** Every module has unit tests; the adversarial cases include
  truncation, non-canonical encodings, shape confusion, replay, a 64-flip sweep, the algebraic
  transforms (a scaled proof, a shifted commitment, swapped evaluation proofs, same-degree round
  reordering), public-block tampering, properties over generated instances, and a lying prover
  that reaches the second sum-check's final comparison.
- **Agreement with the reference implementation.** The same circuits run against
  `microsoft/Spartan` at the pinned revision and the verdicts are compared on this machine and
  toolchain (one comparison upstream's API does not expose).
- **Coverage-guided fuzzing of the parser.** 864,031 executions in 121 s (2026-12-06 UTC+8): no crash,
  timeout, or out-of-memory.
- **The measured numbers** (2026-12-06 UTC+8): proof 0.79x the paper's, prover 0.89x, verifier 0.59x --
  all three inside their bounds.

`python scripts/check.py --full` reruns all of the above (about 3.5 min); the fast gate takes
about 25 s.

## History

The implementation was developed from 2026-11-16 onward as a local project without version
control; git was adopted on 2026-12-05, when the work to that point went in as one initial
import, and the repository was published on 2026-12-07 -- so the commit history does not
mirror the timeline recorded in `docs/notes/`. All dates here are UTC+8, the machine's local
time.

## What this does not do

- **No zero knowledge.** v1 is the non-ZK kernel; the three leakage points and their cost are in
  `docs/zk-gap.md`.
- **No §6 computation commitment**, so verification is linear in the statement (`O(n)`, 215 ms at
  `2^20`), not polylogarithmic. That is the difference between this tier and the paper's full SNARK.
- **No §7 SPARK** (data-parallel and RAM proofs) and **no §8 zero-knowledge transform**.
- **No CLI and no instance file format.** The library takes Rust values; the only file reader is in
  `examples/cubic.rs`, deliberately outside the crate.
- **Not audited by a third party.** The paper's own numbers come from different hardware than this
  machine, so the 2x tolerance is a cross-machine comparison, not a like-for-like one; the
  same-machine comparisons against upstream in the Cost section are the like-for-like part.

## Environment

- Windows 11 + git-bash; `rustc` / `cargo` **pinned to 1.98.0** via `rust-toolchain.toml`
  (pinned, not floating `stable`, so benchmark numbers stay comparable across sessions)
- Benchmarks must run single-threaded (the crate spawns no threads and has no multicore feature)
- `.cargo/config.toml` sets `-C target-cpu=native`, matching the reference implementation;
  record the CPU model next to any published number (this machine: AMD Ryzen 7 9700X).

## Running

Nothing but a Rust toolchain is needed: the first build downloads the three direct dependencies
(`curve25519-dalek 4.1.3`, `rand 0.8.8`, `sha3 0.10.8`; 18 crates and ~25 MB of cache in total,
about 10 s on a normal connection). Versions and checksums are pinned by the committed
`Cargo.lock`, so the download is reproducible. Offline machines: run `cargo vendor <dir>` once on
a connected machine and point `.cargo/config.toml` at it; a mirror
(`[source.crates-io] replace-with = ...`) also works and is the usual answer behind a firewall.

```bash
# Everything that has to hold, fastest failure first: fmt, clippy, doc, tests, and the benches --
# the benches carry assertions, and `cargo test` never compiles them.
python scripts/check.py          # about 25 s

# The same plus the numbers and the differential layer (about 3.5 min)
python scripts/check.py --full

# A runnable demo: the paper's cubic circuit, built in or dumped to and read from two text files
cargo run --release --example cubic
cargo run --release --example cubic -- write instance.txt witness.txt
cargo run --release --example cubic -- instance.txt witness.txt

# What --full runs, one at a time, if you want them separately
python scripts/mutate.py                                       # does the suite notice single-line bugs?
cargo test --release --test numbers -- --ignored --nocapture   # the 2^20 row, 5 runs
cargo bench --bench snark                                      # scaling table, 2^14 ... 2^20
cargo test --manifest-path difftest/Cargo.toml --release       # the differential layer

# The published 2^18 boundary table (the Cost section's rows; about 65 s, not part of --full)
cargo test --manifest-path difftest/Cargo.toml --release --test boundary -- --ignored --nocapture

# The 2^10 rows of the same table (release timings at the cheap scale, under a second)
BOUNDARY_SCALE=10 cargo test --manifest-path difftest/Cargo.toml --release --test boundary -- --ignored --nocapture

# Property tests: a random instance must verify, a flipped bit must not, the parser must be total
cargo test --test properties

# Every #[ignore] test in its cheapest (debug/smoke) form; the release forms live in the ignore strings
cargo test --test numbers -- --ignored --nocapture                                   # 2^12 smoke, one proof
cargo test --test golden regenerate -- --ignored --nocapture                         # prints the digests
cargo test --test properties write_fuzz_seed -- --ignored                            # rewrites the fuzz seed
cargo test --lib speed_against_the_field_it_replaced -- --ignored --nocapture      # field micro-benchmark
cargo test --manifest-path difftest/Cargo.toml --test boundary -- --ignored --nocapture  # 2^10 smoke, one run
cargo test --manifest-path difftest/Cargo.toml --test diff -- --ignored --nocapture      # 2^15, about 37 s

# Coverage-guided fuzzing of the parser (from fuzz/, nightly; also needs the address-sanitizer runtime)
cargo +nightly fuzz run parse -- -dict=parse.dict -max_total_time=300
```

The fuzz target lives in `fuzz/` and is excluded from the workspace, so it never runs with the
suite. `fuzz/corpus/parse/honest-2^3` is a seed produced by
`cargo test --test properties write_fuzz_seed -- --ignored`, and is regenerated after a
wire-format change -- a stale seed is the first thing the harness would reject, since it asserts that
the verdict agrees with provenance (only that one byte string may be accepted). The other 49 corpus
entries are the minimized output of the 2026-12-06 (UTC+8) campaign (see the audit): they parse or are
rejected, none of them is accepted, and they are what makes a future run start from coverage
instead of from one seed. On the Windows host the link step fails without LLVM's ASAN runtime
(`LNK1104: clang_rt.asan_dynamic_runtime_thunk`); the target runs under WSL or a Linux host, where
`cargo +nightly fuzz run parse` needs no extra flags. The 2026-12-06 (UTC+8) campaign was WSL Ubuntu 22.04
(nightly, cargo-fuzz 0.13.2, ASAN): 864,031 executions in 121 s, no crash, timeout or OOM.

## Module -> paper map

Every module carries a `PAPER_REF` constant naming its section and printed page.

| Module                                   | Paper location                                                   |
| ---------------------------------------- | ---------------------------------------------------------------- |
| `field`                                  | §2.1 (p. 8); library choice in §9 (p. 32)                        |
| `group`                                  | §2.2, §2.4 (pp. 9-12)                                            |
| `transcript`                             | §5.2 closing paragraph (p. 22), §8 (p. 31)                       |
| `sumcheck` (incl. the round polynomials) | §3 (pp. 12-15), Figure 3 (p. 13), §5.1 steps 5 and 11 (p. 20)    |
| `mle`                                    | §2.3 (p. 10), §7.2.3 optimisation 4 (p. 30)                      |
| `r1cs`                                   | Definition 2.1 (p. 8), §5.1 step 16 (p. 20)                      |
| `encoding`                               | Theorem 4.1 (p. 16), §4, Lemma 5.1 (p. 19)                       |
| `protocol`                               | §5.1 (pp. 18-21), §5.2 (p. 22), §8 (p. 31)                       |
| `proof`                                  | §5.1 (pp. 20-21), §5.2 (p. 22) -- the object and its byte format |
| `errors`                                 | —                                                                |
| `pcs/{toy,hyrax}`                        | Definition 2.10 (p. 11), §2.4, [103] Hyrax                       |

Page numbers are the printed page footers of the ePrint PDF (41 pages). Two anchors worth noting
because they are easy to get wrong: Lemma A.1 (and with it the `(6 log m + 1)/|F|` bound) is on
**p. 40**, and the protocol steps 5-17 are on **p. 20**.

The layout is deliberately smaller than the reference implementation: `sparse_mlpoly` and
`product_tree` (2,153 lines together) are §7 only and are not mirrored, and `timer`, `math`,
`random` are covered by std / `rand`. The former `unipoly` is folded into `sumcheck`, and
`r1csproof` + `nizk` are merged into `protocol` -- with the proof object and its byte format
split out into `proof`, since neither line of it is protocol logic.

## Documentation

- `docs/scope.md` — scope, explicit non-goals, dependency policy, **what is ours versus what
  the library provides**, and the stop-loss lines
- `docs/acceptance.md` — four acceptance layers, numeric thresholds, and the provenance rule every
  published number has to satisfy
- `docs/zk-gap.md` — three leakage points, two insertion points
- `docs/divergences.md` — where the implementation deliberately differs from the paper, and what
  replaces the property the paper got for free
- `docs/notes/` — one page per pitfall, indexed in `docs/notes/README.md`

## Dependency policy (summary)

The main crate depends on exactly three crates, all on the allowed list: `curve25519-dalek`
(field + group), `rand` (RNG) and `sha3` (the transcript's hash). **Forbidden** in the main crate:
any crate that already implements sum-check or an R1CS proof system. The reference implementation
used for differential testing lives in the separate `difftest/` crate (pinned to `d62b961`).

## Acknowledgments

The implementation, its notes and its audits were drafted with the assistance of the Hermes agent framework (running DeepSeek models); every design decision and published number was verified by the author.

## License

MIT. See `LICENSE`.
