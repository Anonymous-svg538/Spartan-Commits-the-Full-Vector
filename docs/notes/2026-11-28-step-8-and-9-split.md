# Steps 8 and 9 were labelled by one comment

Situation: `prove_on` labelled its steps one per comment -- step 1, 2, 5, 6, 11, 12 -- except one
line that carried two:

    // Step 8: the small weights, then step 9's merged claim.

`merged_claim(r_abc, v_abc)` is step 9 on its own: `T_2 = r_A v_A + r_B v_B + r_C v_C`, the claim
sum-check #2 starts from (Lemma 5.1, printed p. 19). Reading the merged line, the second step looks
like part of the first, and a reader checking the code against the paper's box has to split it by hand.

Decision: one comment per step, as everywhere else in the function. Step 8 names the three weights it
draws; step 9 names the claim and cites Lemma 5.1.

Why it is worth a note rather than a silent edit: the rest of the file is a readable transcript of the
protocol box, and its value is that the paper's numbering can be followed line by line. One merged line
is enough to make a reader wonder whether steps were dropped between 8 and 11.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | one comment split into two, above `r_abc` and `merged` |

Follow-up on the same line: "the three weights" said what they are used for but not where they come
from, and the obvious word -- "random" -- is wrong here. In the non-interactive protocol nothing is
sampled: `r_A`, `r_B`, `r_C` are derived from the transcript, and the fact that carries soundness is
the order, not the randomness. They are drawn only after `v_abc` has been absorbed, so a prover cannot
pick the three claimed evaluations with the weights already in hand. The comment now says both.

Second wording of the same line: "that order is what stops the prover from choosing the claims below
with the weights in hand" pointed at the wrong direction -- `v_A, v_B, v_C` are above this line in the
source, not below -- and left the mechanism implicit. What it means is a linear-algebra fact: if the
prover knew `r_A, r_B, r_C` first, it could pick three claims satisfying
`r_A v_A + r_B v_B + r_C v_C = T_2` for any `T_2` it liked, one equation with three unknowns. Deriving
the weights only after `v_abc` is absorbed is what makes that impossible, and it is the independence
Lemma 5.1 uses.
