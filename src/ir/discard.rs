//! Bounded-stack release of syntax owned by rejected checked construction.
use super::{AggregateComputation, Atom, BindExpr, Literal, Program};

impl Program {
    pub(super) fn discard_rejected(self) {
        // bounded: owned literals of this finite rejected authored program.
        let mut pending = Vec::new();
        for mut rule in self.rules {
            for atom in rule.head.atoms_mut() {
                for term in atom.terms.drain(..) {
                    term.discard_rejected();
                }
            }
            pending.extend(rule.body);
        }
        while let Some(literal) = pending.pop() {
            match literal {
                Literal::Positive(atom) | Literal::Negative(atom) => discard_atom(atom),
                Literal::Filter(filter) => filter.discard_with(|term| term.discard_rejected()),
                Literal::Bind { expr, .. } => discard_expr(expr),
                Literal::Aggregate(aggregate) => {
                    pending.extend(aggregate.inner_body);
                    for binding in aggregate.bindings {
                        match binding.computation {
                            AggregateComputation::Fold { input, .. }
                            | AggregateComputation::Percentile { input, .. }
                            | AggregateComputation::GroupConcat { input, .. } => {
                                discard_expr(input)
                            }
                            AggregateComputation::Keyed { value, key, .. } => {
                                discard_expr(value);
                                discard_expr(key);
                            }
                            AggregateComputation::CountRows { .. } => {}
                            AggregateComputation::CountTuple { inputs, .. } => {
                                for input in Vec::<BindExpr>::from(inputs) {
                                    discard_expr(input);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
fn discard_atom(atom: Atom) {
    for term in atom.terms {
        term.discard_rejected();
    }
}

fn discard_expr(expr: BindExpr) {
    // bounded: owned operands of this finite rejected expression.
    let mut pending = vec![expr];
    while let Some(expr) = pending.pop() {
        match expr {
            BindExpr::ConstructTemporal(constructor) => {
                for operand in constructor.into_operands() {
                    pending.push(operand);
                }
            }
            BindExpr::TripleTermFunction(function) => {
                for operand in function.into_operands() {
                    pending.push(operand);
                }
            }
            BindExpr::GeoDistance(distance) => {
                for operand in distance.into_operands() {
                    pending.push(operand);
                }
            }
            BindExpr::ToTimezone(adjustment) => {
                for operand in adjustment.into_operands() {
                    pending.push(operand);
                }
            }
            BindExpr::StrLangDir {
                lexical,
                language,
                direction,
            } => {
                pending.push(*lexical);
                pending.push(*language);
                pending.push(*direction);
            }
            BindExpr::Term(term) => {
                term.discard_rejected();
            }
            BindExpr::Add(lhs, rhs)
            | BindExpr::Sub(lhs, rhs)
            | BindExpr::Mul(lhs, rhs)
            | BindExpr::Div(lhs, rhs)
            | BindExpr::IntegerDiv(lhs, rhs)
            | BindExpr::Mod(lhs, rhs)
            | BindExpr::StrDt(lhs, rhs)
            | BindExpr::StrLang(lhs, rhs)
            | BindExpr::Pow(lhs, rhs)
            | BindExpr::Hypot(lhs, rhs)
            | BindExpr::SemanticSimilarity(lhs, rhs)
            | BindExpr::Atan2(lhs, rhs)
            | BindExpr::IriWithBase(lhs, rhs) => {
                pending.push(*lhs);
                pending.push(*rhs);
            }
            BindExpr::Years(inner)
            | BindExpr::Months(inner)
            | BindExpr::Days(inner)
            | BindExpr::DurationMonths(inner)
            | BindExpr::DurationSeconds(inner)
            | BindExpr::TimeOnTimeline(inner)
            | BindExpr::DayOfWeek(inner)
            | BindExpr::Neg(inner)
            | BindExpr::Pos(inner)
            | BindExpr::Abs(inner)
            | BindExpr::Ceil(inner)
            | BindExpr::Floor(inner)
            | BindExpr::Round(inner)
            | BindExpr::Str(inner)
            | BindExpr::StrLen(inner)
            | BindExpr::UCase(inner)
            | BindExpr::LCase(inner)
            | BindExpr::EncodeForUri(inner)
            | BindExpr::Md5(inner)
            | BindExpr::Sha1(inner)
            | BindExpr::Sha256(inner)
            | BindExpr::Sha384(inner)
            | BindExpr::Sha512(inner)
            | BindExpr::CastInteger(inner)
            | BindExpr::CastDecimal(inner)
            | BindExpr::CastDouble(inner)
            | BindExpr::CastFloat(inner)
            | BindExpr::CastString(inner)
            | BindExpr::Year(inner)
            | BindExpr::Month(inner)
            | BindExpr::Day(inner)
            | BindExpr::Hours(inner)
            | BindExpr::Minutes(inner)
            | BindExpr::Seconds(inner)
            | BindExpr::Timezone(inner)
            | BindExpr::Tz(inner)
            | BindExpr::Lang(inner)
            | BindExpr::LangDir(inner)
            | BindExpr::Iri(inner)
            | BindExpr::TermString(inner)
            | BindExpr::IriToUri(inner)
            | BindExpr::EscapeHtmlUri(inner)
            | BindExpr::CastAnyUri(inner)
            | BindExpr::CastDate(inner)
            | BindExpr::CastDateTimeStamp(inner)
            | BindExpr::CastDayTimeDuration(inner)
            | BindExpr::CastDuration(inner)
            | BindExpr::CastGDay(inner)
            | BindExpr::CastGMonth(inner)
            | BindExpr::CastGMonthDay(inner)
            | BindExpr::CastGYear(inner)
            | BindExpr::CastGYearMonth(inner)
            | BindExpr::CastTime(inner)
            | BindExpr::CastYearMonthDuration(inner)
            | BindExpr::Datatype(inner)
            | BindExpr::CastBoolean(inner)
            | BindExpr::CastDateTime(inner)
            | BindExpr::BNode(inner)
            | BindExpr::Sqrt(inner)
            | BindExpr::Cbrt(inner)
            | BindExpr::Log(inner)
            | BindExpr::Log10(inner)
            | BindExpr::Log2(inner)
            | BindExpr::Exp(inner)
            | BindExpr::Exp10(inner)
            | BindExpr::Exp2(inner)
            | BindExpr::Sin(inner)
            | BindExpr::Cos(inner)
            | BindExpr::Asin(inner)
            | BindExpr::Acos(inner)
            | BindExpr::Tan(inner)
            | BindExpr::Atan(inner)
            | BindExpr::Sinh(inner)
            | BindExpr::Cosh(inner)
            | BindExpr::Tanh(inner)
            | BindExpr::Asinh(inner)
            | BindExpr::Acosh(inner)
            | BindExpr::Atanh(inner)
            | BindExpr::Erf(inner)
            | BindExpr::Erfc(inner)
            | BindExpr::Gamma(inner)
            | BindExpr::Lgamma(inner) => pending.push(*inner),
            BindExpr::If {
                condition,
                then_branch,
                else_branch,
            } => {
                pending.push(*condition);
                pending.push(*then_branch);
                pending.push(*else_branch);
            }
            BindExpr::Now
            | BindExpr::Rand
            | BindExpr::Uuid
            | BindExpr::StrUuid
            | BindExpr::FreshBNode
            | BindExpr::Pi => {}
            BindExpr::Boolean(filter) => {
                (*filter).discard_with(|operand| pending.push(operand));
            }
            BindExpr::Concat(parts)
            | BindExpr::Coalesce(parts)
            | BindExpr::MinFn(parts)
            | BindExpr::MaxFn(parts) => {
                for part in parts {
                    pending.push(part);
                }
            }
            BindExpr::SubStr { value, start, len } => {
                pending.push(*value);
                pending.push(*start);
                if let Some(len) = len {
                    pending.push(*len);
                }
            }
            BindExpr::StrBefore(value, needle) | BindExpr::StrAfter(value, needle) => {
                pending.push(*value);
                pending.push(*needle);
            }
            BindExpr::Replace {
                value,
                pattern,
                replacement,
                flags,
            } => {
                pending.push(*value);
                pending.push(*pattern);
                pending.push(*replacement);
                if let Some(flags) = flags {
                    pending.push(*flags);
                }
            }
        }
    }
}
