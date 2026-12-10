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
            "0002a54f25217acba477ea4e1f20880be586e70882bd62e6a5f3bce28cd4d7b9",
        ),
        (
            "conjunction",
            RuleHead::Conjunction(conjunction(vec![
                atom("p", vec![constant("a")]),
                atom("q", vec![constant("a")]),
            ])),
            "8d8aa48f7746b626388721761f6fcad7751268c11d57fa9cb5f7ebdee0881d2a",
        ),
        (
            "existential",
            existential(&["z"], vec![atom("p", vec![var("z")])]),
            "59b7cfea901323e6d011c4b600feb5a11d2c6c786ead8b95ec4124395f3bfab2",
        ),
        (
            "disjunction",
            disjunction(vec![
                vec![atom("p", vec![constant("a")])],
                vec![atom("q", vec![constant("a")])],
            ]),
            "72c40d5cf3352b58434f5f21175c4551f58188ac953a8ac0fd6d9d64815afabb",
        ),
        (
            "falsum",
            RuleHead::Falsum,
            "9a1a43d9f6bc01707054c6ea161331d1d5dbd95a17f4c046a486e3dc3508b057",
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
    // Historical laws remain frozen inputs; law 5 is a different contract.
    assert_eq!(
        support::contract_preimage::digest(
            &program,
            EqualityMode::Default,
            ValidationLimits::standard(),
            1,
        ),
        "040ca9053aa0dd1cc8a6a37caa9e4b0235e6585d097ff7ed5646e90359965907"
    );
    assert_eq!(
        support::contract_preimage::digest(
            &program,
            EqualityMode::Default,
            ValidationLimits::standard(),
            2
        ),
        "88ee4fda5f201d54b6ad959b09d1cff58713b44f2e3ba4be4b7584b333823ac5"
    );
    assert_eq!(
        support::contract_preimage::digest(
            &program,
            EqualityMode::Default,
            ValidationLimits::standard(),
            3
        ),
        "085a4cd07458d8ba2f2b347f69597cf07c8cca39597daad9a6aa4fccc22fc0fc"
    );
    assert_eq!(
        support::contract_preimage::digest(
            &program,
            EqualityMode::Default,
            ValidationLimits::standard(),
            4
        ),
        "49609a52c5c790687e426cac3e5817efdf1022eef285095de1a81392b5943cfe"
    );
    assert_eq!(
        contract.digest_for(&program).to_string(),
        "27cb91825ff717bcbf792a9df0c70e3671e8a3d6ff4347918a6c32e0eda03417",
        "contract on {}-bit target",
        usize::BITS,
    );
}
