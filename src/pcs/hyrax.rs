//! Hyrax: the multilinear commitment scheme that the paper this crate implements requires but does
//! not describe. That paper -- "Efficient and General-Purpose zkSNARKs without Trusted Setup"
//! (ePrint 2019/550) -- states the syntax in §2.4 (printed pp. 11-12) and names the scheme it
//! uses at Figure 6 (printed p. 30) and §8 (printed p. 31) as `[103]`: Wahby, Tzialla, Shelat,
//! Thaler and Walfish, "Doubly-efficient zkSNARKs without trusted setup" (IEEE S&P 2018;
//! Cryptology ePrint 2017/1132). What follows is that construction, from the Hyrax paper's §6.1
//! and Appendix A.3.
//!
//! The committed vector is laid out as a matrix and each row is committed on its own, so the
//! commitment is one group element per row instead of one per entry -- 32 KiB at 2^20, against the
//! toy's single element and its O(n)-sized proof, which is 32 MiB at the same size.
//!
//! What exists: the layout, `setup`, `commit`, `open`, and the evaluation protocol (`eval_prove` /
//! `eval_verify`) that steps 12-13 of the Spartan protocol need, plus the second evaluation that
//! `protocol` uses in place of the paper's step 15. That second one is why the public-block check is a
//! comparison up to `1/|F|` rather than an exact one -- `protocol::verify_on` says what it checks and
//! `docs/divergences.md` entry 1 what it costs.
//!
//! The Hyrax paper writes the committed vector's matrix form as `T`; here the same object is the
//! committed `Z` read as `rows` by `cols`, written `Z[i][j]`. That layout is fixed before any
//! evaluation point exists -- a commitment made after seeing the point could be shaped to it -- and
//! the point's weights only ever act on it, never define it.
//!
//! How the evaluation works, in two moves. The committed matrix is squashed against the row weights
//! -- `u[j] = sum_i chi_hi[i] * Z[i][j]` -- so the claim becomes a dot product between `u` and the
//! public column weights; the verifier can form the commitment to `u` itself, from the row
//! commitments and the same weights, in one multi-scalar multiplication. Then that dot product is
//! argued by halving: `log2(cols)` rounds, each two group elements and two field elements, until
//! one entry is left and a single group equation settles it. The word "halving" is used throughout
//! for those rounds; "fold" is reserved for the transcript's own squeeze-and-reabsorb step, which
//! is a different operation. The closing check is the Hyrax paper's eq. (17) with the blinding
//! terms removed -- see `docs/divergences.md` entry 2 for what that drops and why.
//!
//! The rounds here are *not* blinded. Hyrax's rounds send `h^r`-blinded group elements because its
//! proof has to be zero-knowledge; this build is not, so the cross terms travel in the clear. That
//! is 128 bytes per round instead of the larger blinded form, and it is why the module can skip the
//! commitment-scheme machinery the Hyrax paper needs for hiding.
//!
//! Why a matrix: a Pedersen commitment over all n entries costs O(n) group operations to verify.
//! Splitting the vector into `rows` rows of `cols` entries gives a commitment of `rows` elements,
//! each a Pedersen commitment to one row; the evaluation protocol then works one row at a time,
//! which is what keeps the verifier sublinear.
//!
//! No blinding here on purpose: this build is not zero-knowledge (`docs/zk-gap.md`), and a
//! blinding factor whose purpose nobody can name is worse than none. The §8 transformation is
//! where it belongs, together with the rest of the zk layer.
//!
//! Paper: §2.4 (printed pp. 11-12) for the syntax -- the four protocols of Definition 2.11, their
//! argument lists and the properties they must have -- and §5.1 steps 12-14 (printed p. 20) for where
//! it is called; both in the Spartan paper this crate implements. §2.4 states no construction: the
//! commitment and the evaluation protocol are §6.1 and Appendix A.3 of the Hyrax paper cited above.
//! Every printed page number in this module is Spartan's, and Hyrax has no §2.4, so a bare §2.4
//! below always means the Spartan paper.

pub const PAPER_REF: &str =
    "§2.4 (printed pp. 11-12), syntax; construction: Hyrax §6.1 and A.3 (Wahby et al., S&P 2018)";

use crate::field::F;
use crate::group::{self, Point};
use crate::mle;
use crate::transcript::Transcript;

/// Seed of the generator derivation. Public and constant: there is no trapdoor to keep.
const SEED: u64 = 0x4879_7261_7831_0001; // "Hyrax1" as bytes, so a stale seed is recognisable

/// The rectangular layout a vector of `len` entries is committed in: `2^(bits/2)` rows of
/// `2^(bits - bits/2)` entries, where `len = 2^bits`.
///
/// The two factors differ by at most a factor of two, which is the smallest a rectangular split of
/// a power of two can be; a different aspect ratio would only make the commitment larger.
///
/// `len` must be a power of two. Besides `setup`, the parser in `proof` calls this to derive `rows`
/// and `cols` from the round count `s` in a proof's header, so that neither has to be written on the
/// wire: `len` there is `2^s`, which is a power of two by construction.
pub fn shape_of(len: usize) -> (usize, usize) {
    assert!(
        len.is_power_of_two(),
        "the committed vector must have a power-of-two length: {len}"
    );
    let bits = len.trailing_zeros() as usize;
    (1usize << (bits / 2), 1usize << (bits - bits / 2))
}

/// Public parameters: one generator per column (`g_i` in Hyrax), and the shape they imply.
///
/// Generators are indexed by column, so `cols` of them serve any number of rows. They must be
/// independent: a known discrete-log relation between two of them lets different rows share a
/// commitment.
///
/// What is deliberately not a field: the prover's precomputed tables over `gens`. They are a
/// cache that cannot change any commitment, so they do not belong to the public parameters;
/// `commit` builds them where they are used.
pub struct Params {
    /// One generator per column, so `gens.len() == cols`.
    gens: Vec<Point>,
    /// Number of rows. The layout is rectangular, so this is also the length of every column, and
    /// `rows * cols` is the number of entries a commitment covers.
    rows: usize,
    /// Number of columns, which is also the length of every row and the number `values` is chunked
    /// by. Named for the count rather than the length because the two coincide in a rectangle.
    cols: usize,
}

/// One group element per row: `C_i = sum_j row_i[j] * g_j`. Linear in the vector, which is the
/// property the evaluation protocol leans on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Commitment(Vec<Point>);

impl Params {
    /// The matrix shape, `(rows, cols)`. Exposed so tests and the evaluation protocol can check
    /// what they were handed instead of recomputing it.
    pub fn shape(&self) -> (usize, usize) {
        (self.rows, self.cols)
    }
}

impl Commitment {
    /// Number of group elements, equal to the row count.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// All of them, one per row, in row order -- not a single element. The slice is `len()` long,
    /// and the evaluation protocol squashes it into one point with the row weights.
    pub fn elements(&self) -> &[Point] {
        &self.0
    }

    /// Always false: `commit` emits one element per row, and `from_bytes` rejects an empty input.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The wire form: the row commitments back to back, 32 bytes each.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.0.len() * 32);
        for p in &self.0 {
            out.extend(p.to_bytes());
        }
        out
    }

    /// The inverse of [`to_bytes`](Self::to_bytes). `None` for an empty or non-multiple-of-32
    /// length, or for a chunk that is not a canonical point.
    pub fn from_bytes(bytes: &[u8]) -> Option<Commitment> {
        if bytes.is_empty() || !bytes.len().is_multiple_of(32) {
            return None;
        }
        let (chunks, _) = bytes.as_chunks::<32>();
        let mut points = Vec::with_capacity(chunks.len());
        for chunk in chunks {
            points.push(Point::from_bytes(*chunk)?);
        }
        Some(Commitment(points))
    }
}

/// Public parameters for vectors of length `len`, which must be a power of two.
///
/// `cols` hash-to-curve derivations and nothing else: no group tables are built here, because the
/// only consumer of the tables is `commit`, which builds its own. That keeps the parameters cheap
/// enough for the verifier to derive them inside `protocol::verify` (about 6 ms at `2^20`,
/// measured 2026-12-10; `docs/notes/2026-12-10-both-sides-derive-the-parameters.md`).
pub fn setup(len: usize) -> Params {
    let (rows, cols) = shape_of(len);
    let gens = group::generators(SEED, cols);
    Params { gens, rows, cols }
}

/// Commits to `values` row by row. `values.len()` must equal `rows * cols`.
pub fn commit(pp: &Params, values: &[F]) -> Commitment {
    assert_eq!(
        values.len(),
        pp.rows * pp.cols,
        "the vector must fill the {} x {} layout: {} entries, not {}",
        pp.rows,
        pp.cols,
        pp.rows * pp.cols,
        values.len()
    );
    // The prover's precomputed tables, built per call instead of living in `Params`: they are a
    // cache over `pp.gens` that cannot change any commitment, and this is the only call site.
    // Building them costs about 6 ms and 12 MB at `2^20`, against the ~3 s they save on the
    // `rows` MSMs below (`docs/divergences.md` entry 3).
    let pre = group::Precomp::new(&pp.gens);
    // One commitment per row; `pp.rows` is how many there are, this is what they are.
    let commitments = values
        .chunks_exact(pp.cols)
        .map(|row| group::msm_precomp(&pre, row))
        .collect();
    Commitment(commitments)
}

/// Whether `c` is a commitment to `values`.
///
/// This build is not hiding, so recomputing the commitment answers the question exactly: it is the
/// `PC.Open` of the syntax in the Spartan paper's §2.4, with nothing to send.
pub fn open(pp: &Params, c: &Commitment, values: &[F]) -> bool {
    commit(pp, values) == *c
}

/// One halving round of the dot-product argument: the two group elements that pin the left and
/// right halves, and the two cross inner products that let the verifier keep its running claim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Round {
    /// `⟨u_L, g_R⟩`: the left half of the vector against the right half of the generators.
    left: Point,
    /// `⟨u_R, g_L⟩`.
    right: Point,
    /// `⟨u_L, a_R⟩`: the half of the dot product that lives across the split.
    left_a: F,
    /// `⟨u_R, a_L⟩`.
    right_a: F,
}

/// A proof that the committed vector evaluates to a stated value at a point.
///
/// One round per halving, so `log2(cols)` rounds, each 128 bytes on the wire: 32 KiB of commitment
/// plus `128 log2(cols)` bytes of proof, which at 2^20 is 32 KiB + 1280 B.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvalProof {
    rounds: Vec<Round>,
}

impl EvalProof {
    /// Number of halving rounds, `log2(cols)`.
    pub fn len(&self) -> usize {
        self.rounds.len()
    }

    /// True only for a one-entry vector, whose single column leaves nothing to halve.
    pub fn is_empty(&self) -> bool {
        self.rounds.is_empty()
    }

    /// The wire form: per round, `l`, `r`, `la`, `ra`, each 32 bytes. The round count is not
    /// written, because the layout already determines it (`log2(cols)`).
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.rounds.len() * 128);
        for round in &self.rounds {
            out.extend(round.left.to_bytes());
            out.extend(round.right.to_bytes());
            out.extend(round.left_a.to_bytes());
            out.extend(round.right_a.to_bytes());
        }
        out
    }

    /// The inverse of [`to_bytes`](Self::to_bytes), for a layout with `cols` columns. `None` when
    /// the length is not `128 * log2(cols)` or a chunk is not a canonical point.
    pub fn from_bytes(bytes: &[u8], cols: usize) -> Option<EvalProof> {
        let count = cols.trailing_zeros() as usize;
        if bytes.len() != count * 128 {
            return None;
        }
        let mut rounds = Vec::with_capacity(count);
        for chunk in bytes.as_chunks::<128>().0 {
            rounds.push(Round {
                left: point_at(chunk, 0)?,
                right: point_at(chunk, 32)?,
                left_a: field_at(chunk, 64)?,
                right_a: field_at(chunk, 96)?,
            });
        }
        Some(EvalProof { rounds })
    }
}

fn point_at(bytes: &[u8], at: usize) -> Option<Point> {
    let mut buf = [0u8; 32];
    buf.copy_from_slice(&bytes[at..at + 32]);
    Point::from_bytes(buf)
}

fn field_at(bytes: &[u8], at: usize) -> Option<F> {
    let mut buf = [0u8; 32];
    buf.copy_from_slice(&bytes[at..at + 32]);
    F::from_bytes(buf)
}

/// The label absorbed before each challenge of the dot-product argument.
///
/// The construction is also called an inner product argument (IPA) in the literature. Wahby,
/// Tzialla, Shelat, Thaler and Walfish, "Doubly-efficient zkSNARKs without trusted setup" (IEEE S&P
/// 2018; ePrint 2017/1132) -- the Hyrax paper, cited as `[103]` by the paper this crate
/// implements -- names it `prooflog-of-dot-prod` in §6.1 and writes the protocol down in
/// Appendix A.3 (Figures 7 and 8).
/// One name is used here, that paper's, so the label and the prose do not disagree.
///
/// One label serves all rounds, as `protocol::labels::SUMCHECK1` does for a whole sum-check: rounds
/// are told apart by what the transcript has eaten, not by their names.
/// The transcript label every round message and challenge of the dot-product argument uses.
/// Public so `protocol`'s absorption-order test can name it: that test walks a transcript with
/// `record()` on and would otherwise duplicate the string.
pub const LABEL: &str = "hyrax/dot-product";

/// The weights of the evaluation point, split the way the layout splits an index: the first
/// `log2(rows)` coordinates carry the high bits and weight the rows, the rest weight the columns.
fn split_weights(pp: &Params, point: &[F]) -> (Vec<F>, Vec<F>) {
    let row_coords = pp.rows.trailing_zeros() as usize;
    assert_eq!(
        point.len(),
        row_coords + pp.cols.trailing_zeros() as usize,
        "the evaluation point needs one coordinate per cube bit: {} coordinates, not {}",
        row_coords + pp.cols.trailing_zeros() as usize,
        point.len()
    );
    let (high, low) = point.split_at(row_coords);
    (mle::eq_evals(high), mle::eq_evals(low))
}

fn dot(u: &[F], a: &[F]) -> F {
    u.iter()
        .zip(a)
        .fold(F::from_u64(0), |acc, (x, y)| acc + *x * *y)
}

fn absorb_dot_round(t: &mut Transcript, round: &Round) {
    t.absorb(LABEL, &round.left.to_bytes());
    t.absorb(LABEL, &round.right.to_bytes());
    t.absorb(LABEL, &round.left_a.to_bytes());
    t.absorb(LABEL, &round.right_a.to_bytes());
}

/// Prover side of `Eval`: returns the value the committed vector takes at `point`, and a proof.
///
/// `point` is the evaluation point in `F^log2(len)`: one coordinate per cube bit, the first
/// `log2(rows)` weighting rows and the rest weighting columns. It is not a column of the matrix.
///
/// The vector is first squashed against the row weights -- `u[j] = sum_i chi_hi[i] * Z[i][j]` -- so
/// that the claim becomes a dot product between `u` and the public column weights. That dot product
/// is then argued by halving both vectors `log2(cols)` times, which is where the proof is
/// sublinear: two group elements and two field elements per round.
pub fn eval_prove(pp: &Params, values: &[F], point: &[F], t: &mut Transcript) -> (F, EvalProof) {
    assert_eq!(
        values.len(),
        pp.rows * pp.cols,
        "the vector must fill the {} x {} layout: {} entries, not {}",
        pp.rows,
        pp.cols,
        pp.rows * pp.cols,
        values.len()
    );
    let (chi_hi, chi_lo) = split_weights(pp, point);

    let mut u = vec![F::from_u64(0); pp.cols];
    for (i, weight) in chi_hi.iter().enumerate() {
        for (j, value) in values[i * pp.cols..(i + 1) * pp.cols].iter().enumerate() {
            u[j] += *weight * *value;
        }
    }
    let value = dot(&u, &chi_lo);

    let mut a = chi_lo;
    let mut gens = pp.gens.to_vec();
    let mut rounds = Vec::with_capacity(pp.cols.trailing_zeros() as usize);
    while u.len() > 1 {
        let half = u.len() / 2;
        let (u_l, u_r) = u.split_at(half);
        let (a_l, a_r) = a.split_at(half);
        let (g_l, g_r) = gens.split_at(half);
        let round = Round {
            left: group::msm(u_l, g_r),
            right: group::msm(u_r, g_l),
            left_a: dot(u_l, a_r),
            right_a: dot(u_r, a_l),
        };
        absorb_dot_round(t, &round);
        rounds.push(round);

        let c = t.challenge(LABEL);
        // Zero has probability about 2^-252: the challenge is squeezed from the transcript, whose
        // 64-byte digest is reduced into the field. Forcing it would cost an adversary roughly that
        // much work and would only crash this prover, so the prover treats it as impossible while
        // the verifier (below) treats it as a rejection -- it faces untrusted input.
        let c_inv = c
            .inv()
            .expect("a challenge is nonzero with overwhelming probability");
        u = (0..half).map(|k| c * u_l[k] + c_inv * u_r[k]).collect();
        a = (0..half).map(|k| c_inv * a_l[k] + c * a_r[k]).collect();
        gens = (0..half)
            .map(|k| group::scale(c_inv, g_l[k]) + group::scale(c, g_r[k]))
            .collect();
    }
    (value, EvalProof { rounds })
}

/// Verifier side of `Eval`: `true` when `proof` shows that the vector behind `c` takes `value` at
/// `point`.
///
/// `point` is the evaluation point in `F^log2(len)`, as in [`eval_prove`].
///
/// The verifier never sees the vector. It squashes the row commitments with the same weights the
/// prover used -- one multi-scalar multiplication over `rows` elements -- then carries that single
/// commitment through the rounds, checking one group equation at the end.
pub fn eval_verify(
    pp: &Params,
    c: &Commitment,
    point: &[F],
    value: F,
    proof: &EvalProof,
    t: &mut Transcript,
) -> bool {
    // A commitment of the wrong width or a proof with the wrong number of rounds is not a soundness
    // failure but a caller error; it is answered with `false` rather than an assert, because this
    // function's input is untrusted and a panic would be a denial-of-service surface. `protocol::verify`
    // filters the same two shapes earlier, so the branch is unreachable from the protocol. It comes
    // before the weights because those cost `O(sqrt(len))` even when the shapes are wrong.
    if c.len() != pp.rows || proof.len() != pp.cols.trailing_zeros() as usize {
        return false;
    }
    let (chi_hi, chi_lo) = split_weights(pp, point);

    // The squashed commitment: `sum_i chi_hi[i] * C_i`, one weight per row commitment. It commits
    // to `u`, whose `j`th entry is column `j` of `Z` summed with those weights.
    let mut squashed = group::msm(&chi_hi, c.elements());
    let mut a = chi_lo;
    let mut gens = pp.gens.to_vec();
    let mut claim = value;

    for round in &proof.rounds {
        absorb_dot_round(t, round);
        let ch = t.challenge(LABEL);
        // A zero challenge has no inverse, so this round cannot combine the two halves of `u`, `a`
        // and `g`: there is nothing to check, so reject. The prover panics on the same event
        // instead of rejecting, because there the only cost is a crash of our own process; a panic
        // here would be a denial-of-service surface.
        let ch_inv = match ch.inv() {
            Some(inv) => inv,
            None => return false,
        };
        let ch2 = ch * ch;
        let ch2_inv = ch_inv * ch_inv;

        // Both sides of the split contribute the same way: `⟨u', a'⟩` is the old claim plus
        // `c^2` times the left cross term plus `c^{-2}` times the right one, exactly as the
        // commitment picks up `c^2 left + c^{-2} right`.
        squashed = squashed + group::scale(ch2, round.left) + group::scale(ch2_inv, round.right);
        claim = claim + ch2 * round.left_a + ch2_inv * round.right_a;

        let half = gens.len() / 2;
        let (g_l, g_r) = gens.split_at(half);
        gens = (0..half)
            .map(|k| group::scale(ch_inv, g_l[k]) + group::scale(ch, g_r[k]))
            .collect();
        let (a_l, a_r) = a.split_at(half);
        a = (0..half).map(|k| ch_inv * a_l[k] + ch * a_r[k]).collect();
    }

    // One column left. The honest prover's entry `u_0` satisfies `claim = u_0 a_0` and its
    // folded commitment is `squashed = u_0 g_0`, but the verifier knows neither, so it checks both
    // at once: `claim * g_0 == a_0 * squashed`. For `a_0 != 0` that holds exactly when `squashed`
    // is the point `(claim / a_0) * g_0` -- one `u_0` satisfying both equations, not two facts
    // checkable one at a time. Written multiplicatively to avoid inverting `a_0`; at `a_0 = 0` it
    // degenerates to `claim == 0`, which says nothing about `squashed`.
    group::scale(claim, gens[0]) == group::scale(a[0], squashed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The values at the `len` cube points: what a commitment covers, and the dense representation
    /// `mle::eval` expects.
    fn cube_values(len: usize) -> Vec<F> {
        (0..len).map(|i| F::from_u64(i as u64 + 1)).collect()
    }

    /// A point with `coords` coordinates, deterministic so a failure is reproducible.
    fn eval_point(coords: usize) -> Vec<F> {
        (0..coords)
            .map(|i| F::from_u64((i as u64) * 7 + 3))
            .collect()
    }

    fn fresh_transcript() -> Transcript {
        Transcript::new(b"hyrax/test")
    }

    #[test]
    fn an_honest_evaluation_verifies() {
        let pp = setup(1 << 6);
        let values = cube_values(1 << 6);
        let point = eval_point(6);

        let mut tp = fresh_transcript();
        let (value, proof) = eval_prove(&pp, &values, &point, &mut tp);

        let mut tv = fresh_transcript();
        assert!(eval_verify(
            &pp,
            &commit(&pp, &values),
            &point,
            value,
            &proof,
            &mut tv
        ));
    }

    #[test]
    fn the_claimed_value_is_the_multilinear_extension_at_the_point() {
        // Independent of the protocol: the same cube values evaluated by the definition
        // (`mle::eval`), not by the row-squashing that `eval_prove` does.
        let pp = setup(1 << 6);
        let values = cube_values(1 << 6);
        let point = eval_point(6);
        let (value, _) = eval_prove(&pp, &values, &point, &mut fresh_transcript());
        assert_eq!(value, mle::eval(&values, &point));
    }

    #[test]
    fn a_wrong_value_is_rejected() {
        let pp = setup(1 << 6);
        let values = cube_values(1 << 6);
        let point = eval_point(6);
        let c = commit(&pp, &values);
        let (value, proof) = eval_prove(&pp, &values, &point, &mut fresh_transcript());

        let mut tv = fresh_transcript();
        assert!(!eval_verify(
            &pp,
            &c,
            &point,
            value + F::from_u64(1),
            &proof,
            &mut tv
        ));
    }

    #[test]
    fn a_commitment_to_another_vector_is_rejected() {
        let pp = setup(1 << 6);
        let values = cube_values(1 << 6);
        let point = eval_point(6);
        let (value, proof) = eval_prove(&pp, &values, &point, &mut fresh_transcript());

        let mut other = values.clone();
        other[0] += F::from_u64(1);
        let mut tv = fresh_transcript();
        assert!(!eval_verify(
            &pp,
            &commit(&pp, &other),
            &point,
            value,
            &proof,
            &mut tv
        ));
    }

    #[test]
    fn a_tampered_round_is_rejected() {
        let pp = setup(1 << 6);
        let values = cube_values(1 << 6);
        let point = eval_point(6);
        let c = commit(&pp, &values);
        let (value, mut proof) = eval_prove(&pp, &values, &point, &mut fresh_transcript());
        proof.rounds[0].left_a += F::from_u64(1);

        let mut tv = fresh_transcript();
        assert!(!eval_verify(&pp, &c, &point, value, &proof, &mut tv));
    }

    #[test]
    fn the_proof_has_one_round_per_halving() {
        let pp = setup(1 << 6);
        let (_, proof) = eval_prove(
            &pp,
            &cube_values(1 << 6),
            &eval_point(6),
            &mut fresh_transcript(),
        );
        assert_eq!(proof.len(), 3); // cols = 8
        assert_eq!(proof.to_bytes().len(), 3 * 128);
    }

    #[test]
    fn a_single_entry_vector_needs_no_rounds() {
        let pp = setup(1);
        let values = vec![F::from_u64(9)];
        let point: Vec<F> = Vec::new();
        let c = commit(&pp, &values);
        let (value, proof) = eval_prove(&pp, &values, &point, &mut fresh_transcript());
        assert!(proof.is_empty());
        assert_eq!(value, F::from_u64(9));
        assert!(eval_verify(
            &pp,
            &c,
            &point,
            value,
            &proof,
            &mut fresh_transcript()
        ));
    }

    #[test]
    fn a_proof_survives_the_wire_format() {
        let pp = setup(1 << 6);
        let (_, proof) = eval_prove(
            &pp,
            &cube_values(1 << 6),
            &eval_point(6),
            &mut fresh_transcript(),
        );
        let bytes = proof.to_bytes();
        assert_eq!(EvalProof::from_bytes(&bytes, pp.shape().1), Some(proof));
    }

    #[test]
    fn from_bytes_rejects_a_malformed_proof() {
        let pp = setup(1 << 6);
        let (_, proof) = eval_prove(
            &pp,
            &cube_values(1 << 6),
            &eval_point(6),
            &mut fresh_transcript(),
        );
        let bytes = proof.to_bytes();

        // One round short, one round long.
        assert_eq!(
            EvalProof::from_bytes(&bytes[..bytes.len() - 128], pp.shape().1),
            None
        );
        let mut longer = bytes.clone();
        longer.extend_from_slice(&bytes[..128]);
        assert_eq!(EvalProof::from_bytes(&longer, pp.shape().1), None);

        // A group element that is not a canonical encoding.
        let mut bad = bytes;
        bad[..32].copy_from_slice(&[0xffu8; 32]);
        assert_eq!(EvalProof::from_bytes(&bad, pp.shape().1), None);
    }

    #[test]
    fn the_layout_is_square_ish_and_covers_the_vector() {
        for bits in 0..=20u32 {
            let len = 1usize << bits;
            let (rows, cols) = shape_of(len);
            assert_eq!(rows * cols, len, "len = 2^{bits}");
            assert!(rows <= cols && cols <= 2 * rows, "len = 2^{bits}");
        }
        assert_eq!(shape_of(1 << 20), (1 << 10, 1 << 10));
        assert_eq!(shape_of(1 << 21), (1 << 10, 1 << 11));
    }

    #[test]
    fn a_commitment_has_one_element_per_row() {
        let pp = setup(1 << 10);
        let c = commit(&pp, &cube_values(1 << 10));
        assert_eq!(c.len(), 32);
        assert_eq!(c.to_bytes().len(), 32 * 32);
        assert!(!c.is_empty());
    }

    #[test]
    fn commit_is_linear_in_the_vector() {
        // The evaluation protocol combines commitments with the same scalars it uses on the
        // vectors, so this equality is load-bearing rather than incidental.
        let len = 1 << 6;
        let pp = setup(len);
        let (a, b) = (cube_values(len), cube_values(len));
        let sum: Vec<F> = a.iter().zip(&b).map(|(x, y)| *x + *y).collect();

        let lhs = commit(&pp, &sum);
        let rhs = Commitment(
            commit(&pp, &a)
                .0
                .iter()
                .zip(commit(&pp, &b).0.iter())
                .map(|(x, y)| *x + *y)
                .collect(),
        );
        assert_eq!(lhs, rhs);
    }

    #[test]
    fn open_accepts_the_committed_vector_and_rejects_another() {
        // Distinct vectors must not collide under `commit`: `open` recomputes the commitment and
        // compares, so a collision would let one vector be opened as the other. That property is
        // what this test pins; it is not repeated as a bare `assert_ne!` on two commitments.
        let len = 1 << 4;
        let pp = setup(len);
        let a = cube_values(len);
        let c = commit(&pp, &a);
        assert!(open(&pp, &c, &a));
        let mut b = a.clone();
        b[3] += F::from_u64(1);
        assert!(!open(&pp, &c, &b));
    }

    #[test]
    fn a_commitment_survives_the_wire_format() {
        let pp = setup(1 << 8);
        let c = commit(&pp, &cube_values(1 << 8));
        let bytes = c.to_bytes();
        assert_eq!(Commitment::from_bytes(&bytes), Some(c));
    }

    #[test]
    fn from_bytes_rejects_malformed_input() {
        assert_eq!(Commitment::from_bytes(&[]), None);
        // 31 bytes: not a whole number of elements.
        assert_eq!(Commitment::from_bytes(&[0u8; 31]), None);
        // 32 bytes that are not a canonical ristretto255 encoding.
        assert_eq!(Commitment::from_bytes(&[0xffu8; 32]), None);
    }

    #[test]
    #[should_panic(expected = "the committed vector must have a power-of-two length")]
    fn setup_rejects_a_length_that_is_not_a_power_of_two() {
        setup(1000);
    }

    #[test]
    #[should_panic(expected = "the vector must fill the")]
    fn commit_rejects_a_vector_of_the_wrong_length() {
        let pp = setup(1 << 4);
        commit(&pp, &cube_values((1 << 4) - 1));
    }
}
