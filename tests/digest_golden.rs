//! Frozen `ProgramDigest` and `ContractDigest` values. A digest is a published
//! identity: if one of these assertions fails, the identity changed. Never
//! update a constant to make it pass; a deliberate encoding change takes a new
//! versioned domain tag and a new set of constants.
//! Termination law versions are inputs: a new law preserves the historical
//! vectors and adds new ones under the unchanged encoding domain.
mod support;

use std::path::PathBuf;

use datalog_structural_model::{
    BindExpr, BuiltinFilter, ContractDigest, EqualityMode, Literal, Program, ProgramDigest, Rule,
    TerminationCriterion, ValidationContract, ValidationLimits, VariableSymbol,
};
use support::build::{atom, constant, var};

/// Digests of the serialized corpus under `tests/golden`.
const CORPUS: [(&str, &str); 6] = [
    (
        "aggregate",
        "faa3e598fdd87880c9f99b6eded5e37ce34b168d653f7e9f0d1a0157a088324e",
    ),
    (
        "ancestor",
        "ba11ed6b86a86f9f3a464418c83537208677d580325661290b53a77a4122d556",
    ),
    (
        "empty",
        "21cecca25919714474f5c94c9e5800eff27015d03c4483f5914014be512d3372",
    ),
    (
        "filter_and_bind",
        "06ac49aa3c0f833c3ea914197c754d8f1926698fcf5d377bf5d00d783936aee7",
    ),
    (
        "stratified_negation",
        "4fd12e8b6ed3fb14ec58c2606156c6759996e9066fb2fa50a9d4abf01495a081",
    ),
    (
        "triple_terms_and_skolem",
        "97340fd4f0acb246b1eb1a30f407fb98e81ccb63cfd080b8e22d1644e4063549",
    ),
];

const OPERATORS: &str = "aee062c3d4c7faf9a72ad2e0123b777a961d7dc83752c3c8d21880c86cd6fc4c";
const CONTRACT_STANDARD: &str = "3d09fe2a586f1fd36b62b9d32cc77171d076b900c4877a8c2d2a394ac98be821";
const CONTRACT_SAME_AS_TIGHT: &str =
    "cfdbfa6519c35df687785a65be7a3045c00e65ded9cd489aae32effa1624e851";

const CONTRACT_STANDARD_LAW2: &str =
    "5343955e262e89b4e13eef8060296b074ad417eea8fde8397279e65a781d839f";
const CONTRACT_SAME_AS_TIGHT_LAW2: &str =
    "7133c2ecaa0098852bc5a82f1aa98db9395196f91a6d4ffd24b171edd98bd0ac";

const CONTRACT_STANDARD_LAW3: &str =
    "6c4134b029b6aa0143f327d840ad3bf086bb9a01cab41ba3afcd20c66778f736";
const CONTRACT_SAME_AS_TIGHT_LAW3: &str =
    "9542e1e6ea64c10a1d0b335451564b4a2ac2678c86744f020d862067208793d0";

const CONTRACT_STANDARD_LAW4: &str =
    "0b3f8f0c2f9371859f60c3ffac9843fbe0e7140269b59ee64c5ff3545f5670bc";
const CONTRACT_SAME_AS_TIGHT_LAW4: &str =
    "6cff3c5de86a42eb195bb7e8c9f19ae50cde07e586e3520826d8de706e73564f";

const CONTRACT_STANDARD_LAW5: &str =
    "6da1f66ea1375584387c3f875ac8ce316a9a1703cf4f629ae011f2047b2156e9";
const CONTRACT_SAME_AS_TIGHT_LAW5: &str =
    "bd49e838e02c78dece5f5136bac2a594ecf31436d46d41092646a0beac1e8a3e";

const CONTRACT_STANDARD_LAW6: &str =
    "49d147978b3a761c2c1f45a7c98f8e0fb0e9071781845918b7f17a26acba1b2c";
const CONTRACT_SAME_AS_TIGHT_LAW6: &str =
    "9b54055407f8132bda820b78ec81be9ce4c76c4b486d3300b12be04b8845ab90";

fn golden_program(name: &str) -> Program {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden")
        .join(format!(
            "{name}{}.json",
            if name == "aggregate" { "_v4" } else { "" }
        ));
    let text = std::fs::read_to_string(&path).unwrap();
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn golden_postcard(name: &str) -> Program {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden")
        .join(format!(
            "{name}{}.postcard",
            if name == "aggregate" { "_v4" } else { "" }
        ));
    postcard::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

fn term(name: &str) -> Box<BindExpr> {
    Box::new(BindExpr::Term(var(name)))
}

/// Exercises the optional and n-ary filter and expression encodings.
fn operators() -> Program {
    Program::try_new(vec![Rule::new(
        atom("out", vec![var("n"), var("joined"), var("part")]),
        vec![
            Literal::Positive(atom("name", vec![var("n")])),
            Literal::Filter(BuiltinFilter::RegexMatch {
                value: var("n"),
                pattern: constant("^a"),
                flags: Some(constant("i")),
            }),
            Literal::Filter(BuiltinFilter::Or(
                Box::new(BuiltinFilter::IsLiteral(var("n"))),
                Box::new(BuiltinFilter::Not(Box::new(BuiltinFilter::IsBlank(var(
                    "n",
                ))))),
            )),
            Literal::Bind {
                var: VariableSymbol::new("joined"),
                expr: BindExpr::Concat(vec![*term("n"), BindExpr::Term(constant("-")), *term("n")]),
            },
            Literal::Bind {
                var: VariableSymbol::new("part"),
                expr: BindExpr::SubStr {
                    value: term("joined"),
                    start: Box::new(BindExpr::Term(constant("1"))),
                    len: None,
                },
            },
        ],
    )])
    .unwrap()
}

fn assert_frozen(name: &str, actual: impl std::fmt::Display, expected: &str) {
    let actual = actual.to_string();
    assert_eq!(
        actual, expected,
        "the published identity of `{name}` changed: a moved digest is a changed published \
         identity; introduce a new versioned domain tag instead of editing this constant"
    );
}

#[test]
fn corpus_program_digests_are_frozen() {
    for (name, expected) in CORPUS {
        let program = golden_program(name);
        assert_frozen(name, program.digest(), expected);
        assert_eq!(
            golden_postcard(name).digest(),
            program.digest(),
            "{name}: postcard"
        );
    }
}

#[test]
fn operator_program_digest_is_frozen() {
    assert_frozen("operators", operators().digest(), OPERATORS);
}

#[test]
fn contract_digests_are_frozen() {
    let program = golden_program("ancestor");
    let standard = ValidationContract::new(
        EqualityMode::Default,
        ValidationLimits::standard(),
        TerminationCriterion::WeaklyAcyclic,
    );
    let tight = ValidationContract::new(
        EqualityMode::SameAs,
        ValidationLimits::standard().with_rules(8),
        TerminationCriterion::WeaklyAcyclic,
    );
    // Freeze complete law-1 inputs independently of the current criterion.
    assert_frozen(
        "contract-standard-law1",
        support::contract_preimage::digest(
            &program,
            EqualityMode::Default,
            ValidationLimits::standard(),
            1,
        ),
        CONTRACT_STANDARD,
    );
    assert_frozen(
        "contract-same-as-tight-law1",
        support::contract_preimage::digest(
            &program,
            EqualityMode::SameAs,
            ValidationLimits::standard().with_rules(8),
            1,
        ),
        CONTRACT_SAME_AS_TIGHT,
    );
    assert_frozen(
        "contract-standard-law2",
        support::contract_preimage::digest(
            &program,
            EqualityMode::Default,
            ValidationLimits::standard(),
            2,
        ),
        CONTRACT_STANDARD_LAW2,
    );
    assert_frozen(
        "contract-same-as-tight-law2",
        support::contract_preimage::digest(
            &program,
            EqualityMode::SameAs,
            ValidationLimits::standard().with_rules(8),
            2,
        ),
        CONTRACT_SAME_AS_TIGHT_LAW2,
    );
    assert_frozen(
        "contract-standard-law3",
        support::contract_preimage::digest(
            &program,
            EqualityMode::Default,
            ValidationLimits::standard(),
            3,
        ),
        CONTRACT_STANDARD_LAW3,
    );
    assert_frozen(
        "contract-same-as-tight-law3",
        support::contract_preimage::digest(
            &program,
            EqualityMode::SameAs,
            ValidationLimits::standard().with_rules(8),
            3,
        ),
        CONTRACT_SAME_AS_TIGHT_LAW3,
    );
    assert_frozen(
        "contract-standard-law4",
        support::contract_preimage::digest(
            &program,
            EqualityMode::Default,
            ValidationLimits::standard(),
            4,
        ),
        CONTRACT_STANDARD_LAW4,
    );
    assert_frozen(
        "contract-same-as-tight-law4",
        support::contract_preimage::digest(
            &program,
            EqualityMode::SameAs,
            ValidationLimits::standard().with_rules(8),
            4,
        ),
        CONTRACT_SAME_AS_TIGHT_LAW4,
    );
    assert_frozen(
        "contract-standard-law5",
        support::contract_preimage::digest(
            &program,
            EqualityMode::Default,
            ValidationLimits::standard(),
            5,
        ),
        CONTRACT_STANDARD_LAW5,
    );
    assert_frozen(
        "contract-same-as-tight-law5",
        support::contract_preimage::digest(
            &program,
            EqualityMode::SameAs,
            ValidationLimits::standard().with_rules(8),
            5,
        ),
        CONTRACT_SAME_AS_TIGHT_LAW5,
    );
    assert_frozen(
        "contract-standard-law6",
        standard.digest_for(&program),
        CONTRACT_STANDARD_LAW6,
    );
    assert_frozen(
        "contract-same-as-tight-law6",
        tight.digest_for(&program),
        CONTRACT_SAME_AS_TIGHT_LAW6,
    );
}

#[test]
fn contract_digest_differs_from_program_digest() {
    let program = golden_program("ancestor");
    let contract = ValidationContract::new(
        EqualityMode::Default,
        ValidationLimits::standard(),
        TerminationCriterion::WeaklyAcyclic,
    );
    assert_ne!(
        contract.digest_for(&program).as_bytes(),
        program.digest().as_bytes()
    );
}

#[test]
fn digest_text_round_trips_and_rejects_bad_input() {
    let digest = golden_program("ancestor").digest();
    let text = digest.to_string();
    assert_eq!(text.len(), 64);
    assert_eq!(text.parse::<ProgramDigest>().unwrap(), digest);
    assert!(text.to_uppercase().parse::<ProgramDigest>().is_err());
    assert!(text[1..].parse::<ContractDigest>().is_err());
}

#[test]
fn term_and_literal_kinds_are_distinguished() {
    let body = atom("p", vec![var("x")]);
    let head = atom("q", vec![var("x")]);
    let positive = Program {
        rules: vec![Rule::new(
            head.clone(),
            vec![Literal::Positive(body.clone())],
        )],
    };
    let negative = Program {
        rules: vec![Rule::new(head, vec![Literal::Negative(body)])],
    };
    assert_ne!(positive.digest(), negative.digest());
    let variable = Program {
        rules: vec![Rule::positive(atom("q", vec![var("x")]), vec![])],
    };
    let constant_term = Program {
        rules: vec![Rule::positive(atom("q", vec![constant("x")]), vec![])],
    };
    assert_ne!(variable.digest(), constant_term.digest());
}
