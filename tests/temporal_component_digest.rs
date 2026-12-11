//! Independent fixed-width identities for every component role and offset shape.
use datalog_structural_model::*;
#[path = "support/temporal_components.rs"]
mod fixture;
use fixture::*;
#[test]
fn independent_temporal_component_program_identities_are_frozen() {
    let mut count = 0;
    for line in include_str!("golden/temporal_component_programs_v4.txt").lines() {
        let (label, expected) = line.split_once(' ').unwrap();
        let (name, suffix) = label
            .strip_prefix("Temporal-")
            .unwrap()
            .split_once('-')
            .unwrap();
        let (field, style) = suffix.split_once('-').unwrap_or(("", suffix));
        let present = style != "Unzoned";
        let operand = match style {
            "Undefined" => r#"{"Coalesce":[]}"#,
            "IriBase" => r#"{"IriWithBase":[{"Term":{"Variable":"x"}},{"Term":{"Variable":"y"}}]}"#,
            "Direct" | "Coalesce" | "Bound" => X,
            "Fixed" | "Unzoned" => FIXED,
            _ => panic!("unknown independent vector"),
        };
        let mut scalar = expression(name, field, operand, present);
        if style == "Coalesce" {
            scalar = BindExpr::Coalesce(vec![
                scalar,
                BindExpr::Term(Term::Constant(ConstantSymbol::new("fallback"))),
            ]);
        } else if style == "Bound" {
            scalar = BindExpr::Boolean(Box::new(BuiltinFilter::Bound(scalar)));
        }
        let mut p = program(scalar, false);
        let RuleHead::Atom(head) = &mut p.rules[0].head else {
            panic!("head")
        };
        head.terms.pop();
        assert_eq!(p.digest().to_string(), expected, "{label}");
        verify(&p);
        count += 1;
    }
    assert_eq!(count, 250);
}
