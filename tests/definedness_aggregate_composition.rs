//! Definedness predicates retain aggregate operand contexts and law-6 evidence.
use datalog_structural_model::*;
const NAMES: &[&str] = &["Bound"];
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
    serde_json::from_str(&format!(r#"{{"bindings":[{{"result_var":"out","computation":{computation},"mode":"{mode}"}}],"grouping":{grouping},"inner_body":[{{"Positive":{{"predicate":"rows","terms":[{{"Variable":"x"}},{{"Variable":"y"}}]}}}}]}}"#)).expect("missing definedness aggregate contract")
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
fn scalar(name: &str, operand: &str) -> String {
    format!(r#"{{"Boolean":{{"{name}":{operand}}}}}"#)
}
#[test]
fn predicates_retain_all_aggregate_contexts_modes_and_grouping() {
    for name in NAMES {
        for c in computations(&scalar(name, X)) {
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
}
#[test]
fn term_predicates_in_inner_body_filters_are_preserved() {
    for name in NAMES {
        for c in computations(X) {
            let mut b = body(&c, "Stable", r#"{"Global":{"empty":"Omit"}}"#);
            b.inner_body.push(Literal::Filter(
                serde_json::from_str(&format!(r#"{{"{name}":{{"Variable":"x"}}}}"#)).unwrap(),
            ));
            verify(&program(b));
        }
    }
}
#[test]
fn term_classification_does_not_admit_definedness_in_aggregates() {
    for name in NAMES {
        let kind: FilterKind = serde_json::from_str(&format!("\"{name}\"")).unwrap();
        let missing = DatalogFeature::Filter(kind);
        for c in computations(&scalar(name, X)) {
            let p = program(body(&c, "Relaxed", r#"{"Global":{"empty":"Emit"}}"#));
            let mut supported =
                DatalogCapabilities::positive().with(DatalogFeature::Filter(FilterKind::IsLiteral));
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
                other => panic!("wrong predicate admission {other:?}"),
            }
        }
    }
}
#[test]
fn generated_timezone_targets_retain_controls_through_nested_predicates() {
    for name in NAMES {
        for generator in ["Now", "Rand", "Uuid", "StrUuid", "FreshBNode"] {
            let operand =
                format!(r#"{{"ToTimezone":{{"value":{FIXED},"timezone":"{generator}"}}}}"#);
            for c in computations(&scalar(name, &operand)) {
                let p = program(body(&c, "Stable", r#"{"Global":{"empty":"Omit"}}"#));
                assert_eq!(p.check_weak_acyclicity().unwrap().special_edges(), 2);
                verify(&p);
            }
        }
    }
}
#[test]
fn outer_bindings_do_not_satisfy_scalar_predicate_aggregate_operands() {
    let ghost = r#"{"Term":{"Variable":"outside"}}"#;
    for name in NAMES {
        for (valid, invalid) in computations(&scalar(name, X))
            .into_iter()
            .zip(computations(&scalar(name, ghost)))
        {
            let mut p = program(body(&valid, "Stable", r#"{"Global":{"empty":"Omit"}}"#));
            let Literal::Aggregate(b) = &mut p.rules[0].body[0] else {
                panic!("aggregate")
            };
            b.bindings[0].computation = serde_json::from_str(&invalid).unwrap();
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
fn invalid_ir_is_not_hidden_by_definedness_in_the_final_tuple_operand() {
    let bad = r#"{"Term":{"Skolem":{"name":"mint","args":[{"Constant":"not-a-variable"}]}}}"#;
    for name in NAMES {
        let good = computations(&scalar(name, X)).pop().unwrap();
        let operand = format!(r#"{{"ToTimezone":{{"value":{FIXED},"timezone":{bad}}}}}"#);
        let invalid = computations(&scalar(name, &operand)).pop().unwrap();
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
                term: TermPath::new(TermRoot::ExpressionTerm(ExpressionTermIndex::new(3)))
            })
        );
        assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
        assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
    }
}
#[test]
fn existing_literal_predicate_is_the_positive_control() {
    for c in computations(&scalar("IsLiteral", X)) {
        verify(&program(body(
            &c,
            "Stable",
            r#"{"Global":{"empty":"Omit"}}"#,
        )));
    }
}

#[test]
fn undefined_and_defined_false_payloads_remain_distinct_inside_aggregates() {
    let undefined = r#"{"Coalesce":[]}"#;
    let defined = r#"{"Term":{"Constant":"false"}}"#;
    for (absent, value) in computations(&scalar("Bound", undefined))
        .into_iter()
        .zip(computations(&scalar("Bound", defined)))
    {
        for mode in ["Stable", "Relaxed"] {
            let a = program(body(&absent, mode, r#"{"Global":{"empty":"Omit"}}"#));
            let b = program(body(&value, mode, r#"{"Global":{"empty":"Omit"}}"#));
            assert_ne!(a.digest(), b.digest());
            verify(&a);
            verify(&b);
        }
    }
}
