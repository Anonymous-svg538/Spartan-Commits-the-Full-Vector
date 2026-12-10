# The commitment goes variable-time, and the bench that said 12x was measuring itself

Revised 2026-12-10: the tables no longer live in `Params` -- `commit` builds them per call, so
`setup` stays cheap enough for the verifier to derive the parameters itself. The "What changed"
paragraph below describes the code as it was until that day. See
`2026-12-10-both-sides-derive-the-parameters.md`.

The decision `docs/divergences.md` entry 3 had left open: whether to keep the constant-time MSM or take the
variable-time one. Taken on 2026-12-03, in favour of variable time, with precomputation over the fixed generators.

## What changed

`group::Precomp` wraps dalek's `VartimeRistrettoPrecomputation`; `Params` owns one built in `setup`, so `commit`
reuses the tables across all 1024 of its row MSMs (0.011 s to build, about 12 MB). `group::msm_precomp` is the call
site. Everything else -- `eval_prove`'s halving rounds, `eval_verify`, `pcs::toy` -- still goes through
`group::msm`, the constant-time Straus, because those either use a suffix of the generator list (which the
precomputation cannot address) or are too small to matter.

## The measurement that had to be redone

The first bench reported the precomputed path at **12.2x** the constant-time one, and that number went into three
documents before `commit` was timed in situ: 6.20 s -> 2.95 s, which is 2.03x, not 12x.

The cause is the scalars. The bench generated them from small counters (`r * cols + j`), so most 4-bit windows were
zero and the variable-time algorithm skipped most of its additions. Regenerated as SHA3 digests -- one per entry, the
density a witness has -- at the real shape:

```
1024 rows x 1024 points
constant-time Straus   6.057 s
vartime + precomputed  2.974 s   2.04x
```

which matches in situ. The rule this leaves: **benchmarking a variable-time algorithm requires inputs of the same
density as the real ones**, or the bench measures its own sparsity. This is the third estimate of the day that came
from the wrong quantity, and the only one that was published before it was checked.

## What it bought

| | before | after |
|---|---|---|
| commitment at `2^20` | 6.20 s | 2.95 s |
| prover, median of five | 10,612 ms (2.36x paper) | **7,187 ms (1.60x paper)** |
| verifier | 594 ms | 587 ms |
| proof | 40,100 B | 40,100 B |
| peak memory | 819 MB | 829 MB |

The prover is inside the 9 s tolerance of `docs/acceptance.md` layer 4 for the first time. Same machine against the
pinned upstream: 7,482 ms against 3,230 ms, 2.3x.

## Why it was acceptable

Not because the constant-time property was worthless, but because of what it was protecting here. This crate's proof
hands the verifier `ell_1 + 1` linear functionals of `w` per round plus three opened values, and repeated proofs
recover `w` (`docs/zk-gap.md`). Constant-time MSM protected those coefficients from an observer who never sees the
proof and only times the prover -- a narrower threat than the artifact's own leakage. Implementing the
zero-knowledge transform (sec. 8) inverts that: with a hiding proof the witness becomes the thing only the timing
could leak, so the entry records constant time as mandatory there, and this change as one to revert.

## Where the prover now spends its time

`commit` 2.95 s (41%), sum-check #1 2.47 s (34%), `v_abc` 0.26 s, sum-check #2 1.13 s, the two evaluation arguments
0.35 s. The sum-check is the largest remaining piece. Its fold allocates a fresh table per factor per round, which
looked like the next thing to attack; it was measured and it is 6% of the fold -- the cost is multiplication at
65 ns each (`docs/notes/2026-12-03-what-the-fold-actually-costs.md`).
