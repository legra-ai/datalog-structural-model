//! Optional timezone targets remain explicit inside scalar expression contexts.
use datalog_structural_model::*;
use std::collections::BTreeSet;
const X: &str = r#"{"Term":{"Variable":"x"}}"#;
const Y: &str = r#"{"Term":{"Variable":"y"}}"#;
const FIXED: &str = r#"{"Term":{"Constant":"fixed"}}"#;
fn wire(value: &str, timezone: Option<&str>) -> String {
    format!(
        r#"{{"ToTimezone":{{"value":{value},"timezone":{}}}}}"#,
        timezone.unwrap_or("null")
    )
}
fn expression(value: &str, timezone: Option<&str>) -> BindExpr {
    serde_json::from_str(&wire(value, timezone)).expect("missing explicit timezone adjustment")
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
fn optional_target_round_trips_with_exact_operation_identity() {
    let kind: BindingKind = serde_json::from_str("\"ToTimezone\"").unwrap();
    assert_eq!(postcard::to_allocvec(&kind).unwrap(), [94]);
    assert!(BindingKind::ALL.contains(&kind));
    assert!(DatalogCapabilities::all_model_features().contains(&DatalogFeature::Binding(kind)));
    for target in [None, Some(Y), Some(FIXED)] {
        let expr = expression(X, target);
        assert_eq!(expr.kind(), kind);
        assert_eq!(postcard::to_allocvec(&expr).unwrap()[0], 94);
        verify(&program(expr, false));
    }
}
#[test]
fn missing_optional_target_normalizes_to_explicit_removal() {
    let omitted: BindExpr =
        serde_json::from_str(&format!(r#"{{"ToTimezone":{{"value":{X}}}}}"#)).unwrap();
    let explicit = expression(X, None);
    assert_eq!(omitted, explicit);
    assert_eq!(serde_json::to_string(&omitted).unwrap(), wire(X, None));
    assert_eq!(
        program(omitted, false).digest(),
        program(explicit, false).digest()
    );
}
#[test]
fn evaluated_undefined_target_is_not_rewritten_as_removal() {
    let failing = r#"{"Coalesce":[]}"#;
    let absent = program(expression(X, None), false);
    let provided = program(expression(X, Some(failing)), false);
    assert_ne!(absent.digest(), provided.digest());
    assert_ne!(
        absent.required_capabilities(),
        provided.required_capabilities()
    );
    verify(&provided);
    let Literal::Bind { expr, .. } = &provided.rules[0].body[1] else {
        panic!("binding")
    };
    assert_eq!(serde_json::to_string(expr).unwrap(), wire(X, Some(failing)));
}
#[test]
fn both_operands_participate_in_variable_scope_and_checked_loading() {
    for (value, target, name) in [(X, Some(FIXED), "x"), (FIXED, Some(Y), "y")] {
        let expr = expression(value, target);
        assert_eq!(
            expr.variables(),
            BTreeSet::from([VariableSymbol::new(name)])
        );
        let mut p = program(expr, false);
        p.rules[0].head = RuleHead::Falsum;
        let Literal::Positive(atom) = &mut p.rules[0].body[0] else {
            panic!("input")
        };
        atom.terms.clear();
        assert!(matches!(
            p.validate(),
            Err(ProgramValidationError::UnsafeBind { .. })
        ));
        assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
        assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
    }
}
#[test]
fn exact_capability_is_required_inside_lazy_boolean_contexts() {
    let adjustment = wire(X, Some(Y));
    let nested = format!(
        r#"{{"If":{{"condition":{{"Boolean":{{"Eq":[{X},{Y}]}}}},"then_branch":{{"Coalesce":[{adjustment},{X}]}},"else_branch":{{"Boolean":{{"SameTerm":[{adjustment},{X}]}}}}}}}}"#
    );
    let p = program(serde_json::from_str(&nested).unwrap(), false);
    let kind: BindingKind = serde_json::from_str("\"ToTimezone\"").unwrap();
    let missing = DatalogFeature::Binding(kind);
    let mut supported =
        DatalogCapabilities::positive().with(DatalogFeature::Binding(BindingKind::Timezone));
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
            other => panic!("incorrect capability admission {other:?}"),
        }
    }
    verify(&p);
}
#[test]
fn both_operands_are_visited_for_structural_limits() {
    let quoted = r#"{"Term":{"TripleTerm":{"predicate":"quoted","terms":[{"Variable":"x"}]}}}"#;
    for (value, target) in [(quoted, Some(FIXED)), (FIXED, Some(quoted))] {
        let p = program(expression(value, target), false);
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
fn either_operand_retains_per_call_invocation_controls() {
    for generator in ["Now", "Rand", "Uuid", "StrUuid", "FreshBNode"] {
        let generated = format!("\"{generator}\"");
        for (value, target) in [
            (generated.as_str(), Some(FIXED)),
            (FIXED, Some(generated.as_str())),
        ] {
            let p = program(expression(value, target), false);
            assert_eq!(p.check_weak_acyclicity().unwrap().special_edges(), 2);
            verify(&p);
            let recursive = program(expression(value, target), true);
            for mode in [EqualityMode::Default, EqualityMode::SameAs] {
                assert!(
                    recursive
                        .check_weak_acyclicity_with_equality_mode(mode)
                        .is_err()
                );
            }
        }
    }
}
#[test]
fn timezone_removal_and_fixed_targets_do_not_read_a_clock() {
    for target in [None, Some(FIXED)] {
        let p = program(expression(FIXED, target), true);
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
fn both_operands_retain_authored_order_and_lazy_enclosing_context() {
    let forward = expression(X, Some(Y));
    let reverse = expression(Y, Some(X));
    assert_ne!(
        program(forward.clone(), false).digest(),
        program(reverse, false).digest()
    );
    let p = program(
        BindExpr::Coalesce(vec![
            forward,
            BindExpr::Term(Term::Constant(ConstantSymbol::new("fallback"))),
        ]),
        false,
    );
    assert_eq!(p.rules[0].body.len(), 2);
    verify(&p);
}
#[test]
fn existing_timezone_extraction_is_the_positive_control() {
    let p = program(
        BindExpr::Timezone(Box::new(BindExpr::Term(Term::Variable(
            VariableSymbol::new("x"),
        )))),
        false,
    );
    verify(&p);
}

#[test]
fn malformed_descriptors_and_truncated_binary_inputs_are_rejected() {
    for invalid in [
        "\"ToTimezone\"".to_owned(),
        r#"{"ToTimezone":{}}"#.to_owned(),
        format!(r#"{{"ToTimezone":{{"timezone":{Y}}}}}"#),
        r#"{"ToTimezone":{"value":null}}"#.to_owned(),
        format!(r#"{{"ToTimezone":[{X},{Y},{FIXED}]}}"#),
        format!(r#"{{"ToTimezone":{{"value":{X},"timezone":true}}}}"#),
        format!(r#"{{"ToTimezone":{{"value":{X},"timezone":{Y},"fallback":{FIXED}}}}}"#),
    ] {
        assert!(
            serde_json::from_str::<BindExpr>(&invalid).is_err(),
            "{invalid}"
        );
    }
    let expr = expression(X, Some(Y));
    let bytes = postcard::to_allocvec(&expr).unwrap();
    for length in 0..bytes.len() {
        assert!(postcard::from_bytes::<BindExpr>(&bytes[..length]).is_err());
    }
    let value: BindExpr = serde_json::from_str(X).unwrap();
    let mut invalid = bytes;
    invalid[1 + postcard::to_allocvec(&value).unwrap().len()] = 2;
    assert!(postcard::from_bytes::<BindExpr>(&invalid).is_err());
}
#[test]
fn typed_construction_preserves_borrowed_operands_and_removal() {
    let value: BindExpr = serde_json::from_str(X).unwrap();
    let target: BindExpr = serde_json::from_str(Y).unwrap();
    for timezone in [None, Some(target.clone())] {
        let adjustment = TimezoneAdjustment::new(value.clone(), timezone.clone());
        assert_eq!(adjustment.value(), &value);
        assert_eq!(adjustment.timezone(), timezone.as_ref());
        let expr = BindExpr::ToTimezone(adjustment);
        assert_eq!(expr, expression(X, timezone.as_ref().map(|_| Y)));
    }
}
#[test]
fn unused_adjustment_generators_do_not_taint_copied_head_values() {
    for generator in ["Now", "Rand", "Uuid", "StrUuid", "FreshBNode"] {
        let generated = format!("\"{generator}\"");
        for (value, target) in [
            (generated.as_str(), Some(FIXED)),
            (FIXED, Some(generated.as_str())),
        ] {
            let mut p = program(expression(value, target), true);
            let RuleHead::Atom(head) = &mut p.rules[0].head else {
                panic!("atomic head")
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
}

#[test]
fn independent_optional_target_and_nested_digest_vectors_are_frozen() {
    for line in include_str!("golden/timezone_programs_v4.txt").lines() {
        let (label, expected) = line.split_once(' ').expect("named digest vector");
        let (nested, name) = match label.strip_prefix("Coalesce-") {
            Some(name) => (true, name),
            None => (false, label),
        };
        let undefined = r#"{"Coalesce":[]}"#;
        let (value, target) = match name {
            "remove" => (X, None),
            "adjust" => (X, Some(Y)),
            "reverse" => (Y, Some(X)),
            "attach" => (FIXED, Some(Y)),
            "undefined-target" => (X, Some(undefined)),
            "undefined-value" => (undefined, Some(Y)),
            "fixed-removal" => (FIXED, None),
            _ => panic!("unknown vector {name}"),
        };
        let mut expr = expression(value, target);
        if nested {
            expr = BindExpr::Coalesce(vec![
                expr,
                BindExpr::Term(Term::Constant(ConstantSymbol::new("fallback"))),
            ]);
        }
        let mut p = program(expr, false);
        let RuleHead::Atom(head) = &mut p.rules[0].head else {
            panic!("atomic head")
        };
        head.terms.pop();
        assert_eq!(p.digest().to_string(), expected, "{label}");
    }
}
