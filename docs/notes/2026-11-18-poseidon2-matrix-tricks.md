# Poseidon2's linear-layer tricks: considered and not used

Poseidon2 (ePrint 2023/323) spends three appendix/section slots on making its linear layers
cheap: §5.1-5.2, Appendix A (circulant matrices) and Appendix B (efficient `M4`). All of them
exploit *structure the designer chose* so that a dense `t x t` matrix-vector product costs
`O(t)` or `O(t log t)` field operations instead of `O(t^2)`. This note records why none of the
three carries over to the R1CS matrices of this crate, so the question is not re-opened later.

## What the paper does

| Trick | Matrix shape it needs | Cost it achieves |
|---|---|---|
| Internal round matrix `M_I` (§5.2) | all-ones matrix plus a diagonal: `y_i = (mu_i - 1) x_i + sum_j x_j` | `t` mults + `2t - 1` adds instead of `t^2` mults |
| External round matrix `M_E` (§5.1, App. B) | 4x4 MDS block applied `t/4` times, then `2 x_i +` the other blocks; only constants 2 and 4 | 8 adds + 4 const mults per block, plus `2t` adds; `3t` Plonk constraints |
| Circulant variant (App. A) | `M = circ(c_0, ..., c_{t-1})`, i.e. the ring `F[X]/(X^t - 1)` | `O(t log t)` via NTT (two transforms plus a pointwise product) |

## Why it does not apply here

`A`, `B` and `C` come from the circuit, not from a design: they are arbitrary sparse matrices
with `n` non-zeros each (`n` is usually `3m` to `4m`, §7.2.1, printed p. 26). None of the three
shapes above can be assumed:

- not circulant, so no `O(t log t)` transform;
- not "all-ones plus diagonal", so no rank-1 shortcut;
- entries are arbitrary field elements, so there are no constants like 2 and 4 to trade for adds.

The crate already exploits the structure the matrices *do* have: sparsity. `TripletMat::mac_vec`
iterates the non-zeros only, so one matrix-vector product is `O(n)` rather than `O(m^2)`, which
is strictly cheaper than any of the tricks above applied to a dense matrix of the same size.

Note also that the paper's gains are counted in Plonk *constraints*, not in native field
operations: "the 4 multiplications can be replaced by 6 additions if this is deemed more
appropriate" (App. B) is a statement about gate counting. In a native implementation on a
256-bit field, a multiplication by 2 costs the same as any other multiplication.

## The transferable idea, and where it already lives

The principle is: replace repeated work by a closed form for the structure at hand. In this
crate it appears twice already, neither of them a matrix trick:

- `mle::eq_evals` builds the whole `2^s` table of `eq(a, r)` by doubling from the previous
  entries, using `eq(a, x) = prod_i eq(a_i, x_i)`, instead of evaluating `2^s` products of `s`
  factors;
- `encoding::g_eval` evaluates `G` in closed form at a point instead of reading the cube.

One future case *would* need Appendix B: a Poseidon2-based transcript whose permutation has to
be verified inside a circuit. The transcript here hashes with a conventional function, so that
case is out of scope.
