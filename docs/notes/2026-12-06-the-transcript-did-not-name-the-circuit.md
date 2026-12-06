# The transcript named the shape, not the circuit

`start_transcript` absorbed two things: the shape (dimensions) and the public input `io`. It did not
absorb `A`, `B`, `C`. Two instances with the same shape and the same public input therefore produced
the same challenges, and the only thing that told them apart was the verifier's own evaluation of the
matrices at the very end of sum-check #2.

That evaluation is one equation,

    M(r_y) = (r_A·A + r_B·B + r_C·C)(r_x, r_y) · v_Z

and it is **linear in the matrix entries**. A prover that could choose the matrices after seeing the
challenges would solve it for free: pick any `Z`, any messages, then pick `A, B, C` so the equality
holds at the one point the verifier asked about. The prover cannot do that through
`verify(pp, inst, proof)` — `inst` is the verifier's, not the prover's — so this was an unstated
assumption rather than a hole. But an assumption nothing writes down is the kind that gets violated
by the next caller, and "the verifier must own the statement" is exactly the kind of sentence a
deployment forgets.

## The fix

`Instance::new` now computes a SHA3-256 digest of the three matrices once, over a length-prefixed
encoding (`len` as u64, then `(row, col, value)` per entry), and `absorb_statement` absorbs it under
`labels::MATRICES`. The digest lives in the instance, so it is paid once per instance and never per
proof. `tests/statement_binding.rs` pins the behaviour: a proof for a circuit is rejected by a
verifier whose circuit differs in a single matrix entry, and the test asserts that the shape, the
public input and the digest are the only things that changed.

## What it cost

| | |
|---|---|
| digest, `2^19` non-zeros (`2^20` instance) | 471 ms, once per `Instance` |
| proof size | unchanged (`2^20`: 38,820 B) — the digest is absorbed, not sent |
| prover / verifier medians | 3,934 ms `[3,843, 3,996]` and 215 ms `[212, 224]` -- inside this machine's run-to-run spread (the run before read 3,848 / 209); the only work added inside the measured path is absorbing 32 bytes |
| every challenge | moved |

The last row is the important one: the golden digests in `tests/golden.rs` were regenerated. That
is a deliberate format change, not a refactor to be verified against the old bytes — a proof produced
before this change does not verify after it.

## What it does not fix

The digest makes the transcript name the circuit. It does not make the proof zero-knowledge, it does
not make the MSM constant-time, and it does not make the public-block check exact — those are F1, F2
and F3 in `audits/2026-12-05-red-team.md` and they are unchanged.
