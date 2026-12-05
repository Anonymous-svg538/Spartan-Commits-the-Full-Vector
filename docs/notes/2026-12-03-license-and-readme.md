# A licence that was declared but not shipped, and a README three milestones out of date

`Cargo.toml` has said `license = "MIT"` since the first commit. The repository had no `LICENSE` file. For a
repository that is meant to be read by strangers, that is not a detail: the declaration is a cargo field, the file
is the grant. Added, with the copyright line the owner chose -- the GitHub handle `Anonymous-svg538` rather than a
legal name.

## The README had drifted

Every claim on it was true at some point:

| claim | reality |
|---|---|
| "running 46 tests" | 123 |
| "ten further tests are `#[ignore]` ... they panic on purpose" | one ignored test, and it measures rather than panics |
| M4 "not started" | M4 done 2026-12-02, with the prover missing its 2x bound |
| "depends on exactly two crates" | three: `curve25519-dalek`, `rand`, `sha3` |

Rewritten rather than patched, because the sections had to be re-ordered anyway: the milestone table now carries
dates, a second table states the four acceptance layers and which of them are open (layer 3 is still a stub), and a
new **What this does not do** section says the five things a reader would otherwise have to infer -- no zero
knowledge, no §6 (so linear verification), no §7/§8, no CLI or instance format, not audited.

The point of that section is not modesty. Each line is a claim the code supports with a number or a file: `O(n)`
verification is 934 ms at `2^20`, the non-ZK part is `docs/zk-gap.md`, the missing §6 is why this is the NIZK tier.
A reader who wants to know whether this crate is usable for their problem needs those limits stated, not buried.

## Files touched

| File | Change |
|---|---|
| `LICENSE` | MIT, `Copyright (c) 2026 Anonymous-svg538` |
| `README.md` | counts, milestone dates, acceptance-layer table, "What this does not do", dependency count, licence pointer |
