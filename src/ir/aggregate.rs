//! Aggregation IR for extension.
//!
//! Datalog with aggregation extends pure Datalog by allowing a
//! body literal that folds a set of inner bindings into a single
//! aggregate value, optionally grouped by a chosen set of
//! variables. The aggregate result is bound to a fresh variable
//! that downstream body literals (and the rule head) can consume.
//!
//! This module defines the IR data types only:
//! [`Aggregator`] (the exact aggregate vocabulary) and
//! [`AggregateBody`] (an aggregation sub-query). The
//! corresponding body-literal variant is
//! [`Literal::Aggregate`],
//! and rule-level safety analysis is in
//! [`Rule::unsafe_aggregate_variables`](super::rule::Rule::unsafe_aggregate_variables).
//!
//! **Stratification**: an aggregation depends on the *complete*
//! extension of its inner predicates, so each predicate referenced
//! from the aggregate's inner body forms a polarity-bearing
//! dependency edge analogous to a negative literal — those
//! predicates must sit in a strictly lower stratum than the
//! rule's head predicate.

use std::collections::BTreeSet;

use super::literal::Literal;
use super::symbols::VariableSymbol;

/// Input multiplicity of an aggregate operation.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
pub enum AggregateMultiplicity {
    /// Retain each input value for every matching inner binding.
    All,
    /// Eliminate duplicate input values before folding the group.
    Distinct,
}

/// The aggregate function, independent of input multiplicity.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
pub enum AggregateFunction {
    /// Number of input values.
    Count,
    /// Numeric sum of input values.
    Sum,
    /// Minimum input value.
    Min,
    /// Maximum input value.
    Max,
    /// Arithmetic mean of input values.
    Avg,
    /// Numeric product of input values.
    Product,
    /// Number of inputs equal to the minimum input value.
    CountMin,
    /// Number of inputs equal to the maximum input value.
    CountMax,
}

/// An exact aggregate operation, including input multiplicity.
///
/// The first five variants retain the Postcard tags and canonical digest
/// meanings of the original vocabulary. JSON names are explicit; unqualified
/// legacy names are rejected. This vocabulary declares no evaluator support.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[serde(deny_unknown_fields)]
pub enum Aggregator {
    /// Count distinct input values.
    CountDistinct,
    /// Sum all input values, retaining duplicates.
    SumAll,
    /// Minimum over all input values.
    MinAll,
    /// Maximum over all input values.
    MaxAll,
    /// Arithmetic mean over all input values.
    AvgAll,
    /// Count every input value, retaining duplicates.
    CountAll,
    /// Sum distinct input values.
    SumDistinct,
    /// Minimum over distinct input values.
    MinDistinct,
    /// Maximum over distinct input values.
    MaxDistinct,
    /// Arithmetic mean over distinct input values.
    AvgDistinct,
    /// Numeric product of all input values, retaining duplicates.
    /// Numeric types and undefined-result handling belong to the evaluator.
    ProductAll,
    /// Numeric product after eliminating duplicate input values.
    /// Distinctness follows the evaluator's input-value identity contract.
    ProductDistinct,
    /// Count all inputs equal to the minimum under the evaluator's ordering.
    CountMinAll,
    /// Count distinct inputs equal to the minimum under the evaluator's ordering.
    CountMinDistinct,
    /// Count all inputs equal to the maximum under the evaluator's ordering.
    CountMaxAll,
    /// Count distinct inputs equal to the maximum under the evaluator's ordering.
    CountMaxDistinct,
}

impl Aggregator {
    /// Every exact operation, in declaration order.
    pub const ALL: &'static [Self] = &[
        Self::CountDistinct,
        Self::SumAll,
        Self::MinAll,
        Self::MaxAll,
        Self::AvgAll,
        Self::CountAll,
        Self::SumDistinct,
        Self::MinDistinct,
        Self::MaxDistinct,
        Self::AvgDistinct,
        Self::ProductAll,
        Self::ProductDistinct,
        Self::CountMinAll,
        Self::CountMinDistinct,
        Self::CountMaxAll,
        Self::CountMaxDistinct,
    ];

    /// Select an exact function and multiplicity combination.
    #[must_use]
    pub const fn new(function: AggregateFunction, multiplicity: AggregateMultiplicity) -> Self {
        match (function, multiplicity) {
            (AggregateFunction::Count, AggregateMultiplicity::All) => Self::CountAll,
            (AggregateFunction::Count, AggregateMultiplicity::Distinct) => Self::CountDistinct,
            (AggregateFunction::Sum, AggregateMultiplicity::All) => Self::SumAll,
            (AggregateFunction::Sum, AggregateMultiplicity::Distinct) => Self::SumDistinct,
            (AggregateFunction::Min, AggregateMultiplicity::All) => Self::MinAll,
            (AggregateFunction::Min, AggregateMultiplicity::Distinct) => Self::MinDistinct,
            (AggregateFunction::Max, AggregateMultiplicity::All) => Self::MaxAll,
            (AggregateFunction::Max, AggregateMultiplicity::Distinct) => Self::MaxDistinct,
            (AggregateFunction::Avg, AggregateMultiplicity::All) => Self::AvgAll,
            (AggregateFunction::Avg, AggregateMultiplicity::Distinct) => Self::AvgDistinct,
            (AggregateFunction::Product, AggregateMultiplicity::All) => Self::ProductAll,
            (AggregateFunction::Product, AggregateMultiplicity::Distinct) => Self::ProductDistinct,
            (AggregateFunction::CountMin, AggregateMultiplicity::All) => Self::CountMinAll,
            (AggregateFunction::CountMin, AggregateMultiplicity::Distinct) => {
                Self::CountMinDistinct
            }
            (AggregateFunction::CountMax, AggregateMultiplicity::All) => Self::CountMaxAll,
            (AggregateFunction::CountMax, AggregateMultiplicity::Distinct) => {
                Self::CountMaxDistinct
            }
        }
    }

    /// The function selected by this operation.
    #[must_use]
    pub const fn function(self) -> AggregateFunction {
        match self {
            Self::CountAll | Self::CountDistinct => AggregateFunction::Count,
            Self::SumAll | Self::SumDistinct => AggregateFunction::Sum,
            Self::MinAll | Self::MinDistinct => AggregateFunction::Min,
            Self::MaxAll | Self::MaxDistinct => AggregateFunction::Max,
            Self::AvgAll | Self::AvgDistinct => AggregateFunction::Avg,
            Self::ProductAll | Self::ProductDistinct => AggregateFunction::Product,
            Self::CountMinAll | Self::CountMinDistinct => AggregateFunction::CountMin,
            Self::CountMaxAll | Self::CountMaxDistinct => AggregateFunction::CountMax,
        }
    }

    /// Whether this operation retains or eliminates duplicate input values.
    #[must_use]
    pub const fn multiplicity(self) -> AggregateMultiplicity {
        match self {
            Self::CountAll
            | Self::SumAll
            | Self::MinAll
            | Self::MaxAll
            | Self::AvgAll
            | Self::ProductAll
            | Self::CountMinAll
            | Self::CountMaxAll => AggregateMultiplicity::All,
            Self::CountDistinct
            | Self::SumDistinct
            | Self::MinDistinct
            | Self::MaxDistinct
            | Self::AvgDistinct
            | Self::ProductDistinct
            | Self::CountMinDistinct
            | Self::CountMaxDistinct => AggregateMultiplicity::Distinct,
        }
    }

    /// Canonical uppercase diagnostic name, including a DISTINCT qualifier.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::CountAll => "COUNT",
            Self::CountDistinct => "COUNT DISTINCT",
            Self::SumAll => "SUM",
            Self::SumDistinct => "SUM DISTINCT",
            Self::MinAll => "MIN",
            Self::MinDistinct => "MIN DISTINCT",
            Self::MaxAll => "MAX",
            Self::MaxDistinct => "MAX DISTINCT",
            Self::AvgAll => "AVG",
            Self::AvgDistinct => "AVG DISTINCT",
            Self::ProductAll => "PRODUCT",
            Self::ProductDistinct => "PRODUCT DISTINCT",
            Self::CountMinAll => "COUNT_MIN",
            Self::CountMinDistinct => "COUNT_MIN DISTINCT",
            Self::CountMaxAll => "COUNT_MAX",
            Self::CountMaxDistinct => "COUNT_MAX DISTINCT",
        }
    }
}

/// An aggregation sub-query inside a rule body.
///
/// Semantically equivalent to a SPARQL `Group { ... } over { ... }`
/// projection: evaluate `inner_body` as a sub-query, group the
/// results by `group_by`, fold each group's `input_var` values
/// with `aggregator`, and bind the per-group result to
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
/// remains local unless `input_var` is also a grouping key. Concretely:
///
/// - `group_by` and `input_var` MUST be bound by some positive atom or `BIND`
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
/// [`super::error::ProgramValidationError::NestedAggregateInInnerBody`].
#[derive(Clone, Debug, Eq, Hash, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AggregateBody {
    /// The variable that receives the per-group aggregate
    /// result.
    pub result_var: VariableSymbol,
    /// Which aggregator to apply.
    pub aggregator: Aggregator,
    /// The variable whose values are folded into the aggregate
    /// (the "input expression" in SPARQL terms).
    pub input_var: VariableSymbol,
    /// Group-by keys. The aggregator runs once per distinct
    /// tuple of `group_by` values; an empty `group_by`
    /// collapses every inner-body binding into a single group.
    pub group_by: Vec<VariableSymbol>,
    /// Literals forming the aggregation's inner sub-query.
    /// Accepts [`Literal::Positive`], [`Literal::Negative`],
    /// [`Literal::Filter`], and [`Literal::Bind`] under the
    /// per-kind safety rules. Nested
    /// [`Literal::Aggregate`] is rejected at validation time.
    pub inner_body: Vec<Literal>,
}

impl AggregateBody {
    /// Variables bound by the inner body — every variable a
    /// positive inner atom binds, plus every `BIND`'s output
    /// variable. Used by safety analysis to verify that
    /// `input_var` and `group_by` are sourced from the inner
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
        let mut out: BTreeSet<VariableSymbol> = self.group_by.iter().cloned().collect();
        out.insert(self.result_var.clone());
        out
    }

    /// Returns `true` when the inner body contains a nested
    /// `Literal::Aggregate`. Nested aggregates are rejected as
    /// [`super::error::ProgramValidationError::NestedAggregateInInnerBody`].
    #[must_use]
    pub fn contains_nested_aggregate(&self) -> bool {
        self.inner_body
            .iter()
            .any(|lit| matches!(lit, Literal::Aggregate(_)))
    }
}
