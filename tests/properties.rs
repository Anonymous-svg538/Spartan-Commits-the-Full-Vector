//! Property tests over the proof API.
//!
//! `tests/redteam.rs` fixes the instances by hand; this file generates them. The three properties
//! are the ones a proof system has to satisfy for *every* instance, not just the ones a test
//! author thought of:
//!
//! - an honest proof verifies, and survives the wire format unchanged;
//! - no single-byte change of a serialized honest proof is ever accepted;
//! - the parser is total: arbitrary bytes are an `Err`, never a panic.
//!
//! The instance sizes are small on purpose. Every property is about the protocol's behaviour, not
//! about arithmetic, and proptest runs each case in the debug profile under `cargo test`.

use proptest::prelude::*;
use spartan_v1::proof::Proof;
use spartan_v1::protocol::{encode, prove, verify};
use spartan_v1::r1cs::Instance;
use spartan_v1::test_support::chain_instance;

const CASES: u32 = 10;

fn honest(log_m: usize, io: u64) -> (Instance, spartan_v1::pcs::hyrax::Params, Vec<u8>) {
    let m = 1usize << log_m;
    let (inst, w) = chain_instance(io, m);
    let pp = encode(&inst);
    let proof = prove(&pp, &inst, &w).expect("the chain instance is satisfiable");
    (inst, pp, proof.to_bytes())
}

proptest! {
    #![proptest_config(ProptestConfig { cases: CASES, .. ProptestConfig::default() })]

    /// An honest proof verifies, and the bytes the prover produced are the bytes the parser
    /// hands back.
    #[test]
    fn honest_proofs_verify_and_round_trip(log_m in 3usize..=4, io in 0u64..8) {
        let (inst, pp, bytes) = honest(log_m, io);
        let parsed = Proof::from_bytes(&bytes).expect("a proof this crate wrote must parse");
        prop_assert_eq!(parsed.to_bytes(), bytes);
        prop_assert!(verify(&pp, &inst, &parsed).is_ok());
    }

    /// One flipped bit anywhere is either unparseable or rejected. This is the property the
    /// hand-written sweep in `redteam.rs` samples; here the position is generated, so the
    /// coverage is over the whole serialization and over several instance sizes.
    #[test]
    fn a_flipped_bit_is_never_accepted(
        log_m in 3usize..=4,
        io in 0u64..8,
        at in any::<prop::sample::Index>(),
        bit in 0u8..8,
    ) {
        let (inst, pp, bytes) = honest(log_m, io);
        let mut bad = bytes.clone();
        let pos = at.index(bytes.len());
        bad[pos] ^= 1 << bit;

        if let Ok(parsed) = Proof::from_bytes(&bad) {
            prop_assert!(
                verify(&pp, &inst, &parsed).is_err(),
                "a flipped bit of byte {} was accepted",
                pos
            );
        }
    }

    /// The parser is total: any byte string either parses or is an `Err`. A panic here is a
    /// denial-of-service surface, which is what the length and canonicity guards exist for.
    #[test]
    fn the_parser_is_total(bytes in prop::collection::vec(any::<u8>(), 0..3072)) {
        let _ = Proof::from_bytes(&bytes);
    }
}

/// Writes a seed input for `cargo fuzz run parse`. Ignored on purpose: it exists so the corpus can
/// be regenerated after a wire-format change, not to run with the suite.
#[test]
#[ignore = "writes fuzz/corpus/parse/honest-2^3; run after a wire-format change: `cargo test --test properties write_fuzz_seed -- --ignored`"]
fn write_fuzz_seed() {
    let (_, _, bytes) = honest(3, 2);
    let dir = std::path::Path::new("fuzz/corpus/parse");
    std::fs::create_dir_all(dir).expect("corpus directory");
    std::fs::write(dir.join("honest-2^3"), &bytes).expect("seed file");
    assert!(!bytes.is_empty());
}
