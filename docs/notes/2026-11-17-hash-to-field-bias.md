# Bias of hash-to-field by reduction (why 64 bytes, not 32)

Numbers quoted in `field::from_wide`'s doc comment, with their derivation, so they can be
recomputed instead of trusted.

## Setting

Take `k` uniform bits, read as an integer `X`, output `X mod ell`. This is not uniform on
`F`: residues below `r0 = 2^k mod ell` get one more preimage than the rest.

With `2^k = q * ell + r0`:

```
distance to uniform  =  1/2 * sum_r | c_r/2^k - 1/ell |
                     =  r0 * (ell - r0) / (ell * 2^k)
```

(the two absolute values are equal, which is where the factor 1/2 goes).

## Instances for ell = 2^252 + 27742317777372353535851937790883648493

| input | q | r0 | distance |
|---|---|---|---|
| 32 bytes (k = 256) | 15 | 2^256 - 15*ell | 2^-127.6 |
| 64 bytes (k = 512) | huge | ... | 2^-262.5 |

Note the crude bound `ell / 2^k` would suggest 2^-4 for 32 bytes, which is far too
pessimistic here: `2^256` sits just above `15 * ell`, so `r0` is near `ell` and
`ell - r0 = 16 * ell - 2^256 = 16 * delta` is tiny (`delta = ell - 2^252`). That is why the
exact expression, not the textbook bound, is the one quoted.

## Why it matters, and what it is not

- It is **not** a soundness error. Soundness is the probability that a false statement is
  accepted, bounded in this paper by `(6 log m + 1)/|F|` (Lemma A.1, printed p. 40).
- It is a **statistical distance**: how far the prover's/verifier's shared challenge is from
  uniform. Schwartz-Zippel style arguments assume the challenge is uniform, so a bias
  `delta` can be added to the adversary's advantage. With `2^-262` that term is
  negligible; with 32 bytes it is not clearly below the 128-bit target.
- Consequence: challenges are sampled from 64 bytes (`from_wide`), never from 32.

## Reproduce

```python
ell = 2**252 + 27742317777372353535851937790883648493
q, r0 = divmod(2**k, ell)
d = r0 * (ell - r0) // (ell * 2**k)     # numerator/denominator; take log2 of the float
```
