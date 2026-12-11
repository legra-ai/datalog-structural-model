//! `BIND(expr AS ?var)` expression tree.
//!
//! Mathematical forms declare operations without selecting numeric domains,
//! precision, promotion, value encoding or domain-error behavior. Those belong
//! to the evaluator. Scalar extrema additionally leave ordering and undefined
//! empty-input results to that contract; they do not fold relation groups.

mod variables;

use super::{filter::BuiltinFilter, term::Term, timezone::TimezoneAdjustment};

/// Expression carried by [`Literal::Bind`](super::literal::Literal::Bind).
///
/// Records identity, arithmetic, strings, casts and temporal operations over
/// terms and nested expressions; evaluators resolve variables from bindings.
/// Validates scope and exact requirements without parsing or evaluating payloads.
/// Evaluators own datatypes, promotion, encoding and undefined-result handling.
/// Representation does not certify execution. Undefined operands remain results
/// for enclosing operations to select, propagate or handle; this model neither
/// discards rule candidates nor selects the evaluator's top-level BIND policy.
#[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum BindExpr {
    /// Identity — bind the variable to the term itself (typically
    /// useful in the form `BIND(?x AS ?y)` for renaming).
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
    /// `ABS(numeric)` — absolute value under the selected numeric contract.
    /// An unsupported operand makes this expression undefined.
    Abs(Box<BindExpr>),
    /// `CEIL(numeric)` — smallest integer-valued result ≥ the input,
    /// preserving the input's SPARQL numeric datatype. For an
    /// `xsd:integer` input the value passes through unchanged. For
    /// an `xsd:decimal` input the lexical form is the integer
    /// ceiling (no fractional component) but the datatype stays
    /// `xsd:decimal` per SPARQL 1.1 §17.4.4.4.
    Ceil(Box<BindExpr>),
    /// `FLOOR(numeric)` — largest integer-valued result ≤ the input,
    /// preserving the input's SPARQL numeric datatype. Symmetric to
    /// [`Self::Ceil`].
    Floor(Box<BindExpr>),
    /// `ROUND(numeric)` — round half toward positive infinity
    /// (`XPath` `fn:round` semantics, matching SPARQL 1.1
    /// §17.4.4.6). Preserves the input's SPARQL numeric datatype.
    Round(Box<BindExpr>),
    /// `STR(value)` — string conversion. The selected evaluator owns
    /// admissible term kinds, lexical extraction and string-literal encoding.
    Str(Box<BindExpr>),
    /// `STRLEN(?x)` — number of Unicode scalar values in the
    /// lexical form. Result is an `xsd:integer` literal.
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
    /// `STRBEFORE(value, needle)` — substring of `value` before
    /// the first occurrence of `needle`. Per SPARQL 1.1: empty
    /// plain literal when `needle` is not found, and an empty
    /// plain literal when `needle` itself is empty.
    StrBefore(Box<BindExpr>, Box<BindExpr>),
    /// `STRAFTER(value, needle)` — substring of `value` after
    /// the first occurrence of `needle`. Per SPARQL 1.1: empty
    /// plain literal when `needle` is not found, and the full
    /// `value` when `needle` is empty.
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
    /// `xsd:integer(value)` — integer conversion. The evaluator owns accepted
    /// source values, precision, range, lexical validation and result encoding.
    /// The shared model records the conversion independently of a machine
    /// integer representation.
    CastInteger(Box<BindExpr>),
    /// `xsd:decimal(value)` — decimal conversion. Decimal representation,
    /// precision, lexical validation and output encoding belong to the evaluator.
    /// The shared model records the conversion independently of a decimal
    /// implementation.
    CastDecimal(Box<BindExpr>),
    /// `xsd:double(value)` — double conversion. The evaluator owns lexical
    /// validation, supported special values and undefined-result handling.
    CastDouble(Box<BindExpr>),
    /// `xsd:float(value)` — float conversion. The selected evaluator owns
    /// lexical validation, supported special values and result encoding.
    CastFloat(Box<BindExpr>),
    /// `xsd:string(value)` — string conversion under the selected evaluator
    /// contract. Undefined input handling remains evaluator-owned.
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
    /// `BNODE(?seed)` — construct a blank node deterministically
    /// from a string seed. Multiple calls with the same seed
    /// yield the same blank-node label, which matches SPARQL 1.1
    /// §17.4.2.4 "two calls with the same string return the same
    /// blank node within one solution sequence" and gives rules
    /// reproducible blank-node identity across firings. The
    /// Nullary generation is represented separately by [`Self::FreshBNode`],
    /// [`Self::Uuid`] and [`Self::StrUuid`]; those operations do not derive
    /// reproducible identities from this seed.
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
    /// `xsd:boolean(value)` — Boolean datatype conversion under the selected
    /// evaluator contract. This differs from effective Boolean value and from
    /// materializing a predicate result. The evaluator owns supported source
    /// datatypes, lexical validation and result encoding; undefined conversion
    /// remains inside its enclosing scalar expression.
    CastBoolean(Box<BindExpr>),
    /// `xsd:dateTime(value)` — date-time datatype conversion under the selected
    /// evaluator contract. The evaluator owns admissible source datatypes,
    /// lexical validation, timezone semantics and result encoding. This neither
    /// reads a clock nor chooses a timezone; undefined conversion remains in
    /// its enclosing scalar expression.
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
    /// Explicit target-timezone adjustment or local-value offset removal.
    /// See [`TimezoneAdjustment`] for operand and evaluator contracts.
    ToTimezone(TimezoneAdjustment),
    /// IRI construction with independent value and explicit base expressions.
    IriWithBase(Box<BindExpr>, Box<BindExpr>),
    /// String representation of arbitrary RDF terms, including blank nodes.
    TermString(Box<BindExpr>),
    /// XPath IRI-to-URI character escaping; does not validate IRI syntax.
    IriToUri(Box<BindExpr>),
    /// XPath HTML URI escaping; preserves printable ASCII, not markup escaping.
    EscapeHtmlUri(Box<BindExpr>),
}
