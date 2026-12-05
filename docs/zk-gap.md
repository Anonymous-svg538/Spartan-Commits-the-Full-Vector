# What v1 is missing: zero-knowledge leakage points and insertion points

The v1 artifact is **not zero-knowledge**. This file records what is missing, where it
plugs in and what it costs — it is itself part of the application material (it answers
the JD's "reasoning about soundness" and "a view on where that works and where it does
not").

## Three leakage points

| Location | What leaks | Why it is recoverable |
|---|---|---|
| each round of sum-check #1, `g_i(X)` | linear functionals of `w` (`ell_1 + 1` samples each) | the `mu_1 = log m` message sets are jointly solvable for `w` |
| step 12, `w(r_y[1..])` | one linear equation in `w` | same, a few observations suffice |
| steps 14/17, `Z(r_y)` and `v` | linear functionals of `w` | same |

(To be confirmed empirically once the protocol runs: place two proofs side by side and
check whether `w` can be solved for. That is an executable test, not a guess.)

## Two insertion points

| Insertion point | What it covers | Paper location |
|---|---|---|
| a **hiding** PCS (Definitions 2.12 / 2.13) | the opening phase does not reveal the committed vector | §2.4, [103] |
| the **zk transformation** of the message layer | per-round blinding plus four sub-protocols (dot product / equality / product / knowledge) | §5.2, §8 |

## Cost (to be measured)

- one dot-product proof per round of each invocation: mu_1 + mu_2 extra;
- three equality/product protocols;
- the commitment layer moves from "binding" to "binding + hiding" (Pedersen with
  blinding).

Paper §8: this overhead is "small", because Spartan runs only two sum-check
invocations (Hyrax runs one per layer of a layered circuit).

## Wording discipline

Say only this:

> Implemented the **non-zero-knowledge core** of a sum-check-based zkSNARK (R1CS
> encoding, both sum-check invocations, a polynomial commitment scheme, Fiat-Shamir),
> and can name the three places where zero-knowledge is added and what each costs.

Do not say "I implemented a zero-knowledge proof system".
