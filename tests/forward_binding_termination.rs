//! Positive atoms bind a scope regardless of where its BIND literals appear.
mod support;

use datalog_structural_model::{
    AggregateBody, Aggregator, BindExpr, DatalogCapabilities, DatalogProfile, EqualityMode,
    Literal, ProfileCheckError, Program, Rule, VariableSymbol,
};
use support::build::{atom, constant, increment, var};

fn binding(name: &str, expr: BindExpr) -> Literal {
    Literal::Bind {
        var: VariableSymbol::new(name),
        expr,
    }
}

fn program(head: &str, body: Vec<Literal>) -> Program {
    Program::try_new(vec![Rule::new(atom(head, vec![var("out")]), body)]).unwrap()
}

fn assert_recursive(value: Program) {
    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
        assert!(
            value
                .check_weak_acyclicity_with_equality_mode(mode)
                .is_err(),
            "a later positive atom must feed the earlier binding under {mode:?}"
        );
        let profile = DatalogProfile::new(DatalogCapabilities::all_model_features(), mode);
        assert!(matches!(
            value.validate_for(&profile),
            Err(ProfileCheckError::TerminationUncertified(_))
        ));
    }
}

#[test]
fn binding_before_its_positive_source_cannot_hide_recursive_invention() {
    assert_recursive(program(
        "p",
        vec![
            increment("x", "out"),
            Literal::Positive(atom("p", vec![var("x")])),
        ],
    ));
}

#[test]
fn binding_aliases_before_the_positive_source_preserve_invention() {
    assert_recursive(program(
        "p",
        vec![
            increment("x", "next"),
            binding("out", BindExpr::Term(var("next"))),
            Literal::Positive(atom("p", vec![var("x")])),
        ],
    ));
}

#[test]
fn every_positive_source_is_retained_even_when_one_precedes_the_binding() {
    assert_recursive(program(
        "p",
        vec![
            Literal::Positive(atom("seed", vec![var("x")])),
            increment("x", "out"),
            Literal::Positive(atom("p", vec![var("x")])),
        ],
    ));
}

#[test]
fn acyclic_forward_bindings_retain_their_invention_depth() {
    let value = program(
        "q",
        vec![
            increment("x", "out"),
            Literal::Positive(atom("p", vec![var("x")])),
        ],
    );
    let certificate = value.check_weak_acyclicity().unwrap();
    assert_eq!(certificate.skolem_depth(), 1);
    assert_eq!(certificate.special_edges(), 1);
}

#[test]
fn aggregate_inner_forward_bindings_feed_exported_values() {
    for group_key in [false, true] {
        let aggregate =
            AggregateBody {
                result_var: VariableSymbol::new("fold"),
                computation: datalog_structural_model::AggregateComputation::Fold {
                    aggregator: Aggregator::CountAll,
                    input: datalog_structural_model::BindExpr::Term(
                        datalog_structural_model::Term::Variable(VariableSymbol::new(
                            if group_key { "x" } else { "generated" },
                        )),
                    ),
                },
                mode: datalog_structural_model::AggregateMode::Stable,
                grouping: {
                    let keys: Vec<datalog_structural_model::VariableSymbol> = if group_key {
                        vec![VariableSymbol::new("generated")]
                    } else {
                        vec![]
                    };
                    if keys.is_empty() {
                        datalog_structural_model::AggregateGrouping::Global {
                            empty: datalog_structural_model::EmptyGroupPolicy::Omit,
                        }
                    } else {
                        datalog_structural_model::AggregateGrouping::Keys(
                            datalog_structural_model::GroupKeys::try_new(keys).unwrap(),
                        )
                    }
                },
                inner_body: vec![
                    increment("x", "generated"),
                    Literal::Positive(atom("p", vec![var("x")])),
                ],
            };
        let value = program(
            "q",
            vec![
                Literal::Aggregate(aggregate),
                binding(
                    "out",
                    BindExpr::Term(var(if group_key { "generated" } else { "fold" })),
                ),
            ],
        );
        let certificate = value.check_weak_acyclicity().unwrap();
        assert_eq!(certificate.skolem_depth(), 1);
        assert_eq!(certificate.special_edges(), 1);
    }
}

#[test]
fn constant_bindings_before_recursive_guards_remain_finite() {
    let value = program(
        "p",
        vec![
            binding("out", BindExpr::Term(constant("fixed"))),
            Literal::Positive(atom("p", vec![var("x")])),
        ],
    );
    let certificate = value.check_weak_acyclicity().unwrap();
    assert_eq!(certificate.skolem_depth(), 0);
    assert_eq!(certificate.special_edges(), 0);
}
