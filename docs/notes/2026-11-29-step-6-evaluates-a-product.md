# Step 6 computes `Az` and evaluates it; the paper sums the two-block product

Situation: `prove_on` computed the three claimed evaluations as

    let (az, bz, cz) = inst.mac_vecs(&z);
    let v_abc = [mle::eval(&az, &rx), mle::eval(&bz, &rx), mle::eval(&cz, &rx)];

with a comment that said only "the three claimed evaluations". The paper's definition (printed p. 19) is a
different expression:

    A(r_x) = sum over y in {0,1}^s of A~(r_x, y) * Z~(y)

a partial sum over the second block of a product of two multilinear extensions. Read side by side, the code
looks like it is doing something else.

It is the same element, by exchanging the two sums:

    sum_y A~(r_x, y) Z~(y) = sum_y (sum_i chi_i(r_x) A_{i,y}) z_y
                           = sum_i chi_i(r_x) (sum_y A_{i,y} z_y)
                           = (Az)~(r_x)

Verified numerically on the two-multiply instance: both routes return the same field element.

Which form is which matters, and the comment now says it:

| | form | role |
|---|---|---|
| paper | sum over `y` of `A~(r_x,y) Z~(y)` | the definition, and the object sum-check #2 reduces: `M_{r_x}(y)` multiplies the same two-block product by `Z~(y)` and sums over `y` |
| code | `(Az)~(r_x)` | a prover's algorithm: it holds `z`, so one matrix-vector product and one evaluation |

The sum form cannot be replaced in the protocol -- `(Az)~(r_x)` has no `y` left to sum over, so it cannot be
fed to a sum-check. The code form cannot be used by the verifier, which has no `z` and instead reads
`v_A, v_B, v_C` and reduces them through sum-check #2.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | comment above step 6 in `prove_on` |

Page number, same day: the comment first said "printed pp. 18-19". The display is entirely on p. 19 --
p. 18 ends with "F_io(r_x) = A(r_x) * B(r_x) - C(r_x), where" and the three summations start the next
page. Checked by splitting the text layer on form feeds and reading the end of p. 18 against the start of
p. 19, rather than by searching for the symbol (it also appears inline on p. 18).

## The wording, corrected (2026-12-02)

The comment used to explain the equality as "the same double sum with its two loops exchanged". That is not what
happens, and the shorthand invited a worse reading still -- "the MLE of the product is the product of the MLEs",
which is not even well typed: `A` is a matrix, `z` a vector, and there is no pointwise product of the two.

What actually happens is a contraction. The paper's `v_A = sum_y A~(r_x, y) Z~(y)` expands to

```
sum_{i,j,k} A_ij z_k eq_i(r_x) * [ sum_y eq_j(y) eq_k(y) ]
```

and the bracket is `[j = k]`, because `eq_j` at a vertex is 1 at `y = j` and 0 elsewhere. The sum over `y` therefore
collapses to a single index, leaving `sum_i eq_i(r_x) (Az)_i = (Az)~(r_x)`. One matrix-vector product replaces a sum
over the whole cube -- not by exchanging loops, but because the eq basis is a delta on vertices.

The comment now says that, and says explicitly that this is a contraction rather than a product at a point.

