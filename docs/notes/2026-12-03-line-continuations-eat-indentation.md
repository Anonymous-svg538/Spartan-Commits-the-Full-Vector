# Line continuations in format strings eat their own indentation

The first attempt at the verifier line kept one `eprintln!` and continued the literal across two source lines with a trailing backslash.
Rust strips the newline and the leading whitespace of the next line -- but the whitespace *inside* the literal before
the backslash stays, and rustfmt then reflows the whole thing onto one line, so the printed message came out as

```
... is O(n), not a wall-clock bound          the requirement there is
```

with the indentation baked in. This is the second time in two days: the sum-check bench's closing line hit exactly
the same thing. The fix that works is to stop continuing literals -- one short message per `println!` -- rather than
to guess at indentation. Two messages also read better than one long one.

## Files touched

| File | Change |
|---|---|
| `tests/numbers.rs` | the verifier note is its own `eprintln!`, with no literal continuation |
