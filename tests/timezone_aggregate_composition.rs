//! Timezone adjustments retain aggregate operand contexts and law-6 evidence.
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
    serde_json::from_str(&format!(r#"{{"bindings":[{{"result_var":"out","computation":{computation},"mode":"{mode}"}}],"grouping":{grouping},"inner_body":[{{"Positive":{{"predicate":"rows","terms":[{{"Variable":"x"}},{{"Variable":"y"}}]}}}}]}}"#)).expect("missing timezone aggregate contract")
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
fn adjustment(value: &str, target: Option<&str>) -> String {
    format!(
        r#"{{"ToTimezone":{{"value":{value},"timezone":{}}}}}"#,
        target.unwrap_or("null")
    )
}
#[test]
fn optional_and_undefined_targets_retain_distinct_aggregate_identities() {
    let undefined = r#"{"Coalesce":[]}"#;
    for mode in ["Stable", "Relaxed"] {
        for grouping in [
            r#"{"Global":{"empty":"Omit"}}"#,
            r#"{"Global":{"empty":"Emit"}}"#,
            r#"{"Keys":["x"]}"#,
        ] {
            let absent = computations(&adjustment(X, None));
            let failing = computations(&adjustment(X, Some(undefined)));
            let explicit = computations(&adjustment(X, Some(FIXED)));
            for ((a, b), c) in absent.iter().zip(&failing).zip(&explicit) {
                let pa = program(body(a, mode, grouping));
                let pb = program(body(b, mode, grouping));
                let pc = program(body(c, mode, grouping));
                assert_ne!(pa.digest(), pb.digest());
                assert_ne!(pa.digest(), pc.digest());
                assert_ne!(pb.digest(), pc.digest());
                verify(&pa);
                verify(&pb);
                verify(&pc);
            }
        }
    }
}
#[test]
fn both_adjustment_operands_retain_generation_controls_in_all_positions() {
    for generator in ["Now", "Rand", "Uuid", "StrUuid", "FreshBNode"] {
        let generated = format!("\"{generator}\"");
        for (value, target) in [
            (generated.as_str(), Some(FIXED)),
            (FIXED, Some(generated.as_str())),
        ] {
            for c in computations(&adjustment(value, target)) {
                let p = program(body(&c, "Relaxed", r#"{"Global":{"empty":"Emit"}}"#));
                assert_eq!(p.check_weak_acyclicity().unwrap().special_edges(), 2);
                verify(&p);
            }
        }
    }
}
#[test]
fn aggregate_admission_cannot_mask_the_exact_adjustment_requirement() {
    let kind: BindingKind = serde_json::from_str("\"ToTimezone\"").unwrap();
    let missing = DatalogFeature::Binding(kind);
    for c in computations(&adjustment(X, Some(FIXED))) {
        let p = program(body(&c, "Stable", r#"{"Global":{"empty":"Omit"}}"#));
        let mut supported =
            DatalogCapabilities::positive().with(DatalogFeature::Binding(BindingKind::Timezone));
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
            other => panic!("wrong admission {other:?}"),
        }
    }
}
fn unchecked(body: AggregateBody) -> Program {
    Program {
        rules: vec![Rule::new(
            Atom {
                predicate: PredicateSymbol::new("output"),
                terms: vec![Term::Variable(VariableSymbol::new("out"))],
            },
            vec![Literal::Aggregate(body)],
        )],
    }
}
#[test]
fn final_tuple_diagnostics_distinguish_value_and_target_ordinals() {
    let bad = r#"{"Term":{"Skolem":{"name":"mint","args":[{"Constant":"not-a-variable"}]}}}"#;
    for (value, target, ordinal) in [(bad, Some(FIXED), 2), (FIXED, Some(bad), 3)] {
        let c = computations(&adjustment(value, target)).pop().unwrap();
        let p = unchecked(body(&c, "Stable", r#"{"Global":{"empty":"Omit"}}"#));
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
fn outer_bindings_do_not_satisfy_either_inner_adjustment_operand() {
    let outside = r#"{"Term":{"Variable":"outside"}}"#;
    for (value, target) in [(outside, Some(FIXED)), (FIXED, Some(outside))] {
        for c in computations(&adjustment(value, target)) {
            let mut p = unchecked(body(&c, "Stable", r#"{"Global":{"empty":"Omit"}}"#));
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
fn existing_scalar_aggregate_is_the_positive_control() {
    for c in computations(&format!(r#"{{"Year":{X}}}"#)) {
        verify(&program(body(
            &c,
            "Stable",
            r#"{"Global":{"empty":"Omit"}}"#,
        )));
    }
}
