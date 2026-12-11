//! General term strings and URI escaping remain distinct unary operations.
use datalog_structural_model::*;
use std::collections::BTreeSet;
const NAMES: &[&str] = &["TermString", "IriToUri", "EscapeHtmlUri"];
const X: &str = r#"{"Term":{"Variable":"x"}}"#;
const FIXED: &str = r#"{"Term":{"Constant":"fixed"}}"#;
fn expression(name: &str, operand: &str) -> BindExpr {
    serde_json::from_str(&format!(r#"{{"{name}":{operand}}}"#))
        .expect("missing term string conversion")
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
fn unary_conversions_have_exact_appended_tags_and_transport() {
    for (index, name) in NAMES.iter().enumerate() {
        let kind: BindingKind = serde_json::from_str(&format!("\"{name}\"")).unwrap();
        let tag = 96 + u8::try_from(index).unwrap();
        assert_eq!(postcard::to_allocvec(&kind).unwrap(), [tag]);
        assert!(BindingKind::ALL.contains(&kind));
        assert!(DatalogCapabilities::all_model_features().contains(&DatalogFeature::Binding(kind)));
        let expr = expression(name, X);
        assert_eq!(expr.kind(), kind);
        assert_eq!(postcard::to_allocvec(&expr).unwrap()[0], tag);
        verify(&program(expr, false));
    }
}
#[test]
fn lexical_cast_and_component_encoding_do_not_admit_other_conversions() {
    for name in NAMES {
        let kind: BindingKind = serde_json::from_str(&format!("\"{name}\"")).unwrap();
        let missing = DatalogFeature::Binding(kind);
        let p = program(expression(name, X), false);
        let mut supported = DatalogCapabilities::positive()
            .with(DatalogFeature::Binding(BindingKind::Str))
            .with(DatalogFeature::Binding(BindingKind::CastString))
            .with(DatalogFeature::Binding(BindingKind::EncodeForUri));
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
                other => panic!("incorrect conversion admission {other:?}"),
            }
        }
    }
}
#[test]
fn operation_identity_does_not_collapse_to_existing_string_operations() {
    let mut digests = BTreeSet::new();
    for name in [
        "Str",
        "CastString",
        "EncodeForUri",
        "TermString",
        "IriToUri",
        "EscapeHtmlUri",
    ] {
        let p = program(expression(name, X), false);
        assert!(digests.insert(p.digest().to_string()));
        verify(&p);
    }
}
#[test]
fn undefined_operand_contexts_remain_inside_lazy_expressions() {
    for name in NAMES {
        let conversion = expression(name, r#"{"Coalesce":[]}"#);
        let scalar = BindExpr::Coalesce(vec![
            conversion.clone(),
            serde_json::from_str(FIXED).unwrap(),
        ]);
        let p = program(scalar, false);
        assert_eq!(p.rules[0].body.len(), 2);
        verify(&p);
        let Literal::Bind {
            expr: BindExpr::Coalesce(operands),
            ..
        } = &p.rules[0].body[1]
        else {
            panic!("coalescing bind")
        };
        assert_eq!(operands[0], conversion);
    }
}
#[test]
fn operand_variables_retain_static_scope_and_checked_loading() {
    let ghost = r#"{"Term":{"Variable":"ghost"}}"#;
    for name in NAMES {
        assert_eq!(
            expression(name, X).variables(),
            BTreeSet::from([VariableSymbol::new("x")])
        );
        let mut p = program(expression(name, X), false);
        p.rules[0].body[1] = Literal::Bind {
            var: VariableSymbol::new("out"),
            expr: expression(name, ghost),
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
fn structural_limits_reach_nested_conversion_operands() {
    let quoted = r#"{"Term":{"TripleTerm":{"predicate":"quoted","terms":[{"Variable":"x"}]}}}"#;
    for name in NAMES {
        let p = program(expression(name, quoted), false);
        for mode in [EqualityMode::Default, EqualityMode::SameAs] {
            let profile = DatalogProfile::new(p.required_capabilities(), mode)
                .with_limits(ValidationLimits::standard().with_triple_term_nesting(0));
            assert!(matches!(
                p.validate_for(&profile),
                Err(ProfileCheckError::InvalidProgram(
                    ProgramValidationError::TripleTermNestingExceeded { .. }
                ))
            ));
        }
    }
}
#[test]
fn per_call_sources_keep_controls_under_each_conversion() {
    for name in NAMES {
        for generator in ["Now", "Rand", "Uuid", "StrUuid", "FreshBNode"] {
            let operand = format!("\"{generator}\"");
            let p = program(expression(name, &operand), false);
            verify(&p);
            for mode in [EqualityMode::Default, EqualityMode::SameAs] {
                assert_eq!(
                    p.check_weak_acyclicity_with_equality_mode(mode)
                        .unwrap()
                        .special_edges(),
                    2
                );
                assert!(
                    program(expression(name, &operand), true)
                        .check_weak_acyclicity_with_equality_mode(mode)
                        .is_err()
                );
            }
            let mut unused = program(expression(name, &operand), true);
            let RuleHead::Atom(head) = &mut unused.rules[0].head else {
                panic!("head")
            };
            head.terms[0] = Term::Variable(VariableSymbol::new("x"));
            for mode in [EqualityMode::Default, EqualityMode::SameAs] {
                assert_eq!(
                    unused
                        .check_weak_acyclicity_with_equality_mode(mode)
                        .unwrap()
                        .special_edges(),
                    0
                );
            }
            verify(&unused);
        }
    }
}
#[test]
fn invalid_ir_is_not_hidden_by_term_stringification() {
    let bad = r#"{"Term":{"Skolem":{"name":"mint","args":[{"Constant":"not-a-variable"}]}}}"#;
    for name in NAMES {
        let mut p = program(expression(name, X), false);
        p.rules[0].body[1] = Literal::Bind {
            var: VariableSymbol::new("out"),
            expr: expression(name, bad),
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
fn required_unary_arity_and_complete_encoding_are_checked() {
    for name in NAMES {
        let expr = expression(name, X);
        for invalid in [
            format!("\"{name}\""),
            format!(r#"{{"{name}":[]}}"#),
            format!(r#"{{"{name}":[{X},{X}]}}"#),
        ] {
            assert!(serde_json::from_str::<BindExpr>(&invalid).is_err());
        }
        let bytes = postcard::to_allocvec(&expr).unwrap();
        for length in 0..bytes.len() {
            assert!(postcard::from_bytes::<BindExpr>(&bytes[..length]).is_err());
        }
    }
}
#[test]
fn lexical_string_and_component_encoding_are_existing_positive_controls() {
    for name in ["Str", "EncodeForUri"] {
        verify(&program(expression(name, X), false));
    }
}

#[test]
fn independent_term_string_program_identities_are_frozen() {
    for line in include_str!("golden/term_string_programs_v4.txt").lines() {
        let (label, expected) = line.split_once(' ').unwrap();
        let (name, style) = label.split_once('-').unwrap();
        assert!(NAMES.contains(&name));
        let operand = match style {
            "Direct" | "Coalesce" => X.to_owned(),
            "Undefined" => r#"{"Coalesce":[]}"#.to_owned(),
            "IriBase" => format!(r#"{{"IriWithBase":[{X},{{"Term":{{"Variable":"y"}}}}]}}"#),
            _ => panic!("unknown independent vector"),
        };
        let mut scalar = expression(name, &operand);
        if style == "Coalesce" {
            scalar = BindExpr::Coalesce(vec![
                scalar,
                BindExpr::Term(Term::Constant(ConstantSymbol::new("fallback"))),
            ]);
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
