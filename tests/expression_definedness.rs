//! Definedness is distinct from term classification and Boolean truthiness.
use datalog_structural_model::*;
use std::collections::BTreeSet;
const X: &str = r#"{"Term":{"Variable":"x"}}"#;
const Y: &str = r#"{"Term":{"Variable":"y"}}"#;
const FIXED: &str = r#"{"Term":{"Constant":"fixed"}}"#;
fn expr(name: &str, operand: &str) -> BindExpr {
    serde_json::from_str(&format!(r#"{{"Boolean":{{"{name}":{operand}}}}}"#))
        .expect("missing definedness predicate")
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
    let bin: Program = postcard::from_bytes(&postcard::to_allocvec(p).unwrap()).unwrap();
    assert_eq!(json, *p);
    assert_eq!(bin, *p);
    assert_eq!(bin.digest(), p.digest());
    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
        p.validate_for(&DatalogProfile::new(p.required_capabilities(), mode))
            .unwrap();
    }
}
#[test]
fn definedness_has_an_exact_predicate_identity_for_both_operand_models() {
    let kind: FilterKind = serde_json::from_str("\"Bound\"").unwrap();
    assert_eq!(postcard::to_allocvec(&kind).unwrap(), [21]);
    assert!(FilterKind::ALL.contains(&kind));
    assert!(DatalogCapabilities::all_model_features().contains(&DatalogFeature::Filter(kind)));
    let filter: BuiltinFilter = serde_json::from_str(r#"{"Bound":{"Variable":"x"}}"#).unwrap();
    assert_eq!(filter.kind(), kind);
    assert_eq!(postcard::to_allocvec(&filter).unwrap()[0], 21);
    assert_eq!(
        filter.variables(),
        BTreeSet::from([VariableSymbol::new("x")])
    );
    assert_eq!(
        postcard::from_bytes::<BuiltinFilter>(&postcard::to_allocvec(&filter).unwrap()).unwrap(),
        filter
    );
    verify(&program(expr("Bound", X), false));
}
#[test]
fn term_classification_capabilities_do_not_admit_definedness() {
    let kind: FilterKind = serde_json::from_str("\"Bound\"").unwrap();
    let missing = DatalogFeature::Filter(kind);
    let p = program(expr("Bound", X), false);
    let mut supported = DatalogCapabilities::positive()
        .with(DatalogFeature::Filter(FilterKind::IsLiteral))
        .with(DatalogFeature::Filter(FilterKind::IsNumeric));
    for f in p.required_capabilities().iter() {
        if *f != missing {
            supported = supported.with(*f);
        }
    }
    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
        match p.validate_for(&DatalogProfile::new(supported.clone(), mode)) {
            Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
                error.missing(),
                &DatalogCapabilities::positive().with(missing)
            ),
            other => panic!("incorrect definedness admission {other:?}"),
        }
    }
}
#[test]
fn any_authored_value_or_undefined_operand_remains_inside_definedness() {
    let operands = [
        X,
        r#"{"Term":{"Constant":"false"}}"#,
        r#"{"Term":{"Constant":"0"}}"#,
        r#"{"Term":{"Constant":"urn:example:value"}}"#,
        r#"{"Coalesce":[]}"#,
    ];
    let mut identities = BTreeSet::new();
    for operand in operands {
        let inner = expr("Bound", operand);
        let expected = format!(r#"{{"Coalesce":[{{"Boolean":{{"Bound":{operand}}}}},{FIXED}]}}"#);
        let nested: BindExpr = serde_json::from_str(&expected).unwrap();
        let p = program(nested, false);
        assert_eq!(p.rules[0].body.len(), 2);
        assert!(identities.insert(p.digest()));
        verify(&p);
        let Literal::Bind {
            expr: BindExpr::Coalesce(children),
            ..
        } = &p.rules[0].body[1]
        else {
            panic!("coalescing binding")
        };
        assert_eq!(children[0], inner);
    }
}
#[test]
fn static_rule_scope_remains_strict_even_for_definedness() {
    let ghost = r#"{"Term":{"Variable":"ghost"}}"#;
    let filter: BuiltinFilter = serde_json::from_str(r#"{"Bound":{"Variable":"ghost"}}"#).unwrap();
    assert_eq!(
        filter.variables(),
        BTreeSet::from([VariableSymbol::new("ghost")])
    );
    let mut p = program(expr("Bound", X), false);
    p.rules[0].body[1] = Literal::Bind {
        var: VariableSymbol::new("out"),
        expr: expr("Bound", ghost),
    };
    assert!(matches!(
        p.validate(),
        Err(ProgramValidationError::UnsafeBind { .. })
    ));
    assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
    assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
    p.rules[0].head = RuleHead::Falsum;
    p.rules[0].body[1] = Literal::Filter(filter);
    assert!(p.validate().is_err());
    assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
}
#[test]
fn forward_positive_sources_remain_available_to_definedness() {
    let scalar = format!(r#"{{"Div":[{X},{Y}]}}"#);
    let mut p = program(expr("Bound", &scalar), false);
    p.rules[0].body.swap(0, 1);
    verify(&p);
    p.check_weak_acyclicity().unwrap();
}
#[test]
fn structural_limits_visit_term_and_scalar_definedness_operands() {
    let quoted = r#"{"TripleTerm":{"predicate":"quoted","terms":[{"Variable":"x"}]}}"#;
    let mut p = program(expr("Bound", &format!(r#"{{"Term":{quoted}}}"#)), false);
    let profile = DatalogProfile::new(p.required_capabilities(), EqualityMode::Default)
        .with_limits(ValidationLimits::standard().with_triple_term_nesting(0));
    assert!(matches!(
        p.validate_for(&profile),
        Err(ProfileCheckError::InvalidProgram(
            ProgramValidationError::TripleTermNestingExceeded { .. }
        ))
    ));
    p.rules[0].head = RuleHead::Falsum;
    p.rules[0].body[1] =
        Literal::Filter(serde_json::from_str(&format!(r#"{{"Bound":{quoted}}}"#)).unwrap());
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
fn all_nested_generators_retain_conservative_invocation_controls() {
    for generator in ["Now", "Rand", "Uuid", "StrUuid", "FreshBNode"] {
        let generated = format!("\"{generator}\"");
        let p = program(expr("Bound", &generated), false);
        assert_eq!(p.check_weak_acyclicity().unwrap().special_edges(), 2);
        verify(&p);
        let recursive = program(expr("Bound", &generated), true);
        for mode in [EqualityMode::Default, EqualityMode::SameAs] {
            assert!(
                recursive
                    .check_weak_acyclicity_with_equality_mode(mode)
                    .is_err()
            );
        }
    }
}
#[test]
fn unused_definedness_generators_do_not_taint_copied_head_values() {
    for generator in ["Now", "Rand", "Uuid", "StrUuid", "FreshBNode"] {
        let generated = format!("\"{generator}\"");
        let mut p = program(expr("Bound", &generated), true);
        let RuleHead::Atom(head) = &mut p.rules[0].head else {
            panic!("head")
        };
        head.terms[0] = Term::Variable(VariableSymbol::new("x"));
        for mode in [EqualityMode::Default, EqualityMode::SameAs] {
            assert_eq!(
                p.check_weak_acyclicity_with_equality_mode(mode)
                    .unwrap()
                    .special_edges(),
                0
            );
        }
        verify(&p);
    }
}
#[test]
fn fixed_unary_arity_and_binary_completeness_are_checked() {
    let present = expr("Bound", X);
    for invalid in [
        "\"Bound\"".to_owned(),
        r#"{"Bound":[]}"#.to_owned(),
        format!(r#"{{"Bound":[{X},{Y}]}}"#),
    ] {
        assert!(serde_json::from_str::<BuiltinFilter<BindExpr>>(&invalid).is_err());
        assert!(serde_json::from_str::<BuiltinFilter>(&invalid).is_err());
    }
    let bytes = postcard::to_allocvec(&present).unwrap();
    for length in 0..bytes.len() {
        assert!(postcard::from_bytes::<BindExpr>(&bytes[..length]).is_err());
    }
}
#[test]
fn existing_literal_test_is_the_positive_control() {
    verify(&program(expr("IsLiteral", X), false));
    assert_eq!(postcard::to_allocvec(&FilterKind::IsLiteral).unwrap(), [11]);
}

#[test]
fn independent_definedness_program_identities_are_frozen() {
    for line in include_str!("golden/definedness_programs_v4.txt").lines() {
        let (label, expected) = line.split_once(' ').expect("named definedness vector");
        let style = label.strip_prefix("Bound-").unwrap();
        let operand = match style {
            "Div" => format!(r#"{{"Div":[{X},{Y}]}}"#),
            "Undefined" => r#"{"Coalesce":[]}"#.to_owned(),
            "False" => r#"{"Term":{"Constant":"false"}}"#.to_owned(),
            "Zero" => r#"{"Term":{"Constant":"0"}}"#.to_owned(),
            "Iri" => r#"{"Term":{"Constant":"urn:example:value"}}"#.to_owned(),
            "ZonedUndefined" => {
                format!(r#"{{"ToTimezone":{{"value":{FIXED},"timezone":{{"Coalesce":[]}}}}}}"#)
            }
            _ => X.to_owned(),
        };
        let mut scalar = expr("Bound", &operand);
        if style == "Not" {
            let BindExpr::Boolean(inner) = scalar else {
                panic!("Boolean")
            };
            scalar = BindExpr::Boolean(Box::new(BuiltinFilter::Not(inner)));
        }
        if style == "Coalesce" {
            scalar = BindExpr::Coalesce(vec![
                scalar,
                BindExpr::Term(Term::Constant(ConstantSymbol::new("fallback"))),
            ]);
        }
        let mut p = program(scalar, false);
        if style == "Body" {
            p.rules[0].body[1] =
                Literal::Filter(serde_json::from_str(r#"{"Bound":{"Variable":"x"}}"#).unwrap());
            p.rules[0].head = RuleHead::Atom(Atom {
                predicate: PredicateSymbol::new("output"),
                terms: vec![Term::Variable(VariableSymbol::new("x"))],
            });
        } else {
            let RuleHead::Atom(head) = &mut p.rules[0].head else {
                panic!("atomic head")
            };
            head.terms.pop();
        }
        assert_eq!(p.digest().to_string(), expected, "{label}");
    }
}
