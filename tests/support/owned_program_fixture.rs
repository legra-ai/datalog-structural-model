// Shared authored syntax fixtures for constructor and ownership regressions.
use datalog_structural_model::{
    AggregateBinding, AggregateBody, AggregateComputation, AggregateGrouping, AggregateMode, AggregateMultiplicity,
    Aggregator, Atom, BindExpr, BuiltinFilter, ConstantSymbol, CountTuple, EmptyGroupPolicy,
    GeographicDistance, KeyedAggregator, Literal, Percentile, PercentileAggregator, PredicateSymbol, Program, Rule, TemporalConstructor, Term,
    TimezoneAdjustment, TripleTermFunction, VariableSymbol,
};

const OWNED_SHAPES: &[&str] = &[
    "aggregate", "head", "filter", "scalar", "boolean", "timezone-value",
    "timezone-target", "geographic", "temporal-year", "temporal-offset",
    "similarity-left", "similarity-right", "membership-value", "membership-candidate",
    "triple-subject", "triple-object", "triple-access",
    "aggregate-input", "aggregate-value", "aggregate-key", "aggregate-percentile",
    "aggregate-tuple-first", "aggregate-tuple-last", "accepted-scalar",
];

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
                    "scalar" | "accepted-scalar" | "aggregate-input" | "aggregate-value" | "aggregate-key" | "aggregate-percentile" | "aggregate-tuple-first" | "aggregate-tuple-last" => {
                        BindExpr::Pos(Box::new(expr))
                    }
                    "boolean" => BindExpr::Boolean(Box::new(BuiltinFilter::Bound(expr))),
                    "timezone-value" => {
                        BindExpr::ToTimezone(TimezoneAdjustment::new(expr, Some(BindExpr::Pi)))
                    }
                    "timezone-target" => {
                        BindExpr::ToTimezone(TimezoneAdjustment::new(BindExpr::Pi, Some(expr)))
                    }
                    "similarity-left" => BindExpr::SemanticSimilarity(Box::new(expr), Box::new(BindExpr::Pi)),
                    "similarity-right" => BindExpr::SemanticSimilarity(Box::new(BindExpr::Pi), Box::new(expr)),
                    "membership-value" => BindExpr::Boolean(Box::new(BuiltinFilter::In {
                        value: expr,
                        candidates: vec![BindExpr::Pi],
                    })),
                    "membership-candidate" => BindExpr::Boolean(Box::new(BuiltinFilter::NotIn {
                        value: BindExpr::Pi,
                        candidates: vec![BindExpr::Pi, expr],
                    })),
                    "triple-subject" => BindExpr::TripleTermFunction(TripleTermFunction::triple(
                        expr,
                        BindExpr::Pi,
                        BindExpr::Pi,
                    )),
                    "triple-object" => BindExpr::TripleTermFunction(TripleTermFunction::triple(
                        BindExpr::Pi,
                        BindExpr::Pi,
                        expr,
                    )),
                    "triple-access" => {
                        BindExpr::TripleTermFunction(TripleTermFunction::Object(Box::new(expr)))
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
            if shape.starts_with("aggregate-") {
                let mut aggregate = aggregate(vec![]);
                aggregate.bindings.push(AggregateBinding {
                    result_var: VariableSymbol::new("result"),
                    computation: match shape {
                        "aggregate-input" => AggregateComputation::Fold {
                            aggregator: Aggregator::SumAll,
                            input: expr,
                        },
                        "aggregate-value" => AggregateComputation::Keyed {
                            aggregator: KeyedAggregator::MinArgMaxAll,
                            value: expr,
                            key: BindExpr::Pi,
                        },
                        "aggregate-key" => AggregateComputation::Keyed {
                            aggregator: KeyedAggregator::MinArgMaxAll,
                            value: BindExpr::Pi,
                            key: expr,
                        },
                        "aggregate-percentile" => AggregateComputation::Percentile {
                            aggregator: PercentileAggregator::ContinuousAll,
                            input: expr,
                            percentile: Percentile::try_new("0.5").unwrap(),
                        },
                        "aggregate-tuple-first" | "aggregate-tuple-last" => {
                            let inputs = if shape == "aggregate-tuple-first" {
                                vec![expr, BindExpr::Pi]
                            } else {
                                vec![BindExpr::Pi, expr]
                            };
                            AggregateComputation::CountTuple {
                                multiplicity: AggregateMultiplicity::All,
                                inputs: CountTuple::try_new(inputs).unwrap(),
                            }
                        }
                        _ => panic!("unknown aggregate fixture"),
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

