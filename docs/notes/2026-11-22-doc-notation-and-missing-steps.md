# Doc conventions: paper notation, missing steps, and which form the protocol is

Date: 2026-11-22

Three things that came out of reading `sumcheck.rs` with the paper at hand. They are about
comments and diagrams, not about code, but they decide what a reader believes the code does:
notation that the paper does not use, protocol steps that are missing without saying so, and a
protocol form that the code claims to be but is not.

## Use the paper's notation, and map it to the parameter names

Earlier drafts of the `sumcheck` docs used `e_{i-1}`, `e_0` and `e_mu` for the running claim.
None of those appear in the paper: Figure 3 (printed p. 13) writes a single `e`, started at `T`
and overwritten each round with `g_i(r_i)`. The docs now say that, in words:

```
g_i(0) + g_i(1) = e, where `e` starts as `T` and is replaced by g_i(r_i) each round
```

The same rule cuts the other way for the final point: `p(r_1, ..., r_mu)` is the paper's
notation and stays, but a reader holding the code needs to know that those coordinates are the
entries of `coins`. So the sentence carries both: the formula, and "the point being `coins`".

The rule, in one line: keep the paper's symbols, and wherever a symbol meets an argument name,
say which is which. Do not invent a new symbol (`e_mu`, `e_{i-1}`) to avoid a sentence.

## Say when a step is missing, and who owns it

`sumcheck::verify` deliberately stops before the protocol's last step: confirming that the claim
it ends with equals `p(r_1, ..., r_mu)`. The doc now says so explicitly, rather than only noting
that a value is returned:

```
The last step of the protocol is missing here on purpose: ... in the paper that is the final
round's single oracle query to `g`. This crate has no oracle, so `verify` stops one step earlier
and returns the claim; comparing it is the caller's job (`protocol` does it once the commitment
layer exists). A caller that drops the returned value has verified nothing.
```

A function that returns a claim instead of a verdict invites being called `verify(...)?` and
ignored. Naming the missing step, its owner, and the consequence is the only defence a doc
comment can offer. The obligation itself is written into `SPARTAN_PLAN.md` section 14 ("the
final comparison is closed in `protocol`, no oracle parameter is added to `sumcheck`"), so a
later implementer cannot quietly move it back.

## Say which form of the protocol the code is

Three shapes get conflated because they exchange the same messages:

| Form | Where the challenges come from | Who can cheat |
|---|---|---|
| Interactive | the verifier samples each `r_i` after seeing the message it challenges | nobody |
| Caller-supplied coins (this crate today) | the caller passes every `r_i` in at once | a prover that also chooses the coins can pick them after deciding what to send |
| Fiat-Shamir (M3) | derived by hashing the messages absorbed so far | nobody |

The module doc used to say "this is the interactive protocol". That was wrong twice: no message
exchange happens (`prove` computes every round in one call), and the coins are arguments rather
than verifier randomness. It now says challenges are parameters, not coin flips; that this is
enough to test completeness but not soundness; that binding them to a transcript is a separate
layer; and that nothing produced here is a proof yet.

The single-call shape is worth separating from the defect. Computing all messages in one call is
not what breaks soundness -- a one-directional execution of an interactive protocol has exactly
that shape. What breaks it is that the challenges are not determined by the messages, so the
prover can choose them with hindsight. That is why `transcript` is the first thing M3 adds: it
replaces `coins: &[F]` with values derived from the absorbed transcript, and only then does
"compute every message in one call" mean "non-interactive".

## Files touched by these rules

| File | Change |
|---|---|
| `src/sumcheck.rs` | module header, `prove` doc and `verify` doc: `e` only; the point named as `coins`; the missing last step stated, with its owner and the consequence of dropping the value; the challenges paragraph now says what the code is (caller-supplied coins), not that it is interactive |
| `src/protocol.rs` | the challenges paragraph: they will come from the transcript once it exists; today they are parameters, so this is the message sequence, not yet a proof system |
| `src/errors.rs` | `RoundCheckFailed` doc: `g_i(0) + g_i(1) = e`, with `e` described as the claim carried in from the previous round |
| `docs/acceptance.md` | same notation fix in the acceptance list |
