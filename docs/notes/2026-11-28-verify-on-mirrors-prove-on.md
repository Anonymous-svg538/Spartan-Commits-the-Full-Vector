# `verify_on` mirrors `prove_on`, so both absorption orders can be pinned

Situation: the two sides were named asymmetrically -- `prove`, `prove_on` on the prover's side, and
`verify` alone on the verifier's. `prove_on` exists only to accept a transcript the caller supplies,
which a test needs to turn `record()` on. The verifier needs exactly the same thing and could not get
it, because `verify` builds its own transcript inside.

Consequence: `the_absorption_order_is_the_declared_one` compared the *prover's* recorded steps with the
declared list and nothing else. If the verifier absorbed a different sequence -- one extra item, one
missing -- the proof would fail to verify, so `an_honest_proof_verifies` would catch it, but no test
said what the verifier is supposed to absorb.

Decision: `verify` became a wrapper over a new private `verify_on(t, pp, inst, proof)`, the mirror of
`prove_on`. The guards (round count, opening length) stay in `verify`, since they are about the proof as
a value, not about the transcript.

The test now records both walks and asserts each against the declared list:

    let proof = prove_on(&mut t, &pp, &inst, &w)…;   let got   = labelled(&t);
    verify_on(&mut v, &pp, &inst, &proof)…;          let got_v = labelled(&v);
    assert_eq!(got,   want, "the prover's absorption order drifted from the note");
    assert_eq!(got_v, want, "the verifier's absorption order drifted from the note");

Paired assertion, and it is the property Fiat-Shamir rests on: two walks, one sequence, therefore the same
challenges.

Checked that it has teeth: dropping one `absorb_field` from `verify_on` turns exactly one assertion red
("the verifier's absorption order drifted from the note"); restoring it turns the suite green.

Two mechanical notes from the split: inside `verify_on` the calls take `t` rather than `&mut t` (the
parameter is already a `&mut`, so `&mut t` is a double reference and clippy refuses it), and the binding
needs no `mut` for the same reason.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | `verify` split into `verify` (guards) and `verify_on` (steps); doc on the new function |
| `src/protocol.rs` | `the_absorption_order_is_the_declared_one`: `labelled` helper, a recorded verifier walk, second assertion |
