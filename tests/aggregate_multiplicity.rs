//! Aggregate operators carry an explicit all-values or distinct-values contract.
use datalog_structural_model::{
    AggregateBody, DatalogCapabilities, DatalogFeature, DatalogProfile, EqualityMode,
    ProfileCheckError, Program,
};
use serde_json::{Value, json};

fn aggregate(operator: &str) -> Value {
    json!({
        "result_var": "out", "computation": {"Fold": {"aggregator": operator, "input": {"Term": {"Variable": "value"}}}},
        "group_by": [], "inner_body": [{"Positive": {
            "predicate": "input", "terms": [{"Variable": "row"}, {"Variable": "value"}]
        }}]
    })
}
fn program(operator: &str) -> Program {
    serde_json::from_value(json!({"rules": [{
        "head": {"Atom": {"predicate": "output", "terms": [{"Variable": "out"}]}},
        "body": [{"Aggregate": aggregate(operator)}]
    }]}))
    .expect("an explicitly qualified aggregate must decode")
}
fn feature(operator: &str) -> DatalogFeature {
    serde_json::from_value(json!({"Aggregate": operator})).expect("exact aggregate capability")
}

#[test]
fn every_function_has_explicit_all_and_distinct_transport() {
    for function in ["Count", "Sum", "Min", "Max", "Avg", "Product"] {
        for mode in ["All", "Distinct"] {
            let operator = format!("{function}{mode}");
            let body: AggregateBody =
                serde_json::from_value(aggregate(&operator)).expect("explicit operator");
            assert_eq!(serde_json::to_value(&body).unwrap(), aggregate(&operator));
            assert_eq!(
                postcard::from_bytes::<AggregateBody>(&postcard::to_allocvec(&body).unwrap())
                    .unwrap(),
                body
            );
        }
    }
}

#[test]
fn unqualified_json_operator_names_are_rejected() {
    for operator in ["Count", "Sum", "Min", "Max", "Avg", "Product"] {
        assert!(
            serde_json::from_value::<AggregateBody>(aggregate(operator)).is_err(),
            "{operator} does not specify input multiplicity"
        );
    }
}

#[test]
fn all_and_distinct_programs_have_different_identities() {
    for function in ["Count", "Sum", "Min", "Max", "Avg", "Product"] {
        let all = program(&format!("{function}All"));
        let distinct = program(&format!("{function}Distinct"));
        assert_ne!(
            all.digest(),
            distinct.digest(),
            "{function} multiplicity is part of authored identity"
        );
    }
}

#[test]
fn exact_aggregate_capabilities_do_not_imply_other_modes() {
    let capabilities = DatalogCapabilities::positive()
        .with(feature("CountDistinct"))
        .with(feature("SumAll"));
    let profile = DatalogProfile::new(capabilities, EqualityMode::Default);
    for supported in ["CountDistinct", "SumAll"] {
        program(supported).validate_for(&profile).unwrap();
    }
    for unsupported in ["CountAll", "SumDistinct"] {
        match program(unsupported).validate_for(&profile) {
            Err(ProfileCheckError::Unsupported(missing)) => {
                assert!(missing.missing().contains(&feature(unsupported)));
            }
            other => panic!("wrong multiplicity must be rejected, got {other:?}"),
        }
    }
}

#[test]
fn model_feature_catalogue_contains_every_exact_aggregate_mode() {
    let capabilities = DatalogCapabilities::all_model_features();
    for function in ["Count", "Sum", "Min", "Max", "Avg", "Product"] {
        for mode in ["All", "Distinct"] {
            assert!(capabilities.contains(&feature(&format!("{function}{mode}"))));
        }
    }
}

#[test]
fn historical_postcard_tags_keep_their_original_multiplicity() {
    use datalog_structural_model::{
        AggregateFunction as F, AggregateMultiplicity as M, Aggregator,
    };
    for (tag, function, mode) in [
        (0, F::Count, M::Distinct),
        (1, F::Sum, M::All),
        (2, F::Min, M::All),
        (3, F::Max, M::All),
        (4, F::Avg, M::All),
        (5, F::Count, M::All),
        (6, F::Sum, M::Distinct),
        (7, F::Min, M::Distinct),
        (8, F::Max, M::Distinct),
        (9, F::Avg, M::Distinct),
        (10, F::Product, M::All),
        (11, F::Product, M::Distinct),
    ] {
        let operator = Aggregator::new(function, mode);
        assert_eq!(operator.function(), function);
        assert_eq!(operator.multiplicity(), mode);
        assert_eq!(postcard::to_allocvec(&operator).unwrap(), vec![tag]);
        assert_eq!(
            postcard::from_bytes::<Aggregator>(&[tag]).unwrap(),
            operator
        );
    }
    assert_eq!(Aggregator::ALL.len(), 16);
    assert!(postcard::from_bytes::<Aggregator>(&[16]).is_err());
    assert!(serde_json::from_str::<Aggregator>("\"CountRelaxed\"").is_err());
}

/// Historical vectors checked against published 3.2.8; new vectors use an
/// independent preimage encoder that first reproduces all five old digests.
#[test]
fn exact_aggregate_digest_meanings_are_frozen() {
    for (operator, digest) in [
        (
            "CountDistinct",
            "866325d25b24af0fd2b56d82efcab9f9113be735fdd23bf45179ca1b68203136",
        ),
        (
            "SumAll",
            "8558704ccff431b563b470c5641f1131e43c419d0aafde3fa202de030820f50b",
        ),
        (
            "MinAll",
            "ac764eefbf812df68e94bc9b06ddc5499887338b36b50447108658340de3779d",
        ),
        (
            "MaxAll",
            "38bc998f85ea0b366eecdbfc990d1da7ae34e308f8a0e0cdeed643672bed414b",
        ),
        (
            "AvgAll",
            "aa3061350890ab5c5fe15cd5e2c02c15fbfc26461d2f1f9c9ea07c1bcbd843a9",
        ),
        (
            "CountAll",
            "9f7f20daf1cd6d0fb62d9d993d6142094b8e6e8ed6945d55765fa502d9a534d8",
        ),
        (
            "SumDistinct",
            "48da7ad9eeb8a3d43a67c0b9850e7344dc54134452a49e4211e8bb38df6d28db",
        ),
        (
            "MinDistinct",
            "ab6cb3370dfe19514a018578adf6013f3c39ded5bf0238c80f4eda6c65972754",
        ),
        (
            "MaxDistinct",
            "af3f7925358766a77fef27eb2a1fb18ac9856a893f2a02177aece5ca0fd690de",
        ),
        (
            "AvgDistinct",
            "a042b5e8c6bcaed9de5a74668c29981023b3e88ebba75335c055cd9d39fa836b",
        ),
        (
            "ProductAll",
            "3c77235a88b5212b3a9579a9c489f6f50bc3318156008daf66217534789fd36b",
        ),
        (
            "ProductDistinct",
            "8de6a0e99cc7b6f54d6a6c71a277294520d097d31b14e2bbde27301029fcf3e9",
        ),
    ] {
        assert_eq!(program(operator).digest().to_string(), digest);
    }
}

#[test]
fn product_capabilities_require_the_exact_multiplicity() {
    for (supported, unsupported, diagnostic) in [
        ("ProductAll", "ProductDistinct", "PRODUCT"),
        ("ProductDistinct", "ProductAll", "PRODUCT DISTINCT"),
    ] {
        let DatalogFeature::Aggregate(operator) = feature(supported) else {
            panic!("expected an aggregate capability");
        };
        assert_eq!(operator.name(), diagnostic);
        let profile = DatalogProfile::new(
            DatalogCapabilities::positive().with(feature(supported)),
            EqualityMode::Default,
        );
        program(supported).validate_for(&profile).unwrap();
        match program(unsupported).validate_for(&profile) {
            Err(ProfileCheckError::Unsupported(missing)) => {
                assert_eq!(
                    missing.missing(),
                    &DatalogCapabilities::positive().with(feature(unsupported))
                );
            }
            other => panic!("unadvertised product mode must fail admission: {other:?}"),
        }
    }
}

#[test]
fn product_does_not_bypass_aggregate_scope_validation() {
    for operator in ["ProductAll", "ProductDistinct"] {
        let mut input = serde_json::to_value(program(operator)).unwrap();
        input["rules"][0]["body"][0]["Aggregate"]["computation"]["Fold"]["input"]["Term"]["Variable"] =
            Value::String("unbound".to_owned());
        assert!(serde_json::from_value::<Program>(input).is_err());

        let mut collision = serde_json::to_value(program(operator)).unwrap();
        collision["rules"][0]["body"][0]["Aggregate"]["group_by"] =
            serde_json::to_value(["row"]).unwrap();
        collision["rules"][0]["body"][0]["Aggregate"]["result_var"] =
            Value::String("row".to_owned());
        collision["rules"][0]["head"]["Atom"]["terms"][0]["Variable"] =
            Value::String("row".to_owned());
        assert!(serde_json::from_value::<Program>(collision).is_err());
    }
}
