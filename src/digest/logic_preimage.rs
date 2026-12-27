//! Canonical preimages of builtin filters and binding expressions.

use super::{domain::CanonicalPreimage, sink::PreimageSink};
use crate::{BindExpr, BuiltinFilter};

/// Writes an optional child: tag 0 for absent, tag 1 then the value.
fn write_optional<T: CanonicalPreimage>(value: Option<&T>, sink: &mut PreimageSink) {
    match value {
        None => sink.tag(0),
        Some(value) => {
            sink.tag(1);
            value.write_preimage(sink);
        }
    }
}

impl<T: CanonicalPreimage> CanonicalPreimage for Box<T> {
    fn write_preimage(&self, sink: &mut PreimageSink) {
        T::write_preimage(self, sink);
    }
}

impl<Operand> BuiltinFilter<Operand> {
    fn write_pair(tag: u8, left: &Operand, right: &Operand, sink: &mut PreimageSink)
    where
        Operand: CanonicalPreimage,
    {
        sink.tag(tag);
        left.write_preimage(sink);
        right.write_preimage(sink);
    }

    fn write_unary(tag: u8, term: &Operand, sink: &mut PreimageSink)
    where
        Operand: CanonicalPreimage,
    {
        sink.tag(tag);
        term.write_preimage(sink);
    }

    fn write_membership(tag: u8, value: &Operand, candidates: &[Operand], sink: &mut PreimageSink)
    where
        Operand: CanonicalPreimage,
    {
        sink.tag(tag);
        value.write_preimage(sink);
        Operand::write_sequence(candidates, sink);
    }
}

impl<Operand: CanonicalPreimage> CanonicalPreimage for BuiltinFilter<Operand> {
    fn write_preimage(&self, sink: &mut PreimageSink) {
        match self {
            Self::Eq(a, b) => Self::write_pair(0, a, b, sink),
            Self::SameTerm(a, b) => Self::write_pair(18, a, b, sink),
            Self::Ne(a, b) => Self::write_pair(1, a, b, sink),
            Self::Lt(a, b) => Self::write_pair(2, a, b, sink),
            Self::Le(a, b) => Self::write_pair(3, a, b, sink),
            Self::Gt(a, b) => Self::write_pair(4, a, b, sink),
            Self::Ge(a, b) => Self::write_pair(5, a, b, sink),
            Self::StrStarts(a, b) => Self::write_pair(6, a, b, sink),
            Self::StrEnds(a, b) => Self::write_pair(7, a, b, sink),
            Self::Contains(a, b) => Self::write_pair(8, a, b, sink),
            Self::RegexMatch {
                value,
                pattern,
                flags,
            } => {
                Self::write_pair(9, value, pattern, sink);
                write_optional(flags.as_ref(), sink);
            }
            Self::IsIri(a) => Self::write_unary(10, a, sink),
            Self::IsLiteral(a) => Self::write_unary(11, a, sink),
            Self::IsBlank(a) => Self::write_unary(12, a, sink),
            Self::IsNumeric(a) => Self::write_unary(13, a, sink),
            Self::IsInteger(a) => Self::write_unary(19, a, sink),
            Self::IsDecimal(a) => Self::write_unary(20, a, sink),
            Self::Bound(a) => Self::write_unary(21, a, sink),
            Self::IsTriple(a) => Self::write_unary(24, a, sink),
            Self::HasLang(a) => Self::write_unary(25, a, sink),
            Self::HasLangDir(a) => Self::write_unary(26, a, sink),
            Self::LangMatches(a, b) => Self::write_pair(14, a, b, sink),
            Self::And(a, b) => {
                sink.tag(15);
                a.write_preimage(sink);
                b.write_preimage(sink);
            }
            Self::Or(a, b) => {
                sink.tag(16);
                a.write_preimage(sink);
                b.write_preimage(sink);
            }
            Self::Not(a) => {
                sink.tag(17);
                a.write_preimage(sink);
            }
            Self::In { value, candidates } => Self::write_membership(22, value, candidates, sink),
            Self::NotIn { value, candidates } => {
                Self::write_membership(23, value, candidates, sink);
            }
        }
    }
}

impl BindExpr {
    fn write_unary(tag: u8, operand: &Self, sink: &mut PreimageSink) {
        sink.tag(tag);
        operand.write_preimage(sink);
    }

    fn write_binary(tag: u8, left: &Self, right: &Self, sink: &mut PreimageSink) {
        sink.tag(tag);
        left.write_preimage(sink);
        right.write_preimage(sink);
    }
}

impl CanonicalPreimage for BindExpr {
    fn write_preimage(&self, sink: &mut PreimageSink) {
        match self {
            Self::ConstructTemporal(constructor) => {
                sink.tag(112);
                constructor.write_preimage(sink);
            }
            Self::TripleTermFunction(function) => {
                sink.tag(114);
                function.write_preimage(sink);
            }
            Self::GeoDistance(distance) => {
                sink.tag(111);
                for operand in distance.operands() {
                    operand.write_preimage(sink);
                }
            }
            Self::Term(term) => {
                sink.tag(0);
                term.write_preimage(sink);
            }
            Self::Add(a, b) => Self::write_binary(1, a, b, sink),
            Self::Sub(a, b) => Self::write_binary(2, a, b, sink),
            Self::Mul(a, b) => Self::write_binary(3, a, b, sink),
            Self::Div(a, b) => Self::write_binary(4, a, b, sink),
            Self::StrBefore(a, b) => Self::write_binary(5, a, b, sink),
            Self::StrAfter(a, b) => Self::write_binary(6, a, b, sink),
            Self::Concat(parts) => {
                sink.tag(7);
                Self::write_sequence(parts, sink);
            }
            Self::SubStr { value, start, len } => {
                Self::write_binary(8, value, start, sink);
                write_optional(len.as_ref(), sink);
            }
            Self::Replace {
                value,
                pattern,
                replacement,
                flags,
            } => {
                Self::write_binary(9, value, pattern, sink);
                replacement.write_preimage(sink);
                write_optional(flags.as_ref(), sink);
            }
            Self::Neg(a) => Self::write_unary(10, a, sink),
            Self::Abs(a) => Self::write_unary(11, a, sink),
            Self::Ceil(a) => Self::write_unary(12, a, sink),
            Self::Floor(a) => Self::write_unary(13, a, sink),
            Self::Round(a) => Self::write_unary(14, a, sink),
            Self::Str(a) => Self::write_unary(15, a, sink),
            Self::StrLen(a) => Self::write_unary(16, a, sink),
            Self::UCase(a) => Self::write_unary(17, a, sink),
            Self::LCase(a) => Self::write_unary(18, a, sink),
            Self::EncodeForUri(a) => Self::write_unary(19, a, sink),
            Self::Md5(a) => Self::write_unary(20, a, sink),
            Self::Sha1(a) => Self::write_unary(21, a, sink),
            Self::Sha256(a) => Self::write_unary(22, a, sink),
            Self::Sha384(a) => Self::write_unary(23, a, sink),
            Self::Sha512(a) => Self::write_unary(24, a, sink),
            Self::CastInteger(a) => Self::write_unary(25, a, sink),
            Self::CastDecimal(a) => Self::write_unary(26, a, sink),
            Self::CastDouble(a) => Self::write_unary(27, a, sink),
            Self::CastFloat(a) => Self::write_unary(28, a, sink),
            Self::CastString(a) => Self::write_unary(29, a, sink),
            Self::Year(a) => Self::write_unary(30, a, sink),
            Self::Month(a) => Self::write_unary(31, a, sink),
            Self::Day(a) => Self::write_unary(32, a, sink),
            Self::Hours(a) => Self::write_unary(33, a, sink),
            Self::Minutes(a) => Self::write_unary(34, a, sink),
            Self::Seconds(a) => Self::write_unary(35, a, sink),
            Self::Timezone(a) => Self::write_unary(36, a, sink),
            Self::Tz(a) => Self::write_unary(37, a, sink),
            Self::Lang(a) => Self::write_unary(38, a, sink),
            Self::Iri(a) => Self::write_unary(39, a, sink),
            Self::IriWithBase(value, base) => Self::write_binary(95, value, base, sink),
            Self::TermString(a) => Self::write_unary(96, a, sink),
            Self::IriToUri(a) => Self::write_unary(97, a, sink),
            Self::EscapeHtmlUri(a) => Self::write_unary(98, a, sink),
            Self::CastAnyUri(a) => Self::write_unary(99, a, sink),
            Self::CastDate(a) => Self::write_unary(100, a, sink),
            Self::CastDateTimeStamp(a) => Self::write_unary(101, a, sink),
            Self::CastDayTimeDuration(a) => Self::write_unary(102, a, sink),
            Self::CastDuration(a) => Self::write_unary(103, a, sink),
            Self::CastGDay(a) => Self::write_unary(104, a, sink),
            Self::CastGMonth(a) => Self::write_unary(105, a, sink),
            Self::CastGMonthDay(a) => Self::write_unary(106, a, sink),
            Self::CastGYear(a) => Self::write_unary(107, a, sink),
            Self::CastGYearMonth(a) => Self::write_unary(108, a, sink),
            Self::CastTime(a) => Self::write_unary(109, a, sink),
            Self::CastYearMonthDuration(a) => Self::write_unary(110, a, sink),
            Self::BNode(a) => Self::write_unary(40, a, sink),
            Self::Now => sink.tag(41),
            Self::If {
                condition,
                then_branch,
                else_branch,
            } => {
                sink.tag(44);
                condition.write_preimage(sink);
                then_branch.write_preimage(sink);
                else_branch.write_preimage(sink);
            }
            Self::Boolean(filter) => {
                sink.tag(43);
                filter.write_preimage(sink);
            }
            Self::Coalesce(parts) => {
                sink.tag(42);
                Self::write_sequence(parts, sink);
            }
            Self::Datatype(operand) => Self::write_unary(45, operand, sink),
            Self::StrDt(left, right) => Self::write_binary(46, left, right, sink),
            Self::StrLang(left, right) => Self::write_binary(47, left, right, sink),
            Self::CastBoolean(operand) => Self::write_unary(48, operand, sink),
            Self::CastDateTime(operand) => Self::write_unary(49, operand, sink),
            Self::IntegerDiv(left, right) => Self::write_binary(50, left, right, sink),
            Self::Mod(left, right) => Self::write_binary(51, left, right, sink),
            Self::Pos(operand) => Self::write_unary(52, operand, sink),
            Self::Rand => sink.tag(53),
            Self::Uuid => sink.tag(54),
            Self::StrUuid => sink.tag(55),
            Self::FreshBNode => sink.tag(56),
            Self::Sqrt(operand) => Self::write_unary(57, operand, sink),
            Self::Cbrt(operand) => Self::write_unary(58, operand, sink),
            Self::Log(operand) => Self::write_unary(59, operand, sink),
            Self::Log10(operand) => Self::write_unary(60, operand, sink),
            Self::Log2(operand) => Self::write_unary(61, operand, sink),
            Self::Exp(operand) => Self::write_unary(62, operand, sink),
            Self::Exp10(operand) => Self::write_unary(63, operand, sink),
            Self::Exp2(operand) => Self::write_unary(64, operand, sink),
            Self::Sin(operand) => Self::write_unary(65, operand, sink),
            Self::Cos(operand) => Self::write_unary(66, operand, sink),
            Self::Asin(operand) => Self::write_unary(67, operand, sink),
            Self::Acos(operand) => Self::write_unary(68, operand, sink),
            Self::Tan(operand) => Self::write_unary(69, operand, sink),
            Self::Atan(operand) => Self::write_unary(70, operand, sink),
            Self::Sinh(operand) => Self::write_unary(71, operand, sink),
            Self::Cosh(operand) => Self::write_unary(72, operand, sink),
            Self::Tanh(operand) => Self::write_unary(73, operand, sink),
            Self::Asinh(operand) => Self::write_unary(74, operand, sink),
            Self::Acosh(operand) => Self::write_unary(75, operand, sink),
            Self::Atanh(operand) => Self::write_unary(76, operand, sink),
            Self::Erf(operand) => Self::write_unary(77, operand, sink),
            Self::Erfc(operand) => Self::write_unary(78, operand, sink),
            Self::Gamma(operand) => Self::write_unary(79, operand, sink),
            Self::Lgamma(operand) => Self::write_unary(80, operand, sink),
            Self::Pow(left, right) => Self::write_binary(81, left, right, sink),
            Self::Hypot(left, right) => Self::write_binary(82, left, right, sink),
            Self::SemanticSimilarity(left, right) => Self::write_binary(113, left, right, sink),
            Self::LangDir(operand) => Self::write_unary(115, operand, sink),
            Self::StrLangDir {
                lexical,
                language,
                direction,
            } => {
                sink.tag(116);
                lexical.write_preimage(sink);
                language.write_preimage(sink);
                direction.write_preimage(sink);
            }
            Self::Atan2(left, right) => Self::write_binary(83, left, right, sink),
            Self::Years(operand) => Self::write_unary(87, operand, sink),
            Self::Months(operand) => Self::write_unary(88, operand, sink),
            Self::Days(operand) => Self::write_unary(89, operand, sink),
            Self::DurationMonths(operand) => Self::write_unary(90, operand, sink),
            Self::DurationSeconds(operand) => Self::write_unary(91, operand, sink),
            Self::TimeOnTimeline(operand) => Self::write_unary(92, operand, sink),
            Self::DayOfWeek(operand) => Self::write_unary(93, operand, sink),
            Self::ToTimezone(adjustment) => {
                sink.tag(94);
                adjustment.value().write_preimage(sink);
                write_optional(adjustment.timezone(), sink);
            }
            Self::Pi => sink.tag(84),
            Self::MinFn(parts) => {
                sink.tag(85);
                Self::write_sequence(parts, sink);
            }
            Self::MaxFn(parts) => {
                sink.tag(86);
                Self::write_sequence(parts, sink);
            }
        }
    }
}
