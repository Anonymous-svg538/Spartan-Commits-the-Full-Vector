//! Polynomial commitments: the primitive that lets a prover commit to a polynomial -- here the
//! witness w, viewed as a multilinear polynomial -- and later claim its value at one point
//! without revealing the whole thing. The syntax (Setup, Commit, Open, Eval) is stated in prose
//! at the start of §2.4, printed pp. 11-12 -- it has no numbered definition in the paper.
//!
//! Why this is a directory: it is the only part of the system that is replaced wholesale. The
//! protocol touches it at exactly four points -- `setup`, `commit`, `eval_prove`, `eval_verify` --
//! so `toy` closed the semantics first and `hyrax` replaced it without a change to the protocol's
//! shape. `protocol` runs on `hyrax`; `toy` remains as the simplest correct implementation and is
//! used only by its own tests, because carrying a vector in the clear is what makes it O(n).
//!
//! No trait is defined yet, by design: the signature depends on the concrete field and group
//! types, and a guess now would only be rewritten.
//!
//! One constraint belongs to the protocol rather than to any scheme: a commitment is published
//! before the challenge that depends on it, otherwise the prover can pick the opened value after
//! seeing the challenge.
//!
//! Paper: §2.4 (printed pp. 11-12, prose); §5.1 steps 12-14 (printed p. 20).

pub mod hyrax;
pub mod toy;

pub const PAPER_REF: &str = "§2.4 (printed pp. 11-12, prose); §5.1 steps 12-14 (printed p. 20)";
