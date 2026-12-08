# Three anchors in the module map corrected

The module-to-paper table had three anchors that the text layer contradicts, found by
checking `spartan.txt` section headers page by page:

1. `group` cited §2.2, but §2.2 is "Succinct interactive arguments of knowledge"
   (Definitions 2.5-2.7) and says nothing about groups. The group content is §2.4 (the
   commitment scheme whose commitments live in a group, pp. 11-12) and §9's explicit choice:
   "For curve arithmetic, we use curve25519-dalek [3] ... a prime-order Ristretto group ...
   ristretto255" (p. 31). The row and `src/group.rs`'s `PAPER_REF` now say both.
2. `pcs/{toy,hyrax}` cited Definition 2.10, but 2.10 is the sparse multilinear polynomial in
   §2.3; the PCS definition is Definition 2.11 (pp. 11-12), which `hyrax.rs`'s own doc already
   cited. The table now agrees with the code.
3. `field` cited the §9 library choice at p. 32, but the whole curve-and-scalar paragraph
   sits on p. 31 (p. 32 starts with the dot-product proof discussion). The row now says p. 31.
