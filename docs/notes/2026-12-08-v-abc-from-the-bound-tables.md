# Reading `v_abc` from sum-check #1's bound tables: 96 MiB and three passes saved

`docs/notes/2026-12-03-the-intermediates-that-were-recomputed.md` eliminated a duplicate `mac_vecs` call in
`prove_on` by computing `(az, bz, cz)` once and handing `az.clone(), bz.clone(), cz.clone()` to
`g_summand_tables`, recording the cost as a necessary trade: "the sum-check destroys its tables, so reuse
needs copies rather than borrowing."

What sum-check #1 binds those three tables *into* is the exact triple step 6 needs next.

## Symptom

At `m = 2^20`, `prove_on_with` (`src/protocol.rs`) cloned all three `2^20`-entry product tables
(`3 * 2^20 * 32 B = 96 MiB`) before sum-check #1, kept the originals alive across the first round's peak, and
then ran three `O(m)` inner products (`mle::eval_tables(&az, &eq_x)`, `&bz`, `&cz`) at step 6:

```bash
/usr/bin/time -l cargo test --release --test numbers -- --ignored --nocapture
```

At `29a30cd` (`rustc 1.98.0`, Apple M5, `macos/aarch64`, single-threaded, `-C target-cpu=native`), five runs:
prover median `3,524 ms` `[3,519, 3,546]`, maximum resident set size `825,917,440 B` (`787.7 MiB`).

## Cause

`mle::bind` fixes the leading cube variable of a table to a scalar challenge (`out[i] = (1 - r) * p[i] + r * p[i + half]`).
Repeating that across all `s` coordinates of `r_x = (r_1, ..., r_s)` leaves a one-element table whose lone entry
is `mle::eval(&table, &r_x)` (`mle::tests::binding_every_variable_reaches_the_value_at_the_point` already pins
this identity).

Sum-check #1 runs over `ProductSum::with_common(vec![eq_tau], vec![az, bz], vec![cz])` and binds every factor to
`r_x[0], ..., r_x[s - 1]`. When `run_prover` returns, `sum`'s `plus` and `minus` tables have length 1 and
already hold `[(Az)~(r_x)]`, `[(Bz)~(r_x)]`, and `[(Cz)~(r_x)]` -- i.e. `v_A`, `v_B`, and `v_C`. Neither the
three `96 MiB` clones before step 5 nor the three `mle::eval_tables` passes (nor building `eq~(r_x, .)` at
step 6) were doing new work.

## Conclusion and guard

- `ProductSum::bound_factors(&self) -> (Vec<F>, Vec<F>, Vec<F>)` (`src/sumcheck.rs`) asserts `self.len() == 1`
  and returns the bound scalars of `(common, plus, minus)`.
- `prove_on_with` (`src/protocol.rs`) moves `az, bz, cz` directly into `g_summand_tables`, reads `v_abc` off
  `sum.bound_factors()` at step 6, and defers `eq~(r_x, .)` to step 11 (`m_summand`).
- Proof bytes are unchanged to the bit (`tests/golden.rs` digests untouched).
- Guards: `sumcheck::tests::bound_factors_equals_evaluating_each_factor_at_the_challenges`,
  `bound_factors_refuses_an_unbound_summand`, `mle::tests::eval_matches_brute_force` (direct check on
  `eval_tables`), and mutant #39 in `scripts/mutate.py` (swapping `v_A` and `v_B` when reading `plus_at_rx`,
  which step 7's symmetric `v_A * v_B` product would miss and step 9's linear combination catches: 39/39 killed).

Measured at `m = 2^20` on the same machine and toolchain (`rustc 1.98.0`, Apple M5, `macos/aarch64`,
single-threaded, `-C target-cpu=native`, `/usr/bin/time -l cargo test --release --test numbers -- --ignored --nocapture`,
2026-12-08 UTC+8):

| metric (`m = 2^20`, N = 5) | before (`29a30cd`) | after | delta |
|---|---|---|---|
| prover median `[min, max]` | `3,524 ms` `[3,519, 3,546]` | **`3,489 ms`** `[3,485, 3,493]` | `-35 ms` |
| verifier median `[min, max]` | `205 ms` `[203, 206]` | `205 ms` `[204, 207]` | unchanged |
| proof size | `38,820 B` | `38,820 B` | unchanged |
| peak RSS (`/usr/bin/time -l`) | `825,917,440 B` (`787.7 MiB`) | **`724,828,160 B`** (`691.3 MiB`) | **`-96.4 MiB` (`-12.2%`)** |

The `96.4 MiB` drop matches the three `32 MiB` (`3 * 2^20 * 32 B = 96.0 MiB`) clones that are no longer held
alongside the summand during round 1.
