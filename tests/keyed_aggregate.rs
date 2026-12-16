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
        r#"{{"bindings":[{{"result_var":"out","computation":{computation},"mode":"Stable"}}],"grouping":{{"Global":{{"empty":"Omit"}}}},"inner_body":[{{"Positive":{{"predicate":"rows","terms":[{{"Variable":"value"}},{{"Variable":"key"}}]}}}}]}}"#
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
        .with(DatalogFeature::AggregateGroups)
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
fn paired_operation_tags_and_v4_digest_vectors_are_frozen() {
    let cases = [
        (
            "MinArgMinAll",
            "42154b9faa9bea8dfbafa7bfed4a0a7ec165cbd5589835782a37926c20f3367c",
        ),
        (
            "MinArgMinDistinct",
            "048ce398141c3bd60a87e52127f955076567883aa4c5557f33ae2323f2efabac",
        ),
        (
            "MaxArgMinAll",
            "4e26e474161d827fa88a04867da7a524f5df266db6400cd005cf1f54ea69d32c",
        ),
        (
            "MaxArgMinDistinct",
            "aa1e31ef8f5c0030f226e3271d26b2ed37d0e5c1eba827486743da77b206ba2d",
        ),
        (
            "MinArgMaxAll",
            "0919509ec27dc5bce317d30991155baf1be6133bc3a3c9bad625a321d611f072",
        ),
        (
            "MinArgMaxDistinct",
            "f3b65c27d490ef87f21a187456c5d52713e231a94228c77ea36abdb18513a996",
        ),
        (
            "MaxArgMaxAll",
            "2cbc3a50901b66c1e574dde9e3b660b3cff56f895cec49a6c668c1b32debbf1e",
        ),
        (
            "MaxArgMaxDistinct",
            "14521f339733de467e1546bee72115808fcbdb84624b1fb3170e67359bf9dca5",
        ),
    ];
    assert_eq!(cases.len(), 8);
    assert_eq!(KeyedAggregator::ALL.len(), 12);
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
    assert!(postcard::from_bytes::<KeyedAggregator>(&[12]).is_err());
    assert!(serde_json::from_str::<KeyedAggregator>("\"MinArgMax\"").is_err());
    assert_eq!(
        fold(r#"{"Add":[{"Term":{"Variable":"value"}},{"Term":{"Variable":"key"}}]}"#)
            .digest()
            .to_string(),
        "9ad98a1167007ecd7b621be9500c2fa346a6443fa496346041b30acae7a5c00f"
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
        let AggregateComputation::Fold { input, .. } = &mut body.bindings[0].computation else {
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
