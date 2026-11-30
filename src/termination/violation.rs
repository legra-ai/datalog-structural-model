//! [`TerminationViolation`] — the cyclic special edge that defeats a criterion.

use std::{error::Error, fmt};

use super::criterion::{LawVersion, TerminationCriterion};
use super::edge::{ArgumentPosition, SpecialEdge};
use crate::EqualityMode;
use crate::error_code::ErrorCode;

/// A value-inventing edge whose endpoints share a strongly connected
/// component of the position graph, so a recursive program can keep
/// inventing values. This defeats the criterion; it does not prove that
/// every evaluation diverges.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TerminationViolation {
    #[serde(deserialize_with = "super::criterion::deserialize_current_law")]
    law_version: LawVersion,
    equality_mode: EqualityMode,
    criterion: TerminationCriterion,
    edge: Box<SpecialEdge>,
    // bounded: positions of one component of the finite program.
    component: Vec<ArgumentPosition>,
}

impl TerminationViolation {
    pub(super) fn new(
        criterion: TerminationCriterion,
        equality_mode: EqualityMode,
        edge: SpecialEdge,
        mut component: Vec<ArgumentPosition>,
    ) -> Self {
        component.sort();
        Self {
            law_version: criterion.law_version(),
            equality_mode,
            criterion,
            edge: Box::new(edge),
            component,
        }
    }

    /// The equality regime under which this violation was produced.
    #[must_use]
    pub fn equality_mode(&self) -> EqualityMode {
        self.equality_mode
    }

    /// The law that produced this violation. Decoding requires the current law.
    #[must_use]
    pub fn law_version(&self) -> LawVersion {
        self.law_version
    }

    /// The criterion that was not met.
    #[must_use]
    pub fn criterion(&self) -> TerminationCriterion {
        self.criterion
    }

    /// The first cyclic special edge in canonical order.
    #[must_use]
    pub fn edge(&self) -> &SpecialEdge {
        &self.edge
    }

    /// Positions of the edge's strongly connected component, sorted.
    #[must_use]
    pub fn component(&self) -> &[ArgumentPosition] {
        &self.component
    }

    /// Code of every violation of [`TerminationCriterion::WeaklyAcyclic`].
    pub const CODE_NOT_WEAKLY_ACYCLIC: ErrorCode = ErrorCode::new("not-weakly-acyclic");

    /// Stable kebab-case code of this violation.
    #[must_use]
    pub fn code(&self) -> ErrorCode {
        match self.criterion {
            TerminationCriterion::WeaklyAcyclic => Self::CODE_NOT_WEAKLY_ACYCLIC,
        }
    }
}

impl fmt::Display for TerminationViolation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[{}] {} {} ({:?} equality) is not met: {} lies on a cycle through positions ",
            self.code(),
            self.criterion.label(),
            self.law_version,
            self.equality_mode,
            self.edge
        )?;
        for (index, position) in self.component.iter().enumerate() {
            if index > 0 {
                f.write_str("; ")?;
            }
            position.fmt(f)?;
        }
        Ok(())
    }
}

impl Error for TerminationViolation {}
