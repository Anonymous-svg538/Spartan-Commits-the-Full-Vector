# The measurement test that survives the editor's button

The smoke-run pattern that `tests/numbers.rs` got on 2026-12-04 (recorded in
`2026-12-04-the-measurement-that-only-means-something-in-release.md`) was a fix for one file. On
2026-12-05 `difftest/tests/boundary.rs` wrote the same mistake again -- `if cfg!(debug_assertions) {
panic!("run this under --release") }` -- and the editor's button red-crossed in 0.02 s again, reading
as "this test is broken" rather than "this build is wrong". A mistake that survives one fix and
returns in a second file is a missing rule, not a missing patch, so the decision moved out of the
code and into the documents both files are read against.

What landed:

- `docs/acceptance.md` gains the section "A measurement test has to survive the editor's button",
  with the three-row table -- run the full size (never finishes), panic (red cross, measured twice:
  `tests/numbers.rs` and `difftest/tests/boundary.rs`), measure a smaller size with one run and say
  so (the only acceptable answer). The rule in one line: **shrink and label, never refuse**. A
  refusal is correct about the measurement and wrong about the person reading it.
- `scripts/check.py`'s module doc names that section, so the gate and the rule read each other.
- `difftest/tests/boundary.rs` itself: shrinking the size is not enough on its own -- at `2^12` it
  still needed 57 s, so it runs at `2^10` with a single run (7.6 s) and labels the output.
- The skill's `references/measurement-and-comment-traps.md` §5 records the trigger command (the
  editor's lens passes `--include-ignored --exact` and not `--release`) and the size-and-runs lesson.

The distinction that makes the numbers case different from the two ratio cases is in the 12-04 note;
this one is the second occurrence that promoted it to a repository rule.

## Files touched

| File | Change |
|---|---|
| `docs/acceptance.md` | new section, the three-row table |
| `scripts/check.py` | module doc names the section |
| `difftest/tests/boundary.rs` | debug form: `2^10`, one run, labelled; release unchanged |
| `references/measurement-and-comment-traps.md` (skill) | §5: trigger command, 57 s -> 7.6 s lesson |
