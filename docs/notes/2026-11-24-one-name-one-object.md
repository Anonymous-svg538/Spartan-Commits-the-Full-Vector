# One name, one object: the Params renames

Three collisions turned up while reading batch 1 of the commitment work; all are the same defect a
layer apart.

**`n` means three things.** In Definition 2.1 (printed p. 8) `m` is the matrix dimension -- the
number of variables, hence the length of `z` -- and `n` bounds the non-zeros per matrix, with
`n = O(m)`. `PC_naive::Setup` (printed p. 24) takes that same `n`, because it commits to the dense
encoding `D` of the sparse tuple list, which has `(mu + 1) * n` entries. Our `setup` commits to a
vector of length `m`, so its argument is the paper's `m`, and naming it `n` invited a genuinely
silent failure: passing non-zeros where the length belongs makes the generator set wrong by orders
of magnitude and costs only time, never an error message. The parameter is now `len`, and its doc
names both papers' letters, including which one `Shape::num_nonzeros` holds.

**`blind` meant both the generator and the factor.** `Params` held `blind: Point`, the public
generator `H`; `commit` takes `blind: F`, the secret factor `r`; `Opening` carries the same `r`.
Three roles, two types, one word. A point and a scalar under one name is the pair most likely to be
swapped, since every expression type-checks in exactly one of the two worlds. The generator is now
`Params::h`, matching `C = sum a_i G_i + r H`, and `blind` is reserved for the scalar.

**`values` meant both the generators and the committed vector.** `Params.values` held points --
the `g_i` -- while `commit` takes `values: &[F]`, the vector being committed. Same word, one side
points and the other scalars, and both are used inside the same function. The field is now `gens`,
after what it holds; `values` stays with the committed vector, which is the paper's `w` (here all of
`Z`).

`blind` and `values` are the same failure twice: a word naming a *role* ("the blinding one", "the
values") gets attached to whichever object of that role was written first, and the second object
inherits the word. Naming the field after its type-level content (`gens`, `h`) leaves the role names
free for the arguments.

The rule: a name must point at one object at one layer. When the paper legitimately reuses a letter
across layers, the implementation does not have to -- it can distinguish by type (`h` vs `blind`) or
by qualification (`len`, `num_nonzeros`), and the doc carries the mapping back to the paper.

## The correspondence table in the module header

`src/pcs/toy.rs` now opens with a table mapping each item to the paper's object -- `setup` to
`PC.Setup`, `Params` to `pp`, `Params::gens`/`h` to the `g_i`/`h` inside Hyrax's `pp`, `Commitment`
to `C`, `blind` to the secret part of `S`, `Opening` to the proof data `Eval` carries. The point is
not decoration: `Eval` is one protocol with two sides in the paper, and the toy splits it into
`eval_prove`/`eval_verify`, which no amount of naming can make look like the original. The table is
where that asymmetry is stated once.

## A rename can silently disarm a mutation

`scripts/mutate.py` finds each mutation by matching source text, so a rename that touches a mutated
line turns that mutation into `PATTERN x0 -- mutation stale`, which the harness reports and counts as
not-killed rather than as a pass. That is the intended behaviour and it earned its keep here:
renaming `pp.values` to `pp.gens` broke the `open` mutation's pattern, and the run said so
immediately. Discipline: after any rename, run `scripts/mutate.py` before believing the gate.

## Files touched

| File | Change |
|---|---|
| `src/pcs/toy.rs` | `setup(n)` -> `setup(len)` with the paper's `m`/`n` spelled out; `Params.blind: Point` -> `Params.h`, reserving `blind` for the scalar; `Params.values: Vec<Point>` -> `Params.gens`, reserving `values` for the committed vector; module header gains a name-to-paper table |
| `src/pcs/toy.rs` (comments) | `Params` doc: binding and hiding named separately (a value-generator relation breaks binding, a relation with the blinding generator breaks hiding), instead of one sentence that mixed them |
| `scripts/mutate.py` | the `open` mutation's pattern updated after the rename (`pp.values` -> `pp.gens`) |
