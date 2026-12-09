//! Built-in filter expressions guarding rule-body candidate
//! bindings.

use std::collections::BTreeSet;

use super::symbols::VariableSymbol;
use super::term::Term;

/// Built-in filter expression.
///
/// Defaults to comparisons / string tests over Datalog
/// [`Term`]s plus boolean compositors. Boolean binding expressions select
/// [`super::bind::BindExpr`] operands to retain nested scalar evaluation contexts. The evaluator substitutes
/// each variable with its bound constant from the current
/// candidate binding and then evaluates the test; bindings that
/// fail to substitute (variable not bound), encounter a malformed
/// regex pattern, or evaluate to anything other than `true` are
/// dropped from the frontier.
///
/// This model validates variable scope and records exact filter requirements.
/// It does not compare values or classify RDF terms. The selected evaluator
/// owns term identity, datatype-aware ordering, lexical extraction, regular
/// expressions, and undefined-result handling. Representing a filter does not
/// certify that an evaluator implements it.
#[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum BuiltinFilter<Operand = Term> {
    /// `lhs = rhs` — equality of constants.
    Eq(Operand, Operand),
    /// `lhs != rhs` — inequality of constants.
    Ne(Operand, Operand),
    /// `lhs < rhs` — less-than under the evaluator's value ordering.
    Lt(Operand, Operand),
    /// `lhs <= rhs` — less-than-or-equal under the evaluator's value ordering.
    Le(Operand, Operand),
    /// `lhs > rhs` — greater-than under the evaluator's value ordering.
    Gt(Operand, Operand),
    /// `lhs >= rhs` — greater-than-or-equal under the evaluator's value ordering.
    Ge(Operand, Operand),
    /// `STRSTARTS(haystack, needle)` — `haystack` begins with
    /// `needle` over the **lexical form** of each argument. Plain
    /// literals (`"Alice"`), `xsd:string`-typed literals
    /// (`"Alice"^^xsd:string`), and bare IRI constants all
    /// compare against their bare-string representation, so the
    /// match is insensitive to datatype framing.
    StrStarts(Operand, Operand),
    /// `STRENDS(haystack, needle)` — `haystack` ends with
    /// `needle` over the lexical form of each argument. Same
    /// datatype-insensitivity as [`Self::StrStarts`].
    StrEnds(Operand, Operand),
    /// `CONTAINS(haystack, needle)` — `haystack` contains
    /// `needle` somewhere in the lexical form. Same
    /// datatype-insensitivity as [`Self::StrStarts`].
    Contains(Operand, Operand),
    /// `REGEX(value, pattern, flags?)` — `value` matches the
    /// `regex::Regex` compiled from `pattern` (and the optional
    /// `flags`), comparing against `value`'s lexical form (same
    /// datatype-insensitivity as [`Self::StrStarts`]). Supported
    /// flags follow the SPARQL subset that maps to the
    /// [`regex` crate]'s `(?…)` inline modifiers: `i`
    /// (case-insensitive), `m` (multi-line), `s`
    /// (dot-matches-newline), `x` (ignore whitespace inside the
    /// pattern). A compile failure or unsupported flag is treated
    /// as "undefined for the current binding" — the candidate is
    /// dropped, matching the SPARQL "type error → not true"
    /// framing.
    ///
    /// [`regex` crate]: https://docs.rs/regex
    RegexMatch {
        /// The string value to match against.
        value: Operand,
        /// The regular expression pattern.
        pattern: Operand,
        /// Optional flags string (e.g. `"i"`, `"im"`).
        flags: Option<Operand>,
    },
    /// `isIRI(?x)` — true when `?x` resolves to an IRI under the
    /// term-kind classification in the evaluator’s RDF term classification.
    IsIri(Operand),
    /// `isLiteral(?x)` — true when `?x` resolves to a literal.
    IsLiteral(Operand),
    /// `isBlank(?x)` — true when `?x` resolves to a blank node.
    IsBlank(Operand),
    /// `isNumeric(?x)` — true when `?x` resolves to a literal
    /// whose datatype IRI is recognized as numeric by
    /// the evaluator’s numeric datatype classification.
    IsNumeric(Operand),
    /// `LANGMATCHES(language-tag, language-range)` — RFC 4647
    /// basic-range matching over the lexical form of both
    /// arguments. The wildcard range `"*"` matches any non-empty
    /// tag; otherwise the range matches the tag when the tag's
    /// initial subtags (split on `-`) match the range's subtags
    /// case-insensitively.
    ///
    /// Arguments may include a variable bound by [`crate::BindExpr::Lang`].
    /// The evaluator owns lexical extraction from its term representation.
    LangMatches(Operand, Operand),
    /// `lhs && rhs` — logical conjunction of two filters.
    And(Box<BuiltinFilter<Operand>>, Box<BuiltinFilter<Operand>>),
    /// `lhs || rhs` — logical disjunction of two filters.
    Or(Box<BuiltinFilter<Operand>>, Box<BuiltinFilter<Operand>>),
    /// `!inner` — logical negation.
    Not(Box<BuiltinFilter<Operand>>),
}

impl BuiltinFilter {
    /// All variables referenced anywhere inside the filter
    /// expression. Used by safety analysis to require that every
    /// such variable is bound by some positive body atom.
    #[must_use]
    pub fn variables(&self) -> BTreeSet<VariableSymbol> {
        let mut out = BTreeSet::new();
        self.visit_operands(&mut |term| term.collect_variables(&mut out));
        out
    }
}

impl<Operand> BuiltinFilter<Operand> {
    /// Visit operands in authored order without changing Boolean evaluation.
    pub(crate) fn visit_operands(&self, visit: &mut impl FnMut(&Operand)) {
        match self {
            Self::Eq(a, b)
            | Self::Ne(a, b)
            | Self::Lt(a, b)
            | Self::Le(a, b)
            | Self::Gt(a, b)
            | Self::Ge(a, b)
            | Self::StrStarts(a, b)
            | Self::StrEnds(a, b)
            | Self::Contains(a, b)
            | Self::LangMatches(a, b) => {
                visit(a);
                visit(b);
            }
            Self::RegexMatch {
                value,
                pattern,
                flags,
            } => {
                visit(value);
                visit(pattern);
                if let Some(flags) = flags {
                    visit(flags);
                }
            }
            Self::IsIri(t) | Self::IsLiteral(t) | Self::IsBlank(t) | Self::IsNumeric(t) => visit(t),
            Self::And(lhs, rhs) | Self::Or(lhs, rhs) => {
                lhs.visit_operands(visit);
                rhs.visit_operands(visit);
            }
            Self::Not(inner) => inner.visit_operands(visit),
        }
    }
}
