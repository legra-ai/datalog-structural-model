//! The traversal callback trait and the syntax entry points that drive it.

use super::frame::{Frame, walk};
use crate::FilterKind;
use crate::ir::{Atom, BindExpr, Literal, Rule, Term};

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
}
