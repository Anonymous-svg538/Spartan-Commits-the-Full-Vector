# `opening_bytes` sizes its buffer before writing

Situation: every byte-assembling helper in `protocol` allocates once at the size it is about to
write -- `shape_bytes` with 24, `fields_bytes` with `values.len() * 32`, `Proof::to_bytes` with
`byte_len()`. `opening_bytes` did not: it took `fields_bytes(values)`, which comes back with
`len == capacity`, and then appended the blind with `extend`.

Cost: that append exceeds the capacity, so the `Vec` reallocates and copies everything it holds. At
`m = 2^20` the opening is 32 MiB. `opening_bytes` has two call sites -- `prove` absorbs the opening
it built, `verify` absorbs the opening it received -- so both sides of one proof pay that copy.

Fix: `Vec::with_capacity(opening.len() * 32)`, then push the values and the blind. `Opening::len`
already counts the blind, so the capacity is exact; `fields_bytes` stays as it is for the callers
that pass bare slices.

Naming: the first version of that comment said "appending the blind to it". Bare `the blind` is
ambiguous in this crate -- it can be read as the blinding generator (`Params::h`, which used to be
called `Params.blind`), as the local `blind` in `prove_with`, or as "the last element". It now says
"the blinding factor (one field element, the last thing written)", which names the value and its
position.

Why it was easy to miss: the helper is two lines and reads naturally -- "the values as bytes, plus
the blind". The neighbours' preallocation is a convention, not something the compiler asks for, so
nothing failed; the cost only shows up on the largest instance.

(`opening_bytes` itself went away in the 2026-12-01 Hyrax wiring, when the wire format stopped
carrying a toy opening; the rule survives in the remaining byte-assembly helpers.)
