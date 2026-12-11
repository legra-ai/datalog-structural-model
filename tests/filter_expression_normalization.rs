//! Existing condition nodes preserve one complete expression before a final guard.
use datalog_structural_model::*;

fn var(name: &str) -> Term {
    Term::Variable(VariableSymbol::new(name))
}
fn encoded(value: bool) -> Term {
    // Opaque fixture tokens: a real adapter supplies its Boolean term encoding.
    Term::Constant(ConstantSymbol::new(if value {
        "fixture:true"
    } else {
        "fixture:false"
    }))
}
fn boolean_value(condition: BindExpr) -> BindExpr {
    BindExpr::If {
        condition: Box::new(condition),
        then_branch: Box::new(BindExpr::Term(encoded(true))),
        else_branch: Box::new(BindExpr::Term(encoded(false))),
    }
}
fn boolean_operand(expression: BindExpr) -> BuiltinFilter<BindExpr> {
    BuiltinFilter::SameTerm(boolean_value(expression), BindExpr::Term(encoded(true)))
}
fn compound() -> BindExpr {
    BindExpr::Boolean(Box::new(BuiltinFilter::Or(
        Box::new(boolean_operand(BindExpr::Coalesce(vec![]))),
        Box::new(boolean_operand(BindExpr::Term(encoded(true)))),
    )))
}
fn program(expression: BindExpr, target: &str) -> Program {
    Program {
        rules: vec![Rule::new(
            Atom {
                predicate: PredicateSymbol::new("answer"),
                terms: vec![var("x")],
            },
            vec![
                Literal::Positive(Atom {
                    predicate: PredicateSymbol::new("input"),
                    terms: vec![var("x")],
                }),
                Literal::Bind {
                    var: VariableSymbol::new(target),
                    expr: boolean_value(expression),
                },
                Literal::Filter(BuiltinFilter::SameTerm(var(target), encoded(true))),
            ],
        )],
    }
}
fn verify(p: &Program) {
    p.validate_for(&DatalogProfile::new(
        p.required_capabilities(),
        EqualityMode::Default,
    ))
    .unwrap();
    let json: Program = serde_json::from_str(&serde_json::to_string(p).unwrap()).unwrap();
    let binary: Program = postcard::from_bytes(&postcard::to_allocvec(p).unwrap()).unwrap();
    assert_eq!(p, &json);
    assert_eq!(p, &binary);
    assert_eq!(p.digest(), binary.digest());
    assert_eq!(p.required_capabilities(), binary.required_capabilities());
}
#[test]
fn arbitrary_scalar_conditions_retain_their_complete_expression() {
    for expression in [
        BindExpr::Term(var("x")),
        BindExpr::StrLen(Box::new(BindExpr::Term(var("x")))),
        BindExpr::Div(
            Box::new(BindExpr::Term(var("x"))),
            Box::new(BindExpr::Term(Term::Constant(ConstantSymbol::new(
                "fixture:zero",
            )))),
        ),
    ] {
        let p = program(expression.clone(), "guard");
        verify(&p);
        let Literal::Bind {
            expr: BindExpr::If { condition, .. },
            ..
        } = &p.rules[0].body[1]
        else {
            panic!("one condition binding")
        };
        assert_eq!(**condition, expression);
        assert_eq!(p.rules[0].body.len(), 3);
    }
}
#[test]
fn fallible_boolean_branches_are_not_hoisted_into_separate_body_bindings() {
    let expression = compound();
    let p = program(expression.clone(), "guard");
    verify(&p);
    let Literal::Bind { expr, .. } = &p.rules[0].body[1] else {
        panic!("one whole-expression binding")
    };
    assert_eq!(*expr, boolean_value(expression));
    assert_eq!(p.rules[0].body.iter().filter(|l| l.is_bind()).count(), 1);
    assert_eq!(p.rules[0].body.iter().filter(|l| l.is_filter()).count(), 1);
    assert!(matches!(
        &p.rules[0].body[2],
        Literal::Filter(BuiltinFilter::SameTerm(_, _))
    ));
}
#[test]
fn normalization_requires_each_exact_existing_operation() {
    let p = program(compound(), "guard");
    for missing in [
        DatalogFeature::Binding(BindingKind::If),
        DatalogFeature::Binding(BindingKind::Boolean),
        DatalogFeature::Binding(BindingKind::Coalesce),
        DatalogFeature::Filter(FilterKind::SameTerm),
        DatalogFeature::Filter(FilterKind::Or),
    ] {
        // bounded: features of the finite authored expression above.
        let supported = p
            .required_capabilities()
            .iter()
            .filter(|feature| **feature != missing)
            .fold(DatalogCapabilities::positive(), |set, feature| {
                set.with(*feature)
            });
        match p.validate_for(&DatalogProfile::new(supported, EqualityMode::Default)) {
            Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
                error.missing(),
                &DatalogCapabilities::positive().with(missing)
            ),
            other => panic!("missing normalization operation was admitted: {other:?}"),
        }
    }
}
#[test]
fn unbound_conditions_and_colliding_temporary_names_are_rejected() {
    for p in [
        program(BindExpr::Term(var("outside")), "guard"),
        program(compound(), "x"),
    ] {
        assert!(p.validate().is_err());
        assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
        assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
    }
    verify(&program(compound(), "fresh"));
}
#[test]
fn nested_condition_terms_remain_subject_to_structural_limits() {
    let quoted = Term::TripleTerm(Box::new(Atom {
        predicate: PredicateSymbol::new("quoted"),
        terms: vec![var("x")],
    }));
    let p = program(BindExpr::Term(quoted), "guard");
    verify(&p);
    let profile = DatalogProfile::new(p.required_capabilities(), EqualityMode::Default)
        .with_limits(ValidationLimits::standard().with_triple_term_nesting(0));
    assert!(matches!(
        p.validate_for(&profile),
        Err(ProfileCheckError::InvalidProgram(
            ProgramValidationError::TripleTermNestingExceeded { .. }
        ))
    ));
}
#[test]
fn materializing_a_condition_does_not_hide_clock_invention() {
    let mut p = program(BindExpr::Now, "guard");
    p.rules[0].head = Atom {
        predicate: PredicateSymbol::new("input"),
        terms: vec![var("guard")],
    }
    .into();
    p.validate().unwrap();
    assert!(p.check_weak_acyclicity().is_err());
    verify(&program(BindExpr::Now, "guard"));
}

#[test]
fn condition_materialization_follows_its_derived_binding_dependencies() {
    let expression = BindExpr::Boolean(Box::new(BuiltinFilter::SameTerm(
        BindExpr::Term(var("derived")),
        BindExpr::Term(encoded(true)),
    )));
    let producer = Literal::Bind {
        var: VariableSymbol::new("derived"),
        expr: BindExpr::Term(var("x")),
    };
    let mut p = program(expression, "guard");
    let mut original = p.clone();
    original.rules[0].body = vec![
        original.rules[0].body[0].clone(),
        Literal::Filter(BuiltinFilter::SameTerm(var("derived"), encoded(true))),
        producer.clone(),
    ];
    // A body filter can refer to a later derived binding in the same scope.
    verify(&original);
    p.rules[0].body.push(producer.clone());
    // Its replacement BIND must instead follow that binding's producer.
    assert!(matches!(
        p.validate(),
        Err(ProgramValidationError::UnsafeBind { .. })
    ));
    assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
    assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
    p.rules[0].body.pop().unwrap();
    p.rules[0].body.insert(1, producer);
    verify(&p);
}
