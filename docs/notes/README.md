# Notes

One file per decision, measurement or trap that is not visible from the code alone. They are
written for someone who has just opened the repository and has not read the paper, so each one
states the situation first and the conclusion second.

`000-template.md` is the shape to copy. Name new notes `YYYY-MM-DD-short-topic.md`, where the
date is the day of the decision, not of the last edit: a note keeps its name, and later
corrections go under a `Revised YYYY-MM-DD:` line at the top.

One change, one file. Several unrelated decisions taken on the same day get several files, not one
file with several sections: a reader looking for the reason behind a line of code should find it by
its own title, and a growing catch-all note loses the connection between a paragraph and the change
it explains.
| Note | What it settles |
|---|---|
| `2026-11-16-dalek-scalar-api.md` | Three places where `curve25519-dalek`'s `Scalar` API differs from what one expects |
| `2026-11-16-eq-evals-provenance.md` | Where the doubling recursion in `eq_evals` comes from, and what pins it |
| `2026-11-16-g-is-degree-3.md` | Why `g_eval` is not the multilinear extension of the `g_cube` table |
| `2026-11-16-toy-field-expectations.md` | Values computed over `F_1009`/`F_101` and how they must be re-derived over the real field |
| `2026-11-16-z-layout-vs-closed-form.md` | `z = (io,1,w)` vs the paper's closed form; decided 2026-11-23 to commit to all of `Z` (option B) and add a public-prefix opening -- the first deliberate divergence from the paper |
| `2026-11-17-hash-to-field-bias.md` | The statistical distance of `from_wide`, corrected (it is not a soundness figure) |
| `2026-11-17-scalar-mul-on-f.md` | Why scalar multiplication in `group` respects the field's arithmetic |
| `2026-11-18-poseidon2-matrix-tricks.md` | What the Poseidon2 appendix's matrix trick would and would not buy this project |
| `2026-11-21-triplet-alignment.md` | Why `TripletMat`'s three vectors are private, why zero values are rejected |
| `2026-11-21-what-we-do-not-test.md` | The degree bound and caller-owned properties are not tested, and why |
| `2026-11-22-bind-not-fold.md` | Why binding a variable is called `bind` and not `fold`, and where "folding" still legitimately appears |
| `2026-11-22-doc-notation-and-missing-steps.md` | Use only the paper's notation (and map it to argument names); state when a protocol step is missing and who owns it; say which form of the protocol the code is |
| `2026-11-22-product-sum-and-summand.md` | What `plus`/`minus` correspond to in the paper, and where the representation is narrower than "a polynomial" |
| `2026-11-22-round-messages-and-folding.md` | Round messages store values not coefficients; binding works on factors (decided 11-18, written down 11-22) |
| `2026-11-22-sample-points-and-ownership.md` | Sample points are fixed at `0..ell`; who keeps the previous table; why the bit order stayed big-endian; the off-node assertion message |
| `2026-11-23-group-and-toy-commitment.md` | Generator derivation from a seed; why no generator may be the identity; a test that shares the suspect primitive only checks wiring; the toy is a commitment, not a PC |
| `2026-11-23-messages-state-a-requirement.md` | Assertion messages name the requirement, not the shortfall; `assert_eq!` prints the values |
| `2026-11-23-name-the-direction-the-output-is-indexed-by.md` | `row_weights` -> `col_weights`: named after the output's index; `rs` -> `r_abc`; `M` vs `m` |
| `2026-11-23-step-numbers-follow-the-protocol-box.md` | The module header groups the steps as the paper's box does, each challenge sampled in its own place |
| `2026-11-23-tag-every-public-item-with-its-step.md` | Every public item, constant and test opens with the protocol step it serves |
| `2026-11-23-the-parameter-that-is-a-table-not-a-point.md` | `col_weights` takes the eq table, `eval` takes points -- same `&[F]`, different things; the vacuous test replaced |
| `2026-11-23-w-is-the-witness.md` | The paper's `w` stays reserved for the witness; the merged weight table is `weights` |
| `2026-11-24-one-fact-per-sentence.md` | A five-line test gets one-fact-per-sentence comments; accuracy is no licence for a paragraph |
| `2026-11-24-one-name-one-object.md` | `n`/`blind`/`values` each meant two things; `len`, `h`, `gens` now; the name-to-paper table; renames disarm mutations |
| `2026-11-24-transcript-and-fiat-shamir.md` | Why the challenge must be a hash of the whole prefix; framing (separator, lengths, labels); squeeze-and-fold; labels are ours, not the paper's; absorb samples not coefficients |
| `2026-11-25-batch3-wire-format.md` | The absorption order (interleaved challenges), the proof's fields, the hand-written byte format, and how the divergence is stated |
| `2026-11-25-transcript-recording.md` | Why a sponge state cannot be audited, so `record()` keeps a parallel list; not `#[cfg(test)]`, never inside the hash, and the fold bytes reduce to the returned challenge |
| `2026-11-26-byte-len-counts-actual-samples.md` | `byte_len` counts the samples each message actually carries; the `head` -> `fixed` rename |
| `2026-11-26-field-is-the-finite-field.md` | Struct members are members, not fields; 'field by field' -> 'segment by segment' |
| `2026-11-26-malformed-lives-with-the-error-type.md` | Inherent associated functions cannot be imported; the nine call sites spell the path |
| `2026-11-26-merlin-is-on-printed-page-32.md` | The Merlin citation sits after p. 31's footer; the page number fixed in five places |
| `2026-11-26-mutation-patterns-stale-after-renames.md` | Why `PATTERN x0 -- mutation stale` must not be read as a surviving mutation: two renames left two patterns matching nothing |
| `2026-11-26-parser-test-comments-state-reasons.md` | Two parser-test comments now say why: the forced shape, and why 0xff is structurally invalid |
| `2026-11-26-parser-test-fixtures-renamed.md` | `sample()` -> `minimal_proof()`; closures `round_g`/`round_m` -- one name, one object |
| `2026-11-26-proof-module-headline.md` | The module headline names its two subjects; 'the format' is the encoding; corrected 12-03 |
| `2026-11-26-reader-take-lifetime.md` | `Reader::take`'s `'a` lifetime is a statement, not a requirement; the cursor is `cur`, not `at` |
| `2026-11-26-the-guard-that-could-overflow.md` | A guard against huge allocations must not itself overflow; the 14 KB input that panicked in debug |
| `2026-11-26-the-opening-guard-comments-state-the-threat.md` | Guard comments lead with what is rejected, then why before allocation, then why checked |
| `2026-11-26-the-reverse-roundtrip-test.md` | bytes -> Proof -> bytes with hand-built bytes; circularity is why the first attempt did not count |
| `2026-11-26-the-verifier-rejects-an-extra-round.md` | The verifier's half of the extra-round claim, proven; the parser-only test deleted as redundant |
| `2026-11-26-tighten-is-err-to-the-variant.md` | `is_err()` passes for the wrong reason; parse tests assert `ProofMalformed` |
| `2026-11-26-two-sample-count-failures.md` | Too few samples cannot pin the polynomial; too many claims a degree the protocol refuses |
| `2026-11-27-blind-needs-uniformity-not-unpredictability.md` | Why a Pedersen blind is judged by its distribution, not by being unguessable |
| `2026-11-27-notes-per-change.md` | One change, one file; the batch-3 note was kept unsplit then, and was split 2026-12-06 (revised) |
| `2026-11-27-opening-bytes-preallocates.md` | Why `opening_bytes` must size its buffer up front: the blind append would reallocate a 32 MiB copy |
| `2026-11-27-opening-len-counts-the-blind.md` | Why `Opening::len()` is never 0 and `is_empty()` is not its complement |
| `2026-11-27-prove-with-callback.md` | Why the sum-check loop lives in `prove_with`, and both forms feed it a different challenge source |
| `2026-11-27-setup-counts-entries-not-variables.md` | Why `toy::setup(num_vars)` answers the paper's `PC.Setup(1^lambda, log m)`: entries vs variables |
| `2026-11-27-sumcheck1-label-comment.md` | Why one label can serve both a round message and its challenge: the tag byte, not the alternation |
| `2026-11-28-prove-on-rename.md` | Why `protocol::prove_with` became `prove_on`: two `prove_with` one import apart |
| `2026-11-28-prove-with-doc-wording.md` | Why that doc had to be restated rather than tidied: imperative voice and one colon doing two jobs |
| `2026-11-28-run-verifier-doc-wording.md` | Why "no other source" is about the challenge's input, not about who computes it |
| `2026-11-28-step-10-was-misplaced.md` | Step 10's `r_y` is drawn inside step 11; the label and both docs now say so |
| `2026-11-28-step-12-claim-comment.md` | Why step 12's comment states the line before the paper's difference |
| `2026-11-28-step-13-label.md` | Why the label over the last block of `prove_on` had to read "Steps 12-13" |
| `2026-11-28-step-2-on-both-sides.md` | Why the prover derives `tau` itself, and why the order makes that safe |
| `2026-11-28-step-8-and-9-split.md` | Why one comment could not label two protocol steps |
| `2026-11-28-the-encoder-in-step-5.md` | Why "the encoder guarantees T_1 = 0" pointed at nothing: it is Theorem 4.1, and the code checks it |
| `2026-11-28-verifier-opening-guard-comment.md` | Why `verify` checks the opening's length at all: memory-built proofs, and panics are not answers |
| `2026-11-28-verify-on-mirrors-prove-on.md` | Why `verify` gained a private `verify_on`, and what that lets the absorption test assert |
| `2026-11-28-what-goes-in-the-opening-comments.md` | Opening comment = whole-function facts; inline = why this line. Applied to `prove_on` and `verify` |
| `2026-11-29-deleted-test-still-cited.md` | A comment kept citing a deleted test; how to check for that rot |
| `2026-11-29-eval-takes-points-not-tables.md` | Why `Matrix::eval` wants points while `col_weights` wants a table, and what mixing them costs |
| `2026-11-29-fixtures-at-the-top.md` | Why the three fixtures of `protocol::tests` were collected at the top, and the acceptance-layer wording removed |
| `2026-11-29-hyrax-eval.md` | Hyrax evaluation: row squashing plus a halving dot-product argument, and the sign that was wrong |
| `2026-11-29-merged-claim-comment.md` | "happen to cancel the error" replaced by the condition `r_A d_A + r_B d_B + r_C d_C = 0` and its `1/|F|` probability |
| `2026-11-29-prefix-check-because-commitment-covers-all-of-z.md` | The prefix check exists because `io` is inside `Z`: the commitment ties the proof to no statement until compared |
| `2026-11-29-step-15-vs-16-17.md` | Step 15's labels say 16-17 (revised 12-02: same job, different mechanism); plus a stale paragraph that promised the transcript |
| `2026-11-29-step-6-evaluates-a-product.md` | Step 6 evaluates `Az`; the paper's definition is a partial sum over the second block -- same element, different role |
| `2026-11-29-two-proof-fields-had-no-tamper-test.md` | `v_z` and `rounds_m` were the two fields no tamper test touched; the tests added and why each asserts what it does |
| `2026-11-29-unit-vectors-pin-merged-claim.md` | Why random `r_abc` adds nothing to a linear form, and the unit vectors that do |
| `2026-11-29-where-a-swapped-commitment-is-caught.md` | Measured: a swapped commitment fails `RoundCheckFailed { round: 1 }`, i.e. steps 5/7, not the opening |
| `2026-11-29-why-the-fold-flag.md` | Why `labelled` carries a bool: one label serves both a message and its challenge |
| `2026-11-30-a-number-is-not-a-citation.md` | `[103]` alone is not a reference a reader can follow; name the work, then keep the number |
| `2026-11-30-commitment-to-bytes-preallocates.md` | Why `flat_map` flattens `[u8; 32]`, and why it was replaced by a sized buffer |
| `2026-11-30-dot-product-not-ipa.md` | Three names for one construction; the label now uses the paper's, with IPA expanded |
| `2026-11-30-escapes-ate-the-plan.md` | LaTeX 命令里的反斜杠被 Python 吃掉，弄坏了计划书两处公式；检测方法与规矩 |
| `2026-11-30-hyrax-layout-and-commitment.md` | Hyrax first half: matrix layout, `setup`, `commit`, `open`; and why the paper does not supply the construction |
| `2026-11-30-rows-named-two-things.md` | `rows` named both the count and the list of commitments; renamed the list |
| `2026-11-30-the-paper-means-two-papers.md` | Six uses of "the paper" across two papers; each now names which |
| `2026-11-30-two-absorb-rounds.md` | `absorb_round` in both PCS layers; which repeated names are interface and which are accidents |
| `2026-11-30-two-r-halves.md` | `Round`'s `r` collided with the point `r`; renamed to `left`/`right`, plus the derivation of the `c²`/`c⁻²` update |
| `2026-11-30-zero-challenge-both-sides.md` | Why the prover panics on a zero challenge while the verifier rejects; the `2^-252` behind it |
| `2026-12-01-a-test-subsumed-by-open.md` | A commitment-collision test `open` already implied; property moved into a comment |
| `2026-12-01-closing-check-is-one-equation.md` | `v*g_0 == a_0*T'` fixes one `u_0`, not two independently checkable facts |
| `2026-12-01-cube-values-not-vector.md` | The test helper named the container (`vector`); renamed for the role it plays, `cube_values` |
| `2026-12-01-fold-means-the-transcripts-fold.md` | `fold` belongs to the transcript; halving rounds are `halving` -- two comments reworded |
| `2026-12-01-hyrax-wiring.md` | Batch 3: `protocol` on Hyrax, the prefix check as a second evaluation, 39.2 KiB at 2^20 |
| `2026-12-01-paper-closing-check-eq17.md` | Hyrax's Figure 7 check is Schnorr-form eq. (17); ours is its unblinded, public-`a` specialisation |
| `2026-12-01-prefix-is-not-io.md` | `prefix` carried three senses; unified on "public block" (`public_block`, `_at`, `_point`, label, `Proof` field) |
| `2026-12-01-row-weights-column-indexed.md` | Row weights produce a column-indexed vector; `col_weights` is named for the output, not the weights |
| `2026-12-01-syntax-not-interface.md` | §2.4 states a *syntax*, not an "interface"; one word per thing |
| `2026-12-01-the-eval-point-docs-say-what-a-point-is.md` | `point: &[F]` is one coordinate per cube bit, rows first; both docs say so |
| `2026-12-02-batch4-numbers.md` | `2^20` measured: 40,100 B (0.82x) passes, prover 23.1 s (5.13x) does not; why time is printed not asserted |
| `2026-12-02-block-bits-guard.md` | `trailing_zeros` silently answers for a non-power-of-two block; one `public_block_bits` holds the assertion |
| `2026-12-02-cubic-example-reads-files.md` | The cubic example becomes a runnable demo with optional file input; parser stays out of the crate |
| `2026-12-02-how-upstream-takes-an-instance.md` | Upstream libspartan also has no CLI: the API is the boundary; and 4.5 s / 48 KB is the NIZK tier, not the SNARK tier |
| `2026-12-02-no-private-citations.md` | Shipped files cited the out-of-repo plan; the rule and the in-repo home for each kind of claim |
| `2026-12-02-pp-was-only-params.md` | `Pp` forwarded `hyrax::setup` and its doc cited a `(pp, vk, pk)` split the paper does not have |
| `2026-12-02-public-eval-field.md` | The second eval proof's field: `public_block` -> `block_eval` -> `public_eval`, and what stayed a block |
| `2026-12-02-rounds-vs-halvings.md` | "round" did three jobs: message lists, halving count, byte count -- one word each now |
| `2026-12-02-testing-the-second-eval.md` | The step-15 check had no test that could fail; tampering `public_eval` gives it one |
| `2026-12-02-three-slices-named.md` | `from_bytes`' three slices, taken two ways; the first fix removed the wrong name |
| `2026-12-02-wire-size-and-its-parser.md` | `byte_len` matched `to_bytes` on 12 shapes + 9 hand-built proofs |
| `2026-12-03-a-comment-that-explained-a-rejected-writing.md` | A comment described an assertion that was not written; comments explain the code in front of them |
| `2026-12-03-a-killed-test-run-keeps-the-binary-locked.md` | An interrupted test run leaves the exe alive; LNK1104 points at the linker, not the process |
| `2026-12-03-a-second-field-that-is-4-5x-faster.md` | 4x64 CIOS Montgomery, test-only, 14.6 ns against dalek's 66.5; two bugs found by the comparison, one of them in the test |
| `2026-12-03-build-layout-housekeeping.md` | Why `difftest` is excluded (four measured reasons) and why `.gitignore` needed `target/` without an anchor |
| `2026-12-03-license-and-readme.md` | LICENSE was declared but absent; the README was three milestones stale and now states its limits |
| `2026-12-03-line-continuations-eat-indentation.md` | A `\` continuation bakes indentation into a printed literal; one message per println! (second time in two days) |
| `2026-12-03-pulling-the-factor-out.md` | `G` as `eq*(Az*Bz - Cz)`: one table and two multiplications fewer, 0.8% on the clock -- and the arithmetic-density hypothesis falsified |
| `2026-12-03-the-check-that-was-a-second-traversal.md` | `sum G = 0` was checked by two extra cube passes (0.61 s); it is `g_1(0) + g_1(1)`, already in round 1's message |
| `2026-12-03-the-commitment-goes-vartime.md` | The decision: variable-time MSM with precomputed tables; the 12.2x bench was measuring its own sparse scalars (real ratio 2.04x), and the prover lands at 1.60x the paper |
| `2026-12-03-the-differential-layer.md` | Layer 3 implemented against the pinned upstream; the data-level item is unreachable through its API |
| `2026-12-03-the-field-was-the-prover.md` | The switch: prover 6,606 -> 3,857 ms (0.86x the paper), verifier 585 -> 210 ms, bytes identical |
| `2026-12-03-the-generators-are-the-reusable-intermediate.md` | Fixed generators allow a precomputation worth 12.2x -- vartime only; a hand-written constant-time version measured 2.4x slower |
| `2026-12-03-the-golden-bytes-before-the-rewrite.md` | Pins proof bytes at three sizes and the field's edge-case outputs before the representation changes; both red checks bite |
| `2026-12-03-the-intermediates-that-were-recomputed.md` | Six `eq` tables where two suffice cost the verifier 37% (910 to 604 ms); the prover repeated `mac_vecs` and `eq_x` |
| `2026-12-03-the-msm-was-70-percent.md` | Stage timing found the commitment at 70% of the prover; the constant-time multiscalar routine gave 1.80x, 23,360 to 13,009 ms at 2^20 |
| `2026-12-03-the-parts-that-are-the-same-code.md` | The five pieces layer 3 wanted to compare are literally the same loop upstream; the three real differences, and where each is recorded |
| `2026-12-03-the-size-test-refuses-to-run-in-debug.md` | 2^16 size test: 2.6 s optimized against 217 s unoptimized, so it fails fast in debug instead of hanging |
| `2026-12-03-the-sumcheck-bench.md` | The stub bench becomes a real one: linear in `m`, G/M gap is factors x passes, level drifts |
| `2026-12-03-the-sumcheck-single-pass.md` | One traversal per round: sum-check #1 1.52x, prover 13,009 to 11,132 ms; the rest is arithmetic density (20 vs 6 multiplications per entry) |
| `2026-12-03-the-verifier-line-names-the-acceptance-doc.md` | The verifier's 'no threshold' line names `docs/acceptance.md`, not 'layer 4' |
| `2026-12-03-three-cleanups.md` | Dead `sorted`, missing `#[must_use]`, duplicated factor length; one list item was already fixed |
| `2026-12-03-what-kind-of-snark-this-is.md` | NI argument of knowledge, not zkSNARK and not succinct verification; the soundness pieces and the definition of knowledge soundness |
| `2026-12-03-what-layer-1-registers.md` | Layer 1 went from 8 to 13 invariants (PCS, field, transcript were unregistered); one citation was stale |
| `2026-12-03-what-the-first-differential-test-asserts.md` | The item-1 test: full protocol on both sides of the negative case, magic numbers replaced by a derived `w1`, `is_sat` calls reworded as fixture preconditions |
| `2026-12-03-what-the-fold-actually-costs.md` | The fold's allocation is 6%; the sum-check is multiplication-bound at 65 ns each, which corrects two earlier notes |
| `2026-12-03-why-bytes-cannot-be-compared.md` | Upstream's blinders come from `OsRng`, so there is no byte string to compare; the size gap is `§8`, not a defect |
| `2026-12-03-why-upstream-is-faster.md` | Upstream's own profile output against ours: its advantage is a 14x sum-check, not the curve; the commitment gap is 2.1x and partly unexplained |
| `2026-12-04-the-gate-that-missed-the-bench.md` | `cargo test` never compiles benches and clippy sees no runtime assertion: `scripts/check.py` now runs them |
| `2026-12-04-the-measurement-that-only-means-something-in-release.md` | `the_2_20_numbers` refuses in debug (40 min); the rule is refuse when the output is the artifact, shrink when it is an assertion |
| `2026-12-04-the-padded-path-runs-end-to-end.md` | Ten public entries, padded to fifteen: the block's padding slots are exercised and pinned |
| `2026-12-04-the-padding-is-visible-in-the-api.md` | the layout's two ordered pads (`Shape::for_circuit`, not `cube_for`); the same-machine table's cubes differ (2^20 vs 2^21) |
| `2026-12-04-the-value-the-verifier-can-compute.md` | Round messages drop `g(1)`: proof 40,100 -> 38,820 B, detection moves to the final claim, and the refusal check becomes the rows |
| `2026-12-04-what-a-padded-entry-costs.md` | a zero in the commitment costs 8% of a real entry (vartime MSM); crossing 2^20 to 2^21 costs 2.7x the prover |
| `2026-12-04-what-zero-knowledge-would-cost.md` | The reference's field is also 4x64 Montgomery (correction to entry 4); §8 costs 8x the prover and 3x the proof in the paper, 6.4x measured here |
| `2026-12-05-the-measurement-test-that-survives-the-editors-button.md` | The second panic-guard (boundary.rs) turns the smoke-run pattern into an acceptance.md rule: shrink and label, never refuse |
| `2026-12-05-what-a-boundary-costs.md` | the two padding asymmetries measured side by side: one public entry doubles this crate's cube and leaves upstream untouched; the witness boundary sits one entry apart (we double at 2^18-1, upstream at 2^18+1) |
| `2026-12-06-a-command-in-a-comment-must-run-as-written.md` | every `#[ignore]` string and the README Running block carry a command that was actually executed; the sweep caught `--nocapture` (libtest swallows eprintln), `--release` placed after `--`, a filter without `--lib`, and two stale durations |
| `2026-12-06-the-attacks-the-suite-never-named.md` | The three missing attack classes: algebraic transforms (malleability), the F5 round reorder now pinned by a test, and the instance-dimension guard (F8) -- what moved and what did not |
| `2026-12-06-the-boundary-table-speaks-the-papers-notation.md` | the boundary table's columns renamed to the paper's own quantities (`|(io,1)|`, `|w|`, `2^l`/`2^t`, dual `|Z|`) with the WLOG as the legend's frame; divergences.md entry 1's closed form was transcribed with its two terms swapped and is now quoted as printed |
| `2026-12-06-the-transcript-did-not-name-the-circuit.md` | The transcript bound the shape and `io` but not the matrices; the digest that closed it, and why every golden moved |
| `2026-12-07-bracket-balance-audit.md` | a sweep of all 163 tracked .md files (fences, inline code and link targets stripped, then () [] （） balanced) found zero imbalance; divergences.md row 1's "extra half-paren" was the tuple's close next to the parenthetical's close, split into two sentences |
| `2026-12-07-clarity-for-first-time-readers.md` | Montgomery named for the 4x64 field, one-line glosses for the seven 12-03 changes, from-the-theory phrasing; the case-insensitive re-grep caught one capitalized "Reference implementation:" the earlier sweep missed |
| `2026-12-07-g1-is-neither-sent-nor-computed.md` | two rounds of correction to glosses (ii)/(vi): the wire carries g(0), g(2)..g(ell) and the prover never computes g(1) at all (the verifier derives claim - g(0)); the refusal check is the rows since 12-04; the stale sumcheck.rs module doc and protocol.rs refusal comment rewritten |
| `2026-12-07-the-boundary-table-lists-all-seven-rows.md` | README's boundary table 4 -> 7 rows from a fresh 2026-12-07 run (66 s, documented command); prose ratios recomputed and unchanged (2.3x, +14%) |
| `2026-12-07-the-corpus-that-cannot-exist.md` | testdata/ deleted: the shared JSON corpus its README described cannot be read by both sides -- upstream has no matrix-ingest API, so the fixtures stay in code, which diff.rs already documents |
| `2026-12-07-the-cost-section-shows-all-four-scales.md` | the Cost section gains the 2^14..2^20 scaling table from benches/snark.rs (one run per size, 2026-12-07); the boundary table stays at one scale because the asymmetry is scale-invariant |
| `2026-12-07-the-paper-has-forty-pages.md` | The ePrint PDF is 40 physical pages, not 41: the 41 was a phantom empty page from pdftotext's trailing form feed; pypdf counts 40 and the linked PDF is byte-identical to the anchored copy |
| `2026-12-07-the-public-page-audit.md` | The page checked as a stranger sees it: remote equals local byte for byte; the release tag moved off a commit whose archive still held testdata/; README test counts corrected (182 total, 178 pass, 4 ignored); History section states the real timeline |
| `2026-12-07-the-readme-is-bilingual.md` | The README now leads with a full Chinese version and keeps the English original below; any future README edit updates both in the same round |
| `2026-12-07-the-readme-names-its-tools.md` | the README's Acknowledgments names the drafting tools (Hermes agent, DeepSeek) and the contributor list keeps one name -- disclosure in the README, authorship in git |
| `2026-12-07-the-readme-speaks-to-strangers.md` | the rework the earlier notes only touched: divergence section up front with the traded-restriction framing, the dated Cost tables and five reasons, NIARK in the first line, Status in checkable claims, pipe-free cells, inline UTC+8, and the cubic `write` mode |
| `2026-12-07-the-status-line-names-the-done-part.md` | the Status opener no longer reads "Done" -- it names the done part (the base protocol, Theorem 5.1) and says the rest is future work; the "green badge" figure is gone, both versions together |
| `2026-12-07-three-anchors-corrected.md` | group cited §2.2 (arguments of knowledge, no group there) -- now §2.4 + §9's ristretto255 (p. 31); pcs cited Definition 2.10 (sparse polys) -- now 2.11; field's library choice is p. 31 not 32 |
| `2026-12-07-upstream-is-not-a-reference.md` | The ruling that microsoft/Spartan is a comparison baseline, not a reference: the term swept from README, docs, audit, difftest and seven notes |
| `2026-12-10-both-sides-derive-the-parameters.md` | `prove` and `verify` no longer take `pp`: both derive it from the instance (it is f(m), m already bound by the transcript); `Params` drops the precomputation cache and `commit` builds the tables per call -- the options table and the 5.6/6.1 ms measurements |
| `2026-12-10-the-run-commands-name-their-shell.md` | the README run commands are git-bash; the one shell-specific construct (`BOUNDARY_SCALE=10` inline prefix) now carries its PowerShell equivalent, verified as written |
| `2026-12-22-the-bench-still-ran-the-distributed-g.md` | The bench measured the five-table distributed G for three weeks after the prover factored it into four; `g_shape` and `passes_g` fixed, re-measured (0.16 s at 2^18) |
| `2026-12-23-the-readme-compares-against-upstream-only.md` | The cost table loses the paper row and becomes a same-run difftest pair; per-row dates dropped, machine stated once, English half rebuilt as a full mirror |

Notes that end with an "open question" section are decisions still pending; `README.md` in the
repository root lists what each acceptance layer currently covers. All dates in the notes are
the machine's local time, UTC+8.
