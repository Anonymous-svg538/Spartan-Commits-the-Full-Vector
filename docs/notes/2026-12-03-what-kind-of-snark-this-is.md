# What kind of SNARK this is, and where the soundness comes from

Prompted by three questions: is this a SNARK, where does knowledge soundness come from, and how is knowledge
soundness defined for a non-interactive protocol. The answers are the paper's, not this crate's inventions; what the
crate supplies is the implementation, plus the three disciplines Theorem A.1 turns into code.

## The claim, in the paper's own terms

`docs/scope.md` targets Theorem 5.1: *given an extractable polynomial commitment scheme for multilinear polynomials,
there exists a public-coin succinct interactive argument of knowledge*. This crate implements that argument and
compiles it with Fiat-Shamir, so what exists here is a **non-interactive argument of knowledge** with

- proofs of `O(sqrt m)` -- 40,100 B at `2^20`, against a statement with 3 * 2^20 non-zeros;
- no trusted setup (Hyrax derives its generators from a hash of a label);
- **linear** verification, `O(n)` -- 934 ms at `2^20`.

Two words therefore do not apply without qualification. "Zero-knowledge": v1 is explicitly not, and `docs/zk-gap.md`
lists the three leakage points. "Succinct verification": the paper reaches it only with the §6 computation
commitment, which is out of scope here. Calling this a zkSNARK would be wrong on the first count and generous on the
second; the crate's own description says "NOT zero-knowledge".

## Where the soundness comes from

Four pieces, each with its own error term:

| piece | what it gives | error |
|---|---|---|
| Theorem 4.1, the encoding | `sum_x G_{io,tau}(x) = 0` for random `tau` iff the instance is satisfiable | `O(1/|F|)` for the polynomial identity test |
| the two sum-checks | a wrong claim survives `mu` rounds with probability at most `d*mu/|F|` | `d = 3`, then `d = 2` |
| the Hyrax commitment and its evaluation argument | the vector is pinned, and the value at the drawn point is the committed one | binding under discrete log, plus Schwartz-Zippel inside the evaluation |
| Fiat-Shamir over SHA3-512 | every message is bound before the challenge derived from it | in the random-oracle model |

Together they give the bound the field choice was made against: Lemma A.1's `(6 log m + 1)/|F|`, which at `m = 2^20`
needs a field of about `2^245` -- hence the ristretto255 scalar field. This crate's one departure, the public-block
check, adds `k/|F|` with `k = log2(|io| + 1)` (`docs/divergences.md` entry 1).

## Knowledge soundness: interactive, then compiled

Two definitions, and mixing them up is the mistake this section corrects.

**For an interactive protocol**: knowledge soundness says there is a probabilistic polynomial-time extractor `E`
such that for every prover `P`, if `P` convinces the verifier with non-negligible probability, then `E` given `P` and
the statement outputs `w` with `(x, w)` in the relation, except with negligible probability. The paper proves the
stronger, more convenient form -- **witness-extended emulation** (Definition 2.6, from [65]), where the extractor
must also produce a transcript indistinguishable from a real one. That is an *interactive* notion: it is the
hypothesis the Fiat-Shamir compilation consumes.

**For the non-interactive object** -- which is what this crate produces -- the definition is applied afresh, because
the verifier now sees bytes and the prover's randomness is the random oracle. The extractor is given the prover and
oracle access, and may rewind the oracle: run the prover twice with two different answers at the same query point
(the forking lemma), obtain two accepting proofs with different challenges, and solve. In the algebraic group model
the extractor instead reads coefficients off the group elements, straight-line. So "knowledge soundness of the NIZK"
means "there is an extractor in the random-oracle model", not "Definition 2.6 holds of the NIZK".

## Where *this* crate's knowledge comes from

Worth separating from the soundness section above, because the two are carried by different machinery.

Soundness -- "an accepting proof implies the statement is true" -- comes from the encoding (Theorem 4.1) and the two
sum-checks. Those give errors of order `1/|F|` and `d*mu/|F|`, and nothing about knowledge.

Knowledge -- "an accepting proof implies the prover *has* a witness" -- comes from the commitment layer, and
specifically from the extractability of the evaluation argument:

1. the commitment is one Pedersen point per row; binding under discrete log says no second vector exists, but
   binding alone is a *soundness* property;
2. the dot-product argument sends `l, r, l_a, r_a` per halving round, absorbs them, draws `c`, and closes with
   `claim * g_0 == a_0 * squashed`, i.e. `v * g_0 == a_0 * T'`. That equation is Schnorr-shaped, so two accepting
   transcripts with different challenges yield the opening -- special soundness, hence extractability. This is the
   piece that makes the system an argument *of knowledge*;
3. with `Z` extracted, take `w = Z[|io| + 1..]`; Theorem 4.1 plus the sum-check's soundness then say `(x, w)` is in
   the relation except with negligible probability.

Dropping Hyrax's blinders (`docs/divergences.md` entry 2) costs hiding, not extraction: the equation is unblinded
but still Schnorr-shaped, so special soundness survives. Blinding is what §8's zero-knowledge layer needs, and this
crate does not have that layer.

The crate's own additions to this story: the public-block check adds `k/|F|` to the *soundness* error and does not
touch extraction, since it is a claim about the statement's public part, not about the witness.

In one sentence: knowledge comes from the commitment and its evaluation argument; soundness comes from the encoding
and the sum-checks. Both are needed, and they are not the same thing.

## Two repairs this question turned up

`docs/scope.md` promised "(see 'The three soundness rules' below)" for a section that was never written, and its
milestone block still said M3 in progress and M4 not started. Both fixed: the disciplines are now named where they
are used, and the milestones match `docs/acceptance.md`.
