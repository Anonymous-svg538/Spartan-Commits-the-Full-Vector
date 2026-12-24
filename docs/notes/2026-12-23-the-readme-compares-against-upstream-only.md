# The README compares against upstream only: the paper row leaves the cost table

Since 2026-12-07 the README's Cost section compared this crate against both the paper's published
figures (Figs. 7-8, 48 KB / 4.5 s) and a same-machine difftest run. On 2026-12-23 the author
decided the paper row earns its place nowhere in the comparison table: the paper's numbers come
from different hardware, and the proof-size gap is the missing §8 zero-knowledge layer, so a
0.79x-type ratio read as a win where it was really a scope cut. The comparison is now one table,
two rows, both from the same difftest run on the same machine.

## What changed

- The `2^20` table is a same-run pair from `same_machine_timing_at_2_20` (release,
  single-threaded, one run, 2026-12-23 UTC+8): this crate 38,820 B / 4,068 ms / 227.4 ms against
  upstream 48,352 B / 3,246 ms / 324.8 ms. The `numbers.rs` median of five no longer appears in
  the README (it stays in `docs/acceptance.md` layer 4 and in the test's ignore string).
- The paper survives as one sentence (Figs. 7-8's 48 KB / 4.5 s are this same upstream
  implementation on the paper's original machine) and as the anchor of the acceptance thresholds,
  which stay paper-based because a threshold wants an immutable constant
  (`docs/acceptance.md` layer 4 has the note).
- Two caveats under the table: upstream is a NIZK (it carries §8; the 9,532 B gap is that layer,
  priced in `docs/zk-gap.md`), and the two sides run different instances (upstream's API cannot
  ingest an external matrix, so the densities differ).
- The per-row date/harness annotations were dropped at the author's call ("unnecessary"); the
  machine is stated once at the top of the section (AMD Ryzen 7 9700X, 8 cores, 128 GB,
  Windows 11).
- The scaling and boundary tables stay, each now with a re-measure command underneath. The
  boundary section gained an explanatory paragraph on the padding boundary; the WLOG
  `|w| = |io| + 1` sits on printed page 20 of the paper.
- Status was trimmed to one sentence; the Documentation section became a Change log pointing at
  `docs/notes/` (163 files at the time). Running lists only the commands worth showing: the cost
  benches, the differential tests and fuzz -- not the gate script, not the demo, not the
  per-ignored-test enumeration.
- The English half was rebuilt as a full mirror of the Chinese half: one paragraph per line, a
  language tag on every code fence, no mid-sentence line breaks. The bilingual parity check
  (2^N tokens, dates, commands) is the empty-set proof.

## Measured numbers behind the table

From the author's 2026-12-23 run: prover 4.068 s vs 3.246 s (1.3x), verifier 227.4 ms vs
324.8 ms (0.7x), proof 38,820 B vs 48,352 B (0.80x). The debug 2^15 smoke of the same test ran
36.86 s, so the "about 37 s" in the ignore string stays accurate.

## Lesson

"Same machine" is not "same protocol": even the one comparison that survives spans the ZK gap,
and the README says so next to the table rather than once somewhere else. When the author strips
dates and harnesses from a published table, record the new ruling in the skill instead of
re-adding them.

## Second round: the overlap measurement and the reasons section (2026-12-24)

On 2026-12-24 the author restored two sections the 12-23 simplification had dropped -- the
reasons for the differences, and the overlap with upstream -- and then cut both down further.
The overlap claim was also re-derived by a tool the repository itself runs.

### What changed

- "差异的原因" ("Why the differences are what they are") is back as three items: the full-vector
  commitment against upstream's half-length witness commitment, the public-block check (one
  extra Hyrax evaluation proof), and the missing zero knowledge (the parts that would enlarge the
  proof are absent). The author cut these to bare statements; the quantitative attributions from
  the earlier draft (the 2.3x row, +1,280 B, 22,268/30,528 B) now live only in
  `docs/notes/2026-12-03-*.md` and `docs/zk-gap.md`.
- "与对照工程的重叠" ("The overlap with upstream") is now measured by a new workflow,
  `.github/workflows/overlap.yml`: it clones upstream at `d62b961`, runs jPlag 5.1.0 (language
  rust, Java 21) over both `src` trees, prints the top cross-repository pairs into the step
  summary, and uploads the full report as an artifact. It runs on pushes touching `src/**` or
  itself, and on `workflow_dispatch`. First run 51460373401, green.
- The custom overlap measurements (15 of 3,290 lines, longest identical run 29 tokens) were
  replaced by the jPlag verdict: 238 cross-repository file pairs, highest average similarity
  0.38%, highest single segment 0.47%, no pair above 0.5%.
- A new "优化项" ("Optimizations") section lists the seven 2026-12-03 changes as bare pointers,
  one note file each.
- The English half was re-synced to the Chinese half: three mirrored sections, the earlier
  English-only item on the security-relevant choices and the mechanism-level optimisation
  descriptions dropped for parity.

### Lesson

Attribution fixes the "who measured" problem in one move: a claim the author verified still
reads as the agent's if the agent wrote the sentence. Moving the measurement into a repository
workflow a reviewer can re-run ends that dispute; the numbers then carry their own provenance.
