//! RDF 1.2 triple-term functions keep operand roles and exact capabilities explicit.
use datalog_structural_model::*;
use std::collections::BTreeSet;

const X: &str = r#"{"Term":{"Variable":"x"}}"#;
const Y: &str = r#"{"Term":{"Variable":"y"}}"#;
const P: &str = r#"{"Term":{"Constant":"<urn:p>"}}"#;
const GHOST: &str = r#"{"Term":{"Variable":"ghost"}}"#;

fn triple(subject: &str, predicate: &str, object: &str) -> BindExpr {
    serde_json::from_str(&format!(
        r#"{{"TripleTermFunction":{{"Triple":{{"subject":{subject},"predicate":{predicate},"object":{object}}}}}}}"#
    ))
    .expect("missing triple construction form")
}
fn access(name: &str, operand: &str) -> BindExpr {
    serde_json::from_str(&format!(
        r#"{{"TripleTermFunction":{{"{name}":{operand}}}}}"#
    ))
    .expect("missing triple access form")
}
fn var(name: &str) -> Term {
    Term::Variable(VariableSymbol::new(name))
}
fn program(literal: Literal, recursive: bool) -> Program {
    let head = if matches!(literal, Literal::Bind { .. }) {
        "out"
    } else {
        "x"
    };
    Program::try_new(vec![Rule::new(
        Atom {
            predicate: PredicateSymbol::new(if recursive { "input" } else { "output" }),
            terms: vec![var(head), var("y")],
        },
        vec![
            Literal::Positive(Atom {
                predicate: PredicateSymbol::new("input"),
                terms: vec![var("x"), var("y")],
            }),
            literal,
        ],
    )])
    .unwrap()
}
fn bind(expr: BindExpr) -> Literal {
    Literal::Bind {
        var: VariableSymbol::new("out"),
        expr,
    }
}
fn bound(expr: BindExpr, recursive: bool) -> Program {
    program(bind(expr), recursive)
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
        p.validate_for(&profile).unwrap();
        assert_eq!(json.validate_for(&profile), p.validate_for(&profile));
        assert_eq!(binary.validate_for(&profile), p.validate_for(&profile));
        assert_eq!(
            binary.check_weak_acyclicity_with_equality_mode(mode),
            p.check_weak_acyclicity_with_equality_mode(mode)
        );
    }
}
fn cases() -> [(BindExpr, &'static str); 4] {
    [
        (triple(X, P, Y), "Triple"),
        (access("Subject", X), "Subject"),
        (access("Predicate", X), "Predicate"),
        (access("Object", X), "Object"),
    ]
}
fn missing_refused(p: &Program, missing: DatalogFeature) {
    let mut capabilities = DatalogCapabilities::positive();
    for feature in DatalogCapabilities::all_model_features().iter() {
        if *feature != missing {
            capabilities = capabilities.with(*feature);
        }
    }
    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
        match p.validate_for(&DatalogProfile::new(capabilities.clone(), mode)) {
            Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
                error.missing(),
                &DatalogCapabilities::positive().with(missing)
            ),
            other => panic!("wrong triple-term admission: {other:?}"),
        }
    }
}

#[test]
fn exact_appended_identities_and_checked_transport() {
    for (index, (expr, name)) in cases().into_iter().enumerate() {
        let kind: BindingKind = serde_json::from_str(&format!("\"{name}\"")).unwrap();
        assert_eq!(
            postcard::to_allocvec(&kind).unwrap(),
            postcard::to_allocvec(&(125 + index as u32)).unwrap()
        );
        assert!(BindingKind::ALL.contains(&kind));
        assert_eq!(expr.kind(), kind);
        let bytes = postcard::to_allocvec(&expr).unwrap();
        assert_eq!(bytes[..2], [114, index as u8]);
        assert!(expr.variables().contains(&VariableSymbol::new("x")));
        let p = bound(expr, false);
        assert!(
            p.required_capabilities()
                .contains(&DatalogFeature::Binding(kind))
        );
        verify(&p);
    }
    assert_eq!(
        triple(X, P, Y).variables(),
        BTreeSet::from([VariableSymbol::new("x"), VariableSymbol::new("y")])
    );
    let kind: FilterKind = serde_json::from_str("\"IsTriple\"").unwrap();
    assert_eq!(postcard::to_allocvec(&kind).unwrap(), [24]);
    assert!(FilterKind::ALL.contains(&kind));
    let test: BuiltinFilter = serde_json::from_str(r#"{"IsTriple":{"Variable":"x"}}"#).unwrap();
    assert_eq!(test.kind(), kind);
    assert_eq!(postcard::to_allocvec(&test).unwrap()[0], 24);
    let p = program(Literal::Filter(test), false);
    assert!(
        p.required_capabilities()
            .contains(&DatalogFeature::Filter(kind))
    );
    verify(&p);
}

#[test]
fn every_other_capability_still_refuses_each_function() {
    for (expr, name) in cases() {
        let kind: BindingKind = serde_json::from_str(&format!("\"{name}\"")).unwrap();
        missing_refused(&bound(expr, false), DatalogFeature::Binding(kind));
    }
    let test: BuiltinFilter = serde_json::from_str(r#"{"IsTriple":{"Variable":"x"}}"#).unwrap();
    let kind = test.kind();
    missing_refused(
        &program(Literal::Filter(test), false),
        DatalogFeature::Filter(kind),
    );
}

#[test]
fn operand_roles_and_function_identities_are_distinct() {
    let mut digests = BTreeSet::new();
    for expr in [
        triple(X, P, Y),
        triple(Y, P, X),
        triple(X, Y, P),
        access("Subject", X),
        access("Predicate", X),
        access("Object", X),
        access("Object", Y),
    ] {
        assert!(digests.insert(bound(expr, false).digest()));
    }
    let structural = Term::TripleTerm(Box::new(Atom {
        predicate: PredicateSymbol::new("urn:rdf-reasoning:triple"),
        terms: vec![
            var("x"),
            serde_json::from_str(r#"{"Constant":"<urn:p>"}"#).unwrap(),
            var("y"),
        ],
    }));
    let p = bound(BindExpr::Term(structural), false);
    assert!(digests.insert(p.digest()));
    let triple_terms = DatalogFeature::TripleTerms;
    assert!(p.required_capabilities().contains(&triple_terms));
    assert!(
        !bound(triple(X, P, Y), false)
            .required_capabilities()
            .contains(&triple_terms)
    );
}

#[test]
fn unbound_operands_are_rejected_at_every_boundary() {
    for expr in [
        triple(GHOST, P, Y),
        triple(X, GHOST, Y),
        triple(X, P, GHOST),
        access("Subject", GHOST),
        access("Object", GHOST),
    ] {
        let mut p = bound(triple(X, P, Y), false);
        p.rules[0].body[1] = bind(expr);
        assert!(matches!(
            p.validate(),
            Err(ProgramValidationError::UnsafeBind { .. })
        ));
        assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
        assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
    }
    let mut p = program(
        Literal::Filter(serde_json::from_str(r#"{"IsTriple":{"Variable":"x"}}"#).unwrap()),
        false,
    );
    p.rules[0].body[1] =
        Literal::Filter(serde_json::from_str(r#"{"IsTriple":{"Variable":"ghost"}}"#).unwrap());
    assert!(matches!(
        p.validate(),
        Err(ProgramValidationError::UnsafeFilter { .. })
    ));
    assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
}

#[test]
fn malformed_or_truncated_inputs_are_rejected() {
    for json in [
        r#"{"TripleTermFunction":{}}"#.to_owned(),
        format!(r#"{{"TripleTermFunction":{{"Triple":{{"subject":{X},"predicate":{P}}}}}}}"#),
        format!(
            r#"{{"TripleTermFunction":{{"Triple":{{"subject":{X},"predicate":{P},"object":{Y},"graph":{Y}}}}}}}"#
        ),
        format!(r#"{{"TripleTermFunction":{{"Subject":[{X},{Y}]}}}}"#),
        format!(r#"{{"TripleTermFunction":{{"Graph":{X}}}}}"#),
        r#"{"TripleTermFunction":{"Object":null}}"#.to_owned(),
    ] {
        assert!(serde_json::from_str::<BindExpr>(&json).is_err(), "{json}");
    }
    assert!(serde_json::from_str::<BuiltinFilter>(r#"{"IsTriple":[]}"#).is_err());
    for (expr, _) in cases() {
        let bytes = postcard::to_allocvec(&expr).unwrap();
        for length in 0..bytes.len() {
            assert!(postcard::from_bytes::<BindExpr>(&bytes[..length]).is_err());
        }
    }
}

#[test]
fn every_operand_obeys_structural_limits_and_body_term_rules() {
    let quoted = r#"{"Term":{"TripleTerm":{"predicate":"quoted","terms":[{"Variable":"x"}]}}}"#;
    let skolem = r#"{"Term":{"Skolem":{"name":"mint","args":[{"Constant":"invalid"}]}}}"#;
    for nested in [quoted, skolem] {
        for expr in [
            triple(nested, P, Y),
            triple(X, nested, Y),
            triple(X, P, nested),
            access("Predicate", nested),
        ] {
            let mut p = bound(triple(X, P, Y), false);
            p.rules[0].body[1] = bind(expr);
            if nested == quoted {
                let profile = DatalogProfile::new(p.required_capabilities(), EqualityMode::Default)
                    .with_limits(ValidationLimits::standard().with_triple_term_nesting(0));
                assert!(matches!(
                    p.validate_for(&profile),
                    Err(ProfileCheckError::InvalidProgram(
                        ProgramValidationError::TripleTermNestingExceeded { .. }
                    ))
                ));
            } else {
                assert!(matches!(
                    p.validate(),
                    Err(ProgramValidationError::SkolemInBodyAtom { .. })
                ));
                assert!(
                    postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err()
                );
            }
        }
    }
}

#[test]
fn recursive_construction_is_conservative_bind_invention() {
    for (expr, _) in cases() {
        let p = bound(expr.clone(), false);
        assert!(p.check_weak_acyclicity().unwrap().special_edges() > 0);
        verify(&p);
        let mut p = bound(expr, true);
        for mode in [EqualityMode::Default, EqualityMode::SameAs] {
            assert!(p.check_weak_acyclicity_with_equality_mode(mode).is_err());
        }
        let RuleHead::Atom(head) = &mut p.rules[0].head else {
            panic!("head")
        };
        head.terms[0] = var("x");
        assert_eq!(p.check_weak_acyclicity().unwrap().special_edges(), 0);
        verify(&p);
    }
}

#[test]
fn boolean_bindings_nest_triple_tests_over_scalar_operands() {
    let filter = BuiltinFilter::IsTriple(triple(X, P, Y));
    let p = bound(BindExpr::Boolean(Box::new(filter)), false);
    let required = p.required_capabilities();
    for feature in [
        DatalogFeature::Filter(FilterKind::IsTriple),
        DatalogFeature::Binding(BindingKind::Boolean),
        DatalogFeature::Binding(BindingKind::Triple),
    ] {
        assert!(required.contains(&feature), "{feature:?}");
    }
    verify(&p);
}
