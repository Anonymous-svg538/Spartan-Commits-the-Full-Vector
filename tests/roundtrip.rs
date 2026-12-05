//! A true statement must be accepted and a false one rejected.
//!
//! Driven by the chain circuit of `test_support`: 2^10 constraints, a witness that grows by a factor
//! of `io` per step, so a wrong index anywhere in the matrix routines shows up as a failed proof
//! rather than cancelling out.

use spartan_v1::errors::SpartanError;
use spartan_v1::field::ONE;
use spartan_v1::pcs::hyrax;
use spartan_v1::proof::Proof;
use spartan_v1::protocol::{encode, prove, verify};
use spartan_v1::test_support::chain_instance;

const M: usize = 1 << 10;

#[test]
fn accepts_satisfiable_instance() {
    let (inst, w) = chain_instance(2, M);
    let pp = encode(&inst);
    let proof = prove(&pp, &inst, &w).expect("the chain witness satisfies every row");
    assert_eq!(verify(&pp, &inst, &proof), Ok(()));
}

#[test]
fn rejects_unsatisfiable_instance() {
    let (inst, mut w) = chain_instance(2, M);
    w[3] += ONE;
    let pp = encode(&inst);
    // The only way to "prove" a false statement is to be dishonest, and this prover is not: it
    // refuses as soon as the encoded sum is non-zero.
    assert_eq!(
        prove(&pp, &inst, &w).err(),
        Some(SpartanError::InstanceUnsatisfied)
    );
}

#[test]
fn proof_roundtrips_through_serialization() {
    // The proof still verifies after a serialization round trip, and its byte length is what
    // `byte_len` predicts -- the basis for comparing against 48 KB.
    let (inst, w) = chain_instance(2, M);
    let pp = encode(&inst);
    let proof = prove(&pp, &inst, &w).expect("honest");

    let bytes = proof.to_bytes();
    assert_eq!(
        bytes.len(),
        proof.byte_len(),
        "byte_len must predict to_bytes"
    );
    let parsed = Proof::from_bytes(&bytes).expect("its own bytes must parse");
    assert_eq!(parsed, proof);
    assert_eq!(verify(&pp, &inst, &parsed), Ok(()));

    // The layout, term by term: header, one point per row of the Hyrax matrix, both sum-checks (each
    // round carries a 4-byte sample count in front of its samples -- `ell` of them, since `g(1)` is
    // left out), the three claimed evaluations, `Z~(r_y)`, and the two dot-product arguments at 128
    // bytes per halving round.
    let s = inst.shape.s();
    let (rows, cols) = hyrax::shape_of(M);
    let evaluation = cols.trailing_zeros() as usize * 128;
    let expected =
        4 + rows * 32 + s * (4 + 3 * 32) + 3 * 32 + s * (4 + 2 * 32) + 32 + 2 * evaluation;
    assert_eq!(bytes.len(), expected);
}
