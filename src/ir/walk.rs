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
        for term in &self.terms {
            term.walk(visitor);
        }
    }
}
impl Term {
    pub(crate) fn walk(&self, visitor: &mut impl Visitor) {
        visitor.term(self);
        match self {
            Self::Variable(_) | Self::Constant(_) => {}
            Self::TripleTerm(atom) => atom.walk(visitor),
            Self::Skolem { args, .. } => {
                for term in args {
                    term.walk(visitor);
                }
            }
        }
        visitor.leave_term(self);
    }
}
impl Literal {
    pub(crate) fn walk(&self, visitor: &mut impl Visitor) {
        visitor.literal(self);
        match self {
            Self::Positive(atom) | Self::Negative(atom) => atom.walk(visitor),
            Self::Filter(filter) => filter.walk(visitor),
            Self::Bind { expr, .. } => expr.walk(visitor),
            Self::Aggregate(aggregate) => {
                for binding in &aggregate.bindings {
                    for operand in binding.computation.operands() {
                        operand.walk(visitor);
                    }
                }
                for literal in &aggregate.inner_body {
                    literal.walk(visitor);
                }
            }
        }
    }
}
impl BindExpr {
    pub(crate) fn walk(&self, visitor: &mut impl Visitor) {
        visitor.binding(self);
        match self {
            Self::Term(a0) => a0.walk(visitor),
            Self::ConstructTemporal(constructor) => {
                constructor
                    .operands()
                    .for_each(|operand| operand.walk(visitor));
            }
            Self::GeoDistance(distance) => {
                for operand in distance.operands() {
                    operand.walk(visitor);
                }
            }
            Self::ToTimezone(adjustment) => {
                for operand in adjustment.operands() {
                    operand.walk(visitor);
                }
            }
            Self::Years(operand)
            | Self::Months(operand)
            | Self::Days(operand)
            | Self::DurationMonths(operand)
            | Self::DurationSeconds(operand)
            | Self::TimeOnTimeline(operand)
            | Self::DayOfWeek(operand)
            | Self::Sqrt(operand)
            | Self::Cbrt(operand)
            | Self::Log(operand)
            | Self::Log10(operand)
            | Self::Log2(operand)
            | Self::Exp(operand)
            | Self::Exp10(operand)
            | Self::Exp2(operand)
            | Self::Sin(operand)
            | Self::Cos(operand)
            | Self::Asin(operand)
            | Self::Acos(operand)
            | Self::Tan(operand)
            | Self::Atan(operand)
            | Self::Sinh(operand)
            | Self::Cosh(operand)
            | Self::Tanh(operand)
            | Self::Asinh(operand)
            | Self::Acosh(operand)
            | Self::Atanh(operand)
            | Self::Erf(operand)
            | Self::Erfc(operand)
            | Self::Gamma(operand)
            | Self::Lgamma(operand) => operand.walk(visitor),
            Self::Pow(left, right)
            | Self::Hypot(left, right)
            | Self::Atan2(left, right)
            | Self::IriWithBase(left, right) => {
                left.walk(visitor);
                right.walk(visitor);
            }
            Self::MinFn(parts) | Self::MaxFn(parts) => {
                for part in parts {
                    part.walk(visitor);
                }
            }
            Self::Boolean(filter) => filter.walk(visitor),
            Self::If {
                condition,
                then_branch,
                else_branch,
            } => {
                condition.walk(visitor);
                then_branch.walk(visitor);
                else_branch.walk(visitor);
            }
            Self::Add(a0, a1) => {
                a0.walk(visitor);
                a1.walk(visitor);
            }
            Self::Sub(a0, a1) => {
                a0.walk(visitor);
                a1.walk(visitor);
            }
            Self::Mul(a0, a1) => {
                a0.walk(visitor);
                a1.walk(visitor);
            }
            Self::Div(a0, a1) => {
                a0.walk(visitor);
                a1.walk(visitor);
            }
            Self::Neg(a0) => {
                a0.walk(visitor);
            }
            Self::Abs(a0) => {
                a0.walk(visitor);
            }
            Self::Ceil(a0) => {
                a0.walk(visitor);
            }
            Self::Floor(a0) => {
                a0.walk(visitor);
            }
            Self::Round(a0) => {
                a0.walk(visitor);
            }
            Self::Str(a0) => {
                a0.walk(visitor);
            }
            Self::StrLen(a0) => {
                a0.walk(visitor);
            }
            Self::UCase(a0) => {
                a0.walk(visitor);
            }
            Self::LCase(a0) => {
                a0.walk(visitor);
            }
            Self::Concat(a0) | Self::Coalesce(a0) => {
                for item in a0 {
                    item.walk(visitor);
                }
            }
            Self::SubStr { value, start, len } => {
                value.walk(visitor);
                start.walk(visitor);
                if let Some(item) = len {
                    item.walk(visitor);
                }
            }
            Self::StrBefore(a0, a1) => {
                a0.walk(visitor);
                a1.walk(visitor);
            }
            Self::StrAfter(a0, a1) => {
                a0.walk(visitor);
                a1.walk(visitor);
            }
            Self::Replace {
                value,
                pattern,
                replacement,
                flags,
            } => {
                value.walk(visitor);
                pattern.walk(visitor);
                replacement.walk(visitor);
                if let Some(item) = flags {
                    item.walk(visitor);
                }
            }
            Self::EncodeForUri(a0) => {
                a0.walk(visitor);
            }
            Self::Md5(a0) => {
                a0.walk(visitor);
            }
            Self::Sha1(a0) => {
                a0.walk(visitor);
            }
            Self::Sha256(a0) => {
                a0.walk(visitor);
            }
            Self::Sha384(a0) => {
                a0.walk(visitor);
            }
            Self::Sha512(a0) => {
                a0.walk(visitor);
            }
            Self::CastInteger(a0) => {
                a0.walk(visitor);
            }
            Self::CastDecimal(a0) => {
                a0.walk(visitor);
            }
            Self::CastDouble(a0) => {
                a0.walk(visitor);
            }
            Self::CastFloat(a0) => {
                a0.walk(visitor);
            }
            Self::CastString(a0) => {
                a0.walk(visitor);
            }
            Self::Year(a0) => {
                a0.walk(visitor);
            }
            Self::Month(a0) => {
                a0.walk(visitor);
            }
            Self::Day(a0) => {
                a0.walk(visitor);
            }
            Self::Hours(a0) => {
                a0.walk(visitor);
            }
            Self::Minutes(a0) => {
                a0.walk(visitor);
            }
            Self::Seconds(a0) => {
                a0.walk(visitor);
            }
            Self::Timezone(a0) => {
                a0.walk(visitor);
            }
            Self::Tz(a0) => {
                a0.walk(visitor);
            }
            Self::Pi | Self::Now | Self::Rand | Self::Uuid | Self::StrUuid | Self::FreshBNode => {}
            Self::Lang(a0) => {
                a0.walk(visitor);
            }
            Self::Iri(a0) => {
                a0.walk(visitor);
            }
            Self::BNode(a0) => {
                a0.walk(visitor);
            }
            Self::Datatype(a0)
            | Self::CastBoolean(a0)
            | Self::CastDateTime(a0)
            | Self::Pos(a0)
            | Self::TermString(a0)
            | Self::IriToUri(a0)
            | Self::EscapeHtmlUri(a0)
            | Self::CastAnyUri(a0)
            | Self::CastDate(a0)
            | Self::CastDateTimeStamp(a0)
            | Self::CastDayTimeDuration(a0)
            | Self::CastDuration(a0)
            | Self::CastGDay(a0)
            | Self::CastGMonth(a0)
            | Self::CastGMonthDay(a0)
            | Self::CastGYear(a0)
            | Self::CastGYearMonth(a0)
            | Self::CastTime(a0)
            | Self::CastYearMonthDuration(a0) => a0.walk(visitor),
            Self::StrDt(left, right)
            | Self::StrLang(left, right)
            | Self::IntegerDiv(left, right)
            | Self::Mod(left, right) => {
                left.walk(visitor);
                right.walk(visitor);
            }
        }
    }
}
pub(crate) trait FilterOperand {
    fn walk_operand(&self, visitor: &mut impl Visitor);
}
impl FilterOperand for Term {
    fn walk_operand(&self, visitor: &mut impl Visitor) {
        self.walk(visitor);
    }
}
impl FilterOperand for BindExpr {
    fn walk_operand(&self, visitor: &mut impl Visitor) {
        self.walk(visitor);
    }
}
impl<Operand> BuiltinFilter<Operand> {
    pub(crate) fn walk(&self, visitor: &mut impl Visitor)
    where
        Operand: FilterOperand,
    {
        visitor.filter(self.kind());
        match self {
            Self::Eq(a0, a1) | Self::SameTerm(a0, a1) => {
                a0.walk_operand(visitor);
                a1.walk_operand(visitor);
            }
            Self::Ne(a0, a1) => {
                a0.walk_operand(visitor);
                a1.walk_operand(visitor);
            }
            Self::Lt(a0, a1) => {
                a0.walk_operand(visitor);
                a1.walk_operand(visitor);
            }
            Self::Le(a0, a1) => {
                a0.walk_operand(visitor);
                a1.walk_operand(visitor);
            }
            Self::Gt(a0, a1) => {
                a0.walk_operand(visitor);
                a1.walk_operand(visitor);
            }
            Self::Ge(a0, a1) => {
                a0.walk_operand(visitor);
                a1.walk_operand(visitor);
            }
            Self::StrStarts(a0, a1) => {
                a0.walk_operand(visitor);
                a1.walk_operand(visitor);
            }
            Self::StrEnds(a0, a1) => {
                a0.walk_operand(visitor);
                a1.walk_operand(visitor);
            }
            Self::Contains(a0, a1) => {
                a0.walk_operand(visitor);
                a1.walk_operand(visitor);
            }
            Self::RegexMatch {
                value,
                pattern,
                flags,
            } => {
                value.walk_operand(visitor);
                pattern.walk_operand(visitor);
                if let Some(item) = flags {
                    item.walk_operand(visitor);
                }
            }
            Self::IsIri(a0) => a0.walk_operand(visitor),
            Self::IsLiteral(a0) => {
                a0.walk_operand(visitor);
            }
            Self::IsBlank(a0) => {
                a0.walk_operand(visitor);
            }
            Self::IsNumeric(a0) | Self::IsInteger(a0) | Self::IsDecimal(a0) | Self::Bound(a0) => {
                a0.walk_operand(visitor);
            }
            Self::LangMatches(a0, a1) => {
                a0.walk_operand(visitor);
                a1.walk_operand(visitor);
            }
            Self::And(a0, a1) => {
                a0.walk(visitor);
                a1.walk(visitor);
            }
            Self::Or(a0, a1) => {
                a0.walk(visitor);
                a1.walk(visitor);
            }
            Self::Not(a0) => {
                a0.walk(visitor);
            }
        }
    }
}
