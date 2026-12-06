# A command in a comment must run as written

Dates: written on 2026-12-06, after running every command in the README's Running section end to
end the same day.

The `#[ignore]` strings and the README's Running section now carry a runnable command for every
ignored test: debug form first, release form with its scale and cost after. The commands were not
written from memory and left alone -- each was executed -- and four defects surfaced that reading
alone would not have caught:

- `--nocapture` was missing from the field micro-benchmark's command. `eprintln!` output is
  captured by libtest by default, so the benchmark printed nothing and the run showed only
  "test result: ok". The flag is now part of the command in both the ignore string and the README
  block.
- "the same with --release" invited appending the flag after the `--` separator, where libtest
  rejects it ("Unrecognized option: 'release'") and the debug smoke runs instead. Both difftest
  strings now spell the complete command with `--release` in its cargo position, before `--`.
- A test-name filter without `--lib` runs against every target, so the field benchmark's command
  listed each other target as "0 tests / N filtered out" -- a wall of output that looks like a
  test run and runs nothing. The command now says `--lib`.
- Two durations in the Running section were stale (20 s / 2.5 min); the sweep measured 27.9 s and
  206.3 s, and the text now says 25 s / 3.5 min.

The rules those four defects state: a command in a comment must run as written and print what the
comment promises; a flag that belongs to cargo goes before `--`; a filter needs `--lib` or
`--test` to keep the other targets quiet; and every duration in a command list is a measurement,
so it is checked when the list is.

The same sweep covered the documents, and they are recorded here because the day's rule is one:
public text is verified by execution, not by reading. The README's Status now speaks in checkable
claims with no internal layer vocabulary; the first line says NIARK rather than the SpartanNIZK
tier; the paper and upstream links sit in the Basis block; table cells carry no literal pipe
characters; every measurement date carries UTC+8 inline; and the Running block lists every
ignored test's cheapest form next to the property tests.
