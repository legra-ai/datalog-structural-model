//! Exact scalar-operation identity catalogue.

/// An operation represented by [`crate::BindExpr`], independent of evaluator support.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[non_exhaustive]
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
    /// IRI construction with an explicit base operand.
    IriWithBase,
    /// General RDF-term stringification.
    TermString,
    /// XPath IRI-to-URI character escaping.
    IriToUri,
    /// XPath HTML URI character escaping.
    EscapeHtmlUri,
    /// Datatype conversion to `xsd:anyURI`.
    CastAnyUri,
    /// Datatype conversion to `xsd:date`.
    CastDate,
    /// Datatype conversion to `xsd:dateTimeStamp`.
    CastDateTimeStamp,
    /// Datatype conversion to `xsd:dayTimeDuration`.
    CastDayTimeDuration,
    /// Datatype conversion to `xsd:duration`.
    CastDuration,
    /// Datatype conversion to `xsd:gDay`.
    CastGDay,
    /// Datatype conversion to `xsd:gMonth`.
    CastGMonth,
    /// Datatype conversion to `xsd:gMonthDay`.
    CastGMonthDay,
    /// Datatype conversion to `xsd:gYear`.
    CastGYear,
    /// Datatype conversion to `xsd:gYearMonth`.
    CastGYearMonth,
    /// Datatype conversion to `xsd:time`.
    CastTime,
    /// Datatype conversion to `xsd:yearMonthDuration`.
    CastYearMonthDuration,
    /// Great-circle distance from two explicit latitude/longitude pairs.
    GeoDistance,
    /// Component-based `xsd:duration` construction.
    ConstructDuration,
    /// Component-based `xsd:yearMonthDuration` construction.
    ConstructYearMonthDuration,
    /// Component-based `xsd:dayTimeDuration` construction.
    ConstructDayTimeDuration,
    /// Component-based `xsd:dateTime` construction.
    ConstructDateTime,
    /// Component-based `xsd:dateTimeStamp` construction.
    ConstructDateTimeStamp,
    /// Component-based `xsd:time` construction.
    ConstructTime,
    /// Component-based `xsd:date` construction.
    ConstructDate,
    /// Component-based `xsd:gDay` construction.
    ConstructGDay,
    /// Component-based `xsd:gMonth` construction.
    ConstructGMonth,
    /// Component-based `xsd:gMonthDay` construction.
    ConstructGMonthDay,
    /// Component-based `xsd:gYearMonth` construction.
    ConstructGYearMonth,
    /// Component-based `xsd:gYear` construction.
    ConstructGYear,
    /// Similarity under an evaluator-selected embedding model.
    SemanticSimilarity,
    /// RDF 1.2 `TRIPLE(subject, predicate, object)` construction.
    Triple,
    /// RDF 1.2 `SUBJECT(triple)` access.
    Subject,
    /// RDF 1.2 `PREDICATE(triple)` access.
    Predicate,
    /// RDF 1.2 `OBJECT(triple)` access.
    Object,
    /// Read the base direction of a literal.
    LangDir,
    /// Construct a literal with a language tag and a base direction.
    StrLangDir,
}
