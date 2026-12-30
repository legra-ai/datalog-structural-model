//! Independent fixed-layout contract encoder for explicit historical law inputs.
use datalog_structural_model::{EqualityMode, Program, ValidationLimits};

pub fn digest(program: &Program, mode: EqualityMode, limits: ValidationLimits, law: u32) -> String {
    let mut hasher = blake3::Hasher::new();
    frame(&mut hasher, b"datalog-structural-model/contract-digest/v1");
    frame(&mut hasher, program.digest().as_bytes());
    hasher.update(&[match mode {
        EqualityMode::Default => 0,
        EqualityMode::SameAs => 1,
        other => panic!("no preimage for the mode {other:?}"),
    }]);
    for limit in [
        limits.triple_term_nesting(),
        limits.rules(),
        limits.body_literals(),
        limits.skolem_depth(),
    ] {
        hasher.update(&u64::try_from(limit).unwrap().to_le_bytes());
    }
    frame(&mut hasher, b"weakly-acyclic");
    hasher.update(&law.to_le_bytes());
    hasher.finalize().to_hex().to_string()
}

fn frame(hasher: &mut blake3::Hasher, bytes: &[u8]) {
    hasher.update(&u64::try_from(bytes.len()).unwrap().to_le_bytes());
    hasher.update(bytes);
}
