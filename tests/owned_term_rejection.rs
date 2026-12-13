//! Checked term constructors must release rejected input without recursive Drop.
use datalog_structural_model::{
    Atom, ConstantSymbol, GroundAtom, GroundTerm, PredicateSymbol, Term, TermShapeError,
};
use std::{env, process::Command, thread};

fn atom(term: Term) -> Atom {
    Atom {
        predicate: PredicateSymbol::new("triple"),
        terms: vec![term],
    }
}
fn nested_term(depth: usize) -> Term {
    let mut term = Term::Constant(ConstantSymbol::new("leaf"));
    for _ in 0..depth {
        term = Term::TripleTerm(Box::new(atom(term)));
    }
    term
}

#[test]
fn checked_term_rejection_releases_owned_input_without_stack_overflow() {
    const CHILD: &str = "DATALOG_OWNED_TERM_REJECTION_CHILD";
    if let Some(mode) = env::var_os(CHILD) {
        thread::Builder::new()
            .stack_size(128 * 1024)
            .spawn(move || {
                let mode = mode.to_str().unwrap();
                match mode {
                    "term-deep" => assert_eq!(
                        Term::try_triple_term(atom(nested_term(4095))),
                        Err(TermShapeError::TripleTermNestingExceeded {
                            depth: 4096,
                            limit: 4
                        })
                    ),
                    "ground-deep" => {
                        let mut term = GroundTerm::Constant(ConstantSymbol::new("leaf"));
                        for _ in 0..4095 {
                            term = GroundTerm::TripleTerm(Box::new(GroundAtom {
                                predicate: PredicateSymbol::new("triple"),
                                args: vec![term],
                            }));
                        }
                        assert_eq!(
                            GroundTerm::try_triple_term(GroundAtom {
                                predicate: PredicateSymbol::new("triple"),
                                args: vec![term],
                            }),
                            Err(TermShapeError::TripleTermNestingExceeded {
                                depth: 4096,
                                limit: 4
                            })
                        );
                    }
                    "skolem-triple-deep" => assert_eq!(
                        Term::try_skolem(ConstantSymbol::new("outer"), vec![nested_term(4096)]),
                        Err(TermShapeError::InvalidSkolemArguments)
                    ),
                    "skolem-skolem-deep" => {
                        let mut term = nested_term(0);
                        for _ in 0..4096 {
                            term = Term::Skolem {
                                name: ConstantSymbol::new("inner"),
                                args: vec![term],
                            };
                        }
                        assert_eq!(
                            Term::try_skolem(ConstantSymbol::new("outer"), vec![term]),
                            Err(TermShapeError::InvalidSkolemArguments)
                        );
                    }
                    "term-control" => assert!(Term::try_triple_term(atom(nested_term(3))).is_ok()),
                    "ground-control" => assert!(
                        GroundTerm::try_triple_term(GroundAtom {
                            predicate: PredicateSymbol::new("triple"),
                            args: vec![],
                        })
                        .is_ok()
                    ),
                    "skolem-control" => assert!(
                        Term::try_skolem(ConstantSymbol::new("key"), vec![nested_term(0)]).is_ok()
                    ),
                    _ => panic!("unknown fixture"),
                }
            })
            .unwrap()
            .join()
            .unwrap();
        return;
    }
    let mut failures = 0;
    // bounded: four rejection fixtures and three accepted controls.
    for mode in [
        "term-deep",
        "ground-deep",
        "skolem-triple-deep",
        "skolem-skolem-deep",
        "term-control",
        "ground-control",
        "skolem-control",
    ] {
        let output = Command::new(env::current_exe().unwrap())
            .args([
                "--exact",
                "checked_term_rejection_releases_owned_input_without_stack_overflow",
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
    assert_eq!(
        failures, 0,
        "checked constructors must return without leaking owned fixtures"
    );
}
