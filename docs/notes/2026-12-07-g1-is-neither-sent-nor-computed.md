# g(1) is neither sent nor computed

The seven-change glosses (ii)/(vi) went through two corrections in one day, both caught by
the author reading them against the code:

1. The wire message carries `g(0), g(2), ..., g(ell)` only -- `g(1)` left the messages on
   12-04 and the verifier rebuilds it from `g(0) + g(1) = e`.
2. More than that: the prover never computes `g(1)` at all. The one-pass traversal
   (`round_samples`) accumulates the message's `ell` values at the points `0, 2, ..., ell`;
   `RoundPoly` stores no `g(1)` and `bound_values` skips point 1. The verifier derives
   `g(1) = claim - g(0)` in `RoundPoly::at`. The gloss now says exactly this.

The same check caught that the refusal check had moved on: "read from round 1's samples"
was the 12-03 state, replaced on 12-04 by the rows check (`rows_hold`, 12 ms at `2^20`
against the old sweep's 611 ms). Gloss (vi) now says both steps.

While there, three stale comment blocks were rewritten: `sumcheck.rs`'s module doc (message
"stored by its values at 0, 1, ..., ell", "prover computes ell + 1 sums", `[g(0), ...,
g(ell)]`, "D + 1 running sums") and `protocol.rs`'s refusal comment, which still described
the round-1 reading right above the rows check it contradicted.

Files touched: `README.md` (both versions), `src/sumcheck.rs`, `src/protocol.rs`,
`docs/notes/README.md`, `SPARTAN_PLAN.md` §6.
