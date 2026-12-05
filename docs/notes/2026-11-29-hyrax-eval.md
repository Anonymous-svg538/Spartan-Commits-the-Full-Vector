# Hyrax, second half: the evaluation protocol

Situation: `pcs/hyrax.rs` could commit but not prove an evaluation, which is what steps 12-13 of the
protocol need. The Spartan paper does not describe this part -- §2.4 gives only the syntax -- and cites Wahby et al.,
"Doubly-efficient zkSNARKs without trusted setup" (S&P 2018) as `[103]`. The construction therefore comes
from that paper's §6.1 and Appendix A.3.

The idea in two moves.

1. **Squash the rows.** With `u[j] = sum_i chi_hi[i] * Z[i][j]`, the claim `Z~(r) = v` becomes
   `⟨u, chi_lo⟩ = v`. The verifier can build the commitment to `u` itself: `T' = sum_i chi_hi[i] C_i`, one
   multi-scalar multiplication over `rows` elements. Nothing about `u` has to be sent.
2. **Halve the dot product.** `log2(cols)` rounds. In each, the prover sends two group elements
   (`l = ⟨u_L, g_R⟩`, `r = ⟨u_R, g_L⟩`) and two field elements (`la = ⟨u_L, a_R⟩`, `ra = ⟨u_R, a_L⟩`);
   the challenge `c` folds both vectors and the generators:

   ```
   u' = c·u_L + c⁻¹·u_R      a' = c⁻¹·a_L + c·a_R      g' = c⁻¹·g_L + c·g_R
   ```

   Expanding both sides gives the two recurrences the verifier applies:

   ```
   T' ← T' + c²·l + c⁻²·r        v  ← v + c²·la + c⁻²·ra
   ```

   With one entry left, `v = u₀a₀` and `T' = u₀g₀`, so the check is `v·g₀ == a₀·T'` — written that way
   rather than `T' == (v/a₀)·g₀` so that `a₀ = 0` needs no special case.

Sizes: the proof is 128 bytes per round, so `log2(cols)` rounds → 1280 B at 2^20, on top of the 32 KiB
commitment. The verifier's work is one MSM over `rows` elements plus two scalar multiplications per round.

Not blinded. Hyrax's rounds send `h^r`-blinded elements because its proof is zero-knowledge; this build is
not, so the cross terms travel in the clear. That is what makes a round 128 bytes.

## The sign that was wrong

The first version subtracted the corrections (`v ← v − c²·la − c⁻²·ra`) instead of adding them, so an
honest proof failed its own verification. The expansion above is what settles it: `⟨u', a'⟩ = ⟨u, a⟩ +
c²⟨u_L,a_R⟩ + c⁻²⟨u_R,a_L⟩`, the same two terms with the same signs as the commitment update. The lesson
worth keeping: when a fold has a companion fold (here the group and the scalar), their corrections must
carry identical coefficients, and checking that in the code, not in the head, is what found it.

## Tests (9 new, 18 in the module)

Honest evaluation verifies; the claimed value equals `mle::eval` on the flat vector (an oracle that does not
go through the row squashing); a wrong value is rejected; a commitment to another vector is rejected; a
tampered round is rejected; one round per halving and 128 bytes each; a one-entry vector needs no rounds; the
wire form round-trips; `from_bytes` rejects short, long and non-canonical input.

## Files touched

| File | Change |
|---|---|
| `src/pcs/hyrax.rs` | `Round`, `EvalProof`, `eval_prove`, `eval_verify`, `split_weights`, `to_bytes`/`from_bytes`, 9 tests; module header |
| `src/group.rs` | `scale(s, point)`, so callers outside the group module can fold one element |
