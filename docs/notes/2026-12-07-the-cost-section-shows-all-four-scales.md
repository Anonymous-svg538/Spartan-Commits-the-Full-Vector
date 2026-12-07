# The cost section shows all four scales

The Cost section published the `2^20` row (medians, `tests/numbers.rs`) and the `2^18` boundary
table, but nothing in between -- a reader comparing against the paper's Fig. 7/8 curves had no
smaller-scale rows. The scaling bench has produced `2^14 / 2^16 / 2^18 / 2^20` all along and
runs inside the gate; it was measured but not published.

The README now carries the four-scale table from `benches/snark.rs` (2026-12-07 UTC+8), with
its methodology stated: one run per size, no warm-up -- single measurements for the paper's
Fig. 7/8 comparison, not medians. The `bytes per entry` column is the proof size divided by
`m`, the amortization column (0.51 at `2^14` down to 0.04 at `2^20`). The `2^20` row agrees
with the median table (38,820 B both ways; 3.86 s against the 4,004 ms median of five), the
two harnesses side by side, each labeled.

The boundary table was left at one scale on purpose: the padding asymmetry is a property of
`next_pow2` on the two counts, not of the magnitude, so a second scale repeats the same
factor-of-two flip one entry apart -- and the debug smoke form of the same test prints the
`2^10` rows for anyone who wants to see it cheaply.

Wording, same day: the "bytes per entry" column header is now "bytes per entry of `Z`" (中文：
每 `Z` 项字节), because the entry being amortized over is one entry of the committed vector
`Z` -- the denominator is `m = |Z|`, not some circuit-level count.

Files touched:

| File | Change |
|---|---|
| `README.md` | four-scale table added to the Cost section |
| `docs/notes/README.md` | index row |
| `SPARTAN_PLAN.md` | §6 file count and note tally |
