# The example becomes a program that reads files

Situation: `examples/cubic.rs` was a placeholder -- `fn main` printed "shapes not wired in yet". So the only way
to run the protocol end to end was `cargo test`, and the crate had no entry point a stranger could use.

Decision: the example reads its input from two text files, and the parser lives in the example, not in the library.

```
cargo run --release --example cubic                      # built-in two-row circuit
cargo run --release --example cubic -- inst.txt wit.txt  # the same circuit, from files
```

- instance file: `m num_io nnz_a nnz_b nnz_c`, then `nnz` triples `row col value` for A, then B, then C.
- witness file: `num_io` public values, then `m - num_io - 1` witness values.

Why the parser is not in the crate: an input format is a toolchain commitment -- it needs a grammar, a story for
values wider than `u64`, and validation that duplicates what `Instance::new` already asserts. The library's job is the
protocol; an example is allowed to be glue. If the crate ever ships a CLI, that is the moment to move it.

Limits, stated in the example's own doc: values are `u64`-sized field elements, matrices are sparse triplets, and
satisfiability is not checked -- an unsatisfiable instance makes `prove` fail, which is the signal.

Measured with the built-in circuit (`m = 8`): 1,404 B, prover ~0.64 ms, verifier ~0.9 ms, `verify: Ok(())`. The same
numbers come out of the file path, which is the point: the two inputs describe the same `z = (42, 1, 2, 3, 6, 4, 24,
5)`.

## Files touched

| File | Change |
|---|---|
| `examples/cubic.rs` | 171 lines: built-in circuit, two-file reader, prove/verify with timings |
