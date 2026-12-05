# Unit vectors pin each weight of `merged_claim`, randomness does not

Situation: `the_merged_claim_matches_a_wrong_triple_only_by_accident` checked the merged claim only at one
fixed `r_abc = (6, 13, 2)`, against the true sum and against a triple with `v_C` off by one. The question
was whether drawing `r_abc` at random would make the test more reliable.

No, for a structural reason: `merged_claim` is a linear form,

    r_A v_A + r_B v_B + r_C v_C

so changing `r_abc` only changes coefficients; there is no branch for a random draw to reach. A seeded draw
reproduces one constant; an unseeded one makes the suite non-reproducible for no gain (and would make the
`1/|F|` collision a flaky failure rather than a fixed one). A fixed triple cannot hide a bug either: if it
did satisfy `r_A d_A + r_B d_B + r_C d_C = 0`, the test would fail loudly, not pass.

What does add information, deterministically: three unit vectors.

| call | expected | what it pins |
|---|---|---|
| `merged_claim([1,0,0], good)` | `good[0]` | `r_A` multiplies `v_A`, once |
| `merged_claim([0,1,0], good)` | `good[1]` | `r_B` multiplies `v_B`, once |
| `merged_claim([0,0,1], good)` | `good[2]` | `r_C` multiplies `v_C`, once |

Together with the two existing assertions this pins the form completely: a dropped term, a transposed
coefficient, or a doubled multiplication fails at the unit vector that isolates it, while the wrong-triple
assertion covers "the combination detects a discrepancy".

Proof the new assertions have teeth: deleting `+ r_abc[2] * values[2]` from `merged_claim` makes the test
fail at the third unit vector (`src/protocol.rs:970`), where before the change the deletion was caught only
by the vaguer "merged differs from truth" comparison.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | three unit-vector assertions in `the_merged_claim_matches_a_wrong_triple_only_by_accident` |
