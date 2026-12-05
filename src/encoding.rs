//! How an R1CS instance becomes one polynomial: G, of degree 3 in s = log m variables, whose sum
//! over the boolean cube is 0 exactly when the instance is satisfied. That single equivalence is
//! what lets sum-check -- which can only verify a sum over a cube -- decide an arbitrary
//! constraint system. Theorem 4.1, printed p. 16. This is the mathematical core of the
//! implementation.
//!
//! The construction: G(x) = F_io~(x) * eq~(tau, x), where F_io~(x) = A(x)B(x) - C(x) is the MLE
//! of the per-row product; `tau` is a random point that collapses "all m rows hold" into "one
//! random linear combination vanishes", and `eq` is the MLE of the delta function from `mle`
//! (§2.3, printed p. 10).
//!
//! Paper: Theorem 4.1 (printed p. 16) and the proof of it (printed pp. 16-18).
//!
//! G_{io,tau}(x) = F_io~(x) * eq~(tau, x)
//! F_io~(x)      = (Az)~(x) * (Bz)~(x) - (Cz)~(x)
//! (Az)~(x)      = sum_{y in {0,1}^s} A~(x, y) * Z~(y)          (likewise for B and C)
//! where `Z = (io, 1, w)`; `M~`, with `M` standing for `A`, `B` or `C`, is the MLE of that
//! matrix, `M~(x, y) = sum_{i,j} M(i,j) eq~(i,x) eq~(j,y)`. The tilde marks the multilinear
//! extension of the cube table named inside the parentheses, so `(Az)~(x)` is what
//! `mle::eval(&az, x)` computes.
//!
//! The paper writes the same three quantities with an overbar, `A-bar(r_x)` and so on (§5.1,
//! printed p. 19): a bar for a vector's MLE, a tilde for a matrix's. Substituting the
//! dot-product form of §2.3 (printed p. 10) for `Z~(y)` then collapses the double sum,
//! `sum_y A~(x, y) Z~(y) = sum_i eq~(i,x) (A z)_i`, which is why one evaluation costs O(n)
//! and never O(m^2), the figure the paper quotes at printed p. 21.
//!
//! Consequences used everywhere downstream:
//!   - `G` has s variables, not 2s: both matrix indices collapse into one cube. Degree 3 (two
//!     factors of x from `A(x) * B(x)`, one from `eq~(tau, x)`);
//!   - on the cube, `G` equals `((A z)_i (B z)_i - (C z)_i) * eq~(tau, i)` pointwise, so the
//!     prover's table costs O(n + m);
//!   - the verifier never computes `G`; it takes `v_A, v_B, v_C` from the prover and checks
//!     `G(r_x) = (v_A v_B - v_C) eq~(r_x, tau)` against the sum-check claim.
//!
//! Common mistake this module guards against: `G` is degree 3, so
//! `mle::eval(g_cube(..), r)` is the multilinear extension of the cube values, not
//! `G(r)`. They agree on the cube and differ off it. Use [`g_eval`] for a point, and
//! `g_cube` only as the table the sum-check runs over (with ell = 3, binding as rounds
//! advance).
//!
//! API:
//!   `g_cube(inst, z, tau) -> Vec<F>`   the cube table of G, O(n + m), prover side
//!   `g_eval(inst, z, rx, tau) -> F`    the closed form at a point      [tests / cross-check]
//!   `combine(...) -> F`                the random linear combination (Lemma 5.1, p. 19)

use crate::field::F;
use crate::mle;
use crate::r1cs::Instance;

pub const PAPER_REF: &str = "Theorem 4.1 (printed p. 16); Lemma 5.1 (printed p. 19)";

/// The cube table of `G_{io,tau}`, indexed by `x in {0,1}^s` in big-endian order.
///
/// `G(i) = ((A z)_i (B z)_i - (C z)_i) * eq~(tau, i)`.
///
/// Feed this to the sum-check (ell = 3), not to [`crate::mle::eval`]: the multilinear extension of
/// these values agrees with `G` on the cube by construction, but `G` has degree 3, so the two are
/// different polynomials and their values part company off the cube. Use [`g_eval`] to evaluate
/// `G` at an arbitrary point.
pub fn g_cube(inst: &Instance, z: &[F], tau: &[F]) -> Vec<F> {
    // One coordinate per cube bit; a shorter `tau` would silently truncate the zip below.
    assert_eq!(
        tau.len(),
        inst.shape.s(),
        "tau must carry exactly log m = {} coordinates",
        inst.shape.s()
    );
    let (az, bz, cz) = inst.mac_vecs(z);
    let t = mle::eq_evals(tau);
    az.iter()
        .zip(bz.iter())
        .zip(cz.iter())
        .zip(t.iter())
        .map(|(((&a, &b), &c), &ti)| (a * b - c) * ti)
        .collect()
}

/// Closed form of `G_{io,tau}` at an arbitrary point `r_x in F^s`, O(n + m).
///
/// This is the prover-side identity. The verifier reaches the same value through the
/// prover's claims `v_A, v_B, v_C` (see the module doc).
pub fn g_eval(inst: &Instance, z: &[F], rx: &[F], tau: &[F]) -> F {
    assert_eq!(
        tau.len(),
        inst.shape.s(),
        "tau must carry exactly log m = {} coordinates",
        inst.shape.s()
    );
    assert_eq!(
        rx.len(),
        inst.shape.s(),
        "rx must carry exactly log m = {} coordinates",
        inst.shape.s()
    );
    let (az, bz, cz) = inst.mac_vecs(z);
    let a = mle::eval(&az, rx);
    let b = mle::eval(&bz, rx);
    let c = mle::eval(&cz, rx);
    (a * b - c) * mle::eq_at(rx, tau)
}

/// `c = r_A v_A + r_B v_B + r_C v_C`, the initial claim of sum-check #2.
///
/// Formed at §5.1 step 6 (printed p. 20); Lemma 5.1 (printed p. 19) is why merging three
/// claims into one costs at most `1/|F|` in soundness.
pub fn combine(ra: F, rb: F, rc: F, va: F, vb: F, vc: F) -> F {
    ra * va + rb * vb + rc * vc
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::ZERO;
    use crate::test_support::{two_mul_instance, two_mul_witness, vertex};

    fn point(xs: &[u64]) -> Vec<F> {
        xs.iter().map(|&x| F::from_u64(x)).collect()
    }

    #[test]
    fn g_cube_is_zero_exactly_on_the_satisfied_cube_point() {
        let inst = two_mul_instance(42);
        let z = inst.z(&two_mul_witness());
        let tau = point(&[3, 5, 7]);
        let g = g_cube(&inst, &z, &tau);
        assert_eq!(g.len(), 8);

        // Only the cube point whose (Az)(Bz) - Cz is the constraint violation can be
        // non-zero; here both constraints hold, so every entry is zero.
        assert!(g.iter().all(|v| v.is_zero()));

        // Tampering w2 breaks both rows: row 0 has cz[0] = z4 and row 1 has az[1] = z4, so
        // exactly the cube points 0 and 1 carry a violation. w2 sits at z[4]: z = (io, 1, w).
        let mut bad = z.clone();
        bad[4] = F::from_u64(5);
        let gb = g_cube(&inst, &bad, &tau);
        assert_eq!(gb.iter().filter(|v| !v.is_zero()).count(), 2);
        assert!(!gb[0].is_zero() && !gb[1].is_zero());
    }

    #[test]
    fn sum_of_g_is_zero_iff_satisfiable() {
        let inst = two_mul_instance(42);
        let z = inst.z(&two_mul_witness());
        let mut bad = z.clone();
        bad[4] = F::from_u64(5);

        // Schwarz-Zippel: for the bad witness only a negligible fraction of points makes the
        // sum vanish. Lemma 4.3 (printed p. 17) states it with the point called t, bounding
        // Pr_t{Q_io(t) = 0} by log m/|F|; the paper renames that point tau once it defines
        // G_{io,tau} (Theorem 4.1 proof, printed p. 18), which is the name used here. The tau
        // values below are off the cube on purpose: if tau were a cube vertex b, then
        // eq~(b, i) would be 1 exactly when i = b, so the sum would collapse to the single
        // entry G(b) -- which is 0 on every padding row here, letting a violated witness pass.
        for xs in [[3u64, 5, 7], [2, 3, 4], [1234567, 89, 4], [6, 7, 5]] {
            let tau = point(&xs);
            let sum_z: F = g_cube(&inst, &z, &tau).iter().fold(ZERO, |a, b| a + *b);
            let sum_bad: F = g_cube(&inst, &bad, &tau).iter().fold(ZERO, |a, b| a + *b);
            assert!(sum_z.is_zero(), "G must sum to zero here, tau = {xs:?}");
            assert!(
                !sum_bad.is_zero(),
                "a tampered witness must give a non-zero sum, tau = {xs:?}"
            );
        }
    }

    #[test]
    fn g_eval_matches_the_table_on_the_cube_and_the_definition_off_it() {
        let inst = two_mul_instance(42);
        let s = inst.shape.s();
        let z = inst.z(&two_mul_witness());
        let tau = point(&[3, 5, 7]);
        let table = g_cube(&inst, &z, &tau);

        // (1) On the cube the closed form and the table must agree; that is all a table can
        // promise. Off the cube they differ, because G has degree 3 and `mle::eval` gives
        // the multilinear extension of the table -- which is exactly why sum-check #1 runs
        // with ell = 3 instead of treating G as multilinear.
        for (i, &ti) in table.iter().enumerate() {
            let cube_pt = vertex(i, s);
            assert_eq!(g_eval(&inst, &z, &cube_pt, &tau), ti, "cube point {i}");
        }

        // (2) Off the cube the closed form must match the definition, computed the slow way.
        //     §4 defines F_io~ from the y-sums of A~(x,y) Z~(y) and so on; substituting the
        //     MLEs turns each y-sum into a walk over the matrix's non-zeros, which is the
        //     paper's A-bar(rx) = sum_{i,j} A(i,j) eq~(i,rx) Z(j) (§5.1, printed p. 19).
        let rx = point(&[11, 2, 9]);
        let ez = mle::eq_evals(&rx);
        // `abc[0..3]` end up holding v_A, v_B, v_C: what the protocol calls the prover's claims
        // about (Az)~, (Bz)~ and (Cz)~ at r_x (§5.1, printed p. 19). Here they are computed
        // honestly rather than sent.
        let mut abc = [ZERO; 3];
        for (idx, mt) in [&inst.a, &inst.b, &inst.c].iter().enumerate() {
            let mut acc = ZERO;
            for (r, c, val) in mt.entries() {
                acc += val * ez[r] * z[c];
            }
            abc[idx] = acc;
        }
        let brute = (abc[0] * abc[1] - abc[2]) * mle::eq_at(&rx, &tau);
        assert_eq!(g_eval(&inst, &z, &rx, &tau), brute);

        // And it must differ from the multilinear extension of the table, otherwise the
        // degree-3 claim would be vacuous for this instance.
        assert_ne!(mle::eval(&table, &rx), brute);
    }

    #[test]
    #[should_panic(expected = "tau must carry exactly")]
    fn g_cube_rejects_a_tau_of_the_wrong_length() {
        // `zip` would otherwise stop at the shorter side and return a truncated cube table.
        let inst = two_mul_instance(42);
        let z = inst.z(&two_mul_witness());
        let short = [F::from_u64(1), F::from_u64(2)];
        let _ = g_cube(&inst, &z, &short);
    }

    #[test]
    #[should_panic(expected = "rx must carry exactly")]
    fn g_eval_rejects_an_rx_of_the_wrong_length() {
        let inst = two_mul_instance(42);
        let z = inst.z(&two_mul_witness());
        let short = [F::from_u64(1), F::from_u64(2)];
        let tau = [F::from_u64(11), F::from_u64(13), F::from_u64(17)];
        let _ = g_eval(&inst, &z, &short, &tau);
    }

    #[test]
    fn combine_is_the_paper_linear_combination() {
        let (ra, rb, rc) = (F::from_u64(2), F::from_u64(3), F::from_u64(5));
        let (va, vb, vc) = (F::from_u64(7), F::from_u64(11), F::from_u64(13));
        assert_eq!(
            combine(ra, rb, rc, va, vb, vc),
            F::from_u64(2 * 7 + 3 * 11 + 5 * 13)
        );
    }
}
