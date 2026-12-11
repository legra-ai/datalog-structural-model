//! Program-domain v2 head identities use fixed-width fields on every target.
mod support;

use datalog_structural_model::{
    EqualityMode, Program, Rule, RuleHead, TerminationCriterion, ValidationContract,
    ValidationLimits,
};
use support::build::{atom, conjunction, constant, disjunction, existential, var};

#[test]
fn authored_head_vectors_use_fixed_width_markers() {
    // These are independently encoded program-domain v2 head vectors.
    let cases = [
        (
            "atomic",
            RuleHead::Atom(atom("p", vec![constant("a")])),
            "7e1bd4da49613de71c0fe19354645597b8923ab376ecb5142e5c9acbd1ae6101",
        ),
        (
            "conjunction",
            RuleHead::Conjunction(conjunction(vec![
                atom("p", vec![constant("a")]),
                atom("q", vec![constant("a")]),
            ])),
            "065bdb2c8895526b829ca46acfd7c71196565fc0e95e7bac91a6824e4e4fb223",
        ),
        (
            "existential",
            existential(&["z"], vec![atom("p", vec![var("z")])]),
            "a350a9c6f65a9254cf5686bacc9afab1e31247c52455a9957e1df82ed552f61e",
        ),
        (
            "disjunction",
            disjunction(vec![
                vec![atom("p", vec![constant("a")])],
                vec![atom("q", vec![constant("a")])],
            ]),
            "16fc40fbec0a23abecdaf6db6830e52d55e533ab73a5818265a4e1a075e8d8f8",
        ),
        (
            "falsum",
            RuleHead::Falsum,
            "2681d85acdc5e509ca4b9b0d4451e5a152208198e46298cb34c4d07d0a690f97",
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
        "bed7ccd170d15b199ac53fa0647f5b0685cc81322229af1493b52735ac335973"
    );
    assert_eq!(
        support::contract_preimage::digest(
            &program,
            EqualityMode::Default,
            ValidationLimits::standard(),
            2
        ),
        "d2bdeda314d47146579f734c4bbca25955a3f2379067db59498612f7b9c1365c"
    );
    assert_eq!(
        support::contract_preimage::digest(
            &program,
            EqualityMode::Default,
            ValidationLimits::standard(),
            3
        ),
        "706db56f9a159a169ca62245811040988e071d4ec2f3cb816461c6c5c412edcc"
    );
    assert_eq!(
        support::contract_preimage::digest(
            &program,
            EqualityMode::Default,
            ValidationLimits::standard(),
            4
        ),
        "1602d786ba7ad6fabe5e89ab4a596f0cd1906a9ad88ad9dd4cf0809ea64ad984"
    );
    assert_eq!(
        contract.digest_for(&program).to_string(),
        "1f8f3793853e39d568b1e27d0dca66d62dec1d97bae8696103c01d35a9e87936",
        "contract on {}-bit target",
        usize::BITS,
    );
}
