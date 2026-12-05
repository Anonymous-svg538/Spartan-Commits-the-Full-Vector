# The parts layer 3 wanted to compare are, line for line, the same code

Layer 3's second item asks for `z`, `Az/Bz/Cz` and `A(rx, .)` to agree term by term. Upstream exposes no accessor, so
the runtime comparison cannot be written. The question that follows is whether copying the relevant upstream code into
the test would recover it.

Reading both sides settles it: for these five pieces there is nothing to compare, because they are the same computation.

| piece | this crate | upstream `d62b961` | relation |
|---|---|---|---|
| field arithmetic | `struct F(Scalar)` -- a newtype over `curve25519_dalek::scalar::Scalar` | `Scalar`, used directly | one implementation: dalek's |
| eq table | `mle::eq_evals`: `for i in (1..2*half).rev().step_by(2) { let s = ev[i/2]; ev[i] = s*ri; ev[i-1] = s - ev[i]; }` | `EqPolynomial::evals`: `for i in (0..size).rev().step_by(2) { let s = ev[i/2]; ev[i] = s*r[j]; ev[i-1] = s - ev[i]; }` | same loop, same table order |
| `Az`, `Bz`, `Cz` | `TripletMat::mac_vec`: `out[rows[k]] += vals[k] * z[cols[k]]` | `SparsePolynomial::multiply_vec`: fold with `Mz[e.row] += e.val * z[e.col]` | same accumulation |
| satisfiability | `Instance::is_satisfied`: for every row, `az[i]*bz[i] == cz[i]` | `Instance::is_sat`: the same predicate over its own `Az/Bz/Cz` | same |
| `A(rx, ry)` | `TripletMat::eval`: `sum_k vals[k] * ex[rows[k]] * ey[cols[k]]` over `eq_evals(tx)`, `eq_evals(ty)` | `evaluate_with_tables`: sums `ex[e.row] * ey[e.col] * e.val` over the entries, using the same tables | same formula, same tables |

So a copy into the test would compare this crate against a transcription of the loop it already contains. That is why
the copy was not made: it costs a licence notice and buys a tautology.

## What does differ, and is already recorded

| difference | where it is recorded |
|---|---|
| `z = (io, 1, w)` here against `z = (vars, 1, inputs)` there -- witness column `j+2` against `j` | `docs/acceptance.md` layer 3, and the two explicit triplet lists in `difftest/tests/diff.rs` |
| no zero-knowledge layer here (`§8` out of scope); upstream adds blinders, which is most of its 8 KB larger proof | `docs/scope.md`, `docs/divergences.md` |
| transcript: SHA3-512 here, merlin there -- so no byte comparison is possible or meaningful | `docs/acceptance.md` layer 3 |

A patched vendored copy would only confirm that these five pieces behave as the source says they do. The source says it
plainly, in eight to twenty lines each, and the differences that remain are the three in the table above -- all of which
show up in the layer-3 verdict battery (the `z` layout) or cannot show up in it at all (the zk layer, the transcript).

## What the runtime evidence still is

The 168-pair verdict battery: it is the only runtime comparison available, it covers the layout difference, and it was
validated by breaking the column map to watch it fail. Source reading and the battery are complements here -- one says
"same formula", the other says "same verdicts on 168 assignments".
