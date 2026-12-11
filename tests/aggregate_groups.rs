//! Shared aggregate grouping contexts and per-result modes.

use datalog_structural_model::{
    AggregateBody, Atom, Literal, PredicateSymbol, Program, Rule, Term, VariableSymbol,
};
const INPUT: &str = r#"[{"Positive":{"predicate":"rows","terms":[{"Variable":"x"}]}}]"#;
const MIN: &str = r#"{"Fold":{"aggregator":"MinAll","input":{"Term":{"Variable":"x"}}}}"#;
const MAX: &str = r#"{"Fold":{"aggregator":"MaxAll","input":{"Term":{"Variable":"x"}}}}"#;
fn binding(var: &str, computation: &str, mode: &str) -> String {
    format!(r#"{{"result_var":"{var}","computation":{computation},"mode":"{mode}"}}"#)
}
fn group(bindings: &str, grouping: &str) -> String {
    format!(r#"{{"bindings":[{bindings}],"grouping":{grouping},"inner_body":{INPUT}}}"#)
}
fn validate(wire: &str, exports: &[&str]) -> Program {
    let body: AggregateBody =
        serde_json::from_str(wire).expect("group context is not representable");
    // bounded: at most two authored output variables in these finite fixtures.
    let terms = exports
        .iter()
        .map(|name| Term::Variable(VariableSymbol::new(*name)))
        .collect();
    let p = Program::try_new(vec![Rule::new(
        Atom {
            predicate: PredicateSymbol::new("result"),
            terms,
        },
        vec![Literal::Aggregate(body)],
    )])
    .unwrap();
    let loaded: Program = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
    assert_eq!(loaded, p);
    p
}
#[test]
fn multiple_results_share_one_inner_scope() {
    let outputs = binding("lo", MIN, "Stable") + "," + &binding("hi", MAX, "Stable");
    validate(
        &group(&outputs, r#"{"Global":{"empty":"Omit"}}"#),
        &["lo", "hi"],
    );
}
#[test]
fn result_bindings_have_independent_modes() {
    let outputs = binding("lo", MIN, "Stable") + "," + &binding("hi", MAX, "Relaxed");
    validate(
        &group(&outputs, r#"{"Global":{"empty":"Omit"}}"#),
        &["lo", "hi"],
    );
}
#[test]
fn keyed_group_projection_can_have_no_result_bindings() {
    validate(&group("", r#"{"Keys":["x"]}"#), &["x"]);
}
#[test]
fn global_group_projection_can_have_no_result_bindings() {
    validate(&group("", r#"{"Global":{"empty":"Emit"}}"#), &[]);
}
#[test]
fn legacy_single_result_shape_is_rejected() {
    let wire = format!(
        r#"{{"result_var":"lo","computation":{MIN},"mode":"Stable","grouping":{{"Global":{{"empty":"Omit"}}}},"inner_body":{INPUT}}}"#
    );
    assert!(serde_json::from_str::<AggregateBody>(&wire).is_err());
}
#[test]
fn one_result_uses_the_same_group_representation() {
    validate(
        &group(
            &binding("lo", MIN, "Stable"),
            r#"{"Global":{"empty":"Omit"}}"#,
        ),
        &["lo"],
    );
}
