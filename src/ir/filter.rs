//! Built-in filter expressions guarding rule-body candidate
//! bindings.

use std::collections::BTreeSet;

use super::symbols::VariableSymbol;
use super::term::Term;

/// Built-in filter expression.
///
/// Carries comparisons, string tests and Boolean compositors. Operands
/// default to [`Term`]; Boolean binding expressions select
/// [`super::bind::BindExpr`] operands to retain nested scalar contexts.
/// The evaluator resolves operands and computes true, false or an undefined
/// result under its selected value and Boolean contracts.
/// A body [`super::literal::Literal::Filter`] retains only candidates whose
/// complete filter evaluates to true. Undefined intermediate results compose
/// within the filter tree; they do not independently discard the candidate.
///
/// This model validates variable scope and records exact filter requirements.
/// It does not compare values or classify RDF terms. The selected evaluator
/// owns term identity, datatype-aware ordering, lexical extraction, regular
/// expressions, and undefined-result handling. Representing a filter does not
/// certify that an evaluator implements it.
#[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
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
    /// `STRSTARTS(haystack, needle)` — string-prefix test. The evaluator
    /// owns compatible operand datatypes, admissible term kinds and lexical
    /// extraction.
    StrStarts(Operand, Operand),
    /// `STRENDS(haystack, needle)` — string-suffix test under the same
    /// evaluator-owned operand contract as [`Self::StrStarts`].
    StrEnds(Operand, Operand),
    /// `CONTAINS(haystack, needle)` — substring membership under the same
    /// evaluator-owned operand contract as [`Self::StrStarts`].
    Contains(Operand, Operand),
    /// `REGEX(value, pattern, flags?)` — regular-expression predicate. The
    /// evaluator owns pattern syntax, supported flags, operand compatibility and
    /// undefined-result handling. The model does not compile patterns or select
    /// a regex implementation. The final body-filter result determines admission.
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
    /// Exact identity of the two resolved terms in the evaluator's term model.
    /// Value coercion and numeric promotion do not establish term identity.
    /// RDF adapters implement the `sameTerm` contract; the evaluator owns
    /// literal representation, blank-node scope and equality-mode handling.
    /// This IR neither decodes constant payloads nor implements comparison.
    SameTerm(Operand, Operand),
    /// Test whether a resolved literal has an integer-family datatype.
    /// The evaluator owns term classification and supported integer datatypes;
    /// this predicate does not convert the operand to an integer.
    IsInteger(Operand),
    /// Test whether a resolved literal has the exact `xsd:decimal` datatype,
    /// independently of integer-family classification or numeric coercion.
    /// The evaluator owns term classification and undefined-result handling.
    IsDecimal(Operand),
    /// Observe one operand result: true for any defined value (including false,
    /// zero or a non-Boolean value), and false for an undefined result.
    /// No Boolean coercion is performed. All referenced variables still obey
    /// static rule-scope checks. Language-level undefinedness is distinct from
    /// operational failure: evaluators must propagate operational errors.
    /// This model declares the observation without evaluating its operand.
    Bound(Operand),
    /// `value IN (c1, ..., cn)` — membership of one resolved value among an
    /// ordered candidate list, with SPARQL 1.1 `IN` semantics: true when
    /// `value = ci` holds for some candidate, false when every comparison is
    /// false, and otherwise undefined. An empty list yields false.
    ///
    /// The evaluator owns value equality, comparison order, short-circuiting
    /// and undefined-result handling. The model retains candidate order and
    /// duplicates; it neither compares values nor normalizes the list.
    In {
        /// The tested value.
        value: Operand,
        /// Ordered candidates; may be empty.
        candidates: Vec<Operand>,
    },
    /// `value NOT IN (c1, ..., cn)` — the complement of [`Self::In`] under
    /// SPARQL 1.1 `NOT IN` semantics: true when `value != ci` holds for every
    /// candidate, false when some comparison is true, and otherwise undefined.
    /// An empty list yields true. The evaluator owns the same contracts as
    /// [`Self::In`].
    NotIn {
        /// The tested value.
        value: Operand,
        /// Ordered candidates; may be empty.
        candidates: Vec<Operand>,
    },
    /// `isTRIPLE(?x)` — true when `?x` resolves to an RDF 1.2 triple term
    /// under the evaluator's RDF term classification.
    IsTriple(Operand),
    /// `hasLANG(?x)` — true when `?x` resolves to a literal with a language tag,
    /// also if it has a base direction, and false for every other term.
    HasLang(Operand),
    /// `hasLANGDIR(?x)` — true when `?x` resolves to a literal with a base
    /// direction, and false for every other term.
    HasLangDir(Operand),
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
    pub(crate) fn visit_operands<'a>(&'a self, visit: &mut impl FnMut(&'a Operand)) {
        // bounded: pending filters in this finite authored expression.
        let mut pending = vec![self];
        while let Some(filter) = pending.pop() {
            match filter {
                Self::Eq(a, b)
                | Self::SameTerm(a, b)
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
                Self::IsIri(t)
                | Self::IsLiteral(t)
                | Self::IsBlank(t)
                | Self::IsNumeric(t)
                | Self::IsInteger(t)
                | Self::IsDecimal(t)
                | Self::IsTriple(t)
                | Self::HasLang(t)
                | Self::HasLangDir(t)
                | Self::Bound(t) => visit(t),
                Self::And(lhs, rhs) | Self::Or(lhs, rhs) => {
                    pending.push(rhs.as_ref());
                    pending.push(lhs.as_ref());
                }
                Self::Not(inner) => pending.push(inner.as_ref()),
                Self::In { value, candidates } | Self::NotIn { value, candidates } => {
                    visit(value);
                    for candidate in candidates {
                        visit(candidate);
                    }
                }
            }
        }
    }
    pub(super) fn discard_with(self, mut discard: impl FnMut(Operand)) {
        // bounded: owned filters in this finite rejected expression.
        let mut pending = vec![self];
        while let Some(filter) = pending.pop() {
            match filter {
                Self::Eq(a, b)
                | Self::SameTerm(a, b)
                | Self::Ne(a, b)
                | Self::Lt(a, b)
                | Self::Le(a, b)
                | Self::Gt(a, b)
                | Self::Ge(a, b)
                | Self::StrStarts(a, b)
                | Self::StrEnds(a, b)
                | Self::Contains(a, b)
                | Self::LangMatches(a, b) => {
                    discard(a);
                    discard(b);
                }
                Self::RegexMatch {
                    value,
                    pattern,
                    flags,
                } => {
                    discard(value);
                    discard(pattern);
                    if let Some(flags) = flags {
                        discard(flags);
                    }
                }
                Self::IsIri(t)
                | Self::IsLiteral(t)
                | Self::IsBlank(t)
                | Self::IsNumeric(t)
                | Self::IsInteger(t)
                | Self::IsDecimal(t)
                | Self::IsTriple(t)
                | Self::HasLang(t)
                | Self::HasLangDir(t)
                | Self::Bound(t) => discard(t),
                Self::And(lhs, rhs) | Self::Or(lhs, rhs) => {
                    pending.push(*rhs);
                    pending.push(*lhs);
                }
                Self::Not(inner) => pending.push(*inner),
                Self::In { value, candidates } | Self::NotIn { value, candidates } => {
                    discard(value);
                    for candidate in candidates {
                        discard(candidate);
                    }
                }
            }
        }
    }
}
