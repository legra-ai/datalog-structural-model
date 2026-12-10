//! Contextual diagnostics locate malformed nodes rather than their ancestors.
use datalog_structural_model::{
    Atom, AtomSlot, BindExpr, BuiltinFilter, ConstantSymbol, EqualityMode, ExpressionTermIndex,
    HeadAtomPath, Literal, LiteralIndex, LiteralPath, PredicateSymbol, Program,
    ProgramValidationError, Rule, RuleIndex, RuleSite, Term, TermPath, TermRoot, ValidationLimits,
    VariableSymbol,
};

fn var() -> Term {
    Term::Variable(VariableSymbol::new("x"))
}
fn atom(predicate: &str, terms: Vec<Term>) -> Atom {
    Atom {
        predicate: PredicateSymbol::new(predicate),
        terms,
    }
}
fn skolem(args: Vec<Term>) -> Term {
    Term::Skolem {
        name: ConstantSymbol::new("mint"),
        args,
    }
}
fn bad() -> Term {
    skolem(vec![skolem(vec![var()])])
}
fn quoted(inner: Term) -> Term {
    Term::TripleTerm(Box::new(atom(
        "outer",
        vec![
            var(),
            Term::TripleTerm(Box::new(atom("inner", vec![inner]))),
        ],
    )))
}
fn at(root: TermRoot) -> TermPath {
    TermPath::new(root)
        .child(AtomSlot::new(1))
        .child(AtomSlot::new(0))
}
fn body_site() -> RuleSite {
    RuleSite::Body(LiteralPath::top(LiteralIndex::new(1)))
}
fn head_program(term: Term) -> Program {
    Program {
        rules: vec![Rule::positive(
            atom("out", vec![var(), term]),
            vec![atom("base", vec![var()])],
        )],
    }
}
fn body_program(literal: Literal) -> Program {
    Program {
        rules: vec![Rule::new(
            atom("out", vec![var()]),
            vec![Literal::Positive(atom("base", vec![var()])), literal],
        )],
    }
}
fn assert_bad(program: &Program, site: RuleSite, term: TermPath) {
    let error = ProgramValidationError::InvalidSkolemArguments {
        rule: RuleIndex::new(0),
        site,
        term,
    };
    assert_eq!(program.validate(), Err(error.clone()));
    assert_eq!(
        postcard::from_bytes::<ProgramValidationError>(&postcard::to_allocvec(&error).unwrap())
            .unwrap(),
        error,
    );
    assert!(serde_json::from_str::<Program>(&serde_json::to_string(program).unwrap()).is_err());
    assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(program).unwrap()).is_err());
}

#[test]
fn malformed_skolem_in_a_quoted_head_reports_the_descendant_path() {
    assert_bad(
        &head_program(quoted(bad())),
        RuleSite::Head(HeadAtomPath::atomic()),
        at(TermRoot::Slot(AtomSlot::new(1))),
    );
}

#[test]
fn positive_and_negative_atoms_report_the_malformed_descendant() {
    for literal in [
        Literal::Positive(atom("rows", vec![var(), quoted(bad())])),
        Literal::Negative(atom("rows", vec![var(), quoted(bad())])),
    ] {
        assert_bad(
            &body_program(literal),
            body_site(),
            at(TermRoot::Slot(AtomSlot::new(1))),
        );
    }
}

#[test]
fn bindings_and_filters_keep_the_expression_term_root() {
    for literal in [
        Literal::Bind {
            var: VariableSymbol::new("computed"),
            expr: BindExpr::Term(quoted(bad())),
        },
        Literal::Filter(BuiltinFilter::Eq(var(), quoted(bad()))),
    ] {
        let ordinal = usize::from(matches!(literal, Literal::Filter(_)));
        assert_bad(
            &body_program(literal),
            body_site(),
            at(TermRoot::ExpressionTerm(ExpressionTermIndex::new(ordinal))),
        );
    }
}

#[test]
fn a_later_shape_error_does_not_hide_an_earlier_body_placement_error() {
    let term = Term::TripleTerm(Box::new(atom("quoted", vec![skolem(vec![var()]), bad()])));
    let program = body_program(Literal::Positive(atom("rows", vec![term])));
    assert_eq!(
        program.validate(),
        Err(ProgramValidationError::SkolemInBodyAtom {
            rule: RuleIndex::new(0),
            literal: LiteralPath::top(LiteralIndex::new(1)),
            term: TermPath::new(TermRoot::Slot(AtomSlot::new(0))).child(AtomSlot::new(0)),
        })
    );
}

#[test]
fn standalone_recursive_shape_checks_and_valid_head_terms_are_preserved() {
    let malformed = quoted(bad());
    assert!(malformed.validate_structure().is_err());
    assert!(serde_json::from_str::<Term>(&serde_json::to_string(&malformed).unwrap()).is_err());
    assert!(postcard::from_bytes::<Term>(&postcard::to_allocvec(&malformed).unwrap()).is_err());
    let valid = head_program(quoted(skolem(vec![var()])));
    valid.validate().unwrap();
    assert_eq!(
        serde_json::from_str::<Program>(&serde_json::to_string(&valid).unwrap()).unwrap(),
        valid,
    );
    assert_eq!(
        postcard::from_bytes::<Program>(&postcard::to_allocvec(&valid).unwrap()).unwrap(),
        valid
    );
}

#[test]
fn nesting_limits_still_report_the_root_subtree_depth() {
    let program = head_program(quoted(bad()));
    assert_eq!(
        program.validate_within(
            EqualityMode::Default,
            &ValidationLimits::standard().with_triple_term_nesting(1),
        ),
        Err(ProgramValidationError::TripleTermNestingExceeded {
            rule: RuleIndex::new(0),
            site: RuleSite::Head(HeadAtomPath::atomic()),
            term: TermPath::new(TermRoot::Slot(AtomSlot::new(1))),
            depth: 2,
            limit: 1,
        })
    );
}
