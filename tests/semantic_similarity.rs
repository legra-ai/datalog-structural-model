//! Similarity operands and evaluator context remain explicit at model boundaries.
use datalog_structural_model::*;
use std::collections::BTreeSet;

const X: &str = r#"{"Term":{"Variable":"x"}}"#;
const Y: &str = r#"{"Term":{"Variable":"y"}}"#;
const FIXED: &str = r#"{"Term":{"Constant":"opaque text λ"}}"#;

fn expression(left: &str, right: &str) -> BindExpr {
    serde_json::from_str(&format!(r#"{{"SemanticSimilarity":[{left},{right}]}}"#))
        .expect("missing semantic similarity form")
}
fn program(expr: BindExpr, recursive: bool) -> Program {
    let var = |s| Term::Variable(VariableSymbol::new(s));
    Program::try_new(vec![Rule::new(
        Atom {
            predicate: PredicateSymbol::new(if recursive { "input" } else { "output" }),
            terms: vec![var("out"), var("y")],
        },
        vec![
            Literal::Positive(Atom {
                predicate: PredicateSymbol::new("input"),
                terms: vec![var("x"), var("y")],
            }),
            Literal::Bind {
                var: VariableSymbol::new("out"),
                expr,
            },
        ],
    )])
    .unwrap()
}
fn verify(p: &Program) {
    let json: Program = serde_json::from_str(&serde_json::to_string(p).unwrap()).unwrap();
    let binary: Program = postcard::from_bytes(&postcard::to_allocvec(p).unwrap()).unwrap();
    assert_eq!(json, *p);
    assert_eq!(binary, *p);
    assert_eq!(binary.digest(), p.digest());
    assert_eq!(binary.required_capabilities(), p.required_capabilities());
    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
        let profile = DatalogProfile::new(p.required_capabilities(), mode);
        assert_eq!(json.validate_for(&profile), p.validate_for(&profile));
        assert_eq!(binary.validate_for(&profile), p.validate_for(&profile));
        assert_eq!(
            binary.check_weak_acyclicity_with_equality_mode(mode),
            p.check_weak_acyclicity_with_equality_mode(mode)
        );
    }
}
#[test]
fn exact_appended_identity_and_checked_transport() {
    let kind: BindingKind = serde_json::from_str("\"SemanticSimilarity\"").unwrap();
    assert_eq!(postcard::to_allocvec(&kind).unwrap(), [124]);
    assert!(BindingKind::ALL.contains(&kind));
    let expr = expression(X, Y);
    assert_eq!(expr.kind(), kind);
    assert_eq!(postcard::to_allocvec(&expr).unwrap()[0], 113);
    assert_eq!(
        expr.variables(),
        BTreeSet::from([VariableSymbol::new("x"), VariableSymbol::new("y")])
    );
    let p = program(expr, false);
    p.validate_for(&DatalogProfile::new(
        p.required_capabilities(),
        EqualityMode::Default,
    ))
    .unwrap();
    verify(&p);
}
#[test]
fn every_other_capability_still_refuses_similarity() {
    let kind: BindingKind = serde_json::from_str("\"SemanticSimilarity\"").unwrap();
    let missing = DatalogFeature::Binding(kind);
    let mut capabilities = DatalogCapabilities::positive();
    for feature in DatalogCapabilities::all_model_features().iter() {
        if *feature != missing {
            capabilities = capabilities.with(*feature);
        }
    }
    let p = program(expression(X, Y), false);
    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
        match p.validate_for(&DatalogProfile::new(capabilities.clone(), mode)) {
            Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
                error.missing(),
                &DatalogCapabilities::positive().with(missing)
            ),
            other => panic!("wrong similarity admission: {other:?}"),
        }
    }
}
#[test]
fn operand_roles_and_unsafe_nested_loading_are_checked() {
    let left = program(expression(X, FIXED), false);
    let right = program(expression(FIXED, X), false);
    assert_ne!(left.digest(), right.digest());
    assert_ne!(left.digest(), program(expression(Y, FIXED), false).digest());
    for (a, b) in [(X, FIXED), (FIXED, Y)] {
        let mut p = program(expression(a, b), false);
        let ghost = r#"{"Term":{"Variable":"ghost"}}"#;
        p.rules[0].body[1] = Literal::Bind {
            var: VariableSymbol::new("out"),
            expr: expression(
                if a == X { ghost } else { a },
                if b == Y { ghost } else { b },
            ),
        };
        assert!(matches!(
            p.validate(),
            Err(ProgramValidationError::UnsafeBind { .. })
        ));
        assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
        assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
    }
}
#[test]
fn external_model_context_cannot_certify_recursive_result_invention() {
    // Two operand-origin edges plus two invocation-control edges; constants
    // have only the two control edges from the positive input atom's slots.
    for (expr, edges) in [(expression(X, Y), 4), (expression(FIXED, FIXED), 2)] {
        let p = program(expr.clone(), false);
        assert_eq!(p.check_weak_acyclicity().unwrap().special_edges(), edges);
        verify(&p);
        let mut p = program(expr, true);
        for mode in [EqualityMode::Default, EqualityMode::SameAs] {
            assert!(p.check_weak_acyclicity_with_equality_mode(mode).is_err());
        }
        let RuleHead::Atom(head) = &mut p.rules[0].head else {
            panic!("head")
        };
        head.terms[0] = Term::Variable(VariableSymbol::new("x"));
        assert_eq!(p.check_weak_acyclicity().unwrap().special_edges(), 0);
        verify(&p);
    }
}
#[test]
fn lazy_contexts_and_truncated_or_wrong_arity_inputs_are_preserved() {
    for expr in [
        expression(r#"{"Coalesce":[]}"#, X),
        expression(X, r#"{"Coalesce":[]}"#),
    ] {
        verify(&program(
            BindExpr::Coalesce(vec![expr, serde_json::from_str(FIXED).unwrap()]),
            false,
        ));
    }
    for json in [
        r#"{"SemanticSimilarity":[]}"#.to_owned(),
        format!(r#"{{"SemanticSimilarity":[{X}]}}"#),
        format!(r#"{{"SemanticSimilarity":[{X},{Y},{FIXED}]}}"#),
        format!(r#"{{"SemanticSimilarity":[null,{Y}]}}"#),
    ] {
        assert!(serde_json::from_str::<BindExpr>(&json).is_err());
    }
    let bytes = postcard::to_allocvec(&expression(X, Y)).unwrap();
    for length in 0..bytes.len() {
        assert!(postcard::from_bytes::<BindExpr>(&bytes[..length]).is_err());
    }
}
#[test]
fn existing_numeric_binary_operation_is_the_control() {
    let p = program(
        BindExpr::Hypot(
            Box::new(serde_json::from_str(X).unwrap()),
            Box::new(serde_json::from_str(Y).unwrap()),
        ),
        false,
    );
    assert_ne!(p.digest(), program(expression(X, Y), false).digest());
    verify(&p);
}

#[test]
fn both_operands_obey_structural_limits_and_body_term_rules() {
    let quoted = r#"{"Term":{"TripleTerm":{"predicate":"quoted","terms":[{"Variable":"x"}]}}}"#;
    let skolem = r#"{"Term":{"Skolem":{"name":"mint","args":[{"Constant":"invalid"}]}}}"#;
    for left in [false, true] {
        let p = program(
            expression(if left { quoted } else { X }, if left { Y } else { quoted }),
            false,
        );
        let profile = DatalogProfile::new(p.required_capabilities(), EqualityMode::Default)
            .with_limits(ValidationLimits::standard().with_triple_term_nesting(0));
        assert!(matches!(
            p.validate_for(&profile),
            Err(ProfileCheckError::InvalidProgram(
                ProgramValidationError::TripleTermNestingExceeded { .. }
            ))
        ));
        let mut p = program(expression(X, Y), false);
        p.rules[0].body[1] = Literal::Bind {
            var: VariableSymbol::new("out"),
            expr: expression(if left { skolem } else { X }, if left { Y } else { skolem }),
        };
        assert!(matches!(
            p.validate(),
            Err(ProgramValidationError::SkolemInBodyAtom { .. })
        ));
        assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
        assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
    }
}

#[test]
fn nested_context_dependencies_remain_visible_without_tainting_numeric_calls() {
    let similarity = expression(FIXED, FIXED);
    let fixed = || serde_json::from_str::<BindExpr>(FIXED).unwrap();
    for expr in [
        BindExpr::Coalesce(vec![similarity.clone(), fixed()]),
        BindExpr::Boolean(Box::new(BuiltinFilter::Bound(similarity.clone()))),
        BindExpr::If {
            condition: Box::new(fixed()),
            then_branch: Box::new(fixed()),
            else_branch: Box::new(similarity),
        },
    ] {
        let p = program(expr, true);
        let kind: BindingKind = serde_json::from_str("\"SemanticSimilarity\"").unwrap();
        assert!(
            p.required_capabilities()
                .contains(&DatalogFeature::Binding(kind))
        );
        for mode in [EqualityMode::Default, EqualityMode::SameAs] {
            assert!(p.check_weak_acyclicity_with_equality_mode(mode).is_err());
        }
        verify(&p);
    }
    let p = program(BindExpr::Hypot(Box::new(fixed()), Box::new(fixed())), true);
    assert_eq!(p.check_weak_acyclicity().unwrap().special_edges(), 0);
    verify(&p);
}
