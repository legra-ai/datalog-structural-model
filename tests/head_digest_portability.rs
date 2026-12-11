//! Program-domain v2 head identities use fixed-width fields on every target.
mod support;

use datalog_structural_model::{
    EqualityMode, Program, Rule, RuleHead, TerminationCriterion, ValidationContract,
    ValidationLimits,
};
use support::build::{atom, conjunction, constant, disjunction, existential, var};

#[test]
fn authored_head_vectors_use_fixed_width_markers() {
    // These are independently encoded program-domain v3 head vectors.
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
    // Historical laws remain frozen inputs; law 6 is a different contract.
    assert_eq!(
        support::contract_preimage::digest(
            &program,
            EqualityMode::Default,
            ValidationLimits::standard(),
            1,
        ),
        "6a4e9423cf906f2bac9a5a2d02c6da20156baefd983632cd56d2e36affb6ed7a"
    );
    assert_eq!(
        support::contract_preimage::digest(
            &program,
            EqualityMode::Default,
            ValidationLimits::standard(),
            2
        ),
        "afb1e3e2dccc31684232bcaaf1fe4fa2f615633aefdac3fc1c05223397504ce1"
    );
    assert_eq!(
        support::contract_preimage::digest(
            &program,
            EqualityMode::Default,
            ValidationLimits::standard(),
            3
        ),
        "1b602889950cc622b66a24abea51f01a9e0d65b2af6c540cc9f3b188dcff6fb1"
    );
    assert_eq!(
        support::contract_preimage::digest(
            &program,
            EqualityMode::Default,
            ValidationLimits::standard(),
            4
        ),
        "2d0c36f5f199cdacfda602aa8417f7235b755b3893a704e547a576099425eaf6"
    );
    assert_eq!(
        support::contract_preimage::digest(
            &program,
            EqualityMode::Default,
            ValidationLimits::standard(),
            5
        ),
        "9663c82a37945008674e7e3c711b1a3d8a6a47c51541e61ab73b1e6648b7b569"
    );
    assert_eq!(
        contract.digest_for(&program).to_string(),
        "b0510ac09631d32ff4341b0b4103cedf40aa0f19b67494f646a74555907fdca0",
        "contract on {}-bit target",
        usize::BITS,
    );
}
