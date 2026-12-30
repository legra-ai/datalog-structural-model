//! RDF 1.2 triple-term construction and component access over scalar operands.
use super::BindExpr;
use crate::BindingKind;

/// SPARQL 1.2 triple-term functions over scalar operands.
///
/// [`Self::Triple`] constructs an RDF 1.2 triple term from ordered
/// subject, predicate and object expressions. [`Self::Subject`],
/// [`Self::Predicate`] and [`Self::Object`] return one component of a triple
/// term. Under SPARQL 1.2, construction is undefined when the subject is not
/// an IRI or blank node, the predicate is not an IRI, or the object is not an
/// RDF term; each accessor is undefined when its operand is not a triple term.
///
/// The selected evaluator owns RDF term classification, triple-term encoding
/// and identity, blank-node scope and undefined-result handling. These
/// operations produce evaluator values; they are distinct from the authored
/// structural [`super::Term::TripleTerm`], whose adapter convention this model
/// does not apply to computed values. This model neither constructs nor
/// decomposes terms. Termination analysis treats a constructed or extracted
/// value like any other `BIND` result over its operand variables.
#[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub enum TripleTermFunction {
    /// `TRIPLE(subject, predicate, object)` — construct a triple term.
    Triple {
        /// The subject expression.
        subject: Box<BindExpr>,
        /// The predicate expression.
        predicate: Box<BindExpr>,
        /// The object expression.
        object: Box<BindExpr>,
    },
    /// `SUBJECT(triple)` — the subject of a triple term.
    Subject(Box<BindExpr>),
    /// `PREDICATE(triple)` — the predicate of a triple term.
    Predicate(Box<BindExpr>),
    /// `OBJECT(triple)` — the object of a triple term.
    Object(Box<BindExpr>),
}

impl TripleTermFunction {
    /// Construct `TRIPLE(subject, predicate, object)`.
    #[must_use]
    pub fn triple(subject: BindExpr, predicate: BindExpr, object: BindExpr) -> Self {
        Self::Triple {
            subject: Box::new(subject),
            predicate: Box::new(predicate),
            object: Box::new(object),
        }
    }

    /// This function's exact operation identity.
    #[must_use]
    pub fn kind(&self) -> BindingKind {
        match self {
            Self::Triple { .. } => BindingKind::Triple,
            Self::Subject(..) => BindingKind::Subject,
            Self::Predicate(..) => BindingKind::Predicate,
            Self::Object(..) => BindingKind::Object,
        }
    }

    pub(crate) fn operands(&self) -> impl Iterator<Item = &BindExpr> {
        // bounded: at most three declared operands in structural order.
        let operands: [Option<&BindExpr>; 3] = match self {
            Self::Triple {
                subject,
                predicate,
                object,
            } => [Some(subject), Some(predicate), Some(object)],
            Self::Subject(triple) | Self::Predicate(triple) | Self::Object(triple) => {
                [Some(triple), None, None]
            }
        };
        operands.into_iter().flatten()
    }

    pub(crate) fn into_operands(self) -> impl Iterator<Item = BindExpr> {
        // bounded: at most three declared operands in structural order.
        let operands: [Option<BindExpr>; 3] = match self {
            Self::Triple {
                subject,
                predicate,
                object,
            } => [Some(*subject), Some(*predicate), Some(*object)],
            Self::Subject(triple) | Self::Predicate(triple) | Self::Object(triple) => {
                [Some(*triple), None, None]
            }
        };
        operands.into_iter().flatten()
    }
}
