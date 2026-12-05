# Scope (v1)

Basis: *Spartan: Efficient and General-Purpose zkSNARKs without Trusted Setup*,
ePrint 2019/550 / CRYPTO 2020.
Local PDF: `C:\Users\28709\Pictures\ZKML\Articles\Efficient and General-Purpose zkSNARKs without Trusted Setup.pdf`
(no Chinese translation is shipped with this repository; the translation lives outside it.)

## Implementation target: Theorem 5.1

> Given an extractable polynomial commitment scheme for multilinear polynomials,
> there exists a public-coin succinct interactive argument of knowledge ... (printed p. 20)

Two companions:

- **Theorem 4.1** (printed p. 16): R1CS -> the degree-3 polynomial `G_{io,tau}`. Testable on its own.
- **Theorem A.1** (printed p. 40): witness-extended emulation. Not a module but three
  implementation disciplines, each guarded by a tamper case in `tests/tamper.rs` (listed in
  `docs/acceptance.md` layer 2): what the transcript binds and when, the degree bound on the round
  polynomials, and binding at the boundary point of a commitment.

## In scope

| Paper location | Content | Module |
|---|---|---|
| §2.1-2.4 | field, curve, multilinear polynomials, PCS definition | `field`, `group`, `mle`, `pcs` |
| §4 | R1CS -> `G_{io,tau}` | `encoding` |
| §5.1 | two sum-check invocations plus the reduction | `sumcheck`, `protocol` |
| §5.2 closing paragraph | Fiat-Shamir | `protocol`, `transcript` |

## Assumptions inherited from the paper (idealised vs real)

The paper states simplifications that a real instance does not satisfy. They are enforced in
`r1cs::Shape`; relaxing any of them is a v2 change.

| Paper says | Where | Reality | What v1 does |
|---|---|---|---|
| `A, B, C` are `m x m` -- "square matrices for conceptual simplicity" | Definition 2.1, printed p. 8 | a circuit with `d` multiplication gates and `N` I/O wires has `d` constraint rows and `d + N` variables, so the row count is the smaller one | pads rows with `0 * 0 = 0` until the matrix is square |
| the cube is `{0,1}^{log m}`, so `log m` must be an integer | Theorem 4.1, printed p. 16 | nothing forces `m` to be a power of two | rounds `m` up to the next power of two, padding rows and variables |
| `n = O(m)` | §2.1, printed p. 8 | true for gate-by-gate encodings | `num_nonzeros` is an explicit bound, checked in `Instance::new` |

Cost of the first two: the prover pays `O(m)` for rows that carry no information, and the
commitment and proof grow with the padded `m` rather than with the true `d`. This matters for the
2^20 comparison -- the paper's numbers come from instances it built, so a padded instance of the
same nominal constraint count is not the same experiment. State the shape next to any published
number, alongside the toolchain and CPU.

## Explicit non-goals

| Not done | Reason |
|---|---|
| §6 computation commitments (`Encode`) | v2; the v1 verifier stays O(n) |
| §7 SPARK | v2; v1 does not chase the prover's log factor |
| the zero-knowledge transformation of §5.2 / §8 | the artifact is labelled **not zero-knowledge**, see `zk-gap.md` |
| the constant-factor optimisations of §7.2.3 | all on the v2 side |

## Milestones and critical path

```
M0 skeleton         (done)
M1 encoding         (done 2026-11-18)   Theorem 4.1 unit tests pass
M2 sum-check        (done 2026-11-22)   both invocations of §5.1 run, claim chain checked per round
M3 toy closure      (done 2026-11-25)   group + pcs/toy + transcript + protocol wiring + Proof
M4 Hyrax + numbers  (batches 1-3 done 2026-12-01; batch 4 done 2026-12-02;
                     prover re-measured 2026-12-03 after the MSM change)
                                        proof 38,820 B at 2^20, inside the 96 KB limit;
                                        prover 3,848 ms (0.86x the paper -- faster), verifier
                                        209 ms (0.57x); the remaining piece is the commitment,
                                        `docs/divergences.md` entry 3
```

Milestones name units rather than numbers: an ordinal breaks the moment the module list
changes.

**Do not write the PCS first. Do not read SPARK first.**

## Decisions

1. **Field — settled: the 256-bit ristretto255 scalar field** (ell). Implemented in
   `src/field.rs`. Two checkable reasons: the reliability bound of Lemma A.1,
   `(6 log m + 1)/|F|`, needs `|F| >~ 2^245` at `m = 2^20` (a 31-bit field gives 2^-24, a
   31-bit field with a 4-degree extension about 2^-117); and the commitments live in the
   Ristretto255 group, so the scalars must be the group order.
2. **PCS — open**: Hyrax or FRI. Leaning Hyrax (same as the paper, so the differential test
   lines up and the numbers are comparable); FRI stays a second branch. This blocks only
   M3/M4, not M1.

## Dependencies policy

**Allowed in the main crate (the root crate):**
`curve25519-dalek`, `merlin`, `sha3`/`digest`, `rand`, `serde`, `criterion`.
(The paper itself uses curve25519-dalek and merlin, so using them is not copying.)

**Forbidden in the main crate:**
any crate that already implements sum-check or an R1CS proof system — `spartan`,
`libspartan`, `halo2*`, `plonky3*`, `nova`, and the MLE/sum-check parts of `ark-poly`.
The rule: the main crate must not contain someone else's sum-check or R1CS proof.

**Allowed in `difftest/`:**
`ref_spartan` (a Git dependency pinned to `d62b961`, 2026-09-14).

**Disclose field libraries.**
If a field library such as `ark-ff` is used, the README must state "field arithmetic
from ark-ff, everything else written here". Being explicit about what is ours is safer
than claiming everything is hand-written.

**Reading upstream versus copying it.**
Reading the upstream source alongside the paper is legitimate; but when a function
follows its structure (the IPA folding order, the loop direction of
`bind_poly_var_top`), record it in `docs/notes/` as "structure follows X, rewritten
here with its own tests".

**Do not vendor the upstream source** (no copies of `microsoft/Spartan/src` in this
repository). Do not commit the paper PDF; a path in the README is enough.

## What is ours, what the library provides

The dependencies above are primitives; the protocol is ours. Being explicit about this
matters, because "which parts are yours" is the first question a technical reviewer asks.

| Ours (the substance) | Provided by `curve25519-dalek` / `rand` |
|---|---|
| `field::F` semantics: strict decode, `Option`-returning `inv`, zero-safe `batch_inv`, `pow` | arithmetic mod ell, constant time, optional formally verified (fiat-crypto) backend |
| `mle`: eq table, MLE evaluation, binding one variable (§2.3) | — |
| `r1cs`: shape, `Az/Bz/Cz`, closed-form O(n) evaluation at `(r_x, r_y)` | — |
| `encoding`: `G_{io,tau}` (Theorem 4.1), random linear combination (Lemma 5.1) | — |
| `sumcheck`: the protocol, round polynomials, the degree bound (§3) | — |
| `protocol`: steps 1-18, the reduction chain, the Fiat-Shamir wiring (§5.1-5.2) | — |
| `transcript`: what is bound and in which order, domain separation | — |
| `pcs`: Pedersen / Hyrax plus the inner-product argument | group operations, multi-scalar multiplication |
| `group`: the commitment-facing wrapper | Ristretto255 / Edwards25519 points |

Two consequences worth stating plainly:

- **Re-implementing the primitives would be a negative signal, not a positive one.** A
  hand-rolled Montgomery multiplication for ell would add no security (the fiat-crypto
  backend is formally verified) and no measurable speed, while adding a timing
  side-channel risk and weeks of work. What a proof-systems role screens for is the layer
  above: the encoding, the round structure, the degree bounds, the transcript binding.
- **The reference implementation's source is never copied.** `difftest/` calls it as a
  pinned Git dependency, and `docs/notes/` records any place where our code follows its
  structure.

Size check, to keep the claim honest: the paper's implementation is "about 8,000 lines of
Rust" (§8, printed p. 31); v1 is estimated at 2,000-2,500 lines, and no protocol logic is
replaced by a dependency.

## Stop-loss

- Week 3: no end-to-end prove/verify at 2^16 yet -> drop to 2^14 and finish the four
  acceptance layers first.
- Week 5: still tuning numbers -> stop tuning and report honestly "N times slower than
  the paper, here is the bottleneck".
