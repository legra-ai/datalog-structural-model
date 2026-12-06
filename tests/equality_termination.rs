//! Equality rewriting can join constant patterns that are distinct syntactically.
mod support;

use datalog_structural_model::{
    BindExpr, BindingKind, DatalogCapabilities, DatalogFeature, DatalogProfile, EqualityMode,
    Literal, ProfileCheckError, Program, Rule, TerminationViolation, VariableSymbol,
    WeakAcyclicity,
};
use support::build::{atom, constant, skolem, var};

fn skolem_program(tag: &str) -> Program {
    Program {
        rules: vec![Rule::positive(
            atom("p", vec![skolem("next", vec![var("x")]), constant(tag)]),
            vec![atom("p", vec![var("x"), constant("urn:seed")])],
        )],
    }
}

fn skolem_profile(mode: EqualityMode) -> DatalogProfile {
    DatalogProfile::new(
        DatalogCapabilities::positive().with(DatalogFeature::SkolemGeneration),
        mode,
    )
}

#[test]
fn default_matching_retains_constant_pattern_separation() {
    skolem_program("urn:derived")
        .validate_for(&skolem_profile(EqualityMode::Default))
        .unwrap();
}

#[test]
fn an_admitted_equality_merge_exposes_the_skolem_cycle() {
    // A fixed equality class containing urn:seed and urn:derived rewrites
    // the produced tag to urn:seed. Every fresh next(x) can fire again.
    let rewritten = skolem_program("urn:seed");
    assert!(matches!(
        rewritten.validate_for(&skolem_profile(EqualityMode::Default)),
        Err(ProfileCheckError::TerminationUncertified(_))
    ));
}

#[test]
fn equality_profile_must_not_certify_a_constant_separated_skolem_loop() {
    let program = skolem_program("urn:derived");
    program
        .validate_with_equality_mode(EqualityMode::SameAs)
        .unwrap();
    assert!(matches!(
        program.validate_for(&skolem_profile(EqualityMode::SameAs)),
        Err(ProfileCheckError::TerminationUncertified(_))
    ));
}

#[test]
fn equality_profile_must_not_certify_a_constant_separated_string_loop() {
    let program = Program {
        rules: vec![Rule::new(
            atom("p", vec![var("next"), constant("urn:derived")]),
            vec![
                Literal::Positive(atom("p", vec![var("x"), constant("urn:seed")])),
                Literal::Bind {
                    var: VariableSymbol::new("next"),
                    expr: BindExpr::Concat(vec![
                        BindExpr::Term(var("x")),
                        BindExpr::Term(constant("x")),
                    ]),
                },
            ],
        )],
    };
    let capabilities = DatalogCapabilities::positive()
        .with(DatalogFeature::Binding(BindingKind::Concat))
        .with(DatalogFeature::Binding(BindingKind::Term));
    program
        .validate_for(&DatalogProfile::new(
            capabilities.clone(),
            EqualityMode::Default,
        ))
        .unwrap();
    assert!(matches!(
        program.validate_for(&DatalogProfile::new(capabilities, EqualityMode::SameAs)),
        Err(ProfileCheckError::TerminationUncertified(_))
    ));
}

#[test]
fn equality_without_value_invention_still_has_finite_output() {
    let program = Program {
        rules: vec![Rule::positive(
            atom("p", vec![var("x"), constant("urn:derived")]),
            vec![atom("p", vec![var("x"), constant("urn:seed")])],
        )],
    };
    program
        .validate_for(&DatalogProfile::new(
            DatalogCapabilities::positive(),
            EqualityMode::SameAs,
        ))
        .unwrap();
}

#[test]
fn default_entry_points_produce_the_same_mode_bound_certificate() {
    let program = skolem_program("urn:derived");
    let certificate = program.check_weak_acyclicity().unwrap();
    assert_eq!(certificate.equality_mode(), EqualityMode::Default);
    assert_eq!(
        certificate,
        program
            .check_weak_acyclicity_with_equality_mode(EqualityMode::Default)
            .unwrap()
    );
}

#[test]
fn equality_evidence_round_trips_without_merging_relation_symbols() {
    let finite = Program {
        rules: vec![Rule::positive(
            atom("output", vec![skolem("next", vec![var("x")])]),
            vec![atom("input", vec![var("x")])],
        )],
    };
    let certificate = finite
        .check_weak_acyclicity_with_equality_mode(EqualityMode::SameAs)
        .unwrap();
    let violation = skolem_program("urn:derived")
        .check_weak_acyclicity_with_equality_mode(EqualityMode::SameAs)
        .unwrap_err();
    assert_eq!(certificate.equality_mode(), EqualityMode::SameAs);
    assert_eq!(violation.equality_mode(), EqualityMode::SameAs);
    assert_eq!(certificate.special_edges(), 1);
    assert!(violation.to_string().contains("SameAs equality"));
    let evidence = (certificate, violation);
    let text = serde_json::to_string(&evidence).unwrap();
    assert_eq!(
        serde_json::from_str::<(WeakAcyclicity, TerminationViolation)>(&text).unwrap(),
        evidence
    );
    let bytes = postcard::to_allocvec(&evidence).unwrap();
    assert_eq!(
        postcard::from_bytes::<(WeakAcyclicity, TerminationViolation)>(&bytes).unwrap(),
        evidence
    );
}

#[derive(serde::Serialize)]
enum WireMode {
    Default,
    SameAs,
    Unknown,
}

#[derive(serde::Serialize)]
struct WireCertificate {
    law_version: u32,
    equality_mode: WireMode,
    positions: usize,
    special_edges: usize,
    skolem_depth: usize,
    deepest: Option<datalog_structural_model::ArgumentPosition>,
}

#[test]
fn unknown_equality_modes_fail_in_both_evidence_formats() {
    for (mode, valid) in [
        (WireMode::Default, true),
        (WireMode::SameAs, true),
        (WireMode::Unknown, false),
    ] {
        let wire = WireCertificate {
            law_version: 5,
            equality_mode: mode,
            positions: 0,
            special_edges: 0,
            skolem_depth: 0,
            deepest: None,
        };
        let json = serde_json::to_string(&wire).unwrap();
        assert_eq!(serde_json::from_str::<WeakAcyclicity>(&json).is_ok(), valid);
        let bytes = postcard::to_allocvec(&wire).unwrap();
        assert_eq!(
            postcard::from_bytes::<WeakAcyclicity>(&bytes).is_ok(),
            valid
        );
    }
}

#[test]
fn term_equality_does_not_change_relation_arity() {
    let program = Program {
        rules: vec![Rule::positive(
            atom("p", vec![skolem("next", vec![var("x")])]),
            vec![atom("p", vec![var("x"), constant("urn:tag")])],
        )],
    };
    program
        .validate_for(&skolem_profile(EqualityMode::SameAs))
        .unwrap();
}
