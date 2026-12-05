//! The `Proof` struct and the byte format that carries it: what a proof contains, and the rules for
//! reading one back.
//!
//! Both ends run in one process in this crate -- `prove` returns a `Proof` and `verify` borrows it --
//! so no code path here needs the bytes to work. They exist for two reasons. Proof length is a layer-4
//! acceptance criterion, so the size must be a property of the encoding rather than of a struct's
//! in-memory layout; and the paper's setting, which a deployment of this crate would share, is a
//! prover and a verifier that exchange nothing but bytes.
//!
//! What is here and nothing else: the commitment, both sum-check message lists, the three claimed
//! evaluations, `Z~(r_y)` with the proof that settles it, and the second evaluation that pins the
//! public block. Everything the verifier can recompute -- the challenges, the values of `A`, `B`,
//! `C` at `(r_x, r_y)` -- is absent, because sending it would only give a dishonest prover a second
//! place to disagree with itself.
//!
//! The encoding is written by hand, in `to_bytes` and `from_bytes`, rather than derived with a
//! `#[derive(Serialize)]` on the struct. The parse path has to reject specific byte patterns -- a
//! round polynomial carrying more samples than the degree bound allows, a commitment whose length
//! disagrees with the layout -- and a byte-by-byte reader makes each rule readable, testable and
//! impossible to skip by accident. A derived encoding would put the same rules behind a macro, where
//! they could only be exercised through the whole struct.
//!
//! Layout, all integers little-endian, field elements 32 bytes in `F::to_bytes` form, points 32
//! bytes in ristretto255 canonical form:
//!
//! ```text
//! u32   s                   number of rounds in each sum-check
//! rows x 32                 the commitment, one point per row
//! s x { u32 n, n x 32 }     sum-check #1 messages: n must be G_DEGREE + 1
//! 3 x 32                    v_A, v_B, v_C
//! s x { u32 n, n x 32 }     sum-check #2 messages: n must be M_DEGREE + 1
//! 32                        v_Z
//! log2(cols) x 128          the evaluation proof that settles v_Z
//! log2(cols) x 128          the evaluation proof for the public block
//! ```
//!
//! Neither evaluation proof carries a length prefix: `rows`, `cols` and the round count are all
//! functions of `s`, which the header already holds. Storing them again would only create a way for
//! the two to disagree.
//!
//! `s` is carried rather than derived so that parsing needs no instance. The verifier then compares
//! it against `log m` and rejects a mismatch with `RoundCountMismatch`, which is a different failure
//! from "the bytes do not parse" and has to stay distinguishable.
//!
//! Paper: §5.1 (printed pp. 20-21); the proof object is described in prose in §5.2 (printed p. 22).

use crate::errors::SpartanError;
use crate::field::F;
use crate::pcs::hyrax;
use crate::protocol::{G_DEGREE, M_DEGREE};
use crate::sumcheck::RoundPoly;

pub const PAPER_REF: &str = "§5.1 (printed pp. 20-21); §5.2 (printed p. 22)";

/// Bytes per field element and per group element. Both are 32 here for different reasons: a field
/// element is the canonical little-endian encoding of a 252-bit integer, a commitment is a
/// compressed ristretto255 point.
const SCALAR_BYTES: usize = 32;
const POINT_BYTES: usize = 32;

/// Bytes per round of the evaluation protocol: two group elements and two field elements, with no
/// length prefix of its own.
const BYTES_PER_HALVING: usize = 2 * POINT_BYTES + 2 * SCALAR_BYTES;

/// A proof of a satisfiable R1CS instance.
///
/// Every member is public: tests need to build a proof with one component altered, and exposing them
/// costs nothing because `verify` trusts none of them. Each member enters an equation that `verify`
/// evaluates, so a forged component makes one of those equations fail instead of being believed. What
/// this type itself guarantees is well-formedness -- canonical field elements, decodable points,
/// message lengths the degree bound allows -- and `from_bytes` is what establishes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proof {
    /// Step 1: the commitment to `Z`, published before any challenge.
    ///
    /// It covers the whole `Z = (io, 1, w)`, not only the witness as in the paper's step 1; the
    /// module docs of `protocol` say what that buys and what it costs. One point per row of the
    /// Hyrax layout, so `2^(s/2)` of them.
    pub commitment: hyrax::Commitment,
    /// Step 5: sum-check #1's messages, one per variable of the cube.
    pub rounds_g: Vec<RoundPoly>,
    /// Step 6: the claimed evaluations `(Az)~(r_x)`, `(Bz)~(r_x)`, `(Cz)~(r_x)`.
    pub v_abc: [F; 3],
    /// Step 11: sum-check #2's messages, one per variable.
    pub rounds_m: Vec<RoundPoly>,
    /// Step 12: `Z~(r_y)`, the claimed evaluation the first proof below settles.
    pub v_z: F,
    /// Steps 12-14: the dot-product argument showing the committed vector takes `v_z` at `r_y`.
    pub eval: hyrax::EvalProof,
    /// The evaluation proof for the public block: the same argument, run at a point the transcript
    /// picks, against the value the verifier computes from `(io, 1)` alone.
    ///
    /// It stands in for the paper's step 15, where the verifier rebuilds `Z~(r_y)` from its own half
    /// of `Z`. The qualifier says which part of `Z` the proof is about; the noun says it is a proof.
    pub public_eval: hyrax::EvalProof,
}

impl Proof {
    /// The byte length `to_bytes` produces, without building it.
    ///
    /// `fixed` is the part whose size does not grow with the round count: the header, `v_A v_B v_C`
    /// and `v_Z`. The other two terms are the round messages and the evaluation proofs.
    ///
    /// The round term counts the samples each message actually carries, because `to_bytes` writes
    /// exactly those. The counts the protocol demands -- `G_DEGREE + 1` and `M_DEGREE + 1` -- are
    /// enforced by `from_bytes` when a proof is read and by `verify` when it is checked; policing
    /// them is not this function's job.
    ///
    /// The commitment and the two proofs are counted through their own `len()`, not derived from
    /// `s`: a proof assembled in memory can hold a commitment of any size, and predicting bytes that
    /// `to_bytes` then does not write would be worse than reporting what is there.
    pub fn byte_len(&self) -> usize {
        let fixed = 4 + 3 * SCALAR_BYTES + SCALAR_BYTES;
        // Bytes for the two message lists: a length prefix per round plus one field element per sample.
        let message_bytes: usize = self
            .rounds_g
            .iter()
            .chain(self.rounds_m.iter())
            .map(|r| 4 + r.samples().len() * SCALAR_BYTES)
            .sum();
        fixed
            + message_bytes
            + self.commitment.len() * POINT_BYTES
            + (self.eval.len() + self.public_eval.len()) * BYTES_PER_HALVING
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.byte_len());
        out.extend((self.rounds_g.len() as u32).to_le_bytes());
        out.extend(self.commitment.to_bytes());
        write_rounds(&mut out, &self.rounds_g);
        for v in self.v_abc {
            out.extend(v.to_bytes());
        }
        write_rounds(&mut out, &self.rounds_m);
        out.extend(self.v_z.to_bytes());
        out.extend(self.eval.to_bytes());
        out.extend(self.public_eval.to_bytes());
        out
    }

    /// Parses a proof, rejecting anything that does not follow the layout above.
    ///
    /// The checks are ordered from cheapest to finest: a truncated buffer costs one length
    /// comparison, a non-canonical element one comparison per element, a wrong sample count one
    /// integer compare. Trailing bytes come last, since only then is the expected length known.
    pub fn from_bytes(bytes: &[u8]) -> Result<Proof, SpartanError> {
        let mut cur = Reader::new(bytes);

        // `m` is the length of the committed vector, `2^s`. `checked_shl` fails once `s` reaches the
        // width of `usize` (64 on the usual target), and the message names `s` because that is the
        // number a forged header got wrong.
        let s = cur.u32()? as usize;
        let m = 1usize.checked_shl(s as u32).ok_or(SpartanError::malformed(
            "round count too large: 2^s does not fit this platform's usize",
        ))?;
        let (rows, cols) = hyrax::shape_of(m);

        // `cur.take` compares against the bytes actually present before anything is allocated, so a
        // header claiming more rows than the buffer holds costs one comparison, not a reservation. All
        // three slices below are taken before they are parsed, for that reason.
        let commitment_bytes = cur.take(rows * POINT_BYTES)?;
        let commitment = hyrax::Commitment::from_bytes(commitment_bytes).ok_or(
            SpartanError::malformed("commitment is not a set of canonical points"),
        )?;

        let rounds_g = read_rounds(&mut cur, s, G_DEGREE)?;

        let mut v_abc = [F::from_u64(0); 3];
        for slot in v_abc.iter_mut() {
            *slot = cur.f()?;
        }

        let rounds_m = read_rounds(&mut cur, s, M_DEGREE)?;
        let v_z = cur.f()?;

        // Both evaluation proofs are sized by `cols.trailing_zeros()`, which is `s - s/2`: the
        // number of halving rounds the layout implies.
        let eval_len = cols.trailing_zeros() as usize * BYTES_PER_HALVING;
        let eval_bytes = cur.take(eval_len)?;
        let eval = hyrax::EvalProof::from_bytes(eval_bytes, cols).ok_or(
            SpartanError::malformed("the evaluation proof does not parse"),
        )?;
        let public_bytes = cur.take(eval_len)?;
        let public_eval = hyrax::EvalProof::from_bytes(public_bytes, cols).ok_or(
            SpartanError::malformed("the public-block proof does not parse"),
        )?;

        if cur.remaining() != 0 {
            return Err(SpartanError::malformed("trailing bytes after the proof"));
        }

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
}

fn write_rounds(out: &mut Vec<u8>, rounds: &[RoundPoly]) {
    for r in rounds {
        out.extend((r.samples().len() as u32).to_le_bytes());
        for sample in r.samples() {
            out.extend(sample.to_bytes());
        }
    }
}

/// Reads `count` round polynomials, each of which must carry exactly `degree` samples.
///
/// A message carries `g(0), g(2), ..., g(degree)`: `g(1)` is not sent, because the claim the round
/// starts from determines it (`g(0) + g(1) = e`), so `degree` values are exactly the information the
/// verifier needs. The two failures are kept apart because they say different things about the
/// prover: too many samples is a claim of a degree the protocol refuses, while too few cannot
/// determine a polynomial of that degree at all.
fn read_rounds(
    cur: &mut Reader<'_>,
    count: usize,
    degree: usize,
) -> Result<Vec<RoundPoly>, SpartanError> {
    let expected = degree;
    // Reject a round count the buffer cannot hold *before* allocating room for it. `count` arrives
    // from the wire, so `Vec::with_capacity(count)` on a claimed billion rounds would reserve
    // gigabytes for a proof that carries a few kilobytes. The multiply is checked because this guard
    // is the only thing standing between the two: on a 32-bit `usize`, `count * per_round` wraps and
    // the comparison below passes.
    let need = count
        .checked_mul(4 + expected * SCALAR_BYTES)
        .ok_or(SpartanError::malformed(
            "round count too large for this platform",
        ))?;
    if cur.remaining() < need {
        return Err(SpartanError::malformed("proof is truncated"));
    }
    let mut rounds = Vec::with_capacity(count);
    for round in 0..count {
        let n = cur.u32()? as usize;
        if n > expected {
            return Err(SpartanError::RoundPolyDegreeExceeded {
                round,
                max_degree: degree,
            });
        }
        if n < expected {
            return Err(SpartanError::RoundPolyMalformed {
                round,
                expected,
                got: n,
            });
        }
        let mut samples = Vec::with_capacity(n);
        for _ in 0..n {
            samples.push(cur.f()?);
        }
        rounds.push(RoundPoly::new(samples));
    }
    Ok(rounds)
}

/// A bounds-checked cursor. Every read either returns a value or a `ProofMalformed`.
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Reader<'a> {
        Reader { bytes, at: 0 }
    }

    fn remaining(&self) -> usize {
        self.bytes.len() - self.at
    }

    /// Takes the next `n` bytes, or reports a truncated proof.
    ///
    /// Returns a slice of the input, borrowed for `'a` and not for the cursor, so a caller could keep
    /// it and keep reading. None does today: `u32` decodes the slice at once and `f` copies 32 bytes
    /// out of it. That is also why the elided `&[u8]` would compile -- the lifetime is written out to
    /// say which borrow is meant, not because the compiler needs it.
    fn take(&mut self, n: usize) -> Result<&'a [u8], SpartanError> {
        if self.remaining() < n {
            return Err(SpartanError::malformed("proof is truncated"));
        }
        let out = &self.bytes[self.at..self.at + n];
        self.at += n;
        Ok(out)
    }

    fn u32(&mut self) -> Result<u32, SpartanError> {
        let raw = self.take(4)?;
        Ok(u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]))
    }

    fn f(&mut self) -> Result<F, SpartanError> {
        let raw = self.take(SCALAR_BYTES)?;
        let mut arr = [0u8; SCALAR_BYTES];
        arr.copy_from_slice(raw);
        F::from_bytes(arr).ok_or(SpartanError::malformed("field element is not canonical"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::ONE;

    /// A minimal proof with `s = 2`, enough to exercise the layout without a real protocol run.
    ///
    /// `s = 2` means `m = 4`, so the layout is `2 x 2`: a commitment of two points and one halving
    /// round in each evaluation proof.
    fn minimal_proof() -> Proof {
        // Named after the lists they fill, not `g`/`m`: `m` is the instance size everywhere else in
        // this crate, and `g`/`m` here would read as those.
        // `degree` samples per message: the points are `0, 2, ..., degree`, with `1` left out.
        let round_g = || RoundPoly::new((0..G_DEGREE).map(|i| F::from_u64(i as u64)).collect());
        let round_m = || RoundPoly::new((0..M_DEGREE).map(|i| F::from_u64(i as u64)).collect());
        let (rows, cols) = hyrax::shape_of(1 << 2);
        Proof {
            commitment: hyrax::Commitment::from_bytes(&vec![0u8; rows * POINT_BYTES])
                .expect("the identity is canonical"),
            rounds_g: vec![round_g(), round_g()],
            v_abc: [ONE, F::from_u64(2), F::from_u64(3)],
            rounds_m: vec![round_m(), round_m()],
            v_z: F::from_u64(4),
            eval: zero_eval(cols),
            public_eval: zero_eval(cols),
        }
    }

    /// An evaluation proof whose every element is zero, for a layout with `cols` columns.
    ///
    /// Zero bytes are canonical for both element types -- the identity point and the zero scalar --
    /// so this parses. `EvalProof` has no public constructor, and an honest one needs a prover.
    fn zero_eval(cols: usize) -> hyrax::EvalProof {
        let bytes = vec![0u8; cols.trailing_zeros() as usize * BYTES_PER_HALVING];
        hyrax::EvalProof::from_bytes(&bytes, cols).expect("zeros are canonical")
    }

    /// A byte string for a proof with `s` rounds, assembled here segment by segment (`s`, the
    /// commitment, `rounds_g`, `v_abc`, `rounds_m`, `v_z`, the two evaluation proofs) instead of by
    /// `to_bytes`.
    ///
    /// Deliberately *not* built with `to_bytes`: a test whose input came from the encoder only shows
    /// the pair agrees on its own image, which is the circular half of the round trip.
    fn hand_built_bytes(s: u32) -> Vec<u8> {
        let (rows, cols) = hyrax::shape_of(1usize << s);
        let points = crate::group::generators(9, 2);

        let mut bytes = Vec::new();
        bytes.extend(s.to_le_bytes());
        for i in 0..rows {
            bytes.extend(points[i % 2].to_bytes());
        }

        for round in 0..s {
            bytes.extend((G_DEGREE as u32).to_le_bytes());
            for j in 0..G_DEGREE {
                bytes.extend(F::from_u64(100 * round as u64 + j as u64).to_bytes());
            }
        }
        for k in 0..3 {
            bytes.extend(F::from_u64(7 + k).to_bytes());
        }
        for round in 0..s {
            bytes.extend((M_DEGREE as u32).to_le_bytes());
            for j in 0..M_DEGREE {
                bytes.extend(F::from_u64(200 * round as u64 + j as u64).to_bytes());
            }
        }
        bytes.extend(F::from_u64(11).to_bytes());
        for proof in 0..2u32 {
            for round in 0..cols.trailing_zeros() {
                bytes.extend(points[0].to_bytes());
                bytes.extend(points[1].to_bytes());
                bytes.extend(F::from_u64(300 + 10 * proof as u64 + round as u64).to_bytes());
                bytes.extend(F::from_u64(400 + 10 * proof as u64 + round as u64).to_bytes());
            }
        }
        bytes
    }

    #[test]
    fn roundtrips() {
        let proof = minimal_proof();
        let bytes = proof.to_bytes();
        assert_eq!(bytes.len(), proof.byte_len());
        assert_eq!(Proof::from_bytes(&bytes), Ok(proof));
    }

    #[test]
    fn byte_len_predicts_to_bytes_for_any_sample_count() {
        // `byte_len` counts each message's actual samples, not the protocol's `ell + 1`. Add one
        // sample here and both sides must grow by 32 bytes: the counter predicts `to_bytes`, and
        // `to_bytes` writes whatever samples the message holds.
        let mut proof = minimal_proof();
        proof.rounds_g[0] = RoundPoly::new(vec![ONE; G_DEGREE + 2]);
        assert_eq!(proof.byte_len(), proof.to_bytes().len());
    }

    #[test]
    fn to_bytes_reproduces_the_bytes_it_parsed() {
        // `roundtrips` shows `Proof -> bytes -> Proof`. This is the direction that matters for the
        // transcript: `bytes -> Proof -> bytes` must be the identity for *any* byte string the
        // parser accepts, not only for bytes the encoder produced. If the two disagreed anywhere --
        // say the encoder normalised a representation on the way out -- the prover would hash one
        // byte string and the verifier another while every value still compared equal.
        for s in [1u32, 2, 3] {
            let bytes = hand_built_bytes(s);
            let parsed = Proof::from_bytes(&bytes).expect("hand-built bytes must parse");
            assert_eq!(parsed.to_bytes(), bytes, "s = {s}");
        }
    }

    #[test]
    fn rejects_truncated_input() {
        let bytes = minimal_proof().to_bytes();
        for cut in [0, 1, 4, 33, bytes.len() - 1] {
            assert!(
                matches!(
                    Proof::from_bytes(&bytes[..cut]),
                    Err(SpartanError::ProofMalformed { .. })
                ),
                "a proof cut to {cut} bytes must fail as malformed"
            );
        }
    }

    #[test]
    fn a_header_claiming_more_rounds_than_the_bytes_hold_is_rejected() {
        // Without the guard in `read_rounds`, a header like this would reserve room for a billion
        // rounds and die on memory instead of returning a parse error -- a remote denial of service
        // dressed up as a malformed proof.
        let mut bytes = minimal_proof().to_bytes();
        bytes[..4].copy_from_slice(&1_000_000_000u32.to_le_bytes());
        assert!(matches!(
            Proof::from_bytes(&bytes),
            Err(SpartanError::ProofMalformed { .. })
        ));
    }

    #[test]
    fn a_header_whose_layout_does_not_fit_is_rejected() {
        // `s = 64` asks for `m = 2^64`, which no `usize` holds; the shift is the first thing that
        // reads the header, so four bytes are enough input to reach it. `s = 59` still fits `m`, but
        // its commitment alone would be `2^29 * 32` bytes, so the length check refuses it before any
        // allocation happens.
        for s in [59u32, 64] {
            let bytes = s.to_le_bytes().to_vec();
            assert!(
                matches!(
                    Proof::from_bytes(&bytes),
                    Err(SpartanError::ProofMalformed { .. })
                ),
                "a header claiming s = {s} must fail as malformed"
            );
        }
    }

    #[test]
    fn rejects_trailing_bytes() {
        let mut bytes = minimal_proof().to_bytes();
        bytes.push(0);
        // The variant, not just "some error": trailing bytes can only be noticed at the end, so
        // this is the one place that reason comes from, and a looser `is_err` would also accept a
        // degree or round-count rejection that this input must not produce.
        assert!(matches!(
            Proof::from_bytes(&bytes),
            Err(SpartanError::ProofMalformed { .. })
        ));
    }

    #[test]
    fn rejects_oversized_round_polynomial() {
        let mut bytes = minimal_proof().to_bytes();
        // The first round's sample count sits right after the header and the commitment.
        let at = 4 + 2 * POINT_BYTES;
        bytes[at..at + 4].copy_from_slice(&((G_DEGREE + 2) as u32).to_le_bytes());
        assert_eq!(
            Proof::from_bytes(&bytes),
            Err(SpartanError::RoundPolyDegreeExceeded {
                round: 0,
                max_degree: G_DEGREE
            })
        );
    }

    #[test]
    fn rejects_undersized_round_polynomial() {
        let mut bytes = minimal_proof().to_bytes();
        let at = 4 + 2 * POINT_BYTES;
        bytes[at..at + 4].copy_from_slice(&((G_DEGREE - 1) as u32).to_le_bytes());
        assert_eq!(
            Proof::from_bytes(&bytes),
            Err(SpartanError::RoundPolyMalformed {
                round: 0,
                expected: G_DEGREE,
                got: G_DEGREE - 1
            })
        );
    }

    #[test]
    fn rejects_noncanonical_field_element() {
        let mut bytes = minimal_proof().to_bytes();
        // v_A starts after: header, the two-point commitment, and the two #1 rounds.
        let v_a = 4 + 2 * POINT_BYTES + 2 * (4 + (G_DEGREE + 1) * SCALAR_BYTES);
        // Thirty-two 0xff bytes encode 2^256 - 1, about sixteen times the field order, so this is
        // non-canonical by construction and not by luck: it fails the `value < ell` test outright.
        // A random fill would be canonical one time in sixteen, and the test would then pass for
        // reasons of its own; 0x00 would be the zero element and parse fine.
        for b in &mut bytes[v_a..v_a + SCALAR_BYTES] {
            *b = 0xff;
        }
        assert!(matches!(
            Proof::from_bytes(&bytes),
            Err(SpartanError::ProofMalformed { .. })
        ));
    }
}
