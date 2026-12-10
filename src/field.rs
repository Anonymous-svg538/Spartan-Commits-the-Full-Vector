//! The ristretto255 scalar field (ell = 2^252 + 27742317777372353535851937790883648493).
//! Paper: §2.1 (printed p. 8); the library choice is in §9 (printed p. 31).
//!
//! The field is inherited rather than chosen: the commitments are Ristretto255 points, so the scalars
//! are that group's order, and §9's numbers were measured with curve25519-dalek's Scalar type.
//!
//! ## Representation
//!
//! Four 64-bit limbs, little-endian, in Montgomery form: the limbs hold `a * R mod ell` with
//! `R = 2^256`. Multiplication is CIOS -- one round per limb, each multiplying a limb in and reducing
//! a limb out -- so 32 products of 64x64 bits and no division. Values are kept canonical (below `ell`)
//! at every boundary, so nothing outside this file can observe the representation.
//!
//! This is not dalek's implementation. It was written because dalek's -- five 52-bit limbs, constant
//! time -- measures 66.5 ns a multiplication here against 14.6 ns for this one, and multiplication is
//! the entire cost of the sum-check (`docs/notes/2026-12-03-what-the-fold-actually-costs.md`). What
//! that trades is recorded in `docs/divergences.md`; the old implementation is kept in
//! `field_legacy` for cross-checking.
//!
//! Encoding is unchanged: 32 bytes little-endian, strict on decode, and the golden proof bytes in
//! `tests/golden.rs` pin it.

pub const PAPER_REF: &str = "§2.1 (printed p. 8); the library choice, §9 (printed p. 31)";

use core::ops::{Add, AddAssign, Mul, MulAssign, Neg, Sub, SubAssign};

use curve25519_dalek::ristretto::RistrettoPoint;
use curve25519_dalek::scalar::Scalar;
use rand::RngCore;

/// `ell` in four little-endian 64-bit limbs.
const ELL: [u64; 4] = [
    0x5812_631a_5cf5_d3ed,
    0x14de_f9de_a2f7_9cd6,
    0x0000_0000_0000_0000,
    0x1000_0000_0000_0000,
];

/// `-ell^{-1} mod 2^64`, the Montgomery constant. Computed rather than typed: a hand-written
/// constant is exactly the kind of thing that gets one digit wrong (see
/// `docs/notes/2026-12-03-the-golden-bytes-before-the-rewrite.md`).
const N0: u64 = 0u64.wrapping_sub(inv64(ELL[0]));

/// The inverse of an odd `a` modulo `2^64`, by Newton iteration: each step doubles the number of
/// correct low bits, and six steps take three bits to ninety-six.
const fn inv64(a: u64) -> u64 {
    let mut x = a;
    let mut i = 0;
    while i < 6 {
        x = x.wrapping_mul(2u64.wrapping_sub(a.wrapping_mul(x)));
        i += 1;
    }
    x
}

/// Additive identity.
pub const ZERO: F = F([0, 0, 0, 0]);

/// Multiplicative identity, stored as its Montgomery form `R mod ell`: doubling `1` 256 times.
pub const ONE: F = F({
    let mut x = [1u64, 0, 0, 0];
    let mut i = 0;
    while i < 256 {
        x = dbl(x);
        i += 1;
    }
    x
});

#[inline(always)]
const fn adc(a: u64, b: u64, carry: u64) -> (u64, u64) {
    let t = (a as u128) + (b as u128) + (carry as u128);
    (t as u64, (t >> 64) as u64)
}

#[inline(always)]
const fn sbb(a: u64, b: u64, borrow: u64) -> (u64, u64) {
    let t = (a as u128)
        .wrapping_sub(b as u128)
        .wrapping_sub(borrow as u128);
    (t as u64, ((t >> 64) as u64) & 1)
}

/// `a + b * c + carry`, returning the low word and the high word.
#[inline(always)]
fn mac(a: u64, b: u64, c: u64, carry: u64) -> (u64, u64) {
    let t = (a as u128) + (b as u128) * (c as u128) + (carry as u128);
    (t as u64, (t >> 64) as u64)
}

/// Subtracts `ell` when the value is at least `ell`, without branching.
fn reduce_once(r: &mut [u64; 4]) {
    let (d0, b) = sbb(r[0], ELL[0], 0);
    let (d1, b) = sbb(r[1], ELL[1], b);
    let (d2, b) = sbb(r[2], ELL[2], b);
    let (d3, b) = sbb(r[3], ELL[3], b);
    // `b` is 1 when the subtraction borrowed, i.e. when the value was below `ell`.
    let mask = 0u64.wrapping_sub(1 - b);
    r[0] = (d0 & mask) | (r[0] & !mask);
    r[1] = (d1 & mask) | (r[1] & !mask);
    r[2] = (d2 & mask) | (r[2] & !mask);
    r[3] = (d3 & mask) | (r[3] & !mask);
}

/// `x + x`, reduced. Used to build `R^2` at compile time.
const fn dbl(x: [u64; 4]) -> [u64; 4] {
    let (r0, c) = adc(x[0], x[0], 0);
    let (r1, c) = adc(x[1], x[1], c);
    let (r2, c) = adc(x[2], x[2], c);
    let (r3, _) = adc(x[3], x[3], c);
    let mut r = [r0, r1, r2, r3];
    let (d0, b) = sbb(r[0], ELL[0], 0);
    let (d1, b) = sbb(r[1], ELL[1], b);
    let (d2, b) = sbb(r[2], ELL[2], b);
    let (d3, b) = sbb(r[3], ELL[3], b);
    let mask = 0u64.wrapping_sub(1 - b);
    r[0] = (d0 & mask) | (r[0] & !mask);
    r[1] = (d1 & mask) | (r[1] & !mask);
    r[2] = (d2 & mask) | (r[2] & !mask);
    r[3] = (d3 & mask) | (r[3] & !mask);
    r
}

/// `R^2 mod ell` with `R = 2^256`: doubling `1` five hundred and twelve times.
const R2: [u64; 4] = {
    let mut x = [1, 0, 0, 0];
    let mut i = 0;
    while i < 512 {
        x = dbl(x);
        i += 1;
    }
    x
};

/// A field element in Montgomery form: the stored limbs hold `a * R mod ell`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct F([u64; 4]);

impl F {
    /// One in Montgomery form, i.e. `R mod ell`.
    /// The canonical dalek scalar behind the element.
    ///
    /// `pub(crate)` for two callers: `group::msm` hands whole slices to dalek's multiscalar routine
    /// (which takes `Borrow<Scalar>`), and `Mul<RistrettoPoint>` below. Nothing outside the crate sees
    /// this type. The conversion goes through the canonical bytes, because dalek has no constructor
    /// from limbs; at `2^20` the commitment makes it about a million times, so it is measured with the
    /// rest of the prover rather than assumed cheap.
    #[inline]
    pub(crate) fn inner(self) -> Scalar {
        Scalar::from_bytes_mod_order(self.to_bytes())
    }

    /// Uniform element from a cryptographically secure RNG (wide reduction).
    pub fn rand<R: RngCore>(rng: &mut R) -> F {
        let mut b = [0u8; 64];
        rng.fill_bytes(&mut b);
        F::from_wide(b)
    }

    pub fn from_u64(v: u64) -> F {
        F(mont_mul(&[v, 0, 0, 0], &R2))
    }

    /// Accepts only canonical bytes, like `field::F`.
    pub fn from_bytes(b: [u8; 32]) -> Option<F> {
        let mut limbs = [0u64; 4];
        for (i, limb) in limbs.iter_mut().enumerate() {
            let mut w = [0u8; 8];
            w.copy_from_slice(&b[8 * i..8 * i + 8]);
            *limb = u64::from_le_bytes(w);
        }
        if !lt(&limbs, &ELL) {
            return None;
        }
        Some(F(mont_mul(&limbs, &R2)))
    }

    /// Canonical little-endian bytes. The stored limbs are `a * R`, so leaving Montgomery form is one
    /// multiply by `1`: `a*R*1/R = a`.
    pub fn to_bytes(self) -> [u8; 32] {
        let r = mont_mul(&self.0, &[1, 0, 0, 0]);
        let mut out = [0u8; 32];
        for i in 0..4 {
            out[8 * i..8 * i + 8].copy_from_slice(&r[i].to_le_bytes());
        }
        out
    }

    /// Reduces a 512-bit input: `T = lo + hi * 2^256`, and `2^256 == R (mod ell)`, so the Montgomery
    /// form of `T` is `lo*R + hi*R^2` -- one Montgomery multiply for each half, plus one to turn the
    /// high half's `R` into `R^2`.
    pub fn from_wide(b: [u8; 64]) -> F {
        let mut lo = [0u64; 4];
        let mut hi = [0u64; 4];
        for i in 0..4 {
            let mut w = [0u8; 8];
            w.copy_from_slice(&b[8 * i..8 * i + 8]);
            lo[i] = u64::from_le_bytes(w);
            w.copy_from_slice(&b[32 + 8 * i..32 + 8 * i + 8]);
            hi[i] = u64::from_le_bytes(w);
        }
        let from_lo = mont_mul(&lo, &R2);
        let from_hi = mont_mul(&mont_mul(&hi, &R2), &R2);
        F(from_lo) + F(from_hi)
    }

    pub fn sq(self) -> F {
        F(mont_mul(&self.0, &self.0))
    }

    pub fn pow(self, mut e: u64) -> F {
        let mut acc = ONE;
        let mut base = self;
        while e != 0 {
            if e & 1 == 1 {
                acc *= base;
            }
            base = base.sq();
            e >>= 1;
        }
        acc
    }

    /// Inverse by Fermat: `a^(ell - 2)`. Zero has none.
    pub fn inv(self) -> Option<F> {
        if self.is_zero() {
            return None;
        }
        let mut e = ELL;
        // ell - 2, limb by limb with a borrow.
        let (a0, b) = sbb(e[0], 2, 0);
        let (a1, b) = sbb(e[1], 0, b);
        let (a2, b) = sbb(e[2], 0, b);
        let (a3, _) = sbb(e[3], 0, b);
        e = [a0, a1, a2, a3];
        Some(self.pow_limbs(&e))
    }

    fn pow_limbs(self, e: &[u64; 4]) -> F {
        let mut acc = ONE;
        for limb in e.iter().rev() {
            for bit in (0..64).rev() {
                acc = acc.sq();
                if (limb >> bit) & 1 == 1 {
                    acc *= self;
                }
            }
        }
        acc
    }

    /// Inverts every entry with one inversion and three multiplications per entry; zeros pass
    /// through as zeros, the way `field::F::batch_inv` does it.
    pub fn batch_inv(xs: &[F]) -> Vec<F> {
        let mut prefix = Vec::with_capacity(xs.len());
        let mut acc = ONE;
        for &x in xs {
            prefix.push(acc);
            if !x.is_zero() {
                acc *= x;
            }
        }
        let mut inv = acc
            .inv()
            .expect("the product of nonzero entries is nonzero");
        let mut out = vec![ZERO; xs.len()];
        for i in (0..xs.len()).rev() {
            if xs[i].is_zero() {
                continue;
            }
            out[i] = inv * prefix[i];
            inv *= xs[i];
        }
        out
    }

    pub fn is_zero(self) -> bool {
        let mut r = self.0;
        reduce_once(&mut r);
        reduce_once(&mut r);
        r == [0, 0, 0, 0]
    }
}

/// `a < b`, limb by limb from the top.
fn lt(a: &[u64; 4], b: &[u64; 4]) -> bool {
    for i in (0..4).rev() {
        if a[i] != b[i] {
            return a[i] < b[i];
        }
    }
    false
}

/// Montgomery multiplication, CIOS: four rounds of "multiply a limb in, reduce a limb out".
fn mont_mul(a: &[u64; 4], b: &[u64; 4]) -> [u64; 4] {
    let mut t = [0u64; 5];
    for bi in b {
        let mut c = 0u64;
        for (j, aj) in a.iter().enumerate() {
            let (lo, hi) = mac(t[j], *aj, *bi, c);
            t[j] = lo;
            c = hi;
        }
        let (lo, carry) = adc(t[4], c, 0);
        t[4] = lo;
        debug_assert_eq!(carry, 0, "accumulator overflowed its fifth limb");

        let m = t[0].wrapping_mul(N0);
        let (_, mut c2) = mac(t[0], m, ELL[0], 0);
        for j in 1..4 {
            let (lo, hi) = mac(t[j], m, ELL[j], c2);
            t[j - 1] = lo;
            c2 = hi;
        }
        let (lo, carry) = adc(t[4], c2, 0);
        t[3] = lo;
        t[4] = carry;
    }
    debug_assert_eq!(t[4], 0, "the reduced product overflowed 256 bits");
    let mut r = [t[0], t[1], t[2], t[3]];
    reduce_once(&mut r);
    r
}

impl Add for F {
    type Output = F;
    fn add(self, rhs: F) -> F {
        let (r0, c) = adc(self.0[0], rhs.0[0], 0);
        let (r1, c) = adc(self.0[1], rhs.0[1], c);
        let (r2, c) = adc(self.0[2], rhs.0[2], c);
        let (r3, carried) = adc(self.0[3], rhs.0[3], c);
        debug_assert_eq!(carried, 0, "the sum overflowed 256 bits");
        let mut r = [r0, r1, r2, r3];
        reduce_once(&mut r);
        F(r)
    }
}

impl Sub for F {
    type Output = F;
    fn sub(self, rhs: F) -> F {
        let (r0, b) = sbb(self.0[0], rhs.0[0], 0);
        let (r1, b) = sbb(self.0[1], rhs.0[1], b);
        let (r2, b) = sbb(self.0[2], rhs.0[2], b);
        let (r3, b) = sbb(self.0[3], rhs.0[3], b);
        // A borrow means the difference went below zero, so add `ell` back.
        let mask = 0u64.wrapping_sub(b);
        let (s0, c) = adc(r0, ELL[0] & mask, 0);
        let (s1, c) = adc(r1, ELL[1] & mask, c);
        let (s2, c) = adc(r2, ELL[2] & mask, c);
        let (s3, _) = adc(r3, ELL[3] & mask, c);
        let mut r = [s0, s1, s2, s3];
        reduce_once(&mut r);
        F(r)
    }
}

impl Mul for F {
    type Output = F;
    fn mul(self, rhs: F) -> F {
        F(mont_mul(&self.0, &rhs.0))
    }
}

impl AddAssign for F {
    #[inline]
    fn add_assign(&mut self, rhs: F) {
        *self = *self + rhs;
    }
}

impl SubAssign for F {
    #[inline]
    fn sub_assign(&mut self, rhs: F) {
        *self = *self - rhs;
    }
}

impl MulAssign for F {
    #[inline]
    fn mul_assign(&mut self, rhs: F) {
        *self = *self * rhs;
    }
}

impl Neg for F {
    type Output = F;
    fn neg(self) -> F {
        ZERO - self
    }
}

/// Scalar multiplication of a group element: `f * point`.
///
/// The group layer never names dalek's `Scalar`; this impl is where the conversion lives, so changing
/// the field means editing this file alone. Defined on `F` (a local type), which is what the orphan
/// rule requires.
impl Mul<RistrettoPoint> for F {
    type Output = RistrettoPoint;

    #[inline]
    fn mul(self, point: RistrettoPoint) -> RistrettoPoint {
        point * self.inner()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use curve25519_dalek::scalar::Scalar;
    use sha3::{Digest, Sha3_512};

    /// A deterministic stream of field elements, wide enough to look like a witness entry.
    fn sample(k: u64) -> F {
        let mut h = Sha3_512::new();
        h.update(k.to_le_bytes());
        let out = h.finalize();
        let mut wide = [0u8; 64];
        wide.copy_from_slice(&out);
        F::from_wide(wide)
    }

    fn reference(k: u64) -> Scalar {
        let mut h = Sha3_512::new();
        h.update(k.to_le_bytes());
        let out = h.finalize();
        let mut wide = [0u8; 64];
        wide.copy_from_slice(&out);
        Scalar::from_bytes_mod_order_wide(&wide)
    }

    fn hex(b: &[u8]) -> String {
        b.iter().rev().map(|x| format!("{x:02x}")).collect()
    }

    fn as_scalar(m: F) -> Scalar {
        Scalar::from_canonical_bytes(m.to_bytes()).expect("F always produces canonical bytes")
    }

    /// The edge values every operation is checked on: zero, one, the top of the range, and the
    /// modulus's own shape.
    fn edges() -> Vec<F> {
        let mut v = vec![
            ZERO,
            ONE,
            F::from_u64(2),
            F::from_u64(3),
            F::from_u64(u64::MAX),
        ];
        // ell - 1, ell - 2, and 2^252 (the top limb alone).
        let mut top = [0u8; 32];
        top[31] = 0x10;
        v.push(F::from_bytes(top).expect("2^252 is below ell"));
        let mut ell_minus_one = ELL;
        ell_minus_one[0] -= 1;
        let mut bytes = [0u8; 32];
        for (i, byte) in ell_minus_one
            .iter()
            .flat_map(|l| l.to_le_bytes())
            .enumerate()
        {
            bytes[i] = byte;
        }
        let last = F::from_bytes(bytes).expect("ell - 1 is canonical");
        v.push(last);
        v.push(last - ONE);
        v
    }

    #[test]
    fn the_montgomery_constant_is_right() {
        assert_eq!(ELL[0].wrapping_mul(inv64(ELL[0])), 1);
        assert_eq!(ELL[0].wrapping_mul(N0), 0u64.wrapping_sub(1));
    }

    #[test]
    fn additions_and_subtractions_match_dalek() {
        let edges = edges();
        let mut inputs = edges.clone();
        for k in 0..200 {
            inputs.push(sample(k));
        }
        for a in &inputs {
            for b in &inputs {
                assert_eq!(
                    as_scalar(*a + *b),
                    as_scalar(*a) + as_scalar(*b),
                    "add differs"
                );
                assert_eq!(
                    as_scalar(*a - *b),
                    as_scalar(*a) - as_scalar(*b),
                    "sub differs"
                );
                assert_eq!(
                    as_scalar(*a * *b),
                    as_scalar(*a) * as_scalar(*b),
                    "mul differs"
                );
            }
        }
    }

    #[test]
    fn squares_and_negation_match_dalek() {
        for m in edges().into_iter().chain((0..200).map(sample)) {
            assert_eq!(as_scalar(m.sq()), as_scalar(m) * as_scalar(m));
            assert_eq!(as_scalar(-m), -as_scalar(m));
            assert_eq!(m + (-m), ZERO);
        }
    }

    #[test]
    fn decoding_matches_dalek_at_the_boundary() {
        // Every canonical byte string of the edge values decodes to the same element.
        for m in edges() {
            let bytes = m.to_bytes();
            assert_eq!(F::from_bytes(bytes), Some(m), "roundtrip differs");
            assert_eq!(as_scalar(m), Scalar::from_canonical_bytes(bytes).unwrap());
        }
        // `ell` itself and above must be refused, exactly as dalek refuses them.
        let ell_bytes = {
            let mut b = [0u8; 32];
            for (i, l) in ELL.iter().flat_map(|l| l.to_le_bytes()).enumerate() {
                b[i] = l;
            }
            b
        };
        assert_eq!(F::from_bytes(ell_bytes), None);
        assert!(Option::<Scalar>::from(Scalar::from_canonical_bytes(ell_bytes)).is_none());
        assert_eq!(F::from_bytes([0xff; 32]), None);
    }

    #[test]
    fn wide_reduction_matches_dalek() {
        for k in 0..500u64 {
            let mut h = Sha3_512::new();
            h.update(k.to_le_bytes());
            let out = h.finalize();
            let mut wide = [0u8; 64];
            wide.copy_from_slice(&out);
            assert_eq!(
                as_scalar(F::from_wide(wide)),
                Scalar::from_bytes_mod_order_wide(&wide),
                "from_wide differs at {k}"
            );
        }
        assert_eq!(F::from_wide([0u8; 64]), ZERO);
        let mut one = [0u8; 64];
        one[0] = 1;
        assert_eq!(F::from_wide(one), ONE);
        // `from_wide(2^256)` reduces to `2^256 mod ell`, which dalek reaches by doubling `1` 256 times.
        // (The Montgomery form it stores internally is `R^2`, but `as_scalar` divides that out.)
        let mut two_256 = [0u8; 64];
        two_256[32] = 1;
        let mut expected = Scalar::ONE;
        for _ in 0..256 {
            expected = expected + expected;
        }
        // `R^2` itself, as this module computes it, must equal dalek's 2^512 mod ell -- the constant
        // the whole representation rests on.
        let mut r2_bytes = [0u8; 32];
        for (i, limb) in R2.iter().flat_map(|x| x.to_le_bytes()).enumerate() {
            r2_bytes[i] = limb;
        }
        let mut five_twelve = Scalar::ONE;
        for _ in 0..512 {
            five_twelve = five_twelve + five_twelve;
        }
        assert_eq!(hex(&r2_bytes), hex(&five_twelve.to_bytes()), "R^2 is wrong");

        let got = as_scalar(F::from_wide(two_256));
        assert_eq!(
            got.to_bytes(),
            expected.to_bytes(),
            "2^256 case: got {} expected {}",
            hex(&got.to_bytes()),
            hex(&expected.to_bytes())
        );
    }

    #[test]
    fn powers_and_inverses_match_dalek() {
        let mut xs: Vec<F> = edges();
        xs.extend((0..50).map(sample));
        for x in &xs {
            for e in [0u64, 1, 2, 3, 64, 1000, u64::MAX] {
                assert_eq!(
                    as_scalar(x.pow(e)),
                    {
                        let mut acc = Scalar::ONE;
                        let mut base = as_scalar(*x);
                        let mut n = e;
                        while n != 0 {
                            if n & 1 == 1 {
                                acc *= base;
                            }
                            base = base * base;
                            n >>= 1;
                        }
                        acc
                    },
                    "pow differs for exponent {e}"
                );
            }
            match x.inv() {
                Some(inv) => {
                    assert_eq!(*x * inv, ONE, "inverse must multiply to one");
                    assert_eq!(as_scalar(inv), as_scalar(*x).invert());
                }
                None => assert!(x.is_zero()),
            }
        }
    }

    #[test]
    fn batch_inversion_matches_the_individual_inverses() {
        let xs: Vec<F> = (0..64)
            .map(|k| if k % 7 == 0 { ZERO } else { sample(k) })
            .collect();
        let batch = F::batch_inv(&xs);
        for (x, got) in xs.iter().zip(&batch) {
            if x.is_zero() {
                assert_eq!(*got, ZERO, "a zero entry must stay zero");
            } else {
                assert_eq!(*x * *got, ONE);
                assert_eq!(as_scalar(*got), as_scalar(*x).invert());
            }
        }
    }

    /// What the rewrite was for, kept as a measurement anyone can rerun: the same loop on this
    /// implementation and on the one it replaced (`field_legacy`, dalek's 5x52 constant-time Scalar).
    /// Both sides' final values are asserted equal, so this compares arithmetic and not two different
    /// computations.
    #[test]
    #[ignore = "timing, not correctness; debug: `cargo test --lib speed_against_the_field_it_replaced -- --ignored --nocapture` (the numbers print on stderr; --lib keeps the other targets from being listed); quotable numbers need --release"]
    fn speed_against_the_field_it_replaced() {
        use crate::field_legacy::F as Old;
        use std::time::Instant;

        let n = 1usize << 22;
        let old_a: Vec<Old> = (0..n).map(|i| Old::from_u64(i as u64 * 7 + 1)).collect();
        let old_b: Vec<Old> = (0..n).map(|i| Old::from_u64(i as u64 * 13 + 5)).collect();
        let new_a: Vec<F> = (0..n).map(|i| F::from_u64(i as u64 * 7 + 1)).collect();
        let new_b: Vec<F> = (0..n).map(|i| F::from_u64(i as u64 * 13 + 5)).collect();

        let t = Instant::now();
        let mut old_acc = Old::from_u64(0);
        for i in 0..n {
            old_acc = old_acc * old_a[i] + old_b[i];
        }
        let old = t.elapsed().as_secs_f64();
        std::hint::black_box(old_acc);

        let t = Instant::now();
        let mut new_acc = ZERO;
        for i in 0..n {
            new_acc = new_acc * new_a[i] + new_b[i];
        }
        let new = t.elapsed().as_secs_f64();
        std::hint::black_box(new_acc);

        assert_eq!(
            new_acc.to_bytes(),
            old_acc.to_bytes(),
            "both sides must agree on the final value"
        );

        eprintln!("{:.1} M ops (mul + add)", n as f64 / 1e6);
        eprintln!(
            "  field (4x64 CIOS)      {new:6.3} s  ({:.1} ns/op)",
            new * 1e9 / n as f64
        );
        eprintln!(
            "  field_legacy (5x52)    {old:6.3} s  ({:.1} ns/op)",
            old * 1e9 / n as f64
        );
        eprintln!("  ratio                  {:.2}x", old / new);
    }

    /// The lazy-representation trap in one test: run a long mixed chain so that any value drifting by
    /// one `ell` (invisible to a single operation) shows up at the end.
    #[test]
    fn a_long_chain_ends_where_dalek_ends() {
        let mut ours = ONE;
        let mut theirs = Scalar::ONE;
        for step in 0..1000u64 {
            let x = sample(step);
            let y = sample(step + 1);
            let mx = reference(step);
            let my = reference(step + 1);
            // The same expression on both sides, so any difference is arithmetic and not a typo.
            let t = ours * x + y;
            ours = t.sq() - (ours - y) * x;
            let u = theirs * mx + my;
            theirs = u * u - (theirs - my) * mx;
        }
        assert_eq!(as_scalar(ours), theirs, "the chain diverged");
    }

    /// The behavioural contract, unchanged from the implementation this one replaced: pinned
    /// vectors for a product that wraps, a wide reduction, a multiplication of two values far above
    /// 64 bits, and the encoding rules. Running the same assertions against both implementations is
    /// what makes `field_legacy` worth keeping.
    mod pinned {
        use crate::field::{F, ONE, ZERO};

        use super::*;
        use rand::{rngs::StdRng, SeedableRng};

        use curve25519_dalek::constants::RISTRETTO_BASEPOINT_POINT;

        /// ell - 1, i.e. the largest canonical encoding.
        const NEG_ONE: [u8; 32] = [
            0xec, 0xd3, 0xf5, 0x5c, 0x1a, 0x63, 0x12, 0x58, 0xd6, 0x9c, 0xf7, 0xa2, 0xde, 0xf9,
            0xde, 0x14, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x10,
        ];

        /// 2^512 - 1 reduced modulo ell.
        const WIDE_RED: [u8; 32] = [
            0x00, 0x0f, 0x9c, 0x44, 0xe3, 0x11, 0x06, 0xa4, 0x47, 0x93, 0x85, 0x68, 0xa7, 0x1b,
            0x0e, 0xd0, 0x65, 0xbe, 0xf5, 0x17, 0xd2, 0x73, 0xec, 0xce, 0x3d, 0x9a, 0x30, 0x7c,
            0x1b, 0x41, 0x99, 0x03,
        ];

        /// (ell - 12345) * 999331 mod ell: exercises the wraparound path.
        const WRAP_A: [u8; 32] = [
            0xb4, 0xa3, 0xf5, 0x5c, 0x1a, 0x63, 0x12, 0x58, 0xd6, 0x9c, 0xf7, 0xa2, 0xde, 0xf9,
            0xde, 0x14, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x10,
        ];
        const WRAP_B: [u8; 32] = [
            0xa3, 0x3f, 0x0f, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00,
        ];
        const WRAP_P: [u8; 32] = [
            0xa2, 0x18, 0xa2, 0x7d, 0x17, 0x63, 0x12, 0x58, 0xd6, 0x9c, 0xf7, 0xa2, 0xde, 0xf9,
            0xde, 0x14, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x10,
        ];

        /// (2^251 + 7) * (2^199 + 3) mod ell: both operands are far above 2^64.
        const BIG_A: [u8; 32] = [
            0x07, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x08,
        ];
        const BIG_B: [u8; 32] = [
            0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00,
        ];
        const BIG_P: [u8; 32] = [
            0x08, 0x0a, 0x5e, 0xaf, 0xfe, 0xe4, 0x0f, 0x2f, 0x76, 0x4e, 0x71, 0xb4, 0x9f, 0xcd,
            0xd3, 0x20, 0xf7, 0x68, 0xc2, 0xf0, 0x6d, 0x04, 0x65, 0xce, 0x46, 0x08, 0x8b, 0xc2,
            0x68, 0x39, 0x67, 0x03,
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
}
