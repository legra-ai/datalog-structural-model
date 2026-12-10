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
    assert_eq!(Aggregator::ALL.len(), 16);
    assert!(postcard::from_bytes::<Aggregator>(&[16]).is_err());
    assert!(serde_json::from_str::<Aggregator>("\"CountRelaxed\"").is_err());
}

/// Current program-domain-v2 vectors use an independent encoder that first
/// reproduces every previous v1 vector before applying the schema change.
#[test]
fn exact_aggregate_digest_meanings_are_frozen() {
    for (operator, digest) in [
        (
            "CountDistinct",
            "6cd878a6e88a05b2d127f8058e81b083617f614f392558cd42044355b8c3375d",
        ),
        (
            "SumAll",
            "23cea68c0ff2a1de43b69990a3225950f956243a7c6f8114f443cf3dd3083cdb",
        ),
        (
            "MinAll",
            "e29bbba3ee06c1a7b3296738f20928c0f6ce46e16b4482dd15854198abfe2b4b",
        ),
        (
            "MaxAll",
            "3532d9112a27921f624aebd76ee88a2d230324a4b9abe10c83ae77b81794620c",
        ),
        (
            "AvgAll",
            "bde1e4cd4a98642ef301934045acbd780344aaac111b4eff6a596800aa29dc08",
        ),
        (
            "CountAll",
            "4d04a2eae8254d0f233808830705efd44e2d98f9f783913d65cd4dbea43147eb",
        ),
        (
            "SumDistinct",
            "5c5f461861f1b194829d9ff3be8786247b8e83e08e7fdee77ff56f2e2072563f",
        ),
        (
            "MinDistinct",
            "bc6252660b34df80df74dae454249fb0fa1b07755e29bad7ba050745c5d472cc",
        ),
        (
            "MaxDistinct",
            "5c3569c3c55ffa8d58e2bd223df39dbd10258639813c10971d83dd35241f17e8",
        ),
        (
            "AvgDistinct",
            "30e5b45b14cc75002a6089997dcbf7f0f7dea17ac8e1e3fa7480afe72c57ff31",
        ),
        (
            "ProductAll",
            "159101be8c50ff89a598111fceee60877654f42f6ddd4b77cd4b86f364c3064d",
        ),
        (
            "ProductDistinct",
            "8b8a781dad463e6829b6ad6f631297d4654f3ee5efd0ae619bb56b32fbeb77ea",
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
        collision["rules"][0]["body"][0]["Aggregate"]["group_by"] =
            serde_json::to_value(["row"]).unwrap();
        collision["rules"][0]["body"][0]["Aggregate"]["result_var"] =
            Value::String("row".to_owned());
        collision["rules"][0]["head"]["Atom"]["terms"][0]["Variable"] =
            Value::String("row".to_owned());
        assert!(serde_json::from_value::<Program>(collision).is_err());
    }
}
