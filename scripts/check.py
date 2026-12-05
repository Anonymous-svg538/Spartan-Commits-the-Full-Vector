"""Run the checks this crate is held to, in the order that fails fastest.

Why a script rather than a README list: a gate that is a list of commands is only run when someone
remembers the whole list, and the list drifted -- `cargo test` does not compile benches at all, and
`cargo clippy --all-targets` compiles them without running them, so a bench whose assertions went stale
stayed green in every check but the one nobody ran. Benches carry assertions (sample counts, message
lengths), so running them is part of the gate, not a benchmark-only concern.

Usage:
    python scripts/check.py            # fmt, clippy, doc, tests, benches       (about 15 s)
    python scripts/check.py --full     # the above plus the slow ones below     (about 4 min)
    python scripts/check.py --list     # what each step is, without running it

`--full` adds, in order:
    * the `2^20` measurement in release (two minutes, prints the numbers instead of asserting them);
    * the mutation test (every mutation must be killed by the suite);
    * the differential layer in `difftest/` -- a separate workspace, so it is not in the default path --
      and its same-machine timing test, which is the one that produces the upstream comparison.

Exit code is non-zero at the first failing step, and the report says which one it was: a gate that
keeps going after a failure buries the first thing that broke.

What this gate does *not* run: the `#[ignore]`d measurement tests (`--full` runs the `2^20` one, because it
carries a size bound; `difftest/tests/boundary.rs` is a pure measurement and lives with the upstream it
compares against). Those have a rule of their own, in
`docs/acceptance.md` under "A measurement test has to survive the editor's button": in a debug build they
shrink and label themselves rather than refusing, because the editor's run button does not pass `--release`.
"""

import shutil
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CARGO = shutil.which("cargo") or str(Path.home() / ".cargo" / "bin" / "cargo")

# (label, argv, cwd, what a failure means)
FAST = [
    (
        "fmt",
        [CARGO, "fmt", "--check"],
        "a file is not rustfmt-clean: run `cargo fmt`",
    ),
    (
        "clippy",
        [CARGO, "clippy", "--all-targets", "--", "-D", "warnings"],
        "a lint fired, including in benches, tests and examples",
    ),
    (
        "clippy (difftest)",
        [CARGO, "clippy", "--manifest-path", "difftest/Cargo.toml", "--all-targets", "--", "-D", "warnings"],
        "a lint fired in the differential layer. It is a separate workspace, so the step above never sees it -- "
        "and an editor still shows its warnings, which makes the two disagree",
    ),
    (
        "doc",
        [CARGO, "doc", "--no-deps"],
        "a doc comment or an intra-doc link does not resolve",
    ),
    (
        "test",
        [CARGO, "test"],
        "a unit or integration test failed",
    ),
    (
        "bench",
        [CARGO, "bench", "--bench", "sumcheck", "--bench", "snark"],
        "a bench panicked -- they carry assertions about sample counts and message sizes, and "
        "`cargo test` never compiles them",
    ),
]

FULL = [
    (
        "numbers",
        [CARGO, "test", "--release", "--test", "numbers", "--", "--ignored", "--nocapture"],
        "the `2^20` measurement failed its size bound or did not run",
    ),
    (
        "mutation",
        [sys.executable, "scripts/mutate.py"],
        "a mutation survived: the suite does not constrain that behaviour",
    ),
    (
        "difftest",
        [CARGO, "test", "--manifest-path", "difftest/Cargo.toml", "--release"],
        "the differential layer disagrees with the reference implementation, or no longer builds",
    ),
    (
        "difftest timing",
        [
            CARGO,
            "test",
            "--manifest-path",
            "difftest/Cargo.toml",
            "--release",
            "--test",
            "diff",
            "--",
            "--ignored",
            "--nocapture",
            "same_machine",
        ],
        "the same-machine comparison against upstream failed to verify either side",
    ),
]


def run(label, argv, what):
    print(f"[{label}] {' '.join(argv)}", flush=True)
    started = time.time()
    proc = subprocess.run(
        argv, cwd=str(ROOT), stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True
    )
    elapsed = time.time() - started
    if proc.returncode != 0:
        print(proc.stdout)
        print(f"[{label}] FAILED after {elapsed:.1f} s: {what}")
        return False
    print(f"[{label}] ok ({elapsed:.1f} s)", flush=True)
    return True


def main(argv):
    full = "--full" in argv
    steps = FAST + (FULL if full else [])

    if "--list" in argv:
        for label, _, what in steps:
            print(f"{label:<16} {what}")
        return 0

    started = time.time()
    for label, step, what in steps:
        if not run(label, step, what):
            return 1
    print(f"all checks passed in {time.time() - started:.1f} s")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
