//! Five tamper cases, each of which must be rejected.
//!
//! These five encode the three disciplines of Theorem A.1, the part of the project that must not be
//! delegated to an assistant. Each one changes exactly one thing about an otherwise honest proof or
//! its inputs, and asserts that the verifier says no. *Where* it says no is not pinned: an altered
//! message also alters the challenges derived from it, so the break surfaces at the first check that
//! depends on it rather than at the one the tampering "aimed" at.

use spartan_v1::field::{F, ONE};
use spartan_v1::pcs::hyrax::{self, Commitment};
use spartan_v1::proof::Proof;
use spartan_v1::protocol::{encode, prove, verify};
use spartan_v1::r1cs::Instance;
use spartan_v1::sumcheck::RoundPoly;
use spartan_v1::test_support::chain_instance;

const M: usize = 1 << 10;

fn honest() -> (Instance, Vec<F>) {
    chain_instance(2, M)
}

#[test]
fn tampered_witness_is_rejected() {
    let (inst, mut w) = honest();
    w[0] += ONE;
    let pp = encode(&inst);
    // A false statement cannot be proved: the prover refuses at the encoded sum.
    assert!(prove(&pp, &inst, &w).is_err());
}

#[test]
fn tampered_round_polynomial_is_rejected() {
    let (inst, w) = honest();
    let pp = encode(&inst);
    let mut proof = prove(&pp, &inst, &w).expect("honest");
    let mut samples = proof.rounds_g[2].samples().to_vec();
    samples[1] += ONE;
    proof.rounds_g[2] = RoundPoly::new(samples);
    assert!(verify(&pp, &inst, &proof).is_err());
}

#[test]
fn tampered_commitment_is_rejected() {
    let (inst, w) = honest();
    let pp = encode(&inst);
    let mut proof = prove(&pp, &inst, &w).expect("honest");
    // A commitment of identities is a valid value and is certainly not the one the transcript saw,
    // so this needs no access to the parameters. It has to be the layout's width -- `rows` points --
    // or `verify` would refuse it as malformed instead of as a mismatch.
    let (rows, _) = hyrax::shape_of(M);
    proof.commitment =
        Commitment::from_bytes(&vec![0u8; rows * 32]).expect("the identity is canonical");
    assert!(verify(&pp, &inst, &proof).is_err());
}

#[test]
fn tampered_public_input_is_rejected() {
    let (inst, w) = honest();
    let pp = encode(&inst);
    let proof = prove(&pp, &inst, &w).expect("honest");

    let mut other_io = inst.io.clone();
    other_io[0] += ONE;
    let other = Instance::new(
        inst.shape,
        inst.a.clone(),
        inst.b.clone(),
        inst.c.clone(),
        other_io,
    );
    assert!(verify(&pp, &other, &proof).is_err());
}

#[test]
fn oversized_round_polynomial_is_rejected() {
    // The parser is the first line of defence: a message with one sample too many never becomes a
    // `Proof`, so the degree bound is enforced on bytes rather than on trust.
    let (inst, w) = honest();
    let pp = encode(&inst);
    let proof = prove(&pp, &inst, &w).expect("honest");
    let mut bad = proof.to_bytes();

    // The first #1 round's sample count sits right after `s` and the commitment.
    let at = 4 + 32;
    bad[at..at + 4].copy_from_slice(&5u32.to_le_bytes());
    assert!(Proof::from_bytes(&bad).is_err());
}
