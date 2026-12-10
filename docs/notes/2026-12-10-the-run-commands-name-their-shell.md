# The run commands name their shell

## The question

`BOUNDARY_SCALE=10 cargo test ...` pasted into PowerShell fails with "无法将
'BOUNDARY_SCALE=10'项识别为 cmdlet..." -- the inline environment-variable prefix is POSIX shell
syntax, and PowerShell parses the whole token as a command name. The README's command block is
git-bash (the Environment section says so), and that prefix is the only shell-specific construct
in the block; everything else is a plain command.

## The decision (2026-12-10)

One comment line per language, right after the `BOUNDARY_SCALE` command, naming the shell and the
two PowerShell equivalents: set it first with `$env:BOUNDARY_SCALE = "10"` (the current window
only), or pass through `cmd /c "set BOUNDARY_SCALE=10&& cargo test ..."`. Both forms were run
exactly as written before being documented (the `2^10` boundary table, 0.57 s each, passing).

## Files

| file | change |
|---|---|
| `README.md` | one comment line in each language's run-command block, after the `BOUNDARY_SCALE` command |
