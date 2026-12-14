// Shared authored syntax fixtures for constructor and ownership regressions.
use datalog_structural_model::{
    AggregateBinding, AggregateBody, AggregateComputation, AggregateGrouping, AggregateMode,
    Aggregator, Atom, BindExpr, BuiltinFilter, ConstantSymbol, EmptyGroupPolicy,
    GeographicDistance, Literal, PredicateSymbol, Program, Rule, TemporalConstructor, Term,
    TimezoneAdjustment, VariableSymbol,
};

fn atom(terms: Vec<Term>) -> Atom {
    Atom {
        predicate: PredicateSymbol::new("fixture"),
        terms,
    }
}
fn aggregate(inner_body: Vec<Literal>) -> AggregateBody {
    AggregateBody {
        bindings: vec![],
        grouping: AggregateGrouping::Global {
            empty: EmptyGroupPolicy::Emit,
        },
        inner_body,
    }
}
fn fixture(shape: &str, depth: usize, sentinel: ConstantSymbol) -> Program {
    let sentinel = Term::Constant(sentinel);
    let literal = match shape {
        "aggregate" => {
            let mut literal = Literal::Positive(atom(vec![sentinel]));
            for _ in 0..depth {
                literal = Literal::Aggregate(aggregate(vec![literal]));
            }
            literal
        }
        "head" => {
            let mut term = sentinel;
            for _ in 0..depth {
                term = Term::TripleTerm(Box::new(atom(vec![term])));
            }
            return Program {
                rules: vec![Rule::new(
                    atom(vec![Term::Skolem {
                        name: ConstantSymbol::new("invalid-nested-argument"),
                        args: vec![term],
                    }]),
                    vec![],
                )],
            };
        }
        "filter" => {
            let mut filter = BuiltinFilter::Eq(
                Term::Variable(VariableSymbol::new("missing")),
                sentinel,
            );
            for _ in 0..depth {
                filter = BuiltinFilter::Not(Box::new(filter));
            }
            Literal::Filter(filter)
        }
        _ => {
            let mut expr = if shape == "accepted-scalar" {
                BindExpr::Term(sentinel)
            } else {
                BindExpr::Concat(vec![
                    BindExpr::Term(Term::Variable(VariableSymbol::new("missing"))),
                    BindExpr::Term(sentinel),
                ])
            };
            for _ in 0..depth {
                expr = match shape {
                    "scalar" | "accepted-scalar" | "aggregate-input" => {
                        BindExpr::Pos(Box::new(expr))
                    }
                    "boolean" => BindExpr::Boolean(Box::new(BuiltinFilter::Bound(expr))),
                    "timezone-value" => {
                        BindExpr::ToTimezone(TimezoneAdjustment::new(expr, Some(BindExpr::Pi)))
                    }
                    "timezone-target" => {
                        BindExpr::ToTimezone(TimezoneAdjustment::new(BindExpr::Pi, Some(expr)))
                    }
                    "geographic" => BindExpr::GeoDistance(GeographicDistance::new(
                        BindExpr::Pi,
                        BindExpr::Pi,
                        BindExpr::Pi,
                        expr,
                    )),
                    "temporal-year" => BindExpr::ConstructTemporal(TemporalConstructor::GYear {
                        year: Box::new(expr),
                        offset: None,
                    }),
                    "temporal-offset" => {
                        BindExpr::ConstructTemporal(TemporalConstructor::GYear {
                            year: Box::new(BindExpr::Pi),
                            offset: Some(Box::new(expr)),
                        })
                    }
                    _ => panic!("unknown fixture shape"),
                };
            }
            if shape == "aggregate-input" {
                let mut aggregate = aggregate(vec![]);
                aggregate.bindings.push(AggregateBinding {
                    result_var: VariableSymbol::new("result"),
                    computation: AggregateComputation::Fold {
                        aggregator: Aggregator::SumAll,
                        input: expr,
                    },
                    mode: AggregateMode::Stable,
                });
                Literal::Aggregate(aggregate)
            } else {
                Literal::Bind {
                    var: VariableSymbol::new("result"),
                    expr,
                }
            }
        }
    };
    Program {
        rules: vec![Rule::new(atom(vec![]), vec![literal])],
    }
}

// Accepted ownership belongs to the caller. Drain this positive fixture by
// hand to isolate constructor return from the separate derived Drop contract.
fn release_accepted_scalar(rules: Vec<Rule>) {
    for rule in rules {
        for literal in rule.body {
            let Literal::Bind { mut expr, .. } = literal else {
                panic!("accepted scalar fixture");
            };
            loop {
                match expr {
                    BindExpr::Pos(inner) => expr = *inner,
                    BindExpr::Term(Term::Constant(_)) => break,
                    _ => panic!("accepted scalar chain"),
                }
            }
        }
    }
}

