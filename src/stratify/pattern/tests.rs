use super::*;
use crate::ir::{Program, Rule};

fn variable(prefix: &str, index: usize) -> Term {
    Term::Variable(VariableSymbol::new(format!("{prefix}{index}")))
}

fn atom(name: &str, terms: Vec<Term>) -> Atom {
    Atom {
        predicate: PredicateSymbol::new(name),
        terms,
    }
}

#[test]
fn shared_subterms_do_not_expand_as_ground_trees() {
    const DEPTH: usize = 12;
    let mut head = vec![variable("a", 0), variable("c", 0)];
    let mut body = vec![variable("z", 0), variable("z", 0)];
    for (left, right) in [("a", "b"), ("c", "d")] {
        for index in 0..DEPTH {
            head.push(variable(left, index));
            body.push(Term::TripleTerm(Box::new(atom(
                "triple",
                vec![
                    variable(right, index),
                    variable(right, index),
                    Term::Constant(ConstantSymbol::new("unit")),
                ],
            ))));
            head.push(variable(left, index + 1));
            body.push(variable(right, index));
        }
        head.push(variable(left, DEPTH));
        body.push(Term::Constant(ConstantSymbol::new("leaf")));
    }
    let head = atom("p", head);
    let body = atom("p", body);
    Program::try_new(vec![
        Rule::positive(head.clone(), vec![atom("seed", head.terms.clone())]),
        Rule::positive(atom("out", vec![]), vec![body.clone()]),
    ])
    .expect("shallow finite authored program is valid");
    let mut unifier = Unifier::default();
    assert!(unifier.unify(&head, &body));
    eprintln!("shared DAG: {} steps", unifier.work.get());
    // Two shallow constraint ladders must remain shared, rather than expand
    // into the exponentially larger ground binary trees they denote.
    assert!(
        unifier.work.get() <= 64 * DEPTH * DEPTH,
        "{} steps for depth {DEPTH}",
        unifier.work.get()
    );
    let mut incompatible = body.clone();
    *incompatible.terms.last_mut().expect("leaf argument") =
        Term::Constant(ConstantSymbol::new("different-leaf"));
    assert!(
        !overlaps(&head, &incompatible),
        "shared roots must agree at every leaf"
    );

    let mut cyclic = body;
    *cyclic.terms.last_mut().expect("leaf argument") = variable("z", 0);
    assert!(!overlaps(&head, &cyclic), "shared roots must remain finite");
}
