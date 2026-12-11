//! Aggregate operators carry an explicit all-values or distinct-values contract.
use datalog_structural_model::{
    AggregateBody, DatalogCapabilities, DatalogFeature, DatalogProfile, EqualityMode,
    ProfileCheckError, Program,
};
use serde_json::{Value, json};

fn aggregate(operator: &str) -> Value {
    json!({
        "bindings": [{"result_var": "out", "computation": {"Fold": {"aggregator": operator, "input": {"Term": {"Variable": "value"}}}},
        "mode":"Stable"}],"grouping":{"Global":{"empty":"Omit"}}, "inner_body": [{"Positive": {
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
        .with(DatalogFeature::AggregateGroups)
        .with(DatalogFeature::AggregateMode(
            datalog_structural_model::AggregateMode::Stable,
        ))
        .with(DatalogFeature::Binding(
            datalog_structural_model::BindingKind::Term,
        ))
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
    assert_eq!(Aggregator::ALL.len(), 26);
    assert!(postcard::from_bytes::<Aggregator>(&[26]).is_err());
    assert!(serde_json::from_str::<Aggregator>("\"CountRelaxed\"").is_err());
}

/// Current program-domain-v4 vectors use an independent encoder that first
/// reproduces every previous v1 vector before applying the schema change.
#[test]
fn exact_aggregate_digest_meanings_are_frozen() {
    for (operator, digest) in [
        (
            "CountDistinct",
            "45eded28e15172a107be58babe84cf8f0d90b7c929f9d940e3e99b6b10cf0a48",
        ),
        (
            "SumAll",
            "87cf604dff04e523ee972259a4b60396ce3468acf4c671ab42196f149101faa0",
        ),
        (
            "MinAll",
            "7573bc2b3b5395d705184c9c8a71d83c8dcc1997a68c5e665efda32de3764094",
        ),
        (
            "MaxAll",
            "f33c44d4c304af3b0a2df93a45661055bcc916bb3d6195122b81502fcfa2d55e",
        ),
        (
            "AvgAll",
            "1ba0aa99ca298910629380897c356717f5c54ac1ef1bb3030970583115b96ee9",
        ),
        (
            "CountAll",
            "81954094fed4802f212bfceebd9325eb765e87653f51754035160e11ee785a3e",
        ),
        (
            "SumDistinct",
            "9b54549a1b88deb8bdba378a3e7f3f5695779bfcd6c24fe766b80a5a0420ab58",
        ),
        (
            "MinDistinct",
            "f62beff92478cf7d5ad0564624d9e81529015a0c1f3fb35b7513c964292044c4",
        ),
        (
            "MaxDistinct",
            "1da5f2148d20978c824a0c3b235715ba4b3fcdf8d7dd918247f2befcbc12bcc0",
        ),
        (
            "AvgDistinct",
            "d09e7ac60c6c7d332aa23044b37187896721642a1f5d29942bf613a54ade86c8",
        ),
        (
            "ProductAll",
            "91f7fcc05473e28ec902c83cc70089ca87e519f68de4bfbd6ade1cbcc5e8ecd4",
        ),
        (
            "ProductDistinct",
            "0e36cdbda0937dfa0db85b0c7ab15102f869f55bec2a8aea6bb0a7ff4b5c24ad",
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
            DatalogCapabilities::positive()
                .with(DatalogFeature::AggregateGroups)
                .with(DatalogFeature::AggregateMode(
                    datalog_structural_model::AggregateMode::Stable,
                ))
                .with(DatalogFeature::Binding(
                    datalog_structural_model::BindingKind::Term,
                ))
                .with(feature(supported)),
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
        collision["rules"][0]["body"][0]["Aggregate"]["grouping"] =
            serde_json::to_value(datalog_structural_model::AggregateGrouping::Keys(
                datalog_structural_model::GroupKeys::try_new(vec![
                    datalog_structural_model::VariableSymbol::new("row"),
                ])
                .unwrap(),
            ))
            .unwrap();
        collision["rules"][0]["body"][0]["Aggregate"]["result_var"] =
            Value::String("row".to_owned());
        collision["rules"][0]["head"]["Atom"]["terms"][0]["Variable"] =
            Value::String("row".to_owned());
        assert!(serde_json::from_value::<Program>(collision).is_err());
    }
}
