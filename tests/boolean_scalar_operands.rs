//! Scalar operands stay inside predicate evaluation contexts.
use datalog_structural_model::{
    Atom, BindExpr, BindingKind, DatalogFeature, Literal, PredicateSymbol, Program, Rule, Term,
    VariableSymbol,
};

fn expression() -> BindExpr {
    serde_json::from_str(r#"{"Coalesce":[{"Boolean":{"Eq":[{"Div":[{"Term":{"Variable":"x"}},{"Term":{"Constant":"zero"}}]},{"Term":{"Constant":"zero"}}]}},{"Term":{"Constant":"false"}}]}"#).unwrap()
}

fn program(expr: BindExpr) -> Program {
    let atom = |p: &str, x: &str| Atom {
        predicate: PredicateSymbol::new(p),
        terms: vec![Term::Variable(VariableSymbol::new(x))],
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
fn fallible_scalar_operands_remain_inside_coalesce_predicates() {
    let p = program(expression());
    assert_eq!(p.rules[0].body.len(), 2, "no hoisted scalar binding");
    assert_eq!(
        serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).unwrap(),
        p
    );
    assert_eq!(
        postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).unwrap(),
        p
    );
    for kind in [
        BindingKind::Coalesce,
        BindingKind::Boolean,
        BindingKind::Div,
        BindingKind::Term,
    ] {
        assert!(
            p.required_capabilities()
                .contains(&DatalogFeature::Binding(kind))
        );
    }
}

#[test]
fn nested_scalar_variables_remain_visible_to_binding_safety() {
    let expr = expression();
    assert_eq!(
        expr.variables(),
        [VariableSymbol::new("x")].into_iter().collect()
    );
    let mut p = program(expr);
    p.rules[0].body.remove(0);
    assert!(p.validate().is_err());
    assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
    assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
}

#[test]
fn scalar_branches_stay_inside_boolean_composition() {
    let expr: BindExpr = serde_json::from_str(r#"{"Boolean":{"Or":[{"Eq":[{"Term":{"Constant":"one"}},{"Term":{"Constant":"one"}}]},{"Eq":[{"Div":[{"Term":{"Variable":"x"}},{"Term":{"Constant":"zero"}}]},{"Term":{"Constant":"zero"}}]}]}}"#).unwrap();
    let p = program(expr);
    assert_eq!(p.rules[0].body.len(), 2);
    assert!(
        p.required_capabilities()
            .contains(&DatalogFeature::Binding(BindingKind::Div))
    );
}
