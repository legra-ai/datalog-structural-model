//! Term identity has an exact capability independent of value comparison.
use datalog_structural_model::{
    Atom, BuiltinFilter, ConstantSymbol, DatalogCapabilities, DatalogFeature, DatalogProfile,
    EqualityMode, FilterKind, Literal, PredicateSymbol, ProfileCheckError, Program, Rule, Term,
    ValidationLimits, VariableSymbol,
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

#[test]
fn identity_operands_keep_nested_term_limits() {
    let quoted = |term| {
        Term::TripleTerm(Box::new(Atom {
            predicate: PredicateSymbol::new("quoted"),
            terms: vec![term],
        }))
    };
    let term = quoted(quoted(Term::Variable(VariableSymbol::new("x"))));
    let p = program(BuiltinFilter::SameTerm(
        term,
        Term::Constant(ConstantSymbol::new("other")),
    ));
    assert!(
        p.required_capabilities()
            .contains(&DatalogFeature::TripleTerms)
    );
    let profile = DatalogProfile::new(p.required_capabilities(), EqualityMode::Default)
        .with_limits(ValidationLimits::standard().with_triple_term_nesting(1));
    assert!(p.validate_for(&profile).is_err());
}

#[test]
fn term_identity_does_not_admit_skolem_construction_in_filter_operands() {
    let mut p = program(identity());
    p.rules[0].body[1] = Literal::Filter(BuiltinFilter::SameTerm(
        Term::Skolem {
            name: ConstantSymbol::new("constructor"),
            args: vec![Term::Variable(VariableSymbol::new("x"))],
        },
        Term::Variable(VariableSymbol::new("x")),
    ));
    assert!(p.validate().is_err());
    assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
    assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
}

#[test]
fn independent_digest_vectors_distinguish_identity_from_equality_and_operand_order() {
    // Separate encoder reproduced the existing concatenation control before
    // encoding identity tag 18 with u64 little-endian lengths.
    let cases = [
        (
            false,
            "alpha",
            "beta",
            "472179bd7590e012b7f2426b9851e4b579e74f2ea4a5d2518230e506136691ce",
        ),
        (
            true,
            "alpha",
            "beta",
            "6685c86eef197717dbe2b2505e2c9b51d28a5727f35b2fa680fa7031a9c20103",
        ),
        (
            true,
            "beta",
            "alpha",
            "45583832677fba57074914bb90ec33d0704af8a42f6ca01c08e97dcb564f0f37",
        ),
    ];
    for (identity, left, right, expected) in cases {
        let left = Term::Constant(ConstantSymbol::new(left));
        let right = Term::Constant(ConstantSymbol::new(right));
        let filter = if identity {
            BuiltinFilter::SameTerm(left, right)
        } else {
            BuiltinFilter::Eq(left, right)
        };
        let p = Program::try_new(vec![Rule::new(
            Atom {
                predicate: PredicateSymbol::new("output"),
                terms: vec![],
            },
            vec![Literal::Filter(filter)],
        )])
        .unwrap();
        assert_eq!(
            p.digest().to_string(),
            expected,
            "{}-bit target",
            usize::BITS
        );
    }
}
