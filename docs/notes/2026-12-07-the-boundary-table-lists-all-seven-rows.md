# The boundary table lists all seven rows

The README's boundary table showed four of the seven rows the experiment prints: the two
boundary-crossers and one half-cube case, but not the "before" side of the public-block
crossing (`io = 2`, `io = 3`) nor the `w = 2^18` row where both layouts have doubled. A reader
could not see that upstream's total stays put while `io` grows, which is the point the
before/after pairs make.

The table now carries all seven rows, measured fresh by the documented command
(`cargo test --manifest-path difftest/Cargo.toml --release --test boundary -- --ignored
--nocapture`, 66 s) on 2026-12-07 (UTC+8), median of three for this crate and one run for
upstream, same as the 2026-12-05 run it replaces. The numbers moved a few milliseconds; the
two prose ratios were recomputed from the new rows and did not change: 2.3x at equal cubes
(2,021 against 872 ms at `w = 2^18 - 1`) and +14% when this crate's cube is half (994 against
875 ms at `w = 2^18 - 2`). The 2026-12-05 run stays recorded in
`docs/notes/2026-12-05-what-a-boundary-costs.md`.

Files touched:

| File | Change |
|---|---|
| `README.md` | boundary table 4 -> 7 rows, dated 2026-12-07; prose re-anchored to circuit labels instead of row numbers |
| `docs/notes/README.md` | index row |
| `SPARTAN_PLAN.md` | §6 file count and note tally |

Same day addition: the README's command list had only the boundary test's 2^10 smoke form; the
2^18 command behind the published table lived only in the test's `#[ignore]` string, unlike
`numbers.rs` whose release form is listed. The Running section now lists the 2^18 command
next to the other `--full` components, labeled as not part of `--full`.

Second same-day addition: the 2^10 smoke rows joined the README, and the two scales were then
merged into one 14-row table with a scale column, as the published form: the 2^18 rows keep
their release times, the 2^10 rows carry -- in the prover column because a debug build's
unoptimized times would sit next to release numbers and invite wrong comparisons. The flips
and the proof sizes are what the smaller scale is there to show.
