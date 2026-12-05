# Two settings whose reasons were only in the conversation

Both of these existed before, but the reason for each lived in chat and nowhere in the tree. A setting whose
reason is not written down is indistinguishable from a setting someone typed by accident, and the next person
to "tidy up" will remove it.

## `[workspace] exclude = ["difftest"]`

The one-line justification said "it pulls the Git dependency, which should not enter everyday builds". True, and
too thin to survive a reviewer asking "so why not `default-members`?". The comment now carries four reasons, with
the measured cost of each:

1. the dependency tree doubles -- 68 package entries against 31 here, 43 of the 68 belonging to the reference
   implementation's subtree (`itertools 0.10`, `bincode 1`, `flate2`, `wasm-bindgen`, and the 2019-era
   `digest 0.8` line);
2. the first build must fetch that repository over the network, so a member would make offline `cargo test` fail
   for reasons unrelated to this crate;
3. as a member it would share one lockfile with those older dependencies, letting them arbitrate versions this
   crate chose deliberately -- `sha3`, `digest`, `block-buffer`, `generic-array` and `syn` each currently exist
   in two versions inside `difftest`'s lock for exactly this reason;
4. it keeps this crate's tree free of `spartan`, so `cargo tree` shows nothing here depends on the reference.

The comment also names the cost -- the differential tests never run by accident, so they rot silently when this
crate's API changes -- and points at the rule that keeps it honest: layer 3 of `docs/acceptance.md` says to run it
after touching `r1cs`, `protocol` or `proof`.

## `.gitignore`: `/target` -> `target/`

A leading slash anchors the pattern to the repository root, so `/target` matched only the root crate's `target/`.
`difftest` is a separate workspace with its own `target/`, which currently holds 386 MB of artifacts -- it would
have been committed on the first `git init && git add`. The pattern is now `target/`, which matches at any depth.

Verified the way the mistake would have appeared: in a throwaway repo with this `.gitignore`, `mkdir -p target difftest/target`, `git add -A`, and `git status --short` lists the source files and neither `target` directory.

Note that the directory is not a git repository yet. Both of these edits are preparation for that step, and the
one thing to remember when it happens is the opposite: `difftest/Cargo.lock` *should* be committed, because it is
what pins the reference's 43 packages to the revisions the recorded numbers were measured at.

## rust-analyzer saw `difftest/tests/diff.rs` as a detached file

Opening `diff.rs` gave no completion, no types, no diagnostics, no go-to-definition into `spartan_v1` or into the
reference -- which reads as "the language server is not running". It was running, and it did not know what the file
belonged to: rust-analyzer builds its project model from the root `Cargo.toml`, and `cargo metadata` there reports
exactly one member.

```
$ cargo metadata --no-deps | members
['spartan_v1']
```

That is the same `exclude` decision as above, seen from the editor's side. The fix is a second linked project:

```json
// .vscode/settings.json
{ "rust-analyzer.linkedProjects": ["Cargo.toml", "difftest/Cargo.toml"] }
```

Reload the window and `diff.rs` is analysed as part of the `difftest` package, including the reference's sources from
the cargo checkout.

A second thing looked like the cause and was not: this machine's toolchain has no rust-analyzer binary
(`rust-analyzer --version` fails with "Unknown binary ... in official toolchain"). The VS Code extension
(`rust-lang.rust-analyzer-0.3.3113`) ships its own server, so the missing rustup component is irrelevant unless the
command-line server is wanted, in which case `rustup component add rust-analyzer` installs it.

## What this note is really about

The decision "difftest is separate" had to be restated in three places, and each was discovered separately:

| place | what it expresses | how it was found |
|---|---|---|
| `Cargo.toml` `exclude` | the build graph | by design |
| `.gitignore` `target/` vs `/target` | which artifacts exist | 386 MB that would have been committed |
| `.vscode/settings.json` `linkedProjects` | the editor's project model | no diagnostics in `diff.rs` |

Any exclusion is like this: it is one decision and several mechanisms, and the mechanisms do not announce that they
need the same decision. The cheapest habit is to ask, once per tool that consumes the tree -- build, version control,
editor -- "does this tool see difftest, and if it does not, does that matter".

## A killed test run keeps the binary locked

`cargo test` in `difftest` failed to link with `LNK1104: cannot open file .../diff-<hash>.exe` even though nothing
looked like it was running. It was: an earlier run that had been interrupted left `diff-<hash>.exe` alive (230 MB),
and Windows will not let the linker replace a running image. `tasklist | grep diff-` shows it; killing it with
`powershell -NoProfile -Command "Get-Process -Name 'diff-*' | Stop-Process -Force"` clears it (the MSYS shell mangles
`taskkill /F` into `//F`, which taskkill then rejects).

Worth knowing because the symptom points at the linker, not at the leftover process -- the same thing happens to any
test binary that spawns work and is interrupted, and it looks like a build failure every time.

