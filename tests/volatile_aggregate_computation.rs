//! Aggregate operands retain per-invocation controls from every inner input slot.
use datalog_structural_model::{
    AggregateBody, AggregateComputation, Aggregator, Atom, BindExpr, BuiltinFilter, ConstantSymbol,
    KeyedAggregator, Literal, PredicateSymbol, Program, Rule, Term, VariableSymbol,
};

const GENERATORS: [&str; 4] = ["Rand", "Uuid", "StrUuid", "FreshBNode"];
fn var(name: &str) -> Term {
    Term::Variable(VariableSymbol::new(name))
}
fn generated(name: &str) -> BindExpr {
    serde_json::from_str(&format!("\"{name}\"")).unwrap()
}
fn fixed() -> BindExpr {
    BindExpr::Term(Term::Constant(ConstantSymbol::new("fixed")))
}
fn program(computation: AggregateComputation, unused: Option<BindExpr>) -> Program {
    let mut inner = vec![Literal::Positive(Atom {
        predicate: PredicateSymbol::new("rows"),
        terms: vec![var("x"), var("y")],
    })];
    if let Some(expr) = unused {
        inner.push(Literal::Bind {
            var: VariableSymbol::new("unused"),
            expr,
        });
    }
    Program::try_new(vec![Rule::new(
        Atom {
            predicate: PredicateSymbol::new("out"),
            terms: vec![var("out")],
        },
        vec![Literal::Aggregate(AggregateBody {
            bindings: vec![datalog_structural_model::AggregateBinding {
                result_var: VariableSymbol::new("out"),
                computation,
                mode: datalog_structural_model::AggregateMode::Stable,
            }],
            grouping: datalog_structural_model::AggregateGrouping::Global {
                empty: datalog_structural_model::EmptyGroupPolicy::Omit,
            },
            inner_body: inner,
        })],
    )])
    .unwrap()
}
fn fold(input: BindExpr) -> AggregateComputation {
    AggregateComputation::Fold {
        aggregator: Aggregator::SumAll,
        input,
    }
}
fn assert_controls(program: &Program, expected: usize) {
    let certificate = program.check_weak_acyclicity().unwrap();
    assert_eq!(certificate.special_edges(), expected);
    let json: Program = serde_json::from_str(&serde_json::to_string(program).unwrap()).unwrap();
    let binary: Program = postcard::from_bytes(&postcard::to_allocvec(program).unwrap()).unwrap();
    assert_eq!(&json, program);
    assert_eq!(&binary, program);
    assert_eq!(certificate, json.check_weak_acyclicity().unwrap());
    assert_eq!(certificate, binary.check_weak_acyclicity().unwrap());
    assert_eq!(program.digest(), binary.digest());
}

#[test]
fn direct_fold_generation_uses_both_invocation_control_slots() {
    for name in GENERATORS {
        assert_controls(&program(fold(generated(name)), None), 2);
    }
}

#[test]
fn keyed_generation_uses_slots_absent_from_the_value_and_key_variables() {
    for name in GENERATORS {
        // The first case also retains one aggregate data-origin edge from x.
        for (value, key, edges) in [
            (generated(name), BindExpr::Term(var("x")), 3),
            (fixed(), generated(name), 2),
        ] {
            assert_controls(
                &program(
                    AggregateComputation::Keyed {
                        aggregator: KeyedAggregator::MinArgMaxAll,
                        value,
                        key,
                    },
                    None,
                ),
                edges,
            );
        }
    }
}

#[test]
fn nested_operand_generation_is_not_replaced_by_an_empty_variable_set() {
    for name in GENERATORS {
        let expr = generated(name);
        for input in [
            BindExpr::Coalesce(vec![expr.clone(), fixed()]),
            BindExpr::If {
                condition: Box::new(fixed()),
                then_branch: Box::new(expr.clone()),
                else_branch: Box::new(fixed()),
            },
            BindExpr::Boolean(Box::new(BuiltinFilter::SameTerm(expr, fixed()))),
        ] {
            assert_controls(&program(fold(input), None), 2);
        }
    }
}

#[test]
fn an_unused_inner_generator_does_not_add_a_result_control_edge() {
    for name in GENERATORS {
        assert_controls(
            &program(fold(BindExpr::Term(var("x"))), Some(generated(name))),
            1,
        );
    }
}
