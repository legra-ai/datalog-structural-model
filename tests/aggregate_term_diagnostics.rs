//! Combined arithmetic/aggregate diagnostics retain both enclosing scopes.
use datalog_structural_model::{
    AggregateBody, AggregateComputation, Aggregator, Atom, AtomSlot, BindExpr, ConstantSymbol,
    ExpressionTermIndex, KeyedAggregator, Literal, LiteralIndex, LiteralPath, PredicateSymbol,
    Program, ProgramValidationError, Rule, RuleIndex, RuleSite, Term, TermPath, TermRoot,
    VariableSymbol,
};

fn var() -> Term {
    Term::Variable(VariableSymbol::new("x"))
}
fn atom(name: &str, terms: Vec<Term>) -> Atom {
    Atom {
        predicate: PredicateSymbol::new(name),
        terms,
    }
}
fn quoted_bad() -> Term {
    let bad = Term::Skolem {
        name: ConstantSymbol::new("outer-mint"),
        args: vec![Term::Skolem {
            name: ConstantSymbol::new("inner-mint"),
            args: vec![var()],
        }],
    };
    Term::TripleTerm(Box::new(atom(
        "outer",
        vec![var(), Term::TripleTerm(Box::new(atom("inner", vec![bad])))],
    )))
}
fn arithmetic(name: &str, term: Term) -> BindExpr {
    let right = Box::new(BindExpr::Term(term));
    let left = Box::new(BindExpr::Term(Term::Constant(ConstantSymbol::new("one"))));
    match name {
        "IntegerDiv" => BindExpr::IntegerDiv(left, right),
        "Mod" => BindExpr::Mod(left, right),
        "Pos" => BindExpr::Pos(right),
        _ => panic!("unknown test operation"),
    }
}
fn program(computation: AggregateComputation, inner: Vec<Literal>) -> Program {
    Program {
        rules: vec![Rule::new(
            atom("output", vec![Term::Variable(VariableSymbol::new("out"))]),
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
        )],
    }
}
fn rows() -> Vec<Literal> {
    vec![Literal::Positive(atom("rows", vec![var()]))]
}
fn fold(input: BindExpr) -> AggregateComputation {
    AggregateComputation::Fold {
        aggregator: Aggregator::SumAll,
        input,
    }
}
fn assert_bad(program: &Program, literal: LiteralPath, ordinal: usize) {
    let error = ProgramValidationError::InvalidSkolemArguments {
        rule: RuleIndex::new(0),
        site: RuleSite::Body(literal),
        term: TermPath::new(TermRoot::ExpressionTerm(ExpressionTermIndex::new(ordinal)))
            .child(AtomSlot::new(1))
            .child(AtomSlot::new(0)),
    };
    assert_eq!(program.validate(), Err(error));
    assert!(serde_json::from_str::<Program>(&serde_json::to_string(program).unwrap()).is_err());
    assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(program).unwrap()).is_err());
}

#[test]
fn fold_arithmetic_operands_report_the_actual_descendant() {
    for name in ["IntegerDiv", "Mod", "Pos"] {
        let program = program(fold(arithmetic(name, quoted_bad())), rows());
        assert_bad(
            &program,
            LiteralPath::top(LiteralIndex::new(0)),
            usize::from(name != "Pos"),
        );
    }
}

#[test]
fn keyed_key_operand_ordinals_follow_the_value_operand() {
    let program = program(
        AggregateComputation::Keyed {
            aggregator: KeyedAggregator::MinArgMaxAll,
            value: BindExpr::Term(var()),
            key: arithmetic("IntegerDiv", quoted_bad()),
        },
        rows(),
    );
    assert_bad(&program, LiteralPath::top(LiteralIndex::new(0)), 2);
}

#[test]
fn aggregate_inner_bindings_keep_the_inner_literal_path() {
    let mut inner = rows();
    inner.push(Literal::Bind {
        var: VariableSymbol::new("computed"),
        expr: arithmetic("Pos", quoted_bad()),
    });
    let program = program(fold(BindExpr::Term(var())), inner);
    assert_bad(
        &program,
        LiteralPath::top(LiteralIndex::new(0)).inner(LiteralIndex::new(1)),
        0,
    );
}

#[test]
fn valid_arithmetic_computations_retain_checked_transport_and_identity() {
    for name in ["IntegerDiv", "Mod", "Pos"] {
        for computation in [
            fold(arithmetic(name, var())),
            AggregateComputation::Keyed {
                aggregator: KeyedAggregator::MinArgMaxAll,
                value: arithmetic(name, var()),
                key: BindExpr::Term(var()),
            },
        ] {
            let program = program(computation, rows());
            program.validate().unwrap();
            let json: Program =
                serde_json::from_str(&serde_json::to_string(&program).unwrap()).unwrap();
            let binary: Program =
                postcard::from_bytes(&postcard::to_allocvec(&program).unwrap()).unwrap();
            assert_eq!(json, program);
            assert_eq!(binary, program);
            assert_eq!(program.digest(), binary.digest());
        }
    }
}
