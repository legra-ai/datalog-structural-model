//! Scalar expression variable discovery.
use super::BindExpr;
use crate::VariableSymbol;
use std::collections::BTreeSet;

impl BindExpr {
    /// All variables referenced anywhere inside the expression.
    #[must_use]
    pub fn variables(&self) -> BTreeSet<VariableSymbol> {
        let mut out = BTreeSet::new();
        self.collect_variables(&mut out);
        out
    }

    fn collect_variables(&self, out: &mut BTreeSet<VariableSymbol>) {
        match self {
            Self::ConstructTemporal(constructor) => {
                for operand in constructor.operands() {
                    operand.collect_variables(out);
                }
            }
            Self::GeoDistance(distance) => {
                for operand in distance.operands() {
                    operand.collect_variables(out);
                }
            }
            Self::ToTimezone(adjustment) => {
                for operand in adjustment.operands() {
                    operand.collect_variables(out);
                }
            }
            Self::Term(term) => {
                term.collect_variables(out);
            }
            Self::Add(lhs, rhs)
            | Self::Sub(lhs, rhs)
            | Self::Mul(lhs, rhs)
            | Self::Div(lhs, rhs)
            | Self::IntegerDiv(lhs, rhs)
            | Self::Mod(lhs, rhs)
            | Self::StrDt(lhs, rhs)
            | Self::StrLang(lhs, rhs)
            | Self::Pow(lhs, rhs)
            | Self::Hypot(lhs, rhs)
            | Self::Atan2(lhs, rhs)
            | Self::IriWithBase(lhs, rhs) => {
                lhs.collect_variables(out);
                rhs.collect_variables(out);
            }
            Self::Years(inner)
            | Self::Months(inner)
            | Self::Days(inner)
            | Self::DurationMonths(inner)
            | Self::DurationSeconds(inner)
            | Self::TimeOnTimeline(inner)
            | Self::DayOfWeek(inner)
            | Self::Neg(inner)
            | Self::Pos(inner)
            | Self::Abs(inner)
            | Self::Ceil(inner)
            | Self::Floor(inner)
            | Self::Round(inner)
            | Self::Str(inner)
            | Self::StrLen(inner)
            | Self::UCase(inner)
            | Self::LCase(inner)
            | Self::EncodeForUri(inner)
            | Self::Md5(inner)
            | Self::Sha1(inner)
            | Self::Sha256(inner)
            | Self::Sha384(inner)
            | Self::Sha512(inner)
            | Self::CastInteger(inner)
            | Self::CastDecimal(inner)
            | Self::CastDouble(inner)
            | Self::CastFloat(inner)
            | Self::CastString(inner)
            | Self::Year(inner)
            | Self::Month(inner)
            | Self::Day(inner)
            | Self::Hours(inner)
            | Self::Minutes(inner)
            | Self::Seconds(inner)
            | Self::Timezone(inner)
            | Self::Tz(inner)
            | Self::Lang(inner)
            | Self::Iri(inner)
            | Self::TermString(inner)
            | Self::IriToUri(inner)
            | Self::EscapeHtmlUri(inner)
            | Self::CastAnyUri(inner)
            | Self::CastDate(inner)
            | Self::CastDateTimeStamp(inner)
            | Self::CastDayTimeDuration(inner)
            | Self::CastDuration(inner)
            | Self::CastGDay(inner)
            | Self::CastGMonth(inner)
            | Self::CastGMonthDay(inner)
            | Self::CastGYear(inner)
            | Self::CastGYearMonth(inner)
            | Self::CastTime(inner)
            | Self::CastYearMonthDuration(inner)
            | Self::Datatype(inner)
            | Self::CastBoolean(inner)
            | Self::CastDateTime(inner)
            | Self::BNode(inner)
            | Self::Sqrt(inner)
            | Self::Cbrt(inner)
            | Self::Log(inner)
            | Self::Log10(inner)
            | Self::Log2(inner)
            | Self::Exp(inner)
            | Self::Exp10(inner)
            | Self::Exp2(inner)
            | Self::Sin(inner)
            | Self::Cos(inner)
            | Self::Asin(inner)
            | Self::Acos(inner)
            | Self::Tan(inner)
            | Self::Atan(inner)
            | Self::Sinh(inner)
            | Self::Cosh(inner)
            | Self::Tanh(inner)
            | Self::Asinh(inner)
            | Self::Acosh(inner)
            | Self::Atanh(inner)
            | Self::Erf(inner)
            | Self::Erfc(inner)
            | Self::Gamma(inner)
            | Self::Lgamma(inner) => inner.collect_variables(out),
            Self::If {
                condition,
                then_branch,
                else_branch,
            } => {
                condition.collect_variables(out);
                then_branch.collect_variables(out);
                else_branch.collect_variables(out);
            }
            Self::Now | Self::Rand | Self::Uuid | Self::StrUuid | Self::FreshBNode | Self::Pi => {}
            Self::Boolean(filter) => {
                filter.visit_operands(&mut |operand| operand.collect_variables(out));
            }
            Self::Concat(parts)
            | Self::Coalesce(parts)
            | Self::MinFn(parts)
            | Self::MaxFn(parts) => {
                for part in parts {
                    part.collect_variables(out);
                }
            }
            Self::SubStr { value, start, len } => {
                value.collect_variables(out);
                start.collect_variables(out);
                if let Some(len) = len {
                    len.collect_variables(out);
                }
            }
            Self::StrBefore(value, needle) | Self::StrAfter(value, needle) => {
                value.collect_variables(out);
                needle.collect_variables(out);
            }
            Self::Replace {
                value,
                pattern,
                replacement,
                flags,
            } => {
                value.collect_variables(out);
                pattern.collect_variables(out);
                replacement.collect_variables(out);
                if let Some(flags) = flags {
                    flags.collect_variables(out);
                }
            }
        }
    }
}
