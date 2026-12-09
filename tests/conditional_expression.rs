//! Conditional expression structure retains branch and error contexts.
use datalog_structural_model::{
    Atom, BindExpr, DatalogProfile, EqualityMode, Literal, PredicateSymbol, Program, Rule, Term,
    VariableSymbol,
};

fn expression() -> BindExpr {
    serde_json::from_str(r#"{"If":{"condition":{"Boolean":{"Eq":[{"Term":{"Variable":"x"}},{"Term":{"Constant":"zero"}}]}},"then_branch":{"Term":{"Constant":"selected"}},"else_branch":{"Div":[{"Term":{"Variable":"x"}},{"Term":{"Constant":"zero"}}]}}}"#).unwrap()
}

fn program(expr: BindExpr) -> Program {
    let atom = |name: &str, var: &str| Atom {
        predicate: PredicateSymbol::new(name),
        terms: vec![Term::Variable(VariableSymbol::new(var))],
    };
    Program::try_new(vec![Rule::new(
        atom("output", "out"),
        vec![
            Literal::Positive(atom("input", "x")),
            Literal::Bind {
                var: VariableSymbol::new("out"),
                expr,
            },
        ],
    )])
    .unwrap()
}

#[test]
fn selected_branch_structure_round_trips_without_hoisting() {
    let expr = expression();
    let bytes = postcard::to_allocvec(&expr).unwrap();
    assert_eq!(bytes[0], 44);
    assert_eq!(postcard::from_bytes::<BindExpr>(&bytes).unwrap(), expr);
    let p = program(expr);
    assert_eq!(p.rules[0].body.len(), 2);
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
fn all_conditional_children_contribute_capabilities_and_variables() {
    let expr = expression();
    assert_eq!(
        expr.variables(),
        [VariableSymbol::new("x")].into_iter().collect()
    );
    let p = program(expr);
    let required = p.required_capabilities();
    let json = serde_json::to_string(&required).unwrap();
    for name in ["If", "Boolean", "Eq", "Div", "Term"] {
        assert!(json.contains(name), "{name}");
    }
    assert!(p.validate_for(&DatalogProfile::positive()).is_err());
    p.validate_for(&DatalogProfile::new(required, EqualityMode::Default))
        .unwrap();
}

#[test]
fn an_unbound_variable_in_an_unselected_branch_remains_unsafe() {
    let mut p = program(expression());
    if let Literal::Bind { expr, .. } = &mut p.rules[0].body[1] {
        *expr = serde_json::from_str(r#"{"If":{"condition":{"Term":{"Constant":"true"}},"then_branch":{"Term":{"Constant":"selected"}},"else_branch":{"Term":{"Variable":"ghost"}}}}"#).unwrap();
    }
    assert!(p.validate().is_err());
    assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
    assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
}
