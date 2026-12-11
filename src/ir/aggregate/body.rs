//! Aggregate scope and grouping descriptors.
use crate::ir::{AggregateBinding, AggregateGrouping, Literal, VariableSymbol};
use std::collections::BTreeSet;
/// One shared inner scope and grouping context with zero or more result bindings.
///
/// Evaluate `inner_body` once as a sub-query, group its rows, and evaluate every
/// binding over each group with its own processing mode. Export only grouping
/// keys and result targets. Zero bindings projects the group keys; a global group
/// projects an empty tuple with the explicit empty-group policy.
///
/// Every computation reads only inner-bound variables, never another result
/// binding. Result targets must be distinct and fresh against outer positive
/// variables, outer bindings, earlier aggregate exports and this group's keys.
/// Inner-only names remain scoped and may be reused as outer result names.
/// Nested aggregates are rejected. The evaluator owns grouping, ordering, value
/// algorithms and undefined-result handling; this model never materializes rows.
#[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AggregateBody {
    /// Ordered result bindings evaluated over the same group. May be empty.
    // bounded: bindings of one finite authored rule, never input rows.
    pub bindings: Vec<AggregateBinding>,
    /// Explicit global-empty-group behavior or nonempty grouping keys.
    pub grouping: AggregateGrouping,
    /// Literals forming the aggregation's inner sub-query.
    /// Accepts [`Literal::Positive`], [`Literal::Negative`],
    /// [`Literal::Filter`], and [`Literal::Bind`] under the
    /// per-kind safety rules. Nested
    /// [`Literal::Aggregate`] is rejected at validation time.
    pub inner_body: Vec<Literal>,
}

impl AggregateBody {
    /// Borrow grouping variables; a global group has no keys.
    #[must_use]
    pub fn group_by(&self) -> &[VariableSymbol] {
        self.grouping.variables()
    }

    /// Variables bound by the inner body — every variable a
    /// positive inner atom binds, plus every `BIND`'s output
    /// variable. Used by safety analysis to verify that
    /// computation operand variables and `group_by` are sourced from the inner
    /// body and that inner negation / filter / bind references
    /// stay within the inner scope.
    #[must_use]
    pub fn inner_bound_variables(&self) -> BTreeSet<VariableSymbol> {
        let mut out = BTreeSet::new();
        for lit in &self.inner_body {
            match lit {
                Literal::Positive(atom) => out.extend(atom.variables()),
                Literal::Bind { var, .. } => {
                    out.insert(var.clone());
                }
                Literal::Negative(_) | Literal::Filter(_) | Literal::Aggregate(_) => {}
            }
        }
        out
    }

    /// Variables this aggregate exposes to the outer rule body:
    /// all freshly-bound result targets plus every key the
    /// outer rule groups by. The outer-scope view of an
    /// aggregate body literal.
    #[must_use]
    pub fn exported_variables(&self) -> BTreeSet<VariableSymbol> {
        let mut out: BTreeSet<VariableSymbol> = self.group_by().iter().cloned().collect();
        out.extend(
            self.bindings
                .iter()
                .map(|binding| binding.result_var.clone()),
        );
        out
    }

    /// Returns `true` when the inner body contains a nested
    /// `Literal::Aggregate`. Nested aggregates are rejected as
    /// [`crate::ProgramValidationError::NestedAggregateInInnerBody`].
    #[must_use]
    pub fn contains_nested_aggregate(&self) -> bool {
        self.inner_body
            .iter()
            .any(|lit| matches!(lit, Literal::Aggregate(_)))
    }
}
