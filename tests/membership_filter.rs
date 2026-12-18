//! Membership filters keep their tested value and ordered candidates explicit.
use datalog_structural_model::*;
use std::collections::BTreeSet;

const X: &str = r#"{"Variable":"x"}"#;
const Y: &str = r#"{"Variable":"y"}"#;
const GHOST: &str = r#"{"Variable":"ghost"}"#;
const A: &str = r#"{"Constant":"a"}"#;
const B: &str = r#"{"Constant":"b"}"#;

fn filter(kind: &str, value: &str, candidates: &[&str]) -> BuiltinFilter {
    let candidates = candidates.join(",");
    serde_json::from_str(&format!(
        r#"{{"{kind}":{{"value":{value},"candidates":[{candidates}]}}}}"#
    ))
    .expect("missing membership form")
}
fn var(name: &str) -> Term {
    Term::Variable(VariableSymbol::new(name))
}
fn program(literal: Literal) -> Program {
    Program::try_new(vec![Rule::new(
        Atom {
            predicate: PredicateSymbol::new("output"),
            terms: vec![var("x")],
        },
        vec![
            Literal::Positive(Atom {
                predicate: PredicateSymbol::new("input"),
                terms: vec![var("x"), var("y")],
            }),
            literal,
        ],
    )])
    .unwrap()
}
fn verify(p: &Program) {
    let json: Program = serde_json::from_str(&serde_json::to_string(p).unwrap()).unwrap();
    let binary: Program = postcard::from_bytes(&postcard::to_allocvec(p).unwrap()).unwrap();
    assert_eq!(json, *p);
    assert_eq!(binary, *p);
    assert_eq!(binary.digest(), p.digest());
    assert_eq!(binary.required_capabilities(), p.required_capabilities());
    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
        let profile = DatalogProfile::new(p.required_capabilities(), mode);
        p.validate_for(&profile).unwrap();
        assert_eq!(json.validate_for(&profile), p.validate_for(&profile));
        assert_eq!(binary.validate_for(&profile), p.validate_for(&profile));
    }
}
fn digest(f: BuiltinFilter) -> ProgramDigest {
    program(Literal::Filter(f)).digest()
}

#[test]
fn exact_appended_identities_and_checked_transport() {
    for (name, index) in [("In", 22_u8), ("NotIn", 23)] {
        let kind: FilterKind = serde_json::from_str(&format!("\"{name}\"")).unwrap();
        assert_eq!(postcard::to_allocvec(&kind).unwrap(), [index]);
        assert!(FilterKind::ALL.contains(&kind));
        let f = filter(name, X, &[A, Y]);
        assert_eq!(f.kind(), kind);
        assert_eq!(postcard::to_allocvec(&f).unwrap()[0], index);
        assert_eq!(
            f.variables(),
            BTreeSet::from([VariableSymbol::new("x"), VariableSymbol::new("y")])
        );
        let p = program(Literal::Filter(f));
        assert!(
            p.required_capabilities()
                .contains(&DatalogFeature::Filter(kind))
        );
        verify(&p);
    }
}

#[test]
fn every_other_capability_still_refuses_membership() {
    for name in ["In", "NotIn"] {
        let kind: FilterKind = serde_json::from_str(&format!("\"{name}\"")).unwrap();
        let missing = DatalogFeature::Filter(kind);
        let mut capabilities = DatalogCapabilities::positive();
        for feature in DatalogCapabilities::all_model_features().iter() {
            if *feature != missing {
                capabilities = capabilities.with(*feature);
            }
        }
        let p = program(Literal::Filter(filter(name, X, &[A])));
        for mode in [EqualityMode::Default, EqualityMode::SameAs] {
            match p.validate_for(&DatalogProfile::new(capabilities.clone(), mode)) {
                Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
                    error.missing(),
                    &DatalogCapabilities::positive().with(missing)
                ),
                other => panic!("wrong membership admission: {other:?}"),
            }
        }
    }
}

#[test]
fn polarity_roles_order_and_duplicates_are_identity() {
    let reference = digest(filter("In", X, &[A, B]));
    for other in [
        filter("NotIn", X, &[A, B]),
        filter("In", X, &[B, A]),
        filter("In", X, &[A, B, B]),
        filter("In", X, &[A]),
        filter("In", A, &[X, B]),
        filter("In", X, &[]),
    ] {
        assert_ne!(digest(other), reference);
    }
    let disjunction = BuiltinFilter::Or(
        Box::new(serde_json::from_str(&format!(r#"{{"Eq":[{X},{A}]}}"#)).unwrap()),
        Box::new(serde_json::from_str(&format!(r#"{{"Eq":[{X},{B}]}}"#)).unwrap()),
    );
    assert_ne!(digest(disjunction.clone()), reference);
    verify(&program(Literal::Filter(disjunction)));
    let negated = BuiltinFilter::Not(Box::new(filter("In", X, &[A, B])));
    assert_ne!(digest(negated), digest(filter("NotIn", X, &[A, B])));
}

#[test]
fn empty_candidate_lists_are_preserved() {
    for name in ["In", "NotIn"] {
        let f = filter(name, X, &[]);
        assert_eq!(f.variables(), BTreeSet::from([VariableSymbol::new("x")]));
        verify(&program(Literal::Filter(f)));
    }
}

#[test]
fn unbound_value_or_candidate_is_rejected_at_every_boundary() {
    for name in ["In", "NotIn"] {
        for f in [
            filter(name, GHOST, &[A]),
            filter(name, X, &[A, GHOST]),
            filter(name, A, &[GHOST]),
        ] {
            let mut p = program(Literal::Filter(filter(name, X, &[A])));
            p.rules[0].body[1] = Literal::Filter(f);
            assert!(matches!(
                p.validate(),
                Err(ProgramValidationError::UnsafeFilter { .. })
            ));
            assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
            assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
        }
    }
}

#[test]
fn malformed_or_truncated_inputs_are_rejected() {
    for json in [
        r#"{"In":{}}"#.to_owned(),
        format!(r#"{{"In":{{"value":{X}}}}}"#),
        format!(r#"{{"In":{{"candidates":[{A}]}}}}"#),
        format!(r#"{{"In":{{"value":{X},"candidates":null}}}}"#),
        format!(r#"{{"In":{{"value":{X},"candidates":{A}}}}}"#),
        format!(r#"{{"NotIn":{{"value":{X},"candidates":[],"extra":[]}}}}"#),
    ] {
        assert!(
            serde_json::from_str::<BuiltinFilter>(&json).is_err(),
            "{json}"
        );
    }
    for name in ["In", "NotIn"] {
        let bytes = postcard::to_allocvec(&filter(name, X, &[A, Y])).unwrap();
        for length in 0..bytes.len() {
            assert!(postcard::from_bytes::<BuiltinFilter>(&bytes[..length]).is_err());
        }
    }
}

#[test]
fn every_operand_obeys_structural_limits_and_body_term_rules() {
    let quoted = r#"{"TripleTerm":{"predicate":"quoted","terms":[{"Variable":"x"}]}}"#;
    let skolem = r#"{"Skolem":{"name":"mint","args":[{"Constant":"invalid"}]}}"#;
    for name in ["In", "NotIn"] {
        for (value, candidates) in [(quoted, [A, Y]), (X, [A, quoted])] {
            let p = program(Literal::Filter(filter(name, value, &candidates)));
            let profile = DatalogProfile::new(p.required_capabilities(), EqualityMode::Default)
                .with_limits(ValidationLimits::standard().with_triple_term_nesting(0));
            assert!(matches!(
                p.validate_for(&profile),
                Err(ProfileCheckError::InvalidProgram(
                    ProgramValidationError::TripleTermNestingExceeded { .. }
                ))
            ));
        }
        for (value, candidates) in [(skolem, [A, Y]), (X, [A, skolem])] {
            let mut p = program(Literal::Filter(filter(name, X, &[A])));
            p.rules[0].body[1] = Literal::Filter(filter(name, value, &candidates));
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
fn boolean_bindings_require_membership_and_every_operand_capability() {
    let operand = |json: &str| BindExpr::Term(serde_json::from_str(json).unwrap());
    let pi: BindExpr = serde_json::from_str(r#""Pi""#).unwrap();
    for (membership, kind) in [
        (
            BuiltinFilter::In {
                value: operand(X),
                candidates: vec![operand(A), pi.clone()],
            },
            "In",
        ),
        (
            BuiltinFilter::NotIn {
                value: pi.clone(),
                candidates: vec![operand(Y)],
            },
            "NotIn",
        ),
    ] {
        let p = program(Literal::Bind {
            var: VariableSymbol::new("out"),
            expr: BindExpr::Boolean(Box::new(membership)),
        });
        let required = p.required_capabilities();
        let kind: FilterKind = serde_json::from_str(&format!("\"{kind}\"")).unwrap();
        for feature in [
            DatalogFeature::Filter(kind),
            DatalogFeature::Binding(BindingKind::Boolean),
            DatalogFeature::Binding(pi.kind()),
        ] {
            assert!(required.contains(&feature), "{feature:?}");
        }
        verify(&p);
    }
}
