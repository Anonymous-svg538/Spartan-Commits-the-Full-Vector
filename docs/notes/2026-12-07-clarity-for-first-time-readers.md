# Clarity for first-time readers

Three wording fixes in the Cost and Overlap sections, both language versions, for readers who
have not seen the code or the notes:

1. The field arithmetic is now named: "4x64 Montgomery" (自研 4x64 Montgomery 域算术), not
   "4x64 field arithmetic" -- Montgomery is the term that tells the reader what kind of
   representation the 14.6 ns multiply runs on.
2. The seven 2026-12-03 changes now carry a one-line gloss each (i) through (vii) instead of
   seven bare noun phrases -- e.g. which table is shared, what one traversal buys, what the
   refusal check used to cost.
3. "Written from the paper, not from the code" became "implemented from the paper's theory
   rather than copied from the existing implementation" (中文：根据论文理论实现、而非照抄既有
   工程) -- the natural reading the author wanted.

Same round, the term sweep from earlier today was re-checked case-insensitively and one
survivor found: the Overlap section's label "Reference implementation:" (capital R, link on
the same line) had escaped the earlier case-sensitive grep. It is now "Comparison baseline:"
and a case-insensitive grep returns zero.

Correction, same day: glosses (ii)/(vi) said more than the code does. g(1) is still computed
by the prover (one of the ell+1 samples) but is not on the wire since 12-04 -- the verifier
rebuilds it from g(0)+g(1)=e. And the refusal check described as "read from round 1's
samples" was the 12-03 state; since 12-04 it is the rows check (`rows_hold`, 12 ms at 2^20
against the old sweep's 611 ms). Both glosses now say the full sequence, and the stale
`protocol.rs` comment that still described the round-1 reading was rewritten to the rows
check.

Files touched: `README.md` (both versions), `docs/notes/README.md`, `SPARTAN_PLAN.md` §6.
