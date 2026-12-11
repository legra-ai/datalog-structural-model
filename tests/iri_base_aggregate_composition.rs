//! Explicit IRI bases retain typed aggregate operands and law-6 evidence.
use datalog_structural_model::*;
const X: &str = r#"{"Term":{"Variable":"x"}}"#;
const FIXED: &str = r#"{"Term":{"Constant":"fixed"}}"#;
fn computations(expr: &str) -> Vec<String> {
    // bounded: seven authored aggregate operand positions in this fixture.
    vec![
        format!(r#"{{"Fold":{{"aggregator":"SumAll","input":{expr}}}}}"#),
        format!(r#"{{"Keyed":{{"aggregator":"MinArgMaxAll","value":{expr},"key":{FIXED}}}}}"#),
        format!(r#"{{"Keyed":{{"aggregator":"MaxArgMinDistinct","value":{FIXED},"key":{expr}}}}}"#),
        format!(
            r#"{{"Percentile":{{"aggregator":"ContinuousDistinct","input":{expr},"percentile":"0.50000000000000000000000000000000000001"}}}}"#
        ),
        format!(
            r#"{{"CountTuple":{{"multiplicity":"Distinct","inputs":[{expr},{FIXED},{FIXED}]}}}}"#
        ),
        format!(r#"{{"CountTuple":{{"multiplicity":"All","inputs":[{FIXED},{expr},{FIXED}]}}}}"#),
        format!(
            r#"{{"CountTuple":{{"multiplicity":"Distinct","inputs":[{FIXED},{FIXED},{expr}]}}}}"#
        ),
    ]
}
fn body(computation: &str, mode: &str, grouping: &str) -> AggregateBody {
    serde_json::from_str(&format!(r#"{{"bindings":[{{"result_var":"out","computation":{computation},"mode":"{mode}"}}],"grouping":{grouping},"inner_body":[{{"Positive":{{"predicate":"rows","terms":[{{"Variable":"x"}},{{"Variable":"y"}}]}}}}]}}"#)).expect("aggregate contract")
}
fn program(body: AggregateBody) -> Program {
    Program::try_new(vec![Rule::new(
        Atom {
            predicate: PredicateSymbol::new("output"),
            terms: vec![Term::Variable(VariableSymbol::new("out"))],
        },
        vec![Literal::Aggregate(body)],
    )])
    .unwrap()
}
fn verify(p: &Program) {
    p.validate_for(&DatalogProfile::new(
        p.required_capabilities(),
        EqualityMode::Default,
    ))
    .unwrap();
    let json: Program = serde_json::from_str(&serde_json::to_string(p).unwrap()).unwrap();
    let binary: Program = postcard::from_bytes(&postcard::to_allocvec(p).unwrap()).unwrap();
    assert_eq!(json, *p);
    assert_eq!(binary, *p);
    assert_eq!(binary.digest(), p.digest());
    assert_eq!(binary.required_capabilities(), p.required_capabilities());
    assert_eq!(
        binary.check_weak_acyclicity().unwrap(),
        p.check_weak_acyclicity().unwrap()
    );
}
const Y: &str = r#"{"Term":{"Variable":"y"}}"#;
fn expression(value: &str, base: &str) -> String {
    format!(r#"{{"IriWithBase":[{value},{base}]}}"#)
}
#[test]
fn explicit_bases_retain_every_aggregate_position_mode_and_grouping() {
    for c in computations(&expression(X, Y)) {
        for mode in ["Stable", "Relaxed"] {
            for grouping in [
                r#"{"Global":{"empty":"Omit"}}"#,
                r#"{"Global":{"empty":"Emit"}}"#,
                r#"{"Keys":["x"]}"#,
            ] {
                verify(&program(body(&c, mode, grouping)));
            }
        }
    }
}
#[test]
fn unary_iri_admission_does_not_cover_explicit_aggregate_bases() {
    let kind: BindingKind = serde_json::from_str("\"IriWithBase\"").unwrap();
    let missing = DatalogFeature::Binding(kind);
    for c in computations(&expression(X, Y)) {
        let p = program(body(&c, "Relaxed", r#"{"Global":{"empty":"Emit"}}"#));
        let mut supported =
            DatalogCapabilities::positive().with(DatalogFeature::Binding(BindingKind::Iri));
        for f in p.required_capabilities().iter() {
            if *f != missing {
                supported = supported.with(*f);
            }
        }
        match p.validate_for(&DatalogProfile::new(supported, EqualityMode::Default)) {
            Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
                error.missing(),
                &DatalogCapabilities::positive().with(missing)
            ),
            other => panic!("incorrect admission {other:?}"),
        }
        assert!(matches!(
            p.validate_for(&DatalogProfile::new(
                p.required_capabilities(),
                EqualityMode::SameAs
            )),
            Err(ProfileCheckError::InvalidProgram(
                ProgramValidationError::AggregationUnderEqualityMode { .. }
            ))
        ));
    }
}
#[test]
fn outer_bindings_cannot_supply_either_aggregate_operand() {
    let ghost = r#"{"Term":{"Variable":"outside"}}"#;
    for (value, base) in [(ghost, Y), (X, ghost)] {
        for (good, bad) in computations(&expression(X, Y))
            .iter()
            .zip(computations(&expression(value, base)))
        {
            let mut p = program(body(good, "Stable", r#"{"Global":{"empty":"Omit"}}"#));
            let Literal::Aggregate(b) = &mut p.rules[0].body[0] else {
                panic!("aggregate")
            };
            b.bindings[0].computation = serde_json::from_str(&bad).unwrap();
            p.rules[0].body.insert(
                0,
                Literal::Positive(Atom {
                    predicate: PredicateSymbol::new("outer"),
                    terms: vec![Term::Variable(VariableSymbol::new("outside"))],
                }),
            );
            assert!(matches!(
                p.validate(),
                Err(ProgramValidationError::UnsafeAggregate { .. })
            ));
            assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
            assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
        }
    }
}
#[test]
fn limits_reach_both_operands_in_every_aggregate_position() {
    let quoted = r#"{"Term":{"TripleTerm":{"predicate":"quoted","terms":[{"Variable":"x"}]}}}"#;
    for (value, base) in [(quoted, Y), (X, quoted)] {
        for c in computations(&expression(value, base)) {
            let p = program(body(&c, "Stable", r#"{"Global":{"empty":"Omit"}}"#));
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
fn invalid_terms_keep_their_exact_final_tuple_operand_ordinal() {
    let bad = r#"{"Term":{"Skolem":{"name":"mint","args":[{"Constant":"not-a-variable"}]}}}"#;
    for (value, base, ordinal) in [(bad, FIXED, 2), (FIXED, bad, 3)] {
        let good = computations(&expression(X, Y)).pop().unwrap();
        let invalid = computations(&expression(value, base)).pop().unwrap();
        let mut p = program(body(&good, "Stable", r#"{"Global":{"empty":"Omit"}}"#));
        let Literal::Aggregate(b) = &mut p.rules[0].body[0] else {
            panic!("aggregate")
        };
        b.bindings[0].computation = serde_json::from_str(&invalid).unwrap();
        assert_eq!(
            p.validate(),
            Err(ProgramValidationError::SkolemInBodyAtom {
                rule: RuleIndex::new(0),
                literal: LiteralPath::top(LiteralIndex::new(0)),
                term: TermPath::new(TermRoot::ExpressionTerm(ExpressionTermIndex::new(ordinal)))
            })
        );
        assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
        assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
    }
}
#[test]
fn per_call_controls_reach_both_operands_in_every_aggregate_position() {
    for generator in ["Now", "Rand", "Uuid", "StrUuid", "FreshBNode"] {
        let generated = format!("\"{generator}\"");
        for (value, base) in [(generated.as_str(), FIXED), (FIXED, generated.as_str())] {
            for c in computations(&expression(value, base)) {
                let p = program(body(&c, "Relaxed", r#"{"Global":{"empty":"Emit"}}"#));
                for mode in [EqualityMode::Default, EqualityMode::SameAs] {
                    assert_eq!(
                        p.check_weak_acyclicity_with_equality_mode(mode)
                            .unwrap()
                            .special_edges(),
                        2
                    );
                }
                verify(&p);
            }
        }
    }
}
#[test]
fn undefined_bases_remain_nested_inside_lazy_aggregate_operands() {
    let failing = expression(X, r#"{"Coalesce":[]}"#);
    let fallback = format!(r#"{{"Coalesce":[{failing},{FIXED}]}}"#);
    let defined = format!(r#"{{"Boolean":{{"Bound":{failing}}}}}"#);
    for (a, b) in computations(&fallback).iter().zip(computations(&defined)) {
        let p = program(body(a, "Stable", r#"{"Global":{"empty":"Omit"}}"#));
        let q = program(body(&b, "Stable", r#"{"Global":{"empty":"Omit"}}"#));
        assert_eq!(p.rules[0].body.len(), 1);
        assert_ne!(p.digest(), q.digest());
        verify(&p);
        verify(&q);
        let Literal::Aggregate(aggregate) = &p.rules[0].body[0] else {
            panic!("aggregate")
        };
        assert_eq!(aggregate.inner_body.len(), 1);
    }
}
#[test]
fn context_based_iri_is_the_existing_positive_control() {
    for c in computations(&format!(r#"{{"Iri":{X}}}"#)) {
        verify(&program(body(
            &c,
            "Stable",
            r#"{"Global":{"empty":"Omit"}}"#,
        )));
    }
}
