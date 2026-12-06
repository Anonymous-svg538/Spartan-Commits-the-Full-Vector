# `malformed` lives with the error type it builds

`SpartanError::malformed` lives in `errors.rs` with the type, not in the parser where it is used.
The move exposed a Rust fact worth writing down: **an inherent associated function cannot be
imported** -- `use Type::f` fails with "no `f` in `Type`" for both structs and enums, unlike a free
function -- so the nine call sites in `proof` spell `SpartanError::malformed(...)` out. That reads
better than the bare `malformed(...)` it replaced: at the point of use it says this is a protocol
error, not a local failure.

## Files touched

| File | Change |
|---|---|
| `src/errors.rs` | `SpartanError::malformed` |
| `src/proof.rs` | nine call sites spell the path out |
