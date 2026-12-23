# The bench still ran the distributed G, five tables where the prover runs four

The prover's first summand has been the factored form since 2026-12-03:
`eq~(tau, .) * ((Az)~ * (Bz)~ - (Cz)~)` -- one common table, two plus, one minus
(`protocol::g_summand_tables`; `docs/notes/2026-12-03-pulling-the-factor-out.md`). The bench was written the same
day and never updated: `g_shape` kept building `ProductSum::new(tables(n, 3), tables(n, 2))`, the distributed
five-table form with `eq~` stored twice, and the printed operation count said `deg * factors = 15`. The bench
therefore measured a loop the prover no longer runs: one extra table read per round sample and one extra fold per bind.

Found 2026-12-22 by asking whether `passes_g = G_DEGREE * 5` should be `* 4` after the factor was pulled out. It
should, and so should the shape itself.

## What changed

- `g_shape` is now `ProductSum::with_common(tables(n, 1), tables(n, 2), tables(n, 1))` -- four tables, matching
  `g_summand_tables`.
- `passes_g` is `G_DEGREE * 4` (12 against M's 4, a 3.0x ratio; the printed 3.75x was the distributed form).
- The `G_DEGREE` doc now writes the factored form; the `M_DEGREE` doc names the merged weights form
  `(r_A A + r_B B + r_C C)(r_x, .) * Z(.)` instead of the paper's `w~ * Z~`, which the code stopped being on the
  same day the three claims were merged (Lemma 5.1).
- The stale share-of-the-prover sentence (1.1 s at `2^18`, 4.3 s against a 23.4 s prover at `2^20` -- numbers from
  before the one-pass round) is replaced by the measured values below.

## Measured 2026-12-22 UTC+8 (four-table shape)

| k | round G | invocation G | ns/Z G | invocation M | ns/Z M |
|---|---|---|---|---|---|
| 18 | 53.7 ms | 104.5 ms | 398.8 | 53.0 ms | 202.1 |

The two invocations together at `2^18` are 0.16 s; linearly that is 0.63 s at `2^20`, against the 0.79 s the
prover's stage split records for the two sum-checks at `2^20` (README, 2026-12-03 UTC+8) -- the gap is the tables
the bench starts from, built by the real prover.

## Lesson

A harness that copies a shape must be checked against the thing it copies when that thing changes. Nothing in the
gate caught the drift: the bench asserts about its own output (`samples().len()`, message counts), not about which
shape the prover builds, and the two shapes are written in two files. The `deg * factors` printout is structural
(65 ns per multiply, per `2026-12-03-what-the-fold-actually-costs.md`), not a wall-clock predictor -- re-measure
after any shape change rather than re-deriving.
