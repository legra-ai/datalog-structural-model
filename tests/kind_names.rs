//! Each kind has its variant's name, once.
use datalog_structural_model::{
    AggregateBinding, AggregateBody, AggregateComputation, AggregateGrouping, AggregateMode,
    AggregateMultiplicity, Atom, BindExpr, BuiltinFilter, ConstantSymbol, EmptyGroupPolicy,
    GroundAtom, GroundTerm, Literal, PredicateSymbol, Program, ProgramValidationError, Rule,
    RuleHead, Term, VariableSymbol,
};
use std::fmt::Debug;

/// The names are those of the variants in `Debug` text, and one value stands for each.
fn check<T: Debug>(values: &[T], names: &[&str], name: impl Fn(&T) -> &'static str) {
    let found: Vec<_> = values.iter().map(name).collect();
    assert_eq!(found, names);
    for (value, name) in values.iter().zip(names) {
        let text = format!("{value:?}");
        let variant = text.split(['(', ' ']).next().unwrap();
        assert_eq!(variant, *name);
    }
}

#[test]
fn kinds_have_the_names_of_their_variants() {
    let symbol = || ConstantSymbol::new("urn:example:c");
    let variable = || Term::Variable(VariableSymbol::new("x"));
    let atom = || Atom {
        predicate: PredicateSymbol::new("urn:example:p"),
        terms: vec![variable()],
    };
    let terms = [
        variable(),
        Term::Constant(symbol()),
        Term::TripleTerm(Box::new(atom())),
        Term::Skolem {
            name: symbol(),
            args: vec![variable()],
        },
    ];
    check(&terms, Term::KIND_NAMES, Term::kind_name);

    let triple = GroundAtom {
        predicate: PredicateSymbol::new("urn:example:p"),
        args: vec![GroundTerm::Constant(symbol())],
    };
    let terms = [
        GroundTerm::Constant(symbol()),
        GroundTerm::TripleTerm(Box::new(triple)),
    ];
    check(&terms, GroundTerm::KIND_NAMES, GroundTerm::kind_name);

    let count = AggregateBinding {
        result_var: VariableSymbol::new("count"),
        computation: AggregateComputation::CountRows {
            multiplicity: AggregateMultiplicity::All,
        },
        mode: AggregateMode::Stable,
    };
    let literals = [
        Literal::Positive(atom()),
        Literal::Negative(atom()),
        Literal::Filter(BuiltinFilter::IsIri(variable())),
        Literal::Bind {
            var: VariableSymbol::new("y"),
            expr: BindExpr::Term(variable()),
        },
        Literal::Aggregate(AggregateBody {
            bindings: vec![count],
            grouping: AggregateGrouping::Global {
                empty: EmptyGroupPolicy::Omit,
            },
            inner_body: vec![Literal::Positive(atom())],
        }),
    ];
    check(&literals, Literal::KIND_NAMES, Literal::kind_name);
}

#[test]
fn the_other_enums_list_their_kinds() {
    let policies = [EmptyGroupPolicy::Omit, EmptyGroupPolicy::Emit];
    check(
        &policies,
        EmptyGroupPolicy::KIND_NAMES,
        EmptyGroupPolicy::kind_name,
    );
    assert_eq!(AggregateGrouping::KIND_NAMES, ["Global", "Keys"]);
    let kinds = [
        "Fold",
        "Keyed",
        "Percentile",
        "CountRows",
        "CountTuple",
        "GroupConcat",
    ];
    assert_eq!(AggregateComputation::KIND_NAMES, kinds);
    let kinds = [
        "Atom",
        "Conjunction",
        "Existential",
        "Disjunction",
        "Falsum",
    ];
    assert_eq!(RuleHead::KIND_NAMES, kinds);
    assert_eq!(RuleHead::Falsum.kind_name(), "Falsum");
}

#[test]
fn a_validation_error_has_the_name_of_its_kind() {
    let atom = |name: &str| Atom {
        predicate: PredicateSymbol::new("urn:example:p"),
        terms: vec![Term::Variable(VariableSymbol::new(name))],
    };
    let rule = Rule::positive(atom("x"), vec![atom("y")]);
    let error = Program { rules: vec![rule] }.validate().unwrap_err();
    assert_eq!(error.kind_name(), "UnsafeRule");
    let names = ProgramValidationError::KIND_NAMES;
    assert_eq!(
        names
            .iter()
            .filter(|name| **name == error.kind_name())
            .count(),
        1
    );
}
