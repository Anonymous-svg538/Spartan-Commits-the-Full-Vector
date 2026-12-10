//! The main protocol of §5.1, and the `prove` / `verify` entry points built from it.
//!
//! Setting: the prover holds a witness `w` and a public input `io`; together they form
//! Z = (io, 1, w), a vector of m field elements (m = number of constraints = number of
//! variables here). The instance holds iff (Az)_i * (Bz)_i = (Cz)_i for every row i.
//!
//! What the verifier ends up checking: three claimed evaluations v_A, v_B, v_C of the committed
//! witness, the value Z(r_y), and the three values A(r_x, r_y), B(r_x, r_y), C(r_x, r_y) that
//! it computes itself from the matrices -- joined by one product identity. Steps:
//!   1     P commits to w~ and sends C, before it sees any challenge
//!   2-4   the verifier samples tau and then r_x; T_1 = 0, mu_1 = log m, l_1 = 3
//!   5     sum-check #1 over G_{io,tau} reduces "sum of G over the cube is 0" to G_{io,tau}(r_x)
//!   6-7   P reports v_A, v_B, v_C; the verifier checks that the value from step 5 equals
//!         (v_A v_B - v_C) eq~(r_x, tau)
//!   8-10  the verifier samples r_A, r_B, r_C, and only then r_y; the claim becomes
//!         T_2 = r_A v_A + r_B v_B + r_C v_C, with mu_2 = log m, l_2 = 2
//!   11    sum-check #2 over M_{r_x} reduces that claim to e_y
//!   12-14 P reports Z~(r_y); the commitment scheme settles it against C with a dot-product argument
//!   15    same job, different mechanism: the paper rebuilds Z~(r_y) from the public half in closed
//!         form, this code instead evaluates the committed vector a second time, at a point that
//!         zeroes every index outside the public block, and compares with its own (io, 1)
//!   16-17 the verifier computes A/B/C at (r_x, r_y) in O(n) without the witness, and checks
//!         e_y = (r_A v_1 + r_B v_2 + r_C v_3) Z~(r_y)
//!   18    output 1
//! `prove` and `verify` derive every challenge from the transcript, which is what makes this a
//! non-interactive proof system. The `prove_g_is_zero` / `prove_m_sum` pair below takes challenges as
//! parameters instead; it exists for tests that drive one sum-check with chosen challenges.
//!
//! Not zero-knowledge: the round polynomials, w(r_y[1..]) and Z(r_y) are
//! linear functionals of w, so enough observations recover the witness. The three leakage
//! points and the cost of closing them are in `docs/zk-gap.md`.
//!
//! Ordering requirement: a commitment is published before the challenge it protects. Reversing
//! that lets the prover choose the opened value after seeing the challenge.
//!
//! The two layers here. `g_summand` / `m_summand` build the polynomial each sum-check sums;
//! `prove_g_is_zero` / `check_g_is_zero` and `prove_m_sum` / `check_m_sum` run one sum-check as a
//! reduction and hand the final claim back to the caller -- the interactive form, with every
//! challenge passed in. On top of that, `encode` / `prove` / `verify` run the whole protocol with
//! the challenges derived from a transcript, which is what makes it non-interactive.
//!
//! The two forms must not be confused. `sumcheck::prove` takes all challenges up front, so a prover
//! using it knows `r_x` before writing any message; that is fine when the challenges are honestly
//! random, and unsound when they are transcript-derived. The non-interactive path therefore uses the
//! round-by-round loops below, where round `i`'s challenge is drawn only after message `i` has been
//! absorbed.
//!
//! One departure from the paper's box, at steps 12-15: the commitment covers all of `Z`, not only the
//! witness.
//!
//! §5.1 assumes `|w| = |io| + 1` "without loss of generality". That assumption makes the first
//! coordinate of the cube choose between the public half `(io, 1)` and the witness half, so
//! `Z~(r_y)` splits in closed form -- `(1 - r_y[0]) * (io,1)~(r_y[1..]) + r_y[0] * w~(r_y[1..])` --
//! and the prover transports only `w~(r_y[1..])` (step 12) while the verifier recombines (step 15).
//! Honouring the assumption on a real instance means zero-padding `(io, 1)` up to the witness
//! length, which makes `m = 2|w|`: every table, both sum-checks and the encoding would then run over
//! twice the data. The paper's own evaluation does not satisfy the assumption either -- §9.1 reports
//! `|io| = 10` with `m` up to `2^20`, so `|w|` is about `m`, not `m/2`.
//!
//! So here `m = |io| + 1 + |w|`, the commitment covers all of `Z`, and step 12 reports `Z~(r_y)` itself.
//! Step 15 is not dropped: it is the step that ties the committed vector to the statement, and that has
//! to happen either way. What changes is how -- with no closed form to recombine, the verifier asks for
//! a second evaluation at a point only the public block can contribute to. What that costs is the
//! paper's free tie: the verifier has to establish that `Z`'s first `|io| + 1` entries are its own
//! `(io, 1)`, and it never sees `Z`. `public_block_point` picks a point whose
//! leading coordinates are zero, which zeroes `eq~` at every index outside the public block, and
//! `public_block_at` says what the block's extension should be. Two consequences:
//!
//!   - the comparison is right up to `k/|F|`, `k = log2(|io| + 1)`, rather than exact: a wrong block agrees at a random
//!     point only where the two extensions cross;
//!   - the public part has to be a power-of-two block, which `Instance::new` requires -- that is what
//!     lets a point select it, since `eq~` selects subcubes and not arbitrary entry ranges.
//!
//! Without the check a prover could commit to a different `io'` and prove that statement instead of
//! the one it was asked about. Recorded as entry 1 of `docs/divergences.md`.
//!
//! Paper: §5.1 (printed pp. 18-21), §5.2 closing paragraph (printed p. 22).
//!
//! API, each item tagged with the step it serves:
//!   `G_DEGREE`, `M_DEGREE`                 step 3 / step 9: degree bounds of the two sum-checks
//!   `g_summand(inst, z, tau)`              step 5: the polynomial sum-check #1 sums over
//!   `m_summand(inst, z, rx, r_abc)`        step 11: the polynomial sum-check #2 sums over
//!   `merged_claim(r_abc, values)`          step 9: the claim sum-check #2 starts from (Lemma 5.1)
//!   `prove_g_is_zero` / `check_g_is_zero`  step 5, prover side / verifier side (interactive form)
//!   `prove_m_sum` / `check_m_sum`          step 11, prover side / verifier side (interactive form)
//!   `labels`                               the transcript labels, one per role
//!   `encode`                               the paper's encoding step: parameters from the instance
//!   `prove` / `verify`                     steps 1-17, non-interactive, challenges from the
//!                                          transcript

use crate::errors::SpartanError;
use crate::field::{F, ONE, ZERO};
use crate::mle;
use crate::pcs::hyrax;
use crate::proof::Proof;
use crate::r1cs::{Instance, Shape};
use crate::sumcheck::{self, ProductSum, RoundPoly};
use crate::transcript::Transcript;

/// Where the protocol lives. The 18 steps themselves are listed in the module docs above.
pub const PAPER_REF: &str =
    "§5.1 (printed pp. 18-21); §5.2 (printed p. 22); §8 (printed pp. 31-32)";

/// Step 3's `l_1`: the degree bound of sum-check #1. `A(x) * B(x)` contributes two, `eq~(tau, x)`
/// one.
pub const G_DEGREE: usize = 3;

/// Step 9's `l_2`: the degree bound of sum-check #2. `M_{r_x}` is a product of two multilinear
/// tables.
pub const M_DEGREE: usize = 2;

/// Step 5: the polynomial sum-check #1 runs over, written as
/// `(Az)~ * (Bz)~ * eq~(tau, .) - (Cz)~ * eq~(tau, .)`. `tau` is the challenge sampled at step 2.
///
/// Splitting it into factors is what makes a round message computable at all: the factors are
/// multilinear, so each is recovered at an arbitrary point from its two adjacent table entries,
/// and the cubic is then evaluated pointwise. See `sumcheck::ProductSum`.
pub fn g_summand(inst: &Instance, z: &[F], tau: &[F]) -> ProductSum {
    assert_eq!(
        tau.len(),
        inst.shape.s(),
        "tau must carry exactly log m = {} coordinates",
        inst.shape.s()
    );
    let (az, bz, cz) = inst.mac_vecs(z);
    g_summand_tables(az, bz, cz, tau)
}

/// The same summand from tables the caller already holds.
///
/// `prove_on` needs `Az, Bz, Cz` twice -- here, where the sum-check binds and destroys them, and
/// after the sum-check for `v_A, v_B, v_C` -- so it computes them once and hands in copies. The cost
/// it avoids is one `mac_vecs` (221 ms at `2^20`); the cost it pays is three table copies.
pub fn g_summand_tables(az: Vec<F>, bz: Vec<F>, cz: Vec<F>, tau: &[F]) -> ProductSum {
    // `eq~(tau, .)` is a common factor, not a term on each side: the paper's `G` is
    // `eq~(tau, x) * (Az~(x) * Bz~(x) - Cz~(x))`, and distributing it would store the same table
    // twice (one extra fold per round, 32 MB at `2^20`) and multiply three times per sample instead
    // of twice.
    ProductSum::with_common(vec![mle::eq_evals(tau)], vec![az, bz], vec![cz])
}

/// Step 11: the polynomial sum-check #2 runs over, `M_{r_x}(y) =
/// (r_A A + r_B B + r_C C)(r_x, y) * Z(y)`.
///
/// `rx` is the point where the three matrices are evaluated; `r_abc` holds the three scalars that
/// merge their three claims into one (step 8, sampled after `v_A, v_B, v_C` are reported).
///
/// The table costs O(n): `Matrix::col_weights` gives `A~(r_x, y_j)` for every j, so no double sum
/// over the cube is ever formed. The merged table is called `weights` rather than `w`, because `w`
/// is the witness throughout the paper.
pub fn m_summand(inst: &Instance, z: &[F], rx: &[F], r_abc: [F; 3]) -> ProductSum {
    m_summand_tables(inst, z, &mle::eq_evals(rx), r_abc)
}

/// The same summand given `eq~(r_x, .)` as a table, which `prove_on` already built for `v_abc`.
pub fn m_summand_tables(inst: &Instance, z: &[F], eq_x: &[F], r_abc: [F; 3]) -> ProductSum {
    let m = inst.shape.num_vars;
    let mut weights = vec![ZERO; m];
    for (mat, r) in [
        (&inst.a, r_abc[0]),
        (&inst.b, r_abc[1]),
        (&inst.c, r_abc[2]),
    ] {
        let cols = mat.col_weights(eq_x, m);
        for (slot, v) in weights.iter_mut().zip(cols) {
            *slot += r * v;
        }
    }
    ProductSum::new(vec![weights, z.to_vec()], vec![])
}

/// Step 9: the claim sum-check #2 starts from, `r_A v_A + r_B v_B + r_C v_C` (Lemma 5.1, printed
/// p. 19). The three scalars are step 8's challenge.
///
/// One random linear combination of the three claimed evaluations. If any of them is wrong the
/// combination is wrong too, except with probability about 1/|F|.
pub fn merged_claim(r_abc: [F; 3], values: [F; 3]) -> F {
    r_abc[0] * values[0] + r_abc[1] * values[1] + r_abc[2] * values[2]
}

/// Step 5, prover side: the claim is that `G` sums to zero over the cube, so `T = 0`.
///
/// Returns the messages and the value `G(r_x)` they reduce to; the rest of the protocol works
/// with that value, and never with the table.
pub fn prove_g_is_zero(inst: &Instance, z: &[F], tau: &[F], coins: &[F]) -> (Vec<RoundPoly>, F) {
    let mut sum = g_summand(inst, z, tau);
    let rounds = sumcheck::prove(&mut sum, G_DEGREE, coins);
    (rounds, sum.value())
}

/// Step 5, verifier side: checks the messages against `T = 0` and returns the claim they leave
/// behind, to be compared with `(v_A * v_B - v_C) * eq~(tau, r_x)` at step 7.
pub fn check_g_is_zero(coins: &[F], rounds: &[RoundPoly]) -> Result<F, SpartanError> {
    sumcheck::verify(ZERO, G_DEGREE, coins, rounds)
}

/// Step 11, prover side: `T = r_A v_A + r_B v_B + r_C v_C` with degree bound 2.
///
/// Returns the messages and the value they reduce to, which is `M_{r_x}(r_y)`: one product of
/// two values, `Z(r_y)` and the merged matrix factor at `(r_x, r_y)` -- not three separate claims
/// as at step 6. Only the first comes from the commitment scheme (steps 12-14, where `PC.Eval`
/// settles `Z~(r_y)`); the second the verifier computes itself from the public matrices (steps
/// 16-17).
pub fn prove_m_sum(
    inst: &Instance,
    z: &[F],
    rx: &[F],
    r_abc: [F; 3],
    coins: &[F],
) -> (Vec<RoundPoly>, F) {
    let mut sum = m_summand(inst, z, rx, r_abc);
    let rounds = sumcheck::prove(&mut sum, M_DEGREE, coins);
    (rounds, sum.value())
}

/// Step 11, verifier side: `t` is the claim the caller built with `merged_claim` at step 9.
pub fn check_m_sum(t: F, coins: &[F], rounds: &[RoundPoly]) -> Result<F, SpartanError> {
    sumcheck::verify(t, M_DEGREE, coins, rounds)
}

/// One label per role in the transcript.
///
/// The labels are ours: the paper's implementation uses Merlin for the Fiat-Shamir transform
/// (printed p. 32) and says nothing about how messages are named. They are collected here so the
/// absorption order reads as one list, and so a test can compare `Transcript::recorded()` against it.
pub mod labels {
    pub const SHAPE: &str = "shape";
    pub const IO: &str = "io";
    /// Digest of the three constraint matrices: the shape and the public input do not name a
    /// circuit on their own (finding F7).
    pub const MATRICES: &str = "matrices";
    pub const COMMIT: &str = "commit";
    pub const TAU: &str = "tau";
    /// Sum-check #1: one label serves both the round messages and their challenges. Reusing it is
    /// safe because every internal action carries its own tag byte -- `0x01` for an absorbed
    /// message, `0x02` for a challenge, `0x03` for the fold-back -- so a repeated label cannot make
    /// one look like the other. The roles also alternate (message `i`, then draw `i`), which keeps
    /// the order unambiguous but is not what prevents the confusion.
    pub const SUMCHECK1: &str = "sc1";
    pub const V_ABC: &str = "v_abc";
    pub const R_A: &str = "r_A";
    pub const R_B: &str = "r_B";
    pub const R_C: &str = "r_C";
    /// Sum-check #2, same arrangement as [`SUMCHECK1`].
    pub const SUMCHECK2: &str = "sc2";
    pub const V_Z: &str = "v_z";
    /// The point the public-block check is made at. Its coordinates are drawn one per round, so the
    /// label is used `log m` times and always in the same position.
    pub const PUBLIC_BLOCK: &str = "public_block";
}

/// The paper's setup step: everything derivable from the instance alone.
///
/// The paper's setup is one line -- `pp <- PC.Setup(1^lambda, log m); output pp` (Figure 7, printed
/// p. 20) -- so the protocol's `pp` is the commitment scheme's parameters and nothing more, and this
/// function returns them directly. `prove` receives its `pp` from the caller; `verify` derives its
/// own copy inside itself, so a caller cannot hand the verifier parameters of its choosing.
pub fn encode(inst: &Instance) -> hyrax::Params {
    // The paper's setup parameter is a variable count, this one is an entry count: §5.1 (printed
    // p. 20) writes `PC.Setup(1^lambda, log m)`, which covers vectors of length `2^(log m) = m`, and
    // `setup(m)` asks for that same coverage. The two numbers differ by the exponent, not by a
    // mistake.
    hyrax::setup(inst.shape.num_vars)
}

fn shape_bytes(shape: &Shape) -> Vec<u8> {
    let mut out = Vec::with_capacity(24);
    for n in [shape.num_vars, shape.num_io, shape.num_nonzeros] {
        out.extend((n as u64).to_le_bytes());
    }
    out
}

fn fields_bytes(values: &[F]) -> Vec<u8> {
    let mut out = Vec::with_capacity(values.len() * 32);
    for v in values {
        out.extend(v.to_bytes());
    }
    out
}

/// The public block of `Z`: the entries `(io, 1)`, at the front of the vector.
///
/// Named for what it is rather than after `io`, which is only its first `num_io` entries -- the
/// constant `1` is the last one, and it is the entry that makes `num_io + 1` the block's length.
fn public_block(inst: &Instance) -> Vec<F> {
    inst.io
        .iter()
        .copied()
        .chain(std::iter::once(ONE))
        .collect()
}

/// `eq~(r, e_index)`: the weight `r` gives the cube vertex whose index is `index`.
///
/// Coordinate 0 is the most significant bit of the index, the order `mle::eq_evals` builds and
/// `mle::eval` reads. Computing one weight directly, rather than a `2^s`-entry table, is what keeps
/// the public-block check at `O(|io| log m)` instead of `O(m)`.
fn eq_at_index(r: &[F], index: usize) -> F {
    let s = r.len();
    let mut acc = ONE;
    for (j, &rj) in r.iter().enumerate() {
        let bit = (index >> (s - 1 - j)) & 1;
        acc *= if bit == 1 { rj } else { ONE - rj };
    }
    acc
}

/// What the block `(io, 1)` extends to at `r`: `sum_{i < num_io + 1} (io,1)_i * eq~(r, e_i)`.
///
/// The summands are the block's own entries, not `Z`'s: the function reads the instance and nothing
/// else, and the bound is the block's length. That bound is also the cost -- `O(num_io * log m)` and
/// not `O(m)`, since `num_io + 1` vertices contribute however large `m` is.
///
/// This is the block's extension, not `Z~`'s value: `Z~` also sums the witness entries, and those
/// terms vanish only at a point whose leading `log m - log(num_io + 1)` coordinates are zero -- the
/// points `public_block_point` produces, and the only points this is called with. There the two agree,
/// so the number returned is what a `Z` with the right block must evaluate to.
///
/// It answers a conditional question: whether the commitment really produces this number is what the
/// second evaluation proof establishes. A block that differs yields a different value except where the
/// two extensions cross: their difference is multilinear in the block's `k = log2(num_io + 1)`
/// coordinates, so a random point hits a root with probability at most `k/|F|`.
fn public_block_at(inst: &Instance, r: &[F]) -> F {
    // The doc's precondition: callers pass points from `public_block_point`, which are zero on the
    // leading coordinates. Off them the sum below is a different function -- the witness entries start
    // contributing -- and the only symptom would be an honest proof failing at step 15. The signature
    // cannot say this, and the check is `log m` comparisons against a function that costs
    // `O(num_io * log m)`, so it runs in release too.
    let leading = r.len() - inst.shape.public_block_bits();
    assert!(
        r[..leading].iter().all(|c| *c == ZERO),
        "public_block_at wants a point that is zero on the leading coordinates"
    );
    let mut acc = ZERO;
    for (i, v) in public_block(inst).iter().enumerate() {
        acc += *v * eq_at_index(r, i);
    }
    acc
}

/// The point the public-block check is made at.
///
/// `Z` is `(io, 1, w)`, so the public entries are the low indices `[0, num_io + 1)` -- a block, which
/// `Instance::new` requires to be a power of two. Setting the leading `log m - k` coordinates to zero
/// zeroes the weight of every index outside that block (`eq~(0, e) = 1 - e`, so any set bit kills the
/// term), and the last `k` coordinates then run over the block. What the verifier's expected value
/// computes is therefore exactly what the committed vector evaluates to, if its block is `(io, 1)`.
fn public_block_point(inst: &Instance, t: &mut Transcript) -> Vec<F> {
    let s = inst.shape.s();
    let k = inst.shape.public_block_bits();
    let mut r = vec![ZERO; s - k];
    r.extend(draw(t, labels::PUBLIC_BLOCK, k));
    r
}

/// Absorbs the statement: the shape, then the public input. Both go in before any message, so
/// nothing the prover sends can be replayed against a different statement.
fn absorb_statement(t: &mut Transcript, inst: &Instance) {
    t.absorb(labels::SHAPE, &shape_bytes(&inst.shape));
    t.absorb(labels::IO, &fields_bytes(&inst.io));
    // The shape and `io` do not name a circuit: two instances that agree on both share every
    // challenge, and only the final matrix evaluation would separate them -- a single random linear
    // equation in the matrix entries, which a prover who chose the matrices could always satisfy.
    // The digest closes that (finding F7 in `audits/2026-12-05-red-team.md`).
    t.absorb(labels::MATRICES, inst.matrices_digest());
}

/// A transcript positioned after the statement: the state both sides start the protocol from.
fn start_transcript(inst: &Instance) -> Transcript {
    let mut t = Transcript::new(b"spartan_v1");
    absorb_statement(&mut t, inst);
    t
}

fn draw(t: &mut Transcript, label: &str, count: usize) -> Vec<F> {
    (0..count).map(|_| t.challenge(label)).collect()
}

/// The claim a summand starts from: its sum over the whole cube.
///
/// `ProductSum::value` is the sum of the *remaining* table and is only defined once every variable
/// is bound, so it cannot answer this before the first round; the sum of the two halves of the first
/// round is the same quantity and is defined from the start.
fn cube_sum(sum: &ProductSum) -> F {
    sum.round_sum(ZERO) + sum.round_sum(ONE)
}

fn absorb_round(t: &mut Transcript, label: &str, round: &RoundPoly) {
    t.absorb(label, &fields_bytes(round.samples()));
}

/// Prover side of one sum-check, in Fiat-Shamir form: message `i` is absorbed before challenge `i`
/// is drawn, and the challenge is what the polynomial is then bound to.
///
/// The returned vector is the challenge vector the caller needs afterwards (`r_x` for #1, `r_y` for
/// #2).
fn run_prover(
    sum: &mut ProductSum,
    ell: usize,
    t: &mut Transcript,
    label: &str,
) -> (Vec<RoundPoly>, Vec<F>) {
    sumcheck::prove_with(sum, ell, |msg| {
        absorb_round(t, label, msg);
        t.challenge(label)
    })
}

/// Verifier side: walks the received messages, absorbing each into the transcript and deriving the
/// challenge that follows it from the prefix absorbed so far (`Transcript::challenge`), then hands the
/// pair to `sumcheck::verify`. That hash chain is the whole derivation: the messages are its only
/// input -- no challenge is transmitted, and none is chosen here -- and both sides run the same walk,
/// which is why they arrive at the same values.
fn run_verifier(
    claim: F,
    ell: usize,
    rounds: &[RoundPoly],
    t: &mut Transcript,
    label: &str,
) -> Result<(F, Vec<F>), SpartanError> {
    let mut coins = Vec::with_capacity(rounds.len());
    for msg in rounds {
        absorb_round(t, label, msg);
        coins.push(t.challenge(label));
    }
    let final_claim = sumcheck::verify(claim, ell, &coins, rounds)?;
    Ok((final_claim, coins))
}

/// Steps 1-13 on the prover's side; steps 14-18 are the verifier's alone.
///
/// The argument order is `(instance, witness)`: the witness last, because it is the only argument
/// the verifier never sees. What is *not* an argument: `pp`. The parameters exist only one way --
/// the paper's setup, `PC.Setup(1^lambda, log m)`, which for this scheme is a pure function of
/// `m`, and `m` is fixed by the instance -- so this function derives them with [`encode`], exactly
/// as [`verify`] does. There is no parameter slot for a caller to fill wrongly.
///
/// Returns an error instead of a proof when the witness does not satisfy the instance. The check is
/// the encoded sum being non-zero: for an unsatisfying witness that sum is zero only with
/// probability about `log m / |F|`, so the refusal is almost always immediate and never claims more
/// than it checks.
pub fn prove(inst: &Instance, w: &[F]) -> Result<Proof, SpartanError> {
    let pp = encode(inst);
    prove_on(&mut start_transcript(inst), &pp, inst, w)
}

/// Test hook: the prover of `prove`, except that `lie` may replace sum-check #2's summand.
///
/// It exists to pin the verifier's **final** comparison for sum-check #2. A proof whose
/// `rounds_m` were tampered with changes `r_y`, so the evaluation proof rejects it first and that
/// comparison is never reached; the only way to reach it with everything else honest is to compute
/// well-formed #2 messages for a different summand. That is what this builds, and
/// `tests/lying_prover.rs` is the one caller.
#[cfg(feature = "test-helpers")]
pub fn prove_with_lying_sum2(
    inst: &Instance,
    w: &[F],
    mut lie: impl FnMut(&mut ProductSum),
) -> Result<Proof, SpartanError> {
    let pp = encode(inst);
    prove_on_with(&mut start_transcript(inst), &pp, inst, w, Some(&mut lie))
}

/// The prover's steps, run on a transcript the caller supplies.
///
/// Lines of its own for steps 1-2, 5-6 and 8-13. Steps 3, 4 and 10 have none: step 3's constants are
/// `G_DEGREE`, `M_DEGREE` and `sum.remaining_vars()`, and steps 4 and 10 draw `r_x` and `r_y` one
/// coordinate at a time inside steps 5 and 11 respectively. Steps 14-18 belong to the verifier. What
/// holds throughout: the statement is absorbed first, and message `i` is absorbed before challenge `i`
/// is drawn.
///
/// Exists so a test can pass a transcript with `record()` on and compare the absorption order with
/// the list in `labels`; nothing else calls it with a non-fresh transcript.
fn prove_on(
    t: &mut Transcript,
    pp: &hyrax::Params,
    inst: &Instance,
    w: &[F],
) -> Result<Proof, SpartanError> {
    prove_on_with(t, pp, inst, w, None)
}

/// The body of `prove_on`, with a test-only hook: `lie` may replace sum-check #2's summand after
/// the claim it must sum to has been computed. `None` is the protocol; see
/// `prove_with_lying_sum2`.
fn prove_on_with(
    t: &mut Transcript,
    pp: &hyrax::Params,
    inst: &Instance,
    w: &[F],
    lie: Option<&mut dyn FnMut(&mut ProductSum)>,
) -> Result<Proof, SpartanError> {
    let z = inst.z(w);
    let s = inst.shape.s();

    // Step 1: the commitment goes in before any challenge exists.
    let commitment = hyrax::commit(pp, &z);
    t.absorb(labels::COMMIT, &commitment.to_bytes());

    // Step 2: tau. The prover derives it rather than receiving it, because the transcript already
    // holds the statement and the commitment: both sides compute the same value, and it is fixed only
    // after `C` was absorbed -- which is what keeps the prover from choosing `Z` with tau in hand.
    let tau = draw(t, labels::TAU, s);

    // Step 5: sum-check #1, whose claim is T_1 = 0 -- Theorem 4.1 (printed p. 16) gives that sum
    // for a satisfying witness.
    //
    // One matrix-vector product for the whole proof: the sum-check below binds and destroys the
    // three tables, and steps 6-7 need them again, so they are computed once and copied in.
    let (az, bz, cz) = inst.mac_vecs(&z);
    // The refusal is on the rows, not on the sum. The rows are the exact statement and cost one
    // multiplication each with `az`, `bz`, `cz` already in hand, where checking the sum instead
    // would mean a full traversal of the cube before the first message (0.61 s at `2^20`,
    // measured). Theorem 4.1 only says a satisfying witness makes the sum vanish, so the sum is
    // a consequence, not the statement.
    if !inst.rows_hold(&az, &bz, &cz) {
        return Err(SpartanError::InstanceUnsatisfied);
    }
    let mut sum = g_summand_tables(az.clone(), bz.clone(), cz.clone(), &tau);
    let (rounds_g, rx) = run_prover(&mut sum, G_DEGREE, t, labels::SUMCHECK1);
    let g_at_rx = sum.value();

    // Step 6: the three claimed evaluations, and the identity step 7 will check. The paper defines them
    // as a contraction over the second block, `v_A = sum over y of A~(r_x, y) * Z~(y)` (printed p. 19),
    // because that sum is the object sum-check #2 reduces. It is not a product of two extensions at a
    // point: `A` is a matrix and `z` a vector, and the paper's form sums over the shared block.
    //
    // The prover computes the same element as `(Az)~(r_x)`, without forming that sum. Expanding both
    // extensions, the inner sum over `y` collapses -- `eq_j(y)` is 1 at the single vertex `y = j` and 0
    // elsewhere -- leaving `sum_i eq_i(r_x) * (Az)_i`. So one matrix-vector product replaces a sum over
    // the whole cube, and the two are equal rather than merely similar.
    // One `eq~(r_x, .)` table, used three times here and once more by sum-check #2.
    let eq_x = mle::eq_evals(&rx);
    let v_abc = [
        mle::eval_tables(&az, &eq_x),
        mle::eval_tables(&bz, &eq_x),
        mle::eval_tables(&cz, &eq_x),
    ];
    debug_assert_eq!(
        g_at_rx,
        (v_abc[0] * v_abc[1] - v_abc[2]) * mle::eq_at(&tau, &rx),
        "the sum-check's final claim must equal (v_A v_B - v_C) eq~(tau, r_x)"
    );
    t.absorb(labels::V_ABC, &fields_bytes(&v_abc));

    // Step 8: the three weights, derived from the transcript after `v_abc` has been absorbed. The
    // prover had to fix `v_A, v_B, v_C` before it could learn them, so it cannot choose those claims
    // to fit these weights -- the independence Lemma 5.1 assumes.
    let r_abc = [
        t.challenge(labels::R_A),
        t.challenge(labels::R_B),
        t.challenge(labels::R_C),
    ];
    // Step 9: the claim sum-check #2 starts from, T_2 = r_A v_A + r_B v_B + r_C v_C (Lemma 5.1).
    let merged = merged_claim(r_abc, v_abc);

    // Step 11: sum-check #2, whose challenges are r_y.
    let mut sum2 = m_summand_tables(inst, &z, &eq_x, r_abc);
    match lie {
        Some(f) => f(&mut sum2),
        None => debug_assert_eq!(
            cube_sum(&sum2),
            merged,
            "M sums to the merged claim, which is Lemma 5.1"
        ),
    }
    let (rounds_m, ry) = run_prover(&mut sum2, M_DEGREE, t, labels::SUMCHECK2);

    // Steps 12-13: the claimed value of `Z~` at `r_y`, and the argument that settles it. Step 14, the
    // check on that argument, is the verifier's alone. The commitment covers all of `Z`, so the
    // value is reported as it is; the paper commits only `w`, reports `w~(r_y[1..])` and rebuilds
    // `Z~(r_y)` from its own `(io, 1)~(r_y[1..])` at step 15. There is no step 15 here. See the
    // module docs, "One departure from the paper's box".
    let v_z = mle::eval(&z, &ry);
    t.absorb_field(labels::V_Z, v_z);
    let (claimed, eval) = hyrax::eval_prove(pp, &z, &ry, t);
    // The commitment layer returns its own claim; it must be the value computed just above, or the
    // proof would carry two different ones.
    assert_eq!(
        claimed, v_z,
        "the evaluation proof must claim the value computed here"
    );

    // The replacement for step 15: a second evaluation, at a point the transcript picks, against the
    // value `(io, 1)` gives there. The prover does not send that value -- the verifier computes it --
    // so the only thing the prover contributes is the proof that the committed vector agrees.
    let r_pub = public_block_point(inst, t);
    let (block_at_r, public_eval) = hyrax::eval_prove(pp, &z, &r_pub, t);
    debug_assert_eq!(
        block_at_r,
        public_block_at(inst, &r_pub),
        "the committed block must evaluate to the public block's extension"
    );

    Ok(Proof {
        commitment,
        rounds_g,
        v_abc,
        rounds_m,
        v_z,
        eval,
        public_eval,
    })
}

/// The verifier's side: recompute the challenges, check each message against the claim it extends,
/// and close with the matrix identity of steps 16-17.
///
/// Lines of its own for steps 2, 5, 7-9, 11, 12-14 and 16-18. Step 6 arrives inside the proof as
/// `v_abc`; steps 1, 3, 4 and 10 have none for the same reasons as on the prover's side; step 15 has
/// none either -- the public-block check stands in for it (see the module docs).
///
/// Before the steps begin, three guards reject proofs no step would look at: a round count that
/// disagrees with `log m`, a commitment whose width disagrees with the layout, and evaluation proofs
/// whose round counts do. Only a `Proof` assembled in memory can trip any of them -- `from_bytes`
/// derives all three from the same header.
///
/// Note what is *not* an argument: no challenge, no `coins`, and no `pp`. The challenges exist
/// only one way -- derived here from the transcript -- so a caller cannot supply a set that suits
/// it. The parameters exist only one way too: the paper's setup is `PC.Setup(1^lambda, log m)` and
/// this scheme's `pp` is a pure function of `m`, which the absorbed statement already fixes
/// (`labels::SHAPE`), so this function derives its own copy with [`encode`] -- `cols` hash-to-curve
/// derivations, about 6 ms at `2^20`, and no group tables -- instead of taking one that a caller
/// could pass wrong. The prover still takes `pp` as an argument ([`prove`]): it derived one to
/// commit with, and the paper's syntax passes it. The verifier has nothing to receive.
pub fn verify(inst: &Instance, proof: &Proof) -> Result<(), SpartanError> {
    let s = inst.shape.s();

    if proof.rounds_g.len() != s || proof.rounds_m.len() != s {
        return Err(SpartanError::RoundCountMismatch {
            rounds: proof.rounds_g.len(),
            challenges: s,
        });
    }
    // `from_bytes` derives these from `s`, so a parsed proof cannot fail them. Only a proof assembled
    // in memory can, because `Proof`'s fields are public. The checks keep that case an error here
    // instead of a panic inside the commitment layer, where the shape is asserted and the rounds of
    // the evaluation argument are indexed.
    let (rows, cols) = hyrax::shape_of(1 << s);
    if proof.commitment.len() != rows {
        return Err(SpartanError::ProofMalformed {
            reason: "the commitment's length disagrees with the layout",
        });
    }
    // `log2(cols)`: the dot-product argument halves both vectors once per column bit, so this counts
    // halvings, not messages. `rounds_g` / `rounds_m` are the other thing -- the message lists.
    let halvings = cols.trailing_zeros() as usize;
    if proof.eval.len() != halvings || proof.public_eval.len() != halvings {
        return Err(SpartanError::ProofMalformed {
            reason: "an evaluation proof's halving count disagrees with the layout",
        });
    }

    // Derive the parameters rather than receive them: they are `f(m)`, and `m` is bound in the
    // transcript before any message. See the doc comment.
    let pp = encode(inst);
    verify_on(&mut start_transcript(inst), &pp, inst, proof)
}

/// The verifier's steps, run on a transcript the caller supplies -- the mirror of `prove_on`.
///
/// Exists for the same reason: a test can pass a transcript with `record()` on and compare the
/// verifier's absorption order with the prover's, which is the property Fiat-Shamir rests on.
fn verify_on(
    t: &mut Transcript,
    pp: &hyrax::Params,
    inst: &Instance,
    proof: &Proof,
) -> Result<(), SpartanError> {
    let s = inst.shape.s();
    t.absorb(labels::COMMIT, &proof.commitment.to_bytes());

    // Step 2: tau, the same draw the prover made, from a transcript holding the statement and `C`.
    let tau = draw(t, labels::TAU, s);

    // Steps 5 and 7: run sum-check #1 and join its final claim with the prover's three values.
    let (g_at_rx, rx) = run_verifier(ZERO, G_DEGREE, &proof.rounds_g, t, labels::SUMCHECK1)?;
    let [va, vb, vc] = proof.v_abc;
    if g_at_rx != (va * vb - vc) * mle::eq_at(&tau, &rx) {
        return Err(SpartanError::ClaimMismatch);
    }
    t.absorb(labels::V_ABC, &fields_bytes(&proof.v_abc));

    // Steps 8-9: the three weights and the merged claim they build.
    let r_abc = [
        t.challenge(labels::R_A),
        t.challenge(labels::R_B),
        t.challenge(labels::R_C),
    ];
    let merged = merged_claim(r_abc, proof.v_abc);

    // Step 11.
    let (m_at_ry, ry) = run_verifier(merged, M_DEGREE, &proof.rounds_m, t, labels::SUMCHECK2)?;

    // Steps 12-14: the commitment settles v_Z.
    t.absorb_field(labels::V_Z, proof.v_z);
    if !hyrax::eval_verify(pp, &proof.commitment, &ry, proof.v_z, &proof.eval, t) {
        return Err(SpartanError::CommitmentMismatch);
    }

    // The public block, in place of the paper's step 15. `Z` starts with `io` and the constant 1,
    // and the commitment covers all of `Z`, so the commitment alone ties the proof to no particular
    // statement: a prover can commit to an `io'` of its choosing and prove that instead. So the
    // verifier evaluates the committed vector at a point of the transcript's choosing and compares
    // the result with the public block's extension at that point.
    //
    // The comparison is no longer exact: the verifier never sees the block, only this one number,
    // so a wrong block passes with probability at most `k/|F|`, `k = log2(|io| + 1)` -- a wrong
    // block changes the extension as a polynomial, and a random point hits a difference's root
    // only by accident.
    let r_pub = public_block_point(inst, t);
    let expected = public_block_at(inst, &r_pub);
    if !hyrax::eval_verify(
        pp,
        &proof.commitment,
        &r_pub,
        expected,
        &proof.public_eval,
        t,
    ) {
        return Err(SpartanError::ClaimMismatch);
    }

    // Steps 16-17: the matrix side is public, so the verifier computes it itself. The two evaluation
    // tables are built once and shared by the three matrices: at `2^20` a table costs 84 ms, and
    // building them per matrix meant six where two suffice -- 37% of the verifier's run time. The
    // public-block check above played step 15's part: same job of tying the commitment to `(io, 1)`,
    // reached by evaluation instead of by recombining a closed form.
    let ex = mle::eq_evals(&rx);
    let ey = mle::eq_evals(&ry);
    let a = inst.a.eval_tables(&ex, &ey);
    let b = inst.b.eval_tables(&ex, &ey);
    let c = inst.c.eval_tables(&ex, &ey);
    let expected = (r_abc[0] * a + r_abc[1] * b + r_abc[2] * c) * proof.v_z;
    if m_at_ry != expected {
        return Err(SpartanError::ClaimMismatch);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encoding::g_eval;
    use crate::field::ONE;
    use crate::test_support::{point, two_mul_instance, two_mul_witness};

    /// The same instance with one witness entry changed, so every row that uses it fails.
    fn violated() -> Vec<F> {
        let mut w = two_mul_witness();
        w[2] = F::from_u64(5);
        w
    }

    /// The instance and witness every end-to-end test runs on.
    fn honest_run() -> (Instance, Vec<F>) {
        (two_mul_instance(42), two_mul_witness())
    }

    /// Walks the verifier's chain: each message plus the claim carried in determines the round's
    /// polynomial (the message holds `g(0), g(2), ..., g(ell)`, and `g(1) = e - g(0)` is what makes
    /// `g(0) + g(1) = e` hold), and the claim for the next round is that polynomial at the
    /// challenge. Stated directly rather than through `verify`, so the criterion stands on its own.
    fn chain(rounds: &[RoundPoly], coins: &[F], t: F) {
        let mut e = t;
        for (i, rp) in rounds.iter().enumerate() {
            e = rp.at(coins[i], e);
        }
    }

    /// Steps 1-4 in one line: `G` sums to zero exactly when the instance holds, which is the
    /// claim sum-check #1 (step 5) starts from.
    #[test]
    fn g_sums_to_zero_exactly_when_the_instance_holds() {
        let inst = two_mul_instance(42);
        let tau = point(&[3, 5, 7]);

        for (w, holds) in [(two_mul_witness(), true), (violated(), false)] {
            let z = inst.z(&w);
            let g = g_summand(&inst, &z, &tau);
            let total = g.round_sum(ZERO) + g.round_sum(ONE);
            assert_eq!(total.is_zero(), holds, "instance holds = {holds}");
        }
    }

    /// Step 5: the value the messages reduce to is `G(r_x)`, the claim step 7 checks.
    #[test]
    fn sumcheck_one_ends_at_g_of_the_point() {
        let inst = two_mul_instance(42);
        let z = inst.z(&two_mul_witness());
        let tau = point(&[3, 5, 7]);
        let rx = point(&[11, 2, 9]);

        let (rounds, claim) = prove_g_is_zero(&inst, &z, &tau, &rx);
        assert_eq!(rounds.len(), inst.shape.s());
        assert_eq!(claim, g_eval(&inst, &z, &rx, &tau));
        assert_eq!(
            check_g_is_zero(&rx, &rounds).expect("honest messages must verify"),
            claim
        );
    }

    /// Step 11: the value the messages reduce to is `M_{r_x}(r_y)`, the claim step 17 checks.
    #[test]
    fn sumcheck_two_ends_at_the_product_of_two_extensions() {
        let inst = two_mul_instance(42);
        let z = inst.z(&two_mul_witness());
        let rx = point(&[11, 2, 9]);
        let ry = point(&[4, 8, 1]);
        let r_abc = [F::from_u64(6), F::from_u64(13), F::from_u64(2)];

        let (az, bz, cz) = inst.mac_vecs(&z);
        let values = [
            mle::eval(&az, &rx),
            mle::eval(&bz, &rx),
            mle::eval(&cz, &rx),
        ];
        let t = merged_claim(r_abc, values);

        // The claim the verifier starts from is exactly the sum of the table.
        let sum = m_summand(&inst, &z, &rx, r_abc);
        assert_eq!(sum.round_sum(ZERO) + sum.round_sum(ONE), t);

        let (rounds, claim) = prove_m_sum(&inst, &z, &rx, r_abc, &ry);
        assert_eq!(rounds.len(), inst.shape.s());
        assert_eq!(
            check_m_sum(t, &ry, &rounds).expect("honest messages must verify"),
            claim
        );

        // Independent oracle: M_{r_x}(r_y) = (r_A A + r_B B + r_C C)(r_x, r_y) * Z(r_y).
        let abc = r_abc[0] * inst.a.eval(&rx, &ry)
            + r_abc[1] * inst.b.eval(&rx, &ry)
            + r_abc[2] * inst.c.eval(&rx, &ry);
        assert_eq!(claim, abc * mle::eval(&z, &ry));
    }

    /// Step 5 on a witness that breaks one row: the first message is the one that catches it.
    #[test]
    fn a_violated_instance_fails_the_first_check() {
        let inst = two_mul_instance(42);
        let z = inst.z(&violated());
        let tau = point(&[3, 5, 7]);
        // The challenges must avoid `0, 2, 3`: the round polynomial is pinned at those points, so
        // the error a wrong claim introduces is `delta * L_1(r)` with `L_1` the Lagrange basis of
        // the reconstructed point `1`, and `L_1` vanishes exactly there. A challenge landing on one
        // of them would hide the error instead of exposing it (probability `3/|F|`).
        let rx = point(&[11, 5, 9]);

        let (rounds, true_value) = prove_g_is_zero(&inst, &z, &tau, &rx);
        let got = check_g_is_zero(&rx, &rounds).expect("well-formed messages parse");
        assert_ne!(
            got, true_value,
            "starting from the claim T_1 = 0 must not land on the true value for a violated instance -- that difference is what step 7 compares"
        );
    }

    /// Steps 5 and 11: the per-round check `g_i(0) + g_i(1) = g_{i-1}(r_{i-1})`, in both.
    #[test]
    fn the_claim_chain_holds_round_by_round_in_both_invocations() {
        let inst = two_mul_instance(42);
        let z = inst.z(&two_mul_witness());
        let tau = point(&[3, 5, 7]);
        let rx = point(&[11, 2, 9]);
        let ry = point(&[4, 8, 1]);
        let r_abc = [F::from_u64(6), F::from_u64(13), F::from_u64(2)];

        // #1 starts from the claim "G sums to zero".
        let (rounds1, _) = prove_g_is_zero(&inst, &z, &tau, &rx);
        chain(&rounds1, &rx, ZERO);

        // #2 starts from the merged claim of the three matrix-vector products.
        let (az, bz, cz) = inst.mac_vecs(&z);
        let t = merged_claim(
            r_abc,
            [
                mle::eval(&az, &rx),
                mle::eval(&bz, &rx),
                mle::eval(&cz, &rx),
            ],
        );
        let (rounds2, _) = prove_m_sum(&inst, &z, &rx, r_abc, &ry);
        chain(&rounds2, &ry, t);
    }

    #[test]
    fn an_honest_proof_verifies() {
        let (inst, w) = honest_run();
        let proof = prove(&inst, &w).expect("the witness satisfies the instance");
        assert_eq!(verify(&inst, &proof), Ok(()));
    }

    #[test]
    fn a_wrong_witness_is_refused() {
        let (inst, mut w) = honest_run();
        w[0] += ONE;
        assert!(
            !inst.is_satisfied(&inst.z(&w)),
            "the test witness must be wrong"
        );
        assert_eq!(
            prove(&inst, &w),
            Err(SpartanError::InstanceUnsatisfied),
            "a prover must refuse to prove a false statement"
        );
    }

    /// The refusal in step 5 is the row check, so this pins both directions: an honest witness
    /// holds on every row, a perturbed one breaks a row. (The old form of this test pinned
    /// `g_1(0) + g_1(1) = sum G`, which the prover no longer computes -- the rows are the exact
    /// statement, and Theorem 4.1's sum is a consequence.)
    #[test]
    fn the_refusal_is_the_row_check() {
        let (inst, w) = honest_run();
        let (az, bz, cz) = inst.mac_vecs(&inst.z(&w));
        assert!(
            inst.rows_hold(&az, &bz, &cz),
            "an honest witness holds on every row"
        );

        let mut bad = w.clone();
        bad[0] += ONE;
        let (az, bz, cz) = inst.mac_vecs(&inst.z(&bad));
        assert!(
            !inst.rows_hold(&az, &bz, &cz),
            "a perturbed witness breaks a row"
        );
    }

    #[test]
    fn a_proof_with_more_rounds_than_the_instance_is_refused() {
        // The parser bounds `s` by the buffer, not by any instance: `proof`'s own layout tests show
        // bytes for `s = 1, 2, 3` parsing, and a header alone cannot say what `log m` is. What the
        // header *does* decide, now that the layout follows from it, is the commitment's size and
        // both evaluation proofs' round counts -- so a proof whose extra round was added in memory
        // no longer serialises into something parseable. The instance still supplies `log m`, and
        // `verify` refuses the extra round first, before the shapes are looked at.
        let (inst, w) = honest_run();
        let mut proof = prove(&inst, &w).expect("honest");
        let s = proof.rounds_g.len();

        proof.rounds_g.push(proof.rounds_g[0].clone());
        proof.rounds_m.push(proof.rounds_m[0].clone());

        assert_eq!(
            verify(&inst, &proof),
            Err(SpartanError::RoundCountMismatch {
                rounds: s + 1,
                challenges: s,
            })
        );
    }

    #[test]
    fn a_proof_whose_parts_disagree_with_its_header_is_refused() {
        // `Proof`'s members are public, so a caller can build one whose commitment or evaluation
        // proofs do not match `s`. `verify` turns that into an error instead of letting the
        // commitment layer assert, or the halving loop index past the end.
        let (inst, w) = honest_run();
        let honest = prove(&inst, &w).expect("honest");

        let mut short_commitment = honest.clone();
        let (rows, cols) = hyrax::shape_of(inst.shape.num_vars);
        short_commitment.commitment = hyrax::Commitment::from_bytes(&vec![0u8; (rows - 1) * 32])
            .expect("zeros are canonical");
        assert!(matches!(
            verify(&inst, &short_commitment),
            Err(SpartanError::ProofMalformed { .. })
        ));

        let mut short_eval = honest.clone();
        let rounds = cols.trailing_zeros() as usize;
        let bytes = vec![0u8; (rounds - 1) * 128];
        short_eval.eval =
            hyrax::EvalProof::from_bytes(&bytes, cols / 2).expect("zeros are canonical");
        assert!(matches!(
            verify(&inst, &short_eval),
            Err(SpartanError::ProofMalformed { .. })
        ));

        // The same guard covers `public_eval`; both halves are checked, so both are exercised.
        let mut short_public = honest;
        short_public.public_eval =
            hyrax::EvalProof::from_bytes(&bytes, cols / 2).expect("zeros are canonical");
        assert!(matches!(
            verify(&inst, &short_public),
            Err(SpartanError::ProofMalformed { .. })
        ));
    }

    #[test]
    fn a_tampered_v_abc_is_rejected() {
        let (inst, w) = honest_run();
        let mut proof = prove(&inst, &w).expect("honest");
        proof.v_abc[1] += ONE;
        assert_eq!(verify(&inst, &proof), Err(SpartanError::ClaimMismatch));
    }

    #[test]
    fn a_tampered_rounds_g_is_rejected() {
        let (inst, w) = honest_run();
        let mut proof = prove(&inst, &w).expect("honest");
        let mut samples = proof.rounds_g[1].samples().to_vec();
        samples[0] += ONE;
        proof.rounds_g[1] = RoundPoly::new(samples);
        // Rejected, and *where* it is rejected is not part of the contract: the altered message also
        // alters the challenge derived from it, so the break surfaces at the next round rather than
        // at the final comparison.
        assert!(verify(&inst, &proof).is_err());
    }

    #[test]
    fn a_tampered_commitment_is_rejected() {
        let (inst, w) = honest_run();
        let pp = encode(&inst);
        let mut proof = prove(&inst, &w).expect("honest");
        let mut other_z = inst.z(&w);
        other_z[0] += ONE;
        proof.commitment = hyrax::commit(&pp, &other_z);
        // The commitment is absorbed first, so swapping it moves every challenge while the messages
        // stay the ones built for the old ones. They stop chaining: the rejection comes from
        // sum-check #1's round check (the steps 5 and 7 block, `RoundCheckFailed`), not from the
        // evaluation proof of steps 12-14. Which round trips it is not part of the contract -- only
        // that the proof is refused.
        assert!(verify(&inst, &proof).is_err());
    }

    #[test]
    fn a_tampered_rounds_m_is_rejected() {
        let (inst, w) = honest_run();
        let mut proof = prove(&inst, &w).expect("honest");
        let mut samples = proof.rounds_m[1].samples().to_vec();
        samples[0] += ONE;
        proof.rounds_m[1] = RoundPoly::new(samples);
        // Same shape as `a_tampered_rounds_g_is_rejected`: the altered message moves the challenge
        // derived from it, so which round trips is not part of the contract.
        assert!(verify(&inst, &proof).is_err());
    }

    #[test]
    fn a_tampered_v_z_is_rejected() {
        let (inst, w) = honest_run();
        let mut proof = prove(&inst, &w).expect("honest");
        proof.v_z += ONE;
        // `v_z` is absorbed after the last challenge is drawn, so a wrong value moves nothing else:
        // the rejection is stable and comes from the evaluation proof of steps 12-14.
        assert_eq!(verify(&inst, &proof), Err(SpartanError::CommitmentMismatch));
    }

    #[test]
    fn a_tampered_evaluation_proof_is_rejected() {
        // `EvalProof` has no public constructor, so the tampering goes through the bytes: the first
        // round's scalar `l_a` is bumped by one, and the result still parses (it is canonical). The
        // dot-product argument then fails at its closing equation, which `eval_verify` reports as
        // `false`, i.e. `CommitmentMismatch` here.
        let (inst, w) = honest_run();
        let mut proof = prove(&inst, &w).expect("honest");
        let (_, cols) = hyrax::shape_of(inst.shape.num_vars);

        let mut bytes = proof.eval.to_bytes();
        let mut la = [0u8; 32];
        la.copy_from_slice(&bytes[64..96]);
        let la = F::from_bytes(la).expect("honest bytes are canonical") + ONE;
        bytes[64..96].copy_from_slice(&la.to_bytes());
        proof.eval = hyrax::EvalProof::from_bytes(&bytes, cols).expect("still canonical");

        assert_eq!(verify(&inst, &proof), Err(SpartanError::CommitmentMismatch));
    }

    #[test]
    fn a_tampered_public_block_proof_is_rejected() {
        // The second of the two evaluation proofs. `a_tampered_evaluation_proof_is_rejected` tampers the
        // one at `r_y`; here only the one at `r_pub` is tampered, so checks 1-14 pass and the rejection
        // has to come from step 15. Without this test the field could be dropped from `verify` and every
        // other test would still be green.
        let (inst, w) = honest_run();
        let mut proof = prove(&inst, &w).expect("honest");
        let (_, cols) = hyrax::shape_of(inst.shape.num_vars);

        let mut bytes = proof.public_eval.to_bytes();
        let mut la = [0u8; 32];
        la.copy_from_slice(&bytes[64..96]);
        let la = F::from_bytes(la).expect("honest bytes are canonical") + ONE;
        bytes[64..96].copy_from_slice(&la.to_bytes());
        proof.public_eval = hyrax::EvalProof::from_bytes(&bytes, cols).expect("still canonical");

        // Step 15 reports `ClaimMismatch`: what fails is the claim that the public part of the
        // committed vector takes the value the verifier computed, not the commitment itself.
        assert_eq!(verify(&inst, &proof), Err(SpartanError::ClaimMismatch));
    }

    #[test]
    fn the_public_block_point_selects_the_block() {
        // Three things, all about which entries an evaluation at `r` can see.
        let inst = two_mul_instance(42);
        let z = inst.z(&two_mul_witness());
        let s = inst.shape.s();
        let k = inst.shape.public_block_bits();

        // (1) `eq_at_index` agrees with the table `mle::eq_evals` builds, vertex by vertex: the same
        // weight for the same vertex under both readings of the bit order (coordinate 0 is the most
        // significant bit). Everything below compares `public_block_at` against `mle`-style
        // evaluations, so this is what makes those comparisons mean anything.
        let mut padded = public_block(&inst);
        padded.resize(inst.shape.num_vars, ZERO);
        let any = point(&[3, 5, 7]);
        let table = mle::eq_evals(&any);
        for (i, w) in table.iter().enumerate() {
            assert_eq!(eq_at_index(&any, i), *w, "vertex {i}");
        }

        // (2) So `public_block_at` equals `mle::eval` on `(io, 1, 0, ..., 0)`: both sum the block's
        // vertices and nothing else.
        let mut r = vec![ZERO; s - k];
        r.extend([F::from_u64(5)]);
        assert_eq!(public_block_at(&inst, &r), mle::eval(&padded, &r));

        // (3) At the point the check uses, the witness part contributes nothing: `Z~` and the padded
        // public vector evaluate the same. This is what makes the check answerable at all.
        assert_eq!(mle::eval(&z, &r), mle::eval(&padded, &r));

        // (4) Off that set of points it does contribute, so `Z~` and the block's extension differ:
        // the equality above is a property of the point, not of the vector.
        r[0] = F::from_u64(3);
        assert_ne!(mle::eval(&z, &r), mle::eval(&padded, &r));

        // (5) And a block that differs in one entry moves the check's number, except where the two
        // extensions cross.
        let mut wrong = padded.clone();
        wrong[0] += ONE;
        let mut r = vec![ZERO; s - k];
        r.extend([F::from_u64(5)]);
        assert_ne!(public_block_at(&inst, &r), mle::eval(&wrong, &r));
    }

    #[test]
    fn the_same_proof_under_a_different_io_is_rejected() {
        // The public-block check in `verify_on`: `Z` starts with `io` and the constant 1, and the
        // commitment covers all of `Z`, so the commitment alone ties the proof to no statement. A
        // verifier that did not compare the block would read a proof about some `io'` as a proof
        // about its own `io`.
        let (inst, w) = honest_run();
        let proof = prove(&inst, &w).expect("honest");

        let mut other_io = inst.io.clone();
        other_io[0] += ONE;
        let other = Instance::new(
            inst.shape,
            inst.a.clone(),
            inst.b.clone(),
            inst.c.clone(),
            other_io,
        );
        // A different `io` changes the absorbed statement, hence the challenges, hence the
        // sum-check; the public-block comparison is the last line of defence, not the first.
        assert!(verify(&other, &proof).is_err());
    }

    #[test]
    fn the_absorption_order_is_the_declared_one() {
        let (inst, w) = honest_run();
        let s = inst.shape.s();

        // The recorded steps as `(label, is_fold)`, so both walks can be compared with the list below.
        // The flag separates a message from the challenge drawn from it: one label serves both roles
        // (`SUMCHECK1` labels a round message and its challenge), so the label alone would let a
        // swapped pair compare equal.
        fn labelled(t: &Transcript) -> Vec<(&str, bool)> {
            t.recorded()
                .expect("record() was called")
                .iter()
                .map(|step| match step {
                    crate::transcript::Step::Message { label, .. } => (label.as_str(), false),
                    crate::transcript::Step::Fold { label, .. } => (label.as_str(), true),
                })
                .collect()
        }

        let mut t = Transcript::new(b"spartan_v1");
        t.record();
        absorb_statement(&mut t, &inst);
        let pp = encode(&inst);
        let proof = prove_on(&mut t, &pp, &inst, &w).expect("honest");
        let got = labelled(&t);

        // The verifier walks the same messages, so it must absorb exactly the same sequence; that is
        // what makes both sides arrive at the same challenges.
        let mut v = Transcript::new(b"spartan_v1");
        v.record();
        absorb_statement(&mut v, &inst);
        verify_on(&mut v, &pp, &inst, &proof).expect("honest");
        let got_v = labelled(&v);

        let mut want: Vec<(&str, bool)> = vec![
            (labels::SHAPE, false),
            (labels::IO, false),
            // The digest of the matrices: shape and `io` do not name a circuit (finding F7).
            (labels::MATRICES, false),
            (labels::COMMIT, false),
        ];
        want.extend(std::iter::repeat_n((labels::TAU, true), s));
        for _ in 0..s {
            want.push((labels::SUMCHECK1, false));
            want.push((labels::SUMCHECK1, true));
        }
        want.push((labels::V_ABC, false));
        want.push((labels::R_A, true));
        want.push((labels::R_B, true));
        want.push((labels::R_C, true));
        for _ in 0..s {
            want.push((labels::SUMCHECK2, false));
            want.push((labels::SUMCHECK2, true));
        }
        want.push((labels::V_Z, false));
        // The two evaluation proofs: `log2(cols)` rounds each, four absorbed messages and one
        // challenge per round, all under the commitment layer's own label. Between them sit the
        // `log m` coordinate draws of the public-block point.
        let rounds = hyrax::shape_of(inst.shape.num_vars).1.trailing_zeros() as usize;
        let evaluation = |want: &mut Vec<(&'static str, bool)>| {
            for _ in 0..rounds {
                for _ in 0..4 {
                    want.push((hyrax::LABEL, false));
                }
                want.push((hyrax::LABEL, true));
            }
        };
        evaluation(&mut want);
        let k = inst.shape.public_block_bits();
        want.extend(std::iter::repeat_n((labels::PUBLIC_BLOCK, true), k));
        evaluation(&mut want);

        assert_eq!(
            got, want,
            "the prover's absorption order drifted from the note"
        );
        assert_eq!(
            got_v, want,
            "the verifier's absorption order drifted from the note"
        );
    }

    #[test]
    fn the_merged_claim_matches_a_wrong_triple_only_by_accident() {
        // Step 9 with Lemma 5.1: a correct triple reproduces the true sum; a triple with one entry
        // off does not, unless `r_A d_A + r_B d_B + r_C d_C = 0` for the three discrepancies `d` --
        // probability `1/|F|` over a random `r_abc`. The scalars here are fixed at (6, 13, 2).
        let inst = two_mul_instance(42);
        let z = inst.z(&two_mul_witness());
        let rx = point(&[11, 2, 9]);
        let r_abc = [F::from_u64(6), F::from_u64(13), F::from_u64(2)];

        let (az, bz, cz) = inst.mac_vecs(&z);
        let good = [
            mle::eval(&az, &rx),
            mle::eval(&bz, &rx),
            mle::eval(&cz, &rx),
        ];
        let bad = [good[0], good[1], good[2] + ONE];

        // Each weight reaches its own term: a unit vector leaves exactly one claimed value standing, so
        // a coefficient that is dropped, swapped or applied twice fails here rather than as an
        // unexplained mismatch further on.
        assert_eq!(merged_claim([ONE, ZERO, ZERO], good), good[0]);
        assert_eq!(merged_claim([ZERO, ONE, ZERO], good), good[1]);
        assert_eq!(merged_claim([ZERO, ZERO, ONE], good), good[2]);

        let truth = m_summand(&inst, &z, &rx, r_abc).round_sum(ZERO)
            + m_summand(&inst, &z, &rx, r_abc).round_sum(ONE);
        assert_eq!(merged_claim(r_abc, good), truth);
        assert_ne!(merged_claim(r_abc, bad), truth);
    }
}
