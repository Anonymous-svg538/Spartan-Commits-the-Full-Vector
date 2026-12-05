# The first differential test: three edits that made its assertions say what they mean

`accept_reject_agrees_with_reference` is the item-1 test: the same circuit, built in both layouts, must be
accepted by both implementations and, in its broken form, rejected by both. Three things were wrong with how it
said that.

## The negative case only compared a utility function

It asserted `!is_sat(...)` for upstream and `Err(InstanceUnsatisfied)` for this crate, then stopped. So the
positive case ran both provers and verifiers, while the negative case ran one prover and one predicate -- not
symmetric, and the claim "both refuse" rested on different kinds of evidence on each side.

Reading upstream settled whether its prover could be run on a false statement: it can. The `assert!(is_sat)` lines
in `r1csproof.rs` are inside upstream's own tests, not in `R1CSProof::prove`, so `prove` writes a proof for an
unsatisfiable instance and the rejection comes from `verify`. Both sides now run their full protocol on the
negative case, and the difference in route is the interesting part:

| | satisfiable | unsatisfiable |
|---|---|---|
| this crate | `prove` ok -> `verify` accepts | `prove` refuses with `InstanceUnsatisfied` |
| upstream | `prove` ok -> `verify` accepts | `prove` ok -> `verify` rejects |

## Three magic numbers stood in for one relation

`io = 7`, `w0 = 3` and the call sites' `circuit(21)` / `circuit(22)` encoded `3 * 7 = 21` three times, in two
files' worth of places, with the multiplication left to the reader. They are now `const IO`, `const W0`, and
`satisfiable_w1() = W0 * IO`, with the calls written as `circuit(satisfiable_w1())` and
`circuit(satisfiable_w1() + 1)`. The negative case now reads as "one more than the satisfying value" instead of a
number that has to be recognised as 22.

## The `is_sat` calls read like comparisons

Both were phrased as claims about upstream ("upstream must call the instance satisfiable"). They are not
comparisons; they are preconditions on the fixture. Without them, a wrong fixture and a wrong implementation fail
identically -- both show up as a verifier returning an error -- and the failure cannot be attributed after the
fact. The comments now say that, and the messages say what the verdicts below would be worth if the fixture were
wrong. The same device appears in the timing test (`the proof must verify before its time means anything`).

## What was deliberately not changed

The battery stays at the predicate level. A protocol-level battery was measured at 995 ms for 168 iterations with
`NIZKGens` rebuilt each time, which is affordable, but it would ask the same question the battery already asks --
whether the two sides agree on the column map -- while testing a smaller slice of what varies: at `m = 8` the
message shapes do not depend on the values. Protocol-level coverage is tests 1 and 4's job.
