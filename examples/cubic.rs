//! The cubic circuit from the paper's walkthrough: `z1 * z2 = z3` and `z3 * z4 = z5`, with `z6`
//! free. Same name and shape as `microsoft/Spartan/examples/cubic.rs`, so the differential test can
//! map one onto the other.
//!
//! Run it with the built-in instance:
//!
//! ```text
//! cargo run --release --example cubic
//! ```
//!
//! or dump the built-in to two text files and prove from those:
//!
//! ```text
//! cargo run --release --example cubic -- write instance.txt witness.txt
//! cargo run --release --example cubic -- instance.txt witness.txt
//! ```
//!
//! The `write` form produces exactly the format the read form parses, so the pair round-trips.
//! The instance file is decimal integers, whitespace separated:
//!
//! ```text
//! m num_io nnz_a nnz_b nnz_c
//! <nnz_a lines of: row col value>      A
//! <nnz_b lines of: row col value>      B
//! <nnz_c lines of: row col value>      C
//! ```
//!
//! and the witness file holds `num_io` public values followed by `m - num_io - 1` witness values
//! (the `1` is the constant entry of `Z = (io, 1, w)`).
//!
//! Limits, so that nothing here is mistaken for a general front end: values are `u64`-sized field
//! elements, the matrices are sparse triplets, and nothing checks that the instance is satisfiable
//! -- an unsatisfiable one makes `prove` fail, which is the intended signal. Parsing lives in this
//! example rather than in the library: the crate is a protocol implementation, and an input format
//! would be a toolchain commitment.

use std::process::exit;

use spartan_v1::field::F;
use spartan_v1::protocol::{encode, prove, verify};
use spartan_v1::r1cs::{Instance, Shape, TripletMat};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (inst, w) = match args.as_slice() {
        [] => builtin(),
        [i, w] => read_pair(i, w),
        [wrt, i, w] if wrt == "write" => {
            write_pair(i, w);
            return;
        }
        _ => {
            eprintln!("usage: cubic [write instance.txt witness.txt | instance.txt witness.txt]");
            exit(2);
        }
    };

    let pp = encode(&inst);

    let t0 = std::time::Instant::now();
    let proof = match prove(&pp, &inst, &w) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("prove failed: {e:?}");
            exit(1);
        }
    };
    let prover = t0.elapsed();

    let t1 = std::time::Instant::now();
    let verdict = verify(&pp, &inst, &proof);
    let verifier = t1.elapsed();

    println!("m = {}, |io| = {}", inst.shape.num_vars, inst.shape.num_io);
    println!("proof: {} B", proof.byte_len());
    println!("prover: {prover:?}, verifier: {verifier:?}");
    println!("verify: {verdict:?}");
}

/// `m`, `num_io`, the three matrices as `(row, col, value)` triplets, the public values, the witness.
type Circuit = (
    usize,
    usize,
    [Vec<(usize, usize, u64)>; 3],
    Vec<u64>,
    Vec<u64>,
);

/// `z = (42, 1, 2, 3, 6, 4, 24, 5)`: the public output is 42, and the two rows read `2*3 = 6` and
/// `6*4 = 24`. The raw counts below are the one source for both `builtin` and `write_pair`, so the
/// files a `write` produces always parse back to the built-in circuit.
fn raw() -> Circuit {
    (
        8, // m
        1, // num_io
        [
            vec![(0, 2, 1), (1, 4, 1)], // A
            vec![(0, 3, 1), (1, 5, 1)], // B
            vec![(0, 4, 1), (1, 6, 1)], // C
        ],
        vec![42],
        vec![2, 3, 6, 4, 24, 5],
    )
}

fn builtin() -> (Instance, Vec<F>) {
    let (m, num_io, mats, io, w) = raw();
    let nnz = mats[0].len();
    let [a, b, c] = mats.map(|entries| {
        let v: Vec<(usize, usize, F)> = entries
            .iter()
            .map(|&(row, col, val)| (row, col, F::from_u64(val)))
            .collect();
        TripletMat::new(m, &v)
    });
    let shape = Shape::for_circuit(num_io, m - num_io - 1, nnz);
    let inst = Instance::new(shape, a, b, c, io.iter().map(|&v| F::from_u64(v)).collect());
    let w = w.iter().map(|&v| F::from_u64(v)).collect();
    (inst, w)
}

fn write_pair(instance_path: &str, witness_path: &str) {
    let (m, num_io, mats, io, wit) = raw();
    let mut text = format!(
        "{m} {num_io} {} {} {}\n",
        mats[0].len(),
        mats[1].len(),
        mats[2].len()
    );
    for mat in &mats {
        for &(row, col, val) in mat {
            text.push_str(&format!("{row} {col} {val}\n"));
        }
    }
    std::fs::write(instance_path, text).unwrap_or_else(|e| die(&format!("{instance_path}: {e}")));
    let witness: String = io
        .iter()
        .chain(wit.iter())
        .map(|v| format!("{v} "))
        .collect();
    std::fs::write(witness_path, format!("{}\n", witness.trim_end()))
        .unwrap_or_else(|e| die(&format!("{witness_path}: {e}")));
    println!("wrote {instance_path} and {witness_path} (built-in circuit)");
}

fn read_pair(instance_path: &str, witness_path: &str) -> (Instance, Vec<F>) {
    let instance = read(instance_path);
    let toks: Vec<&str> = instance.split_whitespace().collect();
    let mut pos = 0usize;
    let mut num = |what: &str| -> usize {
        let tok = toks.get(pos).copied().unwrap_or_else(|| {
            die(&format!(
                "{instance_path}: ran out of values while reading {what}"
            ))
        });
        pos += 1;
        tok.parse().unwrap_or_else(|_| {
            die(&format!(
                "{instance_path}: {what} is not a non-negative integer: {tok:?}"
            ))
        })
    };

    let num_vars = num("m");
    let num_io = num("num_io");
    let counts = [num("nnz_a"), num("nnz_b"), num("nnz_c")];

    let mut mats = Vec::with_capacity(3);
    for nnz in counts {
        let mut entries = Vec::with_capacity(nnz);
        for _ in 0..nnz {
            let row = num("row");
            let col = num("col");
            let val = num("value") as u64;
            entries.push((row, col, F::from_u64(val)));
        }
        mats.push(TripletMat::new(num_vars, &entries));
    }
    if pos != toks.len() {
        die(&format!(
            "{instance_path}: {} values left over after the three matrices",
            toks.len() - pos
        ));
    }
    let c = mats.pop().expect("C");
    let b = mats.pop().expect("B");
    let a = mats.pop().expect("A");

    let witness = read(witness_path);
    let vals: Vec<u64> = witness
        .split_whitespace()
        .map(|t| {
            t.parse().unwrap_or_else(|_| {
                die(&format!(
                    "{witness_path}: {t:?} is not a non-negative integer"
                ))
            })
        })
        .collect();

    let need = num_vars - num_io - 1;
    if vals.len() != num_io + need {
        die(&format!(
            "{witness_path}: expected {num_io} public and {need} witness values, got {}",
            vals.len()
        ));
    }
    let io: Vec<F> = vals[..num_io].iter().map(|&v| F::from_u64(v)).collect();
    let w: Vec<F> = vals[num_io..].iter().map(|&v| F::from_u64(v)).collect();

    // The file declares the circuit's own counts; the layout is derived from them, so a file whose
    // `m` is not the cube those counts need is reported here rather than as an assertion inside
    // `Instance::new`.
    let shape = Shape::for_circuit(num_io, num_vars - num_io - 1, counts.iter().sum());
    if shape.num_vars != num_vars || shape.num_io != num_io {
        die(&format!(
            "{instance_path}: a circuit with {num_io} public entries and {} private variables needs m = {} and {} public entries after padding, but the file says m = {num_vars} and num_io = {num_io}",
            num_vars - num_io - 1,
            shape.num_vars,
            shape.num_io
        ));
    }
    (Instance::new(shape, a, b, c, io), w)
}

fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| die(&format!("{path}: {e}")))
}

fn die(msg: &str) -> ! {
    eprintln!("{msg}");
    exit(1);
}
