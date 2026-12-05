# A comment cited a test that had been deleted

Situation: `a_proof_with_more_rounds_than_the_instance_is_refused` opened with

> The other half of `proof::tests::a_longer_round_list_parses_but_is_not_the_instance`: ...

That test was deleted the day it was paired with this one -- its three claims were each already covered
elsewhere, so keeping it only duplicated assertions. The comment kept pointing at it, which is worse than
no reference: a reader who follows it finds nothing, and has to decide whether the name was wrong, the
test was lost, or the claim is unverified.

Decision: the comment now states the fact the deleted test was demonstrating -- the parser accepts any
self-consistent `s` (its only check is `2^s` opening entries, and it has no `log m`), while `verify`
refuses the extra round before anything else runs. The claim survives; the pointer does not.

Checked the rest of the crate for the same rot:

- `grep -rn "tests::" src/` returns no hits, so no source comment names a test that might be gone.
- `docs/acceptance.md` names nine tests; all nine exist (`python` over `fn` names in `src/` and
  `tests/`).

Rule worth keeping: when a test is deleted, grep for its name in `src/` and `docs/` in the same pass --
deleting the function is not the whole edit.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | comment above `a_proof_with_more_rounds_than_the_instance_is_refused` |
