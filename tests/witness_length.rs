//! Witness lengths that are not powers of two.
//!
//! The layout's `m` is the cube, and the witness fills what is left of it: `m - |io| - 1` entries. That
//! number is almost never a power of two -- one public entry and `m = 16` give fourteen -- and the crate has
//! to work there, because a circuit with thirteen private variables is an ordinary circuit.
//!
//! Upstream cannot express it: `R1CSShape::new` asserts `num_vars.next_power_of_two() == num_vars`
//! (`r1cs.rs:106` of the pinned reference), so the same circuit has to declare sixteen variables and its
//! `|Z| = 2*|w|` becomes 32 entries against this crate's 16. This file pins that difference as behaviour,
//! not as a claim: the circuit below proves and verifies at `m = 16` with a fourteen-entry witness, and a
//! thirteen-entry witness is refused with both numbers in the message.

use spartan_v1::field::F;
use spartan_v1::protocol::{encode, prove, verify};
use spartan_v1::r1cs::{Instance, Shape, TripletMat};

/// Private variables the circuit declares; the cube is the next one that holds them.
const PRIVATE: usize = 13;

fn build() -> Instance {
    let shape = Shape::for_circuit(1, PRIVATE, 2);
    let m = shape.num_vars;

    let one = F::from_u64(1);
    // `z = (io, 1, w)`. Two multiplication rows, the rest `0 * 0 = 0`:
    //   row 0: z2 * z3 = z4
    //   row 1: z4 * z5 = z6
    let a = TripletMat::new(m, &[(0, 2, one), (1, 4, one)]);
    let b = TripletMat::new(m, &[(0, 3, one), (1, 5, one)]);
    let c = TripletMat::new(m, &[(0, 4, one), (1, 6, one)]);
    Instance::new(shape, a, b, c, vec![F::from_u64(42)])
}

/// 2 * 3 = 6, then 6 * 4 = 24; the rest of the thirteen variables are zero, and one more zero fills the cube.
fn witness(inst: &Instance) -> Vec<F> {
    let mut w = vec![F::from_u64(0); inst.shape.num_vars - inst.shape.num_io - 1];
    for (i, v) in [2u64, 3, 6, 4, 24, 5].iter().enumerate() {
        w[i] = F::from_u64(*v);
    }
    w
}

#[test]
fn a_fourteen_entry_witness_is_not_a_power_of_two_and_still_works() {
    let inst = build();
    assert_eq!((inst.shape.num_io, inst.shape.num_vars), (1, 16));
    let w = witness(&inst);
    assert_eq!(w.len(), 14);
    assert!(!w.len().is_power_of_two());

    let pp = encode(&inst);
    let proof = prove(&pp, &inst, &w).expect("honest");
    verify(&pp, &inst, &proof).expect("honest");
}

#[test]
fn the_witness_has_to_fill_the_cube_exactly() {
    let inst = build();
    let w = witness(&inst);
    let short = &w[..PRIVATE];

    let msg = std::panic::catch_unwind(|| inst.z(short))
        .expect_err("thirteen entries cannot fill a sixteen-entry cube");
    let msg = msg
        .downcast_ref::<String>()
        .expect("the assertion carries a message");
    assert!(msg.contains("needs 14 witness entries, 13 given"), "{msg}");
    assert!(msg.contains("Shape::for_circuit"), "{msg}");
}
