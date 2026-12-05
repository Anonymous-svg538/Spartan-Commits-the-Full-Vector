# `byte_len` checked against the writer, and the parser's asymmetry

Situation: `byte_len` predicts `to_bytes`'s length without building it, and `from_bytes` parses a proof with the
same layout. Both were checked against real output rather than read.

`byte_len` was exercised over twelve honest shapes (`m` = 8 ... 16,384), over nine hand-built proofs whose message
lists are 0 or 1 rounds long and whose rounds carry 0, 1 or 4 samples, and over a commitment narrower than the
layout. Every case matched `to_bytes().len()`, and the printed breakdown (`fixed + message_bytes + commitment bytes
+ halving bytes`) added up to `byte_len` in each of the twelve honest rows. At `m = 2^20`: 32,768 + 4,640 + 2,560 +
132 = 40,100 B, the headline number.

The hand-built cases are the interesting ones: they are what an `s`-derived formula would get wrong, since `byte_len`
counts the samples actually present and never reads `s`.

Round counts of the two evaluation proofs: nothing to fix. The wire format does not store `cols` -- it is derived
from the header `s` -- and each proof is given exactly `log2(cols) * 128` bytes, so unequal round counts cannot be
expressed. `verify` then refuses them anyway (one guard over both fields). An earlier remark here called this a risk
"on the parser side"; that was wrong: the parser is where it is impossible.

Style: `from_bytes` took its three slices in two different shapes. That is recorded separately, in
`docs/notes/2026-12-02-three-slices-named.md`.
