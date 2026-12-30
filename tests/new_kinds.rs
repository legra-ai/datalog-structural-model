//! A new kind in a patch release must not stop a consumer from compiling.
#![deny(unreachable_patterns)]

use datalog_structural_model::{
    Atom, BindExpr, BuiltinFilter, ConstantSymbol, GroundTerm, Literal, PredicateSymbol, RuleHead,
    Term, VariableSymbol,
};
use std::path::Path;

/// Each fallback is reachable only because the enum may get new kinds: without
/// `#[non_exhaustive]` this file does not compile.
#[test]
#[expect(
    clippy::match_like_matches_macro,
    reason = "the fallback is what is tested"
)]
fn a_fallback_next_to_every_known_kind_is_reachable() {
    fn literal(value: &Literal) -> bool {
        match value {
            Literal::Positive(_)
            | Literal::Negative(_)
            | Literal::Filter(_)
            | Literal::Bind { .. }
            | Literal::Aggregate(_) => true,
            _ => false,
        }
    }
    fn term(value: &Term) -> bool {
        match value {
            Term::Variable(_) | Term::Constant(_) | Term::TripleTerm(_) | Term::Skolem { .. } => {
                true
            }
            _ => false,
        }
    }
    fn ground(value: &GroundTerm) -> bool {
        match value {
            GroundTerm::Constant(_) | GroundTerm::TripleTerm(_) => true,
            _ => false,
        }
    }
    fn head(value: &RuleHead) -> bool {
        match value {
            RuleHead::Atom(_)
            | RuleHead::Conjunction(_)
            | RuleHead::Existential { .. }
            | RuleHead::Disjunction(_)
            | RuleHead::Falsum => true,
            _ => false,
        }
    }
    assert!(term(&variable("x")));
    assert!(literal(&Literal::Positive(atom(vec![variable("x")]))));
    assert!(ground(&GroundTerm::Constant(ConstantSymbol::new("urn:c"))));
    assert!(head(&RuleHead::Falsum));
}

/// All public enums of the model may grow.
#[test]
fn every_public_enum_is_non_exhaustive() {
    let mut enums = 0;
    let mut unmarked = Vec::new();
    let mut folders = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                let text = std::fs::read_to_string(&path).unwrap();
                let mut marked = false;
                for line in text.lines() {
                    if let Some(name) = line.trim_start().strip_prefix("pub enum ") {
                        enums += 1;
                        if !marked {
                            unmarked.push(format!("{name} in {}", path.display()));
                        }
                    }
                    marked = line.trim() == "#[non_exhaustive]"
                        || marked && line.trim_start().starts_with("#[");
                }
            }
        }
    }
    assert!(enums > 30, "only {enums} enums found");
    assert_eq!(unmarked, Vec::<String>::new());
}

fn variable(name: &str) -> Term {
    Term::Variable(VariableSymbol::new(name))
}

fn atom(terms: Vec<Term>) -> Atom {
    Atom {
        predicate: PredicateSymbol::new("urn:p"),
        terms,
    }
}

fn nested() -> Term {
    Term::Skolem {
        name: ConstantSymbol::new("urn:f"),
        args: vec![Term::TripleTerm(Box::new(atom(vec![variable("inner")])))],
    }
}

fn names(visit: impl FnOnce(&mut dyn FnMut(&Term))) -> Vec<String> {
    let mut names = Vec::new();
    visit(&mut |term| {
        names.push(match term {
            Term::Variable(variable) => variable.as_str().to_owned(),
            other => other.kind_name().to_owned(),
        });
    });
    names
}

#[test]
fn a_filter_gives_the_terms_of_every_level() {
    let filter = BuiltinFilter::Not(Box::new(BuiltinFilter::And(
        Box::new(BuiltinFilter::Eq(variable("a"), nested())),
        Box::new(BuiltinFilter::Or(
            Box::new(BuiltinFilter::In {
                value: variable("b"),
                candidates: vec![variable("c"), variable("d")],
            }),
            Box::new(BuiltinFilter::RegexMatch {
                value: variable("e"),
                pattern: variable("f"),
                flags: Some(variable("g")),
            }),
        )),
    )));
    assert_eq!(
        names(|visit| filter.visit_terms(&mut |term| visit(term))),
        [
            "a",
            "Skolem",
            "TripleTerm",
            "inner",
            "b",
            "c",
            "d",
            "e",
            "f",
            "g"
        ]
    );
}

#[test]
fn an_expression_gives_the_terms_of_every_level() {
    let term = |name| Box::new(BindExpr::Term(variable(name)));
    let expression = BindExpr::If {
        condition: Box::new(BindExpr::Boolean(Box::new(BuiltinFilter::Lt(
            BindExpr::Term(variable("a")),
            BindExpr::Abs(term("b")),
        )))),
        then_branch: Box::new(BindExpr::Concat(vec![
            BindExpr::Term(nested()),
            BindExpr::Now,
        ])),
        else_branch: term("c"),
    };
    assert_eq!(
        names(|visit| expression.visit_terms(&mut |term| visit(term))),
        ["a", "b", "Skolem", "TripleTerm", "inner", "c"]
    );
}
