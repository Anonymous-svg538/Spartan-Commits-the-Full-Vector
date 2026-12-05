# Batch 3: the protocol runs on Hyrax

Situation: `protocol` still ran on `pcs::toy`, whose opening carries the whole vector -- 32 MiB at `m = 2^20`. The
Hyrax module was complete and unused. This is the change that wires it in.

## What changed

| Piece | Before | After |
|---|---|---|
| `Pp` | `toy::Params` | `hyrax::Params`, `setup(m)` |
| Step 1 | `toy::commit(pp, z, blind)` | `hyrax::commit(pp, z)` -- no blinding in v1, so no blind is drawn |
| Steps 12-13 | `toy::eval_prove(pp, z, blind, ry)` shipping the vector | `hyrax::eval_prove(pp, z, ry, t)` shipping `log2(cols)` rounds of 128 B |
| `Proof` | one point + `(m+1)` field elements | `rows` points + two evaluation proofs |
| Prefix check | exact comparison of the opened prefix | a second evaluation at a point with zeroed leading coordinates |

## The prefix check is what stops being exact

The verifier never sees `Z`, so "the first `|io| + 1` entries are `(io, 1)`" has to become something an evaluation
can decide. Two facts make that possible:

1. `eq~(r, e_i)` factorizes over coordinates, so setting a coordinate of `r` to zero gives every index with that bit
   set weight `1 - 0 = 0`. Zeroing the leading `log m - k` coordinates therefore zeroes every index outside the block
   `[0, 2^k)`.
2. The public part of `Z` is a *prefix*, so it is a block only when its length is a power of two.

Hence the new layout rule -- `|io| + 1` must be a power of two, padded with zeros -- enforced in `Instance::new`. Both
fixtures already satisfied it (`num_io = 1`). The check itself is `Z~(0..., r) ==` the extension of `(io, 1)` at the
same point, and a wrong prefix now passes with probability at most `k/|F|` (`k = log2(|io| + 1)`) rather than never.

The first attempt did not encode this: it drew `s` random coordinates and compared against `Z~(r)` including the
witness, which failed the prover's own `debug_assert` immediately -- the witness is not zero, so the two sides could
not agree. That is why the point has zeroed leading coordinates and why the block rule exists.

## Measured

| m | layout | proof | prover (release) |
|---|---|---|---|
| 2^10 | 32 x 32 | 4,756 B | 26 ms |
| 2^14 | 128 x 128 | 9,268 B | 368 ms |
| 2^20 | 1024 x 1024 | 40,100 B (39.2 KiB) | 22.5 s |

Against the toy's 33.5 MB at `2^20`, and inside the paper's 48 KB. The prover is about 5x the paper's 4.5 s: `msm` is
the naive constant-time loop, and that trade was recorded earlier as a decision not to take silently (switching to
`VartimeMultiscalarMul` would pass every functional test while dropping the side-channel property). Batch 4 owns that
number.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | `Pp`, step 1, steps 12-13, the prefix evaluation, `public_block_point`, `public_block_at`, `eq_at_index`, verify's shape guards |
| `src/proof.rs` | `commitment` is a `hyrax::Commitment`; `opening` replaced by `eval` and `prefix`; layout and parser rewritten |
| `src/pcs/hyrax.rs` | `shape_of` is public (the parser derives `rows`/`cols` from `s`); `LABEL` is public (the absorption test names it); module header |
| `src/pcs/mod.rs`, `src/lib.rs` | say which scheme the protocol runs on now |
| `src/r1cs.rs` | the public block must be a power of two (`Instance::new` at first; `Shape::public_block_bits` since 2026-12-02) |
| `tests/roundtrip.rs` | the byte-length identity, term by term |
| `tests/tamper.rs` | the commitment tamper builds a Hyrax commitment of the right width |
| `docs/divergences.md` | entry 1's `Replaces` and `Cost` fields |

## Gates

`cargo fmt --check` clean, `cargo clippy --all-targets -- -D warnings` 0, `cargo doc --no-deps` 0 warnings,
111 unit + 2 encoding + 3 roundtrip + 5 tamper tests green, `scripts/mutate.py` 27/27 killed after two of its
patterns were retargeted at the new code:

| mutation | now kills |
|---|---|
| `cur.take(rows * POINT_BYTES)` -> `cur.take(POINT_BYTES)` | `proof::tests::to_bytes_reproduces_the_bytes_it_parsed` |
| `public_block(...).enumerate()` -> `.enumerate().skip(1)` | `protocol::tests::the_public_block_point_selects_the_block` |

The second one is the mutation that matters: dropping the first public entry from the check leaves the check
sound-looking and would have survived every test before this batch, because the old exact comparison lived in
`verify` and no test built a proof whose committed prefix disagreed with the verifier's statement.

## The block's extension is not `Z~`'s value

The doc on `public_block_at` first read as though `(io, 1)` decided what `Z` evaluates to. It does not: `Z~` sums
every entry, so the witness contributes too. What the function computes is the extension of the *block* alone, and
the two agree only where the witness terms vanish:

```
eq~(0, e) = e*0 + (1-e)*(1-0) = 1 - e
```

a zero coordinate kills every vertex whose bit there is set. All indices outside `[0, num_io + 1)` have such a bit
among the leading `log m - k` coordinates, so a point that is zero there makes the witness part drop out -- which is
exactly what `public_block_point` constructs, and the reason the public part has to be an aligned block.

Three things now hold the distinction in place:

| | what it pins |
|---|---|
| doc | the block's extension, not `Z~`; the agreement is a property of the point |
| `debug_assert` in `public_block_at` | the leading coordinates are zero -- misuse would otherwise surface as an honest proof failing |
| `the_public_block_point_selects_the_block` | `eq_at_index` equals `eq_evals` vertex by vertex; `Z~ = block extension` at the check's point; they differ once a leading coordinate is nonzero |

## What the paper does instead

Spartan prints the mechanism (p.20, the paragraph above the protocol box and step 15 inside it):

> WLOG, assume `|w| = |io| + 1`. Thus, by the closed form expression of multilinear polynomial
> evaluations, `Z(ry) = (1 - ry[0]) * w(ry[1..]) + ry[0] * (io,1)(ry[1..])`

with step 1 committing only `w`, step 12 sending `v = w(ry[1..])`, and step 15 combining that with the
verifier's own `(io,1)(ry[1..])`.

So the paper does solve the same problem -- merge a known half with an unknown one at a random point -- but
arithmetically, because the public half is *not* in the commitment. Three consequences:

| | paper | this crate |
|---|---|---|
| where the public part lives | outside the commitment | inside it |
| how the two halves meet | closed form, selector `ry[0]` random | second evaluation, leading coordinates zeroed |
| what `|io| + 1` must be | exactly `m/2` (the WLOG forces it, so also a power of two) | any power of two (weaker) |
| proof cost of the seam | none | one extra evaluation, 1,280 B at `m = 2^20` |

Nothing in the paper corresponds to `public_block_point` or the block rule: they exist because committing all of `Z`
takes away the free recombination of step 15. `public_block_at` is the counterpart of the `(io,1)(ry[1..])`
term -- the same number, computed the same way, but now it has to be *proved* against the commitment instead of
being read off.

## Which constraint is which

Two different requirements are easy to conflate, and only one of them came from the paper:

| constraint | who needs it | what it is for |
|---|---|---|
| `|w| = |io| + 1`, i.e. the public half is `m/2` | the paper | so that one random bit `ry[0]` selects between the halves, and the closed form holds |
| `|io| + 1` is a power of two, `|w|` unconstrained | this crate | so that a point with zeroed leading coordinates selects the public block in one evaluation |

The second says nothing about `|w|`: `Instance::z` asserts `|w| = m - |io| - 1` exactly and pads nothing, and
`Shape::is_consistent` only asks that `m` be a power of two. Both fixtures violate the paper's assumption by a
wide margin:

| instance | `m` | `|io|` | `|io| + 1` | `|w|` | paper's `|w|` |
|---|---|---|---|---|---|
| `two_mul_instance` | 8 | 1 | 2 | 6 | would have to be 2 |
| `chain_instance(2, 1024)` | 1024 | 1 | 2 | 1022 | would have to be 2 |

So the closed form is not merely "not used": it could not hold on any instance this crate has ever been tested
with. If someone did pick `|io| + 1 = m/2`, the check would still work -- it would just spend half the cube on
public entries.

Later, 2026-12-02: the `Pp` wrapper this note introduced was deleted -- the paper's `pp` is `PC.Setup`'s
output with nothing added. See `docs/notes/2026-12-02-pp-was-only-params.md`.

## The block's formula, written for the wrong vector (2026-12-02)

`public_block_at`'s doc opened with `sum_i Z_i * eq~(r, e_i)` "over the block". Two things were off: the
summand is not `Z_i` -- the function reads `public_block(inst)`, the instance's `(io, 1)`, and never touches
the commitment -- and "over the block" left the bound to prose three paragraphs below.

Now: `sum_{i < num_io + 1} (io,1)_i * eq~(r, e_i)`, with one sentence saying the summands are the block's own
entries and that they agree with `Z`'s only when the block is right -- which is the question the check asks.

While there, the doc had three paragraphs saying "no commitment is involved" and two saying the cost is
`O(num_io * log m)`; merged, so the bound appears once, in the paragraph that explains the formula.

## The assert's justification, cut back (also 2026-12-02)

The comment above `public_block_at`'s `debug_assert!` said the precondition was "asserted rather than left to the
type". There is no type to leave it to: the parameter is `r: &[F]`, and "zero on the leading coordinates" is not
expressible in that signature. The sentence before it already said what goes wrong, so the clause was restating it.

Rewritten to three facts: the precondition, where callers' points come from (`public_block_point`), and the symptom
off the precondition. Also promoted from `debug_assert!` to `assert!`: the check is `log m` comparisons against a
function that costs `O(num_io * log m)`, which is the crate's own line between a check that ships and one that does
not.

