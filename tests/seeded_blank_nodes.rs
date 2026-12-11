//! Deterministic seeded construction remains distinct from per-call invention.
use datalog_structural_model::*;

fn var(name: &str) -> Term {
    Term::Variable(VariableSymbol::new(name))
}
fn fixed() -> BindExpr {
    BindExpr::Term(Term::Constant(ConstantSymbol::new("fixed-seed")))
}
fn seeded(input: BindExpr) -> BindExpr {
    BindExpr::BNode(Box::new(input))
}
fn program(seed: BindExpr, recursive: bool) -> Program {
    // bounded: one authored clause with one input slot and one derived result.
    Program {
        rules: vec![Rule::new(
            Atom {
                predicate: PredicateSymbol::new(if recursive { "input" } else { "output" }),
                terms: vec![var("out")],
            },
            vec![
                Literal::Positive(Atom {
                    predicate: PredicateSymbol::new("input"),
                    terms: vec![var("x")],
                }),
                Literal::Bind {
                    var: VariableSymbol::new("out"),
                    expr: seeded(seed),
                },
            ],
        )],
    }
}
fn round_trip(p: &Program) -> Program {
    p.validate().unwrap();
    let json: Program = serde_json::from_str(&serde_json::to_string(p).unwrap()).unwrap();
    let binary: Program = postcard::from_bytes(&postcard::to_allocvec(p).unwrap()).unwrap();
    assert_eq!(p, &json);
    assert_eq!(p, &binary);
    assert_eq!(p.digest(), binary.digest());
    assert_eq!(p.required_capabilities(), binary.required_capabilities());
    binary
}
#[test]
fn a_fixed_seed_does_not_add_per_invocation_control_edges() {
    let p = program(fixed(), true);
    let loaded = round_trip(&p);
    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
        let certificate = p.check_weak_acyclicity_with_equality_mode(mode).unwrap();
        assert_eq!(certificate.special_edges(), 0);
        assert_eq!(
            certificate,
            loaded
                .check_weak_acyclicity_with_equality_mode(mode)
                .unwrap()
        );
        p.validate_for(&DatalogProfile::new(p.required_capabilities(), mode))
            .unwrap();
    }
}
#[test]
fn recursively_changing_seeds_retain_conservative_invention() {
    let p = program(BindExpr::Term(var("x")), true);
    let loaded = round_trip(&p);
    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
        let violation = p
            .check_weak_acyclicity_with_equality_mode(mode)
            .unwrap_err();
        assert_eq!(violation.edge().kind, InventionKind::Bind);
        assert_eq!(
            violation,
            loaded
                .check_weak_acyclicity_with_equality_mode(mode)
                .unwrap_err()
        );
        assert!(matches!(
            p.validate_for(&DatalogProfile::new(p.required_capabilities(), mode)),
            Err(ProfileCheckError::TerminationUncertified(_))
        ));
    }
}
#[test]
fn acyclic_seeded_construction_requires_its_exact_operation() {
    let p = program(BindExpr::Term(var("x")), false);
    let loaded = round_trip(&p);
    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
        assert_eq!(
            loaded
                .check_weak_acyclicity_with_equality_mode(mode)
                .unwrap()
                .special_edges(),
            1
        );
    }
    let feature = DatalogFeature::Binding(BindingKind::BNode);
    let profile = DatalogProfile::new(
        DatalogCapabilities::positive().with(DatalogFeature::Binding(BindingKind::Term)),
        EqualityMode::Default,
    );
    match p.validate_for(&profile) {
        Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
            error.missing(),
            &DatalogCapabilities::positive().with(feature)
        ),
        other => panic!("seeded construction admitted without its capability: {other:?}"),
    }
}
#[test]
fn a_clock_inside_the_seed_retains_invocation_controls() {
    let seed = BindExpr::Str(Box::new(BindExpr::Now));
    let acyclic = program(seed.clone(), false);
    let loaded = round_trip(&acyclic);
    let recursive = program(seed, true);
    round_trip(&recursive);
    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
        assert_eq!(
            loaded
                .check_weak_acyclicity_with_equality_mode(mode)
                .unwrap()
                .special_edges(),
            1
        );
        assert_eq!(
            recursive
                .check_weak_acyclicity_with_equality_mode(mode)
                .unwrap_err()
                .edge()
                .kind,
            InventionKind::Bind
        );
    }
}
#[test]
fn seed_variables_obey_checked_scope_in_both_formats() {
    let p = program(BindExpr::Term(var("outside")), false);
    assert!(matches!(
        p.validate(),
        Err(ProgramValidationError::UnsafeBind { .. })
    ));
    assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
    assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
    round_trip(&program(fixed(), false));
}
#[test]
fn the_existing_unary_transport_tag_and_name_remain_stable() {
    let expression = seeded(fixed());
    assert_eq!(expression.kind(), BindingKind::BNode);
    let binary = postcard::to_allocvec(&expression).unwrap();
    assert_eq!(binary[0], 41);
    assert_eq!(
        serde_json::to_string(&expression).unwrap(),
        r#"{"BNode":{"Term":{"Constant":"fixed-seed"}}}"#
    );
    assert_eq!(
        postcard::from_bytes::<BindExpr>(&binary).unwrap(),
        expression
    );
}
