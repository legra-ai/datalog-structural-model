//! Integer-family and exact-decimal term tests retain distinct predicate contracts.
use datalog_structural_model::*;
use std::collections::BTreeSet;
const NAMES: &[&str] = &["IsInteger", "IsDecimal"];
const X: &str = r#"{"Term":{"Variable":"x"}}"#;
const Y: &str = r#"{"Term":{"Variable":"y"}}"#;
const FIXED: &str = r#"{"Term":{"Constant":"fixed"}}"#;
fn expr(name: &str, operand: &str) -> BindExpr {
    serde_json::from_str(&format!(r#"{{"Boolean":{{"{name}":{operand}}}}}"#))
        .expect("missing numeric term predicate")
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
fn exact_predicate_tags_round_trip_for_term_and_scalar_operands() {
    for (i, name) in NAMES.iter().enumerate() {
        let kind: FilterKind = serde_json::from_str(&format!("\"{name}\"")).unwrap();
        assert_eq!(postcard::to_allocvec(&kind).unwrap(), [19 + i as u8]);
        assert!(FilterKind::ALL.contains(&kind));
        let filter: BuiltinFilter =
            serde_json::from_str(&format!(r#"{{"{name}":{{"Variable":"x"}}}}"#)).unwrap();
        assert_eq!(filter.kind(), kind);
        assert_eq!(postcard::to_allocvec(&filter).unwrap()[0], 19 + i as u8);
        assert_eq!(
            postcard::from_bytes::<BuiltinFilter>(&postcard::to_allocvec(&filter).unwrap())
                .unwrap(),
            filter
        );
        let mut p = program(
            BindExpr::Term(Term::Variable(VariableSymbol::new("x"))),
            false,
        );
        p.rules[0].body[1] = Literal::Filter(filter);
        p.rules[0].head = RuleHead::Atom(Atom {
            predicate: PredicateSymbol::new("output"),
            terms: vec![Term::Variable(VariableSymbol::new("x"))],
        });
        verify(&p);
        verify(&program(expr(name, X), false));
        assert!(DatalogCapabilities::all_model_features().contains(&DatalogFeature::Filter(kind)));
    }
}
#[test]
fn numeric_and_sibling_predicates_do_not_admit_the_exact_new_test() {
    for (name, sibling) in [("IsInteger", "IsDecimal"), ("IsDecimal", "IsInteger")] {
        let kind: FilterKind = serde_json::from_str(&format!("\"{name}\"")).unwrap();
        let other: FilterKind = serde_json::from_str(&format!("\"{sibling}\"")).unwrap();
        let missing = DatalogFeature::Filter(kind);
        let p = program(expr(name, X), false);
        let mut supported = DatalogCapabilities::positive()
            .with(DatalogFeature::Filter(FilterKind::IsNumeric))
            .with(DatalogFeature::Filter(other));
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
                other => panic!("incorrect admission {other:?}"),
            }
        }
    }
}
#[test]
fn operand_variables_remain_subject_to_checked_loading_safety() {
    for name in NAMES {
        let filter: BuiltinFilter =
            serde_json::from_str(&format!(r#"{{"{name}":{{"Variable":"ghost"}}}}"#)).unwrap();
        assert_eq!(
            filter.variables(),
            BTreeSet::from([VariableSymbol::new("ghost")])
        );
        let scalar = expr(name, r#"{"Term":{"Variable":"ghost"}}"#);
        assert_eq!(scalar.variables(), filter.variables());
        let mut p = program(expr(name, X), false);
        p.rules[0].body[1] = Literal::Bind {
            var: VariableSymbol::new("out"),
            expr: scalar,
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
fn fallible_operands_stay_inside_lazy_boolean_expression_contexts() {
    for name in NAMES {
        let nested = format!(
            r#"{{"Coalesce":[{{"If":{{"condition":{{"Boolean":{{"{name}":{{"Div":[{X},{Y}]}}}}}},"then_branch":{X},"else_branch":{Y}}}}},{FIXED}]}}"#
        );
        let p = program(serde_json::from_str(&nested).unwrap(), false);
        assert_eq!(p.rules[0].body.len(), 2);
        assert!(
            p.required_capabilities()
                .contains(&DatalogFeature::Binding(BindingKind::Div))
        );
        verify(&p);
    }
}
#[test]
fn quoted_terms_in_both_operand_models_remain_visible_to_limits() {
    let quoted = r#"{"TripleTerm":{"predicate":"quoted","terms":[{"Variable":"x"}]}}"#;
    for name in NAMES {
        let scalar = expr(name, &format!(r#"{{"Term":{quoted}}}"#));
        let p = program(scalar, false);
        let profile = DatalogProfile::new(p.required_capabilities(), EqualityMode::Default)
            .with_limits(ValidationLimits::standard().with_triple_term_nesting(0));
        assert!(matches!(
            p.validate_for(&profile),
            Err(ProfileCheckError::InvalidProgram(
                ProgramValidationError::TripleTermNestingExceeded { .. }
            ))
        ));
        let mut p = program(expr(name, X), false);
        p.rules[0].head = RuleHead::Falsum;
        p.rules[0].body[1] =
            Literal::Filter(serde_json::from_str(&format!(r#"{{"{name}":{quoted}}}"#)).unwrap());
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
fn nested_generators_retain_law_six_invocation_controls() {
    for name in NAMES {
        for generator in ["Now", "Rand", "Uuid", "StrUuid", "FreshBNode"] {
            let operand = format!("\"{generator}\"");
            let p = program(expr(name, &operand), false);
            assert_eq!(p.check_weak_acyclicity().unwrap().special_edges(), 2);
            verify(&p);
            let recursive = program(expr(name, &operand), true);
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
fn fixed_unary_arities_are_checked_in_both_operand_models() {
    for name in NAMES {
        let _present = expr(name, X);
        for bad in [
            format!("\"{name}\""),
            format!(r#"{{"{name}":[]}}"#),
            format!(r#"{{"{name}":[{X},{Y}]}}"#),
        ] {
            assert!(serde_json::from_str::<BuiltinFilter<BindExpr>>(&bad).is_err());
            assert!(serde_json::from_str::<BuiltinFilter>(&bad).is_err());
        }
    }
}
#[test]
fn existing_numeric_test_is_the_positive_control() {
    verify(&program(expr("IsNumeric", X), false));
    assert_eq!(postcard::to_allocvec(&FilterKind::IsNumeric).unwrap(), [13]);
}

#[test]
fn independent_term_and_scalar_predicate_identities_are_frozen() {
    for line in include_str!("golden/numeric_predicate_programs_v4.txt").lines() {
        let (label, expected) = line.split_once(' ').expect("named predicate vector");
        let (name, style) = label.split_once('-').unwrap();
        let scalar = match style {
            "Div" => expr(name, &format!(r#"{{"Div":[{X},{Y}]}}"#)),
            "Not" => {
                let BindExpr::Boolean(inner) = expr(name, X) else {
                    panic!("Boolean")
                };
                BindExpr::Boolean(Box::new(BuiltinFilter::Not(inner)))
            }
            "Coalesce" => BindExpr::Coalesce(vec![
                expr(name, X),
                BindExpr::Term(Term::Constant(ConstantSymbol::new("fallback"))),
            ]),
            "Direct" | "Body" => expr(name, X),
            _ => panic!("unknown vector {style}"),
        };
        let mut p = program(scalar, false);
        if style == "Body" {
            p.rules[0].body[1] = Literal::Filter(
                serde_json::from_str(&format!(r#"{{"{name}":{{"Variable":"x"}}}}"#)).unwrap(),
            );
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
