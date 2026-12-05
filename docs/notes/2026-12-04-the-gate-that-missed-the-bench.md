# The gate that missed the bench

Changing the round message from `ell + 1` samples to `ell` broke `benches/sumcheck.rs`, which asserted the old
count. Every check this crate was run through stayed green:

- `cargo test` does not compile benches at all -- `--all-targets` would, but the daily command does not pass it;
- `cargo clippy --all-targets -- -D warnings`, which *was* run, does compile them -- and a runtime `assert_eq!`
  between two values computed at run time is not something the compiler can see;
- `cargo fmt --check` does not care.

So the failure only appeared the first time somebody ran `cargo bench`, which is exactly the command nobody runs
after editing `src/`.

## The fix

`scripts/check.py`, one command, in the order that fails fastest:

| step | what it catches | time |
|---|---|---|
| `fmt --check` | formatting | 0.1 s |
| `clippy --all-targets -D warnings` | lints in benches, tests, examples too | 0.2 s |
| `doc --no-deps` | broken intra-doc links | 1.1 s |
| `test` | unit + integration tests | 8.2 s |
| `bench` | **benches actually run**: their assertions are part of the contract | 6.2 s |

`--full` adds the `2^20` measurement, the mutation test, the differential layer and its same-machine timing
test: 132.8 s total.

The bench step is the point. A bench that only measures is a benchmark; a bench that asserts is a test, and this
one asserts that a round message carries `ell` samples -- a property the wire format depends on. Running the
benches costs 6 s, which is cheaper than the class of bug it removes.

## The red check

Restore the stale assertion (`G_DEGREE + 1`) and run `python scripts/check.py`: the bench step fails, the report
names it ("a bench panicked -- they carry assertions about sample counts and message sizes, and `cargo test` never
compiles them"), and the exit code is 1. Both benches were restored afterwards.

## What this says about the "gate" idea

A gate is only as good as the set of commands in it, and the set grows by accident. The failure mode here was not
"a test was wrong" but "nothing was responsible for this file". Writing the list into a script is what makes the
question askable: `python scripts/check.py --list` prints every step and what a failure in it means, so the next
target added to the crate -- an example, a fuzz target -- raises the question of whether it belongs.
