//! Literal datatype access remains explicit inside scalar expression trees.
use datalog_structural_model::{
    Atom, BindExpr, BindingKind, DatalogCapabilities, DatalogFeature, DatalogProfile, EqualityMode,
    Literal, PredicateSymbol, ProfileCheckError, Program, Rule, Term, ValidationLimits,
    VariableSymbol,
};

const DATATYPE: &str = r#"{"Datatype":{"Term":{"Variable":"x"}}}"#;
const COALESCE: &str =
    r#"{"Coalesce":[{"Datatype":{"Term":{"Variable":"x"}}},{"Term":{"Constant":"fallback"}}]}"#;

fn program(expression: &str, recursive: bool) -> Program {
    let atom = |name: &str, variable: &str| Atom {
        predicate: PredicateSymbol::new(name),
        terms: vec![Term::Variable(VariableSymbol::new(variable))],
    };
    Program::try_new(vec![Rule::new(
        atom(if recursive { "input" } else { "output" }, "out"),
        vec![
            Literal::Positive(atom("input", "x")),
            Literal::Bind {
                var: VariableSymbol::new("out"),
                expr: serde_json::from_str(expression).unwrap(),
            },
        ],
    )])
    .unwrap()
}

#[test]
fn datatype_and_its_lazy_enclosing_expression_round_trip() {
    for expression in [DATATYPE, COALESCE] {
        let p = program(expression, false);
        assert_eq!(p.rules[0].body.len(), 2, "no operand hoisting");
        let json: Program = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        let binary: Program = postcard::from_bytes(&postcard::to_allocvec(&p).unwrap()).unwrap();
        assert_eq!(p, json);
        assert_eq!(p, binary);
        assert_eq!(p.digest(), binary.digest());
    }
}

#[test]
fn language_access_does_not_admit_datatype_access() {
    let datatype: BindingKind = serde_json::from_str(r#""Datatype""#).unwrap();
    let feature = DatalogFeature::Binding(datatype);
    let supported = DatalogCapabilities::positive()
        .with(DatalogFeature::Binding(BindingKind::Term))
        .with(DatalogFeature::Binding(BindingKind::Lang));
    let p = program(DATATYPE, false);
    match p.validate_for(&DatalogProfile::new(supported, EqualityMode::Default)) {
        Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
            error.missing(),
            &DatalogCapabilities::positive().with(feature)
        ),
        result => panic!("expected exact datatype admission rejection: {result:?}"),
    }
    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
        p.validate_for(&DatalogProfile::new(p.required_capabilities(), mode))
            .unwrap();
    }
    assert!(BindingKind::ALL.contains(&datatype));
    assert!(DatalogCapabilities::all_model_features().contains(&feature));
}

#[test]
fn datatype_operands_remain_visible_to_variable_safety() {
    let mut p = program(COALESCE, false);
    let Literal::Bind { expr, .. } = &p.rules[0].body[1] else {
        panic!("expected binding")
    };
    assert_eq!(
        expr.variables(),
        [VariableSymbol::new("x")].into_iter().collect()
    );
    p.rules[0].body.remove(0);
    assert!(p.validate().is_err());
    assert!(serde_json::from_str::<Program>(&serde_json::to_string(&p).unwrap()).is_err());
    assert!(postcard::from_bytes::<Program>(&postcard::to_allocvec(&p).unwrap()).is_err());
}

#[test]
fn datatype_does_not_hide_structural_terms_from_limits() {
    let p = program(
        r#"{"Datatype":{"Term":{"TripleTerm":{"predicate":"quoted","terms":[{"Variable":"x"}]}}}}"#,
        false,
    );
    let profile = DatalogProfile::new(p.required_capabilities(), EqualityMode::Default)
        .with_limits(ValidationLimits::standard().with_triple_term_nesting(0));
    assert!(matches!(
        p.validate_for(&profile),
        Err(ProfileCheckError::InvalidProgram(_))
    ));
}

#[test]
fn datatype_does_not_hide_clock_operands_from_conservative_analysis() {
    let p = program(r#"{"Datatype":"Now"}"#, true);
    for mode in [EqualityMode::Default, EqualityMode::SameAs] {
        assert!(p.check_weak_acyclicity_with_equality_mode(mode).is_err());
    }
}

#[test]
fn appended_datatype_tag_and_independent_digest_vectors_are_frozen() {
    let expression: BindExpr = serde_json::from_str(DATATYPE).unwrap();
    assert_eq!(
        postcard::to_allocvec(&expression).unwrap(),
        [45, 0, 0, 1, b'x']
    );
    let kind: BindingKind = serde_json::from_str(r#""Datatype""#).unwrap();
    assert_eq!(expression.kind(), kind);
    assert_eq!(postcard::to_allocvec(&kind).unwrap(), [45]);
    for (expression, expected) in [
        (
            DATATYPE,
            "a96e8ae9106c97dccd4fb5769a062f7e839cd8101d2ab0f42f6be8025f6ccf96",
        ),
        (
            COALESCE,
            "05cd3da2c398dc6281d6d52d3a1ed2c94ea994d4496b638be023d81b8580140a",
        ),
    ] {
        assert_eq!(program(expression, false).digest().to_string(), expected);
    }
}

#[test]
fn existing_language_operation_keeps_its_identity() {
    let expression = r#"{"Lang":{"Term":{"Variable":"x"}}}"#;
    assert_eq!(
        program(expression, false).digest().to_string(),
        "f38f27a6bc3541e2b3ebe856ca8a2556d1a8bb876928d5aab696b61baa3ccdc0"
    );
    assert_eq!(postcard::to_allocvec(&BindExpr::Now).unwrap(), [38]);
}
