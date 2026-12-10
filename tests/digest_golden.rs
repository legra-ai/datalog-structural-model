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
        "c908dab07a911cf906d2f00f1d2b468840f69ad1e34dffe04d3302e7515fcad5",
    ),
    (
        "ancestor",
        "8fefaaf10c83bfaf3764aa671955ec3ea9666d52ad6f502c15802fb4c8f09538",
    ),
    (
        "empty",
        "f0bd0140682e34745667ced501c925490d9d6c1dcd9bd56f6e0048108544b6cf",
    ),
    (
        "filter_and_bind",
        "7097c51efe0085ddbfcb8298876b82c951ae2d2a6b40ae6637bd3ce2802cab66",
    ),
    (
        "stratified_negation",
        "05dcd0a5f62ac0f8755c5ff0abe74c7afe7ab8cad3985cf1f6d7e166e35f8613",
    ),
    (
        "triple_terms_and_skolem",
        "0c4aa75147e652540c6046b6833f6b51ac0b2cc208571f69a3bc3b13290e836d",
    ),
];

const OPERATORS: &str = "5d1a226d248078cfb1571954c9eec4e0ba5d2726bef5d3cad577e8f3dc6fc188";
const CONTRACT_STANDARD: &str = "1d858cc90ffa22f10252ea6d8aa93fdc4addba50a9bbada68eaa8a9f847e0df3";
const CONTRACT_SAME_AS_TIGHT: &str =
    "b67cdd05299df6c7eb8fd563d5fb160aa05ffa283a8de4b199bcf9115a2a0627";

const CONTRACT_STANDARD_LAW2: &str =
    "016740dbf8a085657f3856a16c666803f8672eb6d004cd4881f50cbc45e0e086";
const CONTRACT_SAME_AS_TIGHT_LAW2: &str =
    "ab0afc8b09645ea222eab7b115e4f7b15510819856c85518a1226928a7408385";

const CONTRACT_STANDARD_LAW3: &str =
    "4ab825c3963cabeae128909bd2c784440c7638780fd5085d9cdbe7f4351dcec1";
const CONTRACT_SAME_AS_TIGHT_LAW3: &str =
    "3bf219d9ecd34e58ced8ae4c438ffe634cc3b1773dab2ac553ff2f645eb482b1";

const CONTRACT_STANDARD_LAW4: &str =
    "e968272006d0796eb5aafd11e6e0edc1d23aa700ff6cccca6e102b826e589e3f";
const CONTRACT_SAME_AS_TIGHT_LAW4: &str =
    "65008c63584b61fc31a1997bbcd29a062d5af09e8c5cfff4455e822da0cb8503";

const CONTRACT_STANDARD_LAW5: &str =
    "320e9fc64b3fcd8cc4ce2312cbbf4e77749e9ef06a1c2f901bb7e275d7116c96";
const CONTRACT_SAME_AS_TIGHT_LAW5: &str =
    "3be03df140d32ddab062bfe300ccd88a945383fd50d0822316e645ce348e07e2";

fn golden_program(name: &str) -> Program {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden")
        .join(format!("{name}.json"));
    let text = std::fs::read_to_string(&path).unwrap();
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn golden_postcard(name: &str) -> Program {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden")
        .join(format!("{name}.postcard"));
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
        standard.digest_for(&program),
        CONTRACT_STANDARD_LAW5,
    );
    assert_frozen(
        "contract-same-as-tight-law5",
        tight.digest_for(&program),
        CONTRACT_SAME_AS_TIGHT_LAW5,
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
