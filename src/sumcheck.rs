//! The sum-check protocol and the per-round messages it exchanges. `protocol` runs it twice:
//! once to reduce "the sum of G over the cube is zero" to a single evaluation of G, and once to
//! reduce three claimed matrix-vector products to a single evaluation of Z.
//!
//! The protocol in one paragraph. Let p be a polynomial in mu variables, of degree at most ell
//! in each, and T a claimed value of its sum over the boolean cube. In round i the prover sends
//! a univariate g_i of degree at most ell and claims g_i(0) + g_i(1) = e, where `e` starts as
//! `T` and is replaced by g_i(r_i) each round. The verifier checks that claim, samples a random
//! r_i, and replaces `e` with g_i(r_i). After mu rounds the verifier must confirm that the value
//! it ends with equals p(r_1, ..., r_mu) -- the point being the entries of `coins`, in order --
//! which is only possible if p can be evaluated cheaply at an arbitrary point. That is what the
//! protocol layer arranges.
//!
//! The two invocations (s = log m, m = number of constraints):
//!   #1  p = G_{io,tau} over {0,1}^s, mu = s, ell = 3, T = 0
//!       §5.1 step 5 (printed p. 20); the s variables come from Theorem 4.1 (printed p. 16)
//!   #2  p = M_{r_x}(y) = (r_A*A + r_B*B + r_C*C)(r_x, y) * Z(y), mu = s, ell = 2,
//!       T = r_A v_A + r_B v_B + r_C v_C
//!       §5.1 step 11, with "mu = s, ell = 2, T = c" on printed p. 19; merging the three
//!       claims is Lemma 5.1 (printed p. 19)
//!
//! A round message is stored by the values `g(0), g(2), ..., g(ell)` -- `ell` of them, `g(1)`
//! left out because the claim the round starts from determines it (`g(0) + g(1) = e`). The
//! verifier derives `g(1) = e - g(0)` and interpolates `g(r_i)` over the `ell + 1` points
//! `0, 1, ..., ell`. The representation also pins the degree bound: `ell + 1` points determine
//! a polynomial of degree at most `ell`, so a message carrying more entries is rejected before
//! it can be interpolated.
//!
//! Challenges are parameters, not coin flips. In the interactive protocol the verifier samples
//! each r_i after seeing the message it challenges; here the caller supplies all of them up front,
//! which is enough to test completeness but not soundness -- a prover that picked its own
//! challenges could choose them after deciding what to send. Binding them to a transcript
//! (Fiat-Shamir) is a separate layer, so nothing produced here is a proof yet.
//!
//! Paper: §3 (printed pp. 12-15), Figure 3 (printed p. 13); §5.1 steps 5 and 11 (printed p. 20).
//!
//! API:
//!   `RoundPoly`                        one round's message: [g(0), g(2), ..., g(ell)]
//!   `ProductSum`                       the summand: prod(common) * (prod(plus) - prod(minus)),
//!                                      with remaining_vars, round_samples, value, bound_factors,
//!                                      bind
//!   `prove(summand, ell, coins) -> Vec<RoundPoly>`
//!   `verify(t, ell, coins, rounds) -> Result<F, SpartanError>`   the final claim (the last `e`)

use crate::errors::SpartanError;
use crate::field::{F, ONE, ZERO};
use crate::mle;

pub const PAPER_REF: &str = "§3 (printed pp. 12-15); §5.1 steps 5 and 11 (printed p. 20)";

/// One round's message: the values `g_i(0), g_i(1), ..., g_i(ell)`.
///
/// The sample points are implicit and fixed: entry `j` is the value at the field element `j`.
/// A message of length `ell + 1` therefore describes a polynomial of degree at most `ell`.
/// `prove` takes its samples at `0..=ell` and [`RoundPoly::at`] interpolates over the same set;
/// changing one side without the other silently changes which polynomial every message
/// describes, and the mistake only surfaces in the final comparison.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoundPoly {
    /// `g_i(0), g_i(2), g_i(3), ..., g_i(ell)` in that order: `ell` values, with `g_i(1)` left out.
    ///
    /// The missing value is not information: the verifier derives it as `e - g(0)` from the claim `e`
    /// the round started with, which is exactly the check `g(0) + g(1) = e`. Sending it would cost one
    /// field element per round (1,280 bytes at `2^20` across both invocations) for a value the receiver
    /// can compute -- the same reason the protocol does not send the challenges.
    samples: Vec<F>,
}

impl RoundPoly {
    /// Wraps the values of `g_i` at `0, 2, 3, ..., ell`, in that order.
    ///
    /// The length is not checked here: `verify` is what has to reject a message of the wrong
    /// length, and it can only do that if such a message can be constructed at all.
    pub fn new(samples: Vec<F>) -> Self {
        Self { samples }
    }

    /// The samples `g_i(0), g_i(2), ..., g_i(ell)`, in that order.
    pub fn samples(&self) -> &[F] {
        &self.samples
    }

    /// `g_i(x)`, given the claim the round started from.
    ///
    /// The stored `ell` values plus `g(1) = claim - g(0)` determine a unique polynomial of degree at
    /// most `ell`, which is the one the prover committed to; interpolation runs over the `ell + 1`
    /// points `0, 1, ..., ell`.
    pub fn at(&self, x: F, claim: F) -> F {
        let n = self.samples.len() + 1;
        let mut acc = ZERO;
        for j in 0..n {
            let gj = match j {
                0 => self.samples[0],
                1 => claim - self.samples[0],
                _ => self.samples[j - 1],
            };
            let xj = F::from_u64(j as u64);
            let mut basis = ONE;
            for k in 0..n {
                if k == j {
                    continue;
                }
                let xk = F::from_u64(k as u64);
                basis *= (x - xk) * (xj - xk).inv().expect("sample points are distinct");
            }
            acc += gj * basis;
        }
        acc
    }
}

/// A summand of the form `prod(common) * (prod(plus) - prod(minus))`, where every factor is the cube
/// table of a multilinear polynomial.
///
/// Both invocations have this shape once written the way the paper writes them: #1 is
/// `eq~(tau, .) * ((Az)~ * (Bz)~ - (Cz)~)`, and #2 is `w * Z` with nothing subtracted and no common
/// factor. Keeping `eq~(tau, .)` outside the bracket is not cosmetic: distributing it into both terms
/// stores the same table twice -- one extra fold per round and 32 MB at `2^20` -- and turns two
/// multiplications per sample into three.
///
/// The factor form itself is forced by the protocol. A round message is a polynomial of degree `ell`
/// in the current variable, and the table of a product only holds its values at 0 and 1 -- not enough
/// to determine a cubic. The factors are multilinear, so each one is recovered at an arbitrary point
/// from those two values, and their product is evaluated pointwise.
pub struct ProductSum {
    common: Vec<Vec<F>>,
    plus: Vec<Vec<F>>,
    minus: Vec<Vec<F>>,
}

/// The length of the cube every factor is tabulated over: the length of the first factor, which the
/// constructors have already checked is shared.
fn first_factor_len(common: &[Vec<F>], plus: &[Vec<F>], minus: &[Vec<F>]) -> usize {
    common
        .iter()
        .chain(plus.iter())
        .chain(minus.iter())
        .next()
        .map_or(0, Vec::len)
}

impl ProductSum {
    /// Builds `prod(plus) - prod(minus)`, with no common factor.
    pub fn new(plus: Vec<Vec<F>>, minus: Vec<Vec<F>>) -> Self {
        Self::with_common(Vec::new(), plus, minus)
    }

    /// Builds `prod(common) * (prod(plus) - prod(minus))`. Every table must be over the same cube.
    pub fn with_common(common: Vec<Vec<F>>, plus: Vec<Vec<F>>, minus: Vec<Vec<F>>) -> Self {
        assert!(
            !common.is_empty() || !plus.is_empty() || !minus.is_empty(),
            "a summand needs at least one factor"
        );
        let len = first_factor_len(&common, &plus, &minus);
        assert!(
            len >= 1 && len.is_power_of_two(),
            "every factor is a table over the cube, so its length must be a power of two"
        );
        for t in common.iter().chain(plus.iter()).chain(minus.iter()) {
            assert_eq!(
                t.len(),
                len,
                "all factors must be tables over the same cube"
            );
        }
        Self {
            common,
            plus,
            minus,
        }
    }

    fn len(&self) -> usize {
        first_factor_len(&self.common, &self.plus, &self.minus)
    }

    /// The product of `factors` with the current variable fixed to `alpha`. With `i0 == i1` this is
    /// the product of single entries, which is what `value` needs. An empty slice gives `ONE`, which
    /// is what makes the common factor optional.
    fn product(factors: &[Vec<F>], i0: usize, i1: usize, alpha: F) -> F {
        factors
            .iter()
            .fold(ONE, |acc, t| acc * (t[i0] + alpha * (t[i1] - t[i0])))
    }

    /// Variables still to be summed over.
    pub fn remaining_vars(&self) -> usize {
        self.len().ilog2() as usize
    }

    /// `g_i(alpha)`: the sum over the remaining cube with the current variable fixed to `alpha`.
    /// The per-point form; `round_samples` is the one-pass form the prover uses.
    pub fn round_sum(&self, alpha: F) -> F {
        let half = self.len() / 2;
        assert!(half >= 1, "round_sum needs at least one variable left");
        let mut acc = ZERO;
        for i in 0..half {
            let mut inner = Self::product(&self.plus, i, i + half, alpha);
            if !self.minus.is_empty() {
                inner -= Self::product(&self.minus, i, i + half, alpha);
            }
            acc += Self::product(&self.common, i, i + half, alpha) * inner;
        }
        acc
    }

    /// `g_i(0), g_i(2), ..., g_i(ell)`: the message's `ell` values, with `g(1)` skipped, in one
    /// traversal of the table instead of one per point.
    ///
    /// The values are the same by construction. Each factor is multilinear, so its value at `alpha`
    /// is `low + alpha * (high - low)`; for `alpha >= 2` that is the previous sample plus the same
    /// difference, so the interpolation multiply becomes an addition. The difference is the memory
    /// traffic: a round now reads each factor table once, where the per-point form reads it once
    /// per sample. This is what the sum-check spends most of its time on -- see the measurement
    /// recorded in `docs/notes/2026-12-03-why-upstream-is-faster.md`.
    pub fn round_samples(&self, ell: usize) -> Vec<F> {
        // The two degrees the protocol uses get a fixed-size path: an `ell`-element array unrolls the
        // sample loop and removes the bounds checks a `Vec` buffer keeps. Anything else falls back to
        // the generic form, which is what tests of odd degrees exercise.
        match ell {
            2 => self.round_samples_fixed::<2>().to_vec(),
            3 => self.round_samples_fixed::<3>().to_vec(),
            _ => self.round_samples_generic(ell),
        }
    }

    /// The values of one factor at every sample point, from its two entries at the current variable.
    /// The values at the sampled points `0, 2, 3, ..., D`, given the values at `0` and `0 + diff`.
    ///
    /// `entry[k]` is the value at point `k` for `k = 0` and at point `k + 1` otherwise; point `1` is
    /// skipped because the verifier reconstructs it from the claim.
    fn bound_values<const D: usize>(low: F, diff: F) -> [F; D] {
        let mut vals = [ZERO; D];
        vals[0] = low;
        let mut v = low + diff;
        for slot in vals.iter_mut().take(D).skip(1) {
            v += diff;
            *slot = v;
        }
        vals
    }

    /// The fixed-size per-round accumulation: one traversal, `D` running sums, no heap buffer.
    fn round_samples_fixed<const D: usize>(&self) -> [F; D] {
        let half = self.len() / 2;
        assert!(half >= 1, "round_samples needs at least one variable left");
        let mut sums = [ZERO; D];
        for i in 0..half {
            let mut com = [ONE; D];
            for t in &self.common {
                let vals = Self::bound_values::<D>(t[i], t[i + half] - t[i]);
                for (c, v) in com.iter_mut().zip(vals) {
                    *c *= v;
                }
            }
            let mut plus = [ONE; D];
            for t in &self.plus {
                let vals = Self::bound_values::<D>(t[i], t[i + half] - t[i]);
                for (p, v) in plus.iter_mut().zip(vals) {
                    *p *= v;
                }
            }
            // An empty minus side subtracts nothing, not the empty product's identity.
            let mut minus = [ZERO; D];
            if !self.minus.is_empty() {
                minus = [ONE; D];
                for t in &self.minus {
                    let vals = Self::bound_values::<D>(t[i], t[i + half] - t[i]);
                    for (m, v) in minus.iter_mut().zip(vals) {
                        *m *= v;
                    }
                }
            }
            for ((s, c), (p, m)) in sums.iter_mut().zip(com).zip(plus.into_iter().zip(minus)) {
                *s += c * (p - m);
            }
        }
        sums
    }

    /// The same computation with a heap buffer, for degrees the protocol never uses.
    fn round_samples_generic(&self, ell: usize) -> Vec<F> {
        let half = self.len() / 2;
        assert!(half >= 1, "round_samples needs at least one variable left");
        let factors = self.common.len() + self.plus.len() + self.minus.len();
        // The sampled points are `0` and then `2..=ell`; point `1` is left to the verifier.
        let points: Vec<usize> = std::iter::once(0).chain(2..=ell).collect();
        let mut bound = vec![ZERO; factors * (ell + 1)];
        let mut sums = vec![ZERO; points.len()];
        let all = self
            .common
            .iter()
            .chain(self.plus.iter())
            .chain(self.minus.iter());
        for i in 0..half {
            for (f, t) in all.clone().enumerate() {
                let low = t[i];
                let diff = t[i + half] - low;
                let base = f * (ell + 1);
                bound[base] = low;
                for a in 1..=ell {
                    bound[base + a] = bound[base + a - 1] + diff;
                }
            }
            for (slot, &a) in points.iter().enumerate() {
                let row = |f: usize| bound[f * (ell + 1) + a];
                let mut com = ONE;
                for f in 0..self.common.len() {
                    com *= row(f);
                }
                let mut plus = ONE;
                for f in 0..self.plus.len() {
                    plus *= row(self.common.len() + f);
                }
                let mut minus = ZERO;
                if !self.minus.is_empty() {
                    minus = ONE;
                    for f in 0..self.minus.len() {
                        minus *= row(self.common.len() + self.plus.len() + f);
                    }
                }
                sums[slot] += com * (plus - minus);
            }
        }
        sums
    }

    /// The value at the point made of every challenge. Only meaningful once every variable
    /// is bound.
    pub fn value(&self) -> F {
        assert_eq!(
            self.len(),
            1,
            "value is only defined once every variable is bound"
        );
        let mut inner = Self::product(&self.plus, 0, 0, ZERO);
        if !self.minus.is_empty() {
            inner -= Self::product(&self.minus, 0, 0, ZERO);
        }
        Self::product(&self.common, 0, 0, ZERO) * inner
    }

    /// The bound scalar of every factor table, grouped as `(common, plus, minus)`.
    ///
    /// Binding a `2^s`-entry cube table across all `s` coordinates of `r` leaves a one-element
    /// table holding that factor's multilinear extension at `r` (`mle::bind` repeated `s` times
    /// equals `mle::eval`). Reading the three lists here lets the prover obtain `(Az)~(r_x)`,
    /// `(Bz)~(r_x)` and `(Cz)~(r_x)` after sum-check #1 without keeping unbound copies of the
    /// `2^s` tables or running three `O(m)` evaluations.
    pub fn bound_factors(&self) -> (Vec<F>, Vec<F>, Vec<F>) {
        assert_eq!(
            self.len(),
            1,
            "bound_factors is only defined once every variable is bound"
        );
        (
            self.common.iter().map(|t| t[0]).collect(),
            self.plus.iter().map(|t| t[0]).collect(),
            self.minus.iter().map(|t| t[0]).collect(),
        )
    }

    /// Fixes the current variable to `r`, in place. A round's message has to be computed
    /// before this is called, otherwise the message describes a different polynomial.
    pub fn bind(&mut self, r: F) {
        for t in self
            .common
            .iter_mut()
            .chain(self.plus.iter_mut())
            .chain(self.minus.iter_mut())
        {
            *t = mle::bind(t, r);
        }
    }

    /// Test hook: multiply every `plus` factor by `k`.
    ///
    /// The summand keeps its shape -- same number of factors, same degree, well-formed round
    /// messages -- but is no longer the one the protocol defines. `tests/lying_prover.rs` needs
    /// exactly that: a prover whose proof is honest everywhere except sum-check #2, so the
    /// verifier's final comparison for #2 is reached with a consistent transcript. Without it a
    /// tampered `rounds_m` changes `r_y` and the evaluation proof rejects first.
    #[cfg(feature = "test-helpers")]
    pub fn scale_plus(&mut self, k: F) {
        for t in self.plus.iter_mut() {
            for x in t.iter_mut() {
                *x *= k;
            }
        }
    }
}

/// Runs the prover's side: one message per variable, computed from `coins`.
///
/// The challenges are an argument, not randomness drawn here (see the module docs). Completeness
/// holds for any coins; soundness holds only if they were chosen after the messages they
/// challenge -- by a verifier, or, once `transcript` exists, derived from the absorbed messages.
pub fn prove(summand: &mut ProductSum, ell: usize, coins: &[F]) -> Vec<RoundPoly> {
    let mu = summand.remaining_vars();
    assert_eq!(
        coins.len(),
        mu,
        "sum-check needs one challenge per variable: {} challenges, {} variables",
        coins.len(),
        mu
    );
    let mut next = coins.iter().copied();
    prove_with(summand, ell, |_| {
        next.next().expect("one challenge per variable")
    })
    .0
}

/// Produces the round messages, taking the challenge that follows each one from `next`.
///
/// The two forms of the protocol differ in one place: where the challenge comes from. Challenges
/// drawn before the run starts give the interactive protocol; challenges derived from the messages
/// absorbed so far give Fiat-Shamir. Sampling `ell + 1` points, emitting the message and binding the
/// variable are the same either way.
///
/// `next` is called after the message exists and before the summand is bound, so a caller may absorb
/// the message into a transcript and use the challenge it produces.
pub fn prove_with<D>(summand: &mut ProductSum, ell: usize, mut next: D) -> (Vec<RoundPoly>, Vec<F>)
where
    D: FnMut(&RoundPoly) -> F,
{
    let mu = summand.remaining_vars();
    let mut rounds = Vec::with_capacity(mu);
    let mut coins = Vec::with_capacity(mu);
    for _ in 0..mu {
        // One traversal for all `ell + 1` samples, not one per sample: `round_samples` returns the
        // same values `round_sum` would, and reads each factor table once.
        let msg = RoundPoly::new(summand.round_samples(ell));
        let r = next(&msg);
        rounds.push(msg);
        coins.push(r);
        summand.bind(r);
    }
    (rounds, coins)
}

/// Checks the messages against the claim `t` and returns the claim left at the end.
///
/// The last step of the protocol is missing here on purpose: after the loop the verifier must
/// confirm that the value it ends with equals `p(r_1, ..., r_mu)`, the point being `coins`; in
/// the paper that is the final round's single oracle query to `g`. This crate has no oracle, so
/// `verify` stops one step earlier and returns the claim; comparing it is the caller's job
/// (`protocol` does it once the commitment layer exists). A caller that drops the returned value
/// has verified nothing: every check above is only internal consistency between the messages.
pub fn verify(t: F, ell: usize, coins: &[F], rounds: &[RoundPoly]) -> Result<F, SpartanError> {
    if rounds.len() != coins.len() {
        return Err(SpartanError::RoundCountMismatch {
            rounds: rounds.len(),
            challenges: coins.len(),
        });
    }
    let mut e = t;
    for (i, round) in rounds.iter().enumerate() {
        let got = round.samples().len();
        if got > ell {
            return Err(SpartanError::RoundPolyDegreeExceeded {
                round: i,
                max_degree: ell,
            });
        }
        if got < ell {
            return Err(SpartanError::RoundPolyMalformed {
                round: i,
                expected: ell,
                got,
            });
        }
        // `g(1)` is not carried: the message plus the claim determines the polynomial, and the
        // claim check `g(0) + g(1) = e` is what fixes `g(1)` in the first place.
        e = round.at(coins[i], e);
    }
    Ok(e)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::F;

    /// The one-pass form and the per-sample form must agree, in both shapes: with a subtracted
    /// product (invocation #1) and without one (invocation #2). The empty-minus case is the one that
    /// goes wrong quietly -- an empty product is `ONE`, and subtracting that leaves `plus - 1`.
    #[test]
    fn round_samples_agrees_with_round_sum() {
        let cases = [
            // (plus, minus, ell): G's shape, then M's.
            (
                vec![
                    v(&[1, 2, 3, 4, 5, 6, 7, 8]),
                    v(&[2, 3, 5, 7, 11, 13, 17, 19]),
                ],
                vec![v(&[3, 1, 4, 1, 5, 9, 2, 6]), v(&[9, 8, 7, 6, 5, 4, 3, 2])],
                3usize,
            ),
            (
                vec![v(&[4, 1, 5, 9, 2, 6, 5, 3]), v(&[2, 7, 1, 8, 2, 8, 1, 8])],
                vec![],
                2usize,
            ),
        ];
        for (plus, minus, ell) in cases {
            let sum = ProductSum::new(plus, minus);
            let one_pass = sum.round_samples(ell);
            assert_eq!(
                one_pass.len(),
                ell,
                "a message carries one value per sampled point"
            );
            for (k, got) in one_pass.iter().enumerate() {
                // Sample `k` sits at the point `k` for `k = 0` and at `k + 1` otherwise: point 1 is
                // the one the verifier reconstructs from the claim.
                let at = if k == 0 { 0 } else { k as u64 + 1 };
                let direct = sum.round_sum(F::from_u64(at));
                assert_eq!(
                    *got, direct,
                    "sample {k} (point {at}) of a degree-{ell} round"
                );
            }
        }
    }

    /// The common factor is a representation, not a different polynomial: `c * (p - m)` against
    /// `c * p - c * m`. Invocation #1 uses the first form, so this pins that the two agree -- the
    /// distributed one is what the summand looked like before the factor was pulled out.
    #[test]
    fn the_common_factor_equals_distributing_it() {
        let az = v(&[1, 2, 3, 4, 5, 6, 7, 8]);
        let bz = v(&[2, 3, 5, 7, 11, 13, 17, 19]);
        let cz = v(&[3, 1, 4, 1, 5, 9, 2, 6]);
        let t = v(&[9, 8, 7, 6, 5, 4, 3, 2]);

        let factored = ProductSum::with_common(
            vec![t.clone()],
            vec![az.clone(), bz.clone()],
            vec![cz.clone()],
        );
        let distributed = ProductSum::new(vec![az, bz, t.clone()], vec![cz, t]);
        assert_eq!(factored.round_samples(3), distributed.round_samples(3));
        assert_eq!(
            factored.round_sum(F::from_u64(5)),
            distributed.round_sum(F::from_u64(5))
        );
    }

    fn v(xs: &[u64]) -> Vec<F> {
        xs.iter().map(|&x| F::from_u64(x)).collect()
    }

    /// The cube table of one coordinate of the cube: bit `k` of the index, big-endian, so
    /// `coord(0, s)` is the first variable.
    fn coord(k: usize, s: usize) -> Vec<F> {
        (0..1usize << s)
            .map(|i| F::from_u64(((i >> (s - 1 - k)) & 1) as u64))
            .collect()
    }

    /// 5 + 7x + 2x^2 + 3x^3, written out so interpolation has an independent oracle.
    fn cubic(x: F) -> F {
        v(&[5, 7, 2, 3])
            .iter()
            .rev()
            .fold(ZERO, |acc, &ci| acc * x + ci)
    }

    #[test]
    fn a_round_message_reproduces_the_polynomial_it_samples() {
        // The message carries the values at 0, 2 and 3; `g(1)` is left to the verifier, which
        // recovers it from the claim. So the claim here is the honest `g(0) + g(1)`.
        let claim = cubic(ZERO) + cubic(ONE);
        let rp = RoundPoly::new(
            [0u64, 2, 3]
                .iter()
                .map(|&k| cubic(F::from_u64(k)))
                .collect(),
        );
        assert_eq!(rp.samples().len(), 3, "a cubic message carries ell samples");
        for k in 0..4u64 {
            assert_eq!(
                rp.at(F::from_u64(k), claim),
                cubic(F::from_u64(k)),
                "the reconstructed cubic must agree at every node, including the one not sent"
            );
        }
        let x = F::from_u64(1234567);
        assert_eq!(
            rp.at(x, claim),
            cubic(x),
            "at() must reproduce the polynomial away from its nodes, not just return the stored values"
        );
    }

    #[test]
    fn an_honest_run_verifies_and_ends_at_the_value() {
        // p(x1, x2, x3) = x1 x2 x3 sums to 1 over the cube, and its value once every variable
        // is bound is r1 r2 r3.
        // Each factor is one coordinate of the cube, so the product is x1 x2 x3.
        let mut p = ProductSum::new(vec![coord(0, 3), coord(1, 3), coord(2, 3)], vec![]);
        let coins = v(&[4, 9, 11]);
        let rounds = prove(&mut p, 3, &coins);

        assert_eq!(rounds.len(), 3);
        assert_eq!(
            rounds[0].samples(),
            &v(&[0, 2, 3]),
            "the first message is g_1 at 0, 2 and 3 -- g(1) is left to the verifier"
        );

        let e = verify(ONE, 3, &coins, &rounds).expect("honest run must verify");
        assert_eq!(e, p.value());
        assert_eq!(p.value(), F::from_u64(4) * F::from_u64(9) * F::from_u64(11));
    }

    #[test]
    fn a_subtracted_product_verifies_too() {
        // p(x1, x2) = x1 x2 - x1. Over the cube, x1 x2 sums to 1 and x1 to 2, so the claim is
        // 1 - 2 = -1; the value at (r1, r2) is r1 r2 - r1.
        let t = ONE - F::from_u64(2);
        let mut p = ProductSum::new(vec![coord(0, 2), coord(1, 2)], vec![coord(0, 2)]);
        let coins = v(&[7, 3]);
        let rounds = prove(&mut p, 2, &coins);

        let e = verify(t, 2, &coins, &rounds).expect("honest run must verify");
        assert_eq!(e, p.value());
        assert_eq!(p.value(), F::from_u64(7) * F::from_u64(3) - F::from_u64(7));
    }

    #[test]
    fn a_wrong_claim_moves_the_final_value() {
        // The per-round check `g(0) + g(1) = e` is now definitional (the verifier *sets* `g(1)`
        // from `e`), so a wrong starting claim no longer trips an early error -- it changes the
        // polynomial the verifier reconstructs and shows up at the final comparison, which the
        // protocol performs against the committed vector's evaluation (`ClaimMismatch`).
        let mut p = ProductSum::new(vec![coord(0, 2), coord(1, 2)], vec![]);
        let coins = v(&[5, 6]);
        let rounds = prove(&mut p, 3, &coins);

        let honest = verify(ONE, 3, &coins, &rounds).expect("honest run verifies");
        let wrong = verify(F::from_u64(2), 3, &coins, &rounds).expect("well-formed messages parse");
        assert_ne!(
            wrong, honest,
            "a wrong claim must change the value the run ends at"
        );
    }

    #[test]
    fn a_tampered_round_message_moves_the_final_value() {
        let mut p = ProductSum::new(vec![coord(0, 2), coord(1, 2)], vec![]);
        let coins = v(&[5, 6]);
        let mut rounds = prove(&mut p, 3, &coins);

        let mut samples = rounds[1].samples().to_vec();
        samples[0] += ONE;
        rounds[1] = RoundPoly::new(samples);

        let got = verify(ONE, 3, &coins, &rounds).expect("well-formed messages parse");
        assert_ne!(
            got,
            F::from_u64(5) * F::from_u64(6),
            "the tampered message must not land on the true value at the challenge"
        );
    }

    #[test]
    fn a_message_above_the_degree_bound_is_rejected() {
        let coins = v(&[5, 6]);
        let mut rounds: Vec<RoundPoly> = coins
            .iter()
            .map(|_| RoundPoly::new(v(&[0, 1, 2, 3])))
            .collect();
        rounds[0] = RoundPoly::new(v(&[0, 1, 2, 3, 4]));
        assert_eq!(
            verify(ONE, 3, &coins, &rounds),
            Err(SpartanError::RoundPolyDegreeExceeded {
                round: 0,
                max_degree: 3
            })
        );
    }

    #[test]
    fn a_message_with_too_few_points_is_rejected() {
        let coins = v(&[5, 6]);
        let mut rounds: Vec<RoundPoly> = coins
            .iter()
            .map(|_| RoundPoly::new(v(&[0, 2, 3])))
            .collect();
        rounds[0] = RoundPoly::new(v(&[0, 2]));
        assert_eq!(
            verify(ONE, 3, &coins, &rounds),
            Err(SpartanError::RoundPolyMalformed {
                round: 0,
                expected: 3,
                got: 2
            })
        );
    }

    #[test]
    fn a_round_count_that_disagrees_with_the_challenges_is_rejected() {
        let mut p = ProductSum::new(vec![coord(0, 3), coord(1, 3), coord(2, 3)], vec![]);
        let coins = v(&[4, 9, 11]);
        let rounds = prove(&mut p, 3, &coins);
        assert_eq!(
            verify(ONE, 3, &coins[..2], &rounds),
            Err(SpartanError::RoundCountMismatch {
                rounds: 3,
                challenges: 2
            })
        );
    }

    #[test]
    fn bound_factors_equals_evaluating_each_factor_at_the_challenges() {
        let t = v(&[9, 8, 7, 6, 5, 4, 3, 2]);
        let az = v(&[1, 2, 3, 4, 5, 6, 7, 8]);
        let bz = v(&[2, 3, 5, 7, 11, 13, 17, 19]);
        let cz = v(&[3, 1, 4, 1, 5, 9, 2, 6]);
        let coins = v(&[4, 9, 11]);

        let mut p = ProductSum::with_common(
            vec![t.clone()],
            vec![az.clone(), bz.clone()],
            vec![cz.clone()],
        );
        let _ = prove(&mut p, 3, &coins);

        let (common_at_r, plus_at_r, minus_at_r) = p.bound_factors();
        assert_eq!(common_at_r, vec![mle::eval(&t, &coins)]);
        assert_eq!(
            plus_at_r,
            vec![mle::eval(&az, &coins), mle::eval(&bz, &coins)]
        );
        assert_eq!(minus_at_r, vec![mle::eval(&cz, &coins)]);
        assert_eq!(
            common_at_r[0] * (plus_at_r[0] * plus_at_r[1] - minus_at_r[0]),
            p.value()
        );
    }

    #[test]
    #[should_panic(expected = "bound_factors is only defined once every variable is bound")]
    fn bound_factors_refuses_an_unbound_summand() {
        let p = ProductSum::new(vec![coord(0, 2)], vec![]);
        let _ = p.bound_factors();
    }
}
