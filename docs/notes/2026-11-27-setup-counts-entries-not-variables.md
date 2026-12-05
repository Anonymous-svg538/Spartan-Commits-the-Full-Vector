# `setup` counts entries, the paper counts variables

Situation: `encode` calls `toy::setup(inst.shape.num_vars)`, while §5.1 (printed p. 20) writes
`pp <- PC.Setup(1^lambda, log m)`. Read side by side, that looks like an exponent dropped -- `m`
where the paper says `log m`.

Fact: §2.4 (printed pp. 11-12, prose) defines the parameter as "mu (the number of variables in a
multilinear polynomial)". A vector of length `m` is the coefficient vector of a polynomial in
`log m` variables, so

    2^(log m) = m entries.

A Pedersen vector commitment needs one generator per entry, so the entry count is the only thing its
API can take; `setup(len)` therefore asks for `m` where the paper asks for `log m`.

They are not the same number, and the code must not claim they are: one counts variables, the other
counts entries, and they differ by `2^(.)`. What is the same is the *coverage* -- the set of
polynomials the parameters support, namely those on a cube of size `m`. `setup(m)` and
`PC.Setup(1^lambda, log m)` describe that same capacity in different units, which is why neither
number is a typo.

Decision: said in two places, because the confusion can start at either one.

- `setup`'s doc carries the conversion, next to the sentence that already separates the paper's `m`
  (entries) from the paper's `n` (non-zeros per matrix).
- `encode` carries one line above the `Pp { ... }` literal: the call reads `setup(inst.shape.num_vars)`,
  so the reader is comparing it with p. 20 at that exact line and should not have to jump to `toy.rs`
  to find out why `num_vars` answers `log m`.

Why the note and not just the comment: the call site reads `setup(num_vars)`, and anyone comparing it
with p. 20 will reach for `log_m(...)`. Naming the conversion is cheaper than re-deriving it -- and
the paper itself is loose here: its own setup asks for `log m` variables while the object it commits
at step 1 is `w` of length `m/2`, i.e. one size class smaller, so the paper's call is already one
step generous. Ours is exact, because we commit all of `Z`, which has length `m`.
