# Merlin is cited on printed page 32, not 31

The label module cited the paper for Merlin as "printed p. 31", which is off by one. The text layer
puts "To implement the Fiat-Shamir transform [55], we use merlin [2]" *after* the page-footer line
that ends page 31, so it is on printed p. 32 -- §8 starts on p. 31 and runs over. Checked the
convention against a known anchor (Figure 3 sits between the footers of pp. 12 and 13, and the paper's
own reference says p. 13). The same off-by-one sat in `PAPER_REF` for both `protocol` and `transcript`,
in the transcript note quoting Merlin, and in the note quoting §9.1's "|io| = 10" sentence; all now say
p. 32, or pp. 31-32 where the section as a whole is meant. `docs/scope.md`'s "§8, printed p. 31" stays:
the sentence it cites ("about 8,000 lines of Rust") really is on p. 31. The wording also changed: the
paper does not tell implementers to use Merlin, it reports that its own implementation does.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs`, `src/transcript.rs` | `PAPER_REF` page number |
| `docs/notes/2026-11-24-transcript-and-fiat-shamir.md` | the Merlin quotation's page number |
| `docs/notes/2026-11-16-z-layout-vs-closed-form.md` | the §9.1 "|io| = 10" sentence's page number |
