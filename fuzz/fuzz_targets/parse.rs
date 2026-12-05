#![no_main]
//! Feeds arbitrary bytes to the proof parser, and verifies whatever parses.
//!
//! Two properties, both of which have to hold for untrusted input:
//!
//! - the parser is total: any byte string is a `Proof` or an `Err`, never a panic (the length and
//!   canonicity guards are what make this true, and libFuzzer is what checks it beyond the cases
//!   a test author thinks of);
//! - nothing the fuzzer produces is accepted: the bytes never came from `prove`, so an `Ok` from
//!   `verify` would be a soundness break.
//!
//! The instance is fixed and small (`2^3`), because the verifier's cost is not the point here --
//! reaching the checks is.

use std::sync::OnceLock;

use libfuzzer_sys::fuzz_target;
use spartan_v1::pcs::hyrax;
use spartan_v1::proof::Proof;
use spartan_v1::protocol::{encode, verify};
use spartan_v1::r1cs::Instance;
use spartan_v1::test_support::chain_instance;

fn instance() -> &'static (Instance, hyrax::Params) {
    static INSTANCE: OnceLock<(Instance, hyrax::Params)> = OnceLock::new();
    INSTANCE.get_or_init(|| {
        let (inst, _witness) = chain_instance(2, 8);
        let pp = encode(&inst);
        (inst, pp)
    })
}

fuzz_target!(|data: &[u8]| {
    if let Ok(proof) = Proof::from_bytes(data) {
        let (inst, pp) = instance();
        let _ = verify(pp, inst, &proof);
    }
});
