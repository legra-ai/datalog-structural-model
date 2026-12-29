//! Exact predicate identities and their expression mapping.
use crate::BuiltinFilter;

/// An operation represented by [`BuiltinFilter`], independent of evaluator support.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[non_exhaustive]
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
    /// Test for an integer-family literal datatype.
    IsInteger,
    /// Test for the exact decimal literal datatype.
    IsDecimal,
    /// Observe whether an operand produces a defined value.
    Bound,
    /// Membership of a value among ordered candidates.
    In,
    /// Non-membership of a value among ordered candidates.
    NotIn,
    /// Test for an RDF 1.2 triple term.
    IsTriple,
    /// Test for a literal with a language tag.
    HasLang,
    /// Test for a literal with a base direction.
    HasLangDir,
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
        Self::IsInteger,
        Self::IsDecimal,
        Self::Bound,
        Self::In,
        Self::NotIn,
        Self::IsTriple,
        Self::HasLang,
        Self::HasLangDir,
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
            Self::IsInteger(..) => FilterKind::IsInteger,
            Self::IsDecimal(..) => FilterKind::IsDecimal,
            Self::Bound(..) => FilterKind::Bound,
            Self::In { .. } => FilterKind::In,
            Self::NotIn { .. } => FilterKind::NotIn,
            Self::IsTriple(..) => FilterKind::IsTriple,
            Self::HasLang(..) => FilterKind::HasLang,
            Self::HasLangDir(..) => FilterKind::HasLangDir,
        }
    }
}
