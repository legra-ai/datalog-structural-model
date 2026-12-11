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
            "20f24a6bfaa7bc77b83fa2e404d4debe82f922ff2ba77639ec49e68e8ccc7aaf",
            "e9d8e2d8b7d2b60538fa6d531b9ebfa35d118a383f597bb170d057a8ff3c4837",
        ),
        (
            "Uuid",
            54u8,
            "8f6dc5762ec2f6f525ac973b9a78aa78e1f542107be37810504ac69707404b9b",
            "3f5ccd838438203592f67a8d8d2a2c3d2995af31aea83e6d456d330ac5b24b09",
        ),
        (
            "StrUuid",
            55u8,
            "1dd96b2e341d4c8a52c7ffca3efa9cd4b88218ce44b0028912ce132af57cba8f",
            "ee5138ba15e9f83beeb2db7433d56cfc470178f07d49b40f23d2d468aedcf085",
        ),
        (
            "FreshBNode",
            56u8,
            "a12afa03e912fb34a4123025d2be09ae8ba45478f56eed8a00092947f75c1b10",
            "14e951802be41b527ae4ef46bcf9c3e9006e1448fba0b5837551634d8b8f2228",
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
        "3b67521484703d641b0aba871ebc123ffc112700011c066fb36ff7d5bd19ff02"
    );
    assert_eq!(
        program(coalesce(BindExpr::Now)).digest().to_string(),
        "34f2a89e39af8be0c6134f17027bd96e8524eebb9ba19aa1e16415b401dc48ac"
    );
}
