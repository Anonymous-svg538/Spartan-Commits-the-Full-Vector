# Where this crate diverges from the paper

Everything else follows §4 and §5.1 without reinterpretation. This file records each place where
the implementation deliberately does something the paper does not, because a reviewer has to be
able to tell "we chose this" from "we got it wrong".

Each entry states what the paper does, what we do, what replaces the property the paper got for
free, and where the reasoning is recorded.

## 1. The commitment covers `Z`, not `w` (2026-11-23)

| | |
|---|---|
| Paper | WLOG `|w| = |io| + 1`; commit to `w` alone (steps 1 and 12-14); evaluate `Z(ry)` by `(1 - ry[0]) * w~(ry[1..]) + ry[0] * (io,1)~(ry[1..])` as printed on the page numbered 19 (Definition 2.2's `z = (io, 1, w)` ordering would swap the two terms). Upstream follows the printed form by laying its `z` out as `(vars, 1, inputs)`, so the verifier recomputes the public half itself |
| This crate | commit to `Z = (io, 1, w)` as one vector of `m` entries and settle `Z~(ry)` directly; no closed form, and no `m/2` split -- but the public part must be a power-of-two block (see below) |
| Replaces | the closed form is the only place the verifier ties the committed vector to the statement. `verify` now evaluates the committed vector at a point of the transcript's choosing whose leading coordinates are zero -- which zeroes `eq~` at every index outside the public block -- and compares the value with its own `(io, 1)`'s extension at that point, through a second Hyrax evaluation. A wrong prefix therefore passes with probability at most `k/|F|`, `k = log2(|io| + 1)` (Schwartz-Zippel on the difference of the two extensions, which is multilinear in the block's `k` coordinates; `1/|F|` in the usual case of one or two public entries) rather than never. The block must be aligned, so `Shape::public_block_bits` requires `|io| + 1` to be a power of two (asserted on every use, not only in `Instance::new`, whose constructor is not the only way to build an instance); a caller with `k` public inputs pads them with zeros. Before Hyrax this was an exact comparison, because `toy`'s opening carried the whole vector |
| Why | the paper's layout needs `|w| <= m/2`, which for a witness of `2^20` forces `m = 2^21` -- twice the paper's cube, so the `2^20` comparison would measure padding we added; it also forces every fixture to invent a public block of size `m/2`, which no real circuit has. Note that the paper's own evaluation does not satisfy the WLOG either: §9.1 reports `|io| = 10` with `m` up to `2^20`, so `|w|` is about `m`, not `m/2` |
| Cost | commitment over `m` instead of `m/2`, i.e. a factor about `sqrt 2` on a `sqrt(N)`-sized commitment, plus a second evaluation proof (128 bytes per halving round: 1,280 B at `m = 2^20`), plus the padding rule on the public input. That rule is not free and it is the mirror of the paper's: the cube is `next_pow2(|w| + |io| + 1)`, so a witness that already fills a power of two overflows into the next one -- `|w| = 2^20` with ten public entries gives `m = 2^21`, the same doubling the paper's layout imposes. The saving appears only when the caller leaves the room: `|w| = 2^20 - 16` keeps `m = 2^20` here where the paper's layout needs `2^21`. Both layouts pad; this one pads `(io, 1)` up to a power of two and the paper's pads the public half up to `|w|`. The two pads of this layout are ordered and the first can cost the second: `Shape::for_circuit` applies both in that order, because asking for `m` alone from an unpadded `num_io` gives a shape `Instance::new` rejects |
| Recorded | `docs/notes/2026-11-16-z-layout-vs-closed-form.md`, "Decision (2026-11-23)"; `docs/notes/2026-12-01-hyrax-wiring.md` for the evaluation form the check took; and in the code itself -- the `protocol` module docs, the public-block check in `verify_on`, `public_block_point` and `public_block_at`, the `Instance::new` guard on `|io| + 1`, and the `commitment` field of `proof::Proof` |

Consequences to keep in mind while reading the code: `Spartan::verify` has one check the paper's box
does not, and `tests/tamper.rs` carries a case with no paper counterpart -- the same proof under a
different `io` must be rejected.

### Why the block has to be aligned, and what removing that would cost

The verifier compares `Z~(r)` against its own `(io, 1)` at a point `r` whose leading coordinates are
zero. That works because `Z~(r) = sum_b Z(b) * prod_i eq(r_i, b_i)` is a product-form weight: it is
constant on the subcubes that `r`'s coordinates pin, so `r` can select a subcube and nothing else. An
aligned block is a subcube; a block of 11 entries is not, and no single point evaluation can weigh
exactly its first 11 entries.

Five ways not to require alignment, and what each costs at `m = 2^20`, `|io| = 10`:

| route | mechanism | cost |
|---|---|---|
| pad the block (this crate) | `Shape::for_circuit` pads `(io, 1)` from 11 to 16 entries | 5 zero entries; the cube doubles only if the circuit sat exactly on the boundary |
| binary decomposition | a prefix of length `ell` is `popcount(ell)` aligned chunks, so the verifier asks for `popcount(ell)` point evaluations instead of one | 2 extra evaluation proofs here (3 chunks): +2,560 B, 6.6% of the 38,820 B proof, plus 2 more openings and a soundness term of `3k/|F|` |
| the paper's closed form | commit `w` alone and evaluate `(1 - ry[0]) * (io,1)~(ry[1..]) + ry[0] * w~(ry[1..])`; the verifier's side is then a sparse evaluation with no constraint at all (`r1csproof.rs:457-466`) | the committed second half is zero-padded from `|io| + 1` to `|w|` -- 2^20 - 11 entries -- and `|Z| = 2|w|` |
| random sub-block sampling | let the verifier pick one aligned power-of-two sub-block of the block and check only that | **not sound**: aligned blocks partition the range, so a wrong entry is caught with probability `1/#blocks = 2^t/ell <= 1/2`; reaching `2^-40` takes about forty openings, ~51 KB, more than the whole proof |
| a univariate reading of the block | treat the block as the coefficients of `u(X) = sum_{i<ell} Z_i X^i`, have the verifier pick `r` and check `u(r) = sum_{i<ell} b_i r^i`; works for any `ell`, no padding and no prefix split | `u(r)` is the linear functional `sum_b Z(b) r^b`, which is product-form (`r^b = prod_i (r^{2^i})^{b_i}`) but is **not** a point evaluation -- the two disagree because a point evaluation puts `1 - r_i` on the zero branch and this puts `1` there; so it needs its own degree-2 sum-check plus one more `Z~(rz)`: about 2,560 B (6.6%) and a third sum-check |

### The count of zeros is not the quantity that matters

It is tempting to say this layout pads fewer entries, and at the boundary that is false. The two zeros
are different quantities and the order matters: the public block is padded first (from `k` to `2^k - 1`),
then `m = next_pow2(2^k + v)`, then the witness is padded to fill the cube.

Note what `v` is: the number of **private variables the circuit declares**, not the length of some witness.
The direction is circuit -> layout -> witness. R1CS fixes `(v, k, nonzeros)` before any assignment exists;
`m` is computed from that at encode time, enters the transcript, and both sides run at it. The prover's
witness is then whichever assignment fills those `v` slots, and the zeros below stand for private
variables no constraint mentions. Both pads are in the table, because summing them hides which one a
circuit is paying for:

| k | v | block | public pad | m | witness pad | zeros | paper's zeros |
|---|---|---|---|---|---|---|---|
| 1 | 2^20 | 2 | 0 | 2^21 | 1,048,574 | 1,048,574 | 1,048,574 |
| 1 | 2^20 - 2 | 2 | 0 | 2^20 | 0 | **0** | 1,048,574 |
| 10 | 2^20 | 16 | 5 | 2^21 | 1,048,560 | 1,048,565 | 1,048,565 |
| 10 | 2^20 - 16 | 16 | 5 | 2^20 | 0 | **5** | 1,048,565 |
| 10 | 2^20 - 11 | 16 | 5 | 2^21 | 1,048,571 | 1,048,576 | 1,048,565 |
| 1000 | 2000 | 1024 | 23 | 4096 | 1,072 | 1,095 | 1,047 |

The first row is the one to read twice: one public entry needs no public padding at all, and `m` still
doubles, because the constant `1` and the public entry need two slots that `v = 2^20` private variables do
not leave. The second row is a circuit with `v = 2^20 - 2`, i.e. two slots of slack, and it is the only
reason this crate's `2^20` row is comparable to the paper's: the fixture deliberately declares two fewer
private variables, so the constant and the public entry fit.

What this layout never does is make the cube larger: `next_pow2(2^k + v)` is at most
`2 * next_pow2(v)`, which is the paper's `|Z|`, so the prover's cost -- proportional to `m`, not to the
number of zero entries -- is never above the paper's. Equality holds exactly when `|w|` is a power of
two, which is the case the paper's own rounding already pays for.

A second consequence: **a witness does not have to be a power of two long here.** Upstream asserts
`num_vars.next_power_of_two() == num_vars` at shape construction, so a circuit with 1000 private variables
has to declare 1024 and its `|Z| = 2*|w|` becomes 2048 entries; this crate's cube is
`next_pow2(|io| + 1 + 1000) = 1024` and its witness is `1024 - |io| - 1` entries, which is not a power of
two when `|io| > 1`. For a circuit with thirteen private variables and one public entry the difference is
16 against 32 entries -- the cube, the commitment and the prover all halve. `tests/witness_length.rs` pins
this as behaviour rather than as a claim.

One property follows from `m` being an input rather than an output, and it is worth naming: **padding here is
placement, not growth**. The cube is fixed by `Shape::for_circuit` before any witness exists, every zero goes
into a slot that is already accounted for, and the total length never moves afterwards. Upstream assembles the
total inside `prove` (`z.len() = 2 * vars.len()`), so a witness of the wrong length changes the total silently --
no call site compares it with the shape, and the failure surfaces as a commit-time assertion or an unverifiable
proof rather than as a length mismatch. The price of fixing it early is that the sizes must be known before the
witness exists, which is why zero slack doubles the cube (`Shape::for_circuit`) instead of being absorbed later.

So the saving is not in zeros; it is in **avoiding the boundary**. A witness that leaves room (say
`|w| = 2^20 - 16` with ten public entries) keeps `m = 2^20` here where the paper's layout needs `2^21`,
which is a factor of two on the prover. A witness that fills its cube pays the same doubling either way,
and `Shape::for_circuit` exists so that the caller can see which of the two it built before spending the
memory. What each half of that costs, measured: `docs/notes/2026-12-04-what-a-padded-entry-costs.md`
-- a zero entry is about 8% of a real one in the commitment, and the doubling is 2.7x the prover.

So the alignment requirement is not a limitation of this crate relative to the paper; it is the same
padding, moved and shrunk. The paper pads the committed half up to `|w|`; this crate pads the public
block up to the next power of two, which is at most `2^k - 1 - k` entries -- five, for ten public
inputs. Random sampling of sub-blocks is not a cheaper variant of the decomposition but a different and weaker
statement: the prover commits first, so it can put the wrong entry exactly where the sampled block is not,
and the check is a lottery with at worst half the tickets.

The binary decomposition and the univariate reading are both cheaper than padding for a circuit that
sits on a boundary, and neither is taken: each buys a factor of two in a case the paper does not
handle either, at the price of changing the shape of the protocol (a third sum-check, or up to
`popcount(ell)` extra openings and their error terms). What decides against them is not the cost but
that they are new machinery on the verification path, for a saving of five zero entries in the
common case.

## 2. The closing check is the unblinded form of Hyrax's eq. (17) (2026-12-01)

| | |
|---|---|
| Paper | Hyrax Figure 7 (Appendix A.3) step 5 checks `(U^c * beta)^a * delta == (g * g^a)^{z1} * h^{z2}` -- a Schnorr-style challenge-response with the prover's auxiliary commitments `beta`, `delta` and three blinders. The value `y` is hidden behind them, and the vector `a` is itself committed as `tau = Com(y)` |
| This crate | `eval_verify` ends with `claim * g_0 == a_0 * squashed`, i.e. `v * g_0 == a_0 * T'` |
| Replaces | the same relation, `y = a . x`. Expanding (17) by generator leaves only the `g`-hat exponent as content (`c*a*x + d == d + c*y`); the other two cancel identically. With no blinding, public `a = chi(r_low)`, and `v` computed by the verifier from the round messages, (17) collapses to `y = a . x`, whose multiplicative form is ours |
| Why | carrying `beta`, `delta` and three blinders adds four group elements and a Schnorr round for a property (hiding) that `docs/zk-gap.md` says v1 does not provide |
| Cost | none on soundness; the check is not zero-knowledge, which is the v1 decision. At `a_0 = 0` it degenerates to `v == 0`, whose noise floor is about `1/|F|` |
| Recorded | `docs/notes/2026-12-01-paper-closing-check-eq17.md`; Hyrax reading guide section 4.3.1; the comment above the equation in `pcs/hyrax.rs` |

## 3. The commitment uses variable-time MSM with precomputation (2026-12-02, decided 2026-12-03)

| | |
|---|---|
| Paper | reports a 4.5 s prover at `2^20` for the NIZK tier (sec. 9), which needs a multiscalar multiplication faster than one scalar multiplication per point |
| This crate | `hyrax::commit` calls `group::msm_precomp`, which is dalek's `VartimeRistrettoPrecomputation` over the fixed generators. Every other MSM in the crate (`eval_prove`, `eval_verify`, `pcs::toy`) still goes through `group::msm`, the constant-time Straus |
| Replaces | the constant-time choice this entry recorded until 2026-12-03. What it gives up: the scalars -- witness entries -- shape the memory access and the number of additions, so the prover's timing carries information about `z` |
| Why that is acceptable here | this crate is not zero-knowledge: its proof already hands the verifier `ell_1 + 1` linear functionals of `w` per round plus three opened values, and repeated proofs recover `w` (`docs/zk-gap.md`). The constant-time MSM protected those coefficients from an observer who never sees the proof, which is a narrower threat than the artifact's own leakage. Implementing the zero-knowledge transform makes constant time mandatory again -- that is the condition for revisiting this entry |
| Cost | measured at `m = 2^20`, five runs, after the change: prover median **6,606 ms** [6,581, 6,643], **1.47x** the paper, **inside** the 9 s tolerance of `docs/acceptance.md` layer 4. On this machine against the pinned upstream: 7,353 ms against 3,319 ms -- **2.2x**. The commitment itself went 6.20 s -> 2.89 s, 2.03x. Entry 4 then halved the prover again (3,857 ms); the stage split in the last row is from this point, before that second change |
| The measurement trap | the bench that motivated this change first reported 12.2x, from scalars built out of small counters: variable-time MSM skips zero windows, so sparse scalars flatter it enormously. Dense scalars (a SHA3 digest per entry) at the real shape give 2.04x, matching `commit` in situ. Any future timing of a variable-time routine here must use witness-shaped scalars |
| What is left | at `2^20` the prover splits into `commit` 2.89 s (44%), sum-check #1 1.90 s (29%), `v_abc` 0.27 s, sum-check #2 1.16 s (18%), the two evaluation arguments 0.36 s -- the two sum-checks are now more than the commitment. The commitment is now the *second* piece. The sum-check's per-round fold was suspected of costing its allocation (a fresh table per factor per round); measured, that is 6% (1.06x against an in-place fold, 140 of the proof's 1,499 allocations), and the fold's write traffic runs at 1.5 GB/s against memory that is ten times faster. What the sum-check does cost is multiplication: 65 ns each, exactly proportional to the multiplications per index (260 ns/visit for one factor, 608 for the shape of `G`), and `F` is no slower than raw `Scalar`. That makes the field layer the remaining lever -- 3.9 s of the 7.25 s prover is this crate's own field arithmetic (`docs/notes/2026-12-03-what-the-fold-actually-costs.md`) |
| Recorded | `tests/numbers.rs`, `benches/snark.rs`, `docs/acceptance.md` layer 4, `docs/notes/2026-12-03-the-generators-are-the-reusable-intermediate.md` (the measurement) and `docs/notes/2026-12-03-the-commitment-goes-vartime.md` (the decision, with what it costs to revert) |

## 4. The field arithmetic is this crate's own 4x64 Montgomery -- the reference does the same (2026-12-03)

| | |
|---|---|
| Paper | §9 (printed p. 33) says the implementation borrows scalar arithmetic from another codebase and measures it **10x faster** than `curve25519-dalek`'s, whose scalars are bytes for fast curve operations. The pinned crate does exactly that: `src/scalar/ristretto255.rs` is a four-limb Montgomery field adapted from the bls12-381 crate, not dalek's |
| This crate | `field::F` is four 64-bit limbs with CIOS Montgomery reduction, written here; it measures **14.6 ns** per multiply against dalek's **66.5 ns**. So this entry is not a divergence from the reference -- it is the same design choice -- but it *is* a divergence from what this crate did before 2026-12-03, and from dalek's documented constant-time guarantee. The old implementation is kept as `field_legacy`, compiled only for tests |
| Replaces | dalek's documented constant-time multiplication -- which the reference gave up too. The new code branches on nothing in `add`/`sub`/`mul`/`sq`/`inv` (the conditional subtraction is a mask, and `inv` uses a fixed exponent); the visible branches are `from_bytes`'s canonicity check (public bytes) and `batch_inv`'s zero test, which the old implementation had too. No constant-time claim is made or audited for the new code |
| Why that is acceptable here | the same argument as entry 3, and more strongly: this crate's proof already hands the verifier linear functionals of `w` (`docs/zk-gap.md`), so the coefficients a timing observer could recover are not secret from the party that sees the proof. Implementing the zero-knowledge transform is the condition for revisiting both entries |
| Cost | at `2^20`, five runs: prover **6,606 -> 3,857 ms** (0.86x the paper), verifier **585 -> 210 ms** (0.57x); on this machine against pinned upstream, prover 4,040 against 3,235 ms (1.2x) and verifier 214 against 325 ms (0.7x). Proof bytes unchanged to the byte, which `tests/golden.rs` enforces |
| How it was verified | pinned bytes before the switch; `add`/`sub`/`mul` compared with dalek over every pair of 209 inputs, plus `pow`, `inv`, `batch_inv`, 500 wide reductions and a 1000-step chain; the behavioural contract runs against both implementations; five new mutants |
| Recorded | `docs/notes/2026-12-03-a-second-field-that-is-4-5x-faster.md`, `docs/notes/2026-12-03-the-field-was-the-prover.md`, `tests/golden.rs`, `src/field_legacy.rs`. **Corrected the next day, 2026-12-04**: this entry first said the paper's numbers were measured with dalek's `Scalar`; they were not, and the reference's own scalar module was found while measuring its zero-knowledge tier |

## How to add an entry

One section per divergence, same four fields. "What replaces the property" is the field that
matters: a divergence with nothing in that slot is a soundness hole that happens to compile.
