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
        "ccb30dd18580188e8d089c4a9bb3d882919d0c16c96f64e16dea6c965685da5a",
    ),
    (
        "ancestor",
        "1150c9d5634a3721803604878bfdb4a2c3d2a3486b735b876f8549dac593c123",
    ),
    (
        "empty",
        "eab3c9c6dc36b8ee19062dcfaafc880906ca47b48a8255eaaa4d1dc092fa0d08",
    ),
    (
        "filter_and_bind",
        "cd896dc60fbe03a5c7ef28c06d3ba72b6c0432fc9dc6455472ae6182bb9de251",
    ),
    (
        "stratified_negation",
        "56f51d3483fcd0fd4d1d124b24ddd95a71e610549dfb9effa06f21a714a7ce09",
    ),
    (
        "triple_terms_and_skolem",
        "2790a48bec832a0761901efb88215b36ed32bf95c962bf239416d4afe17600ff",
    ),
];

const OPERATORS: &str = "4dbc79f3b1acda1ab2e6a3720dfd631c3342d242d289f4b8dfd3b13bd104bb0d";
const CONTRACT_STANDARD: &str = "4ff3eb14f9236abe839a96660102092fd8ef7154364ee7c784209264acaed4a0";
const CONTRACT_SAME_AS_TIGHT: &str =
    "ef2e1e34fd659c01f3cdcf5406a0ee1dcd89ec426a6c5b17c4cf7d71cf164110";

const CONTRACT_STANDARD_LAW2: &str =
    "b023e9fdb2bff00b94ebb4d58751d6e0d016716d86077be2c8eb0d5677ec58ac";
const CONTRACT_SAME_AS_TIGHT_LAW2: &str =
    "4ba57ad742c6060d8eb55cb86b277bf3253e73dd96604eb886e4c9d78dd30490";

const CONTRACT_STANDARD_LAW3: &str =
    "aab8c5b87d78bf6f07f3c8139ea3bb12f3d05e3597e8ca86c1188729e47343bb";
const CONTRACT_SAME_AS_TIGHT_LAW3: &str =
    "680fed5427b2d6e76adbddac97139e6b3f38daed08b22684b9d621bb6d2240c2";

const CONTRACT_STANDARD_LAW4: &str =
    "4834a871cae7f124a70ddce8bbc2f893af37a49661a808754f28264d545eb98f";
const CONTRACT_SAME_AS_TIGHT_LAW4: &str =
    "912f1c3d35d2caf974e211af0a3a0b93ed094126fb5c3986096a8de4d4f0ea2b";

const CONTRACT_STANDARD_LAW5: &str =
    "fa03372523b441d55fe1436749ec83ca6281d39d8ddb8109f18a6d2b7a824584";
const CONTRACT_SAME_AS_TIGHT_LAW5: &str =
    "3303170866ea893253b65a27a5caca8e5061ac32926ce977f664449e944eaff7";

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
