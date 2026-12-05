//! The Fiat-Shamir transcript: it turns the interactive protocol into a non-interactive proof by
//! deriving every "random" challenge from a hash of everything seen so far, instead of asking a
//! live verifier.
//!
//! The rule that makes it sound: a challenge may only be drawn after the message it protects has
//! been absorbed. Absorbing too little lets an attacker move a proof to another position;
//! absorbing too late lets the prover pick its message after seeing the challenge. So all of the
//! following go in, in a fixed order
//!   1. the R1CS shape (num_vars, num_io, num_nonzeros) and the public input `io`;
//!   2. every commitment, in the order issued;
//!   3. every sample of each round polynomial, in round order -- the messages are sent in
//!      point-value form (`ell + 1` evaluations, paper Figure 3 line 10), so those are what gets
//!      absorbed; coefficients would carry the same information but are not what crosses the wire.
//!
//! Each challenge also carries its own label ("r_x", "r_A", "sumcheck#1:round"), otherwise one
//! stretch of transcript can be replayed where a different challenge was expected.
//!
//! Challenges are 64 bytes of hash output reduced modulo the field order (`field::from_wide`),
//! never 32: the reduction of 32 bytes is not uniform enough (see that function's doc).
//!
//! What this module does *not* decide: which values the protocol absorbs and when. That order is
//! protocol knowledge and lives in `protocol`; here it is only the primitive plus its rules.
//!
//! Auditing. A sponge cannot be read back -- `update` mixes bytes into 200 bytes of internal state
//! irreversibly -- so "what went in" is not recoverable from the hash. `record()` keeps a parallel
//! list instead and `recorded()` returns it. Two uses: check the list against what the protocol is
//! supposed to absorb, and diff a prover's list against a verifier's when a proof fails -- equal
//! lists, or the two are deriving different challenges. The list never enters the hash, so the flag
//! is not part of the protocol.
//!
//! Paper: §5.2 closing paragraph (printed p. 22), §8 (printed pp. 31-32).

use sha3::{Digest, Sha3_512};

use crate::field::F;
use crate::group::Point;

pub const PAPER_REF: &str = "§5.2 (printed p. 22); §8 (printed pp. 31-32)";

/// Domain tag of this protocol's transcript. Two protocols sharing a hash must not share a
/// transcript, or a proof for one can be replayed as a proof for the other.
const DOMAIN: &[u8] = b"spartan_v1/transcript/v1";

/// Separators for the three kinds of input: an absorbed message, a challenge request, and the
/// fold-back of a derived challenge. Three distinct bytes, so no caller-chosen label can make its
/// message look like one of the internal actions.
const ABSORB: u8 = 0x01;
const CHALLENGE: u8 = 0x02;
const FOLD: u8 = 0x03;

/// One entry of the absorption order, as kept by `record()`.
///
/// `Message` mirrors an `absorb` call. `Fold` carries the 64 bytes that were written back, so
/// `F::from_wide(bytes)` is the challenge the caller received.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    Message { label: String, data: Vec<u8> },
    Fold { label: String, bytes: [u8; 64] },
}

/// A running hash of everything the prover has committed to so far.
///
/// Every input is length-prefixed, so concatenation cannot be reinterpreted: absorbing ("ab", "c")
/// must differ from absorbing ("a", "bc"). Skipping that is the classic way a Fiat-Shamir
/// transcript becomes malleable even though the hash itself is fine.
pub struct Transcript {
    state: Sha3_512,
    steps: Option<Vec<Step>>,
}

impl Transcript {
    /// Starts a transcript for one protocol run. `domain` should name the statement type, e.g. the
    /// R1CS shape, so two different computations never share challenges.
    pub fn new(domain: &[u8]) -> Transcript {
        let mut state = Sha3_512::new();
        state.update((DOMAIN.len() as u64).to_le_bytes());
        state.update(DOMAIN);
        state.update((domain.len() as u64).to_le_bytes());
        state.update(domain);
        Transcript { state, steps: None }
    }

    /// Starts keeping the absorption order. Off by default, harmless to call twice, and outside
    /// the hash -- recording cannot move a challenge.
    pub fn record(&mut self) {
        self.steps.get_or_insert_with(Vec::new);
    }

    /// The absorption order, or `None` if `record()` was never called.
    pub fn recorded(&self) -> Option<&[Step]> {
        self.steps.as_deref()
    }

    /// Absorbs a labelled message. Labels must be unique per role; the caller chooses them.
    pub fn absorb(&mut self, label: &str, bytes: &[u8]) {
        self.state.update([ABSORB]);
        self.state.update((label.len() as u64).to_le_bytes());
        self.state.update(label.as_bytes());
        self.state.update((bytes.len() as u64).to_le_bytes());
        self.state.update(bytes);
        if let Some(steps) = &mut self.steps {
            steps.push(Step::Message {
                label: label.to_string(),
                data: bytes.to_vec(),
            });
        }
    }

    pub fn absorb_field(&mut self, label: &str, x: F) {
        self.absorb(label, &x.to_bytes());
    }

    pub fn absorb_point(&mut self, label: &str, p: Point) {
        self.absorb(label, &p.to_bytes());
    }

    /// Derives a challenge, and folds it back into the state so the next call differs even with the
    /// same label -- otherwise two rounds asking for "r" would receive the same scalar.
    pub fn challenge(&mut self, label: &str) -> F {
        let mut hasher = self.state.clone();
        hasher.update([CHALLENGE]);
        hasher.update((label.len() as u64).to_le_bytes());
        hasher.update(label.as_bytes());
        let wide: [u8; 64] = hasher.finalize().into();

        // `FOLD`, not `absorb`: the fold is internal, and going through `absorb` would let a
        // caller's message labelled "challenge" write the same bytes as this fold.
        self.state.update([FOLD]);
        self.state.update(wide);
        if let Some(steps) = &mut self.steps {
            steps.push(Step::Fold {
                label: label.to_string(),
                bytes: wide,
            });
        }
        F::from_wide(wide)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::ONE;

    fn fresh() -> Transcript {
        Transcript::new(b"tests")
    }

    #[test]
    fn the_same_messages_give_the_same_challenge() {
        let mut a = fresh();
        let mut b = fresh();
        a.absorb("m", b"hello");
        b.absorb("m", b"hello");
        assert_eq!(a.challenge("r"), b.challenge("r"));
    }

    #[test]
    fn a_different_message_changes_the_challenge() {
        let mut a = fresh();
        let mut b = fresh();
        a.absorb("m", b"hello");
        b.absorb("m", b"hellp");
        assert_ne!(a.challenge("r"), b.challenge("r"));
    }

    #[test]
    fn a_different_label_changes_the_challenge() {
        assert_ne!(fresh().challenge("r"), fresh().challenge("s"));
    }

    #[test]
    fn order_matters() {
        let mut a = fresh();
        a.absorb("x", b"1");
        a.absorb("y", b"2");
        let mut b = fresh();
        b.absorb("y", b"2");
        b.absorb("x", b"1");
        assert_ne!(a.challenge("r"), b.challenge("r"));
    }

    #[test]
    fn lengths_are_part_of_the_input() {
        // Without length prefixes, ("ab", "c") and ("a", "bc") would hash the same bytes.
        let mut a = fresh();
        a.absorb("p", b"ab");
        a.absorb("q", b"c");

        let mut b = fresh();
        b.absorb("p", b"a");
        b.absorb("q", b"bc");
        assert_ne!(a.challenge("r"), b.challenge("r"));
    }

    #[test]
    fn data_cannot_impersonate_the_next_message() {
        // An absorb writes: separator, u64 label length, label, u64 data length, data. Without
        // that last length, data could spell out the next absorb's header. The 10-byte payload
        // below is exactly one separator, one label length of 1 (little endian), and "b" -- i.e.
        // the header of `absorb("b", b"")`.
        let header_of_b = [ABSORB, 1, 0, 0, 0, 0, 0, 0, 0, b'b'];

        let mut one_message = fresh();
        one_message.absorb("a", &header_of_b);

        let mut two_messages = fresh();
        two_messages.absorb("a", b"");
        two_messages.absorb("b", b"");
        assert_ne!(one_message.challenge("r"), two_messages.challenge("r"));
    }

    #[test]
    fn two_challenges_with_the_same_label_differ() {
        let mut t = fresh();
        assert_ne!(t.challenge("r"), t.challenge("r"));
    }

    #[test]
    fn naming_a_message_challenge_does_not_make_it_one() {
        // A message may carry any label, including "challenge". It still enters through ABSORB,
        // so it cannot stand in for a folded challenge.
        let mut plain = fresh();
        let _ = plain.challenge("r");
        let after_plain = plain.challenge("t");

        let mut crowded = fresh();
        let c = crowded.challenge("r");
        crowded.absorb("challenge", &c.to_bytes());

        assert_ne!(after_plain, crowded.challenge("t"));
    }

    #[test]
    fn domains_are_separated() {
        let mut a = Transcript::new(b"one");
        let mut b = Transcript::new(b"two");
        a.absorb("m", b"same");
        b.absorb("m", b"same");
        assert_ne!(a.challenge("r"), b.challenge("r"));
    }

    #[test]
    fn a_challenge_is_a_canonical_field_element() {
        let x = fresh().challenge("r");
        assert_eq!(F::from_bytes(x.to_bytes()), Some(x));
        assert_ne!(x, ONE);
    }

    #[test]
    fn recording_is_off_by_default() {
        let t = fresh();
        assert!(t.recorded().is_none());
    }

    #[test]
    fn recording_does_not_change_the_challenges() {
        // The record is a side channel, not an input: turning it on must not move a single
        // challenge. Otherwise a proof made with recording on would fail against a verifier with
        // it off, and the flag would silently become part of the protocol.
        let mut quiet = fresh();
        let mut loud = fresh();
        loud.record();
        for t in [&mut quiet, &mut loud] {
            t.absorb("io", b"the statement");
            t.absorb_field("v", ONE);
        }
        assert_eq!(quiet.challenge("r_x"), loud.challenge("r_x"));
        assert_eq!(quiet.challenge("r_A"), loud.challenge("r_A"));
    }

    #[test]
    fn recording_lists_the_absorption_order() {
        let mut t = fresh();
        t.record();
        t.absorb("io", b"the statement");
        t.absorb_field("v", ONE);
        let c = t.challenge("r_x");

        let steps = t.recorded().expect("record() was called before recorded()");
        assert_eq!(steps.len(), 3);

        match &steps[0] {
            Step::Message { label, data } => {
                assert_eq!(label, "io");
                assert_eq!(data, b"the statement");
            }
            other => panic!("expected the io message first, got {other:?}"),
        }

        // `absorb_field` goes through `absorb`, so it shows up as a message of 32 bytes.
        match &steps[1] {
            Step::Message { label, data } => {
                assert_eq!(label, "v");
                assert_eq!(data.len(), 32);
            }
            other => panic!("expected the field message second, got {other:?}"),
        }

        // The folded bytes must reduce to the challenge the caller was handed, otherwise the record
        // would be describing something other than what entered the state.
        match &steps[2] {
            Step::Fold { label, bytes } => {
                assert_eq!(label, "r_x");
                assert_eq!(F::from_wide(*bytes), c);
            }
            other => panic!("expected the fold last, got {other:?}"),
        }
    }
}
