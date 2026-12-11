//! Aggregate output bindings must not overwrite their grouping keys.

use datalog_structural_model::{
    AggregateBody, Aggregator, Atom, Literal, LiteralIndex, LiteralPath, PredicateSymbol, Program,
    ProgramValidationError, Rule, RuleIndex, Term, VariableSymbol,
};
use serde::{Deserialize, Serialize};

fn variable(name: &str) -> Term {
    Term::Variable(VariableSymbol::new(name))
}

fn program(result: &str) -> Program {
    Program {
        rules: vec![Rule::new(
            Atom {
                predicate: PredicateSymbol::new("total"),
                terms: vec![variable("dept"), variable(result)],
            },
            vec![Literal::Aggregate(AggregateBody {
                bindings: vec![datalog_structural_model::AggregateBinding {
                    result_var: VariableSymbol::new(result),
                    computation: datalog_structural_model::AggregateComputation::Fold {
                        aggregator: Aggregator::CountDistinct,
                        input: datalog_structural_model::BindExpr::Term(
                            datalog_structural_model::Term::Variable(VariableSymbol::new("amount")),
                        ),
                    },
                    mode: datalog_structural_model::AggregateMode::Stable,
                }],
                grouping: datalog_structural_model::AggregateGrouping::Keys(
                    datalog_structural_model::GroupKeys::try_new(vec![VariableSymbol::new("dept")])
                        .unwrap(),
                ),
                inner_body: vec![Literal::Positive(Atom {
                    predicate: PredicateSymbol::new("salary"),
                    terms: vec![variable("dept"), variable("amount")],
                })],
            })],
        )],
    }
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Envelope {
    program: Program,
}

#[test]
fn aggregate_result_cannot_replace_its_own_grouping_key() {
    let error = program("dept").validate().unwrap_err();
    let ProgramValidationError::UnsafeAggregate {
        rule,
        literal,
        variables,
    } = error
    else {
        panic!("expected UnsafeAggregate, got {error:?}");
    };
    assert_eq!(rule, RuleIndex::new(0));
    assert_eq!(literal, LiteralPath::top(LiteralIndex::new(0)));
    assert_eq!(variables, vec![VariableSymbol::new("dept")]);
}

#[test]
fn nested_json_rejects_result_group_key_collision() {
    let json = serde_json::to_string(&Envelope {
        program: program("dept"),
    })
    .unwrap();
    assert!(serde_json::from_str::<Envelope>(&json).is_err());
}

#[test]
fn nested_postcard_rejects_result_group_key_collision() {
    let bytes = postcard::to_allocvec(&Envelope {
        program: program("dept"),
    })
    .unwrap();
    assert!(postcard::from_bytes::<Envelope>(&bytes).is_err());
}

#[test]
fn aggregate_result_can_shadow_an_inner_only_input() {
    let expected = Envelope {
        program: program("amount"),
    };
    expected.program.validate().unwrap();
    let json = serde_json::to_string(&expected).unwrap();
    assert_eq!(serde_json::from_str::<Envelope>(&json).unwrap(), expected);
    let bytes = postcard::to_allocvec(&expected).unwrap();
    assert_eq!(postcard::from_bytes::<Envelope>(&bytes).unwrap(), expected);
}
