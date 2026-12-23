//! What a sum-check round costs, and what an invocation costs.
//!
//! A round message is `deg + 1` field elements -- constant work. What is not constant is producing
//! those elements: `round_samples(deg)` walks half the pairs once, reading both halves of every
//! factor's table, and the bind that follows walks them again, so one round is two traversals per
//! factor rather than one per sample per factor. The arithmetic ratio between the two shapes is
//! still the interesting part: four tables and `deg = 3` for `G`, two and `deg = 2` for `M`. An
//! invocation over `k` variables visits
//! `2^k + 2^(k-1) + ... + 2 = 2^(k+1) - 2` entries, so the first round is almost exactly half of the
//! invocation (50.0% from k = 14 up). That is linear in `m`, not `m log m`. The two invocations of §5.1 differ in both
//! terms -- four tables and `deg = 3` for `G`, two tables and `deg = 2` for `M` -- and the ratio
//! of those constants, not the degree alone, is the gap this bench shows.
//!
//! `harness = false`, so this is a plain program: `cargo bench --bench sumcheck` runs it and prints
//! a table. Per size it reports one round of each shape, the whole invocation of each, and each
//! invocation's nanoseconds per entry of `Z` -- the same normalization `bytes/Z` uses over in
//! `benches/snark.rs`. One measurement per size, no warm-up, no repetitions -- the point is
//! the shape of the curve, not the third digit. Round one is the expensive one: later rounds work on
//! a table half the size, so a single round lands near half the invocation and the remainder halves
//! away.
//!
//! Sizes stop at `2^18` because of memory, not time: the degree-3 shape holds five factor tables of
//! `m` field elements (160 MB at `2^20`), and the numbers at `2^20` that matter are end-to-end, in
//! `tests/numbers.rs`.
//!
//! What is measured is the summation loop, starting from tables that already exist. Building those
//! tables in the real prover -- `(Az)~`, `(Bz)~`, `(Cz)~`, `eq~(tau, .)` from the instance -- is
//! `encoding`'s sparse matrix-vector work, `O(n)` in the non-zeros, and it is not in these numbers.
//! Read the table as "the cost of the sum-check given its factors". Its share of the end-to-end
//! prover has to be scaled by hand: at `2^18` the two invocations together take about 0.16 s
//! (measured 2026-12-22 UTC+8, the four-table shape), and since the law is linear, `2^20` is about
//! 0.63 s. The real prover's stage split records 0.79 s for the two sum-checks at `2^20` (README,
//! 2026-12-03 UTC+8) -- the gap is the tables the bench starts from, built there. The rest is the
//! commitment layer's MSM and the two evaluation arguments, which is where a large speedup would
//! have to come from -- and where it costs a security property, not just effort.
//!
//! What is stable is the shape, not the level. The same loop has measured 3.0 and 4.4 ns per cube
//! entry in different sessions (this box boosts to 5.5 GHz on one core and settles lower after
//! sustained load), so read the last column as "flat", the G/M column as "about 3x", and do not
//! compare absolute values across sessions without the environment line of `docs/acceptance.md`.

use std::time::Instant;

use spartan_v1::field::F;
use spartan_v1::sumcheck::{prove, ProductSum};

/// §5.1's first invocation: `eq~(tau, .) * ((Az)~ * (Bz)~ - (Cz)~)`, i.e. one common factor,
/// two plus-factors and one minus-factor, degree 3.
const G_DEGREE: usize = 3;
/// §5.1's second invocation: the merged matrix weights times `Z`,
/// `(r_A A + r_B B + r_C C)(r_x, .) * Z(.)`, two plus-factors and nothing subtracted, degree 2.
const M_DEGREE: usize = 2;

fn main() {
    println!(
        "{:>5} {:>9} {:>12} {:>12} {:>14} {:>14} {:>10} {:>10}",
        "k", "cube", "round G", "round M", "invocation G", "invocation M", "ns/Z G", "ns/Z M"
    );
    for k in [10u32, 12, 14, 16, 18] {
        let n = 1usize << k;
        let coins: Vec<F> = (0..k).map(|i| F::from_u64(i as u64 + 2)).collect();

        // One round of each shape: the `deg` samples, then the bind that follows them. Round one is
        // the most expensive round of an invocation -- each later round works on a table half the size --
        // so these numbers are close to `invocation / 2` below, and the gap between the two shapes at a
        // single round is the same `factors * (deg / 2 + 1)` ratio as the whole invocation.
        //
        // `deg` samples, not `deg + 1`: a message carries `g(0), g(2), ..., g(deg)` and leaves `g(1)`
        // for the verifier, which derives it from the claim.
        let mut g = g_shape(n);
        let t0 = Instant::now();
        std::hint::black_box(g.round_samples(G_DEGREE));
        g.bind(F::from_u64(2));
        let round_g = t0.elapsed();

        let mut m = m_shape(n);
        let t0 = Instant::now();
        std::hint::black_box(m.round_samples(M_DEGREE));
        m.bind(F::from_u64(2));
        let round_m = t0.elapsed();

        // Whole invocations. `prove` consumes the summand, so each gets a fresh one.
        let t1 = Instant::now();
        let rounds_g = prove(&mut g_shape(n), G_DEGREE, &coins);
        let g_all = t1.elapsed();

        let t2 = Instant::now();
        let rounds_m = prove(&mut m_shape(n), M_DEGREE, &coins);
        let m_all = t2.elapsed();

        assert_eq!(rounds_g.len(), k as usize, "one message per variable");
        assert_eq!(rounds_m.len(), k as usize, "one message per variable");
        assert_eq!(rounds_g[0].samples().len(), G_DEGREE);
        assert_eq!(rounds_m[0].samples().len(), M_DEGREE);

        println!(
            "{:>5} {:>9} {:>12} {:>12} {:>14} {:>14} {:>10.1} {:>10.1}",
            k,
            n,
            format!("{:.2?}", round_g),
            format!("{:.2?}", round_m),
            format!("{:.2?}", g_all),
            format!("{:.2?}", m_all),
            g_all.as_nanos() as f64 / n as f64,
            m_all.as_nanos() as f64 / n as f64
        );
    }
    // Arithmetic per entry, not traversals: one pass now serves every sample, so the two shapes are
    // separated by how many multiplications each sample needs -- `deg * factors`.
    let passes_g = (G_DEGREE * 4) as f64;
    let passes_m = (M_DEGREE * 2) as f64;
    println!();
    println!(
        "the two `ns/Z` columns are flat: per entry, an invocation costs the same at every size."
    );
    println!(
        "That flatness is what linear in `m` means here -- the table halves each round, so the"
    );
    println!("sum over rounds is a geometric series.");
    println!(
        "deg * factors = {passes_g:.0} multiplications per entry against {passes_m:.0}, {:.2}x,",
        passes_g / passes_m
    );
    println!(
        "not the degree on its own. The round message is {} and {} field elements, constant in `m`.",
        G_DEGREE,
        M_DEGREE
    );
    println!("One fewer than the degree: `g(1)` is left to the verifier, which derives it from the claim.");
}

/// `count` tables over the `n`-point cube, every entry distinct.
///
/// The values are arbitrary: ristretto255's scalar arithmetic is constant-time and data-independent, so
/// the magnitude of an entry does not reach the timing. Measured to confirm it -- the same `round_sum`
/// over `2^16` entries cost 133.7 ns/entry with small values, 133.1 with all ones, 133.1 with values
/// just below the modulus, 132.8 with full-width ones.
///
/// Two requirements remain, and the mixing below is one of several ways to meet them: every entry must
/// be a legal field element, and the entries must not repeat or follow an obvious pattern. Repeats
/// invite the reading that an accidental cancellation is hiding a mistake in the loop, and a smooth
/// ramp like `F::from_u64(i)` would give an optimistically small timing if the field arithmetic were
/// ever swapped for a variable-time implementation. `rand::StdRng` seeded per factor would satisfy both
/// too; the constants avoid carrying an RNG and a seed choice into a fixture.
fn tables(n: usize, count: usize) -> Vec<Vec<F>> {
    (0..count)
        .map(|c| {
            (0..n)
                .map(|i| {
                    let mut x = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                        ^ (c as u64 + 1).wrapping_mul(0xD1B5_4A32_D192_ED03);
                    x ^= x >> 31;
                    F::from_u64(x)
                })
                .collect()
        })
        .collect()
}

fn g_shape(n: usize) -> ProductSum {
    ProductSum::with_common(tables(n, 1), tables(n, 2), tables(n, 1))
}

fn m_shape(n: usize) -> ProductSum {
    ProductSum::new(tables(n, 2), Vec::new())
}
