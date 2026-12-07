# Upstream is not a reference

The README called `microsoft/Spartan` a "reference implementation" in both language versions,
and the same term lived in `docs/scope.md`, `docs/acceptance.md`, the red-team audit, a
`difftest` comment, and seven dated notes. The author's ruling: it is not a reference -- the
code was written from the paper, and the overlap is measured, not inherited -- it is the
existing project this crate is compared against (对照已有工程).

The term is now swept: "reference implementation" becomes "upstream" everywhere (the word the
README already used for the comparison rows), and the two "Reference implementation:" labels
become "Comparison baseline:". The Chinese side says 对照工程. A repository-wide grep for the
old term returns nothing.

Files touched: `README.md` (both versions), `docs/scope.md`, `docs/acceptance.md`,
`audits/2026-12-05-red-team.md`, `difftest/tests/diff.rs`, and seven
`docs/notes/2026-11-16` .. `2026-12-04` notes (term swap only; no recorded decision changed).
