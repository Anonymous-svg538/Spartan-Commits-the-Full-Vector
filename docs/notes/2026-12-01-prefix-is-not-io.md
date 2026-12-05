# `prefix` was three things; the block is one

Situation: four names carried the word "prefix", and none of them said what the object is.

| term | what it is | length |
|---|---|---|
| `io` | the public input | `num_io` |
| the public block | `Z`'s leading entries `(io, 1)` | `num_io + 1` |

The extra entry is the constant `1`, which is why the power-of-two rule sits on `num_io + 1` rather than on
`num_io`. Two senses were being served by one word: *content* is `(io, 1)`; *position* is "the front of `Z`", which
is what lets a point with zeroed leading coordinates select it. "Prefix" also collides with the string sense ("every
input is length-prefixed" in `transcript`), and it is not the paper's word.

The suggested alternative was a literal name such as `io_1`. Rejected: it encodes content into an identifier that
reads like a numbered variable (`io_0`, `io_1`, ...) and still does not say the role -- the object is "the public
part of `Z`", not "io plus one".

What the rename settled on, one word per job:

| before | after |
|---|---|
| `io_prefix(inst)` | `public_block(inst)` -- the entries `(io, 1)` |
| `public_prefix_at(inst, r)` | `public_block_at(inst, r)` -- their extension at `r` |
| `prefix_point(inst, t)` | `public_block_point(inst, t)` -- the point that selects them |
| `labels::PREFIX = "prefix"` | `labels::PUBLIC_BLOCK = "public_block"` |
| `Proof::prefix` | `Proof::public_block` |
| `the_prefix_point_selects_the_public_block` | `the_public_block_point_selects_the_block` |

"Prefix" now appears only where it describes position in a sentence, and "block" only where it describes the aligned
unit an evaluation can select. The `Instance::new` comment keeps both on purpose: `eq~` selects subcubes, not
arbitrary prefixes, which is exactly why the public entries have to be a power-of-two block.

Changing the label string changes every challenge derived after it, so any captured proof would stop verifying.
None exist in the repository; all proofs in the tests are generated in the same run.

One lesson about the mutation gate: `scripts/mutate.py` stores each mutation as a pattern/replacement *pair*.
Renaming the function updated the pattern but left the replacement naming a symbol that no longer existed, and the
script reported `compile error` -- not `killed`, not `stale`. Both strings have to move together.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | the five renames, plus comments that said "prefix check" |
| `src/proof.rs` | field `prefix` -> `public_block`, layout comment |
| `src/pcs/hyrax.rs` | one header sentence |
| `scripts/mutate.py` | the prefix-check mutation, both strings |
| `docs/divergences.md`, plan §9.3 / §16, `docs/notes/2026-12-01-hyrax-wiring.md` | the identifiers they cite |

The field these names belong to changed again on 2026-12-02 -- see
`docs/notes/2026-12-02-public-eval-field.md`.
