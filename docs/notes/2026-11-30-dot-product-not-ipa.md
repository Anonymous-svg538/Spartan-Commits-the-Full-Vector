# The transcript label said `ipa`, the prose said "dot-product"

Situation: `hyrax::LABEL` was `"hyrax/ipa"` under a doc comment that talked about "the dot-product argument".
Two names for one construction, one of them an unexpanded acronym: a reader who does not already know that IPA
is the *inner product argument* has nowhere in the module to find it out.

The three names in circulation:

| where | name |
|---|---|
| Hyrax Appendix A.2 | `proof-of-dot-prod` (4 + n elements) |
| Hyrax Appendix A.3 | `prooflog-of-dot-prod` (4 + 2 log n) -- the halving version |
| Bulletproofs, and most of the literature | inner product argument, IPA |
| this module's prose | "dot-product argument" |

Decision: one name, the paper's. The label is now `"hyrax/dot-product"`, and the doc says the construction is
also called an inner product argument (IPA) and `prooflog-of-dot-prod`, so a reader arriving with either term
can connect it.

Changing the label changes every challenge in this transcript, which is harmless today: nothing outside this
module derives challenges yet, and the one test that exercises the proof computes both sides from scratch. When
`protocol` is switched over (M4 batch 3), the label becomes part of the proof format's history -- renaming it
then would invalidate every captured proof, which is worth remembering before doing it again.

## Files touched

| File | Change |
|---|---|
| `src/pcs/hyrax.rs` | `LABEL` value and its doc |

## Corrected, same day

The comment first said the paper calls the construction `prooflog-of-dot-prod` "in Appendix A.3", which
credits the appendix with the naming. It does not: the name is coined in **§6.1** ("Reducing the cost of
proof-of-dot-prod": "... we refer to the result as prooflog-of-dot-prod"), and **Appendix A.3** is where the
protocol is written down, in Figures 7 (`bullet-reduce`) and 8 (`prooflog-of-dot-prod`), starting on PDF page
16. A reader who opens A.3 looking for the sentence that names it would not find it, which is the same failure
as citing the wrong section for anything else.

The comment now separates the two: named in §6.1, specified in A.3.

## Named in full at the constant, not just in the module header

The `LABEL` doc first said "the Hyrax paper names it ...", relying on the module header for who that is. That
works when the file is read top to bottom, but a `const`'s documentation is also read on its own -- in
`cargo doc`, or from a jump, or by whoever is looking at a compile error that points at the constant. There the
phrase referred to nothing.

It now carries the citation itself: Wahby, Tzialla, Shelat, Thaler and Walfish, "Doubly-efficient zkSNARKs
without trusted setup" (IEEE S&P 2018; ePrint 2017/1132) -- the Hyrax paper, cited as `[103]` by the paper this
crate implements. Same rule as `[103]` and `the paper`: the reference has to resolve where it stands.

