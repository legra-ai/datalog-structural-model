//! Explicit IRI bases remain independent scalar operands.
use datalog_structural_model::*;
use std::collections::BTreeSet;
const X: &str = r#"{"Term":{"Variable":"x"}}"#;
const Y: &str = r#"{"Term":{"Variable":"y"}}"#;
const FIXED: &str = r#"{"Term":{"Constant":"fixed"}}"#;
fn wire(value: &str, base: &str) -> String {
    format!(r#"{{"IriWithBase":[{value},{base}]}}"#)
}
fn expression(value: &str, base: &str) -> BindExpr {
    serde_json::from_str(&wire(value, base)).expect("missing explicit IRI-base operation")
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
fn explicit_base_has_exact_appended_tags_and_transport() {
    let kind: BindingKind = serde_json::from_str("\"IriWithBase\"").unwrap();
    assert_eq!(postcard::to_allocvec(&kind).unwrap(), [95]);
    assert!(BindingKind::ALL.contains(&kind));
    assert!(DatalogCapabilities::all_model_features().contains(&DatalogFeature::Binding(kind)));
    let expr = expression(X, Y);
    assert_eq!(expr.kind(), kind);
    assert_eq!(postcard::to_allocvec(&expr).unwrap()[0], 95);
    verify(&program(expr, false));
}
#[test]
fn context_based_iri_support_does_not_admit_an_explicit_base() {
    let kind: BindingKind = serde_json::from_str("\"IriWithBase\"").unwrap();
    let missing = DatalogFeature::Binding(kind);
    let p = program(expression(X, Y), false);
    let mut supported =
        DatalogCapabilities::positive().with(DatalogFeature::Binding(BindingKind::Iri));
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
            other => panic!("incorrect IRI-base admission {other:?}"),
        }
    }
}
#[test]
fn both_operand_variables_remain_subject_to_scope_and_checked_loading() {
    assert_eq!(
        expression(X, Y).variables(),
        BTreeSet::from([VariableSymbol::new("x"), VariableSymbol::new("y")])
    );
    let ghost = r#"{"Term":{"Variable":"ghost"}}"#;
    for (value, base) in [(ghost, Y), (X, ghost)] {
        let mut p = program(expression(X, Y), false);
        p.rules[0].body[1] = Literal::Bind {
            var: VariableSymbol::new("out"),
            expr: expression(value, base),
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
fn base_values_and_operand_roles_are_part_of_program_identity() {
    let value = r#"{"Term":{"Constant":"item"}}"#;
    let first = r#"{"Term":{"Constant":"https://one.example/a/"}}"#;
    let second = r#"{"Term":{"Constant":"https://two.example/b/"}}"#;
    let a = program(expression(value, first), false);
    let b = program(expression(value, second), false);
    assert_ne!(a.digest(), b.digest());
    verify(&a);
    verify(&b);
    assert_ne!(
        program(expression(X, Y), false).digest(),
        program(expression(Y, X), false).digest()
    );
}
#[test]
fn fallible_bases_remain_inside_lazy_expression_contexts() {
    let undefined = r#"{"Coalesce":[]}"#;
    let iri = expression(X, undefined);
    let p = program(
        BindExpr::Coalesce(vec![iri.clone(), serde_json::from_str(FIXED).unwrap()]),
        false,
    );
    assert_eq!(p.rules[0].body.len(), 2);
    verify(&p);
    let Literal::Bind {
        expr: BindExpr::Coalesce(children),
        ..
    } = &p.rules[0].body[1]
    else {
        panic!("coalescing binding")
    };
    assert_eq!(children[0], iri);
}
#[test]
fn structural_limits_reach_each_operand() {
    let quoted = r#"{"Term":{"TripleTerm":{"predicate":"quoted","terms":[{"Variable":"x"}]}}}"#;
    for (value, base) in [(quoted, FIXED), (FIXED, quoted)] {
        let p = program(expression(value, base), false);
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
        for (value, base) in [(generated.as_str(), FIXED), (FIXED, generated.as_str())] {
            let p = program(expression(value, base), false);
            assert_eq!(p.check_weak_acyclicity().unwrap().special_edges(), 2);
            verify(&p);
            let recursive = program(expression(value, base), true);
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
fn unused_generated_operands_do_not_taint_copied_head_values() {
    for generator in ["Now", "Rand", "Uuid", "StrUuid", "FreshBNode"] {
        let generated = format!("\"{generator}\"");
        for (value, base) in [(generated.as_str(), FIXED), (FIXED, generated.as_str())] {
            let mut p = program(expression(value, base), true);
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
}
#[test]
fn required_binary_arity_and_complete_encoding_are_checked() {
    let expr = expression(X, Y);
    for invalid in [
        "\"IriWithBase\"".to_owned(),
        r#"{"IriWithBase":[]}"#.to_owned(),
        format!(r#"{{"IriWithBase":[{X}]}}"#),
        format!(r#"{{"IriWithBase":[{X},{Y},{X}]}}"#),
        format!(r#"{{"IriWithBase":{{"value":{X},"base":{Y}}}}}"#),
    ] {
        assert!(serde_json::from_str::<BindExpr>(&invalid).is_err());
    }
    let bytes = postcard::to_allocvec(&expr).unwrap();
    for length in 0..bytes.len() {
        assert!(postcard::from_bytes::<BindExpr>(&bytes[..length]).is_err());
    }
}
#[test]
fn existing_context_based_iri_is_the_positive_control() {
    let p = program(
        BindExpr::Iri(Box::new(serde_json::from_str(X).unwrap())),
        false,
    );
    verify(&p);
}

#[test]
fn independent_explicit_base_program_identities_are_frozen() {
    for line in include_str!("golden/iri_base_programs_v4.txt").lines() {
        let (label, expected) = line.split_once(' ').unwrap();
        let style = label.strip_prefix("IriBase-").unwrap();
        let undefined = r#"{"Coalesce":[]}"#;
        let other = r#"{"Term":{"Constant":"https://other.example/"}}"#;
        let (value, base) = match style {
            "Reverse" => (Y, X),
            "ValueFixed" => (FIXED, Y),
            "BaseFixed" => (X, FIXED),
            "BothFixed" => (FIXED, FIXED),
            "OtherBase" => (X, other),
            "ValueUndefined" => (undefined, Y),
            "BaseUndefined" => (X, undefined),
            "Forward" | "Coalesce" | "Bound" => (X, Y),
            _ => panic!("unknown independent vector"),
        };
        let mut scalar = expression(value, base);
        if style == "Coalesce" {
            scalar = BindExpr::Coalesce(vec![
                scalar,
                BindExpr::Term(Term::Constant(ConstantSymbol::new("fallback"))),
            ]);
        }
        if style == "Bound" {
            scalar = BindExpr::Boolean(Box::new(BuiltinFilter::Bound(scalar)));
        }
        let mut p = program(scalar, false);
        let RuleHead::Atom(head) = &mut p.rules[0].head else {
            panic!("atomic head")
        };
        head.terms.pop();
        assert_eq!(p.digest().to_string(), expected, "{label}");
        verify(&p);
    }
}
