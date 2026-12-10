//! Arithmetic operations retain exact capability and scalar-context identity.
use datalog_structural_model::{
    Atom, BindExpr, BindingKind, DatalogCapabilities, DatalogFeature, DatalogProfile, EqualityMode,
    Literal, PredicateSymbol, ProfileCheckError, Program, Rule, Term, ValidationLimits,
    VariableSymbol,
};
const X: &str = r#"{"Term":{"Variable":"x"}}"#;
const Y: &str = r#"{"Term":{"Variable":"y"}}"#;
const OPERATIONS: [&str; 3] = ["IntegerDiv", "Mod", "Pos"];
fn expression(op: &str, left: &str, right: &str) -> String {
    if matches!(op, "Pos" | "Neg") {
        format!(r#"{{"{op}":{left}}}"#)
    } else {
        format!(r#"{{"{op}":[{left},{right}]}}"#)
    }
}
fn coalesce(inner: &str) -> String {
    format!(r#"{{"Coalesce":[{inner},{{"Term":{{"Constant":"fallback"}}}}]}}"#)
}
fn program(expr: &str, recursive: bool) -> Program {
    let variable = |name: &str| Term::Variable(VariableSymbol::new(name));
    let head = Atom {
        predicate: PredicateSymbol::new(if recursive { "input" } else { "output" }),
        terms: if recursive {
            vec![variable("out"), variable("y")]
        } else {
            vec![variable("out")]
        },
    };
    Program::try_new(vec![Rule::new(
        head,
        vec![
            Literal::Positive(Atom {
                predicate: PredicateSymbol::new("input"),
                terms: vec![variable("x"), variable("y")],
            }),
            Literal::Bind {
                var: VariableSymbol::new("out"),
                expr: serde_json::from_str(expr).unwrap(),
            },
        ],
    )])
    .unwrap()
}
#[test]
fn arithmetic_and_lazy_compositions_round_trip_without_hoisting() {
    for op in OPERATIONS {
        let direct = expression(op, X, Y);
        for expr in [direct.clone(), coalesce(&direct)] {
            let p = program(&expr, false);
            assert_eq!(p.rules[0].body.len(), 2);
            let json: Program = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
            let binary: Program =
                postcard::from_bytes(&postcard::to_allocvec(&p).unwrap()).unwrap();
            assert_eq!(p, json);
            assert_eq!(p, binary);
            assert_eq!(p.digest(), binary.digest());
        }
    }
}
#[test]
fn division_and_term_identity_do_not_admit_new_arithmetic_operations() {
    let supported = DatalogCapabilities::positive()
        .with(DatalogFeature::Binding(BindingKind::Term))
        .with(DatalogFeature::Binding(BindingKind::Div))
        .with(DatalogFeature::Binding(BindingKind::Neg));
    for op in OPERATIONS {
        let kind: BindingKind = serde_json::from_str(&format!("\"{op}\"")).unwrap();
        let feature = DatalogFeature::Binding(kind);
        let p = program(&expression(op, X, Y), false);
        match p.validate_for(&DatalogProfile::new(
            supported.clone(),
            EqualityMode::Default,
        )) {
            Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
                error.missing(),
                &DatalogCapabilities::positive().with(feature)
            ),
            result => panic!("expected exact arithmetic rejection: {result:?}"),
        }
        assert!(BindingKind::ALL.contains(&kind));
        assert!(DatalogCapabilities::all_model_features().contains(&feature));
        for mode in [EqualityMode::Default, EqualityMode::SameAs] {
            p.validate_for(&DatalogProfile::new(p.required_capabilities(), mode))
                .unwrap();
        }
    }
}
#[test]
fn every_arithmetic_operand_remains_visible_to_variable_safety() {
    for op in OPERATIONS {
        let mut p = program(&expression(op, X, Y), false);
        let Literal::Bind { expr, .. } = &p.rules[0].body[1] else {
            panic!("bind")
        };
        let mut expected = [VariableSymbol::new("x")]
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>();
        if op != "Pos" {
            expected.insert(VariableSymbol::new("y"));
        }
        assert_eq!(expr.variables(), expected);
        p.rules[0].body.remove(0);
        assert!(p.validate().is_err());
        assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
        assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
    }
}
#[test]
fn arithmetic_does_not_hide_structural_terms_from_limits() {
    let quoted = r#"{"Term":{"TripleTerm":{"predicate":"quoted","terms":[{"Variable":"x"}]}}}"#;
    for op in OPERATIONS {
        for (left, right) in [(quoted, Y), (X, quoted)] {
            if op == "Pos" && left == X {
                continue;
            }
            let p = program(&expression(op, left, right), false);
            let profile = DatalogProfile::new(p.required_capabilities(), EqualityMode::Default)
                .with_limits(ValidationLimits::standard().with_triple_term_nesting(0));
            assert!(matches!(
                p.validate_for(&profile),
                Err(ProfileCheckError::InvalidProgram(_))
            ));
        }
    }
}
#[test]
fn arithmetic_does_not_hide_clocks_in_either_operand() {
    for op in OPERATIONS {
        for (left, right) in [(r#""Now""#, Y), (X, r#""Now""#)] {
            if op == "Pos" && left == X {
                continue;
            }
            let p = program(&expression(op, left, right), true);
            assert!(
                p.required_capabilities()
                    .contains(&DatalogFeature::Binding(BindingKind::Now))
            );
            for mode in [EqualityMode::Default, EqualityMode::SameAs] {
                assert!(p.check_weak_acyclicity_with_equality_mode(mode).is_err());
            }
        }
    }
}
#[test]
fn appended_arithmetic_tags_and_independent_vectors_are_frozen() {
    for (op, tag, direct, nested) in [
        (
            "IntegerDiv",
            50,
            "fe5e79da8168b90f10bee075a8b0d7b21ba9dd4abaa3eeebdd7d96171195d07a",
            "26cd9ff611d2cdda1b966e696637f00438b0f10f5bc1694082928500b7a46056",
        ),
        (
            "Mod",
            51,
            "64e39b2f6d2a05e9baa7b45c8972b26d92f232b22a2268f23eebc6f8ae25f198",
            "4e1708871b162742600604ca3037b46ef3fc738a5e312f72a23bc11b1163f749",
        ),
        (
            "Pos",
            52,
            "e4b4094410a77d1d4d0c74eba0121f2d7668075b4028f4eba5811446a54b0f66",
            "0218327b59a5a93210b86bcb2ed599b54c30c57eaef5316e549d39fff41432f0",
        ),
    ] {
        let text = expression(op, X, Y);
        let expr: BindExpr = serde_json::from_str(&text).unwrap();
        let kind: BindingKind = serde_json::from_str(&format!("\"{op}\"")).unwrap();
        assert_eq!(expr.kind(), kind);
        let mut expected = vec![tag, 0, 0, 1, b'x'];
        if op != "Pos" {
            expected.extend([0, 0, 1, b'y']);
        }
        assert_eq!(postcard::to_allocvec(&expr).unwrap(), expected);
        assert_eq!(postcard::to_allocvec(&kind).unwrap(), [tag]);
        assert_eq!(program(&text, false).digest().to_string(), direct);
        assert_eq!(
            program(&coalesce(&text), false).digest().to_string(),
            nested
        );
    }
}
#[test]
fn existing_arithmetic_control_vectors_and_tags_are_preserved() {
    assert_eq!(
        program(&expression("Div", X, Y), false)
            .digest()
            .to_string(),
        "3874da431265d987bc6e04123cda8f3a9b9d031098d46144c50116ef562be2ff"
    );
    assert_eq!(
        postcard::to_allocvec(&serde_json::from_str::<BindExpr>(&expression("Div", X, Y)).unwrap())
            .unwrap()[0],
        4
    );
    assert_eq!(
        program(&expression("Neg", X, Y), false)
            .digest()
            .to_string(),
        "0012e0d54afcda4dc2032c202a36db071c681327fbcfdf269e89969e13c3b85c"
    );
    assert_eq!(
        postcard::to_allocvec(&serde_json::from_str::<BindExpr>(&expression("Neg", X, Y)).unwrap())
            .unwrap()[0],
        5
    );
}
