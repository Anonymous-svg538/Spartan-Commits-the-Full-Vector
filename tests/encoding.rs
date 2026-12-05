//! Theorem 4.1: the encoding vanishes on satisfiable instances and is non-zero on violated
//! ones, and `G` has the shape the first sum-check expects (2^s values, one per cube point).
//!
//! Uses only the public API, so this also serves as a usage example. The per-function
//! properties (closed form against the definition, error paths, the linear combination)
//! live in the unit tests next to the code.

use spartan_v1::encoding::g_cube;
use spartan_v1::field::{F, ZERO};
use spartan_v1::test_support::{point, two_mul_instance, two_mul_witness};

#[test]
fn g_vanishes_iff_satisfiable() {
    let inst = two_mul_instance(42);
    let good = inst.z(&two_mul_witness());
    assert!(inst.is_satisfied(&good));

    let mut bad_w = two_mul_witness();
    bad_w[2] = F::from_u64(5); // 2*3 != 5 breaks row 0; 5*4 != 24 breaks row 1
    let bad = inst.z(&bad_w);
    assert!(!inst.is_satisfied(&bad));

    // One non-cube tau is enough here: at a cube point the sum would collapse to a single
    // table entry and could be zero even for a violated instance.
    let tau = point(&[3, 5, 7]);
    let sum = |z: &[F]| -> F { g_cube(&inst, z, &tau).iter().fold(ZERO, |a, b| a + *b) };
    assert!(
        sum(&good).is_zero(),
        "G must sum to zero on a satisfiable instance"
    );
    assert!(
        !sum(&bad).is_zero(),
        "one wrong witness entry must make the sum non-zero"
    );
}

#[test]
fn g_has_the_shape_the_protocol_expects() {
    let inst = two_mul_instance(42);
    let z = inst.z(&two_mul_witness());
    let tau = point(&[3, 5, 7]);
    let s = inst.shape.s();

    // G is s-variate: 2^s entries, one per cube point -- the size the first sum-check consumes.
    assert_eq!(s, 3);
    assert_eq!(g_cube(&inst, &z, &tau).len(), 1 << s);
}
