# The 2^16 size test was a 217-second hang under the default profile

`cargo test` defaults to the dev profile, and so does every editor test runner. Measured both ways, one test:

```
release   proof_size_is_comparable_at_2_16 ... ok         finished in 2.57 s
debug     proof_size_is_comparable_at_2_16 has been running for over 60 seconds
          proof_size_is_comparable_at_2_16 ... ok         finished in 217.10 s
```

A factor of 85, from unoptimized field arithmetic: the test builds two proofs over `2^16` constraints, ours and
the reference's. Nothing in the output says "this is slow because it is unoptimized" -- libtest's only signal is
that one line after sixty seconds -- so the honest reading of the first minute is "hung".

## The guard, and why it fails instead of skipping

```rust
assert!(!cfg!(debug_assertions),
        "run this under --release: unoptimized it takes about 217 s, not 2.6 s");
```

Three options were available, and two of them lie:

| option | outcome |
|---|---|
| leave it | 3.5 minutes of silence, then a pass; the reader learns nothing about why |
| skip silently in debug | a green suite that checked nothing -- the worst of the three |
| fail immediately with the number | one line, before any work, naming the flag and the cost |

`cfg!(debug_assertions)` is the signal for "built without optimization", which is exactly the condition the
runtime depends on. It is not a perfect proxy -- a custom profile could enable debug assertions with optimization,
or disable them without -- but it is the signal the toolchain gives, and the message states the measured cost so a
surprising case is still legible.

## What it costs

The debug suite is now red on purpose: 3 passed, 1 failed, 1 ignored, in 1.08 s. That is the intended state, and
both the module comment and `docs/acceptance.md` say so, so that a red run in a debug build reads as "wrong
profile" rather than "broken test". The alternative -- a suite that is green in a profile where the test cannot
finish -- is how a project ends up trusting a test that never ran.

## Also fixed while here

The README-style "about 40 s and roughly 1 GB" description of the ignored timing test was estimated, not measured.
Peak working set for that test is 866 MB and wall time 41.8 s (polled every 100 ms from PowerShell), and both the
`#[ignore]` string and the section banner now carry the measured value.

Correction, later on 2026-12-03: the guard is gone and the test runs in debug builds again. The rewrites that
followed this note (variable-time commitment, the refusal check, the field) took the $2^{16}$ proof work from 91 s
to 59 s unoptimized -- 27 s of it this crate's, 33 s the reference's -- which is still over libtest's 60-second
warning, so the debug build now runs the same assertion at $2^{15}$ (33 s) and release keeps $2^{16}$ for the
recorded figure. The measurement that mattered here was the split: no amount of work on this crate's side would
have brought $2^{16}$ in debug under a minute, because a third of it is the reference implementation's.
