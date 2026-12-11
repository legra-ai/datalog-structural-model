//! Mathematical operands compose with typed aggregate scopes and invocation controls.
use datalog_structural_model::*;
const UNARY: &[&str] = &[
    "Sqrt", "Cbrt", "Log", "Log10", "Log2", "Exp", "Exp10", "Exp2", "Sin", "Cos", "Asin", "Acos",
    "Tan", "Atan", "Sinh", "Cosh", "Tanh", "Asinh", "Acosh", "Atanh", "Erf", "Erfc", "Gamma",
    "Lgamma",
];
const BINARY: &[&str] = &["Pow", "Hypot", "Atan2"];
const VARIADIC: &[&str] = &["MinFn", "MaxFn"];
fn names() -> impl Iterator<Item = &'static str> {
    UNARY
        .iter()
        .chain(BINARY)
        .copied()
        .chain(["Pi"])
        .chain(VARIADIC.iter().copied())
}
fn variable(name: &str) -> Term {
    Term::Variable(VariableSymbol::new(name))
}
fn term(name: &str) -> BindExpr {
    BindExpr::Term(variable(name))
}
fn expression(name: &str, left: &str, right: &str) -> BindExpr {
    let wire = if name == "Pi" {
        "\"Pi\"".to_owned()
    } else if UNARY.contains(&name) {
        format!(r#"{{"{name}":{left}}}"#)
    } else {
        format!(r#"{{"{name}":[{left},{right}]}}"#)
    };
    serde_json::from_str(&wire).expect("missing mathematical form in combined foundation")
}
fn computations(expr: BindExpr) -> [AggregateComputation; 3] {
    [
        AggregateComputation::Fold {
            aggregator: Aggregator::SumAll,
            input: expr.clone(),
        },
        AggregateComputation::Keyed {
            aggregator: KeyedAggregator::MinArgMaxAll,
            value: expr.clone(),
            key: term("y"),
        },
        AggregateComputation::Keyed {
            aggregator: KeyedAggregator::MaxArgMinDistinct,
            value: term("y"),
            key: expr,
        },
    ]
}
fn program(computation: AggregateComputation, unused: Option<BindExpr>) -> Program {
    let mut inner_body = vec![Literal::Positive(Atom {
        predicate: PredicateSymbol::new("rows"),
        terms: vec![variable("x"), variable("y")],
    })];
    if let Some(expr) = unused {
        inner_body.push(Literal::Bind {
            var: VariableSymbol::new("unused"),
            expr,
        });
    }
    Program::try_new(vec![Rule::new(
        Atom {
            predicate: PredicateSymbol::new("out"),
            terms: vec![variable("out")],
        },
        vec![Literal::Aggregate(AggregateBody {
            bindings: vec![datalog_structural_model::AggregateBinding {
                result_var: VariableSymbol::new("out"),
                computation,
                mode: datalog_structural_model::AggregateMode::Stable,
            }],
            grouping: datalog_structural_model::AggregateGrouping::Global {
                empty: datalog_structural_model::EmptyGroupPolicy::Omit,
            },
            inner_body,
        })],
    )])
    .unwrap()
}
fn round_trip(p: &Program) {
    let json: Program = serde_json::from_str(&serde_json::to_string(p).unwrap()).unwrap();
    let binary: Program = postcard::from_bytes(&postcard::to_allocvec(p).unwrap()).unwrap();
    assert_eq!(&json, p);
    assert_eq!(&binary, p);
    assert_eq!(p.digest(), binary.digest());
    assert_eq!(p.required_capabilities(), binary.required_capabilities());
    assert_eq!(
        p.check_weak_acyclicity().unwrap(),
        binary.check_weak_acyclicity().unwrap()
    );
}

#[test]
fn mathematical_fold_and_keyed_operands_keep_exact_requirements() {
    for name in names() {
        let expr = expression(
            name,
            r#"{"Term":{"Variable":"x"}}"#,
            r#"{"Term":{"Variable":"y"}}"#,
        );
        let kind: BindingKind = serde_json::from_str(&format!("\"{name}\"")).unwrap();
        let feature = DatalogFeature::Binding(kind);
        for computation in computations(expr.clone()) {
            let p = program(computation, None);
            let mut supported = DatalogCapabilities::positive();
            for required in p.required_capabilities().iter() {
                if *required != feature {
                    supported = supported.with(*required);
                }
            }
            match p.validate_for(&DatalogProfile::new(supported, EqualityMode::Default)) {
                Err(ProfileCheckError::Unsupported(missing)) => assert_eq!(
                    missing.missing(),
                    &DatalogCapabilities::positive().with(feature)
                ),
                result => panic!("missing precise mathematical requirement: {result:?}"),
            }
            p.validate_for(&DatalogProfile::new(
                p.required_capabilities(),
                EqualityMode::Default,
            ))
            .unwrap();
            round_trip(&p);
        }
    }
}

#[test]
fn mathematical_aggregate_calls_retain_every_invocation_control_slot() {
    let fixed = r#"{"Term":{"Constant":"fixed"}}"#;
    for name in names().filter(|n| *n != "Pi") {
        for (left, right) in [("\"Rand\"", fixed), (fixed, "\"Rand\"")] {
            if UNARY.contains(&name) && left == fixed {
                continue;
            }
            let expr = expression(name, left, right);
            let calls = [
                AggregateComputation::Fold {
                    aggregator: Aggregator::SumAll,
                    input: expr.clone(),
                },
                AggregateComputation::Keyed {
                    aggregator: KeyedAggregator::MinArgMaxAll,
                    value: expr.clone(),
                    key: expression("Pi", fixed, fixed),
                },
                AggregateComputation::Keyed {
                    aggregator: KeyedAggregator::MaxArgMinAll,
                    value: expression("Pi", fixed, fixed),
                    key: expr,
                },
            ];
            for computation in calls {
                let p = program(computation, None);
                assert_eq!(
                    p.check_weak_acyclicity().unwrap().special_edges(),
                    2,
                    "{name}"
                );
                round_trip(&p);
            }
        }
    }
}

#[test]
fn unused_mathematical_generation_does_not_taint_copied_aggregate_inputs() {
    let fixed = r#"{"Term":{"Constant":"fixed"}}"#;
    for name in names().filter(|n| *n != "Pi") {
        let unused = expression(name, "\"Rand\"", fixed);
        let p = program(
            AggregateComputation::Fold {
                aggregator: Aggregator::SumAll,
                input: term("x"),
            },
            Some(unused),
        );
        assert_eq!(
            p.check_weak_acyclicity().unwrap().special_edges(),
            1,
            "{name}"
        );
        round_trip(&p);
    }
}

#[test]
fn existing_fold_and_keyed_arithmetic_are_the_controls() {
    for computation in computations(BindExpr::Abs(Box::new(term("x")))) {
        let p = program(computation, None);
        p.validate_for(&DatalogProfile::new(
            p.required_capabilities(),
            EqualityMode::Default,
        ))
        .unwrap();
        round_trip(&p);
    }
}
