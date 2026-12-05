# "Interface" was the second word for §2.4's four protocols

Situation: the Hyrax module header said §2.4 states "the interface". The same directory already called that object
something else in three places -- `pcs/mod.rs` ("The syntax (Setup, Commit, Open, Eval) is stated in prose"), `toy`'s
header ("§2.4 ... for the syntax"), and `hyrax` itself, 130 lines further down ("`PC.Open` of the syntax in the
Spartan paper's §2.4").

Worse, "interface" was already spoken for in this crate: `toy`'s `eval_prove` keeps an unused `_pp` "for interface
parity", meaning the call signature matches the real scheme. So the word meant both "the paper's four-protocol
definition" and "the shape of our function signatures".

One word per thing: §2.4's content is the **syntax** (the tuple, its argument lists, and the properties of Definition
2.11), and "signature" is what the `_pp` comment now says.

The distinction matters beyond tidiness: the syntax is what `protocol` relies on -- four entry points whose argument
lists it cannot change -- while the construction behind them is §6.1 and A.3 of the Hyrax paper. Naming the first
"interface" invites the reader to think this module *defines* something the protocol calls, rather than conforming
to a definition that a different paper supplies.

## Files touched

| File | Change |
|---|---|
| `src/pcs/hyrax.rs` | header sentence and `PAPER_REF`: interface -> syntax |
| `src/pcs/toy.rs` | "interface parity" -> "signature parity" |
