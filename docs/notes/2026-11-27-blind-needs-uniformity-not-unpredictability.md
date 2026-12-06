# A blind needs uniformity, not "unpredictability"

Situation: `random_blind`'s doc said the factor only has to keep the commitment from being a
deterministic function of the message, and that "its distribution matters less than its
unpredictability". That puts the two properties in the wrong order.

The hierarchy is one-way:

    uniform  =>  pseudorandom (indistinguishable)  =>  unpredictable (next-bit)

Neither arrow reverses. A PRG's output is unpredictable and not uniform; a value uniform on a small
set the adversary cannot locate is unpredictable and statistically far from uniform.

(The function itself went away in the 2026-12-01 Hyrax wiring -- the wire format no longer carries a
blind factor; this note's reasoning is about what a blind must be, which survives the function.)

For a Pedersen blind, what decides hiding is the distribution of the commitment `C = sum v_i G_i + b H`:

| distribution of `b` | property obtained |
|---|---|
| uniform over `F` | perfect hiding: `C` is uniform over the group, independent of the message |
| pseudorandom | computational hiding: indistinguishable from the above |
| merely unguessable (e.g. uniform on a small set) | no hiding: the two message distributions are far apart statistically |

So "distribution matters less than unpredictability" inverts the standard: for hiding it is exactly
the distribution that carries the argument, and unguessability is the weaker notion that does not
support it.

Decision: the doc now says what is true of this scheme and what the uniform draw is for.

- On the current scheme nothing is hiding (see `docs/zk-gap.md`), so the blind contributes to no
  security property; soundness does not depend on it, and its only visible effect is that the same
  vector does not always commit to the same point.
- It is still drawn uniformly from the field, because a hiding version needs precisely that: uniform
  `b` makes `C` uniform over the group. Drawing it well now means the ZK version does not have to
  change this code path.

The draw is `F::from_wide` over 64 bytes of OS entropy, so the reduction's bias is about `2^-262` --
the uniformity is not nominal.
