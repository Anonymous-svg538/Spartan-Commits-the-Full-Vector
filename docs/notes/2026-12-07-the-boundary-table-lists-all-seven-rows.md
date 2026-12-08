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
| `difftest/tests/boundary.rs` | `BOUNDARY_SCALE` override so a release build can measure the cheap scale |
| `docs/notes/README.md` | index row |
| `SPARTAN_PLAN.md` | §6 file count and note tally |

Same day addition: the README's command list had only the boundary test's 2^10 smoke form; the
2^18 command behind the published table lived only in the test's `#[ignore]` string, unlike
`numbers.rs` whose release form is listed. The Running section now lists the 2^18 command
next to the other `--full` components, labeled as not part of `--full`.

Second same-day addition: the 2^10 smoke rows joined the README, and the two scales were
merged into one 14-row table with a scale column, as the published form. The prover column is
now complete: rather than publish the debug smoke's unoptimized times, `boundary.rs` gained a
`BOUNDARY_SCALE` override (release + `BOUNDARY_SCALE=10`, median of three / one run, under a
second), so both halves of the table carry release timings measured the same way. The flips
hold with the same ratios at 2^10 (7 to 13 ms at `io = 4` while upstream stays at 12 ms, and
upstream's own 12 to 19 ms at `w = 2^10 + 1`).

Wording, same day: the README used "cube" without defining it; the boundary section now
defines it at first use -- the hypercube the two sum-checks run over, its side the committed
total (`m = 2^s` here, upstream's `|Z|` there) -- so "equal cubes" and "the cubes follow"
read on their own.
