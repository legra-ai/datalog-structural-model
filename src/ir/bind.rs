//! `BIND(expr AS ?var)` expression tree.

use std::collections::BTreeSet;

use super::filter::BuiltinFilter;
use super::symbols::VariableSymbol;
use super::term::Term;

/// Expression carried by a
/// [`Literal::Bind`](super::literal::Literal::Bind) body literal.
///
/// Represents identity assignment, arithmetic, strings, casts, and date/time
/// operations over terms and nested expressions. Variables are resolved by
/// the evaluator against its current binding.
///
/// This model validates variable scope and records exact operation
/// requirements. It does not parse constant payloads or evaluate expressions.
/// The selected evaluator owns supported datatypes, numeric promotion,
/// literal encoding, and undefined-result handling. Representing an operation
/// does not certify that an evaluator implements it.
///
/// An undefined operand is an expression result. Enclosing operations can
/// select, propagate or handle it according to their contract. This IR does
/// not discard a rule candidate or choose the evaluator's top-level BIND policy.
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
    /// `STRBEFORE(value, needle)` — substring before the first match.
    /// Under [SPARQL string semantics], operands must be compatible string
    /// literals; incompatible operands make the expression undefined. A match
    /// retains the first literal's kind and metadata. An empty needle matches
    /// at the start, producing an empty literal of that same kind. A missing
    /// match produces an empty plain literal instead.
    ///
    /// Operand classification and literal metadata representation belong to
    /// the selected evaluator; this model does not evaluate string payloads.
    ///
    /// [SPARQL string semantics]: https://www.w3.org/TR/sparql11-query/#func-strbefore
    StrBefore(Box<BindExpr>, Box<BindExpr>),
    /// `STRAFTER(value, needle)` — substring after the first match.
    /// Uses the same operand compatibility and result-kind rules as
    /// [`Self::StrBefore`]. An empty needle matches at the start and returns
    /// the full first string, retaining its kind and metadata. A missing
    /// match produces an empty plain literal.
    ///
    /// See [SPARQL STRAFTER](https://www.w3.org/TR/sparql11-query/#func-strafter).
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
    /// `IRI(value)` — IRI construction or conversion. The evaluator owns
    /// admissible source terms, IRI validation and output representation.
    Iri(Box<BindExpr>),
    /// Deterministic blank-node construction from a string seed.
    /// Equal seeds name the same blank node across rule firings within one
    /// materialization scope. The evaluator owns seed validation, scope
    /// separation and result encoding.
    /// This differs from [SPARQL `BNODE(string)`](https://www.w3.org/TR/sparql11-query/#func-bnode),
    /// whose identities are scoped to individual solution mappings.
    /// Per-call allocation needs its own generator contract; it must not
    /// silently replace this deterministic operation.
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
}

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
            | Self::StrLang(lhs, rhs) => {
                lhs.collect_variables(out);
                rhs.collect_variables(out);
            }
            Self::Neg(inner)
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
            | Self::Datatype(inner)
            | Self::CastBoolean(inner)
            | Self::CastDateTime(inner)
            | Self::BNode(inner) => inner.collect_variables(out),
            Self::If {
                condition,
                then_branch,
                else_branch,
            } => {
                condition.collect_variables(out);
                then_branch.collect_variables(out);
                else_branch.collect_variables(out);
            }
            Self::Now => {}
            Self::Boolean(filter) => {
                filter.visit_operands(&mut |operand| operand.collect_variables(out));
            }
            Self::Concat(parts) | Self::Coalesce(parts) => {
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
