//! One result of a shared aggregate grouping context.
use crate::{AggregateComputation, AggregateMode, VariableSymbol};
/// One target, computation and processing mode, evaluated over its group's rows.
#[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AggregateBinding {
    /// The outer-scope result target, distinct from the group's other targets.
    pub result_var: VariableSymbol,
    /// An expression computation over inner-scope bindings.
    pub computation: AggregateComputation,
    /// Processing order selected independently for this result.
    pub mode: AggregateMode,
}
