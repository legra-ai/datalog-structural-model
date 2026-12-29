//! Typed aggregate operand arities and exact computations.
use super::keyed_aggregate::KeyedAggregator;
use super::{
    AggregateMultiplicity, Aggregator, BindExpr, CountTuple, Percentile, PercentileAggregator,
    VariableSymbol,
};
use std::collections::BTreeSet;

/// A fold whose input arity is fixed by its computation form.
/// Operands retain scalar evaluation context inside the aggregate scope.
#[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub enum AggregateComputation {
    /// Fold one expression over the inner bindings.
    Fold {
        /// Exact function and input multiplicity.
        aggregator: Aggregator,
        /// Input expression, evaluated in the inner scope.
        input: BindExpr,
    },
    /// Select a key extremum, then select a value among its ties.
    /// Payload and key expressions must remain separate: evaluating a fallible
    /// payload must not remove rows before the key selection.
    Keyed {
        /// Exact paired function and input multiplicity.
        aggregator: KeyedAggregator,
        /// Value expression selected by the requested extrema or sampling function.
        value: BindExpr,
        /// Key expression used to select the candidate rows.
        key: BindExpr,
    },
    /// Parameterized exact percentile selection.
    Percentile {
        /// Selection method and multiplicity.
        aggregator: PercentileAggregator,
        /// Scalar input in the inner scope.
        input: BindExpr,
        /// Exact, canonical unit-interval parameter.
        percentile: Percentile,
    },
    /// Count complete inner bindings, including every local variable for DISTINCT.
    CountRows {
        /// Whether to eliminate duplicate complete bindings.
        multiplicity: AggregateMultiplicity,
    },
    /// Count evaluated expression tuples under the evaluator's definedness contract.
    CountTuple {
        /// Whether to eliminate duplicate evaluated tuples.
        multiplicity: AggregateMultiplicity,
        /// At least two operands, evaluated in the inner scope without hoisting.
        inputs: CountTuple,
    },
    /// Concatenate input strings using authored separator text and the result's
    /// processing mode. The evaluator owns string admission and result encoding.
    GroupConcat {
        /// Whether to eliminate duplicate input values before concatenation.
        multiplicity: AggregateMultiplicity,
        /// Scalar input evaluated in the inner aggregate scope.
        input: BindExpr,
        /// Exact separator text, including an empty separator. Source-language
        /// adapters must make any language-specific default explicit here.
        separator: String,
    },
}
impl AggregateComputation {
    /// All operand variables, local to the aggregate's inner scope.
    #[must_use]
    pub fn variables(&self) -> BTreeSet<VariableSymbol> {
        // bounded: variables of one finite authored aggregate computation.
        self.operands().flat_map(BindExpr::variables).collect()
    }
    pub(crate) fn operands(&self) -> impl Iterator<Item = &BindExpr> {
        let (prefix, tail): ([Option<&BindExpr>; 2], &[BindExpr]) = match self {
            Self::Fold { input, .. }
            | Self::Percentile { input, .. }
            | Self::GroupConcat { input, .. } => ([Some(input), None], &[]),
            Self::Keyed { value, key, .. } => ([Some(value), Some(key)], &[]),
            Self::CountRows { .. } => ([None, None], &[]),
            Self::CountTuple { inputs, .. } => ([None, None], inputs.as_slice()),
        };
        prefix.into_iter().flatten().chain(tail)
    }
}
