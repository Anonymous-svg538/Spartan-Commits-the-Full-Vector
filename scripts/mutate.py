"""Mutation test: inject one small bug at a time, run the test suite, and report whether
any test noticed ("killed") or the suite stayed green ("survived").

A surviving mutation means the suite does not constrain that behaviour -- the mutation is
then either a gap in the tests or semantically equivalent to the original.

The mutations are applied to a *copy* of the crate at `target/mutation-work`, never to the working
tree: a crash cannot leave the real sources mutated, and a concurrent `cargo test` (an editor's
"run test" button) never compiles a mutated file.

Usage:
    python scripts/mutate.py            # run every mutation
    python scripts/mutate.py --list     # list them without touching anything

Exit code is non-zero if any mutation survives, so this can gate CI.
"""

import os
import subprocess
import sys
import shutil
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WORK = ROOT / "target" / "mutation-work"
CARGO = shutil.which("cargo") or str(Path.home() / ".cargo" / "bin" / "cargo")

# Files and directories the suite needs. `WORK/target` is reused between runs, so only the first
# run pays for compiling the dependencies.
COPY_FILES = ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml"]
COPY_DIRS = ["src", "tests", "benches", "examples"]

# (file, original snippet, mutated snippet, what the mutation breaks)
MUTATIONS = [
    (
        "src/r1cs.rs",
        "            num_io: block - 1,",
        "            num_io: block,",
        "for_circuit: public block padded one entry too far",
    ),
    (
        "src/mle.rs",
        "ev[i - 1] = s - ev[i];",
        "ev[i - 1] = ev[i] - s;",
        "eq_evals: sign flip on the lower half",
    ),
    (
        "src/mle.rs",
        "ev[i] = s * ri;",
        "ev[i] = s * (ONE - ri);",
        "eq_evals: r replaced by 1-r (polarity swap)",
    ),
    (
        "src/sumcheck.rs",
        "acc * (t[i0] + alpha * (t[i1] - t[i0]))",
        "acc * (t[i0] + alpha * (t[i0] - t[i1]))",
        "round_sum: interpolates towards the wrong neighbour",
    ),
    (
        "src/sumcheck.rs",
        'basis *= (x - xk) * (xj - xk).inv().expect("sample points are distinct");',
        'basis *= (x - xj) * (xj - xk).inv().expect("sample points are distinct");',
        "RoundPoly::at: interpolates with the wrong numerator",
    ),
    (
        "src/mle.rs",
        "(0..half).map(|i| p[i] + r * (p[i + half] - p[i])).collect()",
        "(0..half).map(|i| p[i] + r * (p[i] - p[i + half])).collect()",
        "bind: gives the weight r to the wrong half",
    ),
    (
        "src/encoding.rs",
        "(a * b - c) * ti",
        "(a * b + c) * ti",
        "g_cube: minus becomes plus",
    ),
    (
        "src/encoding.rs",
        "ra * va + rb * vb + rc * vc",
        "ra * va + rb * vc + rc * vb",
        "combine: swaps which scalar multiplies which evaluation",
    ),
    (
        "src/r1cs.rs",
        "acc += self.vals[k] * ex[self.rows[k]] * ey[self.cols[k]];",
        "acc += self.vals[k] * ex[self.cols[k]] * ey[self.rows[k]];",
        "Matrix::eval: row and column roles exchanged",
    ),
    (
        "src/r1cs.rs",
        "out[self.rows[k]] += self.vals[k] * z[self.cols[k]];",
        "out[self.rows[k]] += self.vals[k] * z[self.rows[k]];",
        "mac_vec: indexes z by row instead of column",
    ),
    (
        "src/r1cs.rs",
        "out[self.cols[k]] += self.vals[k] * eq_x[self.rows[k]];",
        "out[self.rows[k]] += self.vals[k] * eq_x[self.cols[k]];",
        "col_weights: forgets the transpose",
    ),
    (
        "src/pcs/toy.rs",
        "values.len() == pp.gens.len() && commit(pp, values, blind) == c",
        "values.len() == pp.gens.len() || commit(pp, values, blind) == c",
        "open: accepts a mismatched vector",
    ),
    (
        "src/pcs/toy.rs",
        "open(pp, c, &opening.values, opening.blind) && mle::eval(&opening.values, point) == value",
        "open(pp, c, &opening.values, opening.blind) || mle::eval(&opening.values, point) == value",
        "eval_verify: accepts a wrong claimed value",
    ),
    (
        "src/pcs/toy.rs",
        "    scalars.push(blind);",
        "    scalars.push(crate::field::ZERO);",
        "commit: ignores the blinding factor",
    ),
    (
        "src/transcript.rs",
        "        self.state.update((bytes.len() as u64).to_le_bytes());",
        "        let _ = bytes.len();",
        "absorb: drops the length prefix on the message",
    ),
    (
        "src/transcript.rs",
        "        self.state.update([FOLD]);\n        self.state.update(wide);",
        "        let _ = wide;",
        "challenge: does not fold the derived bytes back",
    ),
    (
        "src/transcript.rs",
        "        state.update(domain);",
        "        let _ = domain;",
        'new: drops the domain separator',
    ),
    (
        "src/transcript.rs",
        "                data: bytes.to_vec(),",
        "                data: Vec::new(),",
        "record: logs every message with empty data",
    ),
    (
        "src/transcript.rs",
        "                bytes: wide,",
        "                bytes: [0u8; 64],",
        "record: logs a fold of zeros instead of the challenge",
    ),
    (
        "src/proof.rs",
        "        let commitment_bytes = cur.take(rows * POINT_BYTES)?;",
        "        let commitment_bytes = cur.take(POINT_BYTES)?;",
        "parse: reads one commitment point instead of a row of them",
    ),
    (
        "src/proof.rs",
        "        if n > expected {",
        "        if n >= expected {",
        "parse: rejects a round polynomial of exactly the allowed size",
    ),
    (
        "src/proof.rs",
        "        if cur.remaining() != 0 {",
        "        if cur.remaining() == 0 {",
        "parse: accepts trailing bytes",
    ),
    (
        "src/protocol.rs",
        "    for (i, v) in public_block(inst).iter().enumerate() {",
        "    for (i, v) in public_block(inst).iter().enumerate().skip(1) {",
        "verify: leaves the first public entry out of the prefix check",
    ),
    (
        "src/protocol.rs",
        "        absorb_round(t, label, msg);\n        t.challenge(label)",
        "        let _ = msg;\n        t.challenge(label)",
        "prover: does not absorb its own round message",
    ),
    (
        "src/group.rs",
        "        scalars.iter().copied().map(F::inner),",
        "        scalars.iter().map(|_| crate::field::ONE.inner()),",
        "msm: replaces every scalar with one",
    ),
    (
        "src/group.rs",
        "vartime_multiscalar_mul(scalars.iter().copied().map(F::inner))",
        "vartime_multiscalar_mul(scalars.iter().map(|_| crate::field::ONE.inner()))",
        "msm_precomp: replaces every scalar with one",
    ),
    (
        "src/field.rs",
        "if !lt(&limbs, &ELL) {",
        "if false {",
        "from_bytes: accepts bytes at or above ell",
    ),
    (
        "src/field.rs",
        "if xs[i].is_zero() {",
        "if false {",
        "batch_inv: stops passing zeros through",
    ),
    (
        "src/field.rs",
        "point * self.inner()",
        "point * Scalar::ONE",
        "group scalar multiplication: ignores the scalar",
    ),
    (
        "src/field.rs",
        "0u64.wrapping_sub(inv64(ELL[0]))",
        "0u64.wrapping_sub(inv64(ELL[0])).wrapping_add(1)",
        "montgomery: the reduction constant is off by one",
    ),
    (
        "src/field.rs",
        "let (lo, hi) = mac(t[j], *aj, *bi, c);",
        "let (lo, hi) = mac(t[j], *aj, b[0], c);",
        "montgomery: multiplies by one limb of b for every round",
    ),
    # The four below disable a check instead of perturbing arithmetic: they are the systematic
    # form of "what if the prover lies / the verifier stops checking this?".
    (
        "src/protocol.rs",
        "if !inst.rows_hold(&az, &bz, &cz) {",
        "if false && !inst.rows_hold(&az, &bz, &cz) {",
        "prover: skips the row check, so an unsatisfying witness is proved",
    ),
    (
        "src/protocol.rs",
        "if g_at_rx != (va * vb - vc) * mle::eq_at(&tau, &rx) {",
        "if false && g_at_rx != (va * vb - vc) * mle::eq_at(&tau, &rx) {",
        "verify: skips sum-check #1's final comparison",
    ),
    (
        "src/sumcheck.rs",
        "if got > ell {",
        "if false && got > ell {",
        "verify: accepts a round polynomial above the degree bound",
    ),
    (
        "src/sumcheck.rs",
        "if got < ell {",
        "if false && got < ell {",
        "verify: accepts a round polynomial with too few samples",
    ),
    # The one this mutant needed a prover for: see `tests/lying_prover.rs`.
    (
        "src/protocol.rs",
        "if m_at_ry != expected {",
        "if false && m_at_ry != expected {",
        "verify: skips sum-check #2's final comparison",
    ),
    # The dimension comparison in `Instance::new`: killed by the two should-panic unit tests in
    # `src/r1cs.rs` (`new_refuses_a_matrix_built_for_a_smaller/larger_dimension`).
    (
        "src/r1cs.rs",
        "mt.m() == shape.num_vars",
        "mt.m() == mt.m()",
        "Instance::new: accepts a matrix built for a different dimension",
    ),
    # The DoS guard for an impossible round count: a saturating fallback would let the 4-byte
    # header through to the truncation check, which rejects it too -- so this mutant survives
    # under a bare `is_err()` and dies only on the pinned-reason assertion in
    # `tests/redteam.rs::a_round_count_larger_than_the_buffer_is_an_error`.
    (
        "src/proof.rs",
        '1usize.checked_shl(s as u32).ok_or(SpartanError::malformed(\n            "round count too large: 2^s does not fit this platform\'s usize",\n        ))?',
        "1usize.checked_shl(s as u32).unwrap_or(1 << 10)",
        "parse: saturates an impossible round count instead of refusing",
    ),
]


def refresh_work() -> None:
    """Mirror the sources into WORK, leaving WORK/target alone so builds stay incremental.

    The copy is exact: files that no longer exist in the tree are removed from WORK. Without the
    prune, a file that moved or was deleted stays behind as an orphan (a stale `tests/boundary.rs`
    did, from before that file moved to `difftest/`, and broke every mutant's build the day
    `verify` changed signature), and `dirs_exist_ok=True` alone never deletes.
    """
    WORK.mkdir(parents=True, exist_ok=True)
    for name in COPY_FILES:
        src = ROOT / name
        if src.exists():
            shutil.copy2(src, WORK / name)
    for name in COPY_DIRS:
        src = ROOT / name
        if src.is_dir():
            shutil.copytree(src, WORK / name, dirs_exist_ok=True)
            for stale in WORK.glob(f"{name}/**/*"):
                if stale.is_file() and not (ROOT / stale.relative_to(WORK)).exists():
                    stale.unlink()


def sh(*args: str) -> subprocess.CompletedProcess:
    env = dict(os.environ, CARGO_TARGET_DIR=str(WORK / "target"))
    return subprocess.run(args, cwd=WORK, capture_output=True, text=True, timeout=900, env=env)


def run_suite():
    """Runs the whole suite once and classifies the result.

    A non-zero exit without any test-level evidence (no `---- <name>` failure line and no
    `test result:` summary) means the run died before the suite: a build or lock hiccup. That is
    neither "killed" nor "survived", and calling it "killed" would credit the suite with a
    detection it never made, so it is reported as ERROR and retried by the caller.
    """
    p = sh(CARGO, "test", "--offline", "--quiet")
    out = (p.stdout or "") + (p.stderr or "")
    if "error[E" in out or "could not compile" in out:
        return "compile error", "not a behaviour change; fix the mutation"
    if p.returncode != 0:
        names = [l.strip() for l in out.splitlines() if l.strip().startswith("---- ")]
        if not names and "test result:" not in out:
            return "ERROR", "suite did not run; see output"
        return "killed", (names[0][5:].strip()[:60] if names else "(see output)")
    return "SURVIVED", "tests do not constrain this behaviour"


def main() -> int:
    if "--list" in sys.argv:
        for i, (f, old, new, label) in enumerate(MUTATIONS, 1):
            print(f"{i:2d}. {f:18s} {label}")
        return 0

    refresh_work()
    print(f"mutating a copy at {WORK.relative_to(ROOT)}; the working tree is not touched")

    rows = []
    for f, old, new, label in MUTATIONS:
        path = WORK / f
        src = path.read_text(encoding="utf-8")
        if src.count(old) != 1:
            rows.append((label, f"PATTERN x{src.count(old)} -- mutation stale", ""))
            continue
        try:
            path.write_text(src.replace(old, new), encoding="utf-8")
            # Nudge the timestamp off the previous build's tick: a file rewritten within the same
            # tick can look unchanged to cargo, which then re-runs stale test binaries.
            os.utime(path, (time.time() + 2, time.time() + 2))
            verdict, detail = run_suite()
            if verdict in ("SURVIVED", "ERROR"):
                # A stale build can make an earlier compile look current. Re-run once, a moment
                # later, before believing that the suite really cannot see the mutation.
                time.sleep(1.2)
                path.write_text(src.replace(old, new), encoding="utf-8")
                os.utime(path, (time.time() + 2, time.time() + 2))
                again, detail2 = run_suite()
                if again == "killed":
                    verdict, detail = "killed", detail2 + " (on rerun)"
            rows.append((label, verdict, detail))
        finally:
            path.write_text(src, encoding="utf-8")

    print(f"{'mutation':52s} {'verdict':10s} detail")
    print("-" * 100)
    for label, verdict, detail in rows:
        print(f"{label:52s} {verdict:10s} {detail}")

    killed = sum(1 for _, v, _ in rows if v == "killed")
    stale = sum(1 for _, v, _ in rows if v.startswith("PATTERN"))
    print()
    print(f"{killed}/{len(rows)} killed")
    if stale:
        # A rename can leave an anchor pointing at text that no longer exists: the mutation applies
        # nothing, the suite passes, and the count still reads as coverage. That is worse than a red
        # gate, because it looks like the tests are holding while they are not.
        print(
            f"{stale} mutation(s) have a stale anchor: the pattern is no longer in the source, so "
            "nothing was mutated. The tests are fine; the list needs the new text.",
            file=sys.stderr,
        )
    return 0 if killed == len(rows) else 1


if __name__ == "__main__":
    sys.exit(main())
