//! Composition across conditional, predicate and error-selection contracts.
use datalog_structural_model::{
    Atom, BindExpr, BindingKind, BuiltinFilter, ConstantSymbol, DatalogCapabilities,
    DatalogFeature, DatalogProfile, EqualityMode, FilterKind, Literal, PredicateSymbol,
    ProfileCheckError, Program, Rule, Term, VariableSymbol,
};

fn variable(name: &str) -> BindExpr {
    BindExpr::Term(Term::Variable(VariableSymbol::new(name)))
}
fn constant(value: &str) -> BindExpr {
    BindExpr::Term(Term::Constant(ConstantSymbol::new(value)))
}
fn expression(identity: bool, fallback: &str) -> BindExpr {
    let left = BindExpr::Coalesce(vec![
        BindExpr::CastInteger(Box::new(variable("x"))),
        variable(fallback),
    ]);
    let right = constant("expected");
    let predicate = if identity {
        BuiltinFilter::SameTerm(left, right)
    } else {
        BuiltinFilter::Eq(left, right)
    };
    BindExpr::If {
        condition: Box::new(BindExpr::Boolean(Box::new(predicate))),
        then_branch: Box::new(BindExpr::Str(Box::new(variable("x")))),
        else_branch: Box::new(constant("otherwise")),
    }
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
fn composed_expressions_keep_transport_and_exact_nested_requirements() {
    let p = program(expression(true, "x"));
    assert_eq!(
        serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).unwrap(),
        p
    );
    assert_eq!(
        postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).unwrap(),
        p
    );
    let required = p.required_capabilities();
    for kind in [
        BindingKind::If,
        BindingKind::Boolean,
        BindingKind::Coalesce,
        BindingKind::CastInteger,
        BindingKind::Str,
        BindingKind::Term,
    ] {
        assert!(required.contains(&DatalogFeature::Binding(kind)));
    }
    assert!(required.contains(&DatalogFeature::Filter(FilterKind::SameTerm)));
    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
        p.validate_for(&DatalogProfile::new(required.clone(), mode))
            .unwrap();
    }
}

#[test]
fn equality_cannot_replace_term_identity_inside_a_conditional() {
    let p = program(expression(true, "x"));
    let identity = DatalogFeature::Filter(FilterKind::SameTerm);
    let supported = p
        .required_capabilities()
        .iter()
        .filter(|feature| **feature != identity)
        .fold(
            DatalogCapabilities::positive().with(DatalogFeature::Filter(FilterKind::Eq)),
            |caps, feature| caps.with(*feature),
        );
    match p.validate_for(&DatalogProfile::new(supported, EqualityMode::Default)) {
        Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
            error.missing(),
            &DatalogCapabilities::positive().with(identity)
        ),
        result => panic!("expected exact nested identity rejection: {result:?}"),
    }
    assert_ne!(p.digest(), program(expression(false, "x")).digest());
}

#[test]
fn nested_fallback_scope_cannot_hide_an_unbound_variable() {
    let mut p = program(expression(true, "x"));
    if let Literal::Bind { expr, .. } = &mut p.rules[0].body[1] {
        *expr = expression(true, "ghost");
    }
    assert!(p.validate().is_err());
    assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
    assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
}
