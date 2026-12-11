//! Counts of minimum/maximum inputs retain exact authored operation identity.
use datalog_structural_model::{
    AggregateFunction, AggregateMultiplicity, Aggregator, DatalogCapabilities, DatalogFeature,
    DatalogProfile, EqualityMode, Literal, ProfileCheckError, Program, VariableSymbol,
};

const OPERATIONS: [&str; 4] = [
    "CountMinAll",
    "CountMinDistinct",
    "CountMaxAll",
    "CountMaxDistinct",
];
const TEMPLATE: &str = r#"{"rules":[{"head":{"Atom":{"predicate":"output","terms":[{"Variable":"out"}]}},"body":[{"Aggregate":{"bindings":[{"result_var":"out","computation":{"Fold":{"aggregator":"OP","input":{"Term":{"Variable":"value"}}}},"mode":"Stable"}],"grouping":{"Global":{"empty":"Omit"}},"inner_body":[{"Positive":{"predicate":"input","terms":[{"Variable":"row"},{"Variable":"value"}]}}]}}]}]}"#;

fn program(operation: &str) -> Program {
    serde_json::from_str(&TEMPLATE.replace("OP", operation)).unwrap()
}
fn operator(operation: &str) -> Aggregator {
    serde_json::from_str(&format!("\"{operation}\"")).unwrap()
}

#[test]
fn exact_operations_round_trip_with_distinct_program_identities() {
    for operation in OPERATIONS {
        let p = program(operation);
        let json: Program = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        let binary: Program = postcard::from_bytes(&postcard::to_allocvec(&p).unwrap()).unwrap();
        assert_eq!(p, json);
        assert_eq!(p, binary);
        assert_eq!(p.digest(), binary.digest());
        for other in OPERATIONS.into_iter().filter(|other| *other != operation) {
            assert_ne!(p.digest(), program(other).digest());
        }
    }
}

#[test]
fn count_or_extremum_support_does_not_admit_extremum_counts() {
    for operation in OPERATIONS {
        let feature = DatalogFeature::Aggregate(operator(operation));
        let supported = [Aggregator::CountAll, Aggregator::MinAll, Aggregator::MaxAll]
            .into_iter()
            .fold(
                DatalogCapabilities::positive()
                    .with(DatalogFeature::AggregateGroups)
                    .with(DatalogFeature::AggregateMode(
                        datalog_structural_model::AggregateMode::Stable,
                    ))
                    .with(DatalogFeature::Binding(
                        datalog_structural_model::BindingKind::Term,
                    )),
                |caps, op| caps.with(DatalogFeature::Aggregate(op)),
            );
        let p = program(operation);
        match p.validate_for(&DatalogProfile::new(supported, EqualityMode::Default)) {
            Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
                error.missing(),
                &DatalogCapabilities::positive().with(feature)
            ),
            result => panic!("expected exact aggregate admission rejection: {result:?}"),
        }
        p.validate_for(&DatalogProfile::new(
            DatalogCapabilities::positive()
                .with(DatalogFeature::AggregateGroups)
                .with(DatalogFeature::AggregateMode(
                    datalog_structural_model::AggregateMode::Stable,
                ))
                .with(DatalogFeature::Binding(
                    datalog_structural_model::BindingKind::Term,
                ))
                .with(feature),
            EqualityMode::Default,
        ))
        .unwrap();
        assert!(DatalogCapabilities::all_model_features().contains(&feature));
    }
}

#[test]
fn new_counts_keep_aggregate_scope_and_equality_restrictions() {
    for operation in OPERATIONS {
        let mut p = program(operation);
        assert!(
            p.validate_for(&DatalogProfile::new(
                DatalogCapabilities::all_model_features(),
                EqualityMode::SameAs,
            ))
            .is_err()
        );
        let Literal::Aggregate(body) = &mut p.rules[0].body[0] else {
            panic!("expected aggregate")
        };
        let datalog_structural_model::AggregateComputation::Fold { input, .. } =
            &mut body.bindings[0].computation
        else {
            panic!("expected unary fold")
        };
        *input = datalog_structural_model::BindExpr::Term(
            datalog_structural_model::Term::Variable(VariableSymbol::new("missing")),
        );
        assert!(p.validate().is_err());
        assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
        assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
    }
}

#[test]
fn new_function_and_multiplicity_tags_append_after_existing_operations() {
    for (name, tag, function, mode, diagnostic) in [
        (
            "CountMinAll",
            12,
            "CountMin",
            AggregateMultiplicity::All,
            "COUNT_MIN",
        ),
        (
            "CountMinDistinct",
            13,
            "CountMin",
            AggregateMultiplicity::Distinct,
            "COUNT_MIN DISTINCT",
        ),
        (
            "CountMaxAll",
            14,
            "CountMax",
            AggregateMultiplicity::All,
            "COUNT_MAX",
        ),
        (
            "CountMaxDistinct",
            15,
            "CountMax",
            AggregateMultiplicity::Distinct,
            "COUNT_MAX DISTINCT",
        ),
    ] {
        let op = operator(name);
        let function: AggregateFunction = serde_json::from_str(&format!("\"{function}\"")).unwrap();
        assert_eq!(Aggregator::new(function, mode), op);
        assert_eq!(op.function(), function);
        assert_eq!(op.multiplicity(), mode);
        assert_eq!(op.name(), diagnostic);
        assert_eq!(postcard::to_allocvec(&op).unwrap(), [tag]);
        assert_eq!(postcard::from_bytes::<Aggregator>(&[tag]).unwrap(), op);
        assert!(Aggregator::ALL.contains(&op));
    }
    assert!(postcard::from_bytes::<Aggregator>(&[26]).is_err());
    for name in ["CountMin", "CountMax"] {
        assert!(serde_json::from_str::<Aggregator>(&format!("\"{name}\"")).is_err());
    }
}

#[test]
fn independent_fixed_width_extremum_count_digest_vectors_are_frozen() {
    // Independent encoder reproduced the v1 controls before producing v2 vectors.
    for (name, expected) in [
        (
            "CountMinAll",
            "ddd7d5b45e1146fbedae646cd301c6869b7d18ee93812d8c748041afc9fd8164",
        ),
        (
            "CountMinDistinct",
            "d26d6e15fe941dc14a2c3e434c978067730c2df5b944fae5513175a95e8dfb19",
        ),
        (
            "CountMaxAll",
            "8fb2d12924604c3fcbd9b2961e448cc1c150d25b04ec112480482d3c2749a864",
        ),
        (
            "CountMaxDistinct",
            "aaa7640ceab73b202381c7fc01979950c45c774690e22c2dce5ee826f68fd4c1",
        ),
    ] {
        assert_eq!(program(name).digest().to_string(), expected);
    }
}

#[test]
fn count_identity_uses_the_current_computation_schema() {
    assert_eq!(
        program("CountDistinct").digest().to_string(),
        "45eded28e15172a107be58babe84cf8f0d90b7c929f9d940e3e99b6b10cf0a48"
    );
}
