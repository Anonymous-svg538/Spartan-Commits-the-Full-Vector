# "no threshold -- layer 4 asks only for O(n)", and a line continuation that keeps biting

The `2^20` measurement prints three lines. Two of them correspond to assertions; the verifier's does not, and the
reason was written as a parenthetical:

```
verifier: median 934 ms [927, 1050] (paper 366 ms, 2.55x; no threshold -- layer 4 asks only for O(n))
```

Two problems with that, both small and both worth fixing rather than explaining.

## "layer 4" is a pointer the reader cannot follow

`docs/acceptance.md` layer 4 is the table that sets the thresholds: prover `<= 9 s`, proof size `<= 96 KB`, verifier
`O(n)`. Only the first two are wall-clock or byte bounds; the third is a growth rate, because the paper's NIZK tier
claims nothing better than linear verification, and sublinear verification needs the §6 computation commitment that
this crate does not implement. Saying "layer 4" in a terminal line assumes the reader has the document open -- the
same fault as the "plan §7" references removed the day before, one step milder since the file is at least in the
repository.

Now:

```
verifier: median 934 ms [927, 1050] (paper 366 ms, 2.55x)
no time budget for the verifier in docs/acceptance.md: the requirement is O(n).
```

## Line continuations in format strings eat their own indentation

The first attempt kept one `eprintln!` and continued the literal across two source lines with a trailing backslash.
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
| `tests/numbers.rs` | the verifier line names `docs/acceptance.md`; the note is its own `eprintln!`, with no literal continuation |
