# Three fixtures, three places; and one doc that still spoke of acceptance layers

Situation: `protocol::tests` had its fixtures scattered -- `violated()` at the top of the module,
`honest_run()` and `chain()` each sitting between tests. The convention this repository settled on for
`proof::tests` (fixtures collected at the top, not parked next to their only caller) was not applied
here.

Two more things came out of moving them:

- `chain`'s doc opened with "Layer 1 of the acceptance list", which is milestone vocabulary -- the kind
  that was supposed to have been removed from `src/` entirely (it belongs to `docs/acceptance.md`, where
  the layers are the subject). It now says what the function checks: each round's endpoints must sum to
  the claim carried in, and the next claim is that message at the challenge.
- `honest_run` had no doc at all. It gets one line: the instance and witness every end-to-end test runs
  on.

Order at the top is `violated`, `honest_run`, `chain`: the two that produce inputs, then the one that
walks a chain of messages.

Why it matters that fixtures sit together: a reader scanning the module needs to know what is a test and
what is a prop. Interleaved fixtures make every test look like it might be one.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | `mod tests`: `honest_run` and `chain` moved up next to `violated`; `chain`'s doc reworded; a doc line on `honest_run` |
