//! Typed aggregate operand arities and exact computations.
use super::keyed_aggregate::KeyedAggregator;
use super::{Aggregator, BindExpr, VariableSymbol};
use std::collections::BTreeSet;

/// A fold whose input arity is fixed by its computation form.
/// Operands retain scalar evaluation context inside the aggregate scope.
#[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum AggregateComputation {
    /// Fold one expression over the inner bindings.
    Fold {
        /// Exact function and input multiplicity.
        aggregator: Aggregator,
        /// Input expression, evaluated in the inner scope.
        input: BindExpr,
    },
    /// Select a key extremum, then select a value extremum among its ties.
    /// Payload and key expressions must remain separate: evaluating a fallible
    /// payload must not remove rows before the key selection.
    Keyed {
        /// Exact paired function and input multiplicity.
        aggregator: KeyedAggregator,
        /// Value expression returned through the selected value extremum.
        value: BindExpr,
        /// Key expression used to select the candidate rows.
        key: BindExpr,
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
        match self {
            Self::Fold { input, .. } => [Some(input), None],
            Self::Keyed { value, key, .. } => [Some(value), Some(key)],
        }
        .into_iter()
        .flatten()
    }
}
