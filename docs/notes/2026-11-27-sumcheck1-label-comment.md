# One label may serve both a message and its challenge

Situation: the `SUMCHECK1` constant (`"sc1"`) is used twice per round -- once to absorb the round
message and once to draw the challenge that follows it. Its doc explained the reuse with the wrong
reason:

> The two roles alternate (message `i`, then draw `i`), so they cannot be confused even though the
> label repeats.

Alternation is the order the protocol happens to run in; it protects nothing. What keeps the two
apart is that each internal action starts with its own tag byte:

```
absorb  0x01 | u64 label length | "sc1" | u64 data length | data
challenge  0x02 | u64 label length | "sc1"        then folds 0x03 | 64 bytes
```

Two streams, different first byte, whatever the label says and whatever order they arrive in.

Decision: the doc now names the tag bytes first and keeps the alternation as the lesser fact
("keeps the order unambiguous but is not what prevents the confusion").

Why the distinction matters: read as "alternation is the protection", the rule looks like "a message
and its challenge must not share a label", which would push a second label into the protocol for no
gain. Read as "the tag byte separates the roles", the label can be reused freely -- the same reason
`FOLD` exists as its own byte, so an internal fold cannot be spelled by a caller's message.
