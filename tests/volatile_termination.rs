//! Generated values retain invocation control through every enclosing context.
use datalog_structural_model::{
    AggregateBody, AggregateComputation, Aggregator, Atom, BindExpr, BuiltinFilter, ConstantSymbol,
    EqualityMode, ExistentialVariables, HeadConjunction, Literal, PredicateSymbol, Program, Rule,
    RuleHead, Term, VariableSymbol,
};

const GENERATORS: [&str; 4] = ["Rand", "Uuid", "StrUuid", "FreshBNode"];
fn var(name: &str) -> Term {
    Term::Variable(VariableSymbol::new(name))
}
fn atom(name: &str, terms: Vec<Term>) -> Atom {
    Atom {
        predicate: PredicateSymbol::new(name),
        terms,
    }
}
fn generated(name: &str) -> BindExpr {
    serde_json::from_str(&format!("\"{name}\"")).unwrap()
}
fn fixed() -> BindExpr {
    BindExpr::Term(Term::Constant(ConstantSymbol::new("fixed")))
}
fn binding(name: &str, expr: BindExpr) -> Literal {
    Literal::Bind {
        var: VariableSymbol::new(name),
        expr,
    }
}
fn round_trip(program: &Program) {
    let json: Program = serde_json::from_str(&serde_json::to_string(program).unwrap()).unwrap();
    let binary: Program = postcard::from_bytes(&postcard::to_allocvec(program).unwrap()).unwrap();
    assert_eq!(&json, program);
    assert_eq!(&binary, program);
    assert_eq!(program.digest(), binary.digest());
}
fn wrappers(expr: BindExpr) -> [BindExpr; 4] {
    [
        expr.clone(),
        BindExpr::Coalesce(vec![expr.clone(), fixed()]),
        BindExpr::If {
            condition: Box::new(fixed()),
            then_branch: Box::new(expr.clone()),
            else_branch: Box::new(fixed()),
        },
        BindExpr::Boolean(Box::new(BuiltinFilter::SameTerm(expr, fixed()))),
    ]
}
fn program(predicate: &str, body: Vec<Literal>) -> Program {
    Program::try_new(vec![Rule::new(atom(predicate, vec![var("out")]), body)]).unwrap()
}

#[test]
fn recursive_generation_survives_nesting_aliases_and_forward_positive_guards() {
    for name in GENERATORS {
        for expr in wrappers(generated(name)) {
            for forward in [false, true] {
                let bind = binding("generated", expr.clone());
                let positive = Literal::Positive(atom("p", vec![var("x")]));
                let mut body = if forward {
                    vec![bind, positive]
                } else {
                    vec![positive, bind]
                };
                body.push(binding("out", BindExpr::Term(var("generated"))));
                let value = program("p", body);
                round_trip(&value);
                for mode in [EqualityMode::Default, EqualityMode::SameAs] {
                    assert!(
                        value
                            .check_weak_acyclicity_with_equality_mode(mode)
                            .is_err(),
                        "{name}: {mode:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn acyclic_generation_has_invocation_control_edges_and_checked_transport() {
    for name in GENERATORS {
        let value = program(
            "out",
            vec![
                Literal::Positive(atom("input", vec![var("x")])),
                binding("out", generated(name)),
            ],
        );
        round_trip(&value);
        for mode in [EqualityMode::Default, EqualityMode::SameAs] {
            let certificate = value
                .check_weak_acyclicity_with_equality_mode(mode)
                .unwrap();
            assert!(certificate.special_edges() > 0, "{name}: {mode:?}");
            assert_eq!(certificate.equality_mode(), mode);
        }
    }
}

#[test]
fn aggregate_results_and_group_keys_preserve_inner_generation() {
    for name in GENERATORS {
        for group_key in [false, true] {
            let value = program(
                "out",
                vec![Literal::Aggregate(AggregateBody {
                    bindings: vec![datalog_structural_model::AggregateBinding {
                        result_var: VariableSymbol::new(if group_key { "count" } else { "out" }),
                        computation: AggregateComputation::Fold {
                            aggregator: Aggregator::CountAll,
                            input: BindExpr::Term(Term::Variable(VariableSymbol::new(
                                if group_key { "x" } else { "generated" },
                            ))),
                        },
                        mode: datalog_structural_model::AggregateMode::Stable,
                    }],
                    grouping: {
                        let keys: Vec<datalog_structural_model::VariableSymbol> = if group_key {
                            vec![VariableSymbol::new("out")]
                        } else {
                            vec![]
                        };
                        if keys.is_empty() {
                            datalog_structural_model::AggregateGrouping::Global {
                                empty: datalog_structural_model::EmptyGroupPolicy::Omit,
                            }
                        } else {
                            datalog_structural_model::AggregateGrouping::Keys(
                                datalog_structural_model::GroupKeys::try_new(keys).unwrap(),
                            )
                        }
                    },
                    inner_body: vec![
                        binding(if group_key { "out" } else { "generated" }, generated(name)),
                        Literal::Positive(atom("input", vec![var("x")])),
                    ],
                })],
            );
            round_trip(&value);
            assert!(
                value.check_weak_acyclicity().unwrap().special_edges() > 0,
                "{name}: group={group_key}"
            );
        }
    }
}

#[test]
fn existential_witnesses_include_generated_frontier_values_in_other_head_atoms() {
    for name in GENERATORS {
        let head = RuleHead::Existential {
            variables: ExistentialVariables::try_new(vec![VariableSymbol::new("witness")]).unwrap(),
            conjunction: HeadConjunction::try_new(vec![
                atom("witness", vec![var("witness")]),
                atom("metadata", vec![var("generated")]),
            ])
            .unwrap(),
        };
        let value = Program::try_new(vec![
            Rule::new(
                head,
                vec![
                    binding("generated", generated(name)),
                    Literal::Positive(atom("p", vec![var("x")])),
                ],
            ),
            Rule::positive(
                atom("p", vec![var("x")]),
                vec![atom("witness", vec![var("x")])],
            ),
        ])
        .unwrap();
        round_trip(&value);
        for mode in [EqualityMode::Default, EqualityMode::SameAs] {
            assert!(
                value
                    .check_weak_acyclicity_with_equality_mode(mode)
                    .is_err(),
                "{name}: {mode:?}"
            );
        }
    }
}

#[test]
fn an_unused_generator_does_not_change_copied_head_value_origins() {
    for name in GENERATORS {
        let value = Program::try_new(vec![Rule::new(
            atom("p", vec![var("x")]),
            vec![
                binding("unused", generated(name)),
                Literal::Positive(atom("p", vec![var("x")])),
            ],
        )])
        .unwrap();
        for mode in [EqualityMode::Default, EqualityMode::SameAs] {
            assert_eq!(
                value
                    .check_weak_acyclicity_with_equality_mode(mode)
                    .unwrap()
                    .special_edges(),
                0
            );
        }
    }
}
