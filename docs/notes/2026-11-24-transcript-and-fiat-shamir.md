# The Fiat–Shamir transcript

Batch 2 of the commitment work. Before this, challenges were parameters a caller passed in; after
it, they are derived from a hash of everything absorbed so far. The wiring -- which values go in,
and when -- is deliberately not here: that is protocol knowledge and belongs to `protocol`.

## Why a hash, and why it must depend on the whole prefix

In an interactive protocol the verifier samples each challenge after seeing the message it
challenges. Non-interactive means nobody is online to do that, so the challenge has to be fixed by
the prover itself. If the prover could pick it freely, special soundness stops helping: for a fixed
commitment at most one challenge is answerable, so a prover that chooses the challenge can always
answer it. Hashing the prefix restores the ordering -- to know the challenge, the prover must first
fix the messages -- at the cost of assuming the hash behaves like a random oracle.

## Mechanics

`Sha3_512`, because `F::from_wide` needs 64 bytes: a 32-byte digest leaves a bias of about
`2^-127.6` on a 253-bit field, while 64 bytes give `2^-262.5` (derivation in
`2026-11-17-hash-to-field-bias.md`).

Every absorption writes, in order: a separator byte, the label length as `u64`, the label, the data
length as `u64`, then the data. No single piece of that is decoration:

- the separator keeps an absorption distinguishable from a challenge request;
- the label makes the role part of the state, so the same bytes in two roles do not collide;
- the lengths make the stream parseable, so data cannot spell out the next message's header.

`challenge` clones the state, appends the challenge byte and its label, finalizes to 64 bytes,
reduces with `F::from_wide`, and then folds those bytes back into the running state -- without the
fold, two rounds asking for `"r"` with nothing in between would receive the same scalar.

## What the tests had to be told

Nine tests cover determinism, message/label/order sensitivity, domain separation, the fold-back,
and canonicality of the output. The interesting one is the length prefix: the first version of the
test compared `absorb("p", "ab") + absorb("q", "c")` against `absorb("p", "a") + absorb("q", "bc")`,
which differs with or without the data length, because the label lengths already differ. The
mutation that drops the data-length prefix survived it.

The collision only exists when one message's data spells out the *next* message's header: with the
header being a separator, an eight-byte length of 1, and a one-byte label, that is a ten-byte
payload. The test now absorbs exactly those ten bytes and compares against absorbing the empty
string under `"a"` and then the empty string under `"b"`. With the length prefix in place the two
streams differ at the length field; without it they are byte-identical.

## Labels are ours, not the paper's

The paper delegates Fiat–Shamir: "To implement the Fiat-Shamir transform [55], we use merlin [2]"
(§8, printed p. 32). Role separation therefore comes from transcript engineering, not from the
paper's text. Ours are plain strings at the call site today, which has one real risk: a typo merges
two roles into one derivation context with no compile-time complaint. When `protocol` starts
absorbing, they should become constants in one module, so that the set of roles is reviewable and a
typo is a compile error.

## Absorb samples, not coefficients

The module header listed "every round-polynomial coefficient", but round messages are sent in
point-value form -- `ell + 1` evaluations, paper Figure 3 line 10 -- and that is what crosses the
wire. The two carry the same information for a polynomial of degree at most `ell`, so the binding
strength is identical; the transcript must still bind the representation the verifier actually
receives. Fixed in `transcript.rs`, and the same wording in `acceptance.md` and `zk-gap.md`.

## Three separators, not two

The fold-back of a derived challenge started life as `absorb("challenge", &wide)`, which reused the
callers' label namespace for an internal action. It is now its own byte:

| Input kind | Separator |
|---|---|
| an absorbed message | `0x01`, then length-prefixed label and data |
| a challenge request | `0x02`, then length-prefixed label |
| the fold-back of a challenge | `0x03`, then the 64 bytes |

Honest about what this buys: no black-box test can tell `0x03` from `0x01` here, because the fold's
data is a hash output the prover cannot predict, so a message can never actually spell it. What the
change removes is a *structural* overlap -- two roles whose encodings differ only in data -- which is
the kind of thing that becomes exploitable later, after someone adds a message that happens to be
shaped like a challenge. It is recorded as hardening, not as a fix that a test validates.

The one test added alongside (`naming_a_message_challenge_does_not_make_it_one`) passes under both
designs, for the same reason; it documents the intent rather than detecting the difference.

### A mutation that was not a mutation

The first attempt at the "no fold" mutation replaced only `self.state.update(wide);` with a no-op
and left `self.state.update([FOLD]);` in place. The state still advanced by one byte per challenge,
so two rounds with the same label still differed and the mutation *survived* -- correctly, because
it was not a mutation of behaviour. The pattern now spans both lines. Worth remembering when a
mutation survives: before strengthening a test, check that the mutation actually removes the
behaviour.

## Files touched

| File | Change |
|---|---|
| `src/transcript.rs` | `Transcript` with `new` / `absorb` / `absorb_field` / `absorb_point` / `challenge`; 9 tests |
| `Cargo.toml`, `Cargo.lock` | dependency `sha3 = "0.10"` |
| `scripts/mutate.py` | three mutations: dropped data length, no fold-back (pattern covers both fold lines), dropped domain separator |
| `docs/acceptance.md`, `docs/zk-gap.md` | "coefficients" -> "samples" where the wire format is meant |
