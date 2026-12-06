# A killed test run keeps the binary locked

`cargo test` in `difftest` failed to link with `LNK1104: cannot open file .../diff-<hash>.exe` even though nothing
looked like it was running. It was: an earlier run that had been interrupted left `diff-<hash>.exe` alive (230 MB),
and Windows will not let the linker replace a running image. `tasklist | grep diff-` shows it; killing it with
`powershell -NoProfile -Command "Get-Process -Name 'diff-*' | Stop-Process -Force"` clears it (the MSYS shell mangles
`taskkill /F` into `//F`, which taskkill then rejects).

Worth knowing because the symptom points at the linker, not at the leftover process -- the same thing happens to any
test binary that spawns work and is interrupted, and it looks like a build failure every time.
