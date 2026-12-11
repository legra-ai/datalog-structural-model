//! Cross-result scope, capability and context boundaries of aggregate groups.
use datalog_structural_model::*;
const X: &str = r#"{"Term":{"Variable":"x"}}"#;
const MIN: &str = r#"{"Fold":{"aggregator":"MinAll","input":{"Term":{"Variable":"x"}}}}"#;
fn binding(var: &str, computation: &str, mode: &str) -> String {
    format!(r#"{{"result_var":"{var}","computation":{computation},"mode":"{mode}"}}"#)
}
fn raw(bindings: &str, grouping: &str, exports: &[&str]) -> Program {
    let body: AggregateBody = serde_json::from_str(&format!(r#"{{"bindings":[{bindings}],"grouping":{grouping},"inner_body":[{{"Positive":{{"predicate":"rows","terms":[{{"Variable":"x"}}]}}}}]}}"#)).unwrap();
    // bounded: authored outputs in these finite, at-most-two-binding fixtures.
    let terms = exports
        .iter()
        .map(|v| Term::Variable(VariableSymbol::new(*v)))
        .collect();
    Program {
        rules: vec![Rule::new(
            Atom {
                predicate: PredicateSymbol::new("result"),
                terms,
            },
            vec![Literal::Aggregate(body)],
        )],
    }
}
fn verify(p: &Program) {
    p.validate().unwrap();
    p.validate_for(&DatalogProfile::new(
        p.required_capabilities(),
        EqualityMode::Default,
    ))
    .unwrap();
    let json: Program = serde_json::from_str(&serde_json::to_string(p).unwrap()).unwrap();
    let binary: Program = postcard::from_bytes(&postcard::to_allocvec(p).unwrap()).unwrap();
    assert_eq!(*p, json);
    assert_eq!(*p, binary);
    assert_eq!(p.digest(), binary.digest());
}
fn rejected(p: &Program) {
    assert!(matches!(
        p.validate(),
        Err(ProgramValidationError::UnsafeAggregate { .. })
    ));
    assert!(serde_json::from_str::<Program>(&serde_json::to_string(p).unwrap()).is_err());
    assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(p).unwrap()).is_err());
}
#[test]
fn zero_results_require_grouping_support_without_dummy_function_or_mode() {
    assert_eq!(
        postcard::to_allocvec(&DatalogFeature::AggregateGroups).unwrap(),
        [16]
    );
    let p = raw("", r#"{"Keys":["x"]}"#, &["x"]);
    verify(&p);
    assert_eq!(
        p.required_capabilities(),
        DatalogCapabilities::positive().with(DatalogFeature::AggregateGroups)
    );
    assert!(matches!(
        p.validate_for(&DatalogProfile::new(
            DatalogCapabilities::positive(),
            EqualityMode::Default
        )),
        Err(ProfileCheckError::Unsupported(_))
    ));
    let p = raw("", r#"{"Global":{"empty":"Emit"}}"#, &[]);
    verify(&p);
    assert_eq!(
        p.required_capabilities(),
        DatalogCapabilities::positive()
            .with(DatalogFeature::AggregateGroups)
            .with(DatalogFeature::EmptyGlobalGroup)
    );
}
#[test]
fn per_result_modes_are_all_required() {
    let text = binding("a", MIN, "Stable") + "," + &binding("b", MIN, "Relaxed");
    let p = raw(&text, r#"{"Global":{"empty":"Omit"}}"#, &["a", "b"]);
    verify(&p);
    for mode in [AggregateMode::Stable, AggregateMode::Relaxed] {
        let missing = DatalogFeature::AggregateMode(mode);
        // bounded: the finite authored feature catalogue, excluding one mode.
        let supported = DatalogCapabilities::all_model_features();
        let supported = supported
            .iter()
            .filter(|f| **f != missing)
            .fold(DatalogCapabilities::positive(), |set, f| set.with(*f));
        match p.validate_for(&DatalogProfile::new(supported, EqualityMode::Default)) {
            Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
                error.missing(),
                &DatalogCapabilities::positive().with(missing)
            ),
            other => panic!("missing result mode {other:?}"),
        }
    }
}
#[test]
fn duplicate_targets_and_group_key_aliases_are_rejected() {
    let duplicate = binding("a", MIN, "Stable") + "," + &binding("a", MIN, "Relaxed");
    rejected(&raw(&duplicate, r#"{"Global":{"empty":"Omit"}}"#, &["a"]));
    rejected(&raw(
        &binding("x", MIN, "Stable"),
        r#"{"Keys":["x"]}"#,
        &["x"],
    ));
}
#[test]
fn another_result_does_not_supply_an_inner_computation_input() {
    let other = r#"{"Fold":{"aggregator":"MaxAll","input":{"Term":{"Variable":"a"}}}}"#;
    let text = binding("a", MIN, "Stable") + "," + &binding("b", other, "Stable");
    rejected(&raw(&text, r#"{"Global":{"empty":"Omit"}}"#, &["a", "b"]));
}
#[test]
fn outer_bindings_do_not_supply_inputs_in_later_results() {
    let ghost = r#"{"Fold":{"aggregator":"MaxAll","input":{"Term":{"Variable":"outer"}}}}"#;
    let text = binding("a", MIN, "Stable") + "," + &binding("b", ghost, "Stable");
    let mut p = raw(&text, r#"{"Global":{"empty":"Omit"}}"#, &["a", "b"]);
    p.rules[0].body.insert(
        0,
        Literal::Positive(Atom {
            predicate: PredicateSymbol::new("outside"),
            terms: vec![Term::Variable(VariableSymbol::new("outer"))],
        }),
    );
    rejected(&p);
}
#[test]
fn later_targets_cannot_alias_outer_exports() {
    let text = binding("a", MIN, "Stable") + "," + &binding("b", MIN, "Stable");
    let mut p = raw(&text, r#"{"Global":{"empty":"Omit"}}"#, &["a", "b"]);
    p.rules[0].body.insert(
        0,
        Literal::Positive(Atom {
            predicate: PredicateSymbol::new("outside"),
            terms: vec![Term::Variable(VariableSymbol::new("b"))],
        }),
    );
    rejected(&p);
}
#[test]
fn each_mode_and_binding_order_is_part_of_identity() {
    let a = binding("a", MIN, "Stable");
    let b = binding("b", MIN, "Relaxed");
    let p = raw(
        &(a.clone() + "," + &b),
        r#"{"Global":{"empty":"Omit"}}"#,
        &["a", "b"],
    );
    let q = raw(
        &(b + "," + &a),
        r#"{"Global":{"empty":"Omit"}}"#,
        &["a", "b"],
    );
    let r = raw(
        &(a + "," + &binding("b", MIN, "Stable")),
        r#"{"Global":{"empty":"Omit"}}"#,
        &["a", "b"],
    );
    verify(&p);
    verify(&q);
    verify(&r);
    assert_ne!(p.digest(), q.digest());
    assert_ne!(p.digest(), r.digest());
}
#[test]
fn empty_result_groups_are_still_forbidden_under_same_as() {
    let p = raw("", r#"{"Keys":["x"]}"#, &["x"]);
    assert!(matches!(
        p.validate_for(&DatalogProfile::new(
            p.required_capabilities(),
            EqualityMode::SameAs
        )),
        Err(ProfileCheckError::InvalidProgram(
            ProgramValidationError::AggregationUnderEqualityMode { .. }
        ))
    ));
}
#[test]
fn group_projection_retains_strict_dependency_edges() {
    let mut p = raw("", r#"{"Keys":["x"]}"#, &["x"]);
    let RuleHead::Atom(head) = &mut p.rules[0].head else {
        panic!("head")
    };
    head.predicate = PredicateSymbol::new("rows");
    assert!(matches!(
        p.validate(),
        Err(ProgramValidationError::UnstratifiableCycle(_))
    ));
}
#[test]
fn unused_clock_result_does_not_taint_a_group_key() {
    let clock = r#"{"Fold":{"aggregator":"MinAll","input":"Now"}}"#;
    let text = binding("a", clock, "Stable") + "," + &binding("b", MIN, "Stable");
    let mut p = raw(&text, r#"{"Keys":["x"]}"#, &["x"]);
    let RuleHead::Atom(head) = &mut p.rules[0].head else {
        panic!("head")
    };
    head.predicate = PredicateSymbol::new("rows");
    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
        assert_eq!(
            p.check_weak_acyclicity_with_equality_mode(mode)
                .unwrap()
                .special_edges(),
            0
        );
    }
    let RuleHead::Atom(head) = &mut p.rules[0].head else {
        panic!("head")
    };
    head.terms[0] = Term::Variable(VariableSymbol::new("a"));
    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
        assert!(p.check_weak_acyclicity_with_equality_mode(mode).is_err());
    }
}
#[test]
fn later_binding_term_faults_have_a_shared_ordered_ordinal() {
    let bad = r#"{"Fold":{"aggregator":"MinAll","input":{"Add":[{"Term":{"Constant":"0"}},{"Term":{"Skolem":{"name":"mint","args":[{"Constant":"invalid"}]}}}]}}}"#;
    let text = binding("a", MIN, "Stable") + "," + &binding("b", bad, "Stable");
    let p = raw(&text, r#"{"Global":{"empty":"Omit"}}"#, &["a", "b"]);
    assert_eq!(
        p.validate(),
        Err(ProgramValidationError::SkolemInBodyAtom {
            rule: RuleIndex::new(0),
            literal: LiteralPath::top(LiteralIndex::new(0)),
            term: TermPath::new(TermRoot::ExpressionTerm(ExpressionTermIndex::new(2)))
        })
    );
    assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
    assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
}
#[test]
fn valid_opaque_and_fallible_inputs_are_not_hoisted_out_of_the_group() {
    let comp = format!(
        r#"{{"Fold":{{"aggregator":"MinAll","input":{{"Coalesce":[{{"Term":{{"Constant":"opaque λ"}}}},{{"Coalesce":[]}},{}]}}}}}}"#,
        X
    );
    let p = raw(
        &binding("a", &comp, "Stable"),
        r#"{"Global":{"empty":"Emit"}}"#,
        &["a"],
    );
    verify(&p);
    assert_eq!(p.rules[0].body.len(), 1);
}

#[test]
fn malformed_binding_entries_and_implicit_group_shapes_are_rejected() {
    for body in [
        r#"{"grouping":{"Global":{"empty":"Emit"}},"inner_body":[]}"#,
        r#"{"bindings":null,"grouping":{"Global":{"empty":"Emit"}},"inner_body":[]}"#,
        r#"{"bindings":[],"mode":"Stable","grouping":{"Global":{"empty":"Emit"}},"inner_body":[]}"#,
    ] {
        assert!(serde_json::from_str::<AggregateBody>(body).is_err());
    }
    let valid = binding("a", MIN, "Stable");
    for field in [
        r#""result_var":"a","#.to_owned(),
        format!(r#""computation":{MIN},"#),
        r#","mode":"Stable""#.to_owned(),
    ] {
        let bad = valid.replace(&field, "");
        assert_ne!(bad, valid);
        assert!(serde_json::from_str::<AggregateBinding>(&bad).is_err());
    }
    assert!(serde_json::from_str::<AggregateBinding>(&binding("a", MIN, "Implicit")).is_err());
    let extra = valid.replacen('{', r#"{"discardedMeaning":true,"#, 1);
    assert!(serde_json::from_str::<AggregateBinding>(&extra).is_err());
}
