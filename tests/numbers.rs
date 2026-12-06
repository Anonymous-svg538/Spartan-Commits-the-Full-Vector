//! The `2^20` numbers of `docs/acceptance.md` layer 4, measured rather than assumed.
//!
//! Thresholds, copied from that table (the paper's values with a 2x tolerance):
//!
//! | quantity | paper (NIZK tier) | limit here |
//! |---|---|---|
//! | prover   | 4.5 s             | 9 s        |
//! | proof    | ~48 KB            | 96 KB      |
//! | verifier | O(n)              | no sublinear claim |
//!
//! What is asserted and what is only printed: the proof-size limit and the byte-length identity are
//! asserted; the prover time is printed with its ratio and **not** asserted. That was decided when
//! the prover was 2.4x the paper -- an assertion against 9 s would have been permanently red -- and
//! it has been kept since the prover came in at 0.86x, because a wall-clock bound on an unknown
//! machine measures the machine. What that costs is stated plainly: **a regression in speed is not
//! caught here**, only by reading the printed line.
//!
//! The same two assertions run in `benches/snark.rs`, which `scripts/check.py` runs on every change
//! and which reaches `2^20` in six seconds; so the property is gated there. This file adds what the
//! bench does not do: five runs with a median and a range, which is what `docs/acceptance.md`'s
//! "Provenance of a number" requires before a number goes in the table, and the exact command that
//! rule names. It is a measurement harness wearing a test's clothes, because that is how a Rust
//! binary gets `--ignored` and `--nocapture` for free.
//!
//! # Two scales, one file
//!
//! A release build measures the recorded row: `2^20`, five runs, about 21 s.
//!
//! A debug build cannot: one `2^20` proof takes about eight minutes unoptimized (the measured `2^15`
//! debug run is 14.9 s, and this is 32 times the work), so five runs would sit for over half an hour
//! with libtest's "has been running for over 60 seconds" as the only signal. Refusing to start is
//! honest about the measurement but wrong for the button: an editor's "run this test" runs
//! `cargo test` without `--release`, and a red cross there reads as a broken test rather than as a
//! wrong build. So a debug build runs once at `2^12` -- the same code path, three orders of
//! magnitude smaller -- and its output says what it did. What it still asserts is the part that does
//! not depend on scale: `byte_len` predicts `to_bytes`.
//!
//! ```text
//! cargo test --release --test numbers -- --ignored --nocapture
//! ```
//!
//! Two caveats for whoever compares these numbers with the paper. The paper's instance has 10
//! public inputs; this crate's layout requires `|io| + 1` to be a power of two, so 10 would be
//! zero-padded to 15, and the count enters neither the proof size nor the prover cost measured here,
//! which is why the fixture keeps its single public entry. And the paper's timing comes from an
//! Intel i7-1065G7 (Ice Lake, 4 cores / 8 threads, 1.3 GHz base, 3.9 GHz turbo, 8 MB L3, 15 W -- a
//! 2019 ultrabook part), so a 2x tolerance is a cross-machine comparison, not a like-for-like one.

use std::time::Instant;

use spartan_v1::protocol::{encode, prove, verify};
use spartan_v1::test_support::chain_instance;

const M: usize = 1 << 20;
const RUNS: usize = 5;

/// What a debug build runs instead: about 1.9 s, one run, no claim about the paper.
const M_DEBUG: usize = 1 << 12;

const PAPER_PROVER_MS: u128 = 4_500;
const PAPER_VERIFIER_MS: u128 = 366;
const PAPER_PROOF_BYTES: usize = 48 * 1024;
const TOLERANCE: u128 = 2;

#[test]
#[ignore = "debug: `cargo test --test numbers -- --ignored --nocapture` (one 2^12 smoke proof, labeled); release numbers: `cargo test --release --test numbers -- --ignored --nocapture` (2^20, five runs, about 25 s)"]
fn the_2_20_numbers() {
    let release = !cfg!(debug_assertions);
    let (m, runs) = if release { (M, RUNS) } else { (M_DEBUG, 1) };

    let (inst, w) = chain_instance(2, m);
    let pp = encode(&inst);

    let mut prover_ms = Vec::with_capacity(runs);
    let mut verifier_ms = Vec::with_capacity(runs);
    let mut bytes = 0;

    for run in 1..=runs {
        let t0 = Instant::now();
        let proof = prove(&pp, &inst, &w).expect("the fixture satisfies its instance");
        prover_ms.push(t0.elapsed().as_millis());

        let t1 = Instant::now();
        verify(&pp, &inst, &proof).expect("an honest proof verifies");
        verifier_ms.push(t1.elapsed().as_millis());

        bytes = proof.byte_len();
        assert_eq!(
            bytes,
            proof.to_bytes().len(),
            "byte_len must predict to_bytes"
        );
        eprintln!(
            "run {run}: prover {} ms, verifier {} ms, {bytes} B",
            prover_ms[run - 1],
            verifier_ms[run - 1]
        );
    }

    if !release {
        eprintln!(
            "smoke run: debug build, m = 2^{}, {runs} run -- this is not the recorded row.",
            inst.shape.num_vars.trailing_zeros()
        );
        eprintln!(
            "the row itself needs a release build: `cargo test --release --test numbers -- --ignored --nocapture` (about 25 s)."
        );
        return;
    }

    let size_limit = PAPER_PROOF_BYTES * TOLERANCE as usize;
    assert!(
        bytes <= size_limit,
        "proof is {bytes} B, above the {size_limit} B limit (paper {PAPER_PROOF_BYTES} B, 2x)"
    );

    let (prover_median, prover_lo, prover_hi) = median_and_range(&mut prover_ms);
    let (verifier_median, verifier_lo, verifier_hi) = median_and_range(&mut verifier_ms);
    let time_limit = PAPER_PROVER_MS * TOLERANCE;

    eprintln!(
        "instance: m = 2^{}, |io| = {}",
        inst.shape.num_vars.trailing_zeros(),
        inst.shape.num_io
    );
    eprintln!(
        "env:      {}/{}, cpu: {}, single-threaded, -C target-cpu=native (`.cargo/config.toml`)",
        std::env::consts::OS,
        std::env::consts::ARCH,
        std::env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_| "unknown".into())
    );
    eprintln!(
        "proof:    {bytes} B (paper {PAPER_PROOF_BYTES} B, {:.2}x, limit {size_limit} B)",
        bytes as f64 / PAPER_PROOF_BYTES as f64
    );
    eprintln!(
        "prover:   median {prover_median} ms [{prover_lo}, {prover_hi}] over {RUNS} runs (paper {PAPER_PROVER_MS} ms, {:.2}x, limit {time_limit} ms)",
        prover_median as f64 / PAPER_PROVER_MS as f64
    );
    eprintln!(
        "verifier: median {verifier_median} ms [{verifier_lo}, {verifier_hi}] (paper {PAPER_VERIFIER_MS} ms, {:.2}x)",
        verifier_median as f64 / PAPER_VERIFIER_MS as f64
    );
    eprintln!("no time budget for the verifier in docs/acceptance.md: the requirement is O(n).");
    // The ratios above are against the paper, i.e. cross-machine. `difftest` holds the same-machine
    // comparison against the pinned upstream, which is the one that separates this crate's cost from
    // the paper's hardware: `same_machine_timing_at_2_20`.
    eprintln!(
        "same machine, against upstream: difftest/tests/diff.rs::same_machine_timing_at_2_20"
    );
    if prover_median <= time_limit {
        eprintln!("prover time is within the 2x tolerance");
    } else {
        eprintln!(
            "prover time is OVER the 2x tolerance; the stage split and the two recorded divergences (variable-time MSM, this crate's own field arithmetic) are in docs/divergences.md 3-4"
        );
    }
}

/// Sorts in place and returns (median, min, max).
fn median_and_range(xs: &mut [u128]) -> (u128, u128, u128) {
    xs.sort_unstable();
    (xs[xs.len() / 2], xs[0], xs[xs.len() - 1])
}
