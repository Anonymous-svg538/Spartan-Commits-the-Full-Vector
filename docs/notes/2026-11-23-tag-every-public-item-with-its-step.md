# Tag every public item with its step

The module header lists the 18 steps, but a reader who lands on `merged_claim` in rustdoc sees the
item, not the header, and has to search the list to find that it belongs to step 9. Every public
item in `protocol` now opens with the step it serves -- `Step 5: ...`, `Step 9: ...`, `Step 11,
verifier side: ...` -- the module's API list names the step on each line, and each test says which
step it checks.

The constants are steps too: `G_DEGREE` is step 3's `l_1` and `M_DEGREE` is step 9's `l_2`. The
bound is fixed before its sum-check starts, not derived from the polynomial, so the doc says so
rather than describing only what the polynomial looks like.

A wrong label is cheap to catch (`merged_claim` tagged "step 11" contradicts the box on p. 20 the
moment anyone compares), which is the point: the tag is a claim about the paper that can be false.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | module API list with a step per line; `G_DEGREE` = step 3's `l_1`, `M_DEGREE` = step 9's `l_2`; each `pub fn` opens with its step and side; each test names the step it checks |
