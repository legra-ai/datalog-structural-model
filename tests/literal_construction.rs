// Program digest vectors below use the declared program-digest/v4 domain.
// Operation tags are checked independently; historical v3 vectors remain in Git.
//! Literal constructors retain both operands and compose with metadata access.
use datalog_structural_model::{
    Atom, BindExpr, BindingKind, DatalogCapabilities, DatalogFeature, DatalogProfile, EqualityMode,
    Literal, PredicateSymbol, ProfileCheckError, Program, Rule, Term, VariableSymbol,
};

fn expression(name: &str) -> String {
    r#"{"OP":[{"Term":{"Variable":"x"}},{"Term":{"Variable":"y"}}]}"#.replace("OP", name)
}
fn metadata(expression: &str) -> String {
    format!(r#"{{"Datatype":{expression}}}"#)
}
fn program(expression: &str, recursive: bool) -> Program {
    let variables = |names: &[&str]| {
        names
            .iter()
            .map(|name| Term::Variable(VariableSymbol::new(*name)))
            .collect()
    };
    Program::try_new(vec![Rule::new(
        Atom {
            predicate: PredicateSymbol::new(if recursive { "input" } else { "output" }),
            terms: if recursive {
                variables(&["out", "y"])
            } else {
                variables(&["out"])
            },
        },
        vec![
            Literal::Positive(Atom {
                predicate: PredicateSymbol::new("input"),
                terms: variables(&["x", "y"]),
            }),
            Literal::Bind {
                var: VariableSymbol::new("out"),
                expr: serde_json::from_str(expression).unwrap(),
            },
        ],
    )])
    .unwrap()
}
fn kind(name: &str) -> BindingKind {
    serde_json::from_str(&format!("\"{name}\"")).unwrap()
}

#[test]
fn constructors_and_datatype_compositions_round_trip() {
    for name in ["StrDt", "StrLang"] {
        let e = expression(name);
        for e in [
            e.clone(),
            metadata(&e),
            format!(r#"{{"Coalesce":[{e},{{"Term":{{"Variable":"x"}}}}]}}"#),
        ] {
            let p = program(&e, false);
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
fn metadata_access_does_not_admit_literal_construction() {
    for name in ["StrDt", "StrLang"] {
        let feature = DatalogFeature::Binding(kind(name));
        let caps = [
            BindingKind::Term,
            BindingKind::Datatype,
            BindingKind::Lang,
            BindingKind::Iri,
        ]
        .into_iter()
        .fold(DatalogCapabilities::positive(), |caps, kind| {
            caps.with(DatalogFeature::Binding(kind))
        });
        let p = program(&metadata(&expression(name)), false);
        match p.validate_for(&DatalogProfile::new(caps, EqualityMode::Default)) {
            Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
                error.missing(),
                &DatalogCapabilities::positive().with(feature)
            ),
            result => panic!("expected exact literal constructor rejection: {result:?}"),
        }
        p.validate_for(&DatalogProfile::new(
            p.required_capabilities(),
            EqualityMode::Default,
        ))
        .unwrap();
        assert!(DatalogCapabilities::all_model_features().contains(&feature));
    }
}

#[test]
fn constructor_second_operands_cannot_hide_unbound_variables() {
    for name in ["StrDt", "StrLang"] {
        let mut p = program(&expression(name), false);
        let Literal::Bind { expr, .. } = &p.rules[0].body[1] else {
            panic!("expected binding")
        };
        assert_eq!(
            expr.variables(),
            [VariableSymbol::new("x"), VariableSymbol::new("y")]
                .into_iter()
                .collect()
        );
        let Literal::Positive(atom) = &mut p.rules[0].body[0] else {
            panic!("expected input")
        };
        atom.terms.pop();
        assert!(p.validate().is_err());
        assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
        assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
    }
}

#[test]
fn clocks_in_either_constructor_operand_remain_visible() {
    for name in ["StrDt", "StrLang"] {
        for variable in ["x", "y"] {
            let operand = format!(r#"{{"Term":{{"Variable":"{variable}"}}}}"#);
            let e = expression(name).replace(&operand, r#"{"Str":"Now"}"#);
            let p = program(&e, true);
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
fn constructor_operation_tags_append_after_datatype_access() {
    for (name, tag) in [("StrDt", 46), ("StrLang", 47)] {
        let e: BindExpr = serde_json::from_str(&expression(name)).unwrap();
        assert_eq!(
            postcard::to_allocvec(&e).unwrap(),
            [tag, 0, 0, 1, b'x', 0, 0, 1, b'y']
        );
        assert_eq!(e.kind(), kind(name));
        assert_eq!(postcard::to_allocvec(&kind(name)).unwrap(), [tag]);
    }
}

#[test]
fn independent_constructor_and_metadata_digest_vectors_are_frozen() {
    for (name, direct, nested) in [
        (
            "StrDt",
            "8f9ca7cc783cbdcc8e39b259ff3bce1e9b844853417271c6965b92978436392e",
            "0bc8d98a289eec04ca6b2fdf5914a339cea04e83c05bfa0608822980ef7bcf2e",
        ),
        (
            "StrLang",
            "47b230a357cb92e04d9185331c93772c514cb6f447a17cf044f3bd014995816e",
            "61b2b83a7e6693e3b638e4bb776f28cf75c6210ad344895836583cdcf535aedd",
        ),
    ] {
        let e = expression(name);
        assert_eq!(program(&e, false).digest().to_string(), direct);
        assert_eq!(program(&metadata(&e), false).digest().to_string(), nested);
    }
}

#[test]
fn existing_concatenation_identity_is_preserved() {
    assert_eq!(
        program(&expression("Concat"), false).digest().to_string(),
        "9a644869335c4082f9ec2c7d13f87e6785368294f458657b2455a3ed849b5d7d"
    );
}
