//! Aggregate operators carry an explicit all-values or distinct-values contract.
use datalog_structural_model::{
    AggregateBody, DatalogCapabilities, DatalogFeature, DatalogProfile, EqualityMode,
    ProfileCheckError, Program,
};
use serde_json::{Value, json};

fn aggregate(operator: &str) -> Value {
    json!({
        "result_var": "out", "computation": {"Fold": {"aggregator": operator, "input": {"Term": {"Variable": "value"}}}},
        "mode":"Stable","grouping":{"Global":{"empty":"Omit"}}, "inner_body": [{"Positive": {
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

/// Current program-domain-v2 vectors use an independent encoder that first
/// reproduces every previous v1 vector before applying the schema change.
#[test]
fn exact_aggregate_digest_meanings_are_frozen() {
    for (operator, digest) in [
        (
            "CountDistinct",
            "75eecea7824d705aac9a5ed4c8738686073c873ec27e4c625680a880ec50c089",
        ),
        (
            "SumAll",
            "681ad23c6b9c3299bfb97b06d4c8aac42f0151862db5117c60d7dde9cea96f87",
        ),
        (
            "MinAll",
            "bb2ec7273dbd3828544023cc88de264a87aa0e79adfa26d8864e13e45b2b7c24",
        ),
        (
            "MaxAll",
            "c245189c4aa19a09e09e2fde661f2f75bd335845b16582708a0d799cf32c137f",
        ),
        (
            "AvgAll",
            "900da1c6b98c9aa084e98b14ab59e3e92533d87c2b428bed5165ccbf85cf5816",
        ),
        (
            "CountAll",
            "f42a671f8c61e88be01559e797e09bce266c8644e157cdb8e8f13a6510dbbccd",
        ),
        (
            "SumDistinct",
            "208e81a11ca7a7b7d6b18242e564008b147249bafdb13fc3611336694ca7853e",
        ),
        (
            "MinDistinct",
            "53cb8da288c14d85716a2d1addce2e65eb71a026a7275f4506de96747ea9183a",
        ),
        (
            "MaxDistinct",
            "8a2462cce25b71619edf14f0ebcd0dc2323d878c4b2aa60433cd0f64637aef1e",
        ),
        (
            "AvgDistinct",
            "904b0385e4a30d9363c627bba687feda3cf76f76411bedc5046f3155eadbf9ed",
        ),
        (
            "ProductAll",
            "eb2e7f4cadccf0ed71fad2157b39a58cd3035583e3c49a23e14cd4771725ba5b",
        ),
        (
            "ProductDistinct",
            "9b8f17b878c84e0c867f088ad538594878c6785df6ab1dc68f9ea7954ea49a46",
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
