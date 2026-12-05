# Two `r`s in one round: the point and the half-vector message

Situation: the question "folding does not affect the weights of `r`" has two correct answers because the module
used one name for two objects:

| object | what folding does to it |
|---|---|
| the evaluation point (called `point` in the API, `r` in the prose) | nothing -- its weights were absorbed when `u = L·T` and `a = χ(r_low)` were formed; folding never touches it again |
| the round's right-hand group element `⟨u_R, g_L⟩` (called `r` in `Round`) | scaled by `c^{-2}`, because `u_R` takes `c^{-1}` and `g_L` takes `c^{-1}` in the fold |

The field was named `r` next to a module that uses `r` for the point, and next to `protocol`'s `r_A, r_B, r_C`.
Renamed to `left` / `right` and `left_a` / `right_a`, which also says which half each one comes from. The wire
format is unchanged: the same four 32-byte fields in the same order.

While renaming, the derivation behind the update was checked and recorded, because it is the one place where a
missing factor of `c` shows up as "honest proof fails to verify" rather than as a wrong number:

    ⟨u', g'⟩ = Σ_k (c·u_L + c⁻¹·u_R)(c⁻¹·g_L + c·g_R)
             = ⟨u_L,g_L⟩ + ⟨u_R,g_R⟩ + c²⟨u_L,g_R⟩ + c⁻²⟨u_R,g_L⟩

The squares come from each cross term picking up one factor from the vector fold and one from the generator
fold. Verified numerically on a small prime field (both sides 26) rather than by inspection.

## Files touched

| File | Change |
|---|---|
| `src/pcs/hyrax.rs` | `Round` fields, and the seven sites that used them |

## The matrix is not a function of the point

A related question about the same paragraph: is `T` not defined by the weights of `r`? No -- and the order is
the security property, not a notational choice.

| object | depends on `r`? | why |
|---|---|---|
| the matrix `T` (the committed vector's layout) | no | it is a rearrangement of the vector, fixed before the point exists |
| the squashed commitment `T' = Σ χ_i(r_high) C_i` | yes | the weights act on the row commitments |
| the claim `T̃(r)` | yes | the weights act on the values |

If the layout could depend on `r`, a prover could arrange the vector after learning the point and land on any
value it liked. The commitment has to be fixed first; the weights then act on it twice -- once on the rows (to
build `u`, or `T'` for the verifier) and once on the columns (the public vector `a`).

Also noted while answering: the paper names this matrix `T`, and this module never used that letter -- it writes
`Z[i][j]` for the same object, following the crate's `Z = (io, 1, w)`. The module doc now says so in one
sentence, so a reader arriving from the paper can find the correspondence.

