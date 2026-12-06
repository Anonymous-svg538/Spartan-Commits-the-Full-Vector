//! Statement binding: a proof must not transfer to a different circuit.
//!
//! The Fiat-Shamir transcript absorbs the shape, the public input, and a digest of the three
//! constraint matrices (`absorb_statement`), so two instances that differ in one matrix entry get
//! different challenges. This file pins that: a proof for one circuit is rejected by a verifier
//! holding another that differs in a single entry.
//!
//! Before the digest existed the transcript bound only the shape and `io` (finding F7 in
//! `audits/2026-12-05-red-team.md`), and the two instances shared every challenge. The separation
//! then rested entirely on the verifier's matrix evaluation at the end of sum-check #2 -- a single
//! random linear equation in the matrix entries, which a prover who chose the matrices after seeing
//! the challenges could satisfy by construction. That was sound only while the verifier owned
//! `inst`, which nothing in the code stated.

use spartan_v1::field::ONE;
use spartan_v1::protocol::{encode, prove, verify};
use spartan_v1::r1cs::{Instance, TripletMat};
use spartan_v1::test_support::chain_instance;

#[test]
fn a_proof_does_not_transfer_to_a_circuit_that_differs_in_one_entry() {
    let (inst, w) = chain_instance(2, 1 << 8);
    let pp = encode(&inst);
    let proof = prove(&pp, &inst, &w).expect("honest");
    assert!(verify(&pp, &inst, &proof).is_ok());

    // Same shape, same `io`, one entry of `A` shifted: the statement the verifier holds is a
    // different circuit, and the matrix digest is what tells the transcript so.
    let mut entries: Vec<(usize, usize, _)> = inst.a.entries().collect();
    let (i, j, v) = entries[0];
    entries[0] = (i, j, v + ONE);
    let a2 = TripletMat::new(inst.shape.num_vars, &entries);

    let other = Instance::new(
        inst.shape,
        a2,
        inst.b.clone(),
        inst.c.clone(),
        inst.io.clone(),
    );
    assert!(verify(&pp, &other, &proof).is_err());

    // The changed circuit is a different statement even though the rest of what the transcript sees
    // (shape, public input) is identical: the digest is the only thing that separates them.
    assert_eq!(other.shape, inst.shape);
    assert_eq!(other.io, inst.io);
    assert_ne!(other.matrices_digest(), inst.matrices_digest());
}

#[test]
fn a_reordered_matrix_is_the_same_circuit() {
    let (inst, w) = chain_instance(2, 1 << 8);
    let pp = encode(&inst);
    let proof = prove(&pp, &inst, &w).expect("honest");

    // The same triplets in reverse order describe the same matrix -- `M * z` does not care about
    // storage order -- so the digest has to agree, or a prover and a verifier that build the same
    // circuit in different orders would end up with different challenges and an invalid proof.
    let mut entries: Vec<(usize, usize, _)> = inst.a.entries().collect();
    entries.reverse();
    let a2 = TripletMat::new(inst.shape.num_vars, &entries);

    let other = Instance::new(
        inst.shape,
        a2,
        inst.b.clone(),
        inst.c.clone(),
        inst.io.clone(),
    );
    assert_eq!(other.matrices_digest(), inst.matrices_digest());
    assert!(verify(&pp, &other, &proof).is_ok());
}
