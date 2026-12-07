//! Curve arithmetic: the group the commitments live in, plus multi-scalar multiplication (MSM).
//!
//! Why a group at all: a commitment to a polynomial is a single group element, obtained by
//! multiplying fixed generators by the polynomial's coefficients and adding the products. For n
//! coefficients that is a sum of n group elements -- the MSM -- and it dominates the prover's
//! cost at 2^20 constraints.
//!
//! Choice of curve: ristretto255 via `curve25519-dalek` 4.1.x, the same library the paper's
//! implementation used, so the numbers stay comparable. §8 (printed p. 32) notes that they had
//! to speed up its scalar arithmetic by 10x; we do not, and the benchmark records the gap.
//!
//! Paper: §2.2 and §2.4 (printed pp. 9-12).
//!
//! No security parameter is threaded through: the curve is the parameter. ristretto255's group
//! order is about 2^252, which puts discrete-log security near 126 bits; choosing another level
//! means choosing another curve in this file, not passing a number.
//!
//! One dependency on the field layer: multiplying a group element needs dalek's `Scalar`, not
//! our `F`. That conversion is not done here: `field.rs` implements `impl Mul<RistrettoPoint>
//! for F`, so this module (and `pcs/`) never names a dalek type. See
//! `docs/notes/2026-11-17-scalar-mul-on-f.md` for the three options and why this one was chosen.

use curve25519_dalek::ristretto::VartimeRistrettoPrecomputation;
use curve25519_dalek::ristretto::{CompressedRistretto, RistrettoPoint};
use curve25519_dalek::traits::{MultiscalarMul, VartimePrecomputedMultiscalarMul};
use rand::{rngs::StdRng, RngCore, SeedableRng};

use crate::field::F;

pub const PAPER_REF: &str = "§2.4 (printed pp. 11-12); the ristretto255 group in §9 (printed p. 31)";

/// One group element, 32 bytes on the wire.
///
/// Wrapped rather than aliased so the rest of the crate never names a dalek type: changing the
/// curve or the wrapper means editing this file, not every caller. Deriving `Eq` is sound
/// because ristretto255 has one canonical encoding per point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point(RistrettoPoint);

impl Point {
    /// The neutral element: the commitment to an all-zero vector with zero blinding.
    pub fn identity() -> Point {
        Point(RistrettoPoint::default())
    }

    pub fn to_bytes(self) -> [u8; 32] {
        self.0.compress().to_bytes()
    }

    /// `None` when the bytes are not a canonical ristretto255 encoding.
    pub fn from_bytes(bytes: [u8; 32]) -> Option<Point> {
        CompressedRistretto(bytes).decompress().map(Point)
    }
}

/// Precomputed multiples of a fixed generator list.
///
/// The commitment layer's one reusable intermediate: `pp.gens` never changes, and `commit` runs one
/// MSM per row over the same list, so the multiples `k * g_i` are worth building once. Measured at
/// `2^18`-shaped inputs it is 12.2x faster than the constant-time path (`docs/divergences.md`
/// entry 3), and it is **variable-time**: the scalars decide which precomputed entry is touched and
/// how many additions happen. That is accepted for this crate on the record in that entry.
pub struct Precomp {
    inner: VartimeRistrettoPrecomputation,
    points: usize,
}

impl Precomp {
    /// Builds the tables once. `points` is the generator list every later call must match.
    pub fn new(points: &[Point]) -> Self {
        Self {
            inner: VartimeRistrettoPrecomputation::new(points.iter().map(|p| p.0)),
            points: points.len(),
        }
    }

    /// How many points the tables were built over; a call must supply that many scalars.
    pub fn points(&self) -> usize {
        self.points
    }
}

/// `sum scalars[i] * points[i]` against precomputed tables, in variable time.
pub fn msm_precomp(pre: &Precomp, scalars: &[F]) -> Point {
    assert_eq!(
        scalars.len(),
        pre.points(),
        "the precomputed tables hold {} points, one scalar each: {} scalars given",
        pre.points(),
        scalars.len()
    );
    Point(
        pre.inner
            .vartime_multiscalar_mul(scalars.iter().copied().map(F::inner)),
    )
}

impl std::ops::Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        Point(self.0 + other.0)
    }
}

/// `s * point`: the scalar multiple of one group element.
///
/// Present so callers outside this module can fold a vector of generators without naming the
/// curve: the only other route is `msm`, which wants a whole slice on each side.
pub fn scale(s: F, point: Point) -> Point {
    Point(s * point.0)
}

/// `count` points, reproducible from `seed`. The first argument is the seed, not a count.
///
/// There is no trusted setup to get wrong here: nothing secret is produced, so nothing has to be
/// trusted. The only requirement is that nobody knows a discrete-log relation between the
/// generators, which holds as long as the 64 bytes handed to the one-way map look uniform.
/// `StdRng` is ChaCha12 and the seed is a constant, so the same generators come out on every run.
///
/// One caveat for anyone reproducing an old benchmark: `StdRng`'s output is not promised stable
/// across `rand` versions. That affects reproducibility, not security -- a different seed gives
/// an equally valid parameter set, exactly as a re-run of the paper's public setup would.
pub fn generators(seed: u64, count: usize) -> Vec<Point> {
    let mut rng = StdRng::seed_from_u64(seed);
    (0..count)
        .map(|_| {
            let mut bytes = [0u8; 64];
            rng.fill_bytes(&mut bytes);
            Point(RistrettoPoint::from_uniform_bytes(&bytes))
        })
        .collect()
}

/// `sum_i scalars[i] * points[i]`.
///
/// Naive on purpose: n constant-time scalar multiplications plus n additions, which is the shape
/// the commitment's cost model assumes. Pippenger's bucket method is what makes the 2^20 prover
/// affordable, and it belongs with the benchmark work rather than before the protocol closes.
///
/// The tests below pin the functional contract only, so a faster body of either kind would pass
/// them. What they cannot pin is timing: Pippenger's variable-time form leaks the scalars through
/// its access pattern, and here the scalars are witness coefficients, so choosing it is a change of
/// security property that needs its own decision and its own test, not a silent swap.
///
/// Scalar multiplication stays constant-time even though blinding hides the witness: these
/// scalars are witness coefficients, and a variable-time multiplication leaks their value through
/// timing.
pub fn msm(scalars: &[F], points: &[Point]) -> Point {
    assert_eq!(
        scalars.len(),
        points.len(),
        "an MSM needs one scalar per point: {} scalars, {} points",
        scalars.len(),
        points.len()
    );
    // One call, not a loop of single multiplications: dalek's `MultiscalarMul` shares the doublings
    // across the points (Straus), and the trait is documented constant-time, so the scalars do not
    // enter the timing. Measured on the 2^18 prover: 5.88 s for the loop against 3.22 s here,
    // identical bytes. This is the right primitive wherever the points are not the fixed generator
    // list -- `commit` has that list and uses `msm_precomp` instead, which is variable-time by
    // explicit decision (`docs/divergences.md` entry 3).
    let acc = RistrettoPoint::multiscalar_mul(
        scalars.iter().copied().map(F::inner),
        points.iter().map(|p| p.0),
    );
    Point(acc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::ZERO;

    #[test]
    fn generators_are_reproducible_and_distinct() {
        let g = generators(7, 4);
        assert_eq!(g, generators(7, 4), "same seed must give the same points");
        assert_ne!(g[0], g[1]);
        assert!(g.iter().all(|p| *p != Point::identity()));
        assert_ne!(
            g,
            generators(8, 4),
            "a different seed must give other points"
        );
    }

    #[test]
    fn msm_is_linear() {
        let scalars = vec![F::from_u64(3), ZERO, F::from_u64(11)];
        let other = vec![F::from_u64(5), F::from_u64(1), F::from_u64(2)];
        let g = generators(7, 3);
        let sum: Vec<F> = scalars
            .iter()
            .zip(other.iter())
            .map(|(&a, &b)| a + b)
            .collect();
        assert_eq!(msm(&scalars, &g) + msm(&other, &g), msm(&sum, &g));
    }

    #[test]
    fn a_single_pair_agrees_with_scalar_multiplication() {
        // Both sides use the same `Mul`, so this only checks the loop in `msm`.
        // The test below checks the multiplication itself, through `Add`.
        let g = generators(9, 1);
        let s = F::from_u64(1234567);
        assert_eq!(msm(&[s], &g), Point(s * g[0].0));
    }

    #[test]
    fn msm_agrees_with_repeated_addition() {
        // `3 * G` against `G + G + G`: no `Mul` involved, so a wrong `Mul` shows up here.
        let g = generators(5, 2);
        let mut three_times = Point::identity();
        for _ in 0..3 {
            three_times = three_times + g[0];
        }
        assert_eq!(msm(&[F::from_u64(3), ZERO], &g), three_times);
    }

    #[test]
    fn zero_scalars_give_the_identity() {
        let g = generators(3, 2);
        assert_eq!(msm(&[ZERO, ZERO], &g), Point::identity());
    }

    #[test]
    fn bytes_roundtrip_and_reject_noncanonical() {
        let g = generators(11, 1)[0];
        assert_eq!(Point::from_bytes(g.to_bytes()), Some(g));
        assert_eq!(Point::from_bytes([0u8; 32]), Some(Point::identity()));

        // Every byte set is not a canonical encoding: the high bits of the last byte must be 0.
        assert_eq!(Point::from_bytes([0xffu8; 32]), None);
    }
}
