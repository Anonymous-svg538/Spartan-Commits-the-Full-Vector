# testdata

Shared corpus for the differential test. **Both sides must read the same files**,
otherwise "the accept/reject decisions agree" cannot be decided.

## r1cs/ — R1CS instances

One JSON file per instance, with fields aligned to Definition 2.1 of the paper:

```json
{
  "name": "cubic_4",
  "num_cons": 4,
  "num_vars": 4,
  "num_io": 1,
  "num_nonzeros": 4,
  "a": [[0, 1, "1"], [1, 2, "1"]],
  "b": [[0, 1, "1"], [1, 2, "1"]],
  "c": [[0, 3, "1"]],
  "z": ["7", "2", "3", "4"]
}
```

- `a`/`b`/`c`: lists of `[row, col, val]` triples. Values are decimal strings because a
  256-bit field exceeds the precision of a JSON number.
- `z`: the full assignment `(io, 1, w)`; its length must equal `num_vars`.
- Satisfiability is not recorded in the file — both sides decide it independently, which
  is exactly what is under test.

## expected/ — comparison values

An instance may be paired with a JSON file of the same name holding facts that do not
depend on the implementation:

```json
{
  "satisfiable": true,
  "az_bz_cz": { "az": ["..."], "bz": ["..."], "cz": ["..."] }
}
```

Only implementation-independent quantities belong here (satisfiability, Az/Bz/Cz
values). Never store proof bytes or transcript digests: those change with the
implementation.
