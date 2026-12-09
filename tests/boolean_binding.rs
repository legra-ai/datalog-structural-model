//! Predicate results can be represented as values without evaluator claims.
use datalog_structural_model::{
    Atom, BindExpr, DatalogProfile, EqualityMode, Literal, PredicateSymbol, Program, Rule, Term,
    VariableSymbol,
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
