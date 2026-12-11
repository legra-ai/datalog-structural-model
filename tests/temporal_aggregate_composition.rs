//! Temporal selectors retain aggregate operand contexts and law-6 evidence.
use datalog_structural_model::*;
const NAMES: &[&str] = &[
    "Years",
    "Months",
    "Days",
    "DurationMonths",
    "DurationSeconds",
    "TimeOnTimeline",
    "DayOfWeek",
];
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
    serde_json::from_str(&format!(r#"{{"bindings":[{{"result_var":"out","computation":{computation},"mode":"{mode}"}}],"grouping":{grouping},"inner_body":[{{"Positive":{{"predicate":"rows","terms":[{{"Variable":"x"}},{{"Variable":"y"}}]}}}}]}}"#)).expect("missing temporal aggregate contract")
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
#[test]
fn every_temporal_operand_retains_explicit_modes_and_group_policies() {
    for name in NAMES {
        for c in computations(&format!(r#"{{"{name}":{X}}}"#)) {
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
fn temporal_selectors_retain_per_call_sources_in_every_aggregate_position() {
    for name in NAMES {
        for generator in ["Now", "Rand", "Uuid", "StrUuid", "FreshBNode"] {
            for c in computations(&format!(r#"{{"{name}":"{generator}"}}"#)) {
                let p = program(body(&c, "Stable", r#"{"Global":{"empty":"Omit"}}"#));
                assert_eq!(
                    p.check_weak_acyclicity().unwrap().special_edges(),
                    2,
                    "{name} {generator}"
                );
                verify(&p);
            }
        }
    }
}
#[test]
fn exact_temporal_requirements_cannot_be_masked_by_aggregate_admission() {
    for name in NAMES {
        let kind: BindingKind = serde_json::from_str(&format!("\"{name}\"")).unwrap();
        let missing = DatalogFeature::Binding(kind);
        for c in computations(&format!(r#"{{"{name}":{X}}}"#)) {
            let p = program(body(&c, "Relaxed", r#"{"Global":{"empty":"Emit"}}"#));
            let mut admitted = DatalogCapabilities::positive();
            for f in p.required_capabilities().iter() {
                if *f != missing {
                    admitted = admitted.with(*f);
                }
            }
            let error = p
                .validate_for(&DatalogProfile::new(admitted, EqualityMode::Default))
                .unwrap_err();
            match error {
                ProfileCheckError::Unsupported(error) => assert_eq!(
                    error.missing(),
                    &DatalogCapabilities::positive().with(missing)
                ),
                other => panic!("wrong rejection {other:?}"),
            }
        }
    }
}
#[test]
fn final_tuple_temporal_operand_preserves_the_structural_error_ordinal() {
    for name in NAMES {
        let bad = r#"{"Term":{"Skolem":{"name":"mint","args":[{"Constant":"not-a-variable"}]}}}"#;
        let c = computations(&format!(r#"{{"{name}":{bad}}}"#))
            .pop()
            .unwrap();
        let p = Program {
            rules: vec![Rule::new(
                Atom {
                    predicate: PredicateSymbol::new("output"),
                    terms: vec![Term::Variable(VariableSymbol::new("out"))],
                },
                vec![Literal::Aggregate(body(
                    &c,
                    "Stable",
                    r#"{"Global":{"empty":"Omit"}}"#,
                ))],
            )],
        };
        assert_eq!(
            p.validate(),
            Err(ProgramValidationError::SkolemInBodyAtom {
                rule: RuleIndex::new(0),
                literal: LiteralPath::top(LiteralIndex::new(0)),
                term: TermPath::new(TermRoot::ExpressionTerm(ExpressionTermIndex::new(2)))
            })
        );
        assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
        assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
    }
}
#[test]
fn existing_scalar_aggregate_is_the_positive_control() {
    for c in computations(&format!(r#"{{"Year":{X}}}"#)) {
        verify(&program(body(
            &c,
            "Stable",
            r#"{"Global":{"empty":"Omit"}}"#,
        )));
    }
}
