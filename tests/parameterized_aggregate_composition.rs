//! Parameterized aggregates retain exact scalar contexts and law-6 sources.
use datalog_structural_model::*;
const GENERATORS: &[&str] = &["Rand", "Uuid", "StrUuid", "FreshBNode"];
const FIXED: &str = r#"{"Term":{"Constant":"fixed"}}"#;
fn descriptor(computation: &str, mode: &str, grouping: &str) -> AggregateBody {
    serde_json::from_str(&format!(r#"{{"bindings":[{{"result_var":"out","computation":{computation},"mode":"{mode}"}}],"grouping":{grouping},"inner_body":[{{"Positive":{{"predicate":"rows","terms":[{{"Variable":"x"}},{{"Variable":"y"}}]}}}}]}}"#)).expect("missing parameterized aggregate contract")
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
fn verify(p: &Program, edges: usize) {
    p.validate_for(&DatalogProfile::new(
        p.required_capabilities(),
        EqualityMode::Default,
    ))
    .unwrap();
    assert_eq!(p.check_weak_acyclicity().unwrap().special_edges(), edges);
    let binary: Program = postcard::from_bytes(&postcard::to_allocvec(p).unwrap()).unwrap();
    assert_eq!(binary, *p);
    assert_eq!(binary.digest(), p.digest());
    assert_eq!(
        serde_json::from_str::<Program>(&serde_json::to_string(p).unwrap()).unwrap(),
        *p
    );
    assert_eq!(
        binary.check_weak_acyclicity().unwrap(),
        p.check_weak_acyclicity().unwrap()
    );
}
#[test]
fn percentiles_retain_generation_controls_under_all_modes_and_groupings() {
    for generator in GENERATORS {
        for method in [
            "ContinuousAll",
            "ContinuousDistinct",
            "DiscreteAll",
            "DiscreteDistinct",
        ] {
            for mode in ["Stable", "Relaxed"] {
                for grouping in [
                    r#"{"Global":{"empty":"Omit"}}"#,
                    r#"{"Global":{"empty":"Emit"}}"#,
                    r#"{"Keys":["x"]}"#,
                ] {
                    let c = format!(
                        r#"{{"Percentile":{{"aggregator":"{method}","input":"{generator}","percentile":"0.5"}}}}"#
                    );
                    verify(&program(descriptor(&c, mode, grouping)), 2);
                }
            }
        }
    }
}
#[test]
fn every_tuple_slot_retains_nested_math_and_generated_aliases() {
    for generator in GENERATORS {
        for index in 0..3 {
            let mut inputs = [FIXED.to_owned(), FIXED.to_owned(), FIXED.to_owned()];
            inputs[index] = format!(r#"{{"Sqrt":"{generator}"}}"#);
            let c = format!(
                r#"{{"CountTuple":{{"multiplicity":"Distinct","inputs":[{}]}}}}"#,
                inputs.join(",")
            );
            verify(
                &program(descriptor(&c, "Stable", r#"{"Global":{"empty":"Omit"}}"#)),
                2,
            );
        }
        let c = format!(
            r#"{{"CountTuple":{{"multiplicity":"All","inputs":[{FIXED},{{"Term":{{"Variable":"generated"}}}},{FIXED}]}}}}"#
        );
        let mut b = descriptor(&c, "Relaxed", r#"{"Global":{"empty":"Emit"}}"#);
        b.inner_body.insert(
            0,
            Literal::Bind {
                var: VariableSymbol::new("generated"),
                expr: serde_json::from_str(&format!("\"{generator}\"")).unwrap(),
            },
        );
        verify(&program(b), 2);
    }
}
#[test]
fn exact_parameters_and_group_policies_are_not_per_call_generators() {
    for mode in ["Stable", "Relaxed"] {
        for grouping in [
            r#"{"Global":{"empty":"Omit"}}"#,
            r#"{"Global":{"empty":"Emit"}}"#,
            r#"{"Keys":["x"]}"#,
        ] {
            for value in ["0", "1", "0.50000000000000000000000000000000000001"] {
                let c = format!(
                    r#"{{"Percentile":{{"aggregator":"ContinuousAll","input":{{"Term":{{"Variable":"x"}}}},"percentile":"{value}"}}}}"#
                );
                verify(&program(descriptor(&c, mode, grouping)), 1);
            }
            let c = r#"{"CountRows":{"multiplicity":"Distinct"}}"#;
            verify(&program(descriptor(c, mode, grouping)), 0);
        }
    }
}
#[test]
fn final_tuple_operand_is_checked_for_structural_limits() {
    let quoted =
        r#"{"Sqrt":{"Term":{"TripleTerm":{"predicate":"quoted","terms":[{"Variable":"x"}]}}}}"#;
    let c =
        format!(r#"{{"CountTuple":{{"multiplicity":"All","inputs":[{FIXED},{FIXED},{quoted}]}}}}"#);
    let p = program(descriptor(&c, "Stable", r#"{"Global":{"empty":"Omit"}}"#));
    let profile = DatalogProfile::new(p.required_capabilities(), EqualityMode::Default)
        .with_limits(ValidationLimits::standard().with_triple_term_nesting(0));
    assert!(matches!(
        p.validate_for(&profile),
        Err(ProfileCheckError::InvalidProgram(
            ProgramValidationError::TripleTermNestingExceeded { .. }
        ))
    ));
}
#[test]
fn existing_generated_fold_is_the_positive_control() {
    let body = AggregateBody {
        bindings: vec![datalog_structural_model::AggregateBinding {
            result_var: VariableSymbol::new("out"),
            computation: AggregateComputation::Fold {
                aggregator: Aggregator::SumAll,
                input: serde_json::from_str("\"Rand\"").unwrap(),
            },
            mode: AggregateMode::Stable,
        }],
        grouping: AggregateGrouping::Global {
            empty: EmptyGroupPolicy::Omit,
        },
        inner_body: vec![Literal::Positive(Atom {
            predicate: PredicateSymbol::new("rows"),
            terms: vec![
                Term::Variable(VariableSymbol::new("x")),
                Term::Variable(VariableSymbol::new("y")),
            ],
        })],
    };
    verify(&program(body), 2);
}
