# Two LaTeX commands in the plan ate themselves

Situation: `SPARTAN_PLAN.md` carried two corruptions introduced when its entries were written from a Python
heredoc. Both came from the same cause -- a backslash command inside a non-raw Python string, so Python
consumed the escape before the text reached the file.

| where | what was written | what landed on disk |
|---|---|---|
| §0, the A/B letter correction entry | `\approx` | BEL (`0x07`) + `pprox`: `$|w|=m-11␇pprox m` |
| same entry | `\ne` | a newline: the line ended after `m-11` and resumed with `e m/2$` |
| §0, the M4 batch-1 entry | `\rfloor` and `\rceil` | carriage returns: `$2^{\lfloor L/2` then a line break, `floor}\times2^{\lceil L/2` then a line break, `ceil}$` |

The second row is the interesting one: `\n` does not produce a visible wrong character, it produces a correct
newline, so the result reads as if the sentence were simply wrapped in the wrong place. The third is worse --
`\r` is a line terminator too, so the file still parses as a list, just with two orphan lines in the middle of a
formula.

How they were found, and the blind spot:

1. A scan for control characters found the BEL but reported the file clean afterwards -- because `splitlines()`
   splits on `\r` as well, so the `\r`-damaged text never appeared as one line with a control character in it.
2. What did find the rest was grepping for orphan fragments: a line whose first character is a lowercase letter
   followed by `}` or `]` has no business existing in a prose document (`^floor}`).
3. A third pass -- a scan for a lone `\r` in the raw text -- now returns nothing across the plan, the notes and
   `src/`.

Rules that follow:

- Never put a backslash command in a Python string that is written to disk. Build it from `chr(92)`, or use a
  raw string, or better: write the file with an editor-level tool instead of an escape-heavy heredoc.
- After writing a math-bearing document from a script, grep for orphan fragments (`^[a-z]+[}\]]`) and for
  control characters in the raw bytes, not through `splitlines()`.

## Files touched

| File | Change |
|---|---|
| `SPARTAN_PLAN.md` | §0: `\approx m \ne m/2` restored; the `2^{\lfloor L/2\rfloor}\times2^{\lceil L/2\rceil}` line rejoined |
