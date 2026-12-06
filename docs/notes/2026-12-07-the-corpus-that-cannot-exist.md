# The corpus that cannot exist

`testdata/` shipped from the initial import: a README describing a JSON corpus for the
differential test ("both sides must read the same files") and two directories holding nothing
but `.gitkeep` files. No code ever read it.

The method it describes cannot run. The differential test's second side is `microsoft/Spartan`
at the pinned revision, and that crate exposes `Instance::new` but no way to hand it a matrix
read from a file, and no accessor to hand one back (`difftest/tests/diff.rs` says so in its
item-2 section). A shared file can therefore only ever be read by the harness, never by both
implementations -- the README's one requirement is unimplementable at the upstream end.

What the data-level comparison actually is: both fixtures are built in code, one per side and
per layout (`circuit` / `reference_circuit`, `rich_circuit` / `rich_reference`), and the
verdict battery over 168 assignments stands in for the term-by-term comparison that upstream's
API does not allow. `diff.rs` already documents all of this.

So the directory is deleted rather than given a loader: a loader that only our side reads
would recreate the same defect under a new name -- a documented method that is not what runs.
The JSON schema is recoverable from the initial commit (`96a324c`) if a second implementation
with file ingest ever appears.

Files touched:

| File | Change |
|---|---|
| `testdata/README.md`, `testdata/r1cs/.gitkeep`, `testdata/expected/.gitkeep` | deleted |
| `SPARTAN_PLAN.md` | §4 and §6 no longer list `testdata/`; §6 file count and note tally brought current |
| `docs/notes/README.md` | index row |
