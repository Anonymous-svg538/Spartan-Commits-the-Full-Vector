# Why a triplet matrix keeps its three vectors private

Date: 2026-11-21 (decided while writing `r1cs`, recorded here)

`r1cs::TripletMat` stores a sparse matrix as three parallel vectors: `rows[k]`, `cols[k]`,
`vals[k]`. The only invariant is that the three stay aligned -- entry `k` of each describes the
same triple. Nothing in the type system enforces it once the fields are public, and it was
public until a probe showed how quietly it breaks:

| what was done | what happened |
|---|---|
| `rows`/`cols` longer than `vals` | `len()` reports `vals.len()`, the extra triples are silently ignored, the matrix is wrong and no error is raised |
| `vals` longer than `rows`/`cols` | `mac_vec` (then `mul_vec`) indexes past the end and panics with "index out of bounds" |

A silently wrong matrix is worse than a panic, because the proof it produces is well formed and
merely false. So the fields are private and the only ways in are:

- `TripletMat::new(m, entries)`, which validates every index and rejects a zero value;
- `entries()`, an iterator over `(usize, usize, F)`.

`entries()` rather than `row(k)` / `col(k)` / `val(k)` because a loop wants all three at once;
three accessor calls would reintroduce the manual index alignment the type is trying to prevent.

Why a zero value is rejected rather than skipped: skipping would make `len()` and
`Shape::num_nonzeros` disagree with what the caller passed in, which is the same silent-wrong
failure in another form. An all-zero matrix is written as `TripletMat::new(m, &[])`.

The panic messages are part of the contract, and the tests assert them by substring
(`new_rejects_zero_entry`, `new_rejects_index_equal_to_m`), so a later refactor cannot quietly
turn a rejection into a silent skip.
