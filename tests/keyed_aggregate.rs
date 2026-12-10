//! Aggregate operands preserve their scope and authored scalar context.
use datalog_structural_model::{
    AggregateBody, Aggregator, Atom, DatalogCapabilities, DatalogFeature, DatalogProfile,
    EqualityMode, Literal, PredicateSymbol, Program, Rule, Term, ValidationLimits, VariableSymbol,
};

const VALUE: &str = r#"{"Term":{"Variable":"value"}}"#;
const KEY: &str = r#"{"Term":{"Variable":"key"}}"#;
const OPERATIONS: [&str; 8] = [
    "MinArgMinAll",
    "MinArgMinDistinct",
    "MaxArgMinAll",
    "MaxArgMinDistinct",
    "MinArgMaxAll",
    "MinArgMaxDistinct",
    "MaxArgMaxAll",
    "MaxArgMaxDistinct",
];
fn program(computation: &str) -> Program {
    let body: AggregateBody = serde_json::from_str(&format!(
        r#"{{"result_var":"out","computation":{computation},"group_by":[],"inner_body":[{{"Positive":{{"predicate":"rows","terms":[{{"Variable":"value"}},{{"Variable":"key"}}]}}}}]}}"#
    )).unwrap();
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
fn keyed(operation: &str, value: &str, key: &str) -> Program {
    program(&format!(
        r#"{{"Keyed":{{"aggregator":"{operation}","value":{value},"key":{key}}}}}"#
    ))
}
fn fold(input: &str) -> Program {
    program(&format!(
        r#"{{"Fold":{{"aggregator":"SumAll","input":{input}}}}}"#
    ))
}
fn reject_transport(p: &Program) {
    assert!(p.validate().is_err());
    assert!(serde_json::from_str::<Program>(&serde_json::to_string(p).unwrap()).is_err());
    assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(p).unwrap()).is_err());
}
#[test]
fn keyed_operations_round_trip_without_operand_hoisting() {
    for op in OPERATIONS {
        let p = keyed(op, VALUE, KEY);
        p.validate().unwrap();
        assert_eq!(p.rules[0].body.len(), 1);
        let json: Program = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        let binary: Program = postcard::from_bytes(&postcard::to_allocvec(&p).unwrap()).unwrap();
        assert_eq!(p, json);
        assert_eq!(p, binary);
        for other in OPERATIONS.into_iter().filter(|other| *other != op) {
            assert_ne!(p.digest(), keyed(other, VALUE, KEY).digest());
        }
    }
}
#[test]
fn existing_extrema_capabilities_do_not_admit_keyed_selection() {
    let p = keyed("MinArgMaxAll", VALUE, KEY);
    let old = DatalogCapabilities::positive()
        .with(DatalogFeature::Binding(
            datalog_structural_model::BindingKind::Term,
        ))
        .with(DatalogFeature::Aggregate(Aggregator::MaxAll));
    assert!(
        p.validate_for(&DatalogProfile::new(old, EqualityMode::Default))
            .is_err()
    );
    let feature: DatalogFeature =
        serde_json::from_str(r#"{"KeyedAggregate":"MinArgMaxAll"}"#).unwrap();
    assert!(p.required_capabilities().contains(&feature));
    assert!(DatalogCapabilities::all_model_features().contains(&feature));
    p.validate_for(&DatalogProfile::new(
        p.required_capabilities(),
        EqualityMode::Default,
    ))
    .unwrap();
    assert!(
        p.validate_for(&DatalogProfile::new(
            p.required_capabilities(),
            EqualityMode::SameAs
        ))
        .is_err()
    );
}
#[test]
fn both_operands_are_checked_in_the_inner_scope() {
    let missing = r#"{"Term":{"Variable":"missing"}}"#;
    reject_transport(&keyed("MinArgMaxAll", missing, KEY));
    reject_transport(&keyed("MinArgMaxAll", VALUE, missing));
    let mut p = keyed("MinArgMaxAll", VALUE, KEY);
    p.rules[0].body.insert(
        0,
        Literal::Positive(Atom {
            predicate: PredicateSymbol::new("already_bound"),
            terms: vec![Term::Variable(VariableSymbol::new("out"))],
        }),
    );
    reject_transport(&p);
}
#[test]
fn fold_operands_can_be_nested_expressions_without_new_bind_candidates() {
    let p = fold(r#"{"Add":[{"Term":{"Variable":"value"}},{"Term":{"Variable":"key"}}]}"#);
    p.validate().unwrap();
    assert_eq!(p.rules[0].body.len(), 1);
    assert!(p.required_capabilities().contains(&DatalogFeature::Binding(
        datalog_structural_model::BindingKind::Add
    )));
    let json: Program = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
    let binary: Program = postcard::from_bytes(&postcard::to_allocvec(&p).unwrap()).unwrap();
    assert_eq!(p, json);
    assert_eq!(p, binary);
    reject_transport(&fold(
        r#"{"Add":[{"Term":{"Variable":"value"}},{"Term":{"Variable":"missing"}}]}"#,
    ));
}
#[test]
fn scalar_operands_remain_visible_to_structural_limits() {
    let quoted = r#"{"Term":{"TripleTerm":{"predicate":"quoted","terms":[{"Variable":"key"}]}}}"#;
    for p in [
        keyed("MinArgMaxAll", VALUE, quoted),
        keyed("MinArgMaxAll", quoted, KEY),
        fold(quoted),
    ] {
        p.validate().unwrap();
        let profile = DatalogProfile::new(p.required_capabilities(), EqualityMode::Default)
            .with_limits(ValidationLimits::standard().with_triple_term_nesting(0));
        assert!(p.validate_for(&profile).is_err());
    }
}
#[test]
fn direct_clocks_in_either_operand_keep_control_dependencies() {
    let constant = r#"{"Term":{"Constant":"fixed"}}"#;
    for p in [
        keyed("MinArgMaxAll", constant, r#""Now""#),
        keyed("MinArgMaxAll", r#""Now""#, constant),
        fold(r#""Now""#),
    ] {
        p.validate().unwrap();
        assert!(p.required_capabilities().contains(&DatalogFeature::Binding(
            datalog_structural_model::BindingKind::Now
        )));
        assert!(p.check_weak_acyclicity().unwrap().special_edges() >= 2);
    }
    assert_eq!(
        keyed("MinArgMaxAll", constant, constant)
            .check_weak_acyclicity()
            .unwrap()
            .special_edges(),
        0
    );
}
#[test]
fn ordinary_positive_rules_remain_valid() {
    let atom = Atom {
        predicate: PredicateSymbol::new("plain"),
        terms: vec![Term::Variable(VariableSymbol::new("x"))],
    };
    Program::try_new(vec![Rule::new(atom.clone(), vec![Literal::Positive(atom)])]).unwrap();
}
