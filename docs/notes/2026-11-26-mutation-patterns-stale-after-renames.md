# A stale pattern is not a surviving mutation

Dates: the two renames that orphaned the patterns happened 2026-11-26; the note was written 2026-11-27 and
named for the renames' day (see the plan, 2026-11-27 entry).

Situation: on 2026-11-26 two renames touched lines that `scripts/mutate.py` quotes verbatim -- the
`Reader` cursor `at` -> `cur`, and `malformed` -> `SpartanError::malformed` -- and the gate was last
run before them. The staleness therefore entered the file on 2026-11-26 and stayed silent, because a
pattern that matches nothing is only reported when something runs the gate.

It surfaced on 2026-11-27, on the next gate run, which printed `25/27 killed`. Two patterns still
quoted the pre-rename text, so they matched nothing:

```
parse: unchecked multiply in the opening guard   PATTERN x0 -- mutation stale
parse: accepts trailing bytes                    PATTERN x0 -- mutation stale
```

Reading: `PATTERN x0` means the mutation was never applied, so no test ran against it. It is reported
apart from `SURVIVED` on purpose -- calling it a survivor sends the reader to look for a missing test
that is not missing. After pointing both patterns at the current source (2026-11-27) the gate returns `27/27 killed`.

Rule: any rename that touches a line quoted by a pattern is a gate change, not just a code change --
fix `scripts/mutate.py` in the same pass and re-run, instead of reading the first `n-1/n` as a test
that lost its teeth. And because the renames landed after that day's last gate run, the gate has to be run
again after any late edit to `src/`: a stale pattern is silent until something runs it. The reverse mistake is as expensive: a survivor that is really a stale pattern
gets "fixed" by writing a test for behaviour nobody broke.

How to tell them apart: `grep -n "<pattern>" src/<file>` returns nothing for the quoted text, while
the surrounding code is still there in some new spelling.
