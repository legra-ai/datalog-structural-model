//! Ordered error-selecting expressions are represented without execution claims.
use datalog_structural_model::{
    Atom, BindExpr, BindingKind, ConstantSymbol, DatalogCapabilities, DatalogFeature,
    DatalogProfile, EqualityMode, Literal, PredicateSymbol, ProfileCheckError, Program,
    ProgramValidationError, Rule, Term, ValidationLimits, VariableSymbol,
};

#[test]
fn coalesce_decodes_and_round_trips_its_ordered_operands() {
    let json =
        r#"{"Coalesce":[{"Term":{"Constant":"primary"}},{"Term":{"Constant":"secondary"}}]}"#;
    let expression: BindExpr = serde_json::from_str(json).unwrap();
    assert_eq!(serde_json::to_string(&expression).unwrap(), json);
    let binary = postcard::to_allocvec(&expression).unwrap();
    assert_eq!(
        postcard::from_bytes::<BindExpr>(&binary).unwrap(),
        expression
    );
}

#[test]
fn existing_identity_expression_keeps_its_encoding() {
    let json = r#"{"Term":{"Constant":"primary"}}"#;
    let expression: BindExpr = serde_json::from_str(json).unwrap();
    assert_eq!(serde_json::to_string(&expression).unwrap(), json);
}

fn term(name: &str) -> BindExpr {
    BindExpr::Term(Term::Variable(VariableSymbol::new(name)))
}

fn program(expression: BindExpr, recursive: bool) -> Program {
    let atom = |name: &str, variable: &str| Atom {
        predicate: PredicateSymbol::new(name),
        terms: vec![Term::Variable(VariableSymbol::new(variable))],
    };
    Program::try_new(vec![Rule::new(
        atom(if recursive { "input" } else { "output" }, "out"),
        vec![
            Literal::Positive(atom("input", "x")),
            Literal::Bind {
                var: VariableSymbol::new("out"),
                expr: expression,
            },
        ],
    )])
    .unwrap()
}

#[test]
fn every_operand_contributes_variables_even_after_an_earlier_constant() {
    let expression = BindExpr::Coalesce(vec![
        BindExpr::Term(Term::Constant(ConstantSymbol::new("first"))),
        BindExpr::Str(Box::new(term("late"))),
        BindExpr::Coalesce(vec![term("nested")]),
    ]);
    assert_eq!(
        expression.variables(),
        [VariableSymbol::new("late"), VariableSymbol::new("nested")]
            .into_iter()
            .collect()
    );
    let atom = Atom {
        predicate: PredicateSymbol::new("output"),
        terms: vec![Term::Variable(VariableSymbol::new("out"))],
    };
    assert!(
        Program::try_new(vec![Rule::new(
            atom,
            vec![Literal::Bind {
                var: VariableSymbol::new("out"),
                expr: expression,
            }]
        )])
        .is_err()
    );
}

#[test]
fn profiles_require_coalesce_and_every_nested_operation() {
    let p = program(
        BindExpr::Coalesce(vec![BindExpr::Sha256(Box::new(term("x")))]),
        false,
    );
    for kind in [
        BindingKind::Coalesce,
        BindingKind::Sha256,
        BindingKind::Term,
    ] {
        assert!(
            p.required_capabilities()
                .contains(&DatalogFeature::Binding(kind))
        );
    }
    let otherwise_supported = DatalogCapabilities::positive()
        .with(DatalogFeature::Binding(BindingKind::Sha256))
        .with(DatalogFeature::Binding(BindingKind::Term));
    match p.validate_for(&DatalogProfile::new(
        otherwise_supported.clone(),
        EqualityMode::Default,
    )) {
        Err(ProfileCheckError::Unsupported(missing)) => {
            assert_eq!(
                missing.missing(),
                &DatalogCapabilities::positive()
                    .with(DatalogFeature::Binding(BindingKind::Coalesce))
            );
        }
        other => panic!("expected exact missing operation, got {other:?}"),
    }
    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
        p.validate_for(&DatalogProfile::new(
            otherwise_supported
                .clone()
                .with(DatalogFeature::Binding(BindingKind::Coalesce)),
            mode,
        ))
        .unwrap();
    }
}

#[test]
fn clocks_in_coalesce_cannot_hide_recursive_invention() {
    let p = program(BindExpr::Coalesce(vec![BindExpr::Now, term("x")]), true);
    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
        assert!(p.check_weak_acyclicity_with_equality_mode(mode).is_err());
    }
}

#[test]
fn empty_coalesce_is_representable_but_has_no_runtime_value_claim() {
    let p = program(BindExpr::Coalesce(vec![]), false);
    p.validate_for(&DatalogProfile::new(
        p.required_capabilities(),
        EqualityMode::Default,
    ))
    .unwrap();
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
fn operand_order_and_expression_identity_are_preserved() {
    let first = BindExpr::Term(Term::Constant(ConstantSymbol::new("first")));
    let second = BindExpr::Term(Term::Constant(ConstantSymbol::new("second")));
    let ordered = program(
        BindExpr::Coalesce(vec![first.clone(), second.clone()]),
        false,
    );
    assert_ne!(
        ordered.digest(),
        program(
            BindExpr::Coalesce(vec![second.clone(), first.clone()]),
            false
        )
        .digest()
    );
    assert_ne!(
        ordered.digest(),
        program(BindExpr::Concat(vec![first.clone(), second]), false).digest()
    );
    assert_ne!(
        program(BindExpr::Coalesce(vec![]), false).digest(),
        program(BindExpr::Coalesce(vec![first]), false).digest()
    );
}

#[test]
fn serialized_operation_tags_append_without_relabelling_existing_operations() {
    assert_eq!(
        postcard::to_allocvec(&BindExpr::Coalesce(vec![])).unwrap(),
        [42, 0]
    );
    assert_eq!(postcard::to_allocvec(&BindExpr::Now).unwrap(), [38]);
}

#[test]
fn nested_terms_in_later_operands_still_obey_structural_limits() {
    let quoted = |term| {
        Term::TripleTerm(Box::new(Atom {
            predicate: PredicateSymbol::new("quoted"),
            terms: vec![term],
        }))
    };
    let nested = quoted(quoted(Term::Constant(ConstantSymbol::new("value"))));
    let p = program(
        BindExpr::Coalesce(vec![term("x"), BindExpr::Term(nested)]),
        false,
    );
    assert!(
        p.required_capabilities()
            .contains(&DatalogFeature::TripleTerms)
    );
    let profile = DatalogProfile::new(p.required_capabilities(), EqualityMode::Default)
        .with_limits(ValidationLimits::standard().with_triple_term_nesting(1));
    assert!(matches!(
        p.validate_for(&profile),
        Err(ProfileCheckError::InvalidProgram(
            ProgramValidationError::TripleTermNestingExceeded { .. }
        ))
    ));
}

fn constant_program(expression: BindExpr) -> Program {
    Program::try_new(vec![Rule::new(
        Atom {
            predicate: PredicateSymbol::new("output"),
            terms: vec![Term::Variable(VariableSymbol::new("out"))],
        },
        vec![Literal::Bind {
            var: VariableSymbol::new("out"),
            expr: expression,
        }],
    )])
    .unwrap()
}

#[test]
fn independent_fixed_width_coalesce_digest_vectors_are_frozen() {
    // Independent byte encoder first reproduced the existing concatenation
    // control, then encoded the new operation tag with u64 little-endian counts.
    let cases: [(&str, &[&str], &str); 5] = [
        (
            "concat-control",
            &["alpha", "beta"],
            "c61d913540d3f29da6cfd56556bd6fbf043d989546346a09dcef299909f2acea",
        ),
        (
            "empty",
            &[],
            "58561d99f1dda0d6a2f85e610b030fbf0e02cb85c2394d6bc4417dc651cddde6",
        ),
        (
            "single",
            &["alpha"],
            "97f2e133d7258fe15b08ef3eef4bb22bbe06a6e8b5d1a84b8e2b7dd2c0109d37",
        ),
        (
            "ordered",
            &["alpha", "beta"],
            "400d6deb46099afa27d2ceb389a2e7d385b4d1d7f19febd99de138dda69f3a09",
        ),
        (
            "reversed",
            &["beta", "alpha"],
            "25b79bf92f71e7c0af46022309036b543920a26a6d0a0c4fc8b46766f6668b0a",
        ),
    ];
    for (name, values, expected) in cases {
        let operands = values
            .iter()
            .map(|value| BindExpr::Term(Term::Constant(ConstantSymbol::new(*value))))
            .collect();
        let expression = if name == "concat-control" {
            BindExpr::Concat(operands)
        } else {
            BindExpr::Coalesce(operands)
        };
        assert_eq!(
            constant_program(expression).digest().to_string(),
            expected,
            "{name} on {}-bit target",
            usize::BITS
        );
    }
}
