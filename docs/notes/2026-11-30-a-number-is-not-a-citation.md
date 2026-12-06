# A bibliography number is not a citation

Situation: `pcs/hyrax.rs` opened with "Hyrax: the commitment §2.4 leaves to `[103]`", and named the paper
nowhere else. `[103]` means the 103rd entry of the Spartan paper's bibliography:

> [103] R. S. Wahby, I. Tzialla, A. Shelat, J. Thaler, and M. Walfish. Doubly-efficient zkSNARKs without
> trusted setup. In S&P, 2018.

A reader of the source has neither that table nor a reason to guess it. The rule the rest of this crate
follows -- a comment must not assume the reader has read another file -- applies to references too: a
number that only resolves against a document we do not ship is not a citation.

Dates: written 2026-11-29; the correction section landed 2026-11-30, so the filename follows the later day.

Fixed at the three sites in the module, plus the two Hyrax notes and the plan's decision entry: the work is
named once, in full (authors, title, venue, ePrint number), and `[103]` appears only afterwards as the
paper's own shorthand. `PAPER_REF`, which every module carries for the reader walking the tree, now reads
"Hyrax: Wahby et al., S&P 2018" instead of a bare number.

## Files touched

| File | Change |
|---|---|
| `src/pcs/hyrax.rs` | module header (two paragraphs) and `PAPER_REF` |
| `docs/notes/2026-11-29-hyrax-eval.md`, `docs/notes/2026-11-30-hyrax-layout-and-commitment.md` | first mention names the paper |
| `SPARTAN_PLAN.md` | §15.0 decision entry |

## Corrected, 2026-11-30

The first version of that sentence said "§2.4 states the interface and leaves the construction to Wahby et
al." -- which merges two different places in the paper. §2.4 (printed pp. 11-12) gives the syntax and the
security definitions and points at nobody: it credits the definitions to Bunz et al. [39], generalising Kate
et al. [72] to interactive evaluation proofs. The paper names the scheme it instantiates only later, at
Figure 6 (printed p. 30, "Hyrax-PC [103]") and in §8 (printed p. 31, "an extractable polynomial commitment
scheme due to Wahby et al. [103]").

The header now says where each thing is, so that a reader who opens §2.4 and finds no mention of Hyrax is
not left thinking the header lies.
