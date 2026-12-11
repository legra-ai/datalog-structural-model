//! Mathematical expressions retain exact arity, requirements and nested context.
use datalog_structural_model::*;
use std::collections::BTreeSet;

const UNARY: &[&str] = &[
    "Sqrt", "Cbrt", "Log", "Log10", "Log2", "Exp", "Exp10", "Exp2", "Sin", "Cos", "Asin", "Acos",
    "Tan", "Atan", "Sinh", "Cosh", "Tanh", "Asinh", "Acosh", "Atanh", "Erf", "Erfc", "Gamma",
    "Lgamma",
];
const BINARY: &[&str] = &["Pow", "Hypot", "Atan2"];
const VARIADIC: &[&str] = &["MinFn", "MaxFn"];
const X: &str = r#"{"Term":{"Variable":"x"}}"#;
const Y: &str = r#"{"Term":{"Variable":"y"}}"#;

fn names() -> impl Iterator<Item = &'static str> {
    UNARY
        .iter()
        .chain(BINARY)
        .copied()
        .chain(["Pi"])
        .chain(VARIADIC.iter().copied())
}
fn wire(name: &str, left: &str, right: &str) -> String {
    if name == "Pi" {
        return r#""Pi""#.to_owned();
    }
    if UNARY.contains(&name) {
        return format!(r#"{{"{name}":{left}}}"#);
    }
    format!(r#"{{"{name}":[{left},{right}]}}"#)
}
fn program(expr: BindExpr, recursive: bool) -> Program {
    let variable = |s| Term::Variable(VariableSymbol::new(s));
    Program::try_new(vec![Rule::new(
        Atom {
            predicate: PredicateSymbol::new(if recursive { "input" } else { "output" }),
            terms: vec![variable("out"), variable("y")],
        },
        vec![
            Literal::Positive(Atom {
                predicate: PredicateSymbol::new("input"),
                terms: vec![variable("x"), variable("y")],
            }),
            Literal::Bind {
                var: VariableSymbol::new("out"),
                expr,
            },
        ],
    )])
    .unwrap()
}
fn expression(name: &str) -> BindExpr {
    serde_json::from_str(&wire(name, X, Y)).expect("missing mathematical operation")
}

#[test]
fn all_thirty_operations_keep_exact_tags_and_transport_identity() {
    assert_eq!(names().count(), 30);
    for (i, name) in names().enumerate() {
        let expr = expression(name);
        let kind: BindingKind = serde_json::from_str(&format!("\"{name}\"")).unwrap();
        assert_eq!(expr.kind(), kind);
        assert_eq!(postcard::to_allocvec(&expr).unwrap()[0], 57 + i as u8);
        assert_eq!(postcard::to_allocvec(&kind).unwrap(), [57 + i as u8]);
        assert!(BindingKind::ALL.contains(&kind));
        assert_eq!(
            serde_json::from_str::<BindExpr>(&serde_json::to_string(&expr).unwrap()).unwrap(),
            expr
        );
        assert_eq!(
            postcard::from_bytes::<BindExpr>(&postcard::to_allocvec(&expr).unwrap()).unwrap(),
            expr
        );
        assert!(DatalogCapabilities::all_model_features().contains(&DatalogFeature::Binding(kind)));
    }
}

#[test]
fn fixed_arities_are_checked_during_decoding() {
    for name in UNARY.iter().chain(BINARY) {
        for bad in [
            format!("\"{name}\""),
            format!(r#"{{"{name}":[]}}"#),
            format!(r#"{{"{name}":[{X},{Y},{X}]}}"#),
        ] {
            assert!(serde_json::from_str::<BindExpr>(&bad).is_err());
        }
        if UNARY.contains(name) {
            assert!(
                serde_json::from_str::<BindExpr>(&wire("Pow", X, Y).replace("Pow", name)).is_err()
            );
        } else {
            assert!(serde_json::from_str::<BindExpr>(&format!(r#"{{"{name}":{X}}}"#)).is_err());
        }
    }
    assert!(serde_json::from_str::<BindExpr>(&format!(r#"{{"Pi":{X}}}"#)).is_err());
    for name in VARIADIC {
        // Empty extrema remain an authored expression; the evaluator owns undefined results.
        let expr: BindExpr = serde_json::from_str(&format!(r#"{{"{name}":[]}}"#)).unwrap();
        assert!(expr.variables().is_empty());
    }
}

#[test]
fn exact_capabilities_are_required_inside_lazy_boolean_contexts() {
    for name in names() {
        let scalar = wire(name, X, Y);
        let nested = format!(
            r#"{{"If":{{"condition":{{"Boolean":{{"Eq":[{X},{Y}]}}}},"then_branch":{{"Coalesce":[{scalar},{X}]}},"else_branch":{{"Boolean":{{"SameTerm":[{scalar},{X}]}}}}}}}}"#
        );
        let p = program(serde_json::from_str(&nested).unwrap(), false);
        let kind: BindingKind = serde_json::from_str(&format!("\"{name}\"")).unwrap();
        let missing = DatalogFeature::Binding(kind);
        let mut supported = DatalogCapabilities::positive();
        for feature in p.required_capabilities().iter() {
            if *feature != missing {
                supported = supported.with(*feature);
            }
        }
        for mode in [EqualityMode::Default, EqualityMode::SameAs] {
            match p.validate_for(&DatalogProfile::new(supported.clone(), mode)) {
                Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
                    error.missing(),
                    &DatalogCapabilities::positive().with(missing)
                ),
                other => panic!("expected exact missing requirement: {other:?}"),
            }
            p.validate_for(&DatalogProfile::new(p.required_capabilities(), mode))
                .unwrap();
        }
        let decoded: Program = postcard::from_bytes(&postcard::to_allocvec(&p).unwrap()).unwrap();
        assert_eq!(p, decoded);
        assert_eq!(p.digest(), decoded.digest());
    }
}

#[test]
fn every_operand_participates_in_scope_and_program_identity() {
    let mut digests = BTreeSet::new();
    for name in names() {
        let expr = expression(name);
        let expected = if name == "Pi" {
            BTreeSet::new()
        } else if UNARY.contains(&name) {
            BTreeSet::from([VariableSymbol::new("x")])
        } else {
            BTreeSet::from([VariableSymbol::new("x"), VariableSymbol::new("y")])
        };
        assert_eq!(expr.variables(), expected);
        let p = program(expr, false);
        assert!(digests.insert(p.digest()));
        if name != "Pi" {
            let changed = program(serde_json::from_str(&wire(name, Y, X)).unwrap(), false);
            assert_ne!(p.digest(), changed.digest());
            let mut unsafe_program = p.clone();
            let Literal::Positive(input) = &mut unsafe_program.rules[0].body[0] else {
                panic!("input")
            };
            input.terms = vec![Term::Constant(ConstantSymbol::new("fixed"))];
            unsafe_program.rules[0].head = RuleHead::Atom(Atom {
                predicate: PredicateSymbol::new("output"),
                terms: vec![Term::Constant(ConstantSymbol::new("fixed"))],
            });
            assert!(matches!(
                unsafe_program.validate(),
                Err(ProgramValidationError::UnsafeBind { .. })
            ));
            assert!(
                serde_json::from_str::<Program>(&serde_json::to_string(&unsafe_program).unwrap())
                    .is_err()
            );
            assert!(
                postcard::from_bytes::<Program>(&postcard::to_allocvec(&unsafe_program).unwrap())
                    .is_err()
            );
        }
    }
}

#[test]
fn recursive_numeric_invention_is_not_certified() {
    for name in names().filter(|name| *name != "Pi") {
        let p = program(expression(name), true);
        assert!(p.check_weak_acyclicity().is_err(), "{name}");
    }
}

#[test]
fn nested_volatile_calls_remain_visible_to_termination_analysis() {
    let fixed = r#"{"Term":{"Constant":"fixed"}}"#;
    for name in names().filter(|name| *name != "Pi") {
        for (left, right) in [("\"Rand\"", fixed), (fixed, "\"Rand\"")] {
            if UNARY.contains(&name) && left == fixed {
                continue;
            }
            let p = program(
                serde_json::from_str(&wire(name, left, right)).unwrap(),
                true,
            );
            assert!(
                p.required_capabilities()
                    .contains(&DatalogFeature::Binding(BindingKind::Rand))
            );
            for mode in [EqualityMode::Default, EqualityMode::SameAs] {
                assert!(
                    p.check_weak_acyclicity_with_equality_mode(mode).is_err(),
                    "{name}"
                );
            }
        }
        let p = program(
            serde_json::from_str(&wire(name, "\"Pi\"", fixed)).unwrap(),
            true,
        );
        p.check_weak_acyclicity()
            .expect("fixed mathematical operands are not volatile");
    }
}

#[test]
fn quoted_operands_are_visible_to_structural_limits() {
    let quoted = r#"{"Term":{"TripleTerm":{"predicate":"quoted","terms":[{"Variable":"x"}]}}}"#;
    for name in names().filter(|name| *name != "Pi") {
        for (left, right) in [(quoted, Y), (X, quoted)] {
            if UNARY.contains(&name) && left == X {
                continue;
            }
            let p = program(
                serde_json::from_str(&wire(name, left, right)).unwrap(),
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
        }
    }
}

#[test]
fn existing_arithmetic_is_the_positive_control() {
    let expr = BindExpr::Abs(Box::new(BindExpr::Term(Term::Variable(
        VariableSymbol::new("x"),
    ))));
    assert_eq!(expr.variables(), BTreeSet::from([VariableSymbol::new("x")]));
    let p = program(expr, false);
    p.validate_for(&DatalogProfile::new(
        p.required_capabilities(),
        EqualityMode::Default,
    ))
    .unwrap();
}

#[test]
fn pi_is_not_a_volatile_generator() {
    let p = program(expression("Pi"), true);
    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
        p.check_weak_acyclicity_with_equality_mode(mode).unwrap();
        p.validate_for(&DatalogProfile::new(p.required_capabilities(), mode))
            .unwrap();
    }
}

#[test]
fn independently_encoded_program_vectors_are_frozen() {
    for line in include_str!("golden/mathematical_programs_v4.txt").lines() {
        let (name, expected) = line.split_once(' ').expect("named digest vector");
        let mut p = program(expression(name), false);
        let RuleHead::Atom(head) = &mut p.rules[0].head else {
            panic!("atomic head")
        };
        head.terms.pop();
        assert_eq!(p.digest().to_string(), expected, "{name}");
    }
}
