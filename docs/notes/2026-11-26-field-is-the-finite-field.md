# `field` is the finite field; struct members are not fields

`Proof`'s own doc said "The fields are public so that tests can construct a proof with one component
altered; the verifier checks every field it reads" -- two `field`s for struct members, in the module
where `field` means `F`. What it says now: every member is public, exposing them costs nothing
because `verify` trusts none of them, each member enters an equation `verify` evaluates, and a forged
component makes one of those equations fail. The rest of the paragraph names what the type does
guarantee -- canonical field elements, decodable points, message lengths the degree bound allows --
and credits `from_bytes` with it.

The first attempt at that paragraph swapped `fields` for `members` but kept the old explanation,
"`verify` consumes every one of them in an identity it checks", which a reader cannot picture: a
member is not consumed into an equation, it takes part in one.

Three siblings went with the rename: `take`'s "sequence of borrowed fields" -> "borrowed components",
`Shape`'s "One field" -> "One member", and `SpartanError::malformed`'s "name the variant and its
field" -> "fill in its payload". Where the struct is the immediate subject -- "the two fields are
different kinds of thing" in `Opening`, `params.h`'s "not this field" -- the word stays: it is the
correct Rust term there and nothing nearby mentions the finite field.

Two comments said "assembled field by field", which in this crate reads as "one field element at a
time" -- `field` is the finite field everywhere else. Both now name what they mean: the parser test's
helper is assembled "segment by segment" (with the section list spelled out), and the verifier's guard
for an inconsistent opening is reachable only by a `Proof` "built by hand instead of parsed", with
`Proof`'s public *members* rather than "fields".

## Files touched

| File | Change |
|---|---|
| `src/proof.rs` | `Proof`'s doc, `take`'s doc, the parser test's helper comment, the verifier's opening guard comment |
| `src/r1cs.rs` | `Shape`'s "One field" -> "One member" |
| `src/errors.rs` | `SpartanError::malformed`'s doc |
