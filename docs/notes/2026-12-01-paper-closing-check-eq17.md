# The paper's closing check is not `v * g_0 == a_0 * T'`

Situation: the question was whether Hyrax's own closing check has the form this crate uses. It does not. Figure 7
of Appendix A.3 (the `prooflog-of-dot-prod` protocol) ends with

```
(U_hat^c ⊙ beta)^a_hat ⊙ delta  =?  (g_hat ⊙ g^a_hat)^{z_1} ⊙ h^{z_2}          (17)
```

with

| symbol | meaning |
|---|---|
| `U_hat` | `g_hat^x_hat ⊙ g^y_hat ⊙ h^r_hat`, after `bullet-reduce` reaches `n = 1`, and `y_hat = x_hat · a_hat` |
| `beta`, `delta` | `g^d h^{r_beta}`, `g_hat^d h^{r_delta}` -- two auxiliary commitments the prover sends |
| `z_1`, `z_2` | `d + c·y_hat`, `a_hat·(c·r_hat + r_beta) + r_delta` |

Expanding by generator shows only one exponent carries information:

```
g_hat :  c·a_hat·x_hat + d  =?  d + c·y_hat   <=>   y_hat = a_hat · x_hat
g     :  a_hat·(c·y_hat + d) = a_hat · z_1     always
h     :  a_hat·(c·r_hat + r_beta) + r_delta = z_2   always
```

So (17) checks the relation the closing is about, wrapped as a Schnorr challenge-response so that `y`, `x` and
the blinders stay hidden.

Our check is that relation after three assumptions are dropped, each of which holds here and not in the paper:

| paper | this crate |
|---|---|
| `a` is committed (`tau = Com(y)`), because the protocol is general | `a = chi(r_low)` is public |
| zero-knowledge: `y` hidden, blinders `r_hat, r_beta, r_delta` | non-zero-knowledge: no `h`, so `h^{z_2}` vanishes |
| the verifier does not know `y_hat` | `v` is computed by the verifier from the round messages |

Substituting `r = 0` turns (17) into `y_hat = a_hat x_hat`; writing that with `T' = g_0^{u_0}` and
`v = a_0 u_0` gives `v · g_0 == a_0 · T'`.

Appendix A.2's Figure 6 is the same relation in its `O(n)` form, with the check in eq. (14).

## Files touched

| File | Change |
|---|---|
| `docs/divergences.md` | entry 2 -- the two forms, what is replaced, why |
| `src/pcs/hyrax.rs` | module header points at that entry |
| `Hyrax承诺方案导读.md` (Articles) | new section 4.3.1 with the transcription and the specialisation |
