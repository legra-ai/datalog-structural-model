//! Invalid aggregate nesting must reach structural errors without native recursion.
use datalog_structural_model::{
    AggregateBody, AggregateGrouping, Atom, AtomSlot, ConstantSymbol, EmptyGroupPolicy,
    EqualityMode, Literal, LiteralIndex, LiteralPath, PredicateSymbol, Program,
    ProgramValidationError, Rule, RuleIndex, Term, TermRoot, ValidationLimits,
};
use std::{env, process::Command, thread};

#[test]
fn deep_aggregate_rejection_uses_heap_traversal() {
    const CHILD: &str = "DATALOG_DEEP_AGGREGATE_REJECTION_CHILD";
    if let Some(mode) = env::var_os(CHILD) {
        thread::Builder::new()
            .stack_size(128 * 1024)
            .spawn(move || {
                let mode = mode.to_str().expect("fixture mode");
                let (operation, depth) = mode.split_once(':').expect("operation and depth");
                let depth: usize = depth.parse().unwrap();
                let atom = |name| Atom {
                    predicate: PredicateSymbol::new(name),
                    terms: vec![],
                };
                let mut input = atom("input");
                if operation == "shape" {
                    input.terms.push(Term::Skolem {
                        name: ConstantSymbol::new("generated"),
                        args: vec![],
                    });
                }
                let mut literal = Literal::Positive(input);
                for _ in 0..depth {
                    literal = Literal::Aggregate(AggregateBody {
                        bindings: vec![],
                        grouping: AggregateGrouping::Global {
                            empty: EmptyGroupPolicy::Emit,
                        },
                        inner_body: vec![literal],
                    });
                }
                let program = Program {
                    rules: vec![Rule::new(atom("output"), vec![literal])],
                };
                let correct = match operation {
                    "count" => program.rules[0].literal_count() == depth + 1,
                    "limit" => {
                        program.validate_within(
                            EqualityMode::Default,
                            &ValidationLimits::standard().with_body_literals(1),
                        ) == Err(ProgramValidationError::BodyLengthExceeded {
                            rule: RuleIndex::new(0),
                            length: depth + 1,
                            limit: 1,
                        })
                    }
                    "nesting" => {
                        program.validate_within(
                            EqualityMode::Default,
                            &ValidationLimits::standard().with_body_literals(depth + 1),
                        ) == Err(ProgramValidationError::NestedAggregateInInnerBody {
                            rule: RuleIndex::new(0),
                            literal: LiteralPath::top(LiteralIndex::new(0))
                                .inner(LiteralIndex::new(0)),
                        })
                    }
                    "shape" => match program.validate_within(
                        EqualityMode::Default,
                        &ValidationLimits::standard().with_body_literals(depth + 1),
                    ) {
                        Err(ProgramValidationError::SkolemInBodyAtom {
                            rule,
                            literal,
                            term,
                        }) => {
                            rule == RuleIndex::new(0)
                                && literal.steps().len() == depth + 1
                                && literal.steps().iter().all(|index| index.get() == 0)
                                && term.root() == TermRoot::Slot(AtomSlot::new(0))
                                && term.nested().is_empty()
                        }
                        _ => false,
                    },
                    _ => panic!("unknown fixture operation"),
                };
                // Isolate borrowed inspection from the separate derived Drop contract.
                std::mem::forget(program);
                assert!(correct, "{mode} must preserve the exact count or error");
            })
            .unwrap()
            .join()
            .unwrap();
        return;
    }
    let mut failures = Vec::new();
    for operation in ["count", "limit", "nesting", "shape"] {
        for depth in [4, 4096] {
            let mode = format!("{operation}:{depth}");
            let output = Command::new(env::current_exe().unwrap())
                .args([
                    "--exact",
                    "deep_aggregate_rejection_uses_heap_traversal",
                    "--nocapture",
                ])
                .env(CHILD, &mode)
                .output()
                .unwrap();
            if !output.status.success() {
                failures.push(format!(
                    "{mode}: {} {}",
                    output.status,
                    String::from_utf8_lossy(&output.stderr)
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn shape_scan_restores_paths_after_empty_and_nested_scopes() {
    let aggregate = |inner_body| {
        Literal::Aggregate(AggregateBody {
            bindings: vec![],
            grouping: AggregateGrouping::Global {
                empty: EmptyGroupPolicy::Emit,
            },
            inner_body,
        })
    };
    let atom = |bad| Atom {
        predicate: PredicateSymbol::new("input"),
        terms: if bad {
            vec![Term::Skolem {
                name: ConstantSymbol::new("generated"),
                args: vec![],
            }]
        } else {
            vec![]
        },
    };
    for inner_bad in [false, true] {
        let program = Program {
            rules: vec![Rule::new(
                atom(false),
                vec![
                    aggregate(vec![]),
                    aggregate(vec![aggregate(vec![]), Literal::Positive(atom(inner_bad))]),
                    Literal::Positive(atom(true)),
                ],
            )],
        };
        let path = if inner_bad {
            LiteralPath::top(LiteralIndex::new(1)).inner(LiteralIndex::new(1))
        } else {
            LiteralPath::top(LiteralIndex::new(2))
        };
        assert_eq!(
            program.validate(),
            Err(ProgramValidationError::SkolemInBodyAtom {
                rule: RuleIndex::new(0),
                literal: path,
                term: datalog_structural_model::TermPath::new(TermRoot::Slot(AtomSlot::new(0))),
            })
        );
    }
}
