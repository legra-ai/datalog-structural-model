//! Independently encoded per-call generator tags and program identities.
use datalog_structural_model::{
    Atom, BindExpr, BindingKind, ConstantSymbol, Literal, PredicateSymbol, Program, Rule, Term,
    VariableSymbol,
};
fn variable(name: &str) -> Term {
    Term::Variable(VariableSymbol::new(name))
}
fn program(expr: BindExpr) -> Program {
    Program::try_new(vec![Rule::new(
        Atom {
            predicate: PredicateSymbol::new("output"),
            terms: vec![variable("out")],
        },
        vec![
            Literal::Positive(Atom {
                predicate: PredicateSymbol::new("input"),
                terms: vec![variable("x"), variable("y")],
            }),
            Literal::Bind {
                var: VariableSymbol::new("out"),
                expr,
            },
        ],
    )])
    .unwrap()
}
fn coalesce(expr: BindExpr) -> BindExpr {
    BindExpr::Coalesce(vec![
        expr,
        BindExpr::Term(Term::Constant(ConstantSymbol::new("fallback"))),
    ])
}
#[test]
fn appended_tags_and_independent_direct_and_nested_vectors_are_frozen() {
    let cases = [
        (
            "Rand",
            53u8,
            "423b9e71271c3de4e5c46016fbee62f780536174e0e2757fcf94911cc9c4a409",
            "908c75e9da2aa3f266742e671fd51fc19f337cbd9b7e36c363b8c75d142ab84c",
        ),
        (
            "Uuid",
            54u8,
            "6d5db37994c403e29b15d24bada25114da583f8a44acd87ff6a21a89a96bd098",
            "233945cd165f0b8ba49c9531c83d62cde89a4d3152680a9c6b02c574b9e52331",
        ),
        (
            "StrUuid",
            55u8,
            "f3b6f20a576f1664aadb10c1ea53af5ea742578bbf5f0c9ca737d1afc8b71ac3",
            "8106ce66ef133ddec97da48a67674a8d354d9e09184e3f23f95dfbd1aef78103",
        ),
        (
            "FreshBNode",
            56u8,
            "af22aa25bf0a9168e45349fa0fcd7f717ab5d17b90415d9813b5265b1e980c33",
            "bef0aafd839ee88c50f49f94f98bcac9e7552ca805ab9e0356339e3f1ef96d6b",
        ),
    ];
    for (name, tag, direct, nested) in cases {
        let wire = format!("\"{name}\"");
        let expr: BindExpr = serde_json::from_str(&wire).unwrap();
        let kind: BindingKind = serde_json::from_str(&wire).unwrap();
        assert_eq!(postcard::to_allocvec(&expr).unwrap(), vec![tag]);
        assert_eq!(postcard::to_allocvec(&kind).unwrap(), vec![tag]);
        assert_eq!(program(expr.clone()).digest().to_string(), direct);
        assert_eq!(program(coalesce(expr)).digest().to_string(), nested);
    }
}
#[test]
fn existing_now_tags_and_program_identities_are_preserved() {
    assert_eq!(postcard::to_allocvec(&BindExpr::Now).unwrap(), vec![38]);
    assert_eq!(
        program(BindExpr::Now).digest().to_string(),
        "d1e177a20c8980f73542231b3bde0917f6cc9a46e264e6b03a2da7925521e6af"
    );
    assert_eq!(
        program(coalesce(BindExpr::Now)).digest().to_string(),
        "4bcb8a96f3e1c8e071808070b04ffab9caac2c10725ec70a5bf986ea4f2d80f8"
    );
}
