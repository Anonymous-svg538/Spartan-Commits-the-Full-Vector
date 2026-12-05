# What belongs in the opening comment of `prove_on` and `verify`

Situation: both functions opened with a one-line summary -- `prove_on` said it exists for tests, `verify`
said "Steps 1-18" -- and everything else lived inline. Two questions kept coming back while reading the
code: which of the paper's steps have no line of their own, and where the drawing of `r_x` went. Neither
is answerable at the line where the question arises, because both are facts about the whole function.

Rule adopted: the opening comment carries what is true of the whole function; inline comments carry why
one line is written the way it is.

| In the opening (`///`) | Inline (`//`) |
|---|---|
| which steps have a line here | what this line does |
| which steps have none, and why | why this order, at this point |
| invariants that hold from first line to last | local consequences (e.g. what a guard protects) |
| what the caller supplies, what is deliberately not an argument | |

Applied:

- `prove`: "Steps 1-13 on the prover's side; steps 14-18 are the verifier's alone."
- `prove_on`: lines for 1-2, 5-6, 8-13; no lines for 3 (constants), 4 (`r_x` drawn one coordinate at a
  time inside step 5) and 14-18; the standing invariant that the statement is absorbed first and message
  `i` before challenge `i`.
- `verify`: lines for 2, 5, 7-11, 12-14, 15-18; step 6 arrives as `v_abc`; the two guards that run
  before step 2 belong to no step, and only a memory-built `Proof` can trip them.

Why not leave it to the module header: the header describes the protocol as a whole, and a reader who is
looking at one function reads its `///`, not the top of the file. Why not inline: a fact like "step 4 is
inside step 5" has no single line it belongs to.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | docs of `prove`, `prove_on`, `verify` |
