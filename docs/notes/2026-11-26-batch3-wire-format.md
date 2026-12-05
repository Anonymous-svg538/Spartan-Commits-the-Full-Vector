# Batch 3: the absorption order and the wire format

Two decisions the protocol wiring depends on. Both are cheap to fix now and expensive to change
after the tests exist.

Dates: started on 2026-11-25, while the wiring was being written; revised on 2026-11-26 with checked
arithmetic in the length guards (an overflow that a 13.8 KB input could turn into a panic),
`byte_len` counting the sample counts each message actually carries, the note on `Reader::take`'s
lifetime, and the `at` -> `cur` rename. The filename follows the day the note reached its current
form.

## The absorption order

The rule from `transcript`: a challenge may be drawn only after everything it must bind has been
absorbed. Reading the protocol box (p. 20) in that light gives one order:

| # | Absorbed | Label | Step | Why here |
|---|---|---|---|---|
| 1 | `num_vars`, `num_io`, `num_nonzeros`, each as `u64` LE | `shape` | before 1 | the statement's type; without it a proof could be replayed against a differently sized instance |
| 2 | `io` | `io` | before 1 | the statement itself |
| 3 | the commitment `C` | `commit` | after 1 | must be in before `tau` exists, or P could choose `w` after seeing `tau` |
| 4 | `tau`, `s` draws | `tau` | 2 | — |
| 5 | per round `i`: every sample of `g_i`, **then** one draw | `sc1` | 5 | the draw is round `i`'s challenge, so `r_x[i]` exists only after `g_i` is fixed |
| 6 | `v_A`, `v_B`, `v_C` | `v_abc` | 6 | must precede `r_A, r_B, r_C`, else P picks the values after seeing the weights that combine them |
| 7 | `r_A`, `r_B`, `r_C` | `r_A`, `r_B`, `r_C` | 8 | — |
| 8 | per round `i`: every sample of `h_i`, **then** one draw | `sc2` | 11 | the draw is round `i`'s challenge, so `r_y[i]` exists only after `h_i` is fixed |
| 9 | `v_Z` | `v_Z` | 12 | before the opening, so the opening cannot be chosen to match `v_Z` after the fact |
| 10 | the opening: the vector and the blinding factor | `open` | 14 | last |

### Why `r_x` are not drawn in one block

The protocol box (p. 20) lists `r_x` as one vector of `s` elements sampled at step 4, and an
interactive reader takes that at face value. Under Fiat-Shamir it must be read as *the vector formed
by the `s` challenges of the sum-check*, each drawn after its own round message. Drawing all `s`
first and absorbing the messages afterwards is not sound, and the break is small enough to write
down:

1. the prover fixes `g_1` with `g_1(0) + g_1(1) = 0`;
2. with every `r_i` already known, it builds `g_2, ..., g_s` so that the chain is consistent;
3. at the last round it has `ell` free coefficients and one constraint
   (`g_s(0) + g_s(1) = ` the previous claim), so it can set the final value to any target it likes
   -- in particular to the true `f(r)`, which it can compute because it knows `f`.

The verifier then sees a consistent chain ending at the right oracle value and accepts a false
claim. Interleaving removes the freedom: at the moment `g_i` is fixed, `r_i` does not exist.

This is why `sumcheck::prove` takes `coins` up front and the protocol layer does *not* use it for the
proof: that signature is the interactive form (the challenges are given), and a transcript-derived
proof needs the round-by-round loop instead.

### Three more details that are not obvious

- **One label, many draws.** `tau`, `r_x` and `r_y` are `s` field elements each, drawn with `s`
  calls under one label. That is sound only because `challenge` folds each result back into the
  state; the `s` draws are distinct even though the label repeats. A single call returning a vector
  would have to invent a vector-to-field reduction, which is where bias enters.
- **The shape is absorbed as three `u64`s, not as `Debug` output.** `Debug` is not a stable
  encoding; a shape that prints differently in two Rust versions would change every challenge.
- **`sc1` and `sc2` are prefixes, not per-round labels.** Per-round labels (`sc1#3`) would also
  work; one label keeps the list short. What matters is that the two sum-checks cannot be confused,
  which the two distinct labels give.

Order of absorption and order of *derivation* are not independent: `v_abc` must be absorbed before
`r_A/r_B/r_C` are drawn, so the prover cannot re-choose `v_A, v_B, v_C` after learning the weights.
This is the step where a naive implementation transposing two lines stays green on every test and
loses soundness.

## What landed, and what the tests pin

`protocol::{encode, prove, verify}` run the protocol end to end; `proof::Proof` carries it and
parses its own bytes. Nine unit tests and eight integration tests cover it:

| Test | Pins |
|---|---|
| `an_honest_proof_verifies` | the loop closes on a witness that satisfies the instance |
| `a_wrong_witness_is_refused` | the prover refuses instead of producing a proof of a false statement |
| `a_proof_survives_the_wire_format` | `to_bytes` -> `from_bytes` -> verify, and `byte_len` equals the real length |
| `a_tampered_v_abc_is_rejected` | the step-7 identity |
| `a_tampered_rounds_g_is_rejected` | the sum-check chain |
| `a_tampered_commitment_is_rejected` | step 1 vs the opening |
| `a_tampered_opening_is_rejected` | the binding property of the commitment |
| `the_same_proof_under_a_different_io_is_rejected` | the public-prefix check |
| `the_absorption_order_is_the_declared_one` | the table above, label by label and kind by kind |
| `tests/roundtrip.rs` (3) | 2^10 chain instance: accept, refuse, byte-stable round trip |
| `tests/tamper.rs` (5) | the five classes, plus the parser's degree bound |

A third finding, from reading `to_bytes` against `byte_len`: the counter used the protocol's sample
sizes (`G_DEGREE + 1`, `M_DEGREE + 1`) while the writer writes `samples().len()`, so for a proof
assembled in memory with one sample too many the two disagreed (556 predicted, 588 written). The
counter now sums the actual lengths, because its contract is to predict `to_bytes` -- the protocol's
sizes are enforced by the parser and the verifier, not assumed by the counter. Test:
`byte_len_predicts_to_bytes_for_any_sample_count`, whose comment now states the invariant directly --
*`byte_len` counts each message's actual samples, not the protocol's `ell + 1`; add one sample here and
both sides grow by 32 bytes* -- instead of describing it from the side. Measured at `m = 2^10`:
35,284 -> 35,316.

Three guard messages exist for the opening's length, one per failure, and they name different
things on purpose: `"round count too large: 2^s does not fit this platform's usize"` (the shift is
out of range -- `s >= 64` here, `s >= 32` on a 32-bit target; measured), `"the opened vector is too
large for this platform"` (`2^s` exists but `(2^s + 1) * 32` overflows), and `"proof is truncated"`
(the bytes are short). The first names the round count although what it protects is the opening,
because `s` is the input that is wrong.

Two parse tests asserted `is_err()` where every other one in the file asserted the variant. That is a
weaker claim than it looks: `is_err()` also passes when the parser rejects for an unrelated reason --
a `RoundCountMismatch` where the test means "trailing bytes are refused" would go unnoticed. Both now
assert `matches!(…, Err(SpartanError::ProofMalformed { .. }))`, which names the class of failure and
still ignores the `reason` string (prose, and platform-dependent). Checked that the tighter form has
teeth: temporarily making that branch return `RoundCountMismatch` turns `rejects_trailing_bytes` red;
restoring it turns the suite green.

`SpartanError::malformed` lives in `errors.rs` with the type, not in the parser where it is used.
The move exposed a Rust fact worth writing down: **an inherent associated function cannot be
imported** -- `use Type::f` fails with "no `f` in `Type`" for both structs and enums, unlike a free
function -- so the nine call sites in `proof` spell `SpartanError::malformed(...)` out. That reads
better than the bare `malformed(...)` it replaced: at the point of use it says this is a protocol
error, not a local failure.

Naming inside the parser's own tests: the fixture that builds an example `Proof` was called
`sample()`, which in this file already means one evaluation of a round polynomial (`samples()`); it is
`minimal_proof()` now. Its two closures were `g` and `m` -- `m` is the instance size everywhere else in
the crate -- and are `round_g` / `round_m`, named after the lists they fill. Both are the same rule as
`blind`/`h`, `values`/`gens` and `at`/`cur`: one name, one object, at one level.

The round-trip tests only covered one direction -- `Proof -> bytes -> Proof` -- which leaves the other
open: a parser that accepted some representation and an encoder that normalised it on the way out
would hash one byte string on the prover's side and another on the verifier's, with the values still
equal.

The first attempt at the second direction was `to_bytes(from_bytes(proof.to_bytes())) == proof.to_bytes()`,
which is circular: the input was already in the encoder's image, so it could only show the pair agrees
with itself. `to_bytes_reproduces_the_bytes_it_parsed` builds the byte string by hand instead --
`s` in `1..=3`, a real generator as the commitment, and field values the fixtures never use -- and
asserts that parsing and re-encoding gives those exact bytes back. It sits with `minimal_proof` at the
top of the test module rather than next to its only caller: items in a Rust module are visible in any
order, so placement is readability only, and the two fixtures read better together than interleaved
with tests.

The module headline said "The proof as it crosses the wire: the fields, and the byte format that
carries them". Two things read wrong: `the fields` is the same finite-field trap again, and the
sentence puts the struct's members on the wire, when what crosses is bytes. It now names the module's
two subjects directly -- the struct, and the format that carries it between a prover and a verifier
that do not share memory -- leaving the paragraph below to enumerate the members, which it already
did.

"The format is written by hand rather than derived" left "the format" unbound, which can be read as the
proof format or the protocol rather than the encoding. It now says the encoding, and says where it
lives: `to_bytes` and `from_bytes`, as opposed to a `#[derive(Serialize)]` on the struct. The last
sentence gained the reason the derive is worse here -- the per-rules could only be exercised through a
whole struct, not one at a time.

`Proof`'s own doc said "The fields are public so that tests can construct a proof with one component
altered; the verifier checks every field it reads" -- two `field`s for struct members, in the module
where `field` means `F`. What it says now: every member is public, exposing them costs nothing
because `verify` trusts none of them, each member enters an equation `verify` evaluates, and a forged
component makes one of those equations fail. The rest of the paragraph names what the type does
guarantee -- canonical field elements, decodable points, message lengths the degree bound allows --
and credits `from_bytes` with it.

The first attempt at that paragraph swapped `fields` for `members` but kept the old explanation,
"`verify` consumes every one of them in an identity it checks", which a reader cannot picture: a
member is not consumed into an equation, it takes part in one.

Three siblings went with the rename: `take`'s "sequence of borrowed fields" -> "borrowed components",
`Shape`'s "One field" -> "One member", and `SpartanError::malformed`'s "name the variant and its
field" -> "fill in its payload". Where the struct is the immediate subject -- "the two fields are
different kinds of thing" in `Opening`, `params.h`'s "not this field" -- the word stays: it is the
correct Rust term there and nothing nearby mentions the finite field.

`byte_len`'s doc opened with its summary line twice, one blank line apart -- a leftover from rewriting the
paragraphs below it. The duplicate is gone; the summary is stated once and the rest explains `fixed`,
the round term and the opening term.

The paragraph explaining why the round term counts actual samples said it hypothetically: "counting them
here would make this function disagree with `to_bytes` for a proof assembled in memory with the wrong
number of samples, and this function's contract is to predict `to_bytes` exactly". Three clauses to say
one thing, and the last repeated what the first implies. It now states the two facts in order -- the
round term counts what the messages hold because that is what `to_bytes` writes; the counts the
protocol demands are enforced by `from_bytes` and `verify`, so policing them is not this function's
job.

Two comments above the opening guards argued with themselves. The first explained a message choice
before explaining the guard: "The message therefore names the round count even though what the value
protects is the opening: `s` is the input that is wrong" -- `what the value protects` has no referent,
and the sentence runs backwards. It now says what `m` is, when `checked_shl` fails, and why the
message names `s` (that is the number a forged header got wrong). The second claimed "the same reason
as the round guard" for something else entirely -- a multiply overflow -- and now states its own
threshold: `(m + 1) * 32` overflows at `s = 59` on a 64-bit target, before the shift stops at 64.

The note on the two sample-count failures read "too few is `RoundPolyMalformed` (a message that does
not pin down any polynomial of the bound's degree)" -- "of the bound's degree" and "any polynomial"
say the same thing twice, and neither says why the two errors are separate. The rule now names the
difference: too many samples is a claim of a degree the protocol refuses, too few points cannot
determine a polynomial of that degree at all, because `degree + 1` is the minimum. `errors.rs` said the
same thing less clearly ("does not pin down the polynomial the prover is committing to") and now says
the message cannot say which polynomial of that degree is meant.

`take`'s doc promised a capability nothing uses: the slice borrows the input "which is what lets a
sequence of borrowed components be parsed without copying each one out", and the next sentence
admitted that every call site consumes it at once. It now says what the borrow is, that nothing relies
on keeping it, and that the named lifetime is there to say which borrow is meant rather than to satisfy
the compiler.

That test had an unproven half. Its comment said `verify` rejects a round count that disagrees with
`log m`, but nothing checked it: the test only asserted that the parser accepts. The shape is forced,
too, and worth recording -- `s` is derived from the number of round messages, so an eight-entry opening
with two rounds is `trailing bytes`, not a longer opening. Three rounds and eight entries is the only
self-consistent shape. The verifier's half now lives at its own layer:
`protocol::tests::a_proof_with_more_rounds_than_the_instance_is_refused` builds an honest proof, adds a
round to both lists, grows the opening to `2^(s+1)`, checks that it still parses, and then that
`verify` answers `RoundCountMismatch`. The parse test's comment points at it.

`a_longer_round_list_parses_but_is_not_the_instance` was then deleted, not kept as a pair with the new
protocol test. Everything it asserted already existed: a three-round proof parses (the hand-built
byte test covers `s` in `1..=3`, `roundtrips` covers the fixture's `s = 2`, and the protocol test parses
a four-round one), the opening length follows from `s` (the same inputs), and the layering it was named
after is stated in the module header -- "`s` is carried rather than derived so that parsing needs no
instance" -- with the verifier's half now proven by the protocol test. A test that repeats an assertion
makes the suite look broader than it is.

The label module cited the paper for Merlin as "printed p. 31", which is off by one. The text layer
puts "To implement the Fiat-Shamir transform [55], we use merlin [2]" *after* the page-footer line
that ends page 31, so it is on printed p. 32 -- §8 starts on p. 31 and runs over. Checked the
convention against a known anchor (Figure 3 sits between the footers of pp. 12 and 13, and the paper's
own reference says p. 13). The same off-by-one sat in `PAPER_REF` for both `protocol` and `transcript`,
in the transcript note quoting Merlin, and in the note quoting §9.1's "|io| = 10" sentence; all now say
p. 32, or pp. 31-32 where the section as a whole is meant. `docs/scope.md`'s "§8, printed p. 31" stays:
the sentence it cites ("about 8,000 lines of Rust") really is on p. 31. The wording also changed: the
paper does not tell implementers to use Merlin, it reports that its own implementation does.

See `2026-11-27-sumcheck1-label-comment.md` for the `SUMCHECK1` label comment, written the next day.

Two comments said "assembled field by field", which in this crate reads as "one field element at a
time" -- `field` is the finite field everywhere else. Both now name what they mean: the parser test's
helper is assembled "segment by segment" (with the section list spelled out), and the verifier's guard
for an inconsistent opening is reachable only by a `Proof` "built by hand instead of parsed", with
`Proof`'s public *members* rather than "fields".

Honest about its strength: with every component canonical the parser's accepted set equals the
encoder's image, so this test cannot fail while `Proof -> bytes -> Proof` passes. It becomes decisive
the moment the parser accepts something the encoder does not emit -- which is exactly the change it is
there to stop.

Two comments in the parser's tests were rewritten to carry their reason instead of their conclusion:

- `a_longer_round_list_parses_but_is_not_the_instance` said only "three rounds parses; rejecting it is
  the verifier's job", which invites the question it was meant to answer. It now states the one check
  the parser *can* make -- the opening must carry `2^s` entries, so three rounds needs eight -- that
  this proof supplies them, and that `verify` owns the disagreement with `log m`. The second comment
  about `2^3` entries went away with it.
- `rejects_noncanonical_field_element` filled 32 bytes with `0xff` without saying why that value is
  guaranteed invalid. It now does: `2^256 - 1` is about sixteen times the field order, so it fails
  `value < ell` outright. A random fill is canonical one time in sixteen (measured 6.22% over 200,000
  draws), and `0x00` is the zero element and parses -- so a test whose input is only *probably*
  invalid would be checking something else.

Two earlier mistakes came out of writing it, both worth remembering:

1. **`Matrix::eval(tx, ty)` takes the two points, not their evaluation tables.** Passing tables
   compiles, runs, and silently computes the evaluation of a table *as if it were a point*, which
   shows up only as a failed final comparison. The verifier now passes `(r_x, r_y)`.
2. **`ProductSum::value()` is the sum of the *remaining* table**, and asserts every variable is
   bound; before the first round there is no such table. The claim a summand starts from is
   `round_sum(0) + round_sum(1)`, which is what `cube_sum` computes.

## Saying the divergence in the code

The commitment here covers all of `Z`, where the paper commits the witness and recombines with the
closed form of step 15. A reader comparing `protocol.rs` against the box on p. 20 meets that
difference immediately, so it is stated where it is met, in the paper's own vocabulary:

| Place | What it says |
|---|---|
| module docs | the assumption, the closed form, what honouring the assumption costs (`m = 2|w|`), the fact that the paper's own evaluation does not satisfy it, what we do instead, and what the replacement check is |
| step 12 in `prove` | the paper reports `w~(r_y[1..])`; here the reported value is `Z~(r_y)` and whether there is a step 15 |
| prefix check in `verify` | this check *stands in for* step 15 |
| `Proof::commitment` | covers the whole `Z`, not the witness only |

Two wording rules, both learned from the earlier passes over this project:

- **No internal labels.** "Plan A / Plan B" mean nothing to anyone who did not sit in the decision;
  the comment says "the paper's assumption `|w| = |io| + 1`" and "the commitment covers all of `Z`"
  instead.
- **State the cost, not only the benefit.** Each spot that describes the divergence also says what
  breaks if the compensating check is dropped (a prover could commit to `io'` and prove that
  statement), so the note cannot be read as "we skipped something for speed".

## Deriving `m` from `s` needed checked arithmetic

Removing the opening's length prefix made `m` a derived value, `1 << s`, read off a header that
arrives from whoever sent the proof. The guard against over-allocation then became

```rust
if at.remaining() < (m + 1) * SCALAR_BYTES { ... }
```

which overflows for `s` near 59: `(2^59 + 1) * 32` is just past `u64::MAX`. Measured on a 13,852-byte
input whose header claims `s = 59`:

| Build | Result |
|---|---|
| debug | `panicked at src/proof.rs: attempt to multiply with overflow` |
| release | `ProofMalformed { "proof is truncated" }` -- by luck, because the wrapped product was tiny |

A debug build is what a reviewer runs, so a 14 KB input could take the verifier down. Both guards now
use checked arithmetic (`checked_add` / `checked_mul`), and the round-list guard does too: its
`count * (4 + expected * 32)` has the same shape, with `count` also arriving from the wire. Tests:
`a_header_whose_length_check_would_overflow_is_rejected` and the earlier
`a_header_claiming_more_rounds_than_the_bytes_hold_is_rejected`. One mutation covers it (`parse:
unchecked multiply in the opening guard`).

The lesson generalises past this file: **a guard written to prevent a huge allocation must not itself
overflow**, because the value it guards against is attacker-chosen.

Both guards now say that in that order: what is rejected, why it has to be rejected *before* the
allocation, and why the multiply is checked -- "a claimed billion rounds would reserve gigabytes for a
proof that carries a few kilobytes", "a plain `*` would panic in debug or wrap in release, turning the
guard into a pass". The earlier version stated the mechanism first and left the reader to work out
what goes wrong; a guard comment is read by whoever is about to weaken it.

## The proof

```rust
pub struct Proof {
    commitment: toy::Commitment,   // 32 B
    rounds_g: Vec<RoundPoly>,      // s polynomials, each G_DEGREE + 1 = 4 samples
    v_abc: [F; 3],                 // 3 x 32 B
    rounds_m: Vec<RoundPoly>,      // s polynomials, each M_DEGREE + 1 = 3 samples
    v_z: F,                        // 32 B
    opening: toy::Opening,         // (m + 1) x 32 B: the vector, then the blinding factor
}
```

Nothing else travels. The verifier recomputes `tau`, `r_x`, `r_A`, `r_B`, `r_C`, `r_y` from the
transcript, and computes `A/B/C` at `(r_x, r_y)` itself, so no matrix data is in the proof.

## The wire format

Hand-rolled rather than `serde`: the parse path has to reject specific byte patterns
(`oversized_round_polynomial_is_rejected` constructs a round polynomial with `ell + 2` samples), and
that is easier to state and test byte by byte than to express through a derive.

All integers little-endian, all field elements 32 bytes in the canonical form `F::to_bytes` writes,
all commitments 32 bytes.

```
u32   s                      number of rounds in each sum-check
32    commitment
s x { u32 n, n x 32 }        sum-check #1: n must be exactly G_DEGREE + 1 = 4
3 x 32                       v_A, v_B, v_C
s x { u32 n, n x 32 }        sum-check #2: n must be exactly M_DEGREE + 1 = 3
32                            v_Z
(2^s + 1) x 32                the opened vector, then the blinding factor
```

The opening has no length prefix. Its vector is one entry per cube vertex, so the count is `2^s` and
the `s` already in the header pins it; a second copy could only disagree with the first. Dropping it
also removed the last way to express an opening of the wrong length: a header of three rounds
*requires* eight entries, because the parser reads exactly that many and then demands the buffer be
finished.

The parser rejects, in this order of cheapness: truncated input, a non-canonical field element, a
sample count outside `[ell + 1, ell + 1]` (so `n > ell + 1` reports `RoundPolyDegreeExceeded`, not a
generic parse error), a round count disagreeing with the two vectors, and trailing bytes. The last
one matters: a proof that parses to fewer bytes than it carries would let a prover append data that
never enters the transcript.

`s` is stored rather than derived so the parse step is decidable on its own; the verifier then
compares it with `log m` from the instance and returns `RoundCountMismatch` if they differ.

`Proof::from_bytes` holds its cursor in a local called `cur`, not `at`: `at` is the reader's *offset
field*, and using one name for the object and the number it advances is the same collision the project
already removed elsewhere (`blind` for both a generator and a scalar, `values` for both the parameters
and the committed vector). One name, one object. `read_rounds` took the same parameter name and was
renamed with it, so `at` now means "byte offset" everywhere: the field, and two test locals that index
into a `Vec<u8>`.

`Reader::take` returns `&'a [u8]` -- the input's lifetime, not the cursor's -- so a caller may keep
the slice while reading on. Measured: every current call site consumes it immediately (`u32` decodes
it, `f` copies 32 bytes into a field element), and the elided `&[u8]` compiles too, so the lifetime
is a statement rather than a requirement. It stays because `Reader` exists to parse without copying,
and the signature is where that is visible; the doc on `take` says as much.

`Proof::byte_len` splits the total into three terms. The first was called `head` until it was noticed
that one of its five parts -- the opening's length prefix -- sits at the *end* of the proof, so the
name promised a position it did not have; it is `fixed` now, with the five parts listed in its doc.
The other two terms are the round messages and the opening, and the opening term uses
`Opening::len`, which counts the blinding factor.

## Sizes

At `m = 2^20`, `s = 20`:

| Part | Bytes |
|---|---|
| `s`, commitment, `v_abc`, `v_z` | 4 + 32 + 96 + 32 = 164 |
| round polynomials, counts included | 20 x (4 + 4 x 32) + 20 x (4 + 3 x 32) = 4,640 |
| opening | (2^20 + 1) x 32 ≈ 33.5 MB |
| **total** | **≈ 33.56 MB** |

That is the toy's price: `eval_prove` hands over the whole vector, which is what "toy" means. The
paper's 48 KB at this size needs Hyrax (M4); the round polynomials are only ~4.4 KB of the budget,
which is why the 48 KB figure is a statement about the commitment, not about the sum-checks.

Correction, 2026-12-03: the clause "between a prover and a verifier that do not share memory" was wrong
for this crate -- `prove` returns a `Proof` and `verify` borrows it, both in one process, and no code path
here needs the bytes. The module headline now says what the format is for: proof length is a layer-4
acceptance criterion, so the size must belong to the encoding rather than to a struct's in-memory layout,
and the paper's setting is a prover and a verifier exchanging nothing but bytes.
