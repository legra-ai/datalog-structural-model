//! Four coordinate roles retain exact structural identity and admission.
use datalog_structural_model::*;
use std::collections::BTreeSet;
const X: &str = r#"{"Term":{"Variable":"x"}}"#;
const Y: &str = r#"{"Term":{"Variable":"y"}}"#;
const FIXED: &str = r#"{"Term":{"Constant":"opaque coordinate λ"}}"#;
const FIELDS: [&str; 4] = ["latitude_a", "longitude_a", "latitude_b", "longitude_b"];
fn wire(operands: [&str; 4]) -> String {
    format!(
        r#"{{"GeoDistance":{{"latitude_a":{},"longitude_a":{},"latitude_b":{},"longitude_b":{}}}}}"#,
        operands[0], operands[1], operands[2], operands[3]
    )
}
fn expression(operands: [&str; 4]) -> BindExpr {
    serde_json::from_str(&wire(operands)).expect("missing geographic distance operation")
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
    assert_eq!(p.digest(), binary.digest());
    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
        p.validate_for(&DatalogProfile::new(p.required_capabilities(), mode))
            .unwrap();
    }
}
#[test]
fn distance_has_exact_appended_identity_and_transport() {
    let kind: BindingKind = serde_json::from_str("\"GeoDistance\"").unwrap();
    assert_eq!(postcard::to_allocvec(&kind).unwrap(), [111]);
    assert!(BindingKind::ALL.contains(&kind));
    assert!(DatalogCapabilities::all_model_features().contains(&DatalogFeature::Binding(kind)));
    let expr = expression([X, Y, FIXED, FIXED]);
    assert_eq!(expr.kind(), kind);
    assert_eq!(postcard::to_allocvec(&expr).unwrap()[0], 111);
    verify(&program(expr, false));
}
#[test]
fn all_other_capabilities_do_not_admit_distance() {
    let kind: BindingKind = serde_json::from_str("\"GeoDistance\"").unwrap();
    let missing = DatalogFeature::Binding(kind);
    let p = program(expression([X, Y, FIXED, FIXED]), false);
    let mut supported = DatalogCapabilities::positive();
    for f in DatalogCapabilities::all_model_features().iter() {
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
            other => panic!("incorrect geographic admission {other:?}"),
        }
    }
}
#[test]
fn every_coordinate_retains_scope_and_checked_loading() {
    for slot in 0..4 {
        let mut operands = [FIXED; 4];
        operands[slot] = X;
        assert_eq!(
            expression(operands).variables(),
            BTreeSet::from([VariableSymbol::new("x")])
        );
        let mut p = program(expression(operands), false);
        operands[slot] = r#"{"Term":{"Variable":"ghost"}}"#;
        p.rules[0].body[1] = Literal::Bind {
            var: VariableSymbol::new("out"),
            expr: expression(operands),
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
fn coordinate_roles_and_values_change_structural_identity() {
    let baseline = program(expression([FIXED; 4]), false).digest();
    let mut identities = BTreeSet::new();
    for slot in 0..4 {
        let mut operands = [FIXED; 4];
        operands[slot] = X;
        let p = program(expression(operands), false);
        assert_ne!(p.digest(), baseline);
        assert!(identities.insert(p.digest().to_string()));
        verify(&p);
    }
}
#[test]
fn fallible_coordinates_preserve_lazy_expression_contexts() {
    for slot in 0..4 {
        let mut operands = [FIXED; 4];
        operands[slot] = r#"{"Coalesce":[]}"#;
        let distance = expression(operands);
        let p = program(
            BindExpr::Coalesce(vec![distance.clone(), serde_json::from_str(FIXED).unwrap()]),
            false,
        );
        verify(&p);
        let Literal::Bind {
            expr: BindExpr::Coalesce(children),
            ..
        } = &p.rules[0].body[1]
        else {
            panic!("coalesce")
        };
        assert_eq!(children[0], distance);
    }
}
#[test]
fn structural_limits_visit_every_coordinate() {
    let quoted = r#"{"Term":{"TripleTerm":{"predicate":"quoted","terms":[{"Variable":"x"}]}}}"#;
    for slot in 0..4 {
        let mut operands = [FIXED; 4];
        operands[slot] = quoted;
        let p = program(expression(operands), false);
        let profile = DatalogProfile::new(p.required_capabilities(), EqualityMode::Default)
            .with_limits(ValidationLimits::standard().with_triple_term_nesting(0));
        assert!(matches!(
            p.validate_for(&profile),
            Err(ProfileCheckError::InvalidProgram(
                ProgramValidationError::TripleTermNestingExceeded { .. }
            ))
        ));
    }
}
#[test]
fn coordinate_invocations_retain_control_edges_and_unused_results_do_not_taint_heads() {
    for generator in ["Now", "Rand", "Uuid", "StrUuid", "FreshBNode"] {
        let generated = format!("\"{generator}\"");
        for slot in 0..4 {
            let mut operands = [FIXED; 4];
            operands[slot] = &generated;
            let p = program(expression(operands), false);
            assert_eq!(p.check_weak_acyclicity().unwrap().special_edges(), 2);
            verify(&p);
            let mut recursive = program(expression(operands), true);
            for mode in [EqualityMode::Default, EqualityMode::SameAs] {
                assert!(
                    recursive
                        .check_weak_acyclicity_with_equality_mode(mode)
                        .is_err()
                );
            }
            let RuleHead::Atom(head) = &mut recursive.rules[0].head else {
                panic!("head")
            };
            head.terms[0] = Term::Variable(VariableSymbol::new("x"));
            for mode in [EqualityMode::Default, EqualityMode::SameAs] {
                assert_eq!(
                    recursive
                        .check_weak_acyclicity_with_equality_mode(mode)
                        .unwrap()
                        .special_edges(),
                    0
                );
            }
            verify(&recursive);
        }
    }
}
#[test]
fn fixed_distance_has_no_implicit_clock_or_invention() {
    let p = program(expression([FIXED; 4]), true);
    assert!(
        !p.required_capabilities()
            .contains(&DatalogFeature::Binding(BindingKind::Now))
    );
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
#[test]
fn required_coordinates_unknown_fields_and_truncated_encoding_are_rejected() {
    let valid = wire([X, Y, FIXED, FIXED]);
    for field in FIELDS {
        let key = format!("\"{field}\":");
        let invalid = valid.replace(&key, "\"unknown_coordinate\":");
        assert!(serde_json::from_str::<BindExpr>(&invalid).is_err());
        let null = valid.replace(
            &format!(
                "{key}{}",
                if field == "latitude_a" {
                    X
                } else if field == "longitude_a" {
                    Y
                } else {
                    FIXED
                }
            ),
            &format!("{key}null"),
        );
        assert!(serde_json::from_str::<BindExpr>(&null).is_err());
    }
    assert!(
        serde_json::from_str::<BindExpr>(
            &valid.replace("\"latitude_a\":", "\"latitude_a\":null,\"latitude_a\":")
        )
        .is_err()
    );
    let bytes = postcard::to_allocvec(&expression([X, Y, FIXED, FIXED])).unwrap();
    for length in 0..bytes.len() {
        assert!(postcard::from_bytes::<BindExpr>(&bytes[..length]).is_err());
    }
}
#[test]
fn existing_numeric_expression_is_the_positive_control() {
    let p = program(
        BindExpr::Add(
            Box::new(serde_json::from_str(X).unwrap()),
            Box::new(serde_json::from_str(Y).unwrap()),
        ),
        false,
    );
    verify(&p);
}

#[test]
fn public_constructor_preserves_all_coordinate_roles() {
    let value = |s| BindExpr::Term(Term::Constant(ConstantSymbol::new(s)));
    let distance = GeographicDistance::new(
        value("a-lat"),
        value("a-lon"),
        value("b-lat"),
        value("b-lon"),
    );
    assert_eq!(distance.latitude_a(), &value("a-lat"));
    assert_eq!(distance.longitude_a(), &value("a-lon"));
    assert_eq!(distance.latitude_b(), &value("b-lat"));
    assert_eq!(distance.longitude_b(), &value("b-lon"));
    let expr = BindExpr::GeoDistance(distance);
    assert_eq!(expr.kind(), BindingKind::GeoDistance);
    verify(&program(expr, false));
    let valid = wire([FIXED; 4]);
    let extra = valid.replacen(
        "{\"latitude_a\":",
        "{\"unexpected\":null,\"latitude_a\":",
        1,
    );
    assert!(serde_json::from_str::<BindExpr>(&extra).is_err());
}

#[test]
fn invalid_structural_terms_are_not_hidden_in_any_coordinate() {
    let bad = r#"{"Term":{"Skolem":{"name":"mint","args":[{"Constant":"not-a-variable"}]}}}"#;
    for slot in 0..4 {
        let mut operands = [FIXED; 4];
        operands[slot] = bad;
        let mut p = program(expression([FIXED; 4]), false);
        p.rules[0].body[1] = Literal::Bind {
            var: VariableSymbol::new("out"),
            expr: expression(operands),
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
fn independently_encoded_coordinate_program_identities_are_frozen() {
    for line in include_str!("golden/geographic_programs_v4.txt").lines() {
        let (label, expected) = line.split_once(' ').unwrap();
        let name = label.strip_prefix("Geo-").unwrap();
        let mut operands = [FIXED; 4];
        let mut outer = "Direct";
        if let Some((slot, style)) = name.split_once('-') {
            operands[slot.parse::<usize>().unwrap()] = match style {
                "Undefined" => r#"{"Coalesce":[]}"#,
                "IriBase" => {
                    r#"{"IriWithBase":[{"Term":{"Variable":"x"}},{"Term":{"Variable":"y"}}]}"#
                }
                "Direct" | "Coalesce" | "Bound" => X,
                _ => panic!("unknown vector"),
            };
            outer = style;
        } else {
            match name {
                "Fixed" => {}
                "Mixed" => {
                    operands[0] = X;
                    operands[1] = Y;
                }
                "Reverse" => {
                    operands[0] = Y;
                    operands[1] = X;
                }
                "Zero" => operands = [r#"{"Term":{"Constant":"0"}}"#; 4],
                _ => panic!("unknown vector"),
            }
        }
        let mut expr = expression(operands);
        if outer == "Coalesce" {
            expr = BindExpr::Coalesce(vec![
                expr,
                BindExpr::Term(Term::Constant(ConstantSymbol::new("fallback"))),
            ]);
        } else if outer == "Bound" {
            expr = BindExpr::Boolean(Box::new(BuiltinFilter::Bound(expr)));
        }
        let mut p = program(expr, false);
        let RuleHead::Atom(head) = &mut p.rules[0].head else {
            panic!("head")
        };
        head.terms.pop();
        assert_eq!(p.digest().to_string(), expected, "{label}");
        verify(&p);
    }
}
