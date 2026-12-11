//! Aggregate scope and grouping descriptors.
use crate::ir::{AggregateComputation, AggregateGrouping, AggregateMode, Literal, VariableSymbol};
use std::collections::BTreeSet;
/// An aggregation sub-query inside a rule body.
///
/// Semantically equivalent to a SPARQL `Group { ... } over { ... }`
/// projection: evaluate `inner_body` as a sub-query, group the
/// results by `group_by`, evaluate `computation` in each group, and bind the per-group result to
/// `result_var`. The aggregate then participates in the outer
/// rule body as if `result_var` were produced by a positive
/// atom that ranges over the per-group results.
///
/// # Variable scoping
///
/// `inner_body` is its own scope: positive atoms and `BIND`
/// outputs inside the inner body bind variables that are visible
/// only within the aggregation. Only `group_by` and the computed
/// `result_var` are exported to the outer rule. The input value
/// remains local unless its variable is also a grouping key. Concretely:
///
/// - `group_by` and every computation operand variable MUST be bound by some positive atom or `BIND`
///   inside `inner_body`.
/// - `result_var` MUST be fresh relative to outer positive-atom variables,
///   outer `BIND` outputs, earlier aggregate exports, and this aggregate's
///   grouping keys. It may appear in the head and in literals that consume the
///   aggregate result. Inner-only variable names may be reused for the result.
///
/// # Inner-body literal kinds
///
/// `inner_body` accepts the same four literal kinds the outer
/// rule body accepts — [`Literal::Positive`], [`Literal::Negative`],
/// [`Literal::Filter`], and [`Literal::Bind`] — under the usual
/// safety rules (negated atoms and filter expressions reference
/// only inner-body-bound variables; `BIND` expressions reference
/// inner-positive variables anywhere in the inner body or earlier inner
/// `BIND` outputs, and bind a fresh variable).
/// Nested aggregates inside an aggregate's inner body are rejected
/// at validation time as
/// [`crate::ProgramValidationError::NestedAggregateInInnerBody`].
#[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AggregateBody {
    /// The variable that receives the per-group aggregate
    /// result.
    pub result_var: VariableSymbol,
    /// Typed unary or paired expression computation in the inner scope.
    pub computation: AggregateComputation,
    /// Explicit processing order, interpreted by the evaluator's value contract.
    pub mode: AggregateMode,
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
    /// the freshly-bound `result_var` plus every key the
    /// outer rule groups by. The outer-scope view of an
    /// aggregate body literal.
    #[must_use]
    pub fn exported_variables(&self) -> BTreeSet<VariableSymbol> {
        let mut out: BTreeSet<VariableSymbol> = self.group_by().iter().cloned().collect();
        out.insert(self.result_var.clone());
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
