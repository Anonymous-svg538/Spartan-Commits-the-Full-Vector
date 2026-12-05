//! Multilinear polynomials, always given by their table of values on the boolean cube: 2^k
//! field elements, one per point of {0,1}^k, in index order (the bits of an index select the
//! coordinates of that point). Everything the protocol does with polynomials goes through such
//! tables, because both sides can build one in O(2^k) and sum-check only ever needs to bind one
//! of its variables.
//!
//! Three operations live here: build the `eq~` table (all `eq~(a, r)` at one point), evaluate
//! the table's polynomial at an arbitrary point, and bind one variable, which halves the table.
//! Callers: `encoding` builds the table of G, `protocol` evaluates it, `sumcheck` binds once per
//! round through `ProductSum::bind`.
//!
//! The paper and the upstream implementation call this binding a variable (`bind_poly_var_top`);
//! sum-check literature also says the prover "folds" the table. The function here is called
//! `bind` so that it cannot be confused with `Iterator::fold`, which also appears in this module's
//! neighbours for a completely different job (accumulating a product or a sum).
//!
//! Paper: §2.3 (printed p. 10): `eq~(a, r) = prod_i (a_i r_i + (1 - a_i)(1 - r_i))`;
//! and §7.2.3 optimisation 4 (printed p. 30), the identity the verifier uses to compute
//! the memory tables itself.
//!
//! `eq_evals(r)` returns `[eq~(0, r), ..., eq~(m - 1, r)]`: the table the paper writes as the
//! second factor of `(Z(0), ..., Z(m-1)) . (eq~(r, 0), ..., eq~(r, m-1))` in §2.3, and says can be
//! built in `O(m)` at §7.2.3 optimisation 4. The paper writes `eq~` for the MLE and `eq` for the
//! function it extends, which is the delta on the cube: for cube points `a, b`, `eq(a, b)` is `1`
//! when `a == b` and `0` otherwise, because a factor `e_i a_i + (1 - e_i)(1 - a_i)` with
//! `e_i, a_i in {0,1}` is 1 when the two coordinates agree and 0 when they differ. That collapse
//! needs both inputs on the cube; off it the factors stay alive and `eq~` is a genuine
//! multilinear function of the two points. We only ever need these values at `r`, never
//! coefficients.
//!
//! Bit order (crate-wide): big-endian — the most significant bit of index `a` pairs with
//! `r[0]`. The tests pin this against an independent per-bit implementation.
//!
//! API:
//!   `eq_evals(r) -> Vec<F>`   the table, O(2^k) multiplications
//!   `eval(p, r) -> F`         MLE of `p` at `r`, O(2^k)
//!   `bind(p, r) -> Vec<F>`    fix the first variable to `r`, halving the table, O(2^k)

use crate::field::{F, ONE, ZERO};

pub const PAPER_REF: &str = "§2.3 (printed p. 10); §7.2.3 opt. 4 (printed p. 30)";

/// Returns `[eq~(0,r), ..., eq~(2^k - 1, r)]` with `k = r.len()`, in O(2^k) multiplications.
///
/// Doubling recursion: each round appends one new bit to the index and splits every entry `s`
/// into two products, `s * r_i` when the new bit is 1 and `s * (1 - r_i)` when it is 0, written
/// to the two adjacent slots of that pair. Both children are products; the second is computed as
/// `s - s * r_i`, so a round costs one multiplication and one subtraction per pair instead of two
/// multiplications. Expanding each entry bit by bit would cost O(2^k * k).
pub fn eq_evals(r: &[F]) -> Vec<F> {
    let mut ev = vec![ONE];
    for &ri in r {
        let half = ev.len();
        ev.resize(2 * half, ZERO);
        // Walk the odd indices from high to low, so `ev[i / 2]` (in the lower half) is read
        // before it is overwritten. The range starts at `2 * half - 1`, so `i >= 1` always and
        // `i - 1` never underflows.
        for i in (1..2 * half).rev().step_by(2) {
            let s = ev[i / 2];
            ev[i] = s * ri;
            ev[i - 1] = s - ev[i];
        }
    }
    ev
}

/// `eq~(u, v) = prod_i (u_i v_i + (1 - u_i)(1 - v_i))` evaluated at two arbitrary points, O(k).
///
/// [`eq_evals`] gives the values for every cube index at one point; this takes one pair of
/// arbitrary points, which is what `eq~(tau, r_x)` needs (Theorem 4.1, printed p. 16).
pub fn eq_at(u: &[F], v: &[F]) -> F {
    assert_eq!(
        u.len(),
        v.len(),
        "eq_at needs two points of the same length"
    );
    let mut acc = ONE;
    for (&ui, &vi) in u.iter().zip(v.iter()) {
        acc *= ui * vi + (ONE - ui) * (ONE - vi);
    }
    acc
}

/// Evaluates the MLE of `p` (given by its values on the cube, in index order) at `r`.
///
/// `p~ (r) = sum_a p(a) * eq~(a, r)`, i.e. the inner product of the cube values with the `eq`
/// table.
/// `sum_i p[i] * ev[i]`: the evaluation given the table the caller already holds.
///
/// Building `ev` is O(m) and three vectors are evaluated at the same point in `prove_on`, so the
/// table is an input here rather than something rebuilt per call.
pub fn eval_tables(p: &[F], ev: &[F]) -> F {
    assert_eq!(
        p.len(),
        ev.len(),
        "p is a table over the cube and ev its evaluation table: {} entries, {}",
        p.len(),
        ev.len()
    );
    p.iter().zip(ev).fold(ZERO, |acc, (a, b)| acc + *a * *b)
}

pub fn eval(p: &[F], r: &[F]) -> F {
    let ev = eq_evals(r);
    assert_eq!(
        p.len(),
        ev.len(),
        "p is a table over the cube: 2^{} entries for {} variables",
        r.len(),
        r.len()
    );
    let mut acc = ZERO;
    for (&pi, li) in p.iter().zip(ev.iter()) {
        acc += pi * *li;
    }
    acc
}

/// Binds the first variable to `r` and returns the resulting table, which is half as long.
///
/// With the crate-wide big-endian index order, index `i` has the first coordinate 0 and
/// `i + half` has it 1, so `out[i] = (1 - r) * p[i] + r * p[i + half]`. This is what one round of
/// sum-check does to the prover's tables: the returned table is the cube table of
/// `x -> p~(r, x)`, of one variable fewer.
///
/// Returns a new table rather than truncating in place: sum-check computes its round message
/// from the table *before* binding, and keeping the old table around makes an ordering mistake
/// visible instead of silent. O(2^k).
#[must_use = "binding returns a new table; the argument still holds the unbound values"]
pub fn bind(p: &[F], r: F) -> Vec<F> {
    assert!(
        p.len() >= 2 && p.len().is_power_of_two(),
        "bind needs a power-of-two table of at least two entries, got {}",
        p.len()
    );
    let half = p.len() / 2;
    // One multiplication per entry: p[i] + r * (p[i + half] - p[i]).
    (0..half).map(|i| p[i] + r * (p[i + half] - p[i])).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{brute_eq, vertex};

    fn v(xs: &[u64]) -> Vec<F> {
        xs.iter().map(|&x| F::from_u64(x)).collect()
    }

    /// `r = (5, 7)` with `k = 2`, worked out by hand: the four entries are `(1-5)(1-7) = 24`,
    /// `(1-5)*7 = -28`, `5*(1-7) = -30` and `5*7 = 35`. A reversed bit order would swap the
    /// middle two, and a sign slip would flip the first two.
    #[test]
    fn eq_known_values() {
        let t = eq_evals(&v(&[5, 7]));
        assert_eq!(t[0], F::from_u64(24));
        assert_eq!(t[1], -F::from_u64(28));
        assert_eq!(t[2], -F::from_u64(30));
        assert_eq!(t[3], F::from_u64(35));
    }

    #[test]
    fn eq_matches_brute_force() {
        let cases = [
            v(&[5, 7]),
            v(&[0, 0]),
            v(&[1, 1]),
            v(&[2, 3, 4]),
            v(&[6, 0, 1, 5]),
        ];
        for r in cases {
            let k = r.len();
            let table = eq_evals(&r);
            assert_eq!(table.len(), 1 << k);
            for (a, &got) in table.iter().enumerate() {
                assert_eq!(got, brute_eq(a, &r), "a={a}, k={k}");
            }
            // Partition of unity: the basis sums to one at every point.
            let mut sum = ZERO;
            for t in &table {
                sum += *t;
            }
            assert_eq!(sum, ONE, "k={k}");
        }
    }

    #[test]
    fn eq_edge_cases() {
        // No variables: the single constant basis element is 1.
        assert_eq!(eq_evals(&[]), vec![ONE]);
        // At a cube point the basis is the indicator of that point.
        assert_eq!(eq_evals(&v(&[0, 0])), v(&[1, 0, 0, 0]));
        assert_eq!(eq_evals(&v(&[1, 1])), v(&[0, 0, 0, 1]));
    }

    #[test]
    fn eval_matches_brute_force() {
        let p = v(&[3, 1, 4, 1, 5, 9, 2, 6]);
        let r = v(&[2, 7, 5]);
        let mut brute = ZERO;
        for (a, &pa) in p.iter().enumerate() {
            brute += pa * brute_eq(a, &r);
        }
        assert_eq!(eval(&p, &r), brute);
    }

    #[test]
    fn eval_at_cube_point_selects_the_entry() {
        let p = v(&[3, 1, 4, 1]);
        // Evaluating at a cube point returns that table entry itself.
        assert_eq!(eval(&p, &v(&[0, 1])), p[1]);
        assert_eq!(eval(&p, &v(&[1, 0])), p[2]);
    }

    /// `eq_at` with a cube point on the left must agree with the table entry of that
    /// index, and must be symmetric.
    #[test]
    fn eq_at_agrees_with_the_table() {
        let r = v(&[5, 7, 2]);
        let table = eq_evals(&r);
        for (a, &ti) in table.iter().enumerate() {
            let cube_pt = vertex(a, r.len());
            assert_eq!(eq_at(&cube_pt, &r), ti, "a={a}");
            assert_eq!(eq_at(&r, &cube_pt), ti, "equality must be symmetric");
        }
    }
    #[test]
    fn bind_fixes_the_first_variable() {
        let p = v(&[3, 1, 4, 1, 5, 9, 2, 6]);
        let r = v(&[7, 2, 5]);
        let bound = bind(&p, r[0]);
        assert_eq!(bound.len(), 4);

        // Evaluating the bound table at a point of k-1 bits must equal evaluating the
        // original at that point with r[0] prepended.
        for b in 0..(1usize << (r.len() - 1)) {
            let tail = vertex(b, r.len() - 1);
            let mut full = vec![r[0]];
            full.extend_from_slice(&tail);
            assert_eq!(eval(&bound, &tail), eval(&p, &full), "b = {b}");
        }
    }

    #[test]
    fn binding_every_variable_reaches_the_value_at_the_point() {
        let p = v(&[3, 1, 4, 1, 5, 9, 2, 6]);
        let r = v(&[7, 2, 5]);
        let mut t = p.clone();
        for &ri in &r {
            t = bind(&t, ri);
        }
        assert_eq!(t.len(), 1);
        assert_eq!(t[0], eval(&p, &r));
    }

    #[test]
    #[should_panic(expected = "bind needs a power-of-two table")]
    fn bind_rejects_a_table_that_is_not_a_power_of_two() {
        let _ = bind(&v(&[1, 2, 3]), F::from_u64(2));
    }
}
