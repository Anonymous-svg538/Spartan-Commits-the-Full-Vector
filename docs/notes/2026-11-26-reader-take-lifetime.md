# `Reader::take`'s lifetime, and the cursor's name

`Proof::from_bytes` holds its cursor in a local called `cur`, not `at`: `at` is the reader's *offset
field*, and using one name for the object and the number it advances is the same collision the project
already removed elsewhere (`blind` for both a generator and a scalar, `values` for both the parameters
and the committed vector). One name, one object. `read_rounds` took the same parameter name and was
renamed with it, so `at` now means "byte offset" everywhere: the field, and two test locals that index
into a `Vec<u8>`.

`Reader::take` returns `&'a [u8]` -- the input's lifetime, not the cursor's -- so a caller may keep
the slice while reading on. Measured: every current call site consumes it immediately (`u32` decodes
it, `f` copies 32 bytes into a field element), and the elided `&[u8]` compiles too, so the lifetime
is a statement rather than a requirement. It stays because `Reader` exists to parse without copying,
and the signature is where that is visible; the doc on `take` says as much.

The same doc had promised a capability nothing uses: the slice borrows the input "which is what lets a
sequence of borrowed components be parsed without copying each one out", and the next sentence
admitted that every call site consumes it at once. It now says what the borrow is, that nothing relies
on keeping it, and that the named lifetime is there to say which borrow is meant rather than to satisfy
the compiler.

## Files touched

| File | Change |
|---|---|
| `src/proof.rs` | cursor local `at` -> `cur` (and `read_rounds`'s parameter); `Reader::take`'s doc rewritten |
