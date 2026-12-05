# "the paper" pointed at two different papers

Situation: `pcs/hyrax.rs` cited "the paper" six times. Three of them meant the Spartan paper, two meant the
Hyrax paper, and one could be read either way:

| line (before) | sentence | meant |
|---|---|---|
| 2 | "the paper names the scheme it uses at Figure 6" | Spartan |
| 12 | "the paper's steps 12-13" | Spartan protocol |
| 25 | "the commitment-scheme machinery the paper needs for hiding" | **Hyrax** |
| 165 | "it is the paper's `PC.Open`" | Spartan §2.4 syntax |
| 251 | "The paper names it `prooflog-of-dot-prod`" | **Hyrax** |

Line 25 is the one that matters: the module header opens by saying the Spartan paper does not describe the
construction, and then a few lines later says the paper needs blinding for hiding -- which only makes sense of
the Hyrax paper. A reader tracking "the paper" through the header has to keep re-deriving which one is meant,
and the header's own first sentence makes that harder, not easier.

Fixed by naming the paper at every site ("the Spartan paper", "the Hyrax paper", "steps 12-13 of the Spartan
protocol"), so `grep "the paper\b"` in this module now returns nothing. The rule is the same one that made
`[103]` unacceptable on its own: a reference must be resolvable where it stands.

While there, the first paragraph was reflowed to 100 columns -- naming the paper had pushed two lines past it,
and the crate's other module headers are wrapped there.

## Files touched

| File | Change |
|---|---|
| `src/pcs/hyrax.rs` | module header (five sentences), `open` doc, `LABEL` doc |

## Correction: §2.4 belongs to Spartan, and Hyrax has none

Same day, a worse version of the same confusion: the header said "Its §2.4 (printed pp. 11-12) gives the
syntax ...", where "Its" could attach to Hyrax, and the "Paper:" line listed "the Hyrax paper ... ; §2.4
(printed pp. 11-12) ..." in one breath. Both invite the reading that §2.4 is where the Hyrax paper states the
interface.

It cannot be. The Hyrax paper's section 2 is *Related work* with no subsections; its sections are 1
Introduction, 2 Related work, 3 Background (3.1 Definitions, 3.2 Gir++), 4 Compiling Gir++, 5 Reducing the
cost of sum-checks, 6 Reducing the cost of the witness (6.1 the commitment scheme), 7 Hyrax, 8 evaluation. So
§6.1 and Appendix A.3 are Hyrax's, and §2.4 with printed pages 11-12 is Spartan's -- the page numbers alone
give it away, since Hyrax's PDF pages do not run that way for its section 2.

The header now says which paper owns which section, and states the difference outright ("Hyrax has no §2.4,
and the pages cited above are Spartan's"), because that is exactly the mistake a reader can make next.

## Third correction: which paper this crate implements

The two corrections above were about *naming* the referent. This one is about the order of importance, which
I had backwards.

The crate implements one paper: **"Efficient and General-Purpose zkSNARKs without Trusted Setup"** (ePrint
2019/550) -- the one whose `PAPER_REF` constants and printed page numbers every other module quotes. Hyrax is
not that paper. It is the scheme the implemented paper *cites* as `[103]` and never describes, which is why
this module exists at all.

The header had drifted into treating Hyrax as the subject -- the "Paper:" line led with it, and the first
sentence could be read as "the Spartan paper is a place Hyrax is mentioned" rather than "this module supplies
what the implemented paper leaves out". Rewritten to lead with the implemented paper and to place Hyrax where
it belongs: the source of the construction, not the thing being implemented.

Also stated explicitly, because it is the trap: every printed page number in this module is the Spartan
paper's, and Hyrax has no §2.4 -- so a bare §2.4 always means Spartan. `PAPER_REF` now reads
"§2.4 (printed pp. 11-12), interface; construction: Hyrax §6.1 and A.3 (Wahby et al., S&P 2018)", which is
the same shape as the other modules' constants (the implemented section first) plus the pointer a reader
needs.

