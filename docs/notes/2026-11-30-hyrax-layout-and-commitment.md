# Hyrax, first half: layout, `setup`, `commit`, `open`

Dates: 2026-11-29 (written); 2026-11-30 (the two `is_empty` doc comments)

Situation: `pcs/hyrax.rs` was a module header and a `PAPER_REF` constant. The protocol still runs on
`pcs/toy`, whose eval proof hands over the whole vector.

First thing established while reading for this: the Spartan paper does not describe Hyrax. §2.4 gives the
abstract PCS syntax (printed pp. 11-12); §7.2.2 describes PC_SPARK, the *computation commitment* of §6,
which is out of scope; the rest of the paper says "PC choice: Hyrax-PC [103]" and uses it as a black box.
That number is Wahby, Tzialla, Shelat, Thaler and Walfish, "Doubly-efficient zkSNARKs without trusted
setup" (S&P 2018). So the construction has to come from there, and §2.4 only fixes its interface.

What landed:

| part | decision |
|---|---|
| layout | `2^(bits/2)` rows of `2^(bits - bits/2)` entries; the two factors differ by at most two, which is the smallest rectangular split of a power of two |
| `Params` | `cols` generators (one per column, `g_i` in Hyrax) plus the shape; generators are indexed by column, so `cols` of them serve any row count |
| `commit` | one Pedersen commitment per row` -- `rows` group elements, 32 B each; 32 KiB at 2^20 |
| `open` | recompute and compare; nothing is sent because nothing is secret |
| wire form | rows back to back; `from_bytes` rejects an empty input, a length that is not a multiple of 32, and a chunk that is not a canonical point |

No blinding. This build is not zero-knowledge (`docs/zk-gap.md`), so a blinding factor would be a scalar
nobody needs; the §8 transformation is where it belongs. That also makes `open` exact rather than a
hint-based check.

Not here yet: the evaluation protocol. Until `eval_prove` / `eval_verify` exist, `protocol` cannot switch
off `toy`, because steps 12-13 need them.

Tests (9): layout covers the vector and stays square-ish for every length up to 2^20; one element per row;
linearity (`commit(a + b)` equals the componentwise sum of the commitments) -- the property the eval
protocol relies on; distinct vectors do not collide; `open` accepts and rejects; the wire form round-trips;
`from_bytes` rejects malformed input; `setup` and `commit` refuse bad arguments.

## Files touched

| File | Change |
|---|---|
| `src/pcs/hyrax.rs` | layout, `Params`, `Commitment`, `setup`, `commit`, `open`, nine tests |

## Wording, 2026-11-30

Both `is_empty` docs took three passes; each removed one kind of problem, and the last is what stands.

| pass | text | problem |
|---|---|---|
| 1 | "Whether the commitment holds no elements. `commit` cannot produce such a value -- there is at least one row -- but `len` without `is_empty` is a lint, and a parsed commitment should say what it means." | three clauses of self-justification; never says whether an empty commitment is reachable |
| 2 | "Never true: `commit` produces one element per row, and a layout always has at least one row. It exists because `len` without `is_empty` is a clippy lint." | explains the build instead of the type, and "never true" negates the question rather than answering it |
| 3 | "Always false: `commit` emits one element per row, and `from_bytes` rejects an empty input." | none |

`EvalProof::is_empty` ends at "True only for a one-entry vector, whose single column leaves nothing to halve."

Two rules worth keeping from this:

- **Answer the question the name asks.** `is_empty` is a yes/no question; "Always false" is an answer,
  "Never true" and "Whether there are no row commitments" only restate it with a negation the reader has to
  undo.
- **Never explain a method by its linter.** Pass 2 justified the method with the clippy rule that asks for it,
  which is a fact about our build, not about commitments. The domain fact it was standing in for is shorter
  and does more work: no construction path produces an empty commitment.
