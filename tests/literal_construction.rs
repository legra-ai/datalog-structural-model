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
            "a5280b6ed3cd1519aeab6a5ca33c95684ece9a1e66cf47ae45e69c501d345ccb",
            "66d6d630b699db60b741a8379a5cbbaec9ffd1a68bbf3dc30089cf0a30e7ec37",
        ),
        (
            "StrLang",
            "b249c1e5c9ed223352265eade70ef41efec7335ff4526aec763b1c16ce8ead4c",
            "5a008d34bdde5eff81b94b11d38a4ca4f710bbb2be708f9e3af13bda9cdd2a53",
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
        "3cca7aed45d8f301176c8e05fc530f8f30455ee21202e84a4db54f0670b7b3dd"
    );
}
