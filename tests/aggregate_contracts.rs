//! Aggregate parameters, processing order and grouping are explicit contracts.
use datalog_structural_model::*;
use std::collections::BTreeSet;
const X: &str = r#"{"Term":{"Variable":"x"}}"#;
const Y: &str = r#"{"Term":{"Variable":"y"}}"#;
fn body(computation: &str, mode: &str, grouping: &str) -> Result<AggregateBody, serde_json::Error> {
    serde_json::from_str(&format!(
        r#"{{"bindings":[{{"result_var":"out","computation":{computation},"mode":"{mode}"}}],"grouping":{grouping},"inner_body":[{{"Positive":{{"predicate":"rows","terms":[{{"Variable":"x"}},{{"Variable":"y"}}]}}}}]}}"#
    ))
}
fn fold(operation: &str) -> String {
    format!(r#"{{"Fold":{{"aggregator":"{operation}","input":{X}}}}}"#)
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
fn round_trip(p: &Program) {
    assert_eq!(
        serde_json::from_str::<Program>(&serde_json::to_string(p).unwrap()).unwrap(),
        *p
    );
    let binary: Program = postcard::from_bytes(&postcard::to_allocvec(p).unwrap()).unwrap();
    assert_eq!(binary, *p);
    assert_eq!(binary.digest(), p.digest());
    assert_eq!(binary.required_capabilities(), p.required_capabilities());
}
#[test]
fn five_statistical_folds_keep_function_and_multiplicity_identity() {
    for (i, name) in ["StdDevPop", "StdDevSamp", "VarPop", "VarSamp", "Mode"]
        .into_iter()
        .enumerate()
    {
        for (j, suffix) in ["All", "Distinct"].into_iter().enumerate() {
            let exact = format!("{name}{suffix}");
            let a: Aggregator =
                serde_json::from_str(&format!("\"{exact}\"")).expect("missing statistical fold");
            assert_eq!(postcard::to_allocvec(&a).unwrap(), [16 + (2 * i + j) as u8]);
            assert_eq!(Aggregator::new(a.function(), a.multiplicity()), a);
            let p =
                program(body(&fold(&exact), "Stable", r#"{"Global":{"empty":"Omit"}}"#).unwrap());
            round_trip(&p);
        }
    }
}
#[test]
fn processing_modes_and_empty_global_groups_have_distinct_identity() {
    let mut identities = BTreeSet::new();
    for mode in ["Stable", "Relaxed"] {
        for grouping in [
            r#"{"Global":{"empty":"Omit"}}"#,
            r#"{"Global":{"empty":"Emit"}}"#,
            r#"{"Keys":["x"]}"#,
        ] {
            let p = program(
                body(&fold("SumAll"), mode, grouping).expect("missing explicit aggregate contract"),
            );
            assert!(identities.insert(p.digest()));
            round_trip(&p);
        }
    }
    assert_eq!(identities.len(), 6);
    assert!(body(&fold("SumAll"), "Stable", r#"{"Keys":[]}"#).is_err());
}
#[test]
fn percentile_parameters_are_exact_canonical_decimals() {
    let mut identities = BTreeSet::new();
    for operator in [
        "ContinuousAll",
        "ContinuousDistinct",
        "DiscreteAll",
        "DiscreteDistinct",
    ] {
        for value in ["0", "1", "0.5", "0.50000000000000000000000000000000000001"] {
            let computation = format!(
                r#"{{"Percentile":{{"aggregator":"{operator}","input":{X},"percentile":"{value}"}}}}"#
            );
            let p = program(
                body(&computation, "Stable", r#"{"Global":{"empty":"Omit"}}"#)
                    .expect("missing exact percentile"),
            );
            assert!(identities.insert(p.digest()));
            round_trip(&p);
        }
        for value in [
            "-1", "2", "NaN", "0.50", "+0.5", "-0", "0.", "1.0", "0e0", " 0.5 ",
        ] {
            let computation = format!(
                r#"{{"Percentile":{{"aggregator":"{operator}","input":{X},"percentile":"{value}"}}}}"#
            );
            assert!(body(&computation, "Stable", r#"{"Global":{"empty":"Omit"}}"#).is_err());
        }
    }
    assert_eq!(identities.len(), 16);
}
#[test]
fn row_and_tuple_counts_preserve_input_arity_and_scope() {
    let mut identities = BTreeSet::new();
    for multiplicity in ["All", "Distinct"] {
        let rows = format!(r#"{{"CountRows":{{"multiplicity":"{multiplicity}"}}}}"#);
        let p = program(body(&rows, "Stable", r#"{"Global":{"empty":"Emit"}}"#).unwrap());
        assert!(identities.insert(p.digest()));
        round_trip(&p);
        for inputs in [format!("[{X},{Y}]"), format!("[{X},{Y},{X}]")] {
            let computation = format!(
                r#"{{"CountTuple":{{"multiplicity":"{multiplicity}","inputs":{inputs}}}}}"#
            );
            let aggregate = body(&computation, "Stable", r#"{"Global":{"empty":"Omit"}}"#).unwrap();
            assert_eq!(
                aggregate.bindings[0].computation.variables(),
                BTreeSet::from([VariableSymbol::new("x"), VariableSymbol::new("y")])
            );
            let p = program(aggregate.clone());
            assert!(identities.insert(p.digest()));
            round_trip(&p);
            let mut bad = aggregate;
            let Literal::Positive(input) = &mut bad.inner_body[0] else {
                panic!("input")
            };
            input.terms.pop();
            assert!(
                Program::try_new(vec![Rule::new(
                    Atom {
                        predicate: PredicateSymbol::new("output"),
                        terms: vec![]
                    },
                    vec![Literal::Aggregate(bad)]
                )])
                .is_err()
            );
        }
        for inputs in ["[]".to_owned(), format!("[{X}]")] {
            let computation = format!(
                r#"{{"CountTuple":{{"multiplicity":"{multiplicity}","inputs":{inputs}}}}}"#
            );
            assert!(body(&computation, "Stable", r#"{"Global":{"empty":"Omit"}}"#).is_err());
        }
    }
    assert_eq!(identities.len(), 6);
}
#[test]
fn each_parameter_contract_requires_its_exact_capability() {
    let percentile = format!(
        r#"{{"Percentile":{{"aggregator":"ContinuousAll","input":{X},"percentile":"0.5"}}}}"#
    );
    let tuple = format!(r#"{{"CountTuple":{{"multiplicity":"Distinct","inputs":[{X},{Y}]}}}}"#);
    for computation in [
        fold("StdDevPopAll"),
        percentile,
        tuple,
        r#"{"CountRows":{"multiplicity":"All"}}"#.to_owned(),
    ] {
        let p = program(body(&computation, "Relaxed", r#"{"Global":{"empty":"Emit"}}"#).unwrap());
        let requirements = p.required_capabilities();
        assert!(
            requirements
                .iter()
                .all(|feature| DatalogCapabilities::all_model_features().contains(feature))
        );
        p.validate_for(&DatalogProfile::new(
            requirements.clone(),
            EqualityMode::Default,
        ))
        .unwrap();
        for missing in requirements.iter() {
            let mut supported = DatalogCapabilities::positive();
            for feature in requirements.iter() {
                if feature != missing {
                    supported = supported.with(*feature);
                }
            }
            match p.validate_for(&DatalogProfile::new(supported, EqualityMode::Default)) {
                Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
                    error.missing(),
                    &DatalogCapabilities::positive().with(*missing)
                ),
                result => panic!("missing exact aggregate capability: {result:?}"),
            }
        }
        assert!(p.validate_with_equality_mode(EqualityMode::SameAs).is_err());
    }
}
#[test]
fn legacy_implicit_contracts_are_rejected() {
    let old = format!(
        r#"{{"result_var":"out","computation":{},"group_by":[],"inner_body":[]}}"#,
        fold("SumAll")
    );
    assert!(serde_json::from_str::<AggregateBody>(&old).is_err());
}
#[test]
fn existing_unary_aggregate_identity_is_the_positive_control() {
    let a: Aggregator = serde_json::from_str("\"SumAll\"").unwrap();
    assert_eq!(a, Aggregator::SumAll);
    assert_eq!(postcard::to_allocvec(&a).unwrap(), [1]);
}

#[derive(serde::Deserialize)]
struct VectorCase {
    name: String,
    program: Program,
    digest: String,
}
#[test]
fn independent_v4_vectors_cover_every_contract_combination() {
    // bounded: 192 authored conformance fixtures, not relation data.
    let cases: Vec<VectorCase> =
        serde_json::from_str(include_str!("golden/aggregate_contracts_v4.json")).unwrap();
    assert_eq!(cases.len(), 192);
    for case in cases {
        assert_eq!(
            case.program.digest().to_string(),
            case.digest,
            "{}",
            case.name
        );
        round_trip(&case.program);
    }
}
#[test]
fn standalone_constructors_and_binary_decoding_enforce_invariants() {
    assert!(GroupKeys::try_new(vec![]).is_err());
    assert!(
        postcard::from_bytes::<GroupKeys>(
            &postcard::to_allocvec(&Vec::<VariableSymbol>::new()).unwrap()
        )
        .is_err()
    );
    for len in [0, 1] {
        let inputs = vec![BindExpr::Term(Term::Constant(ConstantSymbol::new("fixed"))); len];
        assert!(CountTuple::try_new(inputs.clone()).is_err());
        assert!(
            postcard::from_bytes::<CountTuple>(&postcard::to_allocvec(&inputs).unwrap()).is_err()
        );
    }
    for value in ["", "-0", "0.00", "1.0", "2", "0.١", "NaN", "0.5 "] {
        assert!(Percentile::try_new(value).is_err());
        assert!(
            postcard::from_bytes::<Percentile>(&postcard::to_allocvec(value).unwrap()).is_err()
        );
    }
    let exact = format!("0.{}1", "0".repeat(512));
    let p = Percentile::try_new(exact.clone()).unwrap();
    assert_eq!(p.as_str(), exact);
    assert_eq!(
        postcard::from_bytes::<Percentile>(&postcard::to_allocvec(&p).unwrap()).unwrap(),
        p
    );
    for &a in PercentileAggregator::ALL {
        assert_eq!(PercentileAggregator::new(a.function(), a.multiplicity()), a);
    }
    assert!(postcard::from_bytes::<AggregateMode>(&[2]).is_err());
    assert!(postcard::from_bytes::<PercentileAggregator>(&[4]).is_err());
}
