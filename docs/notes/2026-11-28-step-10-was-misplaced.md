# Step 10 was labelled in the wrong block, and missing from the docs

Situation: the paper draws `r_y` at step 10, and this code draws it inside step 11 -- the same
arrangement as step 4's `r_x` inside step 5. Three places were wrong about that:

| Place | Said | Truth |
|---|---|---|
| `verify_on` | `// Steps 8-10.` above `r_abc` and `merged` | that block is steps 8 and 9; `r_y` is drawn by the `run_verifier` call below it |
| `prove_on` | `// Step 11: sum-check #2, whose challenges are r_y.` | true, but never says `r_y` is step 10's draw |
| both opening docs | explained step 4 only | step 10 is the same case, and was absent |

Decision:

- `verify_on`'s label is `Steps 8-9: the three weights and the merged claim they build.`
- `prove_on`'s doc now names both folded draws: "steps 4 and 10 draw `r_x` and `r_y` one coordinate at a
  time inside steps 5 and 11 respectively".
- `verify`'s doc lists the steps without a line as "1, 3, 4 and 10", and its range is now
  "2, 5, 7-9, 11, 12-14 and 15-18" instead of "7-11" -- the earlier range implied step 10 had a line.

Why this matters more than a label: a reader who trusts `// Steps 8-10` will look for `r_y` in that block
and conclude it is missing, then look for it in the proof, where it correctly never appears (challenges
are derived, not transmitted).

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | one inline label in `verify_on`; the opening docs of `prove_on` and `verify` |
