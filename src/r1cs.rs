//! An R1CS instance, and the O(n) evaluations a verifier can do on it without the witness.
//!
//! The system: three sparse matrices A, B, C over m rows and m columns, a vector z of m field
//! elements, and one equation per row, (A z)_i * (B z)_i = (C z)_i -- one multiplication per
//! row, which is what "rank 1" means. z is split as (io, 1, w): `io` is the public input and
//! output, the constant 1 lets a linear form carry a constant term, w is the witness. The
//! instance holds iff all m equations hold.
//!
//! Notation trap (the opposite of the Groth16 literature): `m` is the dimension -- variables,
//! and rows too for the square instances accepted here -- while `n` bounds the non-zeros per
//! matrix, so n = O(m).
//!
//! What lives here is what a verifier can compute without w: all m values of (A z)_i for a
//! claimed z, and the O(n)-time evaluations such as A(r_x, r_y) that §5.1 step 16 needs.
//!
//! Paper: Definition 2.1 (printed p. 8); §5.1 step 16 (printed p. 20).

use sha3::{Digest, Sha3_256};

use crate::field::{F, ZERO};
use crate::mle;

pub const PAPER_REF: &str = "Definition 2.1 (printed p. 8); §5.1 step 16 (printed p. 20)";

/// R1CS shape. `z.len() = num_io + 1 + |w| = num_vars`.
///
/// Two restrictions, from different places: square matrices are the paper's own
/// simplification (Definition 2.1, printed p. 8), while `num_vars` being a power of two is
/// only implied by writing the cube as {0,1}^{log m} (Theorem 4.1, printed p. 16).
///
/// Real instances are rectangular: a circuit with d multiplication gates and N I/O wires has
/// d constraint rows and d + N variables, so the row count is the smaller one. This crate squares it by padding
/// rows with `0 * 0 = 0` (always true, but the prover still pays for them), then rounds up to
/// a power of two. Real toolchains keep the rectangle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    /// The paper's m: both the number of variables (length of z) and the number of constraint
    /// rows, one row being one equation `(a.z)(b.z) = (c.z)`. One member covers both, because
    /// padding makes the two counts equal by construction.
    pub num_vars: usize,
    /// Length of the public input and output.
    pub num_io: usize,
    /// Upper bound on the non-zeros per matrix (the paper's n).
    pub num_nonzeros: usize,
}

impl Shape {
    /// The layout for a circuit that declares `num_io` public entries and `w_len` private variables.
    ///
    /// Both dimensions of the layout are powers of two, and they are not independent. The public
    /// block is `(io, 1)`, so `num_io + 1` must be a power of two -- `public_block_bits` explains
    /// why the verifier cannot work with anything else -- while `m` is the cube,
    /// `next_pow2(num_io + 1 + w_len)` with `num_io` already padded. Aligning the public block
    /// therefore happens first, and it can cost the whole cube: 10 public entries make a block of
    /// 11, padded to 15, so 16 of the cube's entries are spent before the witness starts.
    ///
    /// That interaction is the reason this returns a pair rather than the cube alone. Ten public
    /// entries and `2^20 - 11` witness entries fill a `2^20` cube to the brim; after the public pad
    /// the total is `2^20 + 5`, and the next legal cube is `2^21`. Asking only for the cube invites
    /// the answer `2^20` -- a shape `Instance::new` then rejects, because the block would be 11
    /// entries.
    ///
    /// This is the constructor to use: a hand-written `Shape { .. }` has to get both powers of two
    /// right by itself, and gets a one-line assertion out of `Instance::new` when it does not. What
    /// the caller still pads is its own vectors -- public entries to `shape.num_io`, witness to
    /// `shape.num_vars - shape.num_io - 1` -- and both are checked rather than trusted: `Instance::new`
    /// refuses an unaligned public block and `Instance::z` refuses a witness that does not fill the
    /// cube exactly.
    ///
    /// The case to watch either way is zero slack: when `num_io + 1 + w_len` already fills a power
    /// of two, one more entry doubles `m` and with it roughly doubles the prover and the memory.
    /// That is the hidden cost of committing `Z` rather than `w` (`docs/divergences.md` entry 1):
    /// the paper's layout pays a fixed factor of two for every circuit, this one pays nothing when
    /// the sizes leave room and a factor of two when they do not.
    ///
    /// ```
    /// use spartan_v1::r1cs::Shape;
    /// // One public entry: the block is (io, 1) = 2 entries, already aligned. This is the fixture
    /// // `chain_instance(2, m)`, which is why its cube is `m`.
    /// let s = Shape::for_circuit(1, (1 << 20) - 2, 0);
    /// assert_eq!((s.num_io, s.num_vars), (1, 1 << 20));
    /// // Ten public entries: the block is 11 entries, padded to 16, so 15 entries are public and
    /// // the cube must hold 16 + |w|. At |w| = 2^20 - 16 that exactly fills 2^20.
    /// let s = Shape::for_circuit(10, (1 << 20) - 16, 0);
    /// assert_eq!((s.num_io, s.num_vars), (15, 1 << 20));
    /// // One more witness entry, and the cube doubles.
    /// let s = Shape::for_circuit(10, (1 << 20) - 15, 0);
    /// assert_eq!((s.num_io, s.num_vars), (15, 1 << 21));
    /// // The public pad alone can double it: 11 + (2^20 - 11) is exactly 2^20, but the aligned
    /// // total is 16 + 2^20 - 11 = 2^20 + 5.
    /// let s = Shape::for_circuit(10, (1 << 20) - 11, 0);
    /// assert_eq!((s.num_io, s.num_vars), (15, 1 << 21));
    /// ```
    pub fn for_circuit(num_io: usize, w_len: usize, num_nonzeros: usize) -> Shape {
        let block = (num_io + 1).next_power_of_two();
        Shape {
            num_vars: (block + w_len).next_power_of_two(),
            num_io: block - 1,
            num_nonzeros,
        }
    }

    /// `log2(num_io + 1)`, the number of cube coordinates inside the public block.
    ///
    /// The block must have a power-of-two length: the verifier isolates it by zeroing coordinates,
    /// and `eq~` selects subcubes, not arbitrary entry ranges. On a length that is not a power of
    /// two `trailing_zeros` still answers, and answers something plausible -- 6 gives 1, which would
    /// pin the first two of six public entries and leave the other four unchecked. A caller with
    /// `k` public inputs pads them with zeros to the next power of two minus one -- `Shape::for_circuit`
    /// does that and the cube in the one step, in that order.
    ///
    /// `Instance::new` calls this, but that constructor is not the only way to build an `Instance`
    /// (its fields are public), so this is the assertion every user of the block goes through.
    pub fn public_block_bits(&self) -> usize {
        assert!(
            (self.num_io + 1).is_power_of_two(),
            "the public block of Z is (io, 1), so num_io + 1 must be a power of two: {} entries",
            self.num_io + 1
        );
        (self.num_io + 1).trailing_zeros() as usize
    }

    /// `s = log m`, the number of variables of `G_{io,tau}` and of each sum-check.
    pub fn s(&self) -> usize {
        assert!(
            self.num_vars.is_power_of_two(),
            "num_vars must be a power of two, got {}",
            self.num_vars
        );
        self.num_vars.ilog2() as usize
    }

    /// Partial checks; the rest (non-zero bounds, io length) is enforced by `Instance::new`.
    pub fn is_consistent(&self) -> bool {
        self.num_vars.is_power_of_two() && self.num_io < self.num_vars
    }
}

/// A sparse m x m matrix in triplet (coordinate) form: entry k sits at `(rows[k], cols[k])` and
/// has value `vals[k]` -- the same encoding as the paper's row / col / val vectors (§7.2.1,
/// printed p. 26).
///
/// The three vectors are private because they only mean anything together: their lengths must
/// agree and index k must name the same entry in all three. Build with [`TripletMat::new`], read
/// with [`TripletMat::entries`], which yields them in stored order. Rows need not be sorted: every
/// consumer here (mac_vec, col_weights, eval) walks the triplets once and never assumes an order.
///
/// The protocol only streams the non-zeros, so this layout suffices everywhere.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TripletMat {
    /// The dimension this matrix was built for: `rows` and `cols` hold indices below `m`.
    ///
    /// Stored so `Instance::new` can compare it against `shape.num_vars`. Without it, a matrix
    /// built for a different `m` passes its own index checks (indices are checked against the `m`
    /// it was *built* with) and only surfaces later -- as an out-of-bounds read in `mac_vec`, or
    /// as a row count that disagrees with the cube the protocol runs over.
    m: usize,
    rows: Vec<usize>,
    cols: Vec<usize>,
    vals: Vec<F>,
}

impl TripletMat {
    /// Builds from triplets, rejecting indices outside `m x m` and rejecting zero values: the
    /// storage holds non-zeros only, so a zero entry is a bug in whoever produced the matrix,
    /// not something to keep or to drop quietly.
    pub fn new(m: usize, entries: &[(usize, usize, F)]) -> TripletMat {
        let mut mt = TripletMat {
            m,
            ..TripletMat::default()
        };
        for &(i, j, v) in entries {
            assert!(i < m && j < m, "index out of range: ({i}, {j}) for m = {m}");
            assert!(
                !v.is_zero(),
                "zero entry at ({i}, {j}): triplets hold non-zeros only"
            );
            mt.rows.push(i);
            mt.cols.push(j);
            mt.vals.push(v);
        }
        mt
    }

    /// The dimension this matrix was built for.
    pub fn m(&self) -> usize {
        self.m
    }

    /// Number of stored non-zeros.
    pub fn len(&self) -> usize {
        self.vals.len()
    }

    /// Whether nothing is stored.
    pub fn is_empty(&self) -> bool {
        self.vals.is_empty()
    }

    /// The non-zeros as `(row, col, value)`, in stored order.
    pub fn entries(&self) -> impl Iterator<Item = (usize, usize, F)> + '_ {
        (0..self.len()).map(move |k| (self.rows[k], self.cols[k], self.vals[k]))
    }

    /// `M * z`, in O(n + m). This is `Az`, `Bz` or `Cz`.
    pub fn mac_vec(&self, z: &[F], m: usize) -> Vec<F> {
        let mut out = vec![ZERO; m];
        for k in 0..self.len() {
            out[self.rows[k]] += self.vals[k] * z[self.cols[k]];
        }
        out
    }

    /// `out[j] = sum_k vals[k] * eq_x[rows[k]]` over the non-zeros with `cols[k] == j`, for
    /// `eq_x = mle::eq_evals(r_x)`: this is `A^T eq_x`, so the output is indexed by **column**.
    /// `out[j] = M~(r_x, e_j)` for every vertex `e_j`; values at other `y` come from interpolation,
    /// by sum-check's folding or by `eval` with a point. O(n + m).
    ///
    /// `eq_x` is a table, not a point: it holds `eq~(r_x, e_i)` for every cube point `e_i` (one
    /// entry per row, so its length is the number of cube points, not log m). Pass the point to
    /// `eval` instead if what is wanted is a single value.
    ///
    /// sum-check #2 (§5.1 step 11, printed pp. 19-20) runs over
    /// `M_{r_x}(y) = (r_A*A + r_B*B + r_C*C)(r_x, y) * Z(y)`, so the caller scales the three
    /// matrices' tables by `r_A`, `r_B`, `r_C`, multiplies pointwise by the cube table of `Z`,
    /// and hands the result to the protocol.
    pub fn col_weights(&self, eq_x: &[F], m: usize) -> Vec<F> {
        let mut out = vec![ZERO; m];
        for k in 0..self.len() {
            out[self.cols[k]] += self.vals[k] * eq_x[self.rows[k]];
        }
        out
    }

    /// `M~(tx, ty) = sum_k vals[k] * eq~(rows[k], tx) * eq~(cols[k], ty)`, in O(n + m).
    ///
    /// `tx` and `ty` are points here (unlike `col_weights`, which takes the `eq_x` table): the two
    /// interpolation tables are built below.
    ///
    /// This is the verifier's local evaluation at step 16: no witness involved.
    /// `M~(tx, ty)` given the two evaluation tables, which the caller may already hold.
    ///
    /// A table costs O(m) to build -- 84 ms at `2^20` -- and the verifier evaluates all three
    /// matrices at the same point, so it builds `ex` and `ey` once and passes them here. `eval` is
    /// the convenience form that builds them per call, which is what a one-off test wants.
    pub fn eval_tables(&self, ex: &[F], ey: &[F]) -> F {
        let mut acc = ZERO;
        for k in 0..self.len() {
            acc += self.vals[k] * ex[self.rows[k]] * ey[self.cols[k]];
        }
        acc
    }

    pub fn eval(&self, tx: &[F], ty: &[F]) -> F {
        let ex = mle::eq_evals(tx);
        let ey = mle::eq_evals(ty);
        self.eval_tables(&ex, &ey)
    }
}

/// A 32-byte digest of the three matrices, in a fixed encoding: per matrix, the entry count as
/// `u64` little-endian followed by `(row, col, value)` with rows and columns as `u64` and values in
/// `F::to_bytes` form.
///
/// Every variable-length part is length-prefixed, so a matrix cannot be confused with the next
/// one's prefix. Entries are hashed in `(row, col)` order, not in storage order: two parties that
/// build the same circuit and insert their triplets in a different order must still agree, since a
/// reordering is the same matrix (it produces the same `M * z`) and would otherwise turn into a
/// proof that fails to verify for no visible reason. Checking whether the entries are already
/// sorted costs one pass, so the sort only runs when it has to.
fn matrices_digest(a: &TripletMat, b: &TripletMat, c: &TripletMat) -> [u8; 32] {
    let mut h = Sha3_256::new();
    for mt in [a, b, c] {
        let mut v: Vec<(usize, usize, F)> = mt.entries().collect();
        if !v.windows(2).all(|w| (w[0].0, w[0].1) <= (w[1].0, w[1].1)) {
            v.sort_unstable_by_key(|&(row, col, _)| (row, col));
        }
        h.update((v.len() as u64).to_le_bytes());
        for (row, col, val) in v {
            h.update((row as u64).to_le_bytes());
            h.update((col as u64).to_le_bytes());
            h.update(val.to_bytes());
        }
    }
    h.finalize().into()
}

/// An R1CS instance: shape, the three matrices, and the public input.
///
/// `digest` is a hash of the three matrices, computed once here and absorbed into the transcript by
/// `protocol::start_transcript`. Without it the transcript would bind only the shape and `io`, and two
/// circuits with the same shape and public input would share every challenge -- see
/// `tests/statement_binding.rs` and finding F7 in `audits/2026-12-05-red-team.md`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Instance {
    pub shape: Shape,
    pub a: TripletMat,
    pub b: TripletMat,
    pub c: TripletMat,
    pub io: Vec<F>,
    digest: [u8; 32],
}

impl Instance {
    /// Builds an instance, rejecting an inconsistent shape, a wrong io length, too many non-zeros,
    /// or a matrix whose dimension is not the shape's.
    pub fn new(shape: Shape, a: TripletMat, b: TripletMat, c: TripletMat, io: Vec<F>) -> Instance {
        assert!(shape.is_consistent(), "inconsistent shape: {shape:?}");
        assert_eq!(io.len(), shape.num_io, "io length mismatch");
        // The layout's second invariant, after `m` being a power of two: the public block must be
        // aligned. `public_block_bits` carries the reasoning and the assertion.
        shape.public_block_bits();
        for (name, mt) in [("A", &a), ("B", &b), ("C", &c)] {
            assert!(
                mt.m() == shape.num_vars,
                "matrix {name} is {m} x {m}, but the shape declares {vars} variables -- a matrix built for a different m can index rows and columns the verifier would read out of bounds",
                m = mt.m(),
                vars = shape.num_vars
            );
            assert!(
                mt.len() <= shape.num_nonzeros,
                "matrix {name} has {} non-zeros, above the bound {}",
                mt.len(),
                shape.num_nonzeros
            );
        }
        let digest = matrices_digest(&a, &b, &c);
        Instance {
            shape,
            a,
            b,
            c,
            io,
            digest,
        }
    }

    /// The digest of the constraint matrices, absorbed into the transcript at the start of the
    /// protocol. Public because the transcript layer needs it; it is not otherwise part of the API.
    pub fn matrices_digest(&self) -> &[u8; 32] {
        &self.digest
    }

    /// `z = (io, 1, w)`.
    /// Builds `Z = (io, 1, w)`. The witness must fill the cube exactly, which is why
    /// [`Shape::for_circuit`] exists: it answers which cube and which public block a circuit of a given
    /// size needs, and so whether the choice leaves room or sits exactly on a boundary.
    pub fn z(&self, w: &[F]) -> Vec<F> {
        assert_eq!(
            w.len(),
            self.shape.num_vars - self.shape.num_io - 1,
            "witness length mismatch: a cube of {} entries with {} public entries needs {} witness entries, {} given -- see `Shape::for_circuit` for the cube a circuit needs",
            self.shape.num_vars,
            self.shape.num_io,
            self.shape.num_vars - self.shape.num_io - 1,
            w.len()
        );
        let mut z = Vec::with_capacity(self.shape.num_vars);
        z.extend_from_slice(&self.io);
        z.push(F::from_u64(1));
        z.extend_from_slice(w);
        z
    }

    /// `A z`, `B z`, `C z` — the three vectors whose pointwise product defines the
    /// constraint system. O(n + m).
    pub fn mac_vecs(&self, z: &[F]) -> (Vec<F>, Vec<F>, Vec<F>) {
        let m = self.shape.num_vars;
        (
            self.a.mac_vec(z, m),
            self.b.mac_vec(z, m),
            self.c.mac_vec(z, m),
        )
    }

    /// Whether `(A z) o (B z) == C z`, i.e. Definition 2.2.
    pub fn is_satisfied(&self, z: &[F]) -> bool {
        let (az, bz, cz) = self.mac_vecs(z);
        self.rows_hold(&az, &bz, &cz)
    }

    /// Whether `az[i] * bz[i] == cz[i]` on every row, given the three products.
    ///
    /// Split out because the prover computes `az`, `bz`, `cz` anyway for the sum-check, and then the
    /// statement's satisfiability costs one multiplication per row rather than a second matrix-vector
    /// product. It is also the *exact* test: Theorem 4.1 only says a satisfying witness makes
    /// `sum G = 0`, so checking the rows directly leaves no room for the (negligible, but nonzero)
    /// event where a false witness sums to zero.
    pub fn rows_hold(&self, az: &[F], bz: &[F], cz: &[F]) -> bool {
        (0..self.shape.num_vars).all(|i| az[i] * bz[i] == cz[i])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{brute_eq, two_mul_instance, two_mul_witness, vertex};

    #[test]
    #[should_panic(expected = "must be a power of two")]
    fn a_public_block_that_is_not_a_power_of_two_is_refused() {
        // `trailing_zeros` would answer 1 for six entries, and the check would then pin two of them:
        // a silent hole rather than a crash. The assertion is what turns it into a refusal.
        let shape = Shape {
            num_vars: 8,
            num_io: 5,
            num_nonzeros: 1,
        };
        shape.public_block_bits();
    }

    /// The two pads are separate, they are applied in order, and the first can cost the second a
    /// factor of two. `docs/divergences.md` entry 1 records the cost.
    #[test]
    fn the_two_pads_are_separate() {
        // One public entry: the block is (io, 1) = 2 entries, so nothing is padded there. This is
        // the fixture the crate ships -- `chain_instance(2, m)` builds a witness of `m - 2` entries,
        // so its cube is `m`.
        let s = Shape::for_circuit(1, (1 << 20) - 2, 0);
        assert_eq!((s.num_io, s.num_vars), (1, 1 << 20));
        // No public entry: the constant alone is the block, which is already a power of two.
        let s = Shape::for_circuit(0, (1 << 20) - 1, 0);
        assert_eq!((s.num_io, s.num_vars), (0, 1 << 20));
        // Seven public entries need a block of 8, so the cube holds 8 + |w|.
        let s = Shape::for_circuit(7, 0, 0);
        assert_eq!((s.num_io, s.num_vars), (7, 8));
        let s = Shape::for_circuit(7, 1, 0);
        assert_eq!((s.num_io, s.num_vars), (7, 16));
        // The public pad is what doubles the cube here: 11 + (2^20 - 11) fills 2^20 exactly, but
        // the aligned layout spends 16 entries on the block, so the total is 2^20 + 5.
        let s = Shape::for_circuit(10, (1 << 20) - 11, 0);
        assert_eq!((s.num_io, s.num_vars), (15, 1 << 21));
        // Leave the block's slack on purpose -- 16 + (2^20 - 16) -- and the cube stays 2^20.
        let s = Shape::for_circuit(10, (1 << 20) - 16, 0);
        assert_eq!((s.num_io, s.num_vars), (15, 1 << 20));
        // The paper's layout needs `|Z| = 2|w|`, so the fixture's witness does not fit this cube.
        let s = Shape::for_circuit(1, 2 * ((1 << 20) - 2), 0);
        assert_eq!((s.num_io, s.num_vars), (1, 1 << 21));
    }

    #[test]
    fn mac_vecs_and_satisfiability() {
        let inst = two_mul_instance(42);
        let z = inst.z(&two_mul_witness());
        assert_eq!(z.len(), 8);
        assert_eq!(z[1], F::from_u64(1), "z[1] must be the constant 1");
        assert!(inst.is_satisfied(&z));

        let (az, bz, cz) = inst.mac_vecs(&z);
        assert_eq!(az[0], F::from_u64(2));
        assert_eq!(bz[0], F::from_u64(3));
        assert_eq!(cz[0], F::from_u64(6));
        assert_eq!(az[1], F::from_u64(6));
        assert_eq!(bz[1], F::from_u64(4));
        assert_eq!(cz[1], F::from_u64(24));

        // Tamper w2 (z4): the first constraint becomes 2*3 = 5.
        let mut bad = two_mul_witness();
        bad[2] = F::from_u64(5);
        assert!(!inst.is_satisfied(&inst.z(&bad)));
    }

    #[test]
    fn eval_matches_the_table_view() {
        // M~(tx, ty) must equal the inner product of the matrix's cube values with the
        // two eq tables; check it against an explicit double loop.
        let inst = two_mul_instance(42);
        let tx = [F::from_u64(3), F::from_u64(5), F::from_u64(7)];
        let ty = [F::from_u64(11), F::from_u64(2), F::from_u64(9)];

        for mt in [&inst.a, &inst.b, &inst.c] {
            let mut brute = ZERO;
            for row in 0..8u64 {
                for col in 0..8u64 {
                    let mut v = ZERO;
                    for (r, c, val) in mt.entries() {
                        if r as u64 == row && c as u64 == col {
                            v += val;
                        }
                    }
                    if v.is_zero() {
                        continue;
                    }
                    // `row` and `col` are cube vertices here; `brute_eq` walks their bits.
                    brute += v * brute_eq(row as usize, &tx) * brute_eq(col as usize, &ty);
                }
            }
            assert_eq!(mt.eval(&tx, &ty), brute);
        }
    }

    #[test]
    fn col_weights_is_the_matrix_factor_on_the_cube() {
        // Weights are indexed by the cube point they belong to: entry j must be M~(r_x, e_j),
        // which `eval` produces independently, by contracting with both eq tables.
        let inst = two_mul_instance(42);
        let s = inst.shape.s();
        let rx = [F::from_u64(3), F::from_u64(5), F::from_u64(7)];
        let weights = inst.a.col_weights(&mle::eq_evals(&rx), 1 << s);

        for (j, w) in weights.iter().enumerate() {
            let point = vertex(j, s);
            assert_eq!(
                *w,
                inst.a.eval(&rx, &point),
                "weights[{j}] must be A~(rx, e_{j})"
            );
        }
    }

    #[test]
    fn new_keeps_every_given_entry() {
        let one = F::from_u64(1);
        let mt = TripletMat::new(8, &[(0, 1, one), (2, 3, F::from_u64(5)), (4, 5, one)]);
        assert_eq!(mt.len(), 3);
        let cells: Vec<(usize, usize)> = mt.entries().map(|(r, c, _)| (r, c)).collect();
        assert_eq!(cells, vec![(0, 1), (2, 3), (4, 5)]);
    }

    #[test]
    #[should_panic(expected = "zero entry")]
    fn new_rejects_zero_entry() {
        // A zero would inflate len() and break the meaning of `Shape::num_nonzeros`.
        let _ = TripletMat::new(8, &[(0, 1, ZERO)]);
    }

    #[test]
    #[should_panic(expected = "index out of range")]
    fn new_rejects_index_equal_to_m() {
        // Indices are 0-based, so m itself is the first invalid one.
        let _ = TripletMat::new(8, &[(8, 0, F::from_u64(1))]);
    }

    #[test]
    #[should_panic(expected = "shape declares")]
    fn new_refuses_a_matrix_built_for_a_smaller_dimension() {
        // The matrix's own index checks passed -- every entry is below its own m -- but the
        // shape declares a bigger cube. The instance must refuse the pair, or the protocol
        // would run over rows the matrix does not have.
        let one = F::from_u64(1);
        let shape = Shape {
            num_vars: 8,
            num_io: 1,
            num_nonzeros: 8,
        };
        let a = TripletMat::new(4, &[(0, 1, one)]);
        let b = TripletMat::new(8, &[]);
        let c = TripletMat::new(8, &[]);
        let _ = Instance::new(shape, a, b, c, vec![one]);
    }

    #[test]
    #[should_panic(expected = "shape declares")]
    fn new_refuses_a_matrix_built_for_a_larger_dimension() {
        // The dangerous direction: an entry indexable only if m really were 8. With the shape's
        // four variables, `mac_vec` would read z[5] out of bounds -- the constructor must refuse
        // before any evaluation gets the chance.
        let one = F::from_u64(1);
        let shape = Shape {
            num_vars: 4,
            num_io: 1,
            num_nonzeros: 1,
        };
        let a = TripletMat::new(8, &[(0, 5, one)]);
        let b = TripletMat::new(4, &[]);
        let c = TripletMat::new(4, &[]);
        let _ = Instance::new(shape, a, b, c, vec![one]);
    }
}
