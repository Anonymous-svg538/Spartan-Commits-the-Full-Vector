//! The ways a proof is rejected.
//!
//! They are separate variants on purpose. Collapsing them into one "invalid proof" error loses
//! the ability to tell a malformed proof from a dishonest one, and Theorem A.1 (printed p. 40)
//! makes that distinction part of the contract: a verifier that fails for the wrong reason is
//! as broken as one that accepts.
//!
//! The variant that must never be dropped is `RoundPolyDegreeExceeded`. Without the degree
//! check a prover may send a round polynomial of degree above the bound; the verifier would
//! then interpolate from too few points and could no longer tie the remaining rounds to the
//! original claim. `RoundPolyMalformed` is its counterpart for a message that carries fewer
//! points than the bound requires, and neither may be folded into a single "bad message": a
//! structurally wrong message and a dishonest one call for different replies.
//!
//! There is no variant for a round whose messages contradict the claim: a message carries
//! `g(0), g(2), ..., g(ell)` and the verifier *derives* `g(1) = e - g(0)`, so the per-round check
//! is satisfied by construction. Dishonesty shows up at the final value instead, which the protocol
//! compares against the committed vector's evaluation (`ClaimMismatch`), exactly as the reference
//! implementation does.

/// Error type of the proof system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpartanError {
    /// The claimed evaluation disagrees with the locally computed one.
    ClaimMismatch,
    /// A round polynomial exceeds the degree bound fixed by the protocol.
    RoundPolyDegreeExceeded { round: usize, max_degree: usize },
    /// A round polynomial carries fewer points than the degree bound requires, so the message
    /// cannot say which polynomial of that degree is meant.
    RoundPolyMalformed {
        round: usize,
        expected: usize,
        got: usize,
    },
    /// The number of round messages disagrees with the number of challenges.
    RoundCountMismatch { rounds: usize, challenges: usize },
    /// A commitment does not match the claimed vector (binding failure).
    CommitmentMismatch,
    /// The prover was handed a witness that does not satisfy the instance, so there is nothing to
    /// prove. Detected from the rows themselves (`az[i] * bz[i] == cz[i]`), which the prover can
    /// check for one multiplication per row because it computes the three products for the sum-check
    /// anyway -- exact, and cheaper than a second matrix-vector product.
    InstanceUnsatisfied,
    /// The proof does not parse. Separate from the variants above because a proof that cannot be
    /// read is a different event from a proof that reads and lies, and the reply differs: this one
    /// means "resend or fix the encoder", not "the prover is cheating".
    ProofMalformed { reason: &'static str },
}

impl SpartanError {
    /// The constructor the parser uses for every rejection it produces, so its call sites do not
    /// have to name the variant and fill in its payload each time: `SpartanError::malformed("…")`.
    ///
    /// It lives here, with the type, rather than next to the parser. Rust cannot import an inherent
    /// associated function the way it imports a free function (`use Type::f` is an error), so
    /// `proof` spells the type out at each of its call sites -- which also makes it obvious, at the
    /// point of use, that this is a protocol error and not a local failure.
    pub(crate) fn malformed(reason: &'static str) -> SpartanError {
        SpartanError::ProofMalformed { reason }
    }
}
