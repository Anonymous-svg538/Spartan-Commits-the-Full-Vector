# `rows` was both the count and the commitments

Situation: `commit` ended with

```rust
let rows = values.chunks_exact(pp.cols).map(|row| group::msm(row, &pp.gens)).collect();
Commitment(rows)
```

while `Params` has a field `rows: usize`. The same word therefore named a count in one scope and a
collection of commitments in the other, one screen apart: a reader who meets `pp.rows` and `rows` in the same
function has to check types to see whether they are the same thing.

Renamed to `commitments`, with a comment that states the relation once: "One commitment per row; `pp.rows`
is how many there are, this is what they are."

The rule this is an instance of is the one the crate already applies to `blind`/`h` and to
`values`/`gens`: **one name, one kind of object**. A count and the things counted are different kinds.

Where the word still legitimately appears:

| place | meaning |
|---|---|
| `Params.rows` | number of rows in the layout |
| `let (rows, cols) = shape_of(len)` in `setup` | the same count, on its way into the struct |
| `.map(\|row\| ...)` | one row of the vector, a `&[F]` |
| `Commitment::len` doc | "equal to the row count" |

## Files touched

| File | Change |
|---|---|
| `src/pcs/hyrax.rs` | local in `commit` |

## What `rows` and `cols` count

Same day, a related question about the two fields: are they counts of rows and columns, or the lengths of the
things in the layout? In a rectangle the two readings coincide -- the number of columns is the length of every
row -- so nothing was wrong, but nothing in the source said which was meant either. The fields now carry it:

| field | statement |
|---|---|
| `gens` | `gens.len() == cols` |
| `rows` | the number of rows; also the length of every column; `rows * cols` is the number of entries committed |
| `cols` | the number of columns; also the length of every row; the number `values` is chunked by |

The reason the field is named for the count: `values.chunks_exact(pp.cols)` reads as "the length of a row" only
if you already know the rectangle is regular, while `pp.rows * pp.cols` reads as a count either way. One name
has to serve both, so it is documented once at the definition instead of at each use.

