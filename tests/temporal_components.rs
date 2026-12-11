//! Component arity, admission and checked loading.
use datalog_structural_model::*;
use std::collections::BTreeSet;
#[path = "support/temporal_components.rs"]
mod fixture;
use fixture::*;
#[test]
fn all_constructors_have_exact_transport_and_capability_identities() {
    for (index, (name, _, _)) in CASES.iter().enumerate() {
        let kind: BindingKind = serde_json::from_str(&format!("\"Construct{name}\"")).unwrap();
        assert_eq!(postcard::to_allocvec(&kind).unwrap(), [112 + index as u8]);
        assert!(BindingKind::ALL.contains(&kind));
        assert!(DatalogCapabilities::all_model_features().contains(&DatalogFeature::Binding(kind)));
        for present in [false, true] {
            let expr = expression(name, "", FIXED, present);
            assert_eq!(expr.kind(), kind);
            assert_eq!(
                &postcard::to_allocvec(&expr).unwrap()[..2],
                &[112, index as u8]
            );
            verify(&program(expr, false));
        }
    }
}
#[test]
fn casts_and_other_constructors_do_not_admit_a_missing_target() {
    for (name, _, _) in CASES {
        let kind: BindingKind = serde_json::from_str(&format!("\"Construct{name}\"")).unwrap();
        let missing = DatalogFeature::Binding(kind);
        let mut supported = DatalogCapabilities::positive();
        for feature in DatalogCapabilities::all_model_features().iter() {
            if *feature != missing {
                supported = supported.with(*feature);
            }
        }
        let p = program(expression(name, "", FIXED, true), false);
        for mode in [EqualityMode::Default, EqualityMode::SameAs] {
            match p.validate_for(&DatalogProfile::new(supported.clone(), mode)) {
                Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
                    error.missing(),
                    &DatalogCapabilities::positive().with(missing)
                ),
                other => panic!("incorrect constructor admission {other:?}"),
            }
        }
    }
}
#[test]
fn every_component_and_offset_retains_scope_and_checked_loading() {
    let ghost = r#"{"Term":{"Variable":"ghost"}}"#;
    for (name, _, _) in CASES {
        for field in fields(name, true) {
            assert_eq!(
                expression(name, field, X, true).variables(),
                BTreeSet::from([VariableSymbol::new("x")])
            );
            let mut p = program(expression(name, field, X, true), false);
            p.rules[0].body[1] = Literal::Bind {
                var: VariableSymbol::new("out"),
                expr: expression(name, field, ghost, true),
            };
            assert!(matches!(
                p.validate(),
                Err(ProgramValidationError::UnsafeBind { .. })
            ));
            assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
            assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
        }
    }
}
#[test]
fn each_component_role_and_optional_offset_has_distinct_structural_identity() {
    for (name, _, optional) in CASES {
        let baseline = program(expression(name, "", FIXED, true), false).digest();
        let mut identities = BTreeSet::new();
        for field in fields(name, true) {
            let p = program(expression(name, field, X, true), false);
            verify(&p);
            assert_ne!(p.digest(), baseline);
            assert!(identities.insert(p.digest().to_string()));
        }
        if *optional {
            assert_ne!(
                baseline,
                program(expression(name, "", FIXED, false), false).digest()
            );
        }
    }
}
#[test]
fn all_required_components_and_stamp_offset_are_nonnullable() {
    for (name, csv, _) in CASES {
        let valid = wire(name, "", FIXED, true);
        for field in csv.split(',') {
            let key = format!("\"{field}\":{FIXED}");
            let omitted = if valid.contains(&(key.clone() + ",")) {
                valid.replace(&(key.clone() + ","), "")
            } else {
                valid.replace(&(",".to_owned() + &key), "")
            };
            assert!(
                serde_json::from_str::<BindExpr>(&omitted).is_err(),
                "missing {name}.{field}"
            );
            assert!(serde_json::from_str::<BindExpr>(&wire(name, field, "null", true)).is_err());
        }
        let unknown = valid.replace(
            &format!("\"{name}\":{{"),
            &format!("\"{name}\":{{\"unknown\":null,"),
        );
        assert!(serde_json::from_str::<BindExpr>(&unknown).is_err());
        let bytes = postcard::to_allocvec(&expression(name, "", FIXED, true)).unwrap();
        for n in 0..bytes.len() {
            assert!(postcard::from_bytes::<BindExpr>(&bytes[..n]).is_err());
        }
    }
}
#[test]
fn optional_offset_omission_and_explicit_undefined_are_different() {
    for (name, _, optional) in CASES {
        if !optional {
            continue;
        }
        let omitted = expression(name, "", FIXED, false);
        let null = expression(name, "offset", "null", true);
        assert_eq!(omitted, null);
        let undefined = expression(name, "offset", r#"{"Coalesce":[]}"#, true);
        assert_ne!(omitted, undefined);
        verify(&program(
            BindExpr::Coalesce(vec![undefined, serde_json::from_str(X).unwrap()]),
            false,
        ));
    }
}
#[test]
fn structural_limits_and_invalid_terms_reach_every_component() {
    let quoted = r#"{"Term":{"TripleTerm":{"predicate":"quoted","terms":[{"Variable":"x"}]}}}"#;
    let bad = r#"{"Term":{"Skolem":{"name":"mint","args":[{"Constant":"invalid"}]}}}"#;
    for (name, _, _) in CASES {
        for field in fields(name, true) {
            let p = program(expression(name, field, quoted, true), false);
            let profile = DatalogProfile::new(p.required_capabilities(), EqualityMode::Default)
                .with_limits(ValidationLimits::standard().with_triple_term_nesting(0));
            assert!(matches!(
                p.validate_for(&profile),
                Err(ProfileCheckError::InvalidProgram(
                    ProgramValidationError::TripleTermNestingExceeded { .. }
                ))
            ));
            let mut p = program(expression(name, "", FIXED, true), false);
            p.rules[0].body[1] = Literal::Bind {
                var: VariableSymbol::new("out"),
                expr: expression(name, field, bad, true),
            };
            assert!(matches!(
                p.validate(),
                Err(ProgramValidationError::SkolemInBodyAtom { .. })
            ));
            assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
            assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
        }
    }
}
#[test]
fn fixed_components_do_not_introduce_implicit_clock_or_invention() {
    for (name, _, _) in CASES {
        let p = program(expression(name, "", FIXED, true), true);
        verify(&p);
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
    }
}
#[test]
fn per_call_generators_in_every_component_retain_termination_controls() {
    for (name, _, _) in CASES {
        for field in fields(name, true) {
            for generator in ["Now", "Rand", "Uuid", "StrUuid", "FreshBNode"] {
                let generated = format!("\"{generator}\"");
                let p = program(expression(name, field, &generated, true), false);
                verify(&p);
                assert_eq!(p.check_weak_acyclicity().unwrap().special_edges(), 2);
                let mut recursive = program(expression(name, field, &generated, true), true);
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
            }
        }
    }
}
#[test]
fn unary_temporal_cast_is_the_existing_positive_control() {
    verify(&program(
        BindExpr::CastDateTime(Box::new(serde_json::from_str(X).unwrap())),
        false,
    ));
}
