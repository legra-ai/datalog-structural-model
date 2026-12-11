//! Aggregate operands preserve their scope and authored scalar context.
use datalog_structural_model::{
    AggregateBody, AggregateComputation, Aggregator, Atom, BindExpr, DatalogCapabilities,
    DatalogFeature, DatalogProfile, EqualityMode, KeyedAggregator, Literal, PredicateSymbol,
    Program, Rule, Term, ValidationLimits, VariableSymbol,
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
        r#"{{"result_var":"out","computation":{computation},"mode":"Stable","grouping":{{"Global":{{"empty":"Omit"}}}},"inner_body":[{{"Positive":{{"predicate":"rows","terms":[{{"Variable":"value"}},{{"Variable":"key"}}]}}}}]}}"#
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
        .with(DatalogFeature::AggregateMode(
            datalog_structural_model::AggregateMode::Stable,
        ))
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

#[test]
fn paired_operation_tags_and_v3_digest_vectors_are_frozen() {
    let cases = [
        (
            "MinArgMinAll",
            "3fa1ad1bf0d86639636ad390e904c9ed07f0161860d7f8dfc8393e77669a71fe",
        ),
        (
            "MinArgMinDistinct",
            "f03563dc201e1ea5cf23d2c1d36a5b716cea338dc79671bd439ce56a1791c133",
        ),
        (
            "MaxArgMinAll",
            "c10c8b7896fa1fc8d2b6d16a2589cb365b3544cee8ab9dadbd5dca80bf4ef57e",
        ),
        (
            "MaxArgMinDistinct",
            "24f97298c976a701c17eeb2032be9acf1188e1d40a12967799d8e4332226db09",
        ),
        (
            "MinArgMaxAll",
            "b78d6590eb2baee8072513c8eca9501dd1482b55b27d3725f9b62b24be8e58ed",
        ),
        (
            "MinArgMaxDistinct",
            "7875fb5edb83af4ff46d202caa4393f8e156d37616791be54a29476751b5b5ee",
        ),
        (
            "MaxArgMaxAll",
            "ddf3638ba426ced98c5a69bc52b2b434f5fa5c0ba265ffaee6812f2f1485daf7",
        ),
        (
            "MaxArgMaxDistinct",
            "b280bf2b416284c2c81a79261aed85ebe5f70cd9fe43a0adb4c902d8e0a1e186",
        ),
    ];
    assert_eq!(KeyedAggregator::ALL.len(), cases.len());
    for (tag, (name, expected)) in cases.into_iter().enumerate() {
        let operator: KeyedAggregator = serde_json::from_str(&format!("\"{name}\"")).unwrap();
        assert_eq!(KeyedAggregator::ALL[tag], operator);
        assert_eq!(
            KeyedAggregator::new(operator.function(), operator.multiplicity()),
            operator
        );
        assert_eq!(
            postcard::to_allocvec(&operator).unwrap(),
            [u8::try_from(tag).unwrap()]
        );
        assert_eq!(
            postcard::to_allocvec(&DatalogFeature::KeyedAggregate(operator)).unwrap(),
            [10, u8::try_from(tag).unwrap()]
        );
        assert_eq!(keyed(name, VALUE, KEY).digest().to_string(), expected);
        assert!(
            DatalogCapabilities::all_model_features()
                .contains(&DatalogFeature::KeyedAggregate(operator))
        );
    }
    assert!(postcard::from_bytes::<KeyedAggregator>(&[8]).is_err());
    assert!(serde_json::from_str::<KeyedAggregator>("\"MinArgMax\"").is_err());
    assert_eq!(
        fold(r#"{"Add":[{"Term":{"Variable":"value"}},{"Term":{"Variable":"key"}}]}"#)
            .digest()
            .to_string(),
        "97c1f4b0c7aada64311eb8cd6b4e24b95724b2fa61bbf33caa94250273128771"
    );
}

#[test]
fn scalar_fold_dependency_analysis_matches_an_explicit_inner_binding() {
    for expression in [
        r#"{"Add":[{"Term":{"Variable":"value"}},{"Term":{"Variable":"key"}}]}"#,
        r#""Now""#,
        r#"{"Coalesce":[{"Term":{"Variable":"value"}},"Now"]}"#,
    ] {
        let direct = fold(expression);
        let mut lowered = direct.clone();
        let Literal::Aggregate(body) = &mut lowered.rules[0].body[0] else {
            panic!("aggregate")
        };
        let AggregateComputation::Fold { input, .. } = &mut body.computation else {
            panic!("fold")
        };
        let alias = VariableSymbol::new("local_projection");
        let expression = std::mem::replace(input, BindExpr::Term(Term::Variable(alias.clone())));
        body.inner_body.push(Literal::Bind {
            var: alias,
            expr: expression,
        });
        direct.validate().unwrap();
        lowered.validate().unwrap();
        assert_eq!(
            direct.check_weak_acyclicity().unwrap(),
            lowered.check_weak_acyclicity().unwrap()
        );
    }
}

#[test]
fn replaced_variable_only_json_shape_is_rejected() {
    let legacy = r#"{"result_var":"out","aggregator":"SumAll","input_var":"value","group_by":[],"inner_body":[]}"#;
    assert!(serde_json::from_str::<AggregateBody>(legacy).is_err());
}

#[test]
fn paired_dependency_analysis_contains_origins_from_both_operands() {
    for (value, key) in [(VALUE, KEY), (VALUE, r#""Now""#), (r#""Now""#, KEY)] {
        let paired = keyed("MinArgMaxAll", value, key);
        let combined = fold(&format!(r#"{{"Concat":[{value},{key}]}}"#));
        // This compares conservative source graphs, not the operations' value semantics.
        assert_eq!(
            paired.check_weak_acyclicity().unwrap(),
            combined.check_weak_acyclicity().unwrap()
        );
    }
}
