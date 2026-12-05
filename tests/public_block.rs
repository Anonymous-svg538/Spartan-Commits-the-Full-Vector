//! The public block when `|io| + 1` is not a power of two.
//!
//! A circuit that declares ten public entries has a block of eleven, so `Shape::for_circuit` pads it to
//! fifteen and the layout's block -- `(io, 1)` -- is sixteen entries. Those five zeros are part of the
//! statement: the verifier computes its expected value from `(io, 1, 0, 0, 0, 0, 0)`, so a prover that
//! commits something else in those slots fails the closing check.
//!
//! This is the only fixture in the crate with more than one public entry (`chain_instance` and the
//! others all use `|io| = 1`), so this file is where the padded path runs end to end rather than being
//! covered by arithmetic alone.

use spartan_v1::field::F;
use spartan_v1::protocol::{encode, prove, verify};
use spartan_v1::r1cs::{Instance, Shape, TripletMat};

/// What the circuit declares; the layout pads the block to 16 entries.
const DECLARED_IO: usize = 10;
/// Private variables: 16 + 16 = 32, exactly one cube.
const PRIVATE: usize = 16;

fn build(io: &[F]) -> Instance {
    let shape = Shape::for_circuit(DECLARED_IO, PRIVATE, 2);
    let (num_io, m) = (shape.num_io, shape.num_vars);
    assert_eq!((num_io, m), (15, 32), "the padding this file is about");
    assert_eq!(io.len(), num_io, "the caller pads its own public entries");

    let one = F::from_u64(1);
    // `z = (io[0..15], 1, w[0..16])`. Two multiplication rows, the other thirty are `0 * 0 = 0`:
    //   row 0: z16 * z17 = z18   (w0 * w1 = w2)
    //   row 1: z18 * z19 = z20   (w2 * w3 = w4)
    let a = TripletMat::new(m, &[(0, 16, one), (1, 18, one)]);
    let b = TripletMat::new(m, &[(0, 17, one), (1, 19, one)]);
    let c = TripletMat::new(m, &[(0, 18, one), (1, 20, one)]);
    Instance::new(shape, a, b, c, io.to_vec())
}

/// 2 * 3 = 6, then 6 * 4 = 24; the rest of the private variables are unused and left at zero.
fn witness() -> Vec<F> {
    let mut w = vec![F::from_u64(0); PRIVATE];
    for (i, v) in [2u64, 3, 6, 4, 24].iter().enumerate() {
        w[i] = F::from_u64(*v);
    }
    w
}

/// Ten declared public entries, then the five zeros the block pays for.
fn padded_io() -> Vec<F> {
    let mut io: Vec<F> = (0..DECLARED_IO)
        .map(|i| F::from_u64(5 + 2 * i as u64))
        .collect();
    io.resize(15, F::from_u64(0));
    io
}

#[test]
fn a_circuit_with_ten_public_entries_verifies() {
    let inst = build(&padded_io());
    let pp = encode(&inst);
    let proof = prove(&pp, &inst, &witness()).expect("honest");
    verify(&pp, &inst, &proof).expect("honest");
}

#[test]
fn a_changed_padding_slot_is_refused() {
    let inst = build(&padded_io());
    let pp = encode(&inst);
    let proof = prove(&pp, &inst, &witness()).expect("honest");

    // Slot 12 is one of the five zeros -- the circuit says nothing about it, but the statement does.
    let mut io = padded_io();
    io[12] = F::from_u64(7);
    let other = build(&io);
    assert!(
        verify(&pp, &other, &proof).is_err(),
        "a proof for one padding must not verify against another"
    );
}

#[test]
fn a_changed_declared_entry_is_refused() {
    let inst = build(&padded_io());
    let pp = encode(&inst);
    let proof = prove(&pp, &inst, &witness()).expect("honest");

    let mut io = padded_io();
    io[3] += F::from_u64(1);
    let other = build(&io);
    assert!(verify(&pp, &other, &proof).is_err());
}
