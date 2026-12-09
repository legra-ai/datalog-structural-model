//! Term identity has an exact capability independent of value comparison.
use datalog_structural_model::{
    Atom, BuiltinFilter, DatalogCapabilities, DatalogFeature, DatalogProfile, EqualityMode,
    FilterKind, Literal, PredicateSymbol, ProfileCheckError, Program, Rule, Term, VariableSymbol,
};

fn identity() -> BuiltinFilter {
    serde_json::from_str(r#"{"SameTerm":[{"Variable":"x"},{"Constant":"zero"}]}"#).unwrap()
}

fn program(filter: BuiltinFilter) -> Program {
    let atom = |name: &str| Atom {
        predicate: PredicateSymbol::new(name),
        terms: vec![Term::Variable(VariableSymbol::new("x"))],
    };
    Program::try_new(vec![Rule::new(
        atom("output"),
        vec![Literal::Positive(atom("input")), Literal::Filter(filter)],
    )])
    .unwrap()
}

#[test]
fn term_identity_round_trips_with_its_own_operation_tag() {
    let filter = identity();
    assert_eq!(
        serde_json::to_string(&filter).unwrap(),
        r#"{"SameTerm":[{"Variable":"x"},{"Constant":"zero"}]}"#
    );
    let bytes = postcard::to_allocvec(&filter).unwrap();
    assert_eq!(bytes[0], 18);
    assert_eq!(
        postcard::from_bytes::<BuiltinFilter>(&bytes).unwrap(),
        filter
    );
    let p = program(filter);
    assert_eq!(
        serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).unwrap(),
        p
    );
    assert_eq!(
        postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).unwrap(),
        p
    );
}

#[test]
fn equality_support_does_not_admit_exact_term_identity() {
    let p = program(identity());
    let kind: FilterKind = serde_json::from_str("\"SameTerm\"").unwrap();
    let required = DatalogFeature::Filter(kind);
    assert!(p.required_capabilities().contains(&required));
    let supported = DatalogCapabilities::positive().with(DatalogFeature::Filter(FilterKind::Eq));
    match p.validate_for(&DatalogProfile::new(supported, EqualityMode::Default)) {
        Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
            error.missing(),
            &DatalogCapabilities::positive().with(required)
        ),
        result => panic!("expected exact identity capability rejection: {result:?}"),
    }
}

#[test]
fn identity_operand_variables_remain_subject_to_safety() {
    let filter: BuiltinFilter =
        serde_json::from_str(r#"{"SameTerm":[{"Variable":"x"},{"Variable":"ghost"}]}"#).unwrap();
    assert_eq!(
        filter.variables(),
        ["x", "ghost"]
            .into_iter()
            .map(VariableSymbol::new)
            .collect()
    );
    let mut p = program(identity());
    p.rules[0].body[1] = Literal::Filter(filter);
    assert!(p.validate().is_err());
    assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
    assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
}
