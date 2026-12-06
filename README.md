# Spartan V1

A from-the-paper reimplementation of the **SpartanNIZK tier** of Spartan:
R1CS encoding -> two sum-check invocations -> polynomial commitment -> Fiat-Shamir.

> **The proof produced here is NOT zero-knowledge.** The round polynomials and
> several opened values are linear functionals of the witness, so repeated
> observations recover `w`. What is missing, where it plugs in, and what it
> costs: see `docs/zk-gap.md`.

Basis: *Spartan: Efficient and General-Purpose zkSNARKs without Trusted Setup*,
ePrint 2019/550 / CRYPTO 2020 (Theorem 4.1 + Theorem 5.1 + Theorem A.1).

Reference implementation: [`microsoft/Spartan`](https://github.com/microsoft/Spartan) (MIT).
`difftest/` runs that crate at the pinned revision `d62b961` side by side with this one, for the
accept/reject verdicts and for a same-machine timing comparison.

This crate was written from the paper, not from that code, and the overlap is measured rather than
asserted: no comment and no two consecutive lines are common to both, 15 of 3,290 non-trivial lines
coincide (`pub fn len(&self) -> usize`, `use core::ops::...`), and after renaming identifiers the
longest identical token run is 29 tokens -- about three lines -- in two places: the row predicate of
Definition 2.2 (`all rows: az[i] * bz[i] == cz[i]`) and the `eq`-table doubling loop. Both are the one
natural transcription of a definition, which is the kind of structural similarity a reimplementation
of a published algorithm cannot avoid. The reference's `§8` zero-knowledge layer and its merlin
transcript are not reproduced here, and `docs/divergences.md` records every other deviation.

## Try it

From the repository root, with a Rust toolchain installed (`rustup`, version pinned by
`rust-toolchain.toml`):

```bash
cargo test
```

First run also downloads the three direct dependencies (~25 MB, ~10 s), after which
everything is offline. Expected tail of the output:

```
running 116 tests ... test result: ok. 116 passed          # unit tests
running 2 tests   ... test result: ok. 2 passed            # tests/encoding.rs
running 2 tests   ... test result: ok. 2 passed, 1 ignored # tests/golden.rs
running 1 test    ... test result: ok. 1 ignored           # tests/numbers.rs
running 3 tests   ... test result: ok. 3 passed            # tests/roundtrip.rs
running 5 tests   ... test result: ok. 5 passed            # tests/tamper.rs
```

Two tests are ignored: the `2^20` measurement (about 25 s in release; in a debug build it runs once at
`2^12` and says so, because five proofs at `2^20` take about 40 minutes there) and the
golden-digest regenerator (`-- --ignored regenerate --nocapture` prints the values instead of
checking them). `tests/golden.rs` takes about 5 s of the default run, because it produces three
real proofs; that is the price of pinning bytes.

```bash
cargo test -- --list --ignored     # what it is, without running it
```

No configuration, no keys, no data files: a clean clone plus `cargo test` is the whole setup.

## Status

| Milestone | Content | State |
|---|---|---|
| M0 | Skeleton | done (2026-11-16) |
| M1 | encoding: Theorem 4.1 | done (2026-11-18) |
| M2 | sum-check: both invocations of §5.1 | done (2026-11-22) |
| M3 | toy-commitment closure + five tamper cases | done (2026-11-25) |
| M4 | Hyrax commitment, wire format, `2^20` numbers | done (2026-12-02; re-measured 2026-12-03): 38,820 B proofs, 209 ms verification, and the prover faster than the paper |

Acceptance is four layers (`docs/acceptance.md`), and their state is the honest summary of what
"done" means here:

| Layer | State |
|---|---|
| 1 unit | done |
| 2 adversarial | 30 cases: five in `tests/tamper.rs`, seventeen in `tests/redteam.rs` (truncation, non-canonical encodings, shape confusion, replay, a 64-flip sweep, and the algebraic transforms -- a scaled proof, a shifted commitment, swapped evaluation proofs, same-degree round reordering), two in `tests/statement_binding.rs` (a proof does not transfer to a circuit that differs in one entry; a reordered matrix is still the same circuit), three public-block cases, three properties over generated instances, and a lying prover that reaches sum-check #2's final comparison; report in `audits/2026-12-05-red-team.md`; coverage-guided fuzz target in `fuzz/` (needs nightly + ASAN, see Running) |
| 3 differential | done against the pinned upstream, except the term-by-term data comparison, which upstream's API does not expose (`docs/acceptance.md` layer 3) |
| 4 numbers | measured; proof size meets the 2x bound, prover time does not |

## What this does not do

- **No zero knowledge.** v1 is the non-ZK kernel; the three leakage points and their cost are in
  `docs/zk-gap.md`.
- **No §6 computation commitment**, so verification is linear in the statement (`O(n)`, 210 ms at
  `2^20`), not polylogarithmic. That is the difference between this tier and the paper's full SNARK.
- **No §7 SPARK** (data-parallel and RAM proofs) and **no §8 zero-knowledge transform**.
- **No CLI and no instance file format.** The library takes Rust values; the only file reader is in
  `examples/cubic.rs`, deliberately outside the crate.
- **Not audited by a third party.** The prover is about 5x the paper because its MSM is a constant-time loop
  (`docs/divergences.md` entry 3); on the paper's slower hardware the gap would be closer to 10x,
  so the 2x tolerance is a cross-machine comparison, not a like-for-like one.

## Environment

- Windows 11 + git-bash; `rustc` / `cargo` **pinned to 1.98.0** via `rust-toolchain.toml`
  (pinned, not floating `stable`, so benchmark numbers stay comparable across sessions)
- Benchmarks must run single-threaded (the crate spawns no threads and has no multicore feature)
- `.cargo/config.toml` sets `-C target-cpu=native`, matching the reference implementation;
  record the CPU model next to any published number (this machine: AMD Ryzen 7 9700X)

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
python scripts/check.py          # about 15 s

# The same plus the numbers and the differential layer (about 2.5 min)
python scripts/check.py --full

# A runnable demo: the paper's cubic circuit, built in or read from two text files
cargo run --release --example cubic
cargo run --release --example cubic -- instance.txt witness.txt

# What --full runs, one at a time, if you want them separately
python scripts/mutate.py                                       # does the suite notice single-line bugs?
cargo test --release --test numbers -- --ignored --nocapture   # the 2^20 row, 5 runs
cargo bench --bench snark                                      # scaling table, 2^14 ... 2^20
cargo test --manifest-path difftest/Cargo.toml --release       # the differential layer

# Property tests: a random instance must verify, a flipped bit must not, the parser must be total
cargo test --test properties

# Coverage-guided fuzzing of the parser (from fuzz/, nightly; also needs the address-sanitizer runtime)
cargo +nightly fuzz run parse -- -dict=parse.dict -max_total_time=300
```

The fuzz target lives in `fuzz/` and is excluded from the workspace, so it never runs with the
suite. `fuzz/corpus/parse/honest-2^3` is a seed produced by
`cargo test --test properties write_fuzz_seed -- --ignored`, and is regenerated after a
wire-format change -- a stale seed is the first thing the harness would reject, since it asserts that
the verdict agrees with provenance (only that one byte string may be accepted). The other 49 corpus
entries are the minimized output of the 2026-12-06 campaign (see the audit): they parse or are
rejected, none of them is accepted, and they are what makes a future run start from coverage
instead of from one seed. On the Windows host the link step fails without LLVM's ASAN runtime
(`LNK1104: clang_rt.asan_dynamic_runtime_thunk`); the target runs under WSL or Linux CI, where
`cargo +nightly fuzz run parse` needs no extra flags. The 2026-12-06 campaign was WSL Ubuntu 22.04
(nightly, cargo-fuzz 0.13.2, ASAN): 864,031 executions in 121 s, no crash, timeout or OOM.

The measured `2^20` row today, median of five runs: proof 38,820 B (0.79x the paper), prover
**3,951 ms `[3,924, 3,965]` (0.88x -- faster than the paper)**, verifier **217 ms `[216, 217]` (0.59x)**. The run before read 3,934 and 215 ms; the difference is this machine's run-to-run spread, not a change in the arithmetic. Against the reference
implementation on this machine: prover 4,162 against 3,258 ms (1.3x), verifier 222 against 326 ms
(0.7x). Entries 3 and 4 of `docs/divergences.md` record the two security-relevant choices behind those
numbers (variable-time MSM, and field arithmetic that is this crate's own rather than dalek's
constant-time one), each with the condition under which it must be reverted.
`tests/numbers.rs` prints the ratio and asserts only the size, so the gap stays visible without a
permanently red test.

Where the prover's time goes, so that the 1.2x against upstream is not read as "everything is slow". Measured at
`2^20` by timing the prover's stages: `commit` 2.88 s (74% -- dalek's group arithmetic, not this
crate's field), sum-check #1 0.48 s (12%), `v_abc` 0.07 s, sum-check #2 0.31 s (8%), the two
evaluation arguments 0.16 s. Seven changes on 2026-12-03 produced this: the commitment swapped a per-entry scalar-multiplication loop for dalek's constant-time
multiscalar routine (23,360 -> 13,009 ms); the sum-check went from `ell + 1` traversals per round to
one (13,009 -> 11,132 ms); the evaluation tables each piece of work needs are now built once and shared
instead of per call (11,132 -> 10,699 ms, and the verifier 910 -> 604 ms by building two tables where
it built six); and `eq~(tau, .)` is now a common factor of `G` rather than a term on each side, which
removed one table and 27 MB of peak memory (10,699 -> 10,612 ms); and the commitment now runs
variable-time with precomputed generator tables, 6.20 -> 2.95 s (10,612 -> 7,187 ms). That last one is a
decision, not an optimisation: `docs/divergences.md` entry 3 records what it gives up; and step 5's
refusal check no longer walks the cube twice, since `sum G = 0` is the sum of round 1's first two
samples (0.61 s); and the field arithmetic was replaced outright -- four 64-bit limbs with CIOS
Montgomery reduction at 14.6 ns a multiply against dalek's 66.5 -- which took the prover to 3,857 ms
and the verifier to 210 ms with the bytes unchanged (`docs/notes/2026-12-03-the-field-was-the-prover.md`).
What is left is the commitment, which is already faster than the reference's own.

## Module -> paper map

Every module carries a `PAPER_REF` constant naming its section and printed page.

| Module | Paper location |
|---|---|
| `field` | §2.1 (p. 8); library choice in §9 (p. 32) |
| `group` | §2.2, §2.4 (pp. 9-12) |
| `transcript` | §5.2 closing paragraph (p. 22), §8 (p. 31) |
| `sumcheck` (incl. the round polynomials) | §3 (pp. 12-15), Figure 3 (p. 13), §5.1 steps 5 and 11 (p. 20) |
| `mle` | §2.3 (p. 10), §7.2.3 optimisation 4 (p. 30) |
| `r1cs` | Definition 2.1 (p. 8), §5.1 step 16 (p. 20) |
| `encoding` | Theorem 4.1 (p. 16), §4, Lemma 5.1 (p. 19) |
| `protocol` | §5.1 (pp. 18-21), §5.2 (p. 22), §8 (p. 31) |
| `proof` | §5.1 (pp. 20-21), §5.2 (p. 22) -- the object and its byte format |
| `errors` | — |
| `pcs/{toy,hyrax}` | Definition 2.10 (p. 11), §2.4, [103] Hyrax |

Page numbers are the printed page footers of the local ePrint PDF (41 pages). Two anchors
worth noting because they are easy to get wrong: Lemma A.1 (and with it the
`(6 log m + 1)/|F|` bound) is on **p. 40**, and the protocol steps 5-17 are on **p. 20**.

The layout is deliberately smaller than the reference implementation: `sparse_mlpoly` and
`product_tree` (2,153 lines together) are §7 only and are not mirrored, and `timer`,
`math`, `random` are covered by std / `rand`. The former `unipoly` is folded into
`sumcheck`, and `r1csproof` + `nizk` are merged into `protocol` -- with the proof object and its
byte format split out into `proof`, since neither line of it is protocol logic.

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

## License

MIT. See `LICENSE`.
