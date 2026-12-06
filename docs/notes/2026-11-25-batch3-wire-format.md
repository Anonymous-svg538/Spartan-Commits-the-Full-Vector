# Batch 3: the absorption order and the wire format

Two decisions the protocol wiring depends on. Both are cheap to fix now and expensive to change
after the tests exist.

Dates: started on 2026-11-25, while the wiring was being written. The 2026-11-26 review revisions
that once accreted onto this file now live in their own notes (checked arithmetic in the length
guards, `byte_len` counting actual samples, `Reader::take`'s lifetime, the reverse round-trip test,
the module headline, the `field` wording, and the rest of the 2026-11-26 group); the 2026-12-03
correction of the module headline moved with that note.

## The absorption order

The rule from `transcript`: a challenge may be drawn only after everything it must bind has been
absorbed. Reading the protocol box (p. 20) in that light gives one order:

| # | Absorbed | Label | Step | Why here |
|---|---|---|---|---|
| 1 | `num_vars`, `num_io`, `num_nonzeros`, each as `u64` LE | `shape` | before 1 | the statement's type; without it a proof could be replayed against a differently sized instance |
| 2 | `io` | `io` | before 1 | the statement itself |
| 3 | the commitment `C` | `commit` | after 1 | must be in before `tau` exists, or P could choose `w` after seeing `tau` |
| 4 | `tau`, `s` draws | `tau` | 2 | — |
| 5 | per round `i`: every sample of `g_i`, **then** one draw | `sc1` | 5 | the draw is round `i`'s challenge, so `r_x[i]` exists only after `g_i` is fixed |
| 6 | `v_A`, `v_B`, `v_C` | `v_abc` | 6 | must precede `r_A, r_B, r_C`, else P picks the values after seeing the weights that combine them |
| 7 | `r_A`, `r_B`, `r_C` | `r_A`, `r_B`, `r_C` | 8 | — |
| 8 | per round `i`: every sample of `h_i`, **then** one draw | `sc2` | 11 | the draw is round `i`'s challenge, so `r_y[i]` exists only after `h_i` is fixed |
| 9 | `v_Z` | `v_Z` | 12 | before the opening, so the opening cannot be chosen to match `v_Z` after the fact |
| 10 | the opening: the vector and the blinding factor | `open` | 14 | last |

### Why `r_x` are not drawn in one block

The protocol box (p. 20) lists `r_x` as one vector of `s` elements sampled at step 4, and an
interactive reader takes that at face value. Under Fiat-Shamir it must be read as *the vector formed
by the `s` challenges of the sum-check*, each drawn after its own round message. Drawing all `s`
first and absorbing the messages afterwards is not sound, and the break is small enough to write
down:

1. the prover fixes `g_1` with `g_1(0) + g_1(1) = 0`;
2. with every `r_i` already known, it builds `g_2, ..., g_s` so that the chain is consistent;
3. at the last round it has `ell` free coefficients and one constraint
   (`g_s(0) + g_s(1) = ` the previous claim), so it can set the final value to any target it likes
   -- in particular to the true `f(r)`, which it can compute because it knows `f`.

The verifier then sees a consistent chain ending at the right oracle value and accepts a false
claim. Interleaving removes the freedom: at the moment `g_i` is fixed, `r_i` does not exist.

This is why `sumcheck::prove` takes `coins` up front and the protocol layer does *not* use it for the
proof: that signature is the interactive form (the challenges are given), and a transcript-derived
proof needs the round-by-round loop instead.

### Three more details that are not obvious

- **One label, many draws.** `tau`, `r_x` and `r_y` are `s` field elements each, drawn with `s`
  calls under one label. That is sound only because `challenge` folds each result back into the
  state; the `s` draws are distinct even though the label repeats. A single call returning a vector
  would have to invent a vector-to-field reduction, which is where bias enters.
- **The shape is absorbed as three `u64`s, not as `Debug` output.** `Debug` is not a stable
  encoding; a shape that prints differently in two Rust versions would change every challenge.
- **`sc1` and `sc2` are prefixes, not per-round labels.** Per-round labels (`sc1#3`) would also
  work; one label keeps the list short. What matters is that the two sum-checks cannot be confused,
  which the two distinct labels give.

Order of absorption and order of *derivation* are not independent: `v_abc` must be absorbed before
`r_A/r_B/r_C` are drawn, so the prover cannot re-choose `v_A, v_B, v_C` after learning the weights.
This is the step where a naive implementation transposing two lines stays green on every test and
loses soundness.

## What landed, and what the tests pin

`protocol::{encode, prove, verify}` run the protocol end to end; `proof::Proof` carries it and
parses its own bytes. Nine unit tests and eight integration tests cover it:

| Test | Pins |
|---|---|
| `an_honest_proof_verifies` | the loop closes on a witness that satisfies the instance |
| `a_wrong_witness_is_refused` | the prover refuses instead of producing a proof of a false statement |
| `a_proof_survives_the_wire_format` | `to_bytes` -> `from_bytes` -> verify, and `byte_len` equals the real length |
| `a_tampered_v_abc_is_rejected` | the step-7 identity |
| `a_tampered_rounds_g_is_rejected` | the sum-check chain |
| `a_tampered_commitment_is_rejected` | step 1 vs the opening |
| `a_tampered_opening_is_rejected` (now `a_tampered_evaluation_proof_is_rejected`) | the binding property of the commitment |
| `the_same_proof_under_a_different_io_is_rejected` | the public-prefix check |
| `the_absorption_order_is_the_declared_one` | the table above, label by label and kind by kind |
| `tests/roundtrip.rs` (3) | 2^10 chain instance: accept, refuse, byte-stable round trip |
| `tests/tamper.rs` (5) | the five classes, plus the parser's degree bound |

Two earlier mistakes came out of writing it, both worth remembering:

1. **`Matrix::eval(tx, ty)` takes the two points, not their evaluation tables.** Passing tables
   compiles, runs, and silently computes the evaluation of a table *as if it were a point*, which
   shows up only as a failed final comparison. The verifier now passes `(r_x, r_y)`.
2. **`ProductSum::value()` is the sum of the *remaining* table**, and asserts every variable is
   bound; before the first round there is no such table. The claim a summand starts from is
   `round_sum(0) + round_sum(1)`, which is what `cube_sum` computes.

See `2026-11-27-sumcheck1-label-comment.md` for the `SUMCHECK1` label comment, written the next
day.

## Saying the divergence in the code

The commitment here covers all of `Z`, where the paper commits the witness and recombines with the
closed form of step 15. A reader comparing `protocol.rs` against the box on p. 20 meets that
difference immediately, so it is stated where it is met, in the paper's own vocabulary:

| Place | What it says |
|---|---|
| module docs | the assumption, the closed form, what honouring the assumption costs (`m = 2|w|`), the fact that the paper's own evaluation does not satisfy it, what we do instead, and what the replacement check is |
| step 12 in `prove` | the paper reports `w~(r_y[1..])`; here the reported value is `Z~(r_y)` and whether there is a step 15 |
| prefix check in `verify` | this check *stands in for* step 15 |
| `Proof::commitment` | covers the whole `Z`, not the witness only |

Two wording rules, both learned from the earlier passes over this project:

- **No internal labels.** "Plan A / Plan B" mean nothing to anyone who did not sit in the decision;
  the comment says "the paper's assumption `|w| = |io| + 1`" and "the commitment covers all of `Z`"
  instead.
- **State the cost, not only the benefit.** Each spot that describes the divergence also says what
  breaks if the compensating check is dropped (a prover could commit to `io'` and prove that
  statement), so the note cannot be read as "we skipped something for speed".

## The proof

```rust
pub struct Proof {
    commitment: toy::Commitment,   // 32 B
    rounds_g: Vec<RoundPoly>,      // s polynomials, each G_DEGREE + 1 = 4 samples
    v_abc: [F; 3],                 // 3 x 32 B
    rounds_m: Vec<RoundPoly>,      // s polynomials, each M_DEGREE + 1 = 3 samples
    v_z: F,                        // 32 B
    opening: toy::Opening,         // (m + 1) x 32 B: the vector, then the blinding factor
}
```

Nothing else travels. The verifier recomputes `tau`, `r_x`, `r_A`, `r_B`, `r_C`, `r_y` from the
transcript, and computes `A/B/C` at `(r_x, r_y)` itself, so no matrix data is in the proof.

## The wire format

Hand-rolled rather than `serde`: the parse path has to reject specific byte patterns
(`oversized_round_polynomial_is_rejected` constructs a round polynomial with `ell + 2` samples), and
that is easier to state and test byte by byte than to express through a derive.

All integers little-endian, all field elements 32 bytes in the canonical form `F::to_bytes` writes,
all commitments 32 bytes.

```
u32   s                      number of rounds in each sum-check
32    commitment
s x { u32 n, n x 32 }        sum-check #1: n must be exactly G_DEGREE + 1 = 4
3 x 32                       v_A, v_B, v_C
s x { u32 n, n x 32 }        sum-check #2: n must be exactly M_DEGREE + 1 = 3
32                            v_Z
(2^s + 1) x 32                the opened vector, then the blinding factor
```

The opening has no length prefix. Its vector is one entry per cube vertex, so the count is `2^s` and
the `s` already in the header pins it; a second copy could only disagree with the first. Dropping it
also removed the last way to express an opening of the wrong length: a header of three rounds
*requires* eight entries, because the parser reads exactly that many and then demands the buffer be
finished.

The parser rejects, in this order of cheapness: truncated input, a non-canonical field element, a
sample count outside `[ell + 1, ell + 1]` (so `n > ell + 1` reports `RoundPolyDegreeExceeded`, not a
generic parse error), a round count disagreeing with the two vectors, and trailing bytes. The last
one matters: a proof that parses to fewer bytes than it carries would let a prover append data that
never enters the transcript.

`s` is stored rather than derived so the parse step is decidable on its own; the verifier then
compares it with `log m` from the instance and returns `RoundCountMismatch` if they differ.

## Sizes

At `m = 2^20`, `s = 20`:

| Part | Bytes |
|---|---|
| `s`, commitment, `v_abc`, `v_z` | 4 + 32 + 96 + 32 = 164 |
| round polynomials, counts included | 20 x (4 + 4 x 32) + 20 x (4 + 3 x 32) = 4,640 |
| opening | (2^20 + 1) x 32 ≈ 33.5 MB |
| **total** | **≈ 33.56 MB** |

That is the toy's price: `eval_prove` hands over the whole vector, which is what "toy" means. The
paper's 48 KB at this size needs Hyrax (M4); the round polynomials are only ~4.4 KB of the budget,
which is why the 48 KB figure is a statement about the commitment, not about the sum-checks.
