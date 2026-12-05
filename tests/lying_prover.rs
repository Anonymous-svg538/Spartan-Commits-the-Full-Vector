//! A prover that is honest everywhere except sum-check #2.
//!
//! Why this file exists: a proof with a tampered `rounds_m` changes `r_y`, so the evaluation proof
//! rejects it before the verifier ever reaches the final comparison for #2 -- which is why
//! disabling that comparison (`scripts/mutate.py`, mutant 36) survived the whole suite. This test
//! builds the proof that tampering cannot: the commitment, `v_abc`, `v_Z` and both evaluation
//! proofs are the honest ones, and only the #2 messages come from a different summand. The
//! verifier must reject it at the final comparison, and nowhere earlier.

use spartan_v1::errors::SpartanError;
use spartan_v1::field::ONE;
use spartan_v1::protocol::{encode, prove, prove_with_lying_sum2, verify};
use spartan_v1::test_support::chain_instance;

#[test]
fn a_lying_sum2_is_caught_by_the_final_comparison() {
    let (inst, w) = chain_instance(2, 1 << 8);
    let pp = encode(&inst);

    let honest = prove(&pp, &inst, &w).expect("the instance is satisfiable");
    assert!(verify(&pp, &inst, &honest).is_ok());

    // Scale one of the two factors of `M = weights * Z` by two: same degree, well-formed round
    // messages, and a polynomial whose value at `r_y` is not the matrix combination the verifier
    // computes.
    let lying = prove_with_lying_sum2(&pp, &inst, &w, |s| s.scale_plus(ONE + ONE))
        .expect("the lying prover still produces a proof");

    // Everything the transcript binds before sum-check #2 is unchanged, so the lie is the only
    // difference -- which is what makes the rejection attributable to the final comparison.
    assert_eq!(lying.commitment.to_bytes(), honest.commitment.to_bytes());
    assert_eq!(lying.v_abc, honest.v_abc);
    // `v_Z` and the evaluation proofs are honest *at the challenges this prover derived*, and
    // those challenges differ from the honest run's once #2's messages differ -- so they are not
    // compared with the honest ones, only relied on to pass the commitment check.
    assert_eq!(lying.rounds_m.len(), honest.rounds_m.len());
    assert_ne!(lying.rounds_m[0].samples(), honest.rounds_m[0].samples());

    assert_eq!(verify(&pp, &inst, &lying), Err(SpartanError::ClaimMismatch));
}
