//! The [`BindExpr`] expression enum.

use crate::ir::{GeographicDistance, TemporalConstructor, TripleTermFunction};
use crate::ir::{filter::BuiltinFilter, term::Term, timezone::TimezoneAdjustment};

/// Expression carried by [`Literal::Bind`](crate::ir::literal::Literal::Bind).
///
/// Evaluators resolve variables from bindings in identity, numeric, string, cast and temporal expressions.
/// Validates scope and exact requirements without parsing or evaluating payloads.
/// Evaluators own datatypes, precision/range/promotion, encoding and undefined results.
/// Scalar extrema leave ordering and undefined empty inputs to evaluators; they do not fold groups.
/// Representation is not execution. Enclosing operations select, propagate or handle undefined results;
/// this model neither discards rule candidates nor selects the evaluator's top-level BIND policy.
#[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub enum BindExpr {
    /// Identity binding, including variable renaming such as `BIND(?x AS ?y)`.
    Term(Term),
    /// Addition. The selected evaluator owns supported operand domains,
    /// datatype promotion, result encoding and undefined-result handling.
    Add(Box<BindExpr>, Box<BindExpr>),
    /// Subtraction. Supported numeric or temporal operand pairs and result
    /// datatypes belong to the selected evaluator.
    Sub(Box<BindExpr>, Box<BindExpr>),
    /// Numeric multiplication; datatype support and promotion belong to the evaluator.
    Mul(Box<BindExpr>, Box<BindExpr>),
    /// Numeric division; the evaluator determines the result datatype and
    /// handling of undefined operations such as division by zero.
    Div(Box<BindExpr>, Box<BindExpr>),
    /// Numeric negation; the evaluator determines the supported value domain.
    Neg(Box<BindExpr>),
    /// `ABS(numeric)` — absolute value; unsupported operands are undefined.
    Abs(Box<BindExpr>),
    /// `CEIL(numeric)` — smallest integer-valued result ≥ the input,
    /// preserving the input's SPARQL numeric datatype. For an
    /// `xsd:integer` input the value passes through unchanged. For
    /// an `xsd:decimal` input the lexical form is the integer
    /// ceiling (no fractional component) but the datatype stays
    /// `xsd:decimal` per SPARQL 1.1 §17.4.4.4.
    Ceil(Box<BindExpr>),
    /// `FLOOR(numeric)` — largest integer-valued result ≤ the input,
    /// preserving the input's SPARQL numeric datatype; symmetric to [`Self::Ceil`].
    Floor(Box<BindExpr>),
    /// `ROUND(numeric)` — round half toward positive infinity
    /// (`XPath` `fn:round` semantics, matching SPARQL 1.1
    /// §17.4.4.6). Preserves the input's SPARQL numeric datatype.
    Round(Box<BindExpr>),
    /// `STR(value)` — string conversion. The selected evaluator owns
    /// admissible term kinds, lexical extraction and string-literal encoding.
    Str(Box<BindExpr>),
    /// `STRLEN(?x)` — lexical Unicode scalar count as an `xsd:integer` literal.
    StrLen(Box<BindExpr>),
    /// `UCASE(?x)` — uppercase the lexical form (Unicode-aware).
    UCase(Box<BindExpr>),
    /// `LCASE(?x)` — lowercase the lexical form (Unicode-aware).
    LCase(Box<BindExpr>),
    /// `CONCAT(values...)` — concatenate string-valued operands. The evaluator
    /// owns datatype and language compatibility and the output representation.
    Concat(Vec<BindExpr>),
    /// `SUBSTR(value, start, len?)` — substring extraction. The evaluator owns
    /// position conversion, bounds and operand compatibility under its selected
    /// string contract; this model does not manipulate string payloads.
    SubStr {
        /// The string-valued source expression.
        value: Box<BindExpr>,
        /// 1-based start position, in Unicode scalars.
        start: Box<BindExpr>,
        /// Optional length, in Unicode scalars. `None` means
        /// "until end".
        len: Option<Box<BindExpr>>,
    },
    /// `STRBEFORE(value, needle)` requires compatible string-literal operands.
    /// A match, including an empty needle, preserves the first literal's kind
    /// and metadata. No match returns an empty plain literal; incompatible
    /// operands are undefined. Classification and encoding are evaluator-owned.
    /// See [SPARQL STRBEFORE](https://www.w3.org/TR/sparql11-query/#func-strbefore).
    StrBefore(Box<BindExpr>, Box<BindExpr>),
    /// [STRAFTER](https://www.w3.org/TR/sparql11-query/#func-strafter) uses [`Self::StrBefore`]'s rules.
    /// A match retains the first literal's kind and metadata; an empty needle
    /// returns its full string. No match returns an empty plain literal.
    StrAfter(Box<BindExpr>, Box<BindExpr>),
    /// `REPLACE(value, pattern, replacement, flags?)` — regular-expression
    /// replacement. Pattern syntax, supported flags and replacement interpretation
    /// belong to the selected evaluator. Invalid operands can make this expression
    /// undefined; the enclosing expression determines how that result is handled.
    Replace {
        /// The string-valued source expression.
        value: Box<BindExpr>,
        /// The regex pattern.
        pattern: Box<BindExpr>,
        /// Replacement expression; template and capture-reference syntax
        /// belong to the selected evaluator.
        replacement: Box<BindExpr>,
        /// Optional flags string (e.g. `"i"`, `"im"`).
        flags: Option<Box<BindExpr>>,
    },
    /// `ENCODE_FOR_URI(value)` — percent-encode every code point
    /// outside the RFC 3986 unreserved set (`ALPHA` / `DIGIT` /
    /// `-` / `.` / `_` / `~`) into its UTF-8-byte `%HH` form.
    EncodeForUri(Box<BindExpr>),
    /// `MD5(value)` — RFC 1321 message digest of the lexical
    /// form's UTF-8 bytes. Result is a plain literal carrying
    /// the lowercase hex digest.
    Md5(Box<BindExpr>),
    /// `SHA1(value)` — FIPS 180-4 SHA-1 digest. Result is a
    /// plain literal carrying the lowercase hex digest.
    Sha1(Box<BindExpr>),
    /// `SHA256(value)` — FIPS 180-4 SHA-256 digest.
    Sha256(Box<BindExpr>),
    /// `SHA384(value)` — FIPS 180-4 SHA-384 digest.
    Sha384(Box<BindExpr>),
    /// `SHA512(value)` — FIPS 180-4 SHA-512 digest.
    Sha512(Box<BindExpr>),
    /// Integer datatype conversion; representation and width are evaluator-owned.
    CastInteger(Box<BindExpr>),
    /// Decimal datatype conversion; precision and representation are evaluator-owned.
    CastDecimal(Box<BindExpr>),
    /// Double datatype conversion under the selected evaluator contract.
    CastDouble(Box<BindExpr>),
    /// Float datatype conversion under the selected evaluator contract.
    CastFloat(Box<BindExpr>),
    /// String datatype conversion under the selected evaluator contract.
    CastString(Box<BindExpr>),
    /// `YEAR(value)` — extract a year component. The evaluator owns supported
    /// calendar datatypes, lexical validation and integer result encoding.
    /// Unsupported operands make this expression undefined.
    Year(Box<BindExpr>),
    /// `MONTH(dateTime)` — month component (1–12) as an
    /// `xsd:integer` literal.
    Month(Box<BindExpr>),
    /// `DAY(dateTime)` — day-of-month (1–31) as an
    /// `xsd:integer` literal.
    Day(Box<BindExpr>),
    /// `HOURS(dateTime)` — hour-of-day (0–23) as an
    /// `xsd:integer` literal.
    Hours(Box<BindExpr>),
    /// `MINUTES(dateTime)` — minute-of-hour (0–59) as an
    /// `xsd:integer` literal.
    Minutes(Box<BindExpr>),
    /// `SECONDS(dateTime)` — second-of-minute (including the
    /// fractional part) as an `xsd:decimal` literal.
    Seconds(Box<BindExpr>),
    /// `TIMEZONE(value)` — extract an offset under the evaluator's temporal
    /// contract. A missing timezone can make this expression undefined; it does
    /// not independently decide the fate of the enclosing expression or binding.
    Timezone(Box<BindExpr>),
    /// `TZ(dateTime)` — UTC offset as an `xsd:string` literal:
    /// `"Z"` for UTC, `"+05:00"` / `"-08:00"` etc. for offset
    /// designators, and the empty string when the input has no
    /// timezone.
    Tz(Box<BindExpr>),
    /// `NOW()` — current `xsd:dateTime` (UTC). Every reference within
    /// one rule firing observes the same instant. Different firings may
    /// observe different instants; the program supplies no finite range
    /// of clock values. Termination analysis therefore treats clock-derived
    /// head values as invention controlled by the positive body atoms.
    /// SPARQL query adapters additionally keep the instant fixed throughout
    /// the entire query execution.
    Now,
    /// `LANG(value)` — language-tag extraction. The evaluator owns literal
    /// recognition, language-tag handling and undefined results for unsupported
    /// operand kinds.
    Lang(Box<BindExpr>),
    /// Context-based IRI construction; explicit bases use [`Self::IriWithBase`].
    Iri(Box<BindExpr>),
    /// Deterministic blank-node construction from a string seed.
    /// Equal seeds name the same blank node across rule firings within one
    /// materialization scope. The evaluator owns seed validation, scope
    /// separation and result encoding.
    /// This differs from [SPARQL `BNODE(string)`](https://www.w3.org/TR/sparql11-query/#func-bnode),
    /// whose identities are scoped to individual solution mappings.
    /// Per-call allocation needs its own generator contract; it must not
    /// silently replace this deterministic operation.
    /// See [`Self::FreshBNode`] for the separate per-call generator.
    BNode(Box<BindExpr>),
    /// Ordered `COALESCE` operands. Evaluation selects the first operand that
    /// succeeds and does not evaluate later operands. If every operand is
    /// undefined (including an empty list), the result is undefined.
    ///
    /// All referenced variables still obey this model's binding safety rules.
    /// Static analysis conservatively visits every operand; representing this
    /// operation declares no evaluator support.
    Coalesce(Vec<BindExpr>),
    /// Materialize a predicate result as a Boolean value. Defined `true` and
    /// `false` results both produce a value; an undefined predicate result
    /// remains undefined, rather than becoming `false`.
    ///
    /// The evaluator owns Boolean term encoding and the predicate's value
    /// semantics, including three-valued Boolean composition. This operation
    /// does not select only successful candidates as a body filter does.
    /// All nested filter requirements and variables remain visible to static
    /// analysis. Scalar operands stay inside this predicate tree so fallible
    /// operations retain their Boolean and error-selection evaluation context.
    Boolean(Box<BuiltinFilter<BindExpr>>),
    /// Conditional expression. Evaluate the condition's effective Boolean
    /// value, then evaluate only the selected branch. An undefined condition
    /// makes the expression undefined; it does not select the false branch.
    /// The evaluator owns effective Boolean value and term semantics.
    /// Static validation conservatively inspects all three children.
    If {
        /// Expression whose effective Boolean value selects the branch.
        condition: Box<BindExpr>,
        /// Selected when the condition's effective Boolean value is true.
        then_branch: Box<BindExpr>,
        /// Selected when the condition's effective Boolean value is false.
        else_branch: Box<BindExpr>,
    },
    /// `DATATYPE(value)` — the datatype IRI of a literal operand.
    /// The evaluator owns literal recognition, datatype metadata and IRI
    /// encoding. A nonliteral or undefined operand makes the result undefined.
    /// Static checks inspect the complete operand; this variant does not
    /// implement metadata lookup or datatype lexical validation.
    Datatype(Box<BindExpr>),
    /// `STRDT(lexical, datatype)` — construct a typed literal. The evaluator
    /// checks the string and IRI argument kinds and owns literal encoding.
    /// Construction does not interpret or validate the datatype's value space.
    StrDt(Box<BindExpr>, Box<BindExpr>),
    /// `STRLANG(lexical, language)` — construct a language-tagged literal.
    /// The evaluator checks string operands and the language tag and owns
    /// literal encoding. Both operands remain visible to static analysis.
    StrLang(Box<BindExpr>, Box<BindExpr>),
    /// Boolean datatype conversion, distinct from EBV and predicate materialization.
    CastBoolean(Box<BindExpr>),
    /// Date-time datatype conversion; reads no clock and chooses no timezone.
    CastDateTime(Box<BindExpr>),
    /// `idiv(left, right)` — integer quotient with the fractional part
    /// discarded toward zero. The evaluator owns supported numeric domains,
    /// precision, error handling and integer term encoding.
    IntegerDiv(Box<BindExpr>, Box<BindExpr>),
    /// `mod(left, right)` — numeric remainder. Promotion, special values and
    /// undefined results follow the evaluator's selected arithmetic contract.
    Mod(Box<BindExpr>, Box<BindExpr>),
    /// Unary arithmetic plus. The evaluator validates the arithmetic domain
    /// and owns promotion and result encoding; this is not unconditional
    /// term assignment.
    Pos(Box<BindExpr>),
    /// `RAND()` — a pseudo-random numeric value in [0, 1). The evaluator owns
    /// the random source and result encoding; calls may yield different values.
    Rand,
    /// `UUID()` — a fresh, non-nil UUID IRI for each call. The evaluator owns
    /// UUID generation and IRI encoding.
    Uuid,
    /// `STRUUID()` — the string form of a newly generated UUID, without its
    /// `urn:uuid:` prefix. The evaluator owns string encoding.
    StrUuid,
    /// Zero-argument `BNODE()` — a fresh blank node for each call. The
    /// evaluator owns allocation, dataset separation and execution scope.
    FreshBNode,
    /// Square root.
    Sqrt(Box<BindExpr>),
    /// Cube root.
    Cbrt(Box<BindExpr>),
    /// Natural logarithm.
    Log(Box<BindExpr>),
    /// Base-ten logarithm.
    Log10(Box<BindExpr>),
    /// Base-two logarithm.
    Log2(Box<BindExpr>),
    /// Natural exponential.
    Exp(Box<BindExpr>),
    /// Base-ten exponential.
    Exp10(Box<BindExpr>),
    /// Base-two exponential.
    Exp2(Box<BindExpr>),
    /// Sine, with a radian argument.
    Sin(Box<BindExpr>),
    /// Cosine, with a radian argument.
    Cos(Box<BindExpr>),
    /// Inverse sine, with a radian result.
    Asin(Box<BindExpr>),
    /// Inverse cosine, with a radian result.
    Acos(Box<BindExpr>),
    /// Tangent, with a radian argument.
    Tan(Box<BindExpr>),
    /// Inverse tangent, with a radian result.
    Atan(Box<BindExpr>),
    /// Hyperbolic sine.
    Sinh(Box<BindExpr>),
    /// Hyperbolic cosine.
    Cosh(Box<BindExpr>),
    /// Hyperbolic tangent.
    Tanh(Box<BindExpr>),
    /// Inverse hyperbolic sine.
    Asinh(Box<BindExpr>),
    /// Inverse hyperbolic cosine.
    Acosh(Box<BindExpr>),
    /// Inverse hyperbolic tangent.
    Atanh(Box<BindExpr>),
    /// Error function.
    Erf(Box<BindExpr>),
    /// Complementary error function.
    Erfc(Box<BindExpr>),
    /// Gamma function.
    Gamma(Box<BindExpr>),
    /// Logarithmic gamma function.
    Lgamma(Box<BindExpr>),
    /// Power: the first operand is the base, the second the exponent.
    Pow(Box<BindExpr>, Box<BindExpr>),
    /// Euclidean norm of two operands.
    Hypot(Box<BindExpr>, Box<BindExpr>),
    /// Two-argument inverse tangent: vertical then horizontal component.
    Atan2(Box<BindExpr>, Box<BindExpr>),
    /// The mathematical constant pi; this is not a per-call value generator.
    Pi,
    /// Scalar minimum of the operands, distinct from aggregate minimum.
    MinFn(Vec<BindExpr>),
    /// Scalar maximum of the operands, distinct from aggregate maximum.
    MaxFn(Vec<BindExpr>),
    /// Extract the signed year component of a duration.
    /// Supported datatypes, precision and undefined results are evaluator-owned.
    Years(Box<BindExpr>),
    /// Extract the signed month component of a duration.
    /// Supported datatypes, precision and undefined results are evaluator-owned.
    Months(Box<BindExpr>),
    /// Extract the signed day component of a duration.
    /// Supported datatypes, precision and undefined results are evaluator-owned.
    Days(Box<BindExpr>),
    /// Extract the total month component of a duration value.
    /// Supported datatypes, precision and undefined results are evaluator-owned.
    DurationMonths(Box<BindExpr>),
    /// Extract the total decimal-second component of a duration value.
    /// Supported datatypes, precision and undefined results are evaluator-owned.
    DurationSeconds(Box<BindExpr>),
    /// Map a temporal value to decimal seconds from `0001-01-01T00:00:00`.
    /// Supported datatypes, precision and undefined results are evaluator-owned.
    TimeOnTimeline(Box<BindExpr>),
    /// Extract the local ISO weekday number (Monday 1 through Sunday 7).
    /// Supported datatypes, precision and undefined results are evaluator-owned.
    DayOfWeek(Box<BindExpr>),
    /// Explicit timezone adjustment or offset removal; see [`TimezoneAdjustment`].
    ToTimezone(TimezoneAdjustment),
    /// IRI construction with independent value and explicit base expressions.
    IriWithBase(Box<BindExpr>, Box<BindExpr>),
    /// String representation of arbitrary RDF terms, including blank nodes.
    TermString(Box<BindExpr>),
    /// XPath IRI-to-URI character escaping; does not validate IRI syntax.
    IriToUri(Box<BindExpr>),
    /// XPath HTML URI escaping; preserves printable ASCII, not markup escaping.
    EscapeHtmlUri(Box<BindExpr>),
    /// `xsd:anyURI(value)` datatype conversion.
    CastAnyUri(Box<BindExpr>),
    /// `xsd:date(value)` datatype conversion.
    CastDate(Box<BindExpr>),
    /// `xsd:dateTimeStamp(value)` datatype conversion.
    CastDateTimeStamp(Box<BindExpr>),
    /// `xsd:dayTimeDuration(value)` datatype conversion.
    CastDayTimeDuration(Box<BindExpr>),
    /// `xsd:duration(value)` datatype conversion.
    CastDuration(Box<BindExpr>),
    /// `xsd:gDay(value)` datatype conversion.
    CastGDay(Box<BindExpr>),
    /// `xsd:gMonth(value)` datatype conversion.
    CastGMonth(Box<BindExpr>),
    /// `xsd:gMonthDay(value)` datatype conversion.
    CastGMonthDay(Box<BindExpr>),
    /// `xsd:gYear(value)` datatype conversion.
    CastGYear(Box<BindExpr>),
    /// `xsd:gYearMonth(value)` datatype conversion.
    CastGYearMonth(Box<BindExpr>),
    /// `xsd:time(value)` datatype conversion.
    CastTime(Box<BindExpr>),
    /// `xsd:yearMonthDuration(value)` datatype conversion.
    CastYearMonthDuration(Box<BindExpr>),
    /// Great-circle distance from explicit coordinates; see [`GeographicDistance`].
    GeoDistance(GeographicDistance),
    /// Component construction with target-specific arity; see [`TemporalConstructor`].
    ConstructTemporal(TemporalConstructor),
    /// Similarity of two strings under the evaluator's selected embedding model.
    ///
    /// The evaluator owns string admission, model selection and revision,
    /// embedding resources, numerical evaluation and undefined-result policy.
    /// This expression records ordered operands; it neither embeds model data
    /// nor computes a score. A successful evaluation produces a 32-bit
    /// floating-point score in the interval `[-1, 1]`.
    /// Program identity includes the operands, not external model configuration;
    /// result caches must separately bind the evaluator context they depend on.
    /// Termination analysis conservatively treats the result as context-driven
    /// invention, even for constant operands: the IR cannot certify that an
    /// external model and its configuration remain unchanged across calls.
    SemanticSimilarity(Box<BindExpr>, Box<BindExpr>),
    /// RDF 1.2 triple-term construction or access; see [`TripleTermFunction`].
    TripleTermFunction(TripleTermFunction),
    /// `LANGDIR(value)` — the base direction of a literal, or an empty string if
    /// it has none. An operand that is no literal makes the result undefined.
    LangDir(Box<BindExpr>),
    /// `STRLANGDIR(lexical, language, direction)` — construct a literal with a
    /// language tag and a base direction. The evaluator checks the operands.
    StrLangDir {
        /// The lexical form.
        lexical: Box<BindExpr>,
        /// The language tag.
        language: Box<BindExpr>,
        /// The base direction, `ltr` or `rtl`.
        direction: Box<BindExpr>,
    },
}
