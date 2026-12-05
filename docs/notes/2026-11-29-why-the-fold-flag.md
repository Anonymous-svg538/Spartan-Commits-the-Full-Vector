# The `bool` in `labelled` needs a reason in the comment

Situation: `the_absorption_order_is_the_declared_one` flattens each recorded step to
`(label, is_fold)` and compares that against a declared list. The comment said only that the tuple
existed "so both walks can be compared with the list below" -- which explains the shape of the value, not
the flag inside it. A reader can reasonably ask why the label is not enough.

The answer is that one label serves two roles by design. `labels::SUMCHECK1` names both a round message and
the challenge drawn from it (the `labels` module says so where the constant is defined). So:

| sequence | labels only | with the flag |
|---|---|---|
| correct: message then challenge | `[SC1, SC1]` | `[(SC1, false), (SC1, true)]` |
| wrong: the pair swapped | `[SC1, SC1]` -- identical | `[(SC1, true), (SC1, false)]` -- fails |

The flag is therefore the smallest thing that keeps a swapped pair from comparing equal. It also keeps the
comparison to labels instead of `Step` values, whose payload (`data: Vec<u8>` on an absorbed opening) is
both large to compare and useless in a failure message.

Considered and rejected: an enum `Kind { Msg, Fold }` instead of `bool`. It reads better in isolation, but
the flag appears in one helper and one list of twenty entries, where `(labels::TAU, true)` stays a table row
and `(labels::TAU, Kind::Fold)` does not.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | comment on `labelled` in `the_absorption_order_is_the_declared_one` |
