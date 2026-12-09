//! Predicate results can be represented as values without evaluator claims.
use datalog_structural_model::{
    Atom, BindExpr, BindingKind, BuiltinFilter, DatalogCapabilities, DatalogFeature,
    DatalogProfile, EqualityMode, FilterKind, Literal, PredicateSymbol, ProfileCheckError, Program,
    Rule, Term, ValidationLimits, VariableSymbol,
};

fn expression(name: &str) -> BindExpr {
    serde_json::from_str(&format!(
        r#"{{"Boolean":{{"Eq":[{{"Variable":"{name}"}},{{"Constant":"zero"}}]}}}}"#
    ))
    .expect("Boolean predicate results must be representable in BIND")
}

fn program(expr: BindExpr) -> Program {
    Program::try_new(vec![Rule::new(
        Atom {
            predicate: PredicateSymbol::new("output"),
            terms: vec![Term::Variable(VariableSymbol::new("out"))],
        },
        vec![
            Literal::Positive(Atom {
                predicate: PredicateSymbol::new("input"),
                terms: vec![Term::Variable(VariableSymbol::new("x"))],
            }),
            Literal::Bind {
                var: VariableSymbol::new("out"),
                expr,
            },
        ],
    )])
    .unwrap()
}

#[test]
fn boolean_binding_round_trips_nested_predicates_and_order() {
    let json = r#"{"Boolean":{"Not":{"Lt":[{"Variable":"x"},{"Constant":"zero"}]}}}"#;
    let expr: BindExpr = serde_json::from_str(json).unwrap();
    assert_eq!(serde_json::to_string(&expr).unwrap(), json);
    let bytes = postcard::to_allocvec(&expr).unwrap();
    assert_eq!(bytes[0], 43);
    assert_eq!(postcard::from_bytes::<BindExpr>(&bytes).unwrap(), expr);
    let p = program(expr);
    assert_eq!(
        serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).unwrap(),
        p
    );
    assert_eq!(
        postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).unwrap(),
        p
    );
}

#[test]
fn embedded_predicate_variables_are_not_hidden_from_safety() {
    assert_eq!(
        expression("missing").variables(),
        [VariableSymbol::new("missing")].into_iter().collect()
    );
    let mut p = program(expression("x"));
    if let Literal::Bind { expr, .. } = &mut p.rules[0].body[1] {
        *expr = expression("missing");
    }
    assert!(p.validate().is_err());
    assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
    assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
}

#[test]
fn admission_requires_both_materialization_and_the_nested_predicate() {
    let p = program(expression("x"));
    let required = p.required_capabilities();
    let json = serde_json::to_string(&required).unwrap();
    assert!(json.contains("Boolean"));
    assert!(json.contains("Eq"));
    assert!(p.validate_for(&DatalogProfile::positive()).is_err());
    p.validate_for(&DatalogProfile::new(required, EqualityMode::Default))
        .unwrap();
}

#[test]
fn boolean_results_compose_inside_coalesce_without_erasing_predicate_identity() {
    let p = program(BindExpr::Coalesce(vec![expression("x")]));
    let q = program(
        serde_json::from_str(
            r#"{"Coalesce":[{"Boolean":{"Ne":[{"Variable":"x"},{"Constant":"zero"}]}}]}"#,
        )
        .unwrap(),
    );
    assert_ne!(p.digest(), q.digest());
    assert_ne!(p.digest(), program(expression("x")).digest());
    assert!(
        serde_json::to_string(&p.required_capabilities())
            .unwrap()
            .contains("Coalesce")
    );
}

#[test]
fn each_missing_operation_is_rejected_independently() {
    let p = program(expression("x"));
    let boolean = DatalogFeature::Binding(BindingKind::Boolean);
    let equality = DatalogFeature::Filter(FilterKind::Eq);
    for (supported, missing) in [(boolean, equality), (equality, boolean)] {
        let profile = DatalogProfile::new(
            DatalogCapabilities::positive().with(supported),
            EqualityMode::Default,
        );
        match p.validate_for(&profile) {
            Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
                error.missing(),
                &DatalogCapabilities::positive().with(missing),
            ),
            result => panic!("expected exact missing capability: {result:?}"),
        }
    }
}

#[test]
fn embedded_predicate_terms_still_obey_structural_limits() {
    let quoted = |term| {
        Term::TripleTerm(Box::new(Atom {
            predicate: PredicateSymbol::new("quoted"),
            terms: vec![term],
        }))
    };
    let nested = quoted(quoted(Term::Variable(VariableSymbol::new("x"))));
    let p = program(BindExpr::Boolean(Box::new(BuiltinFilter::IsLiteral(
        nested,
    ))));
    assert!(
        p.required_capabilities()
            .contains(&DatalogFeature::TripleTerms)
    );
    let profile = DatalogProfile::new(p.required_capabilities(), EqualityMode::Default)
        .with_limits(ValidationLimits::standard().with_triple_term_nesting(1));
    assert!(p.validate_for(&profile).is_err());
}

#[test]
fn comparisons_cannot_hide_earlier_clock_dependent_bindings_from_termination() {
    let mut p = program(expression("x"));
    p.rules[0].head = Rule::new(
        Atom {
            predicate: PredicateSymbol::new("input"),
            terms: vec![Term::Variable(VariableSymbol::new("out"))],
        },
        vec![],
    )
    .head;
    p.rules[0].body.insert(
        1,
        Literal::Bind {
            var: VariableSymbol::new("clock"),
            expr: BindExpr::Now,
        },
    );
    if let Literal::Bind { expr, .. } = &mut p.rules[0].body[2] {
        *expr = expression("clock");
    }
    p.validate().unwrap();
    // The current proof is conservative for every BIND result; Boolean range
    // analysis is not introduced by this representation extension.
    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
        assert!(p.check_weak_acyclicity_with_equality_mode(mode).is_err());
    }
}
