//! The previous field implementation: a newtype over `curve25519_dalek::Scalar` (5 limbs of 52 bits,
//! constant time). Kept as a second implementation for cross-checking; it is compiled only for tests
//! and nothing in the crate uses it.
//!
//! Why it is still here: `src/field.rs` was rewritten as a hand-written 4x64 Montgomery field for
//! speed (`docs/notes/2026-12-03-a-second-field-that-is-4-5x-faster.md`), and keeping the old one
//! makes the differential cheap -- the same test module runs against both. The security property the
//! old one had is recorded in `docs/divergences.md`.
//!
//! The rest of this header is the original one, which describes decisions that still hold:
//!
//! The ristretto255 scalar field (ell = 2^252 + 27742317777372353535851937790883648493).
//! Paper: §2.1 (printed p. 8); the library choice is in §9 (printed p. 32).
//!
//! The field is inherited rather than chosen: the commitments are Ristretto255 points, so
//! the scalars are that group's order, and §9's numbers were measured with curve25519-dalek.
//! The alternative, a 31-bit field, is out of reach: with the bound (6 log m + 1)/|F| of
//! Lemma A.1 (printed p. 40) it gives ~2^-24 at m = 2^20 (~2^-117 even with a 4-degree
//! extension), against ~2^-245 here.
//!
//! Encoding and arithmetic are dalek's: 32 bytes little-endian, strict on decode, constant
//! time.

#![allow(dead_code)]

use core::ops::{Add, AddAssign, Mul, MulAssign, Neg, Sub, SubAssign};

use curve25519_dalek::ristretto::RistrettoPoint;
use curve25519_dalek::scalar::Scalar;
use rand::RngCore;

/// An element of the scalar field, modulo ell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct F(Scalar);

/// Additive identity.
pub const ZERO: F = F(Scalar::ZERO);

/// Multiplicative identity.
pub const ONE: F = F(Scalar::ONE);

impl F {
    /// The dalek scalar behind the newtype.
    ///
    /// `pub(crate)` for one caller: `group::msm` hands a whole slice to dalek's multiscalar routine,
    /// which takes `Borrow<Scalar>`, so it needs the inner values rather than the wrapper. Nothing
    /// outside the crate sees this type.
    pub(crate) fn inner(self) -> Scalar {
        self.0
    }

    /// Small constants: coefficients in the matrices, expected values in tests.
    pub fn from_u64(v: u64) -> F {
        F(Scalar::from(v))
    }

    /// Decodes untrusted bytes: a proof, a test vector, anything off the wire.
    ///
    /// Strict: rejects bytes >= ell rather than reducing them. Reduction would make the
    /// encoding non-injective (two byte strings, one element), which is how proof
    /// malleability starts. The bound is dalek's; this crate never restates ell.
    pub fn from_bytes(b: [u8; 32]) -> Option<F> {
        Option::<Scalar>::from(Scalar::from_canonical_bytes(b)).map(F)
    }

    /// Canonical little-endian encoding; the result always decodes with [`F::from_bytes`].
    pub fn to_bytes(self) -> [u8; 32] {
        self.0.to_bytes()
    }

    /// Hash -> field element; the only path a challenge takes. The transcript fills 64 bytes
    /// and calls this, and `rand` uses it too.
    ///
    /// Total, unlike `from_bytes`: reduction cannot fail. That is fine here because the input
    /// is hash output, never bytes whose encoding an attacker chose.
    ///
    /// 64 bytes rather than 32 because a 256-bit hash is not uniform on F: the gap is
    /// 2^-127.6 (above the 2^-128 target) against 2^-262.5 for 512 bits. Derivation:
    /// `docs/notes/2026-11-17-hash-to-field-bias.md`.
    pub fn from_wide(b: [u8; 64]) -> F {
        F(Scalar::from_bytes_mod_order_wide(&b))
    }

    /// Uniform element from a cryptographically secure RNG (wide reduction).
    pub fn rand<R: RngCore>(rng: &mut R) -> F {
        let mut b = [0u8; 64];
        rng.fill_bytes(&mut b);
        F::from_wide(b)
    }

    /// `self * self`.
    #[inline]
    pub fn sq(self) -> F {
        F(self.0 * self.0)
    }

    /// self^e in O(log e) multiplications. `e` is a public integer (a degree, a size), never a
    /// secret, which is what makes the data-dependent branch of square-and-multiply acceptable;
    /// do not reach for this on a secret exponent. Convention: self^0 = ONE for every base,
    /// including zero.
    pub fn pow(self, mut e: u64) -> F {
        let mut acc = ONE;
        let mut base = self;
        while e > 0 {
            if e & 1 == 1 {
                acc *= base;
            }
            base = base.sq();
            e >>= 1;
        }
        acc
    }

    /// Multiplicative inverse; `None` when `self` is zero.
    ///
    /// Zero has no inverse, but `Scalar::invert` returns zero for it rather than signalling
    /// failure. Returning `Option` turns "a wrong value" into "no value", so every caller has to
    /// decide -- typically by rejecting the proof -- instead of propagating a zero that looks
    /// like a legitimate answer.
    pub fn inv(self) -> Option<F> {
        if self.is_zero() {
            None
        } else {
            Some(F(self.0.invert()))
        }
    }

    /// Inverts a slice with one field inversion (Montgomery's trick): 3n multiplications
    /// instead of n inversions. Zeros map to zero instead of poisoning the batch.
    pub fn batch_inv(xs: &[F]) -> Vec<F> {
        // Prefix products, substituting ONE for zero so the running product stays
        // invertible.
        let mut pre = Vec::with_capacity(xs.len() + 1);
        pre.push(ONE);
        for x in xs {
            let y = if x.is_zero() { ONE } else { *x };
            pre.push(pre[pre.len() - 1] * y);
        }
        let mut acc = pre[xs.len()]
            .inv()
            .expect("the running product never includes a zero factor");
        let mut out = vec![ZERO; xs.len()];
        for i in (0..xs.len()).rev() {
            if xs[i].is_zero() {
                continue;
            }
            out[i] = acc * pre[i];
            acc *= xs[i];
        }
        debug_assert_eq!(
            acc, ONE,
            "backward pass must peel exactly every non-zero factor"
        );
        out
    }

    /// Whether this is the additive identity.
    #[inline]
    pub fn is_zero(self) -> bool {
        self.0 == Scalar::ZERO
    }
}

impl Add for F {
    type Output = F;
    #[inline]
    fn add(self, rhs: F) -> F {
        F(self.0 + rhs.0)
    }
}

impl Sub for F {
    type Output = F;
    #[inline]
    fn sub(self, rhs: F) -> F {
        F(self.0 - rhs.0)
    }
}

impl Mul for F {
    type Output = F;
    #[inline]
    fn mul(self, rhs: F) -> F {
        F(self.0 * rhs.0)
    }
}

impl Neg for F {
    type Output = F;
    #[inline]
    fn neg(self) -> F {
        F(-self.0)
    }
}

impl AddAssign for F {
    #[inline]
    fn add_assign(&mut self, rhs: F) {
        self.0 += rhs.0;
    }
}

impl SubAssign for F {
    #[inline]
    fn sub_assign(&mut self, rhs: F) {
        self.0 -= rhs.0;
    }
}

impl MulAssign for F {
    #[inline]
    fn mul_assign(&mut self, rhs: F) {
        self.0 *= rhs.0;
    }
}

/// Scalar multiplication of a group element: `f * point`.
/// The group layer never names dalek's `Scalar`; this impl is where the conversion lives, so
/// changing the curve means editing this file alone. It is defined on `F` (a local type), which
/// is what the orphan rule requires -- the reverse direction (`impl Mul<F> for RistrettoPoint`)
/// is not needed yet.
impl Mul<RistrettoPoint> for F {
    type Output = RistrettoPoint;

    #[inline]
    fn mul(self, point: RistrettoPoint) -> RistrettoPoint {
        point * self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{rngs::StdRng, SeedableRng};

    use curve25519_dalek::constants::RISTRETTO_BASEPOINT_POINT;

    /// ell - 1, i.e. the largest canonical encoding.
    const NEG_ONE: [u8; 32] = [
        0xec, 0xd3, 0xf5, 0x5c, 0x1a, 0x63, 0x12, 0x58, 0xd6, 0x9c, 0xf7, 0xa2, 0xde, 0xf9, 0xde,
        0x14, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x10,
    ];

    /// 2^512 - 1 reduced modulo ell.
    const WIDE_RED: [u8; 32] = [
        0x00, 0x0f, 0x9c, 0x44, 0xe3, 0x11, 0x06, 0xa4, 0x47, 0x93, 0x85, 0x68, 0xa7, 0x1b, 0x0e,
        0xd0, 0x65, 0xbe, 0xf5, 0x17, 0xd2, 0x73, 0xec, 0xce, 0x3d, 0x9a, 0x30, 0x7c, 0x1b, 0x41,
        0x99, 0x03,
    ];

    /// (ell - 12345) * 999331 mod ell: exercises the wraparound path.
    const WRAP_A: [u8; 32] = [
        0xb4, 0xa3, 0xf5, 0x5c, 0x1a, 0x63, 0x12, 0x58, 0xd6, 0x9c, 0xf7, 0xa2, 0xde, 0xf9, 0xde,
        0x14, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x10,
    ];
    const WRAP_B: [u8; 32] = [
        0xa3, 0x3f, 0x0f, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00,
    ];
    const WRAP_P: [u8; 32] = [
        0xa2, 0x18, 0xa2, 0x7d, 0x17, 0x63, 0x12, 0x58, 0xd6, 0x9c, 0xf7, 0xa2, 0xde, 0xf9, 0xde,
        0x14, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x10,
    ];

    /// (2^251 + 7) * (2^199 + 3) mod ell: both operands are far above 2^64.
    const BIG_A: [u8; 32] = [
        0x07, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x08,
    ];
    const BIG_B: [u8; 32] = [
        0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00,
    ];
    const BIG_P: [u8; 32] = [
        0x08, 0x0a, 0x5e, 0xaf, 0xfe, 0xe4, 0x0f, 0x2f, 0x76, 0x4e, 0x71, 0xb4, 0x9f, 0xcd, 0xd3,
        0x20, 0xf7, 0x68, 0xc2, 0xf0, 0x6d, 0x04, 0x65, 0xce, 0x46, 0x08, 0x8b, 0xc2, 0x68, 0x39,
        0x67, 0x03,
    ];

    /// ell itself, built in-test from -1 plus one, so the crate never stores ell.
    fn modulus() -> [u8; 32] {
        let mut b = (-ONE).to_bytes();
        let mut i = 0;
        while b[i] == 0xff {
            b[i] = 0;
            i += 1;
        }
        b[i] += 1;
        b
    }

    #[test]
    fn decode_rejects_noncanonical() {
        assert!(
            F::from_bytes(modulus()).is_none(),
            "ell itself is not canonical"
        );
        assert!(F::from_bytes([0xff; 32]).is_none());
        assert!(F::from_bytes((-ONE).to_bytes()).is_some());
        assert!(F::from_bytes([0u8; 32]).unwrap().is_zero());
    }

    /// Cross-checks the hardcoded ell - 1 against what dalek encodes for -1, then checks
    /// that it behaves as -1.
    #[test]
    fn neg_one_is_minus_one() {
        assert_eq!((-ONE).to_bytes(), NEG_ONE, "ell - 1 must match -1");
        let m1 = F::from_bytes(NEG_ONE).expect("canonical");
        assert!((m1 + ONE).is_zero());
        assert_eq!(-ONE, m1);
    }

    #[test]
    fn mul_matches_python_bigint() {
        let a = F::from_bytes(WRAP_A).unwrap();
        let b = F::from_bytes(WRAP_B).unwrap();
        assert_eq!(a * b, F::from_bytes(WRAP_P).unwrap());

        let a = F::from_bytes(BIG_A).unwrap();
        let b = F::from_bytes(BIG_B).unwrap();
        assert_eq!(a * b, F::from_bytes(BIG_P).unwrap());
    }

    #[test]
    fn wide_reduction_matches_python_bigint() {
        assert_eq!(F::from_wide([0xff; 64]).to_bytes(), WIDE_RED);
    }

    #[test]
    fn inv_roundtrip() {
        for x in [
            ONE,
            F::from_u64(2),
            F::from_u64(3),
            F::from_bytes(NEG_ONE).unwrap(),
        ] {
            let xi = x.inv().expect("nonzero");
            assert_eq!(x * xi, ONE);
            assert_eq!(xi.inv().expect("nonzero"), x);
        }
        assert!(ZERO.inv().is_none());
    }

    #[test]
    fn batch_inv_matches_individual() {
        let xs = [
            F::from_u64(3),
            ZERO,
            F::from_u64(5),
            F::from_bytes(NEG_ONE).unwrap(),
            F::from_u64(1),
        ];
        let got = F::batch_inv(&xs);
        assert_eq!(got.len(), xs.len());
        for (x, g) in xs.iter().zip(got.iter()) {
            match x.inv() {
                Some(i) => assert_eq!(*g, i),
                None => assert!(g.is_zero(), "zero maps to zero, not to garbage"),
            }
        }
        assert!(F::batch_inv(&[]).is_empty());
    }

    #[test]
    fn pow_matches_repeated() {
        let x = F::from_u64(7);
        assert_eq!(x.pow(0), ONE);
        assert_eq!(x.pow(1), x);
        assert_eq!(x.pow(5), x * x * x * x * x);
        assert_eq!(ZERO.pow(0), ONE);
        assert_eq!(ZERO.pow(3), ZERO);
    }

    #[test]
    fn bytes_roundtrip() {
        let mut rng = StdRng::seed_from_u64(7);
        for _ in 0..32 {
            let x = F::rand(&mut rng);
            let b = x.to_bytes();
            // Decoding must succeed, which is exactly the canonicity property.
            assert_eq!(F::from_bytes(b).expect("canonical"), x);
        }
    }

    #[test]
    fn rand_is_canonical_and_varies() {
        let mut rng = StdRng::seed_from_u64(11);
        let a = F::rand(&mut rng);
        let b = F::rand(&mut rng);
        assert_ne!(a, b);
        assert!(F::from_bytes(a.to_bytes()).is_some());
    }

    /// The group law seen through our operator: adding scalars then multiplying a point must
    /// equal multiplying separately and adding the points. If the conversion were wrong (e.g.
    /// the wrong field element), this fails even though the field arithmetic still passes.
    #[test]
    fn group_mul_follows_the_group_law() {
        let g = RISTRETTO_BASEPOINT_POINT;
        let a = F::from_u64(7);
        let b = F::from_u64(11);

        assert_eq!((a + b) * g, a * g + b * g);
        assert_eq!(a * (b * g), (a * b) * g);
    }

    /// Identity and absorbing elements of the two structures must agree: 0 kills a point,
    /// 1 fixes it, and negating the scalar negates the point.
    #[test]
    fn group_mul_respects_the_field_identities() {
        let g = RISTRETTO_BASEPOINT_POINT;

        assert_eq!(ZERO * g, RistrettoPoint::default());
        assert_eq!(ONE * g, g);
        assert_eq!(
            (-F::from_u64(3)) * g + F::from_u64(3) * g,
            RistrettoPoint::default()
        );
    }
}
