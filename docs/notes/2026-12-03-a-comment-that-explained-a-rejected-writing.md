# A comment that explained a writing nobody used

Situation: the `byte_len == to_bytes().len()` assertion in `tests/numbers.rs` carried three comment lines by the
time it settled -- one naming it "the invariant", one saying it was not a recorded constant, one naming the
rejected constant (`40,100`) and why it would be wrong.

Only the third survived longest, and it was the weakest: it explained why a *different* assertion was not written.
The assertion message already says what must hold ("byte_len must predict to_bytes"), and the module header already
says this is one of the two things the file asserts. A reader who needs to know why `40,100` is not hard-coded can
see it: the number is a measurement of today's format, and the file prints it two lines below.

So the comment is gone and the assertion stands on its message. The same rule retired a clause the day before --
"`B` alone would collide with the second R1CS matrix", explaining a header name that no longer appears anywhere.

The rule: a comment explains the code in front of it. If the code no longer contains the rejected form, the reason
belongs in a note (here), not in the source -- otherwise every future reader is asked to reason about an alternative
that was never written.

## Files touched

| File | Change |
|---|---|
| `tests/numbers.rs` | three-line comment above the byte-length assertion removed; the assertion and its message stay |
