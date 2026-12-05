# How the reference implementation takes an instance, and which tier the 48 KB belongs to

Read `microsoft/Spartan` (master) to answer one question: how does it get an instance and a witness from outside?
Answer: it does not read files. The boundary is the Rust API, and the repository ships one example (`cubic.rs`) that
hard-codes its circuit, exactly as ours does.

## The input surface

```
let inst   = Instance::new(num_cons, num_vars, num_inputs, &A, &B, &C)?;   // Result, not assert
let vars   = VarsAssignment::new(&vars_bytes)?;                            // [[u8; 32]]
let inputs = InputsAssignment::new(&inp_bytes)?;
inst.is_sat(&vars, &inputs)                                                // satisfiability self-check
```

- coefficients are 32-byte little-endian scalars; indices are validated (`InvalidIndex`) and so is canonicity
  (`InvalidScalar`), both reported as `R1CSError`;
- `Instance::produce_synthetic_r1cs(cons, vars, inputs)` generates the benchmark instance, the counterpart of our
  `test_support::chain_instance`;
- there is no general CLI, no JSON and no instance file format: the crate is published on crates.io (`spartan`,
  0.9.0, 2024-12-20, ~27k downloads) for use as a dependency. What it does ship are two binaries, `snark` and
  `nizk` -- fixed-shape profilers that build a synthetic instance of a hardcoded size and print timings. The
  `profile` feature only adds colored output; crates.io lists `bin_names: ["nizk", "snark"]` for every version, so
  the binaries are not feature-gated;
- proofs and commitments derive `Serialize`/`Deserialize` and travel through bincode.

## Where the two differ, in ways that matter later

| | `libspartan` | this crate |
|---|---|---|
| input boundary | Rust API, triplets + 32-byte scalars | Rust API, `Shape` + `TripletMat` + `Instance::new` |
| executable entry | one example, no bin | one example, no bin (written for real on 2026-12-02) |
| bad input | `Result` with typed errors | `assert!` -- fine for trusted fixtures, wrong for files |
| z layout | `(vars, 1, inputs)`: public part at the end | `(io, 1, w)`: public part at the start |
| padding | `num_vars` to >= `num_inputs + 1` and a power of two; `num_cons` padded independently | one `m`; `num_io + 1` must be a power-of-two block |
| serialization | serde + bincode | hand-written fixed length (a recorded divergence) |

The layout difference is the one to remember: the differential test feeds the same circuit to both sides, so column
indices have to be permuted, or the two sides are proving different instances.

## Which tier the paper's 48 KB belongs to

The README's profilers report, at 2^20 constraints and variables with 10 inputs, on one core:

```
NIZK::prove   4.51 s   NIZK::proof_compressed_len   48,134 B   NIZK::verify  414.5 ms
SNARK::prove 39.13 s   SNARK::proof_compressed_len 141,768 B   (encode alone 14.3 s)
```

So the 4.5 s / ~48 KB row this crate targets is the **NIZK tier** -- the tier without the computation commitment of
§6, which is what v1 excludes. The SNARK tier is eight times slower and three times larger, because it also commits
to the R1CS matrices. Reading "48 KB" as a SNARK-tier target would make our 39.2 KiB look like a comfortable pass
when it is really the same object the paper is measuring.

Caveat for batch 4: those numbers are from an i7-1065G7 (WSL2), so a 2x tolerance is a cross-machine comparison, not
a like-for-like one. Worth stating in whatever report compares them.
