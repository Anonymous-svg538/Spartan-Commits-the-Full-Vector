//! The two padding asymmetries, measured side by side.
//!
//! The two implementations pad different things:
//!
//! - **this crate** pads the public block: `(io, 1)` is rounded up to a power of two (`Shape::for_circuit`),
//!   and `m = next_pow2(2^l + |w|)` follows. The witness never has to be a power of two long.
//! - **upstream** pads the witness: `R1CSShape::new` asserts `num_vars` is a power of two, and its `z` then
//!   pads the `(1, io)` half with zeros up to `|w|`, so `|Z| = 2 * next_pow2(|w|)`. That is the paper's
//!   closed-form layout (`docs/divergences.md` entry 1): commit `w~`, the multilinear extension of the
//!   witness, and let the verifier rebuild `Z(r_y) = (1 - r_y[0]) * w~(r_y[1..]) + r_y[0] * (io,1)~(r_y[1..])`.
//!   (As printed on the paper's page numbered 19; Definition 2.2's `z = (io, 1, w)` ordering would put the
//!   two terms the other way round, and upstream follows the printed form by laying its `z` out as
//!   `(vars, 1, inputs)`.)
//!
//! The paper's notation, which the rows follow: `Z = (io, 1, w)` (Definition 2.2 writes `z`, Section 4
//! writes `Z`), `m = |Z| = 2^s`, and the Section 5.1 WLOG `|w| = |io| + 1` with `|w|` a power of two.
//! Under the WLOG there is nothing to pad: the two layouts agree at `|Z| = 2|w|` and `m = 2|w|`. The
//! experiments below break the WLOG one entry at a time, and the two layouts stop agreeing.
//!
//! A circuit can therefore sit on the boundary of one layout and not the other, in both directions. Two
//! experiments, each a before/after pair, each circuit measured in both implementations. `|io|` is the number
//! of public entries and `|w|` the number of private variables -- the paper's own counts, which is what each
//! layout pads:
//!
//! **1. the public block crosses its boundary** (`|w|` fixed, `|io|` grows by one): `2^l = next_pow2(|io| + 1)`
//! jumps from 4 to 8, `2^l + |w|` crosses `2^18`, and only this crate notices.
//!
//! **2. the witness crosses its boundary** (`|io|` fixed, `|w|` grows by one): this crate doubles at
//! `|w| = 2^18 - 1` because the public block already spent slots, while upstream -- which has already rounded
//! `|w|` up to `2^18` -- does not; one entry later the roles reverse.
//!
//! The fixtures differ -- this crate's `z[r] * 1 = z[r]` against upstream's synthetic generator -- so the
//! numbers compare implementations at a scale, not one circuit. Same caveat as `same_machine_timing_at_2_20`.
//!
//! The row prints the circuit's own counts (`|(io,1)|`, `|w|`), then each side's padded form -- `2^l` (the public
//! block, this crate) and `2^t` (the witness, upstream) -- and both totals under one symbol, `|Z|`: each side's
//! committed-vector length, which the two layouts define their own way (`m` for this crate, `2 * 2^t` upstream).
//! The two `|Z|` columns agree exactly where the two layouts agree.
//!
//! ```text
//! cargo test --manifest-path difftest/Cargo.toml --release --test boundary -- --ignored --nocapture
//! ```

use merlin::Transcript;
use ref_spartan::{Instance as RefInstance, NIZKGens, NIZK};
use spartan_v1::field::F;
use spartan_v1::protocol::{encode, prove, verify};
use spartan_v1::r1cs::{Instance, Shape, TripletMat};
use std::time::Instant;

/// A distinct field element per index, so the witness and the public block are dense and non-constant. A
/// vartime MSM skips zero windows, so a sparse scalar would time the benchmark instead of the layout.
fn rand_at(i: usize) -> F {
    let mut x = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5DEE_CE66_D1F7_ABCD;
    let mut b = [0u8; 64];
    for chunk in b.chunks_mut(8) {
        x ^= x >> 30;
        x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x ^= x >> 27;
        x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^= x >> 31;
        chunk.copy_from_slice(&x.to_le_bytes());
    }
    F::from_wide(b)
}

/// `z[r] * 1 = z[r]` in every row, so any assignment satisfies the instance and the tables are dense.
fn dense(num_io: usize, w_real: usize) -> (Instance, Vec<F>) {
    let shape = Shape::for_circuit(num_io, w_real, 1 << 20);
    let m = shape.num_vars;
    let one = F::from_u64(1);
    let konst = shape.num_io; // where the constant 1 sits in z
    let a: Vec<(usize, usize, F)> = (0..m).map(|r| (r, r, one)).collect();
    let b: Vec<(usize, usize, F)> = (0..m).map(|r| (r, konst, one)).collect();
    let c: Vec<(usize, usize, F)> = (0..m).map(|r| (r, r, one)).collect();

    let io: Vec<F> = (0..shape.num_io).map(rand_at).collect();
    let w: Vec<F> = (100..100 + m - shape.num_io - 1).map(rand_at).collect();
    let inst = Instance::new(
        shape,
        TripletMat::new(m, &a),
        TripletMat::new(m, &b),
        TripletMat::new(m, &c),
        io,
    );
    (inst, w)
}

fn median(mut xs: Vec<u128>) -> u128 {
    xs.sort_unstable();
    xs[xs.len() / 2]
}

/// This crate on a circuit with `num_io` public entries and `w_len` private variables.
fn ours(num_io: usize, w_len: usize, runs: usize) -> (usize, usize, u128, u128, usize) {
    let (inst, w) = dense(num_io, w_len);
    let pp = encode(&inst);
    let (mut tp, mut tv) = (vec![], vec![]);
    let mut bytes = 0;
    for _ in 0..runs {
        let t = Instant::now();
        let p = prove(&pp, &inst, &w).expect("honest");
        tp.push(t.elapsed().as_millis());
        let t = Instant::now();
        verify(&pp, &inst, &p).expect("honest");
        tv.push(t.elapsed().as_millis());
        bytes = p.byte_len();
    }
    (
        inst.shape.num_io,
        inst.shape.num_vars,
        median(tp),
        median(tv),
        bytes,
    )
}

/// Upstream on the same circuit. It cannot take `w_len` directly: `num_vars` must already be a power of two,
/// which is exactly its witness padding.
fn upstream(w_len: usize, num_io: usize) -> (usize, usize, u128, u128, usize) {
    let n = w_len.next_power_of_two();
    let (inst, vars, inputs) = RefInstance::produce_synthetic_r1cs(n, n, num_io);
    let gens = NIZKGens::new(n, n, num_io);
    let t = Instant::now();
    let mut tr = Transcript::new(b"difftest/boundary");
    let p = NIZK::prove(&inst, vars, &inputs, &gens, &mut tr);
    let prove_ms = t.elapsed().as_millis();
    let t = Instant::now();
    let mut tr = Transcript::new(b"difftest/boundary");
    let ok = p.verify(&inst, &inputs, &mut tr, &gens);
    let verify_ms = t.elapsed().as_millis();
    assert!(ok.is_ok(), "upstream's own proof must verify: {ok:?}");
    (
        n,
        n * 2,
        prove_ms,
        verify_ms,
        bincode::serialize(&p).unwrap().len(),
    )
}

fn row(label: &str, num_io: usize, w_len: usize, runs: usize) {
    let (io, m, p_ms, v_ms, bytes) = ours(num_io, w_len, runs);
    let (w_pad, z, up_ms, up_v_ms, up_bytes) = upstream(w_len, num_io);
    let blk = num_io + 1; // the circuit's own public block: |(io, 1)|
    let l = io + 1; // ours: that block padded to 2^l
    println!(
        "{label:<12} |(io,1)|={blk:<3} |w|={w_len:<8}   ours 2^l={l:<2} |Z|={m:<8} {p_ms:>5}ms {v_ms:>4}ms {bytes:>6}B   \
         upstream 2^t={w_pad:<8} |Z|={z:<8} {up_ms:>5}ms {up_v_ms:>4}ms {up_bytes:>6}B"
    );
}

#[test]
#[ignore = "debug: `cargo test --manifest-path difftest/Cargo.toml --test boundary -- --ignored --nocapture` (2^10 smoke, one run, labeled); 2^18 numbers: `cargo test --manifest-path difftest/Cargo.toml --release --test boundary -- --ignored --nocapture` (about 65 s)"]
fn the_two_boundaries() {
    // A debug build measures 2^10 and says so; it must not refuse, because an editor's "run this test"
    // passes `--include-ignored` without `--release` (`docs/acceptance.md`).
    // `BOUNDARY_SCALE` overrides the scale: a release build with `BOUNDARY_SCALE=10` measures the
    // cheap scale with release timings, which is how the README's 2^10 rows were produced.
    let debug = cfg!(debug_assertions);
    let s = std::env::var("BOUNDARY_SCALE")
        .ok()
        .and_then(|v| v.parse::<u32>().ok())
        .unwrap_or(if debug { 10 } else { 18 });
    let runs = if debug { 1 } else { 3 };
    let base = 1usize << s;
    if debug {
        println!("smoke run: debug build, |w| around 2^{s}, one run per row.");
    }
    println!(
        "Z = (io, 1, w), m = |Z| = 2^s. Under the paper's Section 5.1 WLOG (|w| = |io| + 1, a power of two) both layouts commit |Z| = 2|w| and nothing gets padded; these experiments break the WLOG one entry at a time -- ours pads the public block to 2^l, upstream pads the witness to 2^t (t = ceil(log2 |w|)), so |Z| = next_pow2(2^l + |w|) here and 2 * 2^t there."
    );

    println!("\n-- 1. the public block crosses its boundary: |w| = 2^{s} - 4, |io| grows by one --");
    for io in [2usize, 3, 4] {
        row(&format!("|io|={io}"), io, base - 4, runs);
    }

    println!("\n-- 2. the witness crosses its boundary: |io| = 1, |w| grows by one --");
    for v in [base - 2, base - 1, base, base + 1] {
        let d = v as i64 - base as i64;
        row(&format!("|w|=2^{s}{d:+}"), 1, v, runs);
    }
}
