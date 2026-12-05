# `Opening::len` counts the blind, so it is never 0

Situation: `Opening` carries the opened vector and a blinding factor. `len()` returns
`values.len() + 1`; `is_empty()` returns `values.is_empty()`. Read as a normal pair, that looks like
an off-by-one -- and it is the reason `opening.len() * 32` is the right capacity for the serialized
opening rather than 32 bytes short.

Decision: both docs now state the asymmetry instead of leaving it to be inferred. `len` is the number
of field elements handed to the verifier and is at least 1; `is_empty` asks whether the opened vector
is empty, and is therefore not its complement.

Why the two roles exist: the blind is always sent -- a commitment cannot be re-checked without it --
while "no values opened" is a real case (an empty vector is a legitimate commitment to the empty
multilinear polynomial, whose only value is the constant term). So one count describes the payload,
the other the vector inside it.

Where the asymmetry is already load-bearing:

- `Proof::byte_len` multiplies `opening.len()` by 32 for the opening section, and its doc says that
  using `values().len()` would undercount by exactly one element.
- `opening_bytes` sizes its buffer with the same expression.
