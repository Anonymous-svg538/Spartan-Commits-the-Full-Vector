//! Does the prover-time gap against upstream grow with the cube size?
//!
//! One harness, one machine, four scales (2^14 … 2^20), the same two entry points the layer-3
//! timing test uses: this crate's `prove`/`verify` on the chain fixture, upstream's
//! `NIZK::prove`/`verify` on its synthetic generator. What the ratio does across the four rows is
//! the measurement; what it means is in the report, not here.
//!
//! Two honest limits, both inherited from `diff.rs`:
//!
//! - the two sides do not run the same circuit. Upstream exposes no way to hand it a matrix, so it
//!   gets `produce_synthetic_r1cs` and this crate gets `chain_instance`; non-zeros per row differ.
//! - one run per size. A median would need three, which multiplies the 2^20 row by three; the
//!   report says "one run" where it quotes these numbers.
//!
//! ```text
//! cargo test --manifest-path difftest/Cargo.toml --release --test scaling -- --ignored --nocapture
//! ```

use ref_spartan::{Instance as RefInstance, NIZKGens, NIZK};
use spartan_v1::protocol::{prove, verify};
use spartan_v1::test_support::chain_instance;

/// Runtime of one closure, in seconds.
fn timed<T>(f: impl FnOnce() -> T) -> (T, f64) {
    let t = std::time::Instant::now();
    let out = f();
    (out, t.elapsed().as_secs_f64())
}

#[test]
#[ignore = "release only: `cargo test --manifest-path difftest/Cargo.toml --release --test scaling -- --ignored --nocapture` (2^20 row, about 25 s and 900 MB)"]
fn prover_and_verifier_ratio_across_four_scales() {
    println!(
        "\n{:>6} | {:>10} {:>10} {:>7} | {:>10} {:>10} {:>7} | {:>9} {:>9}",
        "cube", "ours ms", "theirs ms", "ratio", "ours ver", "their ver", "ratio", "ours B", "their B"
    );
    println!("{}", "-".repeat(96));

    let mut rows: Vec<(u32, f64, f64, f64, usize, usize)> = Vec::new();

    for s in [14u32, 16, 18, 19, 20, 22] {
        let m = 1usize << s;

        let (inst, w) = chain_instance(2, m);
        let (proof, ours_prove) = timed(|| prove(&inst, &w).expect("honest witness"));
        let (ok, ours_verify) = timed(|| verify(&inst, &proof).is_ok());
        assert!(ok, "this crate's own proof must verify before its time means anything");
        let ours_bytes = proof.byte_len();

        let (ref_inst, ref_vars, ref_inputs) = RefInstance::produce_synthetic_r1cs(m, m, 10);
        let gens = NIZKGens::new(m, m, 10);
        let (their_proof, theirs_prove) = timed(|| {
            let mut t = merlin::Transcript::new(b"difftest/scaling");
            NIZK::prove(&ref_inst, ref_vars, &ref_inputs, &gens, &mut t)
        });
        let (their_ok, theirs_verify) = timed(|| {
            let mut t = merlin::Transcript::new(b"difftest/scaling");
            their_proof.verify(&ref_inst, &ref_inputs, &mut t, &gens).is_ok()
        });
        assert!(their_ok, "upstream's own proof must verify before its time means anything");
        let their_bytes = bincode::serialize(&their_proof)
            .expect("upstream's proof derives Serialize")
            .len();

        let rp = ours_prove / theirs_prove;
        let rv = ours_verify / theirs_verify;
        println!(
            "2^{:<4} | {:>10.1} {:>10.1} {:>6.2}x | {:>10.1} {:>10.1} {:>6.2}x | {:>9} {:>9}",
            s,
            ours_prove * 1000.0,
            theirs_prove * 1000.0,
            rp,
            ours_verify * 1000.0,
            theirs_verify * 1000.0,
            rv,
            ours_bytes,
            their_bytes
        );
        rows.push((s, ours_prove, theirs_prove, rp, ours_bytes, their_bytes));
    }

    println!("\nratio trend (ours/theirs, prover):");
    for (s, _, _, rp, _, _) in &rows {
        println!("  2^{:<2} -> {:.2}x", s, rp);
    }
    let first = rows.first().map(|r| r.3).unwrap_or(f64::NAN);
    let last = rows.last().map(|r| r.3).unwrap_or(f64::NAN);
    println!(
        "  {:.2}x -> {:.2}x: the gap {} with size",
        first,
        last,
        if last > first + 0.05 {
            "widens"
        } else if last < first - 0.05 {
            "narrows"
        } else {
            "stays flat"
        }
    );
}
