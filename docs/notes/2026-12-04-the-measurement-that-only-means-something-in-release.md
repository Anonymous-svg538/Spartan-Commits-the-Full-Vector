# The measurement that only means something in a release build

`tests/numbers.rs::the_2_20_numbers` prints the row `docs/acceptance.md` layer 4 records. It is `#[ignore]`d, so it
only runs when asked -- and asking for it in a debug build is a trap: one proof at `2^20` takes about eight minutes
unoptimized (the measured `2^15` debug run is 14.9 s, and this is 32 times the work), so its five runs sit there for
over half an hour. libtest's only signal during that time is "has been running for over 60 seconds", which reads as
a hang.

The first fix was to refuse: `if cfg!(debug_assertions) { panic!("run this under --release") }`. That failed
the wrong way round. An editor's "run this test" button runs `cargo test --include-ignored --exact` without
`--release`, so the button produced a red cross and a stack trace in 0.02 s -- which reads as "this test is
broken", not as "this build is wrong". A guard that is correct and unreadable is a guard that gets deleted.

What it does now: in a debug build it runs **once at `2^12`** -- the same code path, three orders of magnitude
smaller, 2.2 s -- prints

```text
smoke run: debug build, m = 2^12, 1 run -- this is not the recorded row.
the row itself needs a release build: `cargo test --release --test numbers -- --ignored --nocapture` (about 25 s).
```

and returns. The assertion that survives is the scale-free one, `byte_len == to_bytes().len()`. A release build
is unchanged: five runs at `2^20`, median and range, about 21 s, and the size bound is checked.

## Why a smoke run here and a smaller size elsewhere

The differential layer's two slow tests do the same thing for a different reason -- they run at a smaller scale in
debug (`2^15`) instead of at full size:

- `proof_size_is_comparable_at_2_16` asserts a *ratio*, which is scale-invariant, so `2^15` in debug tests the
  same property;
- `same_machine_timing_at_2_20` compares two implementations, and the comparison holds at `2^15`;
- this one *reports numbers*. A number from a debug build is not a smaller version of the recorded number, it is a
  different quantity, so there is nothing to gain from letting it run.

That distinction is the rule: **a slow test shrinks in debug when its output is an assertion that survives
scaling** -- and when its output is the artifact itself (a number somebody will quote), it shrinks to a smoke run
and says so, because refusing to run is a red cross on a button that cannot pass `--release`, and a passing
silence would be a lie.

## The stale process, again

The first attempt to verify the guard failed to even link: `LNK1104: cannot open file ...\numbers-0548e38964ad6611.exe`.
The debug run that had prompted the report was still alive -- 160 s of CPU, 2.7 minutes in, holding the binary --
so the linker could not replace it. `Get-Process -Name 'numbers-*' | Stop-Process -Force` cleared it, and the guard
then fired in 0.00 s. This is the second time a killed-but-not-dead test process looked like a build failure
(`docs/notes/2026-12-03-build-layout-housekeeping.md` has the first).
