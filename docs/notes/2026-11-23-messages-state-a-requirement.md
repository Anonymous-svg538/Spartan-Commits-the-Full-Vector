# Messages state a requirement, not a shortfall

`assert_eq!(tau.len(), inst.shape.s(), "tau needs log m = {} coordinates", ...)` reads as a
shortfall: pass too many coordinates and the message still asks for more. `assert_eq!` prints both
sides already, so the message only has to name the requirement -- `"tau must carry exactly log m =
{} coordinates"`, and the same for `rx` in `g_eval`.

This is the same defect as the earlier "interpolation must extend past the samples" (recorded in
`2026-11-22-sample-points-and-ownership.md`), which also suggested a quantity was too small when
the point was a different one. The rule both times: the message states the property that must
hold, and leaves the arithmetic to the values `assert_eq!` prints.

## Files touched

| File | Change |
|---|---|
| `src/protocol.rs` | `g_summand` assertion message |
| `src/encoding.rs` | `g_cube` and `g_eval` assertion messages, and the two `should_panic` strings that match them |
