//! End-to-end scaling: prover time, verifier time and proof bytes, for `m = 2^14 ... 2^20`.
//!
//! `harness = false`, so this is a plain program: `cargo bench --bench snark` runs it and prints a
//! table. One measurement per size, no warm-up and no repetitions -- these numbers exist to be
//! compared with the paper's §9 row, not to resolve differences of a few percent.
//!
//! Single-threaded by construction: the crate depends on nothing that spawns threads.
//!
//! Two things are asserted here, and they are the reason this file is in the gate rather than being
//! a table nobody runs: that `byte_len` predicts `to_bytes` at every size, and that the `2^20` proof
//! stays under the size bound `docs/acceptance.md` layer 4 grades. The bound is paper-relative
//! (`PROOF_LIMIT_BYTES`), so it does not depend on the machine -- unlike a time bound, which is why
//! the timings below are printed and not asserted.

use std::time::Instant;

use spartan_v1::pcs::hyrax;
use spartan_v1::protocol::{encode, prove, verify};
use spartan_v1::test_support::chain_instance;

/// The paper's `2^20` proof is 48,352 B; `docs/acceptance.md` layer 4 allows twice that. The bound is
/// only checked at `2^20`, the row that table grades.
const PROOF_LIMIT_BYTES: usize = 96 * 1024;

fn main() {
    // Column widths are minimums: `m` reaches 7 characters at 2^20, so its cell is 7 wide.
    // `bytes/Z` is the proof size divided by `|Z| = m`, which is what shrinks as the commitment is
    // amortized over more entries.
    println!(
        "{:>7} {:>9} {:>12} {:>12} {:>12} {:>12}",
        "m", "layout", "prover", "verifier", "proof bytes", "bytes/Z"
    );
    for s in [14u32, 16, 18, 20] {
        let m = 1usize << s;
        let (inst, w) = chain_instance(2, m);
        let pp = encode(&inst);
        let (rows, cols) = hyrax::shape_of(inst.shape.num_vars);

        let t0 = Instant::now();
        let proof = prove(&pp, &inst, &w).expect("the fixture satisfies its instance");
        let prover = t0.elapsed();

        let t1 = Instant::now();
        verify(&pp, &inst, &proof).expect("an honest proof verifies");
        let verifier = t1.elapsed();

        let bytes = proof.byte_len();
        assert_eq!(
            bytes,
            proof.to_bytes().len(),
            "byte_len must predict to_bytes"
        );
        if s == 20 {
            assert!(
                bytes <= PROOF_LIMIT_BYTES,
                "proof is {bytes} B, over the {PROOF_LIMIT_BYTES} B bound docs/acceptance.md grades at 2^20"
            );
        }
        println!(
            "{:>7} {:>9} {:>12} {:>12} {:>12} {:>12.2}",
            m,
            format!("{rows}x{cols}"),
            format!("{:.2?}", prover),
            format!("{:.2?}", verifier),
            bytes,
            bytes as f64 / m as f64
        );
    }
}
