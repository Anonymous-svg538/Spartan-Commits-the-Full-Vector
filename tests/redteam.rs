//! Adversarial inputs the parser and the verifier must survive.
//!
//! `tests/tamper.rs` changes one thing about an otherwise honest proof and checks that the
//! verifier says no. This file attacks the boundary instead: the wire format is fed truncated,
//! padded, non-canonical and self-contradictory bytes, and the in-memory `Proof` is built with
//! shapes the prover never produces. The properties asserted are:
//!
//! - every malformed input is an `Err`, never a panic and never an accept;
//! - a parsed proof is bound to its instance, so it does not transfer to another one;
//! - a single flipped bit anywhere in the serialized proof is either unparseable or rejected;
//! - an algebraic transform of a valid proof -- scaling its values, shifting its commitment,
//!   reordering its messages, exchanging its proofs -- is not another valid proof: the transcript
//!   binds the values, not just their shapes.
//!
//! Nothing here is about wall-clock time: the properties are shape and verdict, so they hold on
//! any machine.

use spartan_v1::errors::SpartanError;
use spartan_v1::field::{F, ONE, ZERO};
use spartan_v1::group;
use spartan_v1::pcs::hyrax::{self, Commitment};
use spartan_v1::proof::Proof;
use spartan_v1::protocol::{encode, prove, verify};
use spartan_v1::protocol::{G_DEGREE, M_DEGREE};
use spartan_v1::r1cs::Instance;
use spartan_v1::sumcheck::RoundPoly;
use spartan_v1::test_support::chain_instance;

// A small instance and a short sweep: every property below is a shape or a verdict, and the
// mutation test costs one verification per mutation. At `2^10` with 256 flips the debug build
// spent 25 s on this file, which the mutation runner pays once per mutant; `2^4` with 64 flips
// costs 1.3 s for the same evidence, because none of these checks depends on the cube's size.
const M: usize = 1 << 4;
const FLIPS: u64 = 64;

fn honest() -> (Instance, Vec<F>) {
    chain_instance(2, M)
}

/// A parsed proof that says the statement holds.
fn accepted() -> (Instance, hyrax::Params, Proof) {
    let (inst, w) = honest();
    let pp = encode(&inst);
    let proof = prove(&pp, &inst, &w).expect("honest");
    assert!(
        verify(&pp, &inst, &proof).is_ok(),
        "the baseline must verify"
    );
    (inst, pp, proof)
}

/// Byte offset of the first field element after the header and sum-check #1's round list.
fn first_scalar_offset(s: usize) -> usize {
    let (rows, _) = hyrax::shape_of(M);
    4 + rows * 32 + s * (4 + G_DEGREE * 32)
}

#[test]
fn every_truncation_is_an_error() {
    let (_, _, proof) = accepted();
    let bytes = proof.to_bytes();
    for cut in 0..bytes.len() {
        assert!(
            Proof::from_bytes(&bytes[..cut]).is_err(),
            "a {cut}-byte prefix parsed as a proof"
        );
    }
}

#[test]
fn an_empty_proof_is_an_error() {
    assert!(Proof::from_bytes(&[]).is_err());
}

#[test]
fn trailing_bytes_are_an_error() {
    let (_, _, proof) = accepted();
    let mut bytes = proof.to_bytes();
    bytes.push(0);
    assert!(Proof::from_bytes(&bytes).is_err(), "trailing byte ignored");
}

#[test]
fn a_non_canonical_scalar_is_an_error() {
    // `0xff..ff` is larger than the modulus, so `F::from_bytes` must refuse it. The scalar is
    // `v_A`; a parser that reduced it mod `ell` instead would make two byte strings the same
    // proof and break the transcript's binding to the wire.
    let (inst, _, proof) = accepted();
    let s = inst.shape.s();
    let mut bytes = proof.to_bytes();
    let at = first_scalar_offset(s);
    bytes[at..at + 32].copy_from_slice(&[0xff; 32]);
    assert!(Proof::from_bytes(&bytes).is_err());
}

#[test]
fn a_round_count_larger_than_the_buffer_is_an_error() {
    // Four bytes suffice, and must: the guard has to fire before anything is allocated, and a
    // header claiming `2^32 - 1` rounds is the largest the wire can carry -- its `2^s` overflows
    // a 64-bit usize, so the checked shift in `from_bytes` refuses it. Pin the *reason*, not just
    // "some Err": the same four bytes also fail the truncation check, and an `is_err()` that
    // stays green after the guard is replaced by a small fallback proves nothing (mutation #38
    // disables the shift guard and dies on this assertion). The checked multiply in `read_rounds`
    // never sees this input -- on 64-bit, `count * 100` fits usize for every wire-representable
    // count, so that guard exists for 32-bit platforms only.
    let mut bytes = Vec::new();
    bytes.extend(u32::MAX.to_le_bytes());
    assert_eq!(
        Proof::from_bytes(&bytes),
        Err(SpartanError::ProofMalformed {
            reason: "round count too large: 2^s does not fit this platform's usize"
        })
    );
}

#[test]
fn a_header_round_count_that_disagrees_with_the_body_is_an_error() {
    let (inst, _, proof) = accepted();
    let s = inst.shape.s();
    let mut bytes = proof.to_bytes();
    bytes[0..4].copy_from_slice(&((s + 1) as u32).to_le_bytes());
    assert!(Proof::from_bytes(&bytes).is_err());
}

#[test]
fn a_round_polynomial_with_too_few_samples_is_rejected() {
    let (inst, pp, mut proof) = accepted();
    proof.rounds_g[0] = RoundPoly::new(vec![ZERO; G_DEGREE - 1]);
    assert!(matches!(
        verify(&pp, &inst, &proof),
        Err(SpartanError::RoundPolyMalformed { round: 0, .. })
    ));
}

#[test]
fn a_round_polynomial_with_too_many_samples_is_rejected() {
    let (inst, pp, mut proof) = accepted();
    proof.rounds_g[1] = RoundPoly::new(vec![ONE; G_DEGREE + 1]);
    assert!(matches!(
        verify(&pp, &inst, &proof),
        Err(SpartanError::RoundPolyDegreeExceeded { round: 1, .. })
    ));
}

#[test]
fn the_two_round_lists_cannot_be_exchanged() {
    // Both lists have `s` messages, so the count check passes; the sample counts differ (3 and 2),
    // which is what the per-round length check is for.
    let (inst, pp, mut proof) = accepted();
    std::mem::swap(&mut proof.rounds_g, &mut proof.rounds_m);
    assert!(verify(&pp, &inst, &proof).is_err());
    assert_eq!(proof.rounds_g.len(), proof.rounds_m.len());
    assert_eq!(G_DEGREE, 3);
    assert_eq!(M_DEGREE, 2);
}

#[test]
fn a_commitment_of_the_wrong_width_is_rejected() {
    let (inst, pp, mut proof) = accepted();
    let (rows, _) = hyrax::shape_of(M);
    proof.commitment =
        Commitment::from_bytes(&vec![0u8; (rows - 1) * 32]).expect("identities are canonical");
    assert!(matches!(
        verify(&pp, &inst, &proof),
        Err(SpartanError::ProofMalformed { .. })
    ));
}

#[test]
fn a_proof_does_not_transfer_to_another_instance() {
    // Same shape, same parameters, different circuit: the commitment is bound to the statement by
    // the transcript, so the proof must not verify.
    let (_inst, _, proof) = accepted();
    let (other, _) = chain_instance(3, M);
    let pp_other = encode(&other);
    assert!(verify(&pp_other, &other, &proof).is_err());
}

#[test]
fn a_single_flipped_bit_is_never_accepted() {
    // A deterministic sweep: 64 mutations of the serialized proof. A mutation either fails to
    // parse (non-canonical point or scalar, a length that no longer fits) or parses into a proof
    // whose transcript differs, so `verify` must reject it. An accept would be a soundness bug.
    let (inst, pp, proof) = accepted();
    let base = proof.to_bytes();
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    let mut parsed = 0;
    for _ in 0..FLIPS {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;

        let at = (z as usize) % base.len();
        let bit = ((z >> 32) % 8) as u8;
        let mut bytes = base.clone();
        bytes[at] ^= 1 << bit;

        if let Ok(bad) = Proof::from_bytes(&bytes) {
            parsed += 1;
            assert!(
                verify(&pp, &inst, &bad).is_err(),
                "bit {bit} of byte {at} was accepted"
            );
        }
    }
    assert!(
        parsed > 0,
        "no mutation parsed, so the sweep proves nothing"
    );
}

#[test]
fn a_scaled_proof_is_rejected() {
    // The classic malleability transform: multiply every scalar-valued component by two. The
    // commitment is untouched, so the round chains stay definitional (`g(1)` is derived from the
    // claim) and the break surfaces at the final comparison of sum-check #1, where the honest
    // identity `g(r_x) = (va*vb - vc) * eq~(tau, r_x)` no longer holds. A verifier that accepted
    // any multiple of an honest proof would accept this one.
    let (inst, pp, mut proof) = accepted();
    let two = ONE + ONE;
    for r in &mut proof.rounds_g {
        *r = RoundPoly::new(r.samples().iter().map(|s| *s * two).collect());
    }
    for v in &mut proof.v_abc {
        *v *= two;
    }
    for r in &mut proof.rounds_m {
        *r = RoundPoly::new(r.samples().iter().map(|s| *s * two).collect());
    }
    proof.v_z *= two;
    assert!(matches!(
        verify(&pp, &inst, &proof),
        Err(SpartanError::ClaimMismatch)
    ));
}

#[test]
fn a_shifted_commitment_is_rejected() {
    // Hyrax commitments are homomorphic: adding the same point to every row yields a *valid*
    // commitment -- one element per row, all canonical -- to a shifted vector. Well-formedness is
    // therefore not the bar, and `a_commitment_of_the_wrong_width_is_rejected` cannot see this
    // one because the width is unchanged. The transcript absorbs the commitment, so the
    // challenges move and the evaluation proof, built for the unshifted rows, no longer settles
    // the claim.
    let (inst, pp, mut proof) = accepted();
    let shift = group::generators(0x53_48_49_46_54, 1)[0]; // any fixed non-identity point
    let shifted: Vec<u8> = proof
        .commitment
        .elements()
        .iter()
        .flat_map(|p| (*p + shift).to_bytes())
        .collect();
    proof.commitment =
        Commitment::from_bytes(&shifted).expect("a sum of points is a canonical point");
    // The commitment is absorbed first, so `r_x` moves; the final comparison of sum-check #1
    // holds for the honest prover only at the transcript-chosen point, and the moved point
    // breaks it.
    assert!(matches!(
        verify(&pp, &inst, &proof),
        Err(SpartanError::ClaimMismatch)
    ));
}

#[test]
fn the_two_evaluation_proofs_cannot_be_swapped() {
    // Both proofs have the same shape and both parse; the only difference is which claim each is
    // about (`v_Z` at `r_y` vs the public block at its point). The transcript absorbs them in a
    // fixed order, so exchanging them moves the challenges and each group equation loses its
    // proof. A verifier that checked only shapes and lengths would accept this swap.
    let (inst, pp, mut proof) = accepted();
    std::mem::swap(&mut proof.eval, &mut proof.public_eval);
    // The `v_Z` evaluation runs first, against the swapped-in public-block proof at `r_y`: the
    // rounds were built for a different point and claim, so the group equation fails.
    assert!(matches!(
        verify(&pp, &inst, &proof),
        Err(SpartanError::CommitmentMismatch)
    ));
}

#[test]
fn a_reordered_round_message_is_rejected() {
    // F5 in `audits/2026-12-05-red-team.md`: the transcript does not absorb the round index. The
    // note argued that is harmless because the claim chain orders the rounds; this pins the
    // general case, which the shape checks cannot see -- every round of one sum-check carries the
    // same sample count (3 and 2), so a swap parses and passes every degree bound. What rejects
    // it is the claim chain itself, at the comparisons that follow.
    let (inst, pp, mut proof) = accepted();
    proof.rounds_g.swap(0, 1);
    // The swapped-in polynomial fails the final comparison of sum-check #1 at the moved `r_x`.
    assert!(matches!(
        verify(&pp, &inst, &proof),
        Err(SpartanError::ClaimMismatch)
    ));

    let (inst, pp, mut proof) = accepted();
    proof.rounds_m.swap(0, 1);
    // Same class on the other list: the message move changes `r_y`, and the `v_Z` evaluation --
    // built for the honest point -- fails first.
    assert!(matches!(
        verify(&pp, &inst, &proof),
        Err(SpartanError::CommitmentMismatch)
    ));
}

#[test]
fn a_non_canonical_point_is_an_error() {
    // The scalar analogue (`a_non_canonical_scalar_is_an_error`) pins one field slot; this pins a
    // group slot. `0xff..ff` is above p, so it is not a canonical ristretto255 encoding: a parser
    // that reduced or wrapped it would turn two byte strings into one proof and break the
    // transcript's binding to the wire.
    let (_, _, proof) = accepted();
    let mut bytes = proof.to_bytes();
    // The commitment starts right after the `u32 s` header.
    bytes[4..36].copy_from_slice(&[0xff; 32]);
    assert!(matches!(
        Proof::from_bytes(&bytes),
        Err(SpartanError::ProofMalformed { .. })
    ));
}
