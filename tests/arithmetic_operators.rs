// Program digest vectors below use the declared program-digest/v4 domain.
// Operation tags are checked independently; historical v3 vectors remain in Git.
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
            "fed6e81d37e455cb4fe3e41b5578e8721d1e27c5c4244cd59e367fe83c509133",
            "ba740ea5d359cc663cc33b09f279e46d7d74b57c55c6add12d38be529542422f",
        ),
        (
            "Mod",
            51,
            "b1c99a6ccb7654856464694b353fa1ee3a5c1e081d60e9e8b576ec148307b498",
            "ef4b6c2c9fa284e2c4cb015c9e2c55f0b18e436a3cdd3f5a158e718583f376b7",
        ),
        (
            "Pos",
            52,
            "d3b6ef69111c144dd6ae29cdc5b8459c4fe33cf56b4f7c7f38698be4629facd0",
            "6c6cf00c7d121ca5b4f50efa7361edce1e592d711318dee268896590c00539b8",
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
        "843e08929035d3df6b2657ef49125395d585b3d8efaddd57afeaafee53b21927"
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
        "01e7eb83d9572173b4a6fea90aaeae7111c276964fdffc66734136f32c2dde65"
    );
    assert_eq!(
        postcard::to_allocvec(&serde_json::from_str::<BindExpr>(&expression("Neg", X, Y)).unwrap())
            .unwrap()[0],
        5
    );
}
