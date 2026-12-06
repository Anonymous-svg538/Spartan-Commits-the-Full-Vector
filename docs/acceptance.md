# Acceptance (four layers; missing one does not count as done)

## Layer 1: unit

Each row is one invariant that would make the crate wrong if it failed. The column names the test
that holds it; rows that are not listed here are still run by `cargo test`, they are just not
load-bearing for the claim that this crate is done.

| Item                                                                                                                                                                                      | Status                                                                                                                                                                                                                |
| ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `g_i(0) + g_i(1) = e` holds for every round of both invocations, with `e` carried in from the previous round (`T` for the first one)                                                      | done: `protocol::tests::the_claim_chain_holds_round_by_round_in_both_invocations`                                                                                                                                     |
| Theorem 4.1: for a satisfiable instance `sum_x G(x) = 0`; after changing one component of `w` the sum is non-zero with overwhelming probability                                           | done: `encoding::tests::sum_of_g_is_zero_iff_satisfiable`, `tests/encoding.rs`                                                                                                                                        |
| The closed form agrees with the cube table on the cube and with a from-scratch definition off it                                                                                          | done: `encoding::tests::g_eval_matches_the_table_on_the_cube_and_the_definition_off_it`                                                                                                                               |
| `eq_evals` agrees with the per-bit expansion, and `sum_a eq(a,r) = 1` (partition of unity)                                                                                                | done: `mle::tests::eq_matches_brute_force`, `eq_edge_cases`                                                                                                                                                           |
| A true statement is accepted and a false one rejected by the prove/verify loop                                                                                                            | done: `protocol::tests::an_honest_proof_verifies`, `a_wrong_witness_is_refused`, `tests/roundtrip.rs`                                                                                                                 |
| The absorption order matches the declared list, label by label                                                                                                                            | done: `protocol::tests::the_absorption_order_is_the_declared_one`                                                                                                                                                     |
| A proof parses back to itself, and `byte_len` predicts the bytes `to_bytes` writes                                                                                                        | done: `proof::tests::roundtrips`, `byte_len_predicts_to_bytes_for_any_sample_count`, `tests/roundtrip.rs`                                                                                                             |
| Malformed bytes are rejected with a typed error, never a panic -- including a header whose declared layout does not fit this platform, and one claiming more rounds than the buffer holds | done: `proof::tests::a_header_whose_layout_does_not_fit_is_rejected`, `a_header_claiming_more_rounds_than_the_bytes_hold_is_rejected`, plus the truncation, trailing-byte, non-canonical and wrong-sample-count cases |
| A commitment is one group element per row of the layout, and a commitment to another vector does not verify against it                                                                    | done: `pcs::hyrax::tests::a_commitment_has_one_element_per_row`, `a_commitment_to_another_vector_is_rejected`                                                                                                         |
| The evaluation proof has one round per halving (`log2` of the layout's columns), and a tampered round or a wrong opened value is rejected                                                 | done: `pcs::hyrax::tests::the_proof_has_one_round_per_halving`, `a_tampered_round_is_rejected`, `a_wrong_value_is_rejected`                                                                                           |
| The value asserted inside a proof is the multilinear extension of the committed vector at the claimed point                                                                               | done: `pcs::hyrax::tests::the_claimed_value_is_the_multilinear_extension_at_the_point`                                                                                                                                |
| Field elements decode only from canonical bytes, and encode/decode round-trips                                                                                                            | done: `field::tests::decode_rejects_noncanonical`, `bytes_roundtrip`                                                                                                                                                  |
| The proof bytes at `2^8`, `2^10`, `2^12` and the field's edge-case outputs are pinned by digest, so a change in the arithmetic or the encoding cannot pass unnoticed | done: `tests/golden.rs::proof_bytes_are_pinned`, `field_outputs_are_pinned` |
| A challenge depends on the domain label, on message boundaries and on order, so data cannot impersonate the next message                                                                  | done: `transcript::tests::domains_are_separated`, `lengths_are_part_of_the_input`, `order_matters`                                                                                                                    |
| A proof is bound to the circuit, not just to its shape and public input: the transcript absorbs a digest of the three matrices, so a one-entry change in `A` is a different statement | done: `tests/statement_binding.rs::a_proof_does_not_transfer_to_a_circuit_that_differs_in_one_entry`, `a_reordered_matrix_is_the_same_circuit` |
| An instance refuses matrices whose dimension is not the shape's, before any evaluation can index them out of bounds | done: `r1cs::tests::new_refuses_a_matrix_built_for_a_smaller_dimension`, `new_refuses_a_matrix_built_for_a_larger_dimension` |
| A circuit whose public block needs padding still proves and verifies, and the padding is part of the statement: a proof for one padding must not verify against another | done: `tests/public_block.rs::a_circuit_with_ten_public_entries_verifies`, `a_changed_padding_slot_is_refused`, `a_changed_declared_entry_is_refused` |
| A circuit whose witness length is not a power of two proves and verifies, and a witness that does not fill the cube exactly is refused with both lengths in the message | done: `tests/witness_length.rs::a_fourteen_entry_witness_is_not_a_power_of_two_and_still_works`, `the_witness_has_to_fill_the_cube_exactly` |

## Layer 2: adversarial (all must be rejected)

| Tamper case | Expectation |
|---|---|
| one component of the witness | rejected |
| a sample of some round polynomial | rejected |
| a commitment (swap a commitment or an opened value) | rejected |
| the public input `io` | rejected (the same proof under a different io must fail) |
| a padding slot of the public block -- a zero the circuit does not mention | rejected (the block is the statement, not just the declared entries) |
| a round polynomial above the degree bound | rejected |

The first four encode the three disciplines of Theorem A.1: what the transcript binds,
the degree bound, and binding at the boundary points of a commitment.

All five are implemented in `tests/tamper.rs` and pass. Each asserts only that the verifier
says no; where it says no is not pinned, because an altered message also alters the challenges
derived from it.

## Layer 3: differential

Against `microsoft/Spartan`, pinned to `d62b961`, in `difftest/tests/diff.rs` (four tests, green
2026-12-03).

| item                                    | state                                                     |
| --------------------------------------- | --------------------------------------------------------- |
| the same instance: accept/reject agree  | done                                                      |
| data level: `z`, `Az/Bz/Cz`, `A(rx, .)` | run time: a verdict battery over 168 assignments; source: the same computation, longest identical run 29 tokens |
| proof length, same order of magnitude   | done: 13,060 B against 20,896 B at `2^16`, ratio 0.62     |

**Verdict agreement.** The same circuit (`w0 * io = w1`) is built in both layouts. Satisfiable: both accept.
Unsatisfiable: upstream's `is_sat` returns false, and this crate's `prove` returns `InstanceUnsatisfied` before
writing a message -- stronger than "the verifier rejects".

**Data level: what the battery is.** A battery is a fixed set of assignments run as one check, not a
single case: here 24 parameter sets, each judged once satisfiable and once per entry of `w` perturbed
-- 168 pairs -- so every column and every row of the fixture is exercised in both directions. The test
is `many_assignments_get_the_same_verdict`.

"Run time" above means both implementations were executed and their outputs compared -- not that
anything was timed. Timing is layer 4, and it never validates correctness.

**Data level: why the executed comparison is substituted.** Upstream exposes `Instance::new`, `is_sat` and
`produce_synthetic_r1cs`, and nothing that returns the matrices or `z`: `Instance.inst` is private and `R1CSShape` is
not re-exported, so `multiply_vec` and `evaluate` -- though `pub fn` -- cannot be named from outside. The source-level
comparison is not blocked and says the five pieces are the same code: field arithmetic (one dalek `Scalar`), the eq
table loop, the `out[row] += val * z[col]` accumulation, the row-wise satisfiability predicate, and
`sum val * ex[row] * ey[col]` for `A(rx, ry)` -- see `docs/notes/2026-12-03-the-parts-that-are-the-same-code.md` for
the two columns side by side. What genuinely differs is recorded there too: the `z` layout, the absence of a
zero-knowledge layer, and the transcript. The substitute is a verdict battery:
a three-row circuit

```
row 0:  w0 * io      = w1
row 1:  w2 * w3      = w4
row 2:  (w0 + w2)*1  = w5
```

over 24 parameter sets, each judged seven times -- once satisfiable, once per entry of `w` perturbed -- 168 pairs,
all agreeing. Row 2 carries the discrimination: it accumulates two `A` entries and multiplies by the constant column,
so a shifted or transposed column map shows up as a disagreement rather than hiding inside a single-entry row. The
battery was validated by breaking the code under test: swapping the `io` and constant columns makes it fail on its
first case.

What the battery does not reach is `A(rx, .)` and `evaluate(rx, ry)`. Covering those needs a vendored copy of the
revision with a visibility-only patch (about 0.6 MB, and the reference then reads "upstream plus our patch"), which
is a deliberate open decision, not pending work. The conventions those would pin -- `eq`-table bit order, row-versus-
column weights -- are already held by independent evidence in this crate: `mle::tests::eq_matches_brute_force`
against the per-bit definition, and `col_weights_is_the_matrix_factor_on_the_cube`, which checks
`TripletMat::col_weights` against `TripletMat::eval` at every vertex.

No byte comparison, for two reasons. The transcript is not shared (SHA3-512 here, merlin there), so the
challenges differ; and upstream samples its blinders from `OsRng` (`src/random.rs`), so its own proof differs from
run to run -- there is no byte string to compare, not even upstream's against itself.

The size gap is a separate matter: 20,896 B against 13,060 B at `2^16`, and 48,352 against 38,820 at `2^20`. That
difference is the `§8` zero-knowledge layer this crate does not implement (`docs/zk-gap.md`), so a byte count cannot
be read as "something is missing".

The layout mapping the first item needs: this crate commits to `Z = (io, 1, w)` with witness column `j` at `j + 2`;
upstream's `z = (vars, 1, inputs)` puts variable `j` at column `j` and input `i` at `num_vars + 1 + i`. The sizes
are picked so both are eight columns wide: `m = 8`, `|io| = 1` here; `num_vars = 6`, `num_inputs = 1`,
`num_cons = 8` there.

Run (needs the network once, to fetch the pinned Git dependency; the crate is excluded from the
workspace so everyday `cargo test` never pays that). `--release` is required: the two proofs at `2^16`
take 1.4 s optimized and about 59 s of proof work unoptimized (33 s of it the reference implementation),
which is over libtest's 60-second warning; the test therefore runs at 2^15 in a debug build (33 s) and at
2^16 in release, where the 13,060 B figure comes from. Both sizes assert the same order-of-magnitude
bound, and both pass:

```
cargo test --manifest-path difftest/Cargo.toml --release
```

## Layer 4: numbers (2^20 constraints, single-threaded)

| Metric | Threshold | Paper (SpartanNIZK) | Measured 2026-12-03 |
|---|---|---|---|
| prover | <= 9 s | 4.5 s | **3,848 ms median** of 5 runs [3,839, 3,863] -- **0.86x, met** (faster than the paper) |
| proof size | <= 96 KB | ~48 KB | **38,820 B** every run -- 0.79x, met |
| verifier | O(n) (the NIZK tier claims nothing better) | 366 ms at 2^20 | **209 ms median** [208, 211] -- **0.57x**, no threshold |

Run (one test, five runs, about 25 s; a debug build runs once at `2^12` instead and labels it a smoke run,
because the same five proofs at `2^20` take about 40 minutes unoptimized and a debug number is not
quotable):

```
cargo test --release --test numbers -- --ignored --nocapture
```

Environment of the row above, per the rule below: rustc 1.98.0 (`rust-toolchain.toml`),
AMD Ryzen 7 9700X (Zen 5, 8C/16T, 3.8 GHz base, 32 MB L3), Windows/x86_64, single-threaded,
`-C target-cpu=native` from `.cargo/config.toml`. The test prints those items itself except the
toolchain, which comes from `rust-toolchain.toml`. All dates are the machine's local time, UTC+8.

The table's ratios are against the **paper's published figures**, which came from a 15 W i7-1065G7
(Ice Lake, 4C/8T, 1.3 GHz base) -- so they are cross-machine, and they flatter this crate. The pinned
upstream builds here, so the same machine can also run both, which is the only way to separate "our
implementation is slower" from "the paper's machine was slower". Measured 2026-12-03,
`difftest/tests/diff.rs::same_machine_timing_at_2_20` (`#[ignore]`, 19.3 s wall and 847 MB peak, measured):

| at 2^20, same machine and toolchain | this crate | upstream | ratio |
|---|---|---|---|
| prover | 4,162 ms | 3,258 ms | **1.3x** |
| verifier | 222 ms | 326 ms | **0.7x** |
| proof | 38,820 B | 48,352 B | 0.80x |

Single runs of this vary by a few per cent (an earlier run the same day read 4,040 against 3,235 ms); the
ratios are stable to about 0.1x. **One asymmetry to read this table with**: the two sides do not run the same cube.
This crate's fixture puts `|w| = m - 2` into a cube of `m`, while upstream's `produce_synthetic_r1cs(m, m, 10)`
builds `z` of length `2m` (`r1csproof.rs:176`, the paper's `|Z| = 2|w|` layout), so at `m = 2^20` the reference is
working over `2^21` entries and this crate over `2^20`. Per cube entry the reference is therefore the faster
implementation here, by roughly the factor the two layouts differ by; the table compares two working systems at one
nominal scale, not two implementations on identical work. So the honest prover gap is 1.2x, not 0.86x: the paper's machine was slower, but not by the factor the two ratios
differ by. What closed the rest was the field rewrite below.
The two sides still run *different instances* of the same size (upstream exposes no way to hand it a
matrix), so this compares implementations at one scale, not one circuit. The commitment is no longer the
explanation: both sides now do one variable-time MSM per row, and this crate's is the faster of the two
because it precomputes over the fixed generators where upstream does not. What is left is the sum-check
inner loop, which is multiplication-bound at 65 ns a multiply -- measured, and a correction to what an
earlier note concluded (`docs/notes/2026-12-03-what-the-fold-actually-costs.md`), and that is where
`docs/divergences.md` entry 3 leaves the story.

The thresholds are met and the gaps that remain are not flakes: the prover's 1.2x against upstream is
the two sum-checks (the same-machine table above), and the verifier's 1.60x against the paper is
materializing the `2^20` `eq` tables where a sparse evaluation would not touch them. Five changes on
2026-12-03 account for the movement: the naive `acc += s * p` loop was replaced
by dalek's constant-time multiscalar routine (23,360 -> 13,009 ms, identical bytes, same security
property), the sum-check now computes all of a round's samples in one traversal (13,009 -> 11,132 ms),
and the evaluation tables each round of work needs are now built once instead of per call
(11,132 -> 10,699 ms on the prover, 910 -> 604 ms on the verifier -- that last one is 37% of the
verifier's time, spent building six `2^20` tables where two suffice). A fourth change pulled `eq~(tau, .)`
out of `G` as a common factor, which removed one table (819 MB peak against 846) and moved the clock by
0.8%. The fifth was the decision this layer had left open: the commitment now uses variable-time MSM
with precomputation over the fixed generators, taking it from 6.20 s to 2.95 s (2.03x) and the prover
from 10,612 ms to **7,187 ms -- inside the 9 s tolerance for the first time**. `docs/divergences.md`
entry 3 records what that trades, the measurement trap that made the first estimate 12x instead of 2x,
and the condition for reverting it. A sixth change removed a self-check that walked the cube twice: the
claim `sum G = 0` is `g_1(0) + g_1(1)`, the first two samples of round 1's message, so the verifier's
refusal costs one addition instead of 0.61 s (prover 7,187 -> **6,606 ms**, sum-check #1 2.47 -> 1.90 s).
An eighth change shortened the wire: a round message now carries `ell` samples instead of
`ell + 1`, because `g(1)` is determined by the claim (`g(0) + g(1) = e`) and the verifier derives it.
That took the proof from 40,100 B to **38,820 B** (0.79x the paper) and the sum-checks from 0.48 + 0.31 s
to 0.44 + 0.29 s; the prover's total is inside the run-to-run noise (3,857 -> 3,848 ms, five runs each),
which is what a 1.5% saving looks like on this machine. The price is that a wrong claim is no longer
caught mid-run: the per-round check is definitional now, so dishonesty surfaces at the final claim
comparison (`ClaimMismatch`), as in the reference implementation
(`docs/notes/2026-12-04-the-value-the-verifier-can-compute.md`).

The seventh change replaced the field arithmetic: `F` is now four 64-bit limbs with CIOS Montgomery
reduction (14.6 ns a multiply against dalek's 66.5), which took the prover to **3,857 ms** and the
verifier to **210 ms** with the proof bytes unchanged -- the golden digests in `tests/golden.rs` pin
that. The commitment is now 74% of the prover and already faster than the reference's own, so the
stage-level story is finished (`docs/divergences.md` entry 4). `tests/numbers.rs` asserts the size
bound and prints the ratios, so a regression is visible without a permanently red suite.

### Beyond the recorded scale

`2^20` is the scale the paper reports and the one this file grades. The crate runs further, and the numbers
below are one run each -- not a median -- because there is nothing to compare them against; they exist to show
that the scaling has no cliff, not to claim a ratio.

| m | prover | verifier | proof | peak RSS | note |
|---|---|---|---|---|---|
| `2^22` = 4,194,304 | **20.27 s** | **0.75 s** | **72,180 B** | **1,766 MB** | measured; setup 0.48 s |
| `2^24` | ~81 s (4x) | ~3 s | ~144 KB | ~7 GB | extrapolated from `2^22` |
| `2^27` = 134,217,728 | ~10 min | ~40 s | ~1.15 MB | ~106 GB | about this machine's ceiling: 125.6 GB of RAM |

The prover and verifier scale linearly in `m` and the proof in `sqrt(m)` (the commitment is `sqrt(m)` group
elements; the round messages are `log m`). Memory is what stops it here: at `2^20` the prover holds about 790
bytes per cube entry, so `2^27` is roughly 106 GB and `2^28` would not fit. Nothing in the protocol changes at
those sizes -- `s` is a `u32` on the wire and `m` a `usize`, so the representable ceiling is `2^63` and the
practical one is memory.

Note: **single-threaded only**. The reference implementation ships a multicore
feature that would make the numbers incomparable.

## Reporting rule

If a threshold is missed, say so plainly: "N times slower than the paper, bottleneck
in X". Do not change the measurement method to make the number look better.

Every published number must carry its environment: the pinned toolchain version
(`rust-toolchain.toml`), the CPU model, and confirmation that the run was
single-threaded with `-C target-cpu=native` (`.cargo/config.toml`). Without those
three, a timing is not reproducible and should not be quoted.

## Provenance of a number (why the environment line is not enough)

A timing is only evidence if a third party can obtain it again. An agent or a person can
both produce a real measurement and produce a plausible-looking one; the outputs are
indistinguishable, so no number is accepted on the authority of whoever wrote it. Every
published number therefore ships with:

1. the exact command, and the commit hash it was run at;
2. the in-repo harness that produced it (a benchmark or an `#[ignore]` test that prints,
   so `git checkout <hash> && <command>` reproduces it);
3. N >= 5 runs, reported as median and spread, not a single best run;
4. the three environment items above.

Corollary, and the reason this section exists: **a fast number from a semantically wrong
implementation is still wrong, and measuring it more carefully does not help.** Timing
never validates correctness; the unit, tamper and differential layers do. Report the
number only after those layers are green at the same commit.

## A measurement test has to survive the editor's button

An `#[ignore]`d test that prints numbers is run in practice from two places: the command in this
file, and the "run this test" lens of an editor. The second one passes `--include-ignored --exact`
and **not** `--release`, so the file is asked to measure in a debug build. Three ways to answer, and
only one of them is acceptable:

| in a debug build | what the editor shows | verdict |
|---|---|---|
| run the full size | a test that never finishes | no |
| `panic!("run this under --release")` | a red cross in 0.02 s, which reads as "this test is broken" | no -- measured twice, `tests/numbers.rs` and `difftest/tests/boundary.rs` |
| measure a smaller size, one run, and say so | a green test in seconds, with a line that the numbers are not the recorded ones | **yes** |

The rule: **shrink and label, never refuse.** A refusal is correct about the measurement and wrong about
the person reading it -- and a guard that produces a red cross on a button that can never pass is a guard
that gets deleted. The release path keeps the recorded size and the N >= 5 rule; the debug path is a smoke
run whose only job is to prove the harness still runs.

This is checked in review, not by the gate: `scripts/check.py` runs the bench targets, which is where the
numbers that *must* hold live; the `#[ignore]`d measurements carry no assertions that the gate depends on.

