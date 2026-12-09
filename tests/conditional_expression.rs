//! Conditional expression structure retains branch and error contexts.
use datalog_structural_model::{
    Atom, BindExpr, BindingKind, ConstantSymbol, DatalogCapabilities, DatalogFeature,
    DatalogProfile, EqualityMode, Literal, PredicateSymbol, ProfileCheckError, Program, Rule, Term,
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

fn term(value: &str) -> BindExpr {
    BindExpr::Term(Term::Constant(ConstantSymbol::new(value)))
}

#[test]
fn condition_and_both_branches_contribute_distinct_variables() {
    let variable = |name: &str| Box::new(BindExpr::Term(Term::Variable(VariableSymbol::new(name))));
    let expr = BindExpr::If {
        condition: variable("condition"),
        then_branch: variable("yes"),
        else_branch: variable("no"),
    };
    assert_eq!(
        expr.variables(),
        ["condition", "yes", "no"]
            .into_iter()
            .map(VariableSymbol::new)
            .collect()
    );
}

#[test]
fn profiles_must_explicitly_support_conditional_selection() {
    let p = program(expression());
    let conditional = DatalogFeature::Binding(BindingKind::If);
    let supported = p
        .required_capabilities()
        .iter()
        .filter(|feature| **feature != conditional)
        .fold(DatalogCapabilities::positive(), |caps, feature| {
            caps.with(*feature)
        });
    match p.validate_for(&DatalogProfile::new(supported, EqualityMode::Default)) {
        Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
            error.missing(),
            &DatalogCapabilities::positive().with(conditional)
        ),
        result => panic!("expected exact conditional admission rejection: {result:?}"),
    }
}

#[test]
fn clock_use_in_any_child_remains_visible_to_conservative_termination() {
    for slot in 0..3 {
        let mut children = [term("condition"), term("yes"), term("no")];
        children[slot] = BindExpr::Now;
        let [condition, then_branch, else_branch] = children;
        let mut p = program(BindExpr::If {
            condition: Box::new(condition),
            then_branch: Box::new(then_branch),
            else_branch: Box::new(else_branch),
        });
        p.rules[0].head = Rule::new(
            Atom {
                predicate: PredicateSymbol::new("input"),
                terms: vec![Term::Variable(VariableSymbol::new("out"))],
            },
            vec![],
        )
        .head;
        for mode in [EqualityMode::Default, EqualityMode::SameAs] {
            assert!(
                p.check_weak_acyclicity_with_equality_mode(mode).is_err(),
                "child {slot}"
            );
        }
    }
}

#[test]
fn independent_conditional_digest_vectors_preserve_condition_and_branch_order() {
    // The independent encoder reproduced the concatenation control before
    // writing conditional tag 44 and its three ordered scalar operands.
    let cases = [
        (
            "condition",
            "alpha",
            "beta",
            "fbc1a5510ced0972304a8259f974a385bf4a11ea69df27d5fb881acd163ce856",
        ),
        (
            "condition",
            "beta",
            "alpha",
            "c576e87dd3d637703393e59fa24f6da3ac815b9316f31b885fb7a9ae11657e14",
        ),
        (
            "other",
            "alpha",
            "beta",
            "f334df9f0eee446732c11ee5d142528a77ad5e23c350015647948f50e8e7d268",
        ),
    ];
    for (condition, yes, no, expected) in cases {
        let mut p = program(BindExpr::If {
            condition: Box::new(term(condition)),
            then_branch: Box::new(term(yes)),
            else_branch: Box::new(term(no)),
        });
        p.rules[0].body.remove(0);
        p.validate().unwrap();
        assert_eq!(
            p.digest().to_string(),
            expected,
            "{}-bit target",
            usize::BITS
        );
    }
}
