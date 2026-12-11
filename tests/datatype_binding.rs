// Program digest vectors below use the declared program-digest/v4 domain.
// Operation tags are checked independently; historical v3 vectors remain in Git.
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
            "e324276b11eaebd600de01dbfebbd8a07dd7aa564e9c07fb146e8d48fe52035d",
        ),
        (
            COALESCE,
            "a759ddeecad64a647d9dd8ef299fe038772e08d96ce6ab777241e25a80da0b0d",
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
        "760750082892873d8c17f4500cee4b4bfacac20ce53545290bcc4829556e99e9"
    );
    assert_eq!(postcard::to_allocvec(&BindExpr::Now).unwrap(), [38]);
}
