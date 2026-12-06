# The public-page audit

The repository page, its release, and the account profile were checked the way a stranger
would meet them. What was clean, what was wrong, and what was fixed:

**Verified clean.** Remote equals local byte for byte (HEAD sha, 256 blobs in both
directions, 0 blob-sha mismatches); no build products, machine paths, or key patterns in the
tree; all 256 files are `-text` so neither side rewrites line endings; the About description,
Website field, topics, MIT license, and the v0.1.0 / Cargo.toml version pairing follow the
publication conventions; the mutation gate still kills 38/38; `instance.txt` / `witness.txt`
regenerate byte-identically from the documented write mode.

**Fixed here.** The v0.1.0 tag pointed at `aeb70ef`, one commit behind master, so the
release's source archive still contained `testdata/` -- the directory removed in
`f6b53ba`. The tag was moved to the new head (the repository is one day old with zero
stars, so nobody can have pulled the old tag). The README said "178 tests, of which two are
ignored"; the run says 182 tests, 178 passing and four ignored (the fuzz-seed writer and the
field micro-benchmark were the two unlisted). The fuzz paragraph said the target runs under
"Linux CI" -- there is no CI -- and now says "a Linux host". The module table's empty third
column is gone. A History section states what the commit graph cannot show: the work runs
from 2026-11-16, git was adopted on 2026-12-05 with one initial import, and the repository
was published on 2026-12-07, which is why 42 commits land in two days while the notes span
three weeks.

**Left as is, on purpose.** No CI workflow was added (the Status section deliberately
promises checkable commands instead of badges); the account profile (bio, pinned
repository, wiki tab) is an account setting this session cannot touch.

Files touched:

| File | Change |
|---|---|
| `README.md` | test counts 182/178/4; "Linux CI" to "a Linux host"; two-column module table; History section |
| `docs/notes/README.md` | index row |
| `SPARTAN_PLAN.md` | §6 file count and note tally |
| tag `v0.1.0` | moved from `aeb70ef` to the new head |
