# One note per change, not one per day

Situation: `2026-11-26-batch3-wire-format.md` started as the record of one decision -- the byte
format -- and then accreted about a dozen unrelated paragraphs during a review pass: a doc line that
repeated itself, a comment whose justification was wrong, a test whose assertion was too loose. Each
was a real change with its own reason, but all of them landed in one file.

Decision: from 2026-11-27 on, one change gets one file.

Why:

- A reader arrives from a line of code or a diff hunk, not from a date. The title has to name the
  change, or the search fails: "why does `byte_len` count actual samples" is findable, "paragraph 14
  of the batch-3 note" is not.
- A catch-all note breaks the link between a paragraph and the change it explains. In the batch-3
  file, several paragraphs sit between "the wire format" and "a comment about `SUMCHECK1`", and
  nothing distinguishes the ones that changed behaviour from the ones that only changed wording.
- Revisions to an existing decision still belong in that decision's file, under a
  `Revised YYYY-MM-DD:` line. The rule is about *new* decisions, not about appending to old ones.

What this does not change: the batch-3 note keeps its contents. Splitting it after the fact would
scatter paragraphs that were written as one argument, and the file's own `Revised` line already says
what happened to it.

Revised 2026-12-06: the split did happen after all, by request. The batch-3 core is
`2026-11-25-batch3-wire-format.md` (the day the wiring was written), and the 2026-11-26 review
revisions each got their own note in the `2026-11-26-*` group. The argument above lost: the paragraphs
were written as separate changes that happened to share a file, and each now has a title a reader can
search for.
