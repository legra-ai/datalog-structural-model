//! Published v1 head identities use fixed-width fields on every target.
mod support;

use datalog_structural_model::{
    EqualityMode, Program, Rule, RuleHead, TerminationCriterion, ValidationContract,
    ValidationLimits,
};
use support::build::{atom, conjunction, constant, disjunction, existential, var};

#[test]
fn authored_head_vectors_use_fixed_width_markers() {
    // These are the documented v1 encodings, preserved from published 64-bit output.
    let cases = [
        (
            "atomic",
            RuleHead::Atom(atom("p", vec![constant("a")])),
            "a920961e7f71989e0e8871a558397cf0c772f1a811334f847b4545cf9cb265eb",
        ),
        (
            "conjunction",
            RuleHead::Conjunction(conjunction(vec![
                atom("p", vec![constant("a")]),
                atom("q", vec![constant("a")]),
            ])),
            "ea4c95d26aafb6e736e78b7bcb99e5b11a006de0d5b04bc24bbb6c63c770a8d1",
        ),
        (
            "existential",
            existential(&["z"], vec![atom("p", vec![var("z")])]),
            "856a0286da43d601f5451d0a9ed3c94586a333bb1af458773e129e21e287cb72",
        ),
        (
            "disjunction",
            disjunction(vec![
                vec![atom("p", vec![constant("a")])],
                vec![atom("q", vec![constant("a")])],
            ]),
            "148ee51f2b41188317c0b516342d54b7c26161e98acb2d67d07dea072aef281e",
        ),
        (
            "falsum",
            RuleHead::Falsum,
            "a1fcb5b516d30b2057408ca157eab87cb91eadd6f11d105c9b6ecb1e029caff0",
        ),
    ];
    for (name, head, expected) in cases {
        let program = Program::try_new(vec![Rule::new(head, vec![])]).unwrap();
        assert_eq!(
            program.digest().to_string(),
            expected,
            "{name} on {}-bit target",
            usize::BITS
        );
    }
}

#[test]
fn validation_contract_retains_the_same_identity_on_every_target() {
    let program = Program::try_new(vec![Rule::new(RuleHead::Falsum, vec![])]).unwrap();
    let contract = ValidationContract::new(
        EqualityMode::Default,
        ValidationLimits::standard(),
        TerminationCriterion::WeaklyAcyclic,
    );
    // Historical laws remain frozen inputs; law 6 is a different contract.
    assert_eq!(
        support::contract_preimage::digest(
            &program,
            EqualityMode::Default,
            ValidationLimits::standard(),
            1,
        ),
        "40cb1585e7b44c1c37080439afbcd313ab6c7ba726c0f5d3bc0f23510affccc5"
    );
    assert_eq!(
        support::contract_preimage::digest(
            &program,
            EqualityMode::Default,
            ValidationLimits::standard(),
            2
        ),
        "c4e8405341b1bcde624e90978912cc4038c12af2a103f2273f1ff2e4f7e497e6"
    );
    assert_eq!(
        support::contract_preimage::digest(
            &program,
            EqualityMode::Default,
            ValidationLimits::standard(),
            3
        ),
        "ce0d9fcd68d5cdfbcb1a57db972c2e55bff81cec75e1914f5d7aa70fc4fbac3d"
    );
    assert_eq!(
        support::contract_preimage::digest(
            &program,
            EqualityMode::Default,
            ValidationLimits::standard(),
            4
        ),
        "0869d84e0e5a5724f7192496fbacc5dc7763ed88e1846c8b0007014e38e93896"
    );
    assert_eq!(
        support::contract_preimage::digest(
            &program,
            EqualityMode::Default,
            ValidationLimits::standard(),
            5
        ),
        "bcb6f26d2a803ffce8467ea179edacf2be21994ba19590554c414b6cefdedb0f"
    );
    assert_eq!(
        contract.digest_for(&program).to_string(),
        "94f8f4f6ba7aa0ccfef68934fe14d4aec833d714a76ec5130dd7e48146c3e614",
        "contract on {}-bit target",
        usize::BITS,
    );
}
