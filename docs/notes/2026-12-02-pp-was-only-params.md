# `Pp` held the commitment parameters and nothing else

Situation: `protocol` wrapped the commitment scheme's parameters in a one-field struct, `Pp { pcs }`, with no
methods and no invariant. Its doc comment explained the wrapper as a collapse of the paper's `(pp, vk, pk)` into one
object.

That explanation was invented. The paper's setup is a single line -- `pp <- PC.Setup(1^lambda, log m); output pp`
(Figure 7, printed p. 20) -- and "verification key", "proving key", `vk`, `pk` do not occur anywhere in the text.
`Encode(pp_cc, (A, B, C))` exists, but it is §6 computation commitments, out of scope here.

So `pp` in the paper is the commitment scheme's parameters, full stop, and `Pp` forwarded `hyrax::setup` without
adding anything: no type-level guarantee (the only constructor was itself a forward), no behaviour, no field the
protocol computed.

Removed: `encode` returns `hyrax::Params` directly, `prove` / `verify` (and their `_on` forms) take `&hyrax::Params`,
and six `pp.pcs` become `pp`.

Kept: `encode` itself. It is still a one-line forward, but it carries the paragraph about the paper asking for
`PC.Setup(1^lambda, log m)` -- a variable count -- while `hyrax::setup` takes an entry count, `m`. That correspondence
is the sort of thing a reader would otherwise get wrong, and it has nowhere else to live.

How it surfaced: the wrapper was noticed by reading it, and the doc's claim checked against the text layer rather
than taken on trust. The claim was the part that had to go first; the deletion followed from it.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | `Pp` deleted; `encode` returns `hyrax::Params`; four signatures and six `pp.pcs` updated |
