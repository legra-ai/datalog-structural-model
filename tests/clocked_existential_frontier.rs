//! Existential witnesses inherit value invention from their entire frontier.
mod support;

use datalog_structural_model::{
    BindExpr, DatalogCapabilities, DatalogProfile, EqualityMode, InventionKind, Literal,
    ProfileCheckError, Program, Rule, RuleHead, VariableSymbol,
};
use support::build::{atom, conjunction, constant, existential, skolem, var};

fn bind(name: &str, expression: BindExpr) -> Literal {
    Literal::Bind {
        var: VariableSymbol::new(name),
        expr: expression,
    }
}

fn program(recursive: bool, explicit: bool, clock: bool, alias: bool) -> Program {
    let frontier = if alias { "alias" } else { "instant" };
    let witness = if explicit {
        skolem("witness", vec![var(frontier)])
    } else {
        var("w")
    };
    let atoms = vec![
        atom(if recursive { "p" } else { "output" }, vec![witness]),
        atom("observed", vec![var(frontier)]),
    ];
    let head = if explicit {
        RuleHead::Conjunction(conjunction(atoms))
    } else {
        existential(&["w"], atoms)
    };
    let mut body = vec![
        Literal::Positive(atom("p", vec![var("previous")])),
        bind(
            "instant",
            if clock {
                BindExpr::Now
            } else {
                BindExpr::Term(constant("fixed"))
            },
        ),
    ];
    if alias {
        body.push(bind(
            "alias",
            BindExpr::Str(Box::new(BindExpr::Term(var("instant")))),
        ));
    }
    Program::try_new(vec![Rule::new(head, body)]).unwrap()
}

fn assert_uncertified(program: Program, kind: InventionKind) {
    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
        let violation = program
            .check_weak_acyclicity_with_equality_mode(mode)
            .expect_err("frontier clocks can keep generating new witnesses");
        assert_eq!(violation.edge().kind, kind);
        let profile = DatalogProfile::new(DatalogCapabilities::all_model_features(), mode);
        assert!(matches!(
            program.validate_for(&profile),
            Err(ProfileCheckError::TerminationUncertified(_))
        ));
    }
}

#[test]
fn a_clock_frontier_in_another_head_atom_controls_recursive_witnesses() {
    assert_uncertified(
        program(true, false, true, false),
        InventionKind::Existential,
    );
}

#[test]
fn clock_frontier_aliases_still_control_recursive_witnesses() {
    assert_uncertified(program(true, false, true, true), InventionKind::Existential);
}

#[test]
fn the_explicit_skolem_counterpart_is_already_uncertified() {
    assert_uncertified(program(true, true, true, false), InventionKind::Skolem);
}

#[test]
fn an_acyclic_clock_frontier_controls_the_witness_as_well_as_its_own_slot() {
    let certificate = program(false, false, true, false)
        .check_weak_acyclicity()
        .unwrap();
    assert_eq!(certificate.special_edges(), 2);
    assert_eq!(certificate.skolem_depth(), 1);
}

#[test]
fn fixed_frontiers_keep_a_finite_witness_set() {
    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
        let certificate = program(true, false, false, false)
            .check_weak_acyclicity_with_equality_mode(mode)
            .unwrap();
        assert_eq!(certificate.special_edges(), 0);
        assert_eq!(certificate.skolem_depth(), 0);
    }
}

#[test]
fn several_clock_frontier_variables_add_one_control_edge_per_witness_slot() {
    let head = existential(
        &["w"],
        vec![
            atom("output", vec![var("w")]),
            atom("observed", vec![var("t"), var("u")]),
        ],
    );
    let program = Program::try_new(vec![Rule::new(
        head,
        vec![
            Literal::Positive(atom("seed", vec![var("x")])),
            bind("t", BindExpr::Now),
            bind("u", BindExpr::Now),
        ],
    )])
    .unwrap();
    let certificate = program.check_weak_acyclicity().unwrap();
    assert_eq!(certificate.special_edges(), 3);
}
