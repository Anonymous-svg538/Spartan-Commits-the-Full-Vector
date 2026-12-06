# `byte_len` counts the samples each message actually carries

Reading `to_bytes` against `byte_len` found that the counter used the protocol's sample sizes
(`G_DEGREE + 1`, `M_DEGREE + 1`) while the writer writes `samples().len()`, so for a proof
assembled in memory with one sample too many the two disagreed (556 predicted, 588 written). The
counter now sums the actual lengths, because its contract is to predict `to_bytes` -- the protocol's
sizes are enforced by the parser and the verifier, not assumed by the counter. Test:
`byte_len_predicts_to_bytes_for_any_sample_count`, whose comment now states the invariant directly --
*`byte_len` counts each message's actual samples, not the protocol's `ell + 1`; add one sample here and
both sides grow by 32 bytes* -- instead of describing it from the side. Measured at `m = 2^10`:
35,284 -> 35,316.

`byte_len`'s doc opened with its summary line twice, one blank line apart -- a leftover from rewriting
the paragraphs below it. The duplicate is gone; the summary is stated once and the rest explains `fixed`,
the round term and the opening term.

The paragraph explaining why the round term counts actual samples said it hypothetically: "counting them
here would make this function disagree with `to_bytes` for a proof assembled in memory with the wrong
number of samples, and this function's contract is to predict `to_bytes` exactly". Three clauses to say
one thing, and the last repeated what the first implies. It now states the two facts in order -- the
round term counts what the messages hold because that is what `to_bytes` writes; the counts the
protocol demands are enforced by `from_bytes` and `verify`, so policing them is not this function's
job.

`byte_len` splits the total into three terms. The first was called `head` until it was noticed
that one of its five parts -- the opening's length prefix -- sits at the *end* of the proof, so the
name promised a position it did not have; it is `fixed` now, with the five parts listed in its doc.
The other two terms are the round messages and the opening, and the opening term uses
`Opening::len`, which counts the blinding factor.

## Files touched

| File | Change |
|---|---|
| `src/proof.rs` | `byte_len`: sums `samples().len()` per round message; doc rewritten (one summary line, the `fixed`/round/opening split) |
| `src/proof.rs` (tests) | `byte_len_predicts_to_bytes_for_any_sample_count` |
