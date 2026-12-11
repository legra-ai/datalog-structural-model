//! Nullary value generators retain exact operation and transport identity.
use datalog_structural_model::{
    Atom, BindExpr, BindingKind, DatalogCapabilities, DatalogFeature, DatalogProfile, EqualityMode,
    Literal, PredicateSymbol, ProfileCheckError, Program, Rule, Term, VariableSymbol,
};

macro_rules! generated_leaf {
    ($test:ident, $name:literal) => {
        #[test]
        fn $test() {
            let wire = format!("\"{}\"", $name);
            let expr: BindExpr =
                serde_json::from_str(&wire).expect("missing standard function form");
            let kind: BindingKind = serde_json::from_str(&wire).unwrap();
            assert_eq!(expr.kind(), kind);
            assert!(expr.variables().is_empty());
            assert!(
                DatalogCapabilities::all_model_features().contains(&DatalogFeature::Binding(kind))
            );
            assert_eq!(
                serde_json::from_str::<BindExpr>(&serde_json::to_string(&expr).unwrap()).unwrap(),
                expr
            );
            assert_eq!(
                postcard::from_bytes::<BindExpr>(&postcard::to_allocvec(&expr).unwrap()).unwrap(),
                expr
            );
        }
    };
}
generated_leaf!(rand_is_a_nullary_scalar_form, "Rand");
generated_leaf!(uuid_is_a_nullary_scalar_form, "Uuid");
generated_leaf!(string_uuid_is_a_nullary_scalar_form, "StrUuid");
generated_leaf!(fresh_blank_is_distinct_from_the_labelled_form, "FreshBNode");

#[test]
fn existing_clock_and_labelled_blank_forms_are_the_positive_controls() {
    let clock: BindExpr = serde_json::from_str(r#""Now""#).unwrap();
    let labelled: BindExpr =
        serde_json::from_str(r#"{"BNode":{"Term":{"Constant":"label"}}}"#).unwrap();
    assert_eq!(clock.kind(), BindingKind::Now);
    assert_eq!(labelled.kind(), BindingKind::BNode);
}

#[test]
fn existing_clock_and_labelled_blank_capabilities_do_not_admit_new_generators() {
    let supported = DatalogCapabilities::positive()
        .with(DatalogFeature::Binding(BindingKind::Term))
        .with(DatalogFeature::Binding(BindingKind::Now))
        .with(DatalogFeature::Binding(BindingKind::BNode));
    for name in ["Rand", "Uuid", "StrUuid", "FreshBNode"] {
        let wire = format!("\"{name}\"");
        let kind: BindingKind = serde_json::from_str(&wire).unwrap();
        let program = Program::try_new(vec![Rule::new(
            Atom {
                predicate: PredicateSymbol::new("out"),
                terms: vec![Term::Variable(VariableSymbol::new("out"))],
            },
            vec![Literal::Bind {
                var: VariableSymbol::new("out"),
                expr: serde_json::from_str(&wire).unwrap(),
            }],
        )])
        .unwrap();
        for mode in [EqualityMode::Default, EqualityMode::SameAs] {
            match program.validate_for(&DatalogProfile::new(supported.clone(), mode)) {
                Err(ProfileCheckError::Unsupported(error)) => assert_eq!(
                    error.missing(),
                    &DatalogCapabilities::positive().with(DatalogFeature::Binding(kind)),
                ),
                result => panic!("expected exact generator admission failure: {result:?}"),
            }
            program
                .validate_for(&DatalogProfile::new(program.required_capabilities(), mode))
                .unwrap();
        }
        let unary = format!(r#"{{"{name}":{{"Term":{{"Constant":"operand"}}}}}}"#);
        assert!(serde_json::from_str::<BindExpr>(&unary).is_err());
    }
}
