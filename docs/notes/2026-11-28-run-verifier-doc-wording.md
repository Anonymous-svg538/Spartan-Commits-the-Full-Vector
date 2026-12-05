# "No other source" said who supplies the challenge, not who computes it

Situation: `run_verifier`'s doc ended with

> This walk *is* the derivation -- there is no other source for the challenges, which is the property
> the whole construction rests on.

Read against the code, that invites the objection "but both sides derive the challenges, so which one
is the source?" -- because the sentence opens by talking only about the verifier and then makes a claim
about sources.

The three questions it was mixing:

| question | answer |
|---|---|
| who *supplies* the value of a challenge | nobody: it is a function of the message bytes |
| who *computes* it | both sides: `run_prover` absorbs then draws, `run_verifier` re-walks the received messages |
| what the challenge's *input* is | the transcript prefix -- statement plus the messages absorbed so far. Not a `coins` parameter, not a challenge field in the proof |

Decision: name the mechanism, then what it rules out. The mechanism is the transcript: each message
is absorbed, and the challenge that follows it is `Transcript::challenge` over the prefix absorbed so
far -- one hash chain per sum-check. On top of that: nothing is transmitted, nothing is chosen here,
and both sides run the same walk, which is why they agree.

First version of the rewrite said only "the messages are its only input", which answers "is there a
second source?" but not "what produces the challenge?" -- the reader still had to go to `transcript.rs`
to find out that the answer is a hash of the prefix.

Why it matters that the doc says this: the sentence is the only place in the module that states why the
verifier recomputes instead of reading a challenge out of the proof. Left ambiguous, it reads as a
remark about who is allowed to generate randomness, which is the interactive reading of the protocol
and exactly what Fiat-Shamir replaces.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | `run_verifier` doc only: the two closing sentences replaced; signature and body untouched |

Second revision, same day: naming the mechanism. The rewrite above still had to be extended -- "the
messages are its only input" answers whether a second source exists, not what produces the challenge.
The doc now says the message is absorbed into the transcript and the challenge is
`Transcript::challenge` over the prefix absorbed so far, one hash chain per sum-check. Both revisions
live in this one note because they are the same sentence on the same day.
