//! A toy commitment: one Pedersen commitment over the whole vector, opened naively. It has no
//! counterpart in the paper (closest in spirit: PC_naive, §7.1).
//!
//! Purpose: let `prove`/`verify` close the loop end to end while the real commitment is still
//! missing, so protocol bugs surface before they can hide behind the commitment layer.
//!
//! It is a commitment scheme, not a polynomial commitment: `eval_prove` has nothing succinct to
//! send, so it hands over the whole vector and `eval_verify` recomputes both the commitment and
//! the claimed value, in O(n). Succinctness -- the property that makes `PC` in §2.4 a polynomial
//! commitment -- is what `hyrax` adds, on top of the same Pedersen primitive.
//!
//! It must therefore never be used for the 2^20 numbers.
//!
//! Paper: §2.4 (printed pp. 11-12) for the syntax; §5.1 steps 12-14 (printed p. 20) for the use.
//!
//! Names here and there:
//!
//!   `setup` / `commit` / `open`   the paper's `PC.Setup` / `PC.Commit` / `PC.Open`
//!   `eval_prove` / `eval_verify`  the two sides of the paper's `PC.Eval` (P side, V side)
//!   `Params`                      the paper's `pp`
//!   `Params::gens`, `Params::h`   the generators inside `pp`; Hyrax calls them `g_i` and `h`
//!   `Commitment`                  the paper's `C`
//!   `values` in `commit`          the committed vector: the paper's `w`, here all of `Z`
//!   `blind`                       the Pedersen factor, the secret part of the paper's `S`
//!   `Opening`                     what the verifier receives: the paper's proof data for `Eval`,
//!                                 which in this toy is the vector and the factor themselves

use crate::field::F;
use crate::group::{self, Point};
use crate::mle;

pub const PAPER_REF: &str = "A stand-in for the real commitment; no counterpart in the paper (closest in spirit: PC_naive in §7.1)";

/// Seed of the generator derivation. Public and constant: there is no trapdoor to keep.
const SEED: u64 = 0x5370_6172_7461_6e31; // "Spartan1" as bytes, so a stale seed is recognisable

/// Fixed generators: one per vector entry, plus `h`, the blinding generator.
///
/// All `n + 1` must be independent: nobody may know a discrete-log relation among them. A known
/// relation between two value generators lets two different vectors share a commitment, which is
/// binding failing. A relation that involves the blinding generator also makes the commitment stop
/// being uniform given the message, which is hiding failing. Deriving them all from the same seed
/// and stream is what makes both hold in practice.
pub struct Params {
    /// One generator per vector entry (`g_i` in Hyrax). Not to be confused with the vector being
    /// committed, which is `values` in `commit`: same word, different object, which is why this
    /// field is named after what it holds.
    gens: Vec<Point>,
    /// The blinding generator, a public group element. The secret scalar that multiplies it is
    /// `blind` in `commit`, not this field -- keeping a point and a scalar under one name is how
    /// those two get swapped by mistake.
    h: Point,
}

/// One group element: 32 bytes, whatever the vector length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Commitment(Point);

/// Everything the verifier needs: the vector and the blinding factor.
///
/// Size is `(n + 1) * 32` bytes, which is the whole point of calling this one "toy".
///
/// A boxed struct rather than a tuple: the two fields are different kinds of thing (a vector and a
/// scalar), and a tuple would let a caller swap them positionally without the compiler noticing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opening {
    values: Vec<F>,
    blind: F,
}

/// Builds the parameters for vectors of length `len`: that many value generators plus one for
/// blinding.
///
/// `len` is the paper's `m` -- the number of entries of the committed vector -- not the paper's
/// `n`, which bounds the non-zeros per R1CS matrix (`Shape::num_nonzeros` here). The two differ by
/// orders of magnitude in practice, and the paper's own `PC_naive::Setup` (printed p. 24) takes the
/// other one.
///
/// The paper's parameter counts variables rather than entries -- `PC.Setup(1^lambda, log m)` -- so a
/// length-`m` vector is `setup(m)` here. Same coverage, different number: `2^(log m) = m`.
///
/// There is no separate security parameter: `lambda` is fixed by the curve -- ristretto255 gives
/// about 126 bits of discrete-log security, and the field order (about 2^252) bounds the protocol's
/// soundness error. Asking for a different `lambda` would mean replacing `group` and `field`, not
/// passing a number the function could honour.
pub fn setup(len: usize) -> Params {
    let mut points = group::generators(SEED, len + 1);
    let h = points.pop().expect("len + 1 generators were requested");
    Params { gens: points, h }
}

/// `C = sum_i values[i] * G_i + blind * H`.
///
/// The paper's `Commit` returns `(C, S)`, where `S` is the private state needed to open or evaluate
/// later. Here `S` is just `(values, blind)` -- the two arguments -- so nothing comes back but `C`;
/// `eval_prove` and `open` take those two explicitly instead of a state object. A real scheme
/// returns `S` because it holds randomness and layout the caller did not supply.
pub fn commit(pp: &Params, values: &[F], blind: F) -> Commitment {
    assert_eq!(
        values.len(),
        pp.gens.len(),
        "the parameter set commits to {} entries, got {}",
        pp.gens.len(),
        values.len()
    );
    let mut scalars = values.to_vec();
    scalars.push(blind);
    let mut points = pp.gens.clone();
    points.push(pp.h);
    Commitment(group::msm(&scalars, &points))
}

/// Whether `(values, blind)` is an opening of `c`: the verifier's side of the paper's `PC.Open`.
///
/// There is no prover-side counterpart to call: handing `(values, blind)` over *is* the opening,
/// and all this function does is recompute the commitment and compare. The name follows the paper,
/// where `Open` also returns a boolean rather than producing an opening.
pub fn open(pp: &Params, c: Commitment, values: &[F], blind: F) -> bool {
    values.len() == pp.gens.len() && commit(pp, values, blind) == c
}

/// The claimed value of the committed vector's multilinear extension at `point`, plus an opening.
///
/// The prover could compute the claim from its own copy of the vector without sending anything,
/// but the verifier then has no way to check it: that is exactly what a succinct evaluation proof
/// would provide. The toy hands over the vector instead.
///
/// `_pp` is unused here and kept for signature parity: a real scheme needs the parameters to
/// build its proof, and `protocol.rs` must not have to change when this module is swapped.
pub fn eval_prove(_pp: &Params, values: &[F], blind: F, point: &[F]) -> (F, Opening) {
    let value = mle::eval(values, point);
    (
        value,
        Opening {
            values: values.to_vec(),
            blind,
        },
    )
}

/// Checks that `opening` opens `c` and that `value` is the extension at `point`.
pub fn eval_verify(pp: &Params, c: Commitment, point: &[F], value: F, opening: &Opening) -> bool {
    open(pp, c, &opening.values, opening.blind) && mle::eval(&opening.values, point) == value
}

impl Commitment {
    pub fn to_bytes(self) -> [u8; 32] {
        self.0.to_bytes()
    }

    pub fn from_bytes(bytes: [u8; 32]) -> Option<Commitment> {
        Point::from_bytes(bytes).map(Commitment)
    }
}

impl Opening {
    /// Rebuilds an opening from the bytes a proof carried.
    ///
    /// Nothing is checked here: an opening is public data whose validity is decided by
    /// `eval_verify`, and a constructor that rejected forgeries would have to guess which check
    /// the caller intends to run.
    pub fn new(values: Vec<F>, blind: F) -> Opening {
        Opening { values, blind }
    }

    /// The committed vector, as the prover handed it over.
    pub fn values(&self) -> &[F] {
        &self.values
    }

    /// The blinding factor, a scalar; `Params::h` is the point it multiplies.
    pub fn blind(&self) -> F {
        self.blind
    }

    /// Number of field elements the opening carries: the vector plus the blinding factor. Never 0,
    /// because an opening with no values still carries its blind -- which is why `is_empty` asks
    /// about the vector instead.
    pub fn len(&self) -> usize {
        self.values.len() + 1
    }

    /// Whether the opened vector is empty. Not the complement of `len`: that count is at least 1.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::{ONE, ZERO};
    use crate::test_support::point;

    fn setup_and_values() -> (Params, Vec<F>) {
        let pp = setup(4);
        let values = vec![
            F::from_u64(3),
            F::from_u64(1),
            F::from_u64(4),
            F::from_u64(1),
        ];
        (pp, values)
    }

    #[test]
    fn an_honest_opening_is_accepted_and_nothing_else_is() {
        let (pp, values) = setup_and_values();
        let blind = F::from_u64(42);
        let c = commit(&pp, &values, blind);

        assert!(open(&pp, c, &values, blind));
        assert!(
            !open(&pp, c, &values, blind + ONE),
            "a wrong blinding factor"
        );
        assert!(
            !open(&pp, c, &[ZERO, ZERO, ZERO, ZERO], blind),
            "a different vector"
        );
    }

    #[test]
    fn different_vectors_give_different_commitments() {
        let (pp, values) = setup_and_values();
        let blind = F::from_u64(7);
        let mut other = values.clone();
        other[2] += ONE;
        assert_ne!(commit(&pp, &values, blind), commit(&pp, &other, blind));
        assert_ne!(
            commit(&pp, &values, blind),
            commit(&pp, &values, blind + ONE)
        );
    }

    #[test]
    fn an_honest_evaluation_is_accepted_and_tampering_is_not() {
        let (pp, values) = setup_and_values();
        let blind = F::from_u64(11);
        let c = commit(&pp, &values, blind);
        let u = point(&[5, 7]);

        let (value, opening) = eval_prove(&pp, &values, blind, &u);
        assert!(eval_verify(&pp, c, &u, value, &opening));

        assert!(
            !eval_verify(&pp, c, &u, value + ONE, &opening),
            "a claimed value that is off by one"
        );
        assert!(
            !eval_verify(&pp, c, &point(&[5, 8]), value, &opening),
            "the same value at a different point"
        );

        let mut tampered = Opening {
            values: values.clone(),
            blind,
        };
        tampered.values[0] += ONE;
        assert!(
            !eval_verify(&pp, c, &u, value, &tampered),
            "a vector that no longer matches the commitment"
        );
    }

    #[test]
    fn sizes_are_one_group_element_and_a_linear_opening() {
        let (pp, values) = setup_and_values();
        let blind = F::from_u64(3);
        let c = commit(&pp, &values, blind);
        assert_eq!(c.to_bytes().len(), 32);

        let (_, opening) = eval_prove(&pp, &values, blind, &point(&[2, 3]));
        assert_eq!(opening.len(), values.len() + 1);
        assert_eq!(Commitment::from_bytes(c.to_bytes()), Some(c));
    }

    #[test]
    fn setup_is_deterministic() {
        let (pp, values) = setup_and_values();
        let blind = F::from_u64(5);
        assert_eq!(
            commit(&pp, &values, blind),
            commit(&setup(4), &values, blind)
        );
    }
}
