# The group layer and the toy commitment

Batch 1 of the commitment work: `src/group.rs` (a `Point` wrapper, generator derivation, MSM) and
`src/pcs/toy.rs` (Pedersen, non-succinct). This records the choices that are not obvious from the
code, and one lesson about tests that came out of writing them.

Dates: the two files were written on 2026-11-23, so the filename follows that day. The note was
started during the review the next day; the 2026-11-24 comment and naming revisions that grew onto
it now live in their own notes, `2026-11-24-one-fact-per-sentence.md` and
`2026-11-24-one-name-one-object.md`.

## Generators come from a seed, not from a trusted party

`generators(seed, n)` runs `StdRng::seed_from_u64(seed)` (ChaCha12), fills 64 bytes per generator,
and maps each through `RistrettoPoint::from_uniform_bytes`. Three decisions in that sentence:

- **No new dependency.** `from_uniform_bytes` needs no digest, unlike `hash_from_bytes`, which wants
  a 64-byte-output hash (Sha512) and a dalek feature. The pseudo-randomness comes from `rand`, which
  the crate already had.
- **Uniform-looking input is a requirement, not a preference.** `from_uniform_bytes` guarantees
  "uniform input ⇒ uniform point with unknown discrete log" and nothing for structured input. Feeding
  it the little-endian encoding of `i`, or zeros, would leave the binding argument with no basis.
- **Deterministic is better than sampled.** Prover and verifier must share the parameters, so a
  reusable constant seed beats passing a `pp` around. `StdRng`'s output is not promised stable across
  `rand` versions; that costs reproducibility of old benchmarks and costs nothing else, since a
  different seed is an equally valid public parameter set.

## No generator may be the identity, and that is a parameter rule

`a * O = O` for every `a`, so a generator equal to `O` contributes nothing to
`sum a_i G_i + r H`: two vectors differing in that coordinate commit identically, and the collision
witness `a_i - a'_i` is written down without solving anything. The group axioms say nothing about
security; what fails is *injectivity of the commitment map*, which is a property of the chosen
generators. One statement covers all three cases the test guards:

| Bad choice | Known non-trivial relation | What breaks |
|---|---|---|
| some `G_i = O` | `1 * G_i = O` | that coordinate is unconstrained |
| `G_i = G_j` | `1 * G_i - 1 * G_j = O` | only their sum is constrained |
| `H = lambda * G_i` | `-lambda * G_i + 1 * H = O` | hiding fails: `r` and the value can be traded off; binding fails too, since the same relation re-opens the commitment |

Two properties, two words, and they are not interchangeable: *binding* is what a known relation
between value generators breaks, *hiding* is what a relation involving the blinding generator
breaks. The generator doc in `src/pcs/toy.rs` now names each failure separately instead of calling
both of them "the blinding generator's business".

So `generators_are_reproducible_and_distinct` asserts distinct and non-identity for the same reason.
Note the sufficiency of "non-identity" depends on the group order being prime: in `Z/8`, the element
`4` is not the identity and has order 2.

## A test that shares the suspect primitive only verifies the wiring

First version of the scalar-multiplication check:

```rust
assert_eq!(msm(&[s], &g), Point(s * g[0].0));   // both sides call Mul
```

(The slice `&g[0..1]` was written first and then dropped: `g` holds one point already, and `&Vec<T>`
coerces to `&[T]` on its own.)

`msm`'s body is `acc += s * p.0`, so an error inside `Mul` cancels out and the assertion still
passes; it constrains the loop and the wrapping, nothing else. Kept, but labelled for what it is, and
joined by a test that reaches the same claim through addition instead:

```rust
let mut three_times = Point::identity();
for _ in 0..3 { three_times = three_times + g[0]; }
assert_eq!(msm(&[F::from_u64(3), ZERO], &g), three_times);
```

Now a wrong `Mul` has to break `Add` as well to hide. The rule: before calling a comparison an
oracle, check which layer both sides pass through -- if it is the layer under test, it is a wiring
test wearing an oracle's clothes.

The first comment on that test called it an "independent check" because `F * RistrettoPoint` is
dalek's multiplication. That is true of the primitive and false of the code path: both sides call
our `Mul`. The word was doing the work the test could not. (The comment's rewording is its own
record: `2026-11-24-one-fact-per-sentence.md`.)

## The toy is a commitment, not a polynomial commitment

`pcs::toy` has `setup`, `commit`, `open`, `eval_prove`, `eval_verify`. Only the first three are
Pedersen; `eval_prove` sends the whole vector and `eval_verify` recomputes both the commitment and
the extension, so the verifier's cost is `O(n)`. Succinct evaluation is what `hyrax` will add on top
of the same primitive, which is why the toy is documented as a stand-in and why it must never produce
the `2^20` numbers.

Two smaller choices: `eval_prove` takes `_pp` even though the toy ignores it, so `protocol.rs` will
not need editing when the scheme is swapped; and `Point`'s tuple field stays private (no
`Point::new`), so dalek's types do not appear in the public surface.

## Files touched

| File | Change |
|---|---|
| `src/group.rs` | `Point`, `generators`, `msm`, `Add`; 8 tests including the repeated-addition oracle |
| `src/pcs/toy.rs` | `Params`, `Commitment`, `Opening`, five functions; 5 tests |
| `scripts/mutate.py` | four mutations: `open`/`eval_verify` `&&` -> `||`, dropped blinding, dropped scalar |
| `src/group.rs` (comments) | `msm` doc: what the tests pin (functional contract) and what they cannot (timing) |
