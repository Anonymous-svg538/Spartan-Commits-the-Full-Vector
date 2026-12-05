//! Fixtures and oracles shared by the unit tests of several modules.
//!
//! Compiled only for `cargo test`: `lib.rs` declares this module behind `#[cfg(test)]`, so it
//! disappears from production builds. Keep it that way -- nothing here belongs in the proof.

use crate::field::{F, ONE};
use crate::r1cs::{Instance, Shape, TripletMat};

/// A chain instance of `m` constraints and `m` variables (m a power of two), with one public
/// value.
///
/// Every row is one multiplication and every matrix has exactly `m` non-zeros:
///   row r < m-2:   z[r+1] * z[0] = z[r+2]
///   row m-2:       z[0]   * z[1] = z[0]
///   row m-1:       z[1]   * z[1] = z[1]
///
/// With `z = (io, 1, io, io^2, ...)` every row holds, and the witness is deliberately not constant:
/// a transposed index in any of the matrix routines then changes the proof instead of cancelling.
pub fn chain_instance(io: u64, m: usize) -> (Instance, Vec<F>) {
    assert!(
        m.is_power_of_two() && m >= 8,
        "m must be a power of two, at least 8"
    );
    let io = F::from_u64(io);
    let mut z = vec![io, ONE];
    while z.len() < m {
        let next = z[z.len() - 1] * io;
        z.push(next);
    }

    let mut a = Vec::with_capacity(m);
    let mut b = Vec::with_capacity(m);
    let mut c = Vec::with_capacity(m);
    for r in 0..m - 2 {
        a.push((r, r + 1, ONE));
        b.push((r, 0, ONE));
        c.push((r, r + 2, ONE));
    }
    a.push((m - 2, 0, ONE));
    b.push((m - 2, 1, ONE));
    c.push((m - 2, 0, ONE));
    a.push((m - 1, 1, ONE));
    b.push((m - 1, 1, ONE));
    c.push((m - 1, 1, ONE));

    // The layout for this circuit, computed the way a caller should: one public entry, `m - 2`
    // private variables, `m` non-zeros per matrix.
    let shape = Shape::for_circuit(1, m - 2, m);
    assert_eq!((shape.num_io, shape.num_vars), (1, m));
    let inst = Instance::new(
        shape,
        TripletMat::new(m, &a),
        TripletMat::new(m, &b),
        TripletMat::new(m, &c),
        vec![io],
    );
    (inst, z[2..].to_vec())
}

/// Turns a list of small integers into field elements, so test vectors can be written inline.
pub fn point(xs: &[u64]) -> Vec<F> {
    xs.iter().map(|&x| F::from_u64(x)).collect()
}

/// The cube vertex numbered `i`, as a point: its `s` bits, most significant first.
pub fn vertex(i: usize, s: usize) -> Vec<F> {
    (0..s)
        .rev()
        .map(|bit| F::from_u64(((i >> bit) & 1) as u64))
        .collect()
}

/// The smallest instance with two real multiplication rows: m = 8 (three cube bits), one public
/// value, and a witness such that both rows hold.
///   row 0: z2 * z3 = z4   (w0 * w1 = w2)
///   row 1: z4 * z5 = z6   (w2 * w3 = w4)
/// The other six rows are 0 * 0 = 0, the padding that makes m a power of two.
pub fn two_mul_instance(io: u64) -> Instance {
    let shape = Shape {
        num_vars: 8,
        num_io: 1,
        num_nonzeros: 2,
    };
    let one = F::from_u64(1);
    let a = TripletMat::new(8, &[(0, 2, one), (1, 4, one)]);
    let b = TripletMat::new(8, &[(0, 3, one), (1, 5, one)]);
    let c = TripletMat::new(8, &[(0, 4, one), (1, 6, one)]);
    Instance::new(shape, a, b, c, vec![F::from_u64(io)])
}

/// `two_mul_witness()` satisfies `two_mul_instance(..)`: 2*3 = 6 and 6*4 = 24.
pub fn two_mul_witness() -> Vec<F> {
    [2u64, 3, 6, 4, 24, 5]
        .iter()
        .map(|&v| F::from_u64(v))
        .collect()
}

/// Independent per-bit `eq~(a, r)`: the oracle the module tests compare their code against.
///
/// Written straight from the definition, deliberately unlike `eq_evals` (doubling recursion) and
/// unlike `Matrix::eval` (sparse walk), so a bug in either has to show up as a mismatch here.
pub fn brute_eq(a: usize, r: &[F]) -> F {
    let k = r.len();
    let mut acc = ONE;
    for (i, &ri) in r.iter().enumerate() {
        let bit = (a >> (k - 1 - i)) & 1;
        acc *= if bit == 1 { ri } else { ONE - ri };
    }
    acc
}
