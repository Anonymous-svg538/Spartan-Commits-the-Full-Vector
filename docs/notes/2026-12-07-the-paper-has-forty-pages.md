# The paper has forty pages

The README said the ePrint PDF has 41 pages; it has 40, footers 1-40. The 41 came from
splitting the pdftotext layer (`spartan.txt`) on form feeds: pdftotext appends a trailing
form feed, so the split yields a phantom empty 41st page. `pypdf` counts 40 physical pages
for the local copy, and a Wayback snapshot of the linked ePrint PDF is byte-identical
(555,205 B) with the same 40 pages -- the link serves exactly the file the anchors were
pinned to, and every printed-page anchor (p. 16 through p. 40) remains valid.

The review on the fork says "the 41-page version"; it likely copied that from our README, so
the count should be corrected there if that file is merged into `docs/reviews/`.

Files touched:

| File | Change |
|---|---|
| `README.md` | "(41 pages)" to "(40 pages)" |
| `docs/notes/README.md` | index row |
| `SPARTAN_PLAN.md` | §6 file count and note tally |
