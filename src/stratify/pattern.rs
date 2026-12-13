//! Finite first-order tuple unification with independently scoped variables.

use crate::ir::{Atom, ConstantSymbol, PredicateSymbol, Term, VariableSymbol};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct NodeId(usize);

enum Pattern {
    Variable(usize),
    Constant(ConstantSymbol),
    Triple(PredicateSymbol, Vec<NodeId>),
}

#[derive(Default)]
struct Unifier {
    variables: BTreeMap<(bool, VariableSymbol), NodeId>,
    bindings: Vec<Option<NodeId>>,
    // bounded: one flat arena node per term in two finite authored atoms.
    nodes: Vec<Pattern>,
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
        // bounded: distinct node equations over the two finite authored term DAGs.
        // Bindings only gain constraints, so a processed equation stays satisfied.
        let mut processed = BTreeSet::new();
        while let Some((left, right)) = pending.pop() {
            #[cfg(test)]
            self.work.set(self.work.get() + 1);
            let left = self.resolve(left);
            let right = self.resolve(right);
            if !processed.insert((left, right)) {
                continue;
            }
            match (&self.nodes[left.0], &self.nodes[right.0]) {
                (Pattern::Variable(a), Pattern::Variable(b)) if a == b => {}
                (Pattern::Variable(variable), _) => {
                    if self.occurs(*variable, right) {
                        return false;
                    }
                    self.bindings[*variable] = Some(right);
                }
                (_, Pattern::Variable(variable)) => {
                    if self.occurs(*variable, left) {
                        return false;
                    }
                    self.bindings[*variable] = Some(left);
                }
                (Pattern::Constant(a), Pattern::Constant(b)) if a == b => {}
                (Pattern::Triple(a, left), Pattern::Triple(b, right))
                    if a == b && left.len() == right.len() =>
                {
                    pending.extend(left.iter().copied().zip(right.iter().copied()));
                }
                _ => return false,
            }
        }
        true
    }

    fn add(&mut self, pattern: Pattern) -> NodeId {
        let node = NodeId(self.nodes.len());
        self.nodes.push(pattern);
        node
    }

    fn fresh(&mut self) -> NodeId {
        let variable = self.bindings.len();
        self.bindings.push(None);
        self.add(Pattern::Variable(variable))
    }

    fn variable(&mut self, name: &VariableSymbol, side: bool) -> NodeId {
        let key = (side, name.clone());
        if let Some(&node) = self.variables.get(&key) {
            return node;
        }
        let node = self.fresh();
        self.variables.insert(key, node);
        node
    }

    fn pattern(&mut self, term: &Term, side: bool) -> NodeId {
        enum Frame<'a> {
            Term(&'a Term),
            Triple(&'a PredicateSymbol, usize),
        }
        // bounded: frames and completed operands of this finite authored term.
        let mut pending = vec![Frame::Term(term)];
        let mut completed = Vec::new();
        while let Some(frame) = pending.pop() {
            #[cfg(test)]
            self.work.set(self.work.get() + 1);
            let node = match frame {
                Frame::Term(Term::Variable(name)) => self.variable(name, side),
                Frame::Term(Term::Constant(value)) => self.add(Pattern::Constant(value.clone())),
                Frame::Term(Term::Skolem { .. }) => self.fresh(),
                Frame::Term(Term::TripleTerm(atom)) => {
                    pending.push(Frame::Triple(&atom.predicate, atom.terms.len()));
                    pending.extend(atom.terms.iter().rev().map(Frame::Term));
                    continue;
                }
                Frame::Triple(predicate, arity) => {
                    let start = completed
                        .len()
                        .checked_sub(arity)
                        .expect("completed operands");
                    let args = completed.split_off(start);
                    self.add(Pattern::Triple(predicate.clone(), args))
                }
            };
            completed.push(node);
        }
        assert_eq!(completed.len(), 1, "one completed pattern root");
        completed.pop().expect("completed root")
    }

    fn resolve(&self, mut node: NodeId) -> NodeId {
        while let Pattern::Variable(variable) = self.nodes[node.0] {
            let Some(value) = self.bindings[variable] else {
                break;
            };
            node = value;
        }
        node
    }

    fn occurs(&self, variable: usize, value: NodeId) -> bool {
        // bounded: nodes and bindings of the two finite authored rule atoms.
        let mut pending = vec![value];
        // Visit each shared node at most once per occurs check.
        let mut visited = BTreeSet::new();
        while let Some(node) = pending.pop() {
            #[cfg(test)]
            self.work.set(self.work.get() + 1);
            if !visited.insert(node) {
                continue;
            }
            match &self.nodes[node.0] {
                Pattern::Variable(index) if *index == variable => return true,
                Pattern::Variable(index) => {
                    if let Some(bound) = self.bindings[*index] {
                        pending.push(bound);
                    }
                }
                Pattern::Triple(_, terms) => pending.extend(terms.iter().copied()),
                Pattern::Constant(_) => {}
            }
        }
        false
    }
}

#[cfg(test)]
mod tests;
