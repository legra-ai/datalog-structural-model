//! Borrowed term-shape inspection must reject excessive depth without aborting.
use datalog_structural_model::{
    Atom, ConstantSymbol, GroundAtom, GroundTerm, PredicateSymbol, Term, TermShapeError,
    ValidationLimits,
};
use std::{env, process::Command, thread};

#[test]
fn deep_term_shape_inspection_uses_heap_traversal() {
    const CHILD: &str = "DATALOG_DEEP_TERM_SHAPE_CHILD";
    const DEPTH: usize = 4096;
    if let Some(mode) = env::var_os(CHILD) {
        thread::Builder::new()
            .stack_size(128 * 1024)
            .spawn(move || {
                let mode = mode.to_str().unwrap();
                let limits = if mode.ends_with("accepted") {
                    ValidationLimits::standard().with_triple_term_nesting(DEPTH)
                } else {
                    ValidationLimits::standard()
                };
                let result = if mode.starts_with("ground") {
                    let mut term = GroundTerm::Constant(ConstantSymbol::new("leaf"));
                    for _ in 0..DEPTH {
                        term = GroundTerm::TripleTerm(Box::new(GroundAtom {
                            predicate: PredicateSymbol::new("triple"),
                            args: vec![term],
                        }));
                    }
                    let result = term.validate_structure_within(&limits);
                    // Isolate borrowed inspection from the separate recursive Drop contract.
                    std::mem::forget(term);
                    result
                } else {
                    let mut term = Term::Constant(ConstantSymbol::new("leaf"));
                    for _ in 0..DEPTH {
                        term = Term::TripleTerm(Box::new(Atom {
                            predicate: PredicateSymbol::new("triple"),
                            terms: vec![term],
                        }));
                    }
                    let result = term.validate_structure_within(&limits);
                    std::mem::forget(term);
                    result
                };
                if mode.ends_with("accepted") {
                    assert_eq!(result, Ok(()));
                } else {
                    assert_eq!(
                        result,
                        Err(TermShapeError::TripleTermNestingExceeded {
                            depth: DEPTH,
                            limit: ValidationLimits::STANDARD_TRIPLE_TERM_NESTING,
                        })
                    );
                }
            })
            .unwrap()
            .join()
            .unwrap();
        return;
    }
    let mut failures = 0;
    for mode in [
        "term:rejected",
        "term:accepted",
        "ground:rejected",
        "ground:accepted",
    ] {
        let output = Command::new(env::current_exe().unwrap())
            .args([
                "--exact",
                "deep_term_shape_inspection_uses_heap_traversal",
                "--nocapture",
            ])
            .env(CHILD, mode)
            .output()
            .unwrap();
        if !output.status.success() {
            eprintln!("{mode}: {}", String::from_utf8_lossy(&output.stderr));
            failures += 1;
        }
    }
    assert_eq!(failures, 0, "all borrowed inspection modes must return");
}
