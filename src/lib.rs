//! The non-zero-knowledge tier of the Spartan proof system, written from the paper.
//!
//! What the crate does: given an R1CS instance (three sparse matrices A, B, C over a field,
//! a public input `io`) and a witness `w`, produce a short proof that `w` satisfies all m
//! constraints, and verify that proof without seeing `w`. The proof hides nothing about `w`;
//! `docs/zk-gap.md` says what would have to be added for that, and `README.md` lists what the
//! milestones deliver.
//!
//! Source: Spartan: Efficient and General-Purpose zkSNARKs without Trusted Setup
//! (ePrint 2019/550 / CRYPTO 2020). In scope: §4 (R1CS -> degree-3 polynomial) and §5 (the
//! protocol: two sum-check invocations plus Fiat-Shamir). Out of scope: §6 computation
//! commitments, §7 SPARK, and the zero-knowledge transformation of §5.2 / §8.
//!
//! Reading order for someone who has not seen the paper:
//!   field      field elements (the ristretto255 scalar field) and their encoding
//!   r1cs       the instance: shape, three matrices, witness, satisfiability test
//!   mle        multilinear polynomials: tables on the boolean cube, evaluation, binding
//!   encoding   the degree-3 polynomial G whose sum over the cube is 0 iff the instance holds
//!   sumcheck   the generic sum-check protocol; `protocol` runs it twice
//!   group      curve arithmetic and multi-scalar multiplication, for the commitments
//!   pcs        polynomial commitments (`toy` for tests, `hyrax` in the protocol)
//!   transcript the hash transcript that removes interaction (Fiat-Shamir)
//!   proof      the proof object and its byte format
//!   protocol   the main protocol, plus `prove` / `verify`
//!   errors     the rejection reasons, which must stay distinguishable
//!
//! Every module that implements part of the paper carries a `PAPER_REF` constant naming the
//! section and printed page it implements; the exceptions are the crate's own error taxonomy
//! (`errors`) and the test-only modules (`field_legacy`, `test_support`).

pub mod encoding;
pub mod errors;
pub mod field;
#[cfg(test)]
mod field_legacy;
pub mod group;
pub mod mle;
pub mod pcs;
pub mod proof;
pub mod protocol;
pub mod r1cs;
pub mod sumcheck;
pub mod transcript;

#[cfg(any(test, feature = "test-helpers"))]
pub mod test_support;
