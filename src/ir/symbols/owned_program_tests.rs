//! Rejected construction must free, rather than forget, every owned leaf.
use crate as datalog_structural_model;
use std::sync::Arc;
include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/support/owned_program_fixture.rs"
));

#[test]
fn checked_constructors_release_each_owned_fixture_leaf() {
    for constructor in ["program", "rule"] {
        for shape in [
            "aggregate",
            "head",
            "filter",
            "scalar",
            "boolean",
            "timezone-value",
            "timezone-target",
            "geographic",
            "temporal-year",
            "temporal-offset",
            "aggregate-input",
            "accepted-scalar",
        ] {
            let leaf = ConstantSymbol::new("owned-constructor-weak-witness");
            let weak = Arc::downgrade(&leaf.value);
            let program = fixture(shape, 4, leaf);
            let expected = program.validate();
            let actual = if constructor == "program" {
                Program::try_new(program.rules).map(|value| value.rules)
            } else {
                let mut rules = program.rules;
                let Rule { head, body } = rules.pop().unwrap();
                Rule::try_new(head, body).map(|rule| vec![rule])
            };
            assert_eq!(actual.as_ref().map(|_| ()).map_err(Clone::clone), expected);
            if let Ok(rules) = actual {
                release_accepted_scalar(rules);
            }
            assert!(
                weak.upgrade().is_none(),
                "{constructor}:{shape} retained its leaf"
            );
        }
    }
}
