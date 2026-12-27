//! Operand-generic frame construction for built-in filters.

use super::frame::{Frame, walk};
use super::visitor::Visitor;
use crate::ir::{BindExpr, BuiltinFilter, Term};

pub(crate) trait FilterOperand: Sized {
    fn frame(&self) -> Frame<'_>;
    fn filter_frame(filter: &BuiltinFilter<Self>) -> Frame<'_>;
}
impl FilterOperand for Term {
    fn frame(&self) -> Frame<'_> {
        Frame::Term(self)
    }
    fn filter_frame(filter: &BuiltinFilter<Self>) -> Frame<'_> {
        Frame::TermFilter(filter)
    }
}
impl FilterOperand for BindExpr {
    fn frame(&self) -> Frame<'_> {
        Frame::Binding(self)
    }
    fn filter_frame(filter: &BuiltinFilter<Self>) -> Frame<'_> {
        Frame::ExpressionFilter(filter)
    }
}
impl<Operand> BuiltinFilter<Operand> {
    pub(crate) fn walk(&self, visitor: &mut impl Visitor)
    where
        Operand: FilterOperand,
    {
        walk(Operand::filter_frame(self), visitor);
    }
    pub(super) fn push_frames<'a>(&'a self, pending: &mut Vec<Frame<'a>>)
    where
        Operand: FilterOperand,
    {
        match self {
            BuiltinFilter::Eq(a0, a1) | BuiltinFilter::SameTerm(a0, a1) => {
                pending.push(a0.frame());
                pending.push(a1.frame());
            }
            BuiltinFilter::Ne(a0, a1) => {
                pending.push(a0.frame());
                pending.push(a1.frame());
            }
            BuiltinFilter::Lt(a0, a1) => {
                pending.push(a0.frame());
                pending.push(a1.frame());
            }
            BuiltinFilter::Le(a0, a1) => {
                pending.push(a0.frame());
                pending.push(a1.frame());
            }
            BuiltinFilter::Gt(a0, a1) => {
                pending.push(a0.frame());
                pending.push(a1.frame());
            }
            BuiltinFilter::Ge(a0, a1) => {
                pending.push(a0.frame());
                pending.push(a1.frame());
            }
            BuiltinFilter::StrStarts(a0, a1) => {
                pending.push(a0.frame());
                pending.push(a1.frame());
            }
            BuiltinFilter::StrEnds(a0, a1) => {
                pending.push(a0.frame());
                pending.push(a1.frame());
            }
            BuiltinFilter::Contains(a0, a1) => {
                pending.push(a0.frame());
                pending.push(a1.frame());
            }
            BuiltinFilter::RegexMatch {
                value,
                pattern,
                flags,
            } => {
                pending.push(value.frame());
                pending.push(pattern.frame());
                if let Some(item) = flags {
                    pending.push(item.frame());
                }
            }
            BuiltinFilter::IsIri(a0) => pending.push(a0.frame()),
            BuiltinFilter::IsLiteral(a0) => {
                pending.push(a0.frame());
            }
            BuiltinFilter::IsBlank(a0) => {
                pending.push(a0.frame());
            }
            BuiltinFilter::IsNumeric(a0)
            | BuiltinFilter::IsInteger(a0)
            | BuiltinFilter::IsDecimal(a0)
            | BuiltinFilter::IsTriple(a0)
            | BuiltinFilter::HasLang(a0)
            | BuiltinFilter::HasLangDir(a0)
            | BuiltinFilter::Bound(a0) => {
                pending.push(a0.frame());
            }
            BuiltinFilter::LangMatches(a0, a1) => {
                pending.push(a0.frame());
                pending.push(a1.frame());
            }
            BuiltinFilter::And(a0, a1) => {
                pending.push(Operand::filter_frame(a0));
                pending.push(Operand::filter_frame(a1));
            }
            BuiltinFilter::Or(a0, a1) => {
                pending.push(Operand::filter_frame(a0));
                pending.push(Operand::filter_frame(a1));
            }
            BuiltinFilter::Not(a0) => {
                pending.push(Operand::filter_frame(a0));
            }
            BuiltinFilter::In { value, candidates }
            | BuiltinFilter::NotIn { value, candidates } => {
                pending.push(value.frame());
                for candidate in candidates {
                    pending.push(candidate.frame());
                }
            }
        }
    }
}
