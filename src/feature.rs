//! Exact built-in operation identities used by capability declarations.
use crate::BuiltinFilter;

mod binding;
/// An operation represented by [`crate::BindExpr`], independent of evaluator support.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
pub enum BindingKind {
    /// The `Term` operation.
    Term,
    /// The `Add` operation.
    Add,
    /// The `Sub` operation.
    Sub,
    /// The `Mul` operation.
    Mul,
    /// The `Div` operation.
    Div,
    /// The `Neg` operation.
    Neg,
    /// The `Abs` operation.
    Abs,
    /// The `Ceil` operation.
    Ceil,
    /// The `Floor` operation.
    Floor,
    /// The `Round` operation.
    Round,
    /// The `Str` operation.
    Str,
    /// The `StrLen` operation.
    StrLen,
    /// The `UCase` operation.
    UCase,
    /// The `LCase` operation.
    LCase,
    /// The `Concat` operation.
    Concat,
    /// The `SubStr` operation.
    SubStr,
    /// The `StrBefore` operation.
    StrBefore,
    /// The `StrAfter` operation.
    StrAfter,
    /// The `Replace` operation.
    Replace,
    /// The `EncodeForUri` operation.
    EncodeForUri,
    /// The `Md5` operation.
    Md5,
    /// The `Sha1` operation.
    Sha1,
    /// The `Sha256` operation.
    Sha256,
    /// The `Sha384` operation.
    Sha384,
    /// The `Sha512` operation.
    Sha512,
    /// The `CastInteger` operation.
    CastInteger,
    /// The `CastDecimal` operation.
    CastDecimal,
    /// The `CastDouble` operation.
    CastDouble,
    /// The `CastFloat` operation.
    CastFloat,
    /// The `CastString` operation.
    CastString,
    /// The `Year` operation.
    Year,
    /// The `Month` operation.
    Month,
    /// The `Day` operation.
    Day,
    /// The `Hours` operation.
    Hours,
    /// The `Minutes` operation.
    Minutes,
    /// The `Seconds` operation.
    Seconds,
    /// The `Timezone` operation.
    Timezone,
    /// The `Tz` operation.
    Tz,
    /// The `Now` operation.
    Now,
    /// The `Lang` operation.
    Lang,
    /// The `Iri` operation.
    Iri,
    /// The `BNode` operation.
    BNode,
    /// The ordered `Coalesce` operation.
    Coalesce,
    /// Materialize a defined predicate result as a Boolean value.
    Boolean,
    /// Conditional selection of one expression branch.
    If,
    /// Read the datatype IRI of a literal expression.
    Datatype,
    /// Construct a literal with an explicit datatype IRI.
    StrDt,
    /// Construct a literal with a language tag.
    StrLang,
    /// Convert a value to the Boolean datatype.
    CastBoolean,
    /// Convert a value to the date-time datatype.
    CastDateTime,
    /// Integer quotient of two operands.
    IntegerDiv,
    /// Numeric remainder.
    Mod,
    /// Unary arithmetic plus.
    Pos,
    /// The `Rand` operation.
    Rand,
    /// The `Uuid` operation.
    Uuid,
    /// The `StrUuid` operation.
    StrUuid,
    /// The `FreshBNode` operation.
    FreshBNode,
    /// The `Sqrt` operation.
    Sqrt,
    /// The `Cbrt` operation.
    Cbrt,
    /// The `Log` operation.
    Log,
    /// The `Log10` operation.
    Log10,
    /// The `Log2` operation.
    Log2,
    /// The `Exp` operation.
    Exp,
    /// The `Exp10` operation.
    Exp10,
    /// The `Exp2` operation.
    Exp2,
    /// The `Sin` operation.
    Sin,
    /// The `Cos` operation.
    Cos,
    /// The `Asin` operation.
    Asin,
    /// The `Acos` operation.
    Acos,
    /// The `Tan` operation.
    Tan,
    /// The `Atan` operation.
    Atan,
    /// The `Sinh` operation.
    Sinh,
    /// The `Cosh` operation.
    Cosh,
    /// The `Tanh` operation.
    Tanh,
    /// The `Asinh` operation.
    Asinh,
    /// The `Acosh` operation.
    Acosh,
    /// The `Atanh` operation.
    Atanh,
    /// The `Erf` operation.
    Erf,
    /// The `Erfc` operation.
    Erfc,
    /// The `Gamma` operation.
    Gamma,
    /// The `Lgamma` operation.
    Lgamma,
    /// The `Pow` operation.
    Pow,
    /// The `Hypot` operation.
    Hypot,
    /// The `Atan2` operation.
    Atan2,
    /// The `Pi` operation.
    Pi,
    /// The `MinFn` operation.
    MinFn,
    /// The `MaxFn` operation.
    MaxFn,
    /// The `Years` operation.
    Years,
    /// The `Months` operation.
    Months,
    /// The `Days` operation.
    Days,
    /// The `DurationMonths` operation.
    DurationMonths,
    /// The `DurationSeconds` operation.
    DurationSeconds,
    /// The `TimeOnTimeline` operation.
    TimeOnTimeline,
    /// The `DayOfWeek` operation.
    DayOfWeek,
    /// Explicit target-timezone adjustment or offset removal.
    ToTimezone,
}
impl BindingKind {
    /// Every operation in this model revision.
    pub const ALL: &'static [Self] = &[
        Self::Term,
        Self::Add,
        Self::Sub,
        Self::Mul,
        Self::Div,
        Self::Neg,
        Self::Abs,
        Self::Ceil,
        Self::Floor,
        Self::Round,
        Self::Str,
        Self::StrLen,
        Self::UCase,
        Self::LCase,
        Self::Concat,
        Self::SubStr,
        Self::StrBefore,
        Self::StrAfter,
        Self::Replace,
        Self::EncodeForUri,
        Self::Md5,
        Self::Sha1,
        Self::Sha256,
        Self::Sha384,
        Self::Sha512,
        Self::CastInteger,
        Self::CastDecimal,
        Self::CastDouble,
        Self::CastFloat,
        Self::CastString,
        Self::Year,
        Self::Month,
        Self::Day,
        Self::Hours,
        Self::Minutes,
        Self::Seconds,
        Self::Timezone,
        Self::Tz,
        Self::Now,
        Self::Lang,
        Self::Iri,
        Self::BNode,
        Self::Coalesce,
        Self::Boolean,
        Self::If,
        Self::Datatype,
        Self::StrDt,
        Self::StrLang,
        Self::CastBoolean,
        Self::CastDateTime,
        Self::IntegerDiv,
        Self::Mod,
        Self::Pos,
        Self::Rand,
        Self::Uuid,
        Self::StrUuid,
        Self::FreshBNode,
        Self::Sqrt,
        Self::Cbrt,
        Self::Log,
        Self::Log10,
        Self::Log2,
        Self::Exp,
        Self::Exp10,
        Self::Exp2,
        Self::Sin,
        Self::Cos,
        Self::Asin,
        Self::Acos,
        Self::Tan,
        Self::Atan,
        Self::Sinh,
        Self::Cosh,
        Self::Tanh,
        Self::Asinh,
        Self::Acosh,
        Self::Atanh,
        Self::Erf,
        Self::Erfc,
        Self::Gamma,
        Self::Lgamma,
        Self::Pow,
        Self::Hypot,
        Self::Atan2,
        Self::Pi,
        Self::MinFn,
        Self::MaxFn,
        Self::Years,
        Self::Months,
        Self::Days,
        Self::DurationMonths,
        Self::DurationSeconds,
        Self::TimeOnTimeline,
        Self::DayOfWeek,
        Self::ToTimezone,
    ];
}
/// An operation represented by [`BuiltinFilter`], independent of evaluator support.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
pub enum FilterKind {
    /// The `Eq` operation.
    Eq,
    /// The `Ne` operation.
    Ne,
    /// The `Lt` operation.
    Lt,
    /// The `Le` operation.
    Le,
    /// The `Gt` operation.
    Gt,
    /// The `Ge` operation.
    Ge,
    /// The `StrStarts` operation.
    StrStarts,
    /// The `StrEnds` operation.
    StrEnds,
    /// The `Contains` operation.
    Contains,
    /// The `RegexMatch` operation.
    RegexMatch,
    /// The `IsIri` operation.
    IsIri,
    /// The `IsLiteral` operation.
    IsLiteral,
    /// The `IsBlank` operation.
    IsBlank,
    /// The `IsNumeric` operation.
    IsNumeric,
    /// The `LangMatches` operation.
    LangMatches,
    /// The `And` operation.
    And,
    /// The `Or` operation.
    Or,
    /// The `Not` operation.
    Not,
    /// Exact identity of resolved terms without value coercion.
    SameTerm,
}
impl FilterKind {
    /// Every operation in this model revision.
    pub const ALL: &'static [Self] = &[
        Self::Eq,
        Self::Ne,
        Self::Lt,
        Self::Le,
        Self::Gt,
        Self::Ge,
        Self::StrStarts,
        Self::StrEnds,
        Self::Contains,
        Self::RegexMatch,
        Self::IsIri,
        Self::IsLiteral,
        Self::IsBlank,
        Self::IsNumeric,
        Self::LangMatches,
        Self::And,
        Self::Or,
        Self::Not,
        Self::SameTerm,
    ];
}
impl<Operand> BuiltinFilter<Operand> {
    /// Return this expression’s operation identity.
    #[must_use]
    pub fn kind(&self) -> FilterKind {
        match self {
            Self::Eq(..) => FilterKind::Eq,
            Self::Ne(..) => FilterKind::Ne,
            Self::Lt(..) => FilterKind::Lt,
            Self::Le(..) => FilterKind::Le,
            Self::Gt(..) => FilterKind::Gt,
            Self::Ge(..) => FilterKind::Ge,
            Self::StrStarts(..) => FilterKind::StrStarts,
            Self::StrEnds(..) => FilterKind::StrEnds,
            Self::Contains(..) => FilterKind::Contains,
            Self::RegexMatch { .. } => FilterKind::RegexMatch,
            Self::IsIri(..) => FilterKind::IsIri,
            Self::IsLiteral(..) => FilterKind::IsLiteral,
            Self::IsBlank(..) => FilterKind::IsBlank,
            Self::IsNumeric(..) => FilterKind::IsNumeric,
            Self::LangMatches(..) => FilterKind::LangMatches,
            Self::And(..) => FilterKind::And,
            Self::Or(..) => FilterKind::Or,
            Self::Not(..) => FilterKind::Not,
            Self::SameTerm(..) => FilterKind::SameTerm,
        }
    }
}
