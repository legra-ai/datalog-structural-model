//! The traversal callback trait and the syntax entry points that drive it.

use super::frame::{Frame, walk};
use crate::FilterKind;
use crate::ir::{Atom, BindExpr, BuiltinFilter, Literal, Rule, Term};

pub(crate) trait Visitor {
    fn term(&mut self, _term: &Term) {}
    fn leave_term(&mut self, _term: &Term) {}
    fn binding(&mut self, _expr: &BindExpr) {}
    fn filter(&mut self, _filter: FilterKind) {}
    fn literal(&mut self, _literal: &Literal) {}
}
impl Rule {
    pub(crate) fn walk(&self, visitor: &mut impl Visitor) {
        for (_, atom) in self.head.atoms() {
            atom.walk(visitor);
        }
        for literal in &self.body {
            literal.walk(visitor);
        }
    }
}
impl Atom {
    pub(crate) fn walk(&self, visitor: &mut impl Visitor) {
        walk(Frame::Atom(self), visitor);
    }
}
impl Literal {
    pub(crate) fn walk(&self, visitor: &mut impl Visitor) {
        walk(Frame::Literal(self), visitor);
    }
}
impl BindExpr {
    pub(crate) fn walk(&self, visitor: &mut impl Visitor) {
        walk(Frame::Binding(self), visitor);
    }

    /// Visits every term in the expression, with those inside nested expressions, filters,
    /// triple terms and Skolem terms. A term comes before the terms inside it.
    ///
    /// This also finds the terms in kinds of expressions that the caller does not know.
    pub fn visit_terms(&self, visit: &mut impl FnMut(&Term)) {
        self.walk(&mut Terms(visit));
    }
}
impl BuiltinFilter {
    /// Visits every term in the filter, with those inside nested filters, triple terms and
    /// Skolem terms. A term comes before the terms inside it.
    ///
    /// This also finds the terms in kinds of filters that the caller does not know.
    pub fn visit_terms(&self, visit: &mut impl FnMut(&Term)) {
        self.walk(&mut Terms(visit));
    }
}

/// Passes each term to a function.
struct Terms<'a, Visit>(&'a mut Visit);

impl<Visit: FnMut(&Term)> Visitor for Terms<'_, Visit> {
    fn term(&mut self, term: &Term) {
        (self.0)(term);
    }
}
