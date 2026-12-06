# The README speaks to strangers, in their vocabulary

Dates: written on 2026-12-07, closing the README rework that began the day before and was not
recorded as it happened.

The README was reorganized so that every claim in it is one a stranger can check or a pointer to
one:

- **The one deliberate divergence gets its own section up front**, with the motivation and the
  cost in one breath: the paper's `|w| <= m/2` restriction is lifted, and the price is a
  power-of-two rule on `|io|` (where the paper had none) plus one extra evaluation proof --
  a traded restriction plus an extra step, and the `k/|F|` soundness term that comes with it.
- **A Cost section** holds two dated tables (the `2^20` row against the paper, the `2^18`
  boundary rows against upstream) and five numbered reasons, opened by the shared baseline:
  neither side commits the computation, so both verifiers are linear and the comparison stops
  at the paper's SpartanNIZK tier.
- **The first line says what the crate is, not what it is near.** Theorem 5.1's base protocol
  with Fiat-Shamir is a NIARK: not the paper's SpartanNIZK (no §8 transform) and not a SNARK
  (no §6). The milestone table and the four-layer vocabulary went back to the internal
  documents where they belong; Status now speaks in checkable claims.
- **Mechanics a stranger can use.** Paper and upstream links in the Basis block; table cells
  without literal pipe characters (a formatter that ignores code spans splits rows at them);
  UTC+8 on every measurement date, inline; and a cubic example that gained a `write` mode so
  the README's file-reading command runs as written instead of asking the reader to invent the
  two files first.

One rule under all of it: the README is public, so internal vocabulary is not just noise there
-- it is a claim the reader cannot verify, and it was removed on purpose.
