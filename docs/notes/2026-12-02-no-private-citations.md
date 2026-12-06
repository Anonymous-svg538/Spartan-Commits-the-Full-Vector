# A comment that cites a file the reader cannot open

Situation: `tests/numbers.rs` opened with "Thresholds are the paper's values with the 2x tolerance of plan §7".
"Plan" is `SPARTAN_PLAN.md`, the private handoff document kept outside the repository (next to it, in
Chinese). A
reader of this crate cannot resolve that reference at all -- the sentence is jargon, not documentation.

The same citation had leaked into three more shipped places: `docs/divergences.md` entry 1 ("plan §0 and §14"),
entry 3 twice ("the 2x tolerance of plan §7", "plan §7 and §9.3 item 9"), and `README.md` ("the 2^20 numbers of
plan section 7").

The rule

**A file inside the repository may only cite files inside the repository.** The plan is where decisions are
recorded and argued; the repository is what a reader has. Everything the plan says about acceptance has an in-repo
home:

| the plan says | the repository answers |
|---|---|
| §7 the four layers and the thresholds | `docs/acceptance.md` |
| §9.3 / §15 decisions, why a divergence exists | `docs/divergences.md` |
| §15 per-batch file lists | the batch's own note under `docs/notes/` |
| measured sizes | `tests/numbers.rs`, `benches/snark.rs` |

`docs/notes/` is the exception, in one direction only: it is an internal diary whose older entries cite the plan,
and history is not rewritten. New notes point at in-repo files for anything a reader would need.

## What the fix turned up

`docs/acceptance.md` states its own rule for published numbers -- N >= 5 runs, median and spread, plus toolchain,
CPU model and single-threaded confirmation -- and `tests/numbers.rs` was measuring once. Fixing the citation meant
reading the file being cited, which is how the contradiction surfaced. The test now runs five times and prints
median, range and the environment it can see; layer 4 carries the measured row and the pinned toolchain.

## Files touched

| File | Change |
|---|---|
| `tests/numbers.rs` | citation replaced; five runs with median and range; environment line |
| `docs/divergences.md` | three plan references replaced with in-repo ones; measured numbers refreshed |
| `docs/acceptance.md` | layer 4 gains a measured column, the exact command and the environment line |
| `README.md` | "plan section 7" -> `docs/acceptance.md` layer 4; the measured row refreshed |
