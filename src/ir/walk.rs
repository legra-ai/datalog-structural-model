//! Internal exhaustive traversal shared by validation and capability inspection.
use super::{Atom, BindExpr, BuiltinFilter, Literal, Rule, Term};
use crate::FilterKind;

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
/// Pending borrowed syntax; never expanded substitutions or runtime facts.
pub(crate) enum Frame<'a> {
    Atom(&'a Atom),
    Term(&'a Term),
    LeaveTerm(&'a Term),
    Literal(&'a Literal),
    Binding(&'a BindExpr),
    TermFilter(&'a BuiltinFilter),
    ExpressionFilter(&'a BuiltinFilter<BindExpr>),
}
fn walk(first: Frame<'_>, visitor: &mut impl Visitor) {
    // bounded: the pending frontier of one finite authored syntax tree.
    let mut pending = vec![first];
    while let Some(frame) = pending.pop() {
        let mut reverse_from = pending.len();
        match frame {
            Frame::Atom(atom) => pending.extend(atom.terms.iter().map(Frame::Term)),
            Frame::Term(term) => {
                visitor.term(term);
                pending.push(Frame::LeaveTerm(term));
                reverse_from = pending.len();
                match term {
                    Term::Variable(_) | Term::Constant(_) => {}
                    Term::TripleTerm(atom) => pending.push(Frame::Atom(atom)),
                    Term::Skolem { args, .. } => pending.extend(args.iter().map(Frame::Term)),
                }
            }
            Frame::LeaveTerm(term) => visitor.leave_term(term),
            Frame::Literal(literal) => {
                visitor.literal(literal);
                match literal {
                    Literal::Positive(atom) | Literal::Negative(atom) => {
                        pending.push(Frame::Atom(atom))
                    }
                    Literal::Filter(filter) => pending.push(Frame::TermFilter(filter)),
                    Literal::Bind { expr, .. } => pending.push(Frame::Binding(expr)),
                    Literal::Aggregate(aggregate) => {
                        for binding in &aggregate.bindings {
                            pending.extend(binding.computation.operands().map(Frame::Binding));
                        }
                        pending.extend(aggregate.inner_body.iter().map(Frame::Literal));
                    }
                }
            }
            Frame::Binding(expr) => {
                visitor.binding(expr);
                match expr {
                    BindExpr::Term(a0) => pending.push(Frame::Term(a0)),
                    BindExpr::ConstructTemporal(constructor) => {
                        constructor
                            .operands()
                            .for_each(|operand| pending.push(Frame::Binding(operand)));
                    }
                    BindExpr::GeoDistance(distance) => {
                        for operand in distance.operands() {
                            pending.push(Frame::Binding(operand));
                        }
                    }
                    BindExpr::ToTimezone(adjustment) => {
                        for operand in adjustment.operands() {
                            pending.push(Frame::Binding(operand));
                        }
                    }
                    BindExpr::Years(operand)
                    | BindExpr::Months(operand)
                    | BindExpr::Days(operand)
                    | BindExpr::DurationMonths(operand)
                    | BindExpr::DurationSeconds(operand)
                    | BindExpr::TimeOnTimeline(operand)
                    | BindExpr::DayOfWeek(operand)
                    | BindExpr::Sqrt(operand)
                    | BindExpr::Cbrt(operand)
                    | BindExpr::Log(operand)
                    | BindExpr::Log10(operand)
                    | BindExpr::Log2(operand)
                    | BindExpr::Exp(operand)
                    | BindExpr::Exp10(operand)
                    | BindExpr::Exp2(operand)
                    | BindExpr::Sin(operand)
                    | BindExpr::Cos(operand)
                    | BindExpr::Asin(operand)
                    | BindExpr::Acos(operand)
                    | BindExpr::Tan(operand)
                    | BindExpr::Atan(operand)
                    | BindExpr::Sinh(operand)
                    | BindExpr::Cosh(operand)
                    | BindExpr::Tanh(operand)
                    | BindExpr::Asinh(operand)
                    | BindExpr::Acosh(operand)
                    | BindExpr::Atanh(operand)
                    | BindExpr::Erf(operand)
                    | BindExpr::Erfc(operand)
                    | BindExpr::Gamma(operand)
                    | BindExpr::Lgamma(operand) => pending.push(Frame::Binding(operand)),
                    BindExpr::Pow(left, right)
                    | BindExpr::Hypot(left, right)
                    | BindExpr::SemanticSimilarity(left, right)
                    | BindExpr::Atan2(left, right)
                    | BindExpr::IriWithBase(left, right) => {
                        pending.push(Frame::Binding(left));
                        pending.push(Frame::Binding(right));
                    }
                    BindExpr::MinFn(parts) | BindExpr::MaxFn(parts) => {
                        for part in parts {
                            pending.push(Frame::Binding(part));
                        }
                    }
                    BindExpr::Boolean(filter) => pending.push(Frame::ExpressionFilter(filter)),
                    BindExpr::If {
                        condition,
                        then_branch,
                        else_branch,
                    } => {
                        pending.push(Frame::Binding(condition));
                        pending.push(Frame::Binding(then_branch));
                        pending.push(Frame::Binding(else_branch));
                    }
                    BindExpr::Add(a0, a1) => {
                        pending.push(Frame::Binding(a0));
                        pending.push(Frame::Binding(a1));
                    }
                    BindExpr::Sub(a0, a1) => {
                        pending.push(Frame::Binding(a0));
                        pending.push(Frame::Binding(a1));
                    }
                    BindExpr::Mul(a0, a1) => {
                        pending.push(Frame::Binding(a0));
                        pending.push(Frame::Binding(a1));
                    }
                    BindExpr::Div(a0, a1) => {
                        pending.push(Frame::Binding(a0));
                        pending.push(Frame::Binding(a1));
                    }
                    BindExpr::Neg(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::Abs(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::Ceil(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::Floor(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::Round(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::Str(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::StrLen(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::UCase(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::LCase(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::Concat(a0) | BindExpr::Coalesce(a0) => {
                        for item in a0 {
                            pending.push(Frame::Binding(item));
                        }
                    }
                    BindExpr::SubStr { value, start, len } => {
                        pending.push(Frame::Binding(value));
                        pending.push(Frame::Binding(start));
                        if let Some(item) = len {
                            pending.push(Frame::Binding(item));
                        }
                    }
                    BindExpr::StrBefore(a0, a1) => {
                        pending.push(Frame::Binding(a0));
                        pending.push(Frame::Binding(a1));
                    }
                    BindExpr::StrAfter(a0, a1) => {
                        pending.push(Frame::Binding(a0));
                        pending.push(Frame::Binding(a1));
                    }
                    BindExpr::Replace {
                        value,
                        pattern,
                        replacement,
                        flags,
                    } => {
                        pending.push(Frame::Binding(value));
                        pending.push(Frame::Binding(pattern));
                        pending.push(Frame::Binding(replacement));
                        if let Some(item) = flags {
                            pending.push(Frame::Binding(item));
                        }
                    }
                    BindExpr::EncodeForUri(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::Md5(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::Sha1(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::Sha256(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::Sha384(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::Sha512(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::CastInteger(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::CastDecimal(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::CastDouble(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::CastFloat(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::CastString(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::Year(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::Month(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::Day(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::Hours(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::Minutes(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::Seconds(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::Timezone(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::Tz(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::Pi
                    | BindExpr::Now
                    | BindExpr::Rand
                    | BindExpr::Uuid
                    | BindExpr::StrUuid
                    | BindExpr::FreshBNode => {}
                    BindExpr::Lang(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::Iri(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::BNode(a0) => {
                        pending.push(Frame::Binding(a0));
                    }
                    BindExpr::Datatype(a0)
                    | BindExpr::CastBoolean(a0)
                    | BindExpr::CastDateTime(a0)
                    | BindExpr::Pos(a0)
                    | BindExpr::TermString(a0)
                    | BindExpr::IriToUri(a0)
                    | BindExpr::EscapeHtmlUri(a0)
                    | BindExpr::CastAnyUri(a0)
                    | BindExpr::CastDate(a0)
                    | BindExpr::CastDateTimeStamp(a0)
                    | BindExpr::CastDayTimeDuration(a0)
                    | BindExpr::CastDuration(a0)
                    | BindExpr::CastGDay(a0)
                    | BindExpr::CastGMonth(a0)
                    | BindExpr::CastGMonthDay(a0)
                    | BindExpr::CastGYear(a0)
                    | BindExpr::CastGYearMonth(a0)
                    | BindExpr::CastTime(a0)
                    | BindExpr::CastYearMonthDuration(a0) => pending.push(Frame::Binding(a0)),
                    BindExpr::StrDt(left, right)
                    | BindExpr::StrLang(left, right)
                    | BindExpr::IntegerDiv(left, right)
                    | BindExpr::Mod(left, right) => {
                        pending.push(Frame::Binding(left));
                        pending.push(Frame::Binding(right));
                    }
                }
            }
            Frame::TermFilter(filter) => {
                visitor.filter(filter.kind());
                filter.push_frames(&mut pending);
            }
            Frame::ExpressionFilter(filter) => {
                visitor.filter(filter.kind());
                filter.push_frames(&mut pending);
            }
        }
        // Preserve the previous preorder and term entry/exit callbacks.
        pending[reverse_from..].reverse();
    }
}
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
    fn push_frames<'a>(&'a self, pending: &mut Vec<Frame<'a>>)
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
        }
    }
}
