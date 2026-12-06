//! Byte-level pinning of the arithmetic layer.
//!
//! The field is about to be reimplemented: `F` currently wraps dalek's `Scalar` (5 limbs of 52 bits,
//! Montgomery) and the plan is a hand-written 4x64-bit representation with lazy reduction. Canonical
//! arithmetic must survive that: same inputs, same 32-byte outputs, same proof bytes. These digests
//! are that constraint, written down before the rewrite rather than after it.
//!
//! What is pinned:
//!
//!   1. the bytes of a proof at 2^8, 2^10 and 2^12 (deterministic -- the prover draws its challenges
//!      from a transcript seeded with the shape and the instance, so there is no randomness);
//!   2. the outputs of the field operations whose implementation the rewrite replaces: `from_bytes`,
//!      `from_wide`, `pow`, `inv`, `batch_inv`, `sq` and the three basic operations on values at the
//!      edges of the range, where a lazy representation and a canonical one could disagree.
//!
//! A digest moving means one of two things. If the change was meant to alter the format or the
//! protocol, update the constant in the same commit and say why there. Otherwise it is a bug, and the
//! digests are here to make it a loud one rather than a proof that "sometimes" fails.
//!
//! Moved a second time, deliberately (2026-12-05): the transcript now absorbs a digest of the three
//! constraint matrices, so a proof is bound to the circuit and not only to its shape and public input
//! (finding F7 in `audits/2026-12-05-red-team.md`; `tests/statement_binding.rs` is the test). Proof
//! sizes are unchanged -- the digest is absorbed, not sent -- but every challenge moved, so every
//! digest above did.
//!
//! Moved once so far, deliberately (2026-12-04): a round message now carries `ell` samples instead of
//! `ell + 1`, because `g(1)` is determined by the claim (`g(0) + g(1) = e`) and the verifier
//! reconstructs it. That shortened the proof (2^8: 3,524 -> 3,012 B; 2^10: 4,756 -> 4,116 B; 2^12:
//! 6,500 -> 5,732 B) and changed every digest; see
//! `docs/notes/2026-12-04-the-value-the-verifier-can-compute.md`.
//!
//! Regenerate deliberately:
//!
//! ```text
//! cargo test --release --test golden -- --ignored regenerate --nocapture
//! ```

use sha3::{Digest, Sha3_512};

use spartan_v1::field::{F, ONE, ZERO};
use spartan_v1::proof::Proof;
use spartan_v1::protocol::{encode, prove, verify};
use spartan_v1::test_support::chain_instance;

/// The group order `ell`, little-endian. Written out rather than derived so that a typo in the
/// arithmetic cannot hide behind a constant computed by the same arithmetic.
const ELL: [u8; 32] = [
    0xed, 0xd3, 0xf5, 0x5c, 0x1a, 0x63, 0x12, 0x58, 0xd6, 0x9c, 0xf7, 0xa2, 0xde, 0xf9, 0xde, 0x14,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10,
];

/// `ell - 1`, the largest canonical value.
const ELL_MINUS_ONE: [u8; 32] = [
    0xec, 0xd3, 0xf5, 0x5c, 0x1a, 0x63, 0x12, 0x58, 0xd6, 0x9c, 0xf7, 0xa2, 0xde, 0xf9, 0xde, 0x14,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x10,
];

/// `(scale, expected SHA3-512 of the proof bytes, expected length)`.
const PROOFS: &[(usize, &str, usize)] = &[
    (8, "705a3b7d1a1f206857b2198a11173657ddc64b1d12f33da689183d582d93d0263b13a8c4716edf7c97ddab18912c2f4f2051ec4405338d743dc445a6d83f46fc", 3012),
    (10, "74c66b13d22030c6152113122ad79e2de6eea62afd8aa27b8d89b2e9ead840f8bfe906603f73efff4bf5651c8f19d2a86a57367784e639a094c850eb2bcdae5d", 4116),
    (12, "302e4437c69612505904f8f81e7ebc7057ca957e4146bfd9edd239a3d0785a4cbffda152627d3a1d7bd02284a6e0a5315408ff3d9d3e10565a2b219e6aa297f8", 5732),
];

/// SHA3-512 over the parts, concatenated, as lowercase hex.
fn digest(parts: &[&[u8]]) -> String {
    let mut h = Sha3_512::new();
    for p in parts {
        h.update(p);
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn field_bytes(values: &[F]) -> Vec<Vec<u8>> {
    values.iter().map(|f| f.to_bytes().to_vec()).collect()
}

/// Every field output the rewrite must preserve, in a fixed order.
fn field_fixture() -> String {
    let mut parts: Vec<Vec<u8>> = Vec::new();

    // Canonical decoding of the edges.
    let zero = F::from_bytes([0u8; 32]).expect("0 is canonical");
    let max = F::from_bytes(ELL_MINUS_ONE).expect("ell - 1 is canonical");
    let one = ONE;
    assert_eq!(zero, ZERO, "0 must decode to the zero element");
    assert_eq!(max + ONE, ZERO, "ell - 1 is one below the modulus");
    assert_eq!(
        F::from_bytes(ELL),
        None,
        "ell itself is not a canonical element"
    );

    // `from_wide` reduces a 512-bit input: 0, 1, `ell`, `ell + 1`, and all bits set.
    let mut wide = [0u8; 64];
    let wide_zero = F::from_wide(wide);
    wide[0] = 1;
    let wide_one = F::from_wide(wide);
    let mut wide_ell = [0u8; 64];
    wide_ell[..32].copy_from_slice(&ELL);
    let wide_ell = F::from_wide(wide_ell);
    let mut wide_ell_plus = [0u8; 64];
    wide_ell_plus[..32].copy_from_slice(&ELL_MINUS_ONE);
    let wide_ell_plus = F::from_wide(wide_ell_plus) + ONE;
    let wide_max = F::from_wide([0xff; 64]);
    assert_eq!(wide_zero, ZERO);
    assert_eq!(wide_one, ONE);
    assert_eq!(wide_ell, ZERO, "ell reduces to zero");
    assert_eq!(wide_ell_plus, ZERO, "ell - 1 + 1 reduces to zero");

    // Arithmetic at the top of the range, where a lazy representation could differ.
    let two = one + one;
    let three = two + one;
    let neg_one = -ONE;
    let prod_edge = max * max;
    let sq_edge = max.sq();
    let mixed = (max + two) * (max - three) + neg_one;

    // Exponentiation and inversion.
    let pow = three.pow(1000);
    let inv_small = two.inv().expect("2 is invertible");
    let inv_edge = max.inv().expect("ell - 1 is invertible");
    let inv_zero = ZERO.inv();
    assert_eq!(inv_zero, None, "zero has no inverse");
    assert_eq!(two * inv_small, ONE);
    assert_eq!(max * inv_edge, ONE);

    // Batch inversion, with a zero in the middle: the routine must carry the zero through.
    let batch = F::batch_inv(&[ONE, two, ZERO, three, max]);
    assert_eq!(batch[2], ZERO, "a zero factor stays zero");
    assert_eq!(three * batch[3], ONE);

    for v in [
        zero,
        one,
        max,
        two,
        three,
        neg_one,
        prod_edge,
        sq_edge,
        mixed,
        pow,
        inv_small,
        inv_edge,
        wide_zero,
        wide_one,
        wide_ell,
        wide_ell_plus,
        wide_max,
    ] {
        parts.push(v.to_bytes().to_vec());
    }
    parts.extend(field_bytes(&batch));

    // A long thin chain, so a change in associativity or reduction order has a place to show up.
    let mut acc = ONE;
    for i in 1..=64u64 {
        acc = acc * F::from_u64(i) + F::from_u64(i * i);
    }
    parts.push(acc.to_bytes().to_vec());

    let refs: Vec<&[u8]> = parts.iter().map(|p| p.as_slice()).collect();
    digest(&refs)
}

#[test]
fn proof_bytes_are_pinned() {
    for (scale, want, want_len) in PROOFS {
        let (inst, w) = chain_instance(2, 1usize << scale);
        let pp = encode(&inst);
        let proof = prove(&pp, &inst, &w).expect("the fixture witness satisfies the instance");
        let bytes = proof.to_bytes();

        assert_eq!(
            bytes.len(),
            *want_len,
            "2^{scale}: the proof length moved; a shorter or longer proof is a format change"
        );
        assert_eq!(
            digest(&[&bytes]),
            *want,
            "2^{scale}: the proof bytes moved. If that was deliberate, regenerate the constant; if not, the arithmetic or the protocol changed under it"
        );

        // The pinned bytes must still be the ones the verifier accepts.
        let back = Proof::from_bytes(&bytes).expect("the pinned bytes parse");
        assert_eq!(
            verify(&pp, &inst, &back),
            Ok(()),
            "2^{scale}: the pinned bytes must still verify"
        );
    }
}

#[test]
fn field_outputs_are_pinned() {
    assert_eq!(
        field_fixture(),
        "331160cbfef4cd37b82bba78aab4567d3290e8d1020d18552d8d6b54cc22b9073d788af7ad3a4307d70188ec6e9b4972e5cb23a001806fbb85d6177e3d239ef3",
        "the field produced different bytes for the same inputs -- see the module doc"
    );
}

/// Prints the current values in the form the constants take. Run it, read the output, replace the
/// constants, and say in the commit why they moved.
#[test]
#[ignore = "prints the digests instead of checking them; debug: `cargo test --test golden regenerate -- --ignored --nocapture` (the bytes are build-independent)"]
fn regenerate() {
    for (scale, _, _) in PROOFS {
        let (inst, w) = chain_instance(2, 1usize << scale);
        let pp = encode(&inst);
        let proof = prove(&pp, &inst, &w).expect("honest witness");
        let bytes = proof.to_bytes();
        println!("    ({scale}, \"{}\", {}),", digest(&[&bytes]), bytes.len());
    }
    println!("field: \"{}\"", field_fixture());
}
