//! Context-free term invariants shared by constructors and checked decoding.
use super::{Atom, ConstantSymbol, GroundAtom, GroundTerm, Term};
use crate::error_code::ErrorCode;
use crate::limits::ValidationLimits;
use std::{error::Error, fmt};

/// Invalid term structure, independent of variable binding or rule position.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub enum TermShapeError {
    /// A structured term exceeds the supported nesting depth.
    TripleTermNestingExceeded {
        /// Observed nesting depth.
        depth: usize,
        /// Supported maximum depth.
        limit: usize,
    },
    /// A Skolem argument is neither a variable nor a constant.
    InvalidSkolemArguments,
}
impl fmt::Display for TermShapeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TripleTermNestingExceeded { depth, limit } => {
                write!(f, "triple term depth {depth} exceeds limit {limit}")
            }
            Self::InvalidSkolemArguments => {
                f.write_str("Skolem arguments must be variables or constants")
            }
        }
    }
}
impl Error for TermShapeError {}
impl TermShapeError {
    /// Code of [`Self::TripleTermNestingExceeded`].
    pub const CODE_TRIPLE_TERM_NESTING_EXCEEDED: ErrorCode =
        ErrorCode::new("triple-term-nesting-exceeded");
    /// Code of [`Self::InvalidSkolemArguments`].
    pub const CODE_INVALID_SKOLEM_ARGUMENTS: ErrorCode = ErrorCode::new("invalid-skolem-arguments");
    /// Stable kebab-case code of this variant.
    #[must_use]
    pub fn code(&self) -> ErrorCode {
        match self {
            Self::TripleTermNestingExceeded { .. } => Self::CODE_TRIPLE_TERM_NESTING_EXCEEDED,
            Self::InvalidSkolemArguments => Self::CODE_INVALID_SKOLEM_ARGUMENTS,
        }
    }
}
impl Term {
    /// Construct a structured term with checked nesting and Skolem arguments.
    /// # Errors
    /// Rejects excessive nesting or invalid nested Skolem arguments.
    pub fn try_triple_term(atom: Atom) -> Result<Self, TermShapeError> {
        Self::TripleTerm(Box::new(atom)).into_checked()
    }
    /// Construct a deterministic head term with flat arguments.
    /// # Errors
    /// Rejects arguments other than variables and constants.
    pub fn try_skolem(name: ConstantSymbol, args: Vec<Self>) -> Result<Self, TermShapeError> {
        Self::Skolem { name, args }.into_checked()
    }
    pub(super) fn into_checked(self) -> Result<Self, TermShapeError> {
        match self.validate_structure() {
            Ok(()) => Ok(self),
            Err(error) => {
                self.discard_rejected();
                Err(error)
            }
        }
    }

    pub(super) fn discard_rejected(self) {
        // bounded: owned nodes of this finite rejected term, never facts.
        let mut pending = vec![self];
        while let Some(term) = pending.pop() {
            match term {
                Self::TripleTerm(atom) => pending.extend(atom.terms),
                Self::Skolem { args, .. } => pending.extend(args),
                Self::Variable(_) | Self::Constant(_) => {}
            }
        }
    }

    /// Check context-free structure under the standard
    /// [`ValidationLimits`]. Rule-position and binding checks require
    /// [`super::Program::validate`].
    /// # Errors
    /// Rejects excessive triple depth or non-flat Skolem arguments.
    pub fn validate_structure(&self) -> Result<(), TermShapeError> {
        self.validate_structure_within(&ValidationLimits::standard())
    }
    /// Check context-free structure under explicit `limits`.
    /// # Errors
    /// Rejects triple depth beyond `limits` or non-flat Skolem arguments.
    pub fn validate_structure_within(
        &self,
        limits: &ValidationLimits,
    ) -> Result<(), TermShapeError> {
        self.validate_node_structure_within(limits)?;
        // The root's maximum depth bounds every descendant triple term.
        // Only Skolem argument shape remains to check below it.
        // bounded: pending nodes in this finite authored term, never facts.
        let mut pending = vec![self];
        while let Some(term) = pending.pop() {
            match term {
                Self::TripleTerm(atom) => pending.extend(atom.terms.iter().rev()),
                Self::Skolem { .. } => term.validate_node_structure_within(limits)?,
                Self::Variable(_) | Self::Constant(_) => {}
            }
        }
        Ok(())
    }

    /// Check this node without attributing a descendant's defect to it.
    pub(super) fn validate_node_structure_within(
        &self,
        limits: &ValidationLimits,
    ) -> Result<(), TermShapeError> {
        let depth = self.nesting_depth();
        let limit = limits.triple_term_nesting();
        if depth > limit {
            return Err(TermShapeError::TripleTermNestingExceeded { depth, limit });
        }
        match self {
            Self::Variable(_) | Self::Constant(_) | Self::TripleTerm(_) => {}
            Self::Skolem { args, .. } => {
                if args
                    .iter()
                    .any(|term| !matches!(term, Self::Variable(_) | Self::Constant(_)))
                {
                    return Err(TermShapeError::InvalidSkolemArguments);
                }
            }
        }
        Ok(())
    }
}
impl GroundTerm {
    fn nesting_depth(&self) -> usize {
        // bounded: pending nodes in this finite authored ground term, never facts.
        let mut pending = vec![(self, 0_usize)];
        let mut maximum = 0;
        while let Some((term, depth)) = pending.pop() {
            if let Self::TripleTerm(atom) = term {
                let depth = depth + 1;
                maximum = maximum.max(depth);
                pending.extend(atom.args.iter().map(|term| (term, depth)));
            }
        }
        maximum
    }
    /// Construct a grounded structured term with checked nesting.
    /// # Errors
    /// Rejects excessive triple-term nesting.
    pub fn try_triple_term(atom: GroundAtom) -> Result<Self, TermShapeError> {
        Self::TripleTerm(Box::new(atom)).into_checked()
    }
    pub(super) fn into_checked(self) -> Result<Self, TermShapeError> {
        match self.validate_structure() {
            Ok(()) => Ok(self),
            Err(error) => {
                // bounded: owned nodes of this finite rejected ground term, never facts.
                let mut pending = vec![self];
                while let Some(term) = pending.pop() {
                    if let Self::TripleTerm(atom) = term {
                        pending.extend(atom.args);
                    }
                }
                Err(error)
            }
        }
    }

    /// Check the standard nesting invariant used before grounding a program.
    /// # Errors
    /// Rejects excessive triple-term nesting.
    pub fn validate_structure(&self) -> Result<(), TermShapeError> {
        self.validate_structure_within(&ValidationLimits::standard())
    }
    /// Check triple-term nesting under explicit `limits`.
    /// # Errors
    /// Rejects triple-term nesting beyond `limits`.
    pub fn validate_structure_within(
        &self,
        limits: &ValidationLimits,
    ) -> Result<(), TermShapeError> {
        let depth = self.nesting_depth();
        let limit = limits.triple_term_nesting();
        if depth > limit {
            return Err(TermShapeError::TripleTermNestingExceeded { depth, limit });
        }
        Ok(())
    }
}
