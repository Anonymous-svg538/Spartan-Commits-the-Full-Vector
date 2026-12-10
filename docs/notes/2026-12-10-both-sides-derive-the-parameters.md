# Both sides derive their own parameters

## The question

"Is `pp` a free parameter for the prover, and then entirely under the prover's control?" The answer
chain is: the paper's setup is `pp <- PC.Setup(1^lambda, log m)` (Figure 7, printed p. 20); `pp` must
never be attacker-chosen, because binding dies with any known discrete-log relation among the
generators; and in this scheme `pp` is a pure function of `m`, which the transcript already binds
via `labels::SHAPE` -- so `pp` can be derived rather than received.

`verify` had nothing to receive: it took `&hyrax::Params` and never checked them. The guarantee that
the prover cannot forge a `Params` rested on Rust privacy (private fields, no `from_bytes`) plus a
constant `SEED` -- properties of the code that happen to hold today, not of the API. One constructor
added to `Params`, or the seed made a parameter, would turn the same free argument into a binding
hole with no test turning red.

## The decision (2026-12-10)

`verify(inst, proof)` derives its own copy with `encode` and no longer takes `pp`. `prove` followed
the same day: `prove(inst, w)` and `prove_with_lying_sum2(inst, w, lie)` derive too, so the only
parameter slot a caller could fill wrongly is gone from both sides. The two retention reasons
`prove` started the day with dissolved on inspection: the paper's syntax passes the Setup *output*
to the prover, and folding a deterministic Setup into the function keeps exactly that; and once the
precomputation left `Params` (below), there was nothing left to reuse across calls -- the argument
could carry only `encode(inst)` itself, which is the same repo principle that removed `coins` from
`verify` (`SPARTAN_PLAN.md` section 14.2: make the wrong input inexpressible instead of checking
it). A real SRS with a trapdoor, if one ever arrives, will add the parameter back.

To make the derivation cheap for the verifier, `hyrax::Params` no longer carries the prover's
precomputation: `setup` builds only the generators and the layout, and `commit` builds its
`VartimeRistrettoPrecomputation` tables per call (about 6 ms and 12 MB at `2^20`, against the
roughly 3 s they save across the row MSMs -- `docs/divergences.md` entry 3 and
`2026-12-03-the-commitment-goes-vartime.md`).

## The options weighed

| option | good | bad |
|---|---|---|
| keep `pp` on both sides and check `is_canonical_for` at the entrance | catches a forged `Params` if a constructor ever appears | the check must derive `generators(SEED, cols)` -- the same cost as deriving `pp` -- and then throws them away |
| derive inside `verify` and `prove` (chosen) | the hole class disappears: there is no parameter slot to fill wrongly | about 6 ms per verification (3% of the 210 ms verifier at `2^20`), 12 ms per proof (0.3% of the prover) |
| absorb a `pp` digest into the transcript | would pin a real SRS later | pointless today: `pp = f(m)` and `m` is already absorbed, so a digest adds nothing |

Why the constraint is real: binding needs generators with no known discrete-log relation, so `pp`
may only come from a Setup or from deterministic hash-to-curve under a constant seed -- never from
a caller's argument on either side.

## Files

| file | change |
|---|---|
| `src/pcs/hyrax.rs` | `Params` loses `pre` (the struct doc says why a cache does not belong to the public parameters); `setup` builds generators and layout only; `commit` builds the tables per call |
| `src/protocol.rs` | `verify`, `prove` and `prove_with_lying_sum2` all drop `pp` and derive `encode(inst)`; the private `verify_on` / `prove_on` still take `pp` (their tests inject transcripts); both doc comments explain why `pp` is not an argument |
| `tests/`, `benches/snark.rs`, `examples/cubic.rs`, `fuzz/fuzz_targets/parse.rs`, `difftest/tests/` | call sites lose `let pp = encode(&inst);` and pass two arguments; fixtures that carried `Params` stop carrying it (`redteam::accepted`, `properties::honest`, the fuzz `instance`) |

## Measured

Hash-to-curve for `cols` generators, and the precomputation build, on this machine, release build,
five runs, median (a scratch probe, 2026-12-10):

| `cols` | `generators()` | `Precomp::new` |
|---|---|---|
| 1024 (`2^20`) | 5.6 ms | 6.1 ms |
| 2048 (`2^22`) | 11.2 ms | 11.5 ms |

The verifier's new cost is the first column (it builds no tables); the prover's is the sum (it
commits, so `commit` pays the second column too). The `setup 0.48 s` figure in `docs/acceptance.md`
layer 4 is not `hyrax::setup` -- nothing in `tests/` or `benches/` times that call under that name,
and the two measured components above are two orders of magnitude smaller.
