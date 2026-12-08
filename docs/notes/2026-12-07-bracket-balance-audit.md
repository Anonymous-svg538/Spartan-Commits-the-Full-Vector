# Bracket-balance audit of every tracked document

A reported "extra half-paren" in `docs/divergences.md` row 1 triggered a sweep of all 163
tracked `.md` files. The checker strips fenced code blocks, inline code spans and link
targets, then balances `()`, `[]` and full-width （） per file.

Result: zero imbalance anywhere, including the reported line. Its apparent doubling was
real but harmless: `(vars, 1, inputs)`'s own closing paren sits inside the backticks and the
parenthetical's closing paren right after them -- `inputs\`), so` -- three opens, three
closes. That one sentence was still split at the semicolon (`... would swap the two
terms). Upstream follows the printed form ...`) so the tuple's paren and the
parenthetical's no longer sit adjacent.

Files touched: `docs/divergences.md`, `docs/notes/README.md`, `SPARTAN_PLAN.md` §6.
