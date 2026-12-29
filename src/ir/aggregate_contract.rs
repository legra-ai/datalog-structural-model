//! Checked aggregate configuration values, independent of execution.
use super::{BindExpr, VariableSymbol};
use crate::ErrorCode;
use std::{error::Error, fmt};

/// Processing-order contract for a group. The evaluator may stream or spill.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[non_exhaustive]
pub enum AggregateMode {
    /// Use a repeatable order under the evaluator's value-ordering contract.
    Stable,
    /// Process values in producer order; order-sensitive results may vary.
    Relaxed,
}
impl AggregateMode {
    /// All processing-order contracts.
    pub const ALL: &'static [Self] = &[Self::Stable, Self::Relaxed];
}
/// Whether a global grouping exists when the inner relation has no rows.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[non_exhaustive]
pub enum EmptyGroupPolicy {
    /// No global group and no aggregate result.
    Omit,
    /// Compute once over an empty global group; the function owns its result.
    Emit,
}
/// Authored grouping, with its empty-input behavior explicit.
#[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub enum AggregateGrouping {
    /// A single global group, with no grouping variables.
    Global {
        /// Empty-input behavior, selected by the source-language adapter.
        empty: EmptyGroupPolicy,
    },
    /// One group per observed key tuple. No input rows produce no key groups.
    Keys(GroupKeys),
}
impl AggregateGrouping {
    /// Grouping variables in authored order; none for a global group.
    #[must_use]
    pub fn variables(&self) -> &[VariableSymbol] {
        match self {
            Self::Global { .. } => &[],
            Self::Keys(keys) => keys.as_slice(),
        }
    }
}
/// Invalid aggregate configuration, rejected at construction and decoding.
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub enum AggregateContractError {
    /// A grouping-key list was empty.
    EmptyGroupKeys,
    /// A tuple count needs at least two operands; unary count uses a fold.
    TupleArity {
        /// Number of supplied operands.
        actual: usize,
    },
    /// The percentile is not a canonical exact decimal in the unit interval.
    InvalidPercentile,
}
impl AggregateContractError {
    /// Stable diagnostic code.
    #[must_use]
    pub const fn code(self) -> ErrorCode {
        match self {
            Self::EmptyGroupKeys => ErrorCode::new("empty-group-keys"),
            Self::TupleArity { .. } => ErrorCode::new("count-tuple-arity"),
            Self::InvalidPercentile => ErrorCode::new("invalid-percentile"),
        }
    }
}
impl fmt::Display for AggregateContractError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyGroupKeys => f.write_str("grouping keys must not be empty"),
            Self::TupleArity { actual } => {
                write!(f, "tuple count needs at least two operands, got {actual}")
            }
            Self::InvalidPercentile => {
                f.write_str("percentile must be a canonical decimal in [0,1]")
            }
        }
    }
}
impl Error for AggregateContractError {}
/// Nonempty grouping keys in authored order. Repeated names retain their slots.
#[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "Vec<VariableSymbol>", into = "Vec<VariableSymbol>")]
// bounded: grouping variables in one authored aggregate.
pub struct GroupKeys(Vec<VariableSymbol>);
impl GroupKeys {
    /// Construct nonempty grouping keys.
    /// # Errors
    /// Rejects an empty list.
    pub fn try_new(keys: Vec<VariableSymbol>) -> Result<Self, AggregateContractError> {
        if keys.is_empty() {
            return Err(AggregateContractError::EmptyGroupKeys);
        }
        Ok(Self(keys))
    }
    /// Borrow the authored keys.
    #[must_use]
    pub fn as_slice(&self) -> &[VariableSymbol] {
        &self.0
    }
}
impl TryFrom<Vec<VariableSymbol>> for GroupKeys {
    type Error = AggregateContractError;
    fn try_from(value: Vec<VariableSymbol>) -> Result<Self, Self::Error> {
        Self::try_new(value)
    }
}
impl From<GroupKeys> for Vec<VariableSymbol> {
    fn from(value: GroupKeys) -> Self {
        value.0
    }
}
/// A tuple of at least two count operands; no relation rows are stored here.
#[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "Vec<BindExpr>", into = "Vec<BindExpr>")]
// bounded: expression operands of one authored count, never relation rows.
pub struct CountTuple(Vec<BindExpr>);
impl CountTuple {
    /// Construct a multiple-expression count input.
    /// # Errors
    /// Rejects fewer than two expressions.
    pub fn try_new(inputs: Vec<BindExpr>) -> Result<Self, AggregateContractError> {
        if inputs.len() < 2 {
            return Err(AggregateContractError::TupleArity {
                actual: inputs.len(),
            });
        }
        Ok(Self(inputs))
    }
    /// Borrow every operand in authored order.
    #[must_use]
    pub fn as_slice(&self) -> &[BindExpr] {
        &self.0
    }
}
impl TryFrom<Vec<BindExpr>> for CountTuple {
    type Error = AggregateContractError;
    fn try_from(value: Vec<BindExpr>) -> Result<Self, Self::Error> {
        Self::try_new(value)
    }
}
impl From<CountTuple> for Vec<BindExpr> {
    fn from(value: CountTuple) -> Self {
        value.0
    }
}
/// An exact canonical decimal probability, without a floating-point conversion.
/// Values are `0`, `1`, or `0.fraction` ending with a nonzero digit.
/// Adapters parse external datatype lexical forms before constructing this value.
#[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Percentile(String);
impl Percentile {
    /// Construct an exact canonical unit-interval value.
    /// # Errors
    /// Rejects noncanonical text or values outside `[0,1]`.
    pub fn try_new(value: impl Into<String>) -> Result<Self, AggregateContractError> {
        let value = value.into();
        let valid = value == "0"
            || value == "1"
            || value.strip_prefix("0.").is_some_and(|digits| {
                !digits.is_empty()
                    && digits.bytes().all(|c| c.is_ascii_digit())
                    && !digits.ends_with('0')
            });
        if !valid {
            return Err(AggregateContractError::InvalidPercentile);
        }
        Ok(Self(value))
    }
    /// Borrow the canonical exact decimal.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl TryFrom<String> for Percentile {
    type Error = AggregateContractError;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::try_new(value)
    }
}
impl From<Percentile> for String {
    fn from(value: Percentile) -> Self {
        value.0
    }
}
/// Percentile selection method, independent of input multiplicity.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[non_exhaustive]
pub enum PercentileFunction {
    /// Interpolate between ordered numeric values under the evaluator contract.
    Continuous,
    /// Select a ranked input value under the evaluator's discrete-rank contract.
    Discrete,
}
/// Exact percentile operation. Ordering, interpolation, rank conventions and
/// undefined inputs belong to the evaluator; the parameter is always exact.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[non_exhaustive]
pub enum PercentileAggregator {
    /// Continuous percentile, retaining duplicates.
    ContinuousAll,
    /// Continuous percentile after input-value deduplication.
    ContinuousDistinct,
    /// Discrete percentile, retaining duplicates.
    DiscreteAll,
    /// Discrete percentile after input-value deduplication.
    DiscreteDistinct,
}
impl PercentileAggregator {
    /// All exact percentile operations.
    pub const ALL: &'static [Self] = &[
        Self::ContinuousAll,
        Self::ContinuousDistinct,
        Self::DiscreteAll,
        Self::DiscreteDistinct,
    ];
    /// Select the exact function and multiplicity.
    #[must_use]
    pub const fn new(
        function: PercentileFunction,
        multiplicity: super::AggregateMultiplicity,
    ) -> Self {
        match (function, multiplicity) {
            (PercentileFunction::Continuous, super::AggregateMultiplicity::All) => {
                Self::ContinuousAll
            }
            (PercentileFunction::Continuous, super::AggregateMultiplicity::Distinct) => {
                Self::ContinuousDistinct
            }
            (PercentileFunction::Discrete, super::AggregateMultiplicity::All) => Self::DiscreteAll,
            (PercentileFunction::Discrete, super::AggregateMultiplicity::Distinct) => {
                Self::DiscreteDistinct
            }
        }
    }
    /// The selection method.
    #[must_use]
    pub const fn function(self) -> PercentileFunction {
        match self {
            Self::ContinuousAll | Self::ContinuousDistinct => PercentileFunction::Continuous,
            Self::DiscreteAll | Self::DiscreteDistinct => PercentileFunction::Discrete,
        }
    }
    /// The input multiplicity.
    #[must_use]
    pub const fn multiplicity(self) -> super::AggregateMultiplicity {
        match self {
            Self::ContinuousAll | Self::DiscreteAll => super::AggregateMultiplicity::All,
            Self::ContinuousDistinct | Self::DiscreteDistinct => {
                super::AggregateMultiplicity::Distinct
            }
        }
    }
}
