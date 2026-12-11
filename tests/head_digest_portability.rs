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
            "b7d2211a6a38eef571ce9e39b24e14c04b650d5e9899f33dee23861eb6415766",
        ),
        (
            "conjunction",
            RuleHead::Conjunction(conjunction(vec![
                atom("p", vec![constant("a")]),
                atom("q", vec![constant("a")]),
            ])),
            "aa90767b7a8b2b60f7218a5d3a88dec2118ae1c6569cb4a79e8dc6d1ac3b403c",
        ),
        (
            "existential",
            existential(&["z"], vec![atom("p", vec![var("z")])]),
            "daaa52957f0308f3dfed990a4e7e7d69d26ca27032bfba4e97fd20017baefa96",
        ),
        (
            "disjunction",
            disjunction(vec![
                vec![atom("p", vec![constant("a")])],
                vec![atom("q", vec![constant("a")])],
            ]),
            "c92bb240006ce0711569b96d5169f117519af3715393f71366abc3180ad27eb8",
        ),
        (
            "falsum",
            RuleHead::Falsum,
            "fed7eeb8bc476b9c14316b840ecc62c4eed8116c1765ad7cf127e464ed343d9e",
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
        "9663c82a37945008674e7e3c711b1a3d8a6a47c51541e61ab73b1e6648b7b569",
        "contract on {}-bit target",
        usize::BITS,
    );
}
