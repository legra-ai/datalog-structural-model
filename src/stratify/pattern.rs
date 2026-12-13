//! Finite first-order tuple unification with independently scoped variables.

use crate::ir::{Atom, ConstantSymbol, PredicateSymbol, Term, VariableSymbol};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Pattern {
    Variable(usize),
    Constant(ConstantSymbol),
    Triple(PredicateSymbol, Vec<Self>),
}

#[derive(Default)]
struct Unifier {
    variables: BTreeMap<(bool, VariableSymbol), usize>,
    bindings: Vec<Option<Pattern>>,
    #[cfg(test)]
    work: std::cell::Cell<usize>,
}

/// Whether the two atoms can denote the same ground fact. SKOLEM outputs are
/// conservatively fresh variables: their runtime value encoding is backend-owned.
pub(crate) fn overlaps(head: &Atom, body: &Atom) -> bool {
    if head.predicate != body.predicate || head.arity() != body.arity() {
        return false;
    }
    let mut unifier = Unifier::default();
    unifier.unify(head, body)
}

impl Unifier {
    fn unify(&mut self, head: &Atom, body: &Atom) -> bool {
        // bounded: one pair per argument in two finite rule atoms.
        let mut pending: Vec<_> = head
            .terms
            .iter()
            .zip(&body.terms)
            .map(|(left, right)| (self.pattern(left, false), self.pattern(right, true)))
            .collect();
        // bounded: distinct equations over the two finite authored term DAGs.
        // Bindings only gain constraints, so a processed equation stays satisfied.
        let mut processed = BTreeSet::new();
        while let Some((left, right)) = pending.pop() {
            #[cfg(test)]
            self.work.set(self.work.get() + 1);
            let left = self.resolve(left);
            let right = self.resolve(right);
            if !processed.insert((left.clone(), right.clone())) {
                continue;
            }
            match (left, right) {
                (Pattern::Variable(a), Pattern::Variable(b)) if a == b => {}
                (Pattern::Variable(variable), value) | (value, Pattern::Variable(variable)) => {
                    if self.occurs(variable, &value) {
                        return false;
                    }
                    self.bindings[variable] = Some(value);
                }
                (Pattern::Constant(a), Pattern::Constant(b)) if a == b => {}
                (Pattern::Triple(a, left), Pattern::Triple(b, right))
                    if a == b && left.len() == right.len() =>
                {
                    pending.extend(left.into_iter().zip(right));
                }
                _ => return false,
            }
        }
        true
    }

    fn fresh(&mut self) -> usize {
        let index = self.bindings.len();
        self.bindings.push(None);
        index
    }

    fn pattern(&mut self, term: &Term, side: bool) -> Pattern {
        match term {
            Term::Variable(name) => {
                let key = (side, name.clone());
                let index = if let Some(&index) = self.variables.get(&key) {
                    index
                } else {
                    let index = self.fresh();
                    self.variables.insert(key, index);
                    index
                };
                Pattern::Variable(index)
            }
            Term::Constant(value) => Pattern::Constant(value.clone()),
            Term::TripleTerm(atom) => Pattern::Triple(
                atom.predicate.clone(),
                atom.terms
                    .iter()
                    .map(|term| self.pattern(term, side))
                    .collect(),
            ),
            Term::Skolem { .. } => Pattern::Variable(self.fresh()),
        }
    }

    fn resolve(&self, mut pattern: Pattern) -> Pattern {
        while let Pattern::Variable(variable) = pattern {
            let Some(value) = &self.bindings[variable] else {
                break;
            };
            pattern = value.clone();
        }
        pattern
    }

    fn occurs(&self, variable: usize, value: &Pattern) -> bool {
        // bounded: terms and bindings of the two finite rule atoms.
        let mut pending = vec![value];
        // bounded: each variable binding is visited at most once per occurs check.
        let mut visited = BTreeSet::new();
        while let Some(value) = pending.pop() {
            #[cfg(test)]
            self.work.set(self.work.get() + 1);
            match value {
                Pattern::Variable(index) if *index == variable => return true,
                Pattern::Variable(index) => {
                    if !visited.insert(*index) {
                        continue;
                    }
                    if let Some(bound) = &self.bindings[*index] {
                        pending.push(bound);
                    }
                }
                Pattern::Triple(_, terms) => pending.extend(terms),
                Pattern::Constant(_) => {}
            }
        }
        false
    }
}

#[cfg(test)]
mod tests;
