//! Explicit nesting limits apply to program admission and dependency matching.
use datalog_structural_model::{
    Atom, AtomSlot, ConstantSymbol, DatalogCapabilities, DatalogProfile, EqualityMode, Literal,
    LiteralIndex, LiteralPath, PredicateSymbol, ProfileCheckError, Program, ProgramValidationError,
    Rule, Term, TermRoot, ValidationLimits, VariableSymbol,
};
use std::{env, process::Command, thread};

fn atom(name: &str, terms: Vec<Term>) -> Atom {
    Atom {
        predicate: PredicateSymbol::new(name),
        terms,
    }
}
fn nested(depth: usize, mut term: Term) -> Term {
    for _ in 0..depth {
        term = Term::TripleTerm(Box::new(atom("nested", vec![term])));
    }
    term
}
fn constant(value: &str) -> Term {
    Term::Constant(ConstantSymbol::new(value))
}

#[test]
fn raised_term_limits_preserve_admission_matching_and_fault_paths() {
    const CHILD: &str = "DATALOG_RAISED_TERM_LIMIT_CHILD";
    if let Some(mode) = env::var_os(CHILD) {
        let mode = mode.into_string().unwrap();
        let (scenario, depth) = mode.split_once(':').unwrap();
        let scenario = scenario.to_owned();
        let depth: usize = depth.parse().unwrap();
        thread::Builder::new()
            .stack_size(128 * 1024)
            .spawn(move || {
                let fact = || Rule::new(atom("p", vec![nested(depth, constant("leaf"))]), vec![]);
                let rules = match scenario.as_str() {
                    "fact" => vec![fact()],
                    "matching" => vec![
                        fact(),
                        Rule::new(
                            atom("result", vec![]),
                            vec![Literal::Positive(atom(
                                "p",
                                vec![nested(depth, constant("leaf"))],
                            ))],
                        ),
                    ],
                    "negative-disjoint" => vec![
                        fact(),
                        Rule::new(
                            atom("p", vec![nested(depth, constant("different"))]),
                            vec![Literal::Negative(atom(
                                "p",
                                vec![nested(depth, constant("leaf"))],
                            ))],
                        ),
                    ],
                    "positive-cycle" => vec![Rule::new(
                        atom(
                            "p",
                            vec![nested(depth, Term::Variable(VariableSymbol::new("x")))],
                        ),
                        vec![Literal::Positive(atom(
                            "p",
                            vec![nested(depth, Term::Variable(VariableSymbol::new("x")))],
                        ))],
                    )],
                    "body-skolem" | "invalid-skolem" => {
                        let args = if scenario == "invalid-skolem" {
                            vec![Term::TripleTerm(Box::new(atom("invalid", vec![])))]
                        } else {
                            vec![]
                        };
                        vec![Rule::new(
                            atom("result", vec![]),
                            vec![Literal::Positive(atom(
                                "p",
                                vec![nested(
                                    depth,
                                    Term::Skolem {
                                        name: ConstantSymbol::new("key"),
                                        args,
                                    },
                                )],
                            ))],
                        )]
                    }
                    _ => panic!("unknown scenario"),
                };
                let program = Program { rules };
                let limits = ValidationLimits::standard().with_triple_term_nesting(depth);
                let result = program.validate_within(EqualityMode::Default, &limits);
                let profile_result = program.validate_for(
                    &DatalogProfile::new(
                        DatalogCapabilities::all_model_features(),
                        EqualityMode::Default,
                    )
                    .with_limits(limits),
                );
                // Isolate borrowed admission from recursive destruction of accepted IR.
                std::mem::forget(program);
                match scenario.as_str() {
                    "body-skolem" | "invalid-skolem" => {
                        let Err(ProfileCheckError::InvalidProgram(error)) = profile_result else {
                            panic!("profile must preserve the structural error");
                        };
                        assert_eq!(Some(&error), result.as_ref().err());
                    }
                    "positive-cycle" => assert!(matches!(
                        profile_result,
                        Err(ProfileCheckError::TerminationUncertified(_))
                    )),
                    _ => assert_eq!(profile_result, Ok(())),
                }
                let term = match (scenario.as_str(), result) {
                    (
                        "body-skolem",
                        Err(ProgramValidationError::SkolemInBodyAtom { literal, term, .. }),
                    ) => {
                        assert_eq!(literal, LiteralPath::top(LiteralIndex::new(0)));
                        term
                    }
                    (
                        "invalid-skolem",
                        Err(ProgramValidationError::InvalidSkolemArguments { term, .. }),
                    ) => term,
                    ("fact" | "matching" | "negative-disjoint" | "positive-cycle", Ok(())) => {
                        return;
                    }
                    (_, value) => panic!("{scenario}: {value:?}"),
                };
                assert_eq!(term.root(), TermRoot::Slot(AtomSlot::new(0)));
                assert_eq!(term.nested().len(), depth);
                assert!(term.nested().iter().all(|slot| slot.get() == 0));
            })
            .unwrap()
            .join()
            .unwrap();
        return;
    }
    let mut failures = 0;
    // bounded: six authored scenarios at two fixed depths.
    for depth in [4, 4096] {
        for scenario in [
            "fact",
            "matching",
            "negative-disjoint",
            "positive-cycle",
            "body-skolem",
            "invalid-skolem",
        ] {
            let mode = format!("{scenario}:{depth}");
            let output = Command::new(env::current_exe().unwrap())
                .args([
                    "--exact",
                    "raised_term_limits_preserve_admission_matching_and_fault_paths",
                    "--nocapture",
                ])
                .env(CHILD, &mode)
                .output()
                .unwrap();
            if !output.status.success() {
                eprintln!("{mode}: {}", String::from_utf8_lossy(&output.stderr));
                failures += 1;
            }
        }
    }
    assert_eq!(
        failures, 0,
        "every configured-limit scenario must preserve its result"
    );
}
