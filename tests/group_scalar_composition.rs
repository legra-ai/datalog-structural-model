//! Every scalar descriptor retains its context in either shared result slot.
#[path = "support/scalar_catalogue.rs"]
mod scalar_catalogue;
mod support;
use datalog_structural_model::*;
use std::collections::BTreeSet;
use support::build::{atom, constant, existential, var};

fn fold(input: BindExpr) -> AggregateComputation {
    AggregateComputation::Fold {
        aggregator: Aggregator::SumAll,
        input,
    }
}
fn fixed() -> BindExpr {
    BindExpr::Term(constant("fixed"))
}
fn computations(input: &BindExpr) -> [AggregateComputation; 7] {
    // bounded: seven authored operand positions, never relation rows.
    let tuple = |position| AggregateComputation::CountTuple {
        multiplicity: AggregateMultiplicity::Distinct,
        // bounded: exactly three authored tuple operands.
        inputs: CountTuple::try_new(
            (0..3)
                .map(|i| {
                    if i == position {
                        input.clone()
                    } else {
                        fixed()
                    }
                })
                .collect(),
        )
        .unwrap(),
    };
    [
        fold(input.clone()),
        AggregateComputation::Keyed {
            aggregator: KeyedAggregator::MinArgMaxAll,
            value: input.clone(),
            key: fixed(),
        },
        AggregateComputation::Keyed {
            aggregator: KeyedAggregator::MaxArgMinDistinct,
            value: fixed(),
            key: input.clone(),
        },
        AggregateComputation::Percentile {
            aggregator: PercentileAggregator::ContinuousDistinct,
            input: input.clone(),
            percentile: Percentile::try_new("0.50000000000000000000000000000000000001").unwrap(),
        },
        tuple(0),
        tuple(1),
        tuple(2),
    ]
}
fn group(
    computation: AggregateComputation,
    position: usize,
    grouping: AggregateGrouping,
    stable_first: bool,
) -> AggregateBody {
    // bounded: exactly two authored result bindings.
    let bindings = (0..2)
        .map(|index| AggregateBinding {
            result_var: VariableSymbol::new(if index == 0 { "a" } else { "b" }),
            computation: if index == position {
                computation.clone()
            } else {
                fold(BindExpr::Term(var("x")))
            },
            mode: if (index == 0) == stable_first {
                AggregateMode::Stable
            } else {
                AggregateMode::Relaxed
            },
        })
        .collect();
    AggregateBody {
        bindings,
        grouping,
        inner_body: vec![Literal::Positive(atom("rows", vec![var("x"), var("y")]))],
    }
}
fn global() -> AggregateGrouping {
    AggregateGrouping::Global {
        empty: EmptyGroupPolicy::Omit,
    }
}
fn program(body: AggregateBody, exports: Vec<Term>) -> Program {
    Program::try_new(vec![Rule::new(
        atom("output", exports),
        vec![Literal::Aggregate(body)],
    )])
    .unwrap()
}
fn verify(program: &Program) {
    program
        .validate_for(&DatalogProfile::new(
            program.required_capabilities(),
            EqualityMode::Default,
        ))
        .unwrap();
    let json: Program = serde_json::from_str(&serde_json::to_string(program).unwrap()).unwrap();
    let binary: Program = postcard::from_bytes(&postcard::to_allocvec(program).unwrap()).unwrap();
    assert_eq!(program, &json);
    assert_eq!(program, &binary);
    assert_eq!(program.digest(), binary.digest());
    assert_eq!(
        program.required_capabilities(),
        binary.required_capabilities()
    );
    assert_eq!(
        program.check_weak_acyclicity(),
        binary.check_weak_acyclicity()
    );
}
#[test]
fn all_scalar_descriptors_round_trip_in_every_shared_operand_and_result_slot() {
    // bounded: the fixed 124-kind authored model vocabulary.
    let mut seen = BTreeSet::new();
    for expression in scalar_catalogue::cases() {
        seen.insert(expression.kind());
        for computation in computations(&expression) {
            for position in 0..2 {
                for stable_first in [false, true] {
                    for grouping in [
                        global(),
                        AggregateGrouping::Global {
                            empty: EmptyGroupPolicy::Emit,
                        },
                        AggregateGrouping::Keys(
                            GroupKeys::try_new(vec![VariableSymbol::new("x")]).unwrap(),
                        ),
                    ] {
                        let p = program(
                            group(computation.clone(), position, grouping, stable_first),
                            vec![var("a"), var("b")],
                        );
                        assert!(
                            p.required_capabilities()
                                .contains(&DatalogFeature::Binding(expression.kind()))
                        );
                        verify(&p);
                    }
                }
            }
        }
    }
    assert_eq!(seen, BindingKind::ALL.iter().copied().collect());
}
#[test]
fn unused_generated_results_do_not_taint_other_shared_result_origins() {
    for generator in [
        BindExpr::Now,
        BindExpr::Rand,
        BindExpr::Uuid,
        BindExpr::StrUuid,
        BindExpr::FreshBNode,
    ] {
        for computation in computations(&generator) {
            for position in 0..2 {
                let body = group(computation.clone(), position, global(), true);
                let generated = if position == 0 { "a" } else { "b" };
                let copied = if position == 0 { "b" } else { "a" };
                for (selected, edges) in [(copied, 1), (generated, 2)] {
                    let p = program(body.clone(), vec![var(selected)]);
                    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
                        assert_eq!(
                            p.check_weak_acyclicity_with_equality_mode(mode)
                                .unwrap()
                                .special_edges(),
                            edges
                        );
                    }
                    verify(&p);
                }
            }
        }
    }
}
#[test]
fn existential_frontiers_follow_only_the_selected_shared_result() {
    for generator in [
        BindExpr::Now,
        BindExpr::Rand,
        BindExpr::Uuid,
        BindExpr::StrUuid,
        BindExpr::FreshBNode,
    ] {
        for position in 0..2 {
            let mut body = group(fold(generator.clone()), position, global(), true);
            body.bindings[1 - position].computation = fold(fixed());
            body.inner_body = vec![Literal::Positive(atom("cycle", vec![var("x"), var("y")]))];
            let generated = if position == 0 { "a" } else { "b" };
            let fixed = if position == 0 { "b" } else { "a" };
            for (selected, cyclic) in [(fixed, false), (generated, true)] {
                // Standalone WA analysis is intentional: recursive aggregation
                // is unstratifiable and is never claimed as an admitted profile.
                let p = Program {
                    rules: vec![Rule::new(
                        existential(
                            &["w"],
                            vec![
                                atom("cycle", vec![var("w"), constant("right")]),
                                atom("observed", vec![var(selected)]),
                            ],
                        ),
                        vec![Literal::Aggregate(body.clone())],
                    )],
                };
                assert!(p.stratify().is_err());
                for mode in [EqualityMode::Default, EqualityMode::SameAs] {
                    let result = p.check_weak_acyclicity_with_equality_mode(mode);
                    if cyclic {
                        assert_eq!(result.unwrap_err().edge().kind, InventionKind::Existential);
                    } else {
                        assert_eq!(result.unwrap().special_edges(), 0);
                    }
                }
            }
        }
    }
}
