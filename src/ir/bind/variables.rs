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
        // bounded: pending operands of this finite authored expression.
        let mut pending = vec![self];
        while let Some(expr) = pending.pop() {
            match expr {
                Self::ConstructTemporal(constructor) => {
                    for operand in constructor.operands() {
                        pending.push(operand);
                    }
                }
                Self::TripleTermFunction(function) => {
                    for operand in function.operands() {
                        pending.push(operand);
                    }
                }
                Self::GeoDistance(distance) => {
                    for operand in distance.operands() {
                        pending.push(operand);
                    }
                }
                Self::ToTimezone(adjustment) => {
                    for operand in adjustment.operands() {
                        pending.push(operand);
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
                | Self::SemanticSimilarity(lhs, rhs)
                | Self::Atan2(lhs, rhs)
                | Self::IriWithBase(lhs, rhs) => {
                    pending.push(lhs);
                    pending.push(rhs);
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
                | Self::LangDir(inner)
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
                | Self::Lgamma(inner) => pending.push(inner),
                Self::If {
                    condition,
                    then_branch,
                    else_branch,
                } => {
                    pending.push(condition);
                    pending.push(then_branch);
                    pending.push(else_branch);
                }
                Self::StrLangDir {
                    lexical,
                    language,
                    direction,
                } => {
                    pending.push(lexical);
                    pending.push(language);
                    pending.push(direction);
                }
                Self::Now
                | Self::Rand
                | Self::Uuid
                | Self::StrUuid
                | Self::FreshBNode
                | Self::Pi => {}
                Self::Boolean(filter) => {
                    filter.visit_operands(&mut |operand| pending.push(operand));
                }
                Self::Concat(parts)
                | Self::Coalesce(parts)
                | Self::MinFn(parts)
                | Self::MaxFn(parts) => {
                    for part in parts {
                        pending.push(part);
                    }
                }
                Self::SubStr { value, start, len } => {
                    pending.push(value);
                    pending.push(start);
                    if let Some(len) = len {
                        pending.push(len);
                    }
                }
                Self::StrBefore(value, needle) | Self::StrAfter(value, needle) => {
                    pending.push(value);
                    pending.push(needle);
                }
                Self::Replace {
                    value,
                    pattern,
                    replacement,
                    flags,
                } => {
                    pending.push(value);
                    pending.push(pattern);
                    pending.push(replacement);
                    if let Some(flags) = flags {
                        pending.push(flags);
                    }
                }
            }
        }
    }
}
