//! Finite sets of explicitly supported Datalog language features.
use crate::{
    AggregateMode, AggregateMultiplicity, Aggregator, BindingKind, FilterKind, HeadForm,
    KeyedAggregator, PercentileAggregator,
};
use std::collections::BTreeSet;

/// A language feature required by a rule program.
/// Positive flat atoms require no extension capabilities.
#[derive(
    Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize, serde::Deserialize,
)]
#[non_exhaustive]
pub enum DatalogFeature {
    /// Stratified negation-as-failure.
    StratifiedNegation,
    /// Structured triple terms in rule arguments.
    TripleTerms,
    /// Deterministic head-only Skolem generation.
    SkolemGeneration,
    /// An exact built-in filter operation.
    Filter(FilterKind),
    /// An exact built-in binding operation.
    Binding(BindingKind),
    /// An exact aggregation operation.
    Aggregate(Aggregator),
    /// Heads that conjoin several atoms.
    ConjunctiveHeads,
    /// Heads that quantify variables existentially.
    ExistentialHeads,
    /// Heads that disjoin several conjunctions.
    DisjunctiveHeads,
    /// Falsum heads: inconsistency constraints.
    InconsistencyConstraints,
    /// An exact paired value/key aggregate operation.
    KeyedAggregate(KeyedAggregator),
    /// An explicit aggregate processing-order contract.
    AggregateMode(AggregateMode),
    /// An exact parameterized percentile operation.
    PercentileAggregate(PercentileAggregator),
    /// Count complete inner bindings with the selected multiplicity.
    RowCount(AggregateMultiplicity),
    /// Count defined expression tuples with the selected multiplicity.
    TupleCount(AggregateMultiplicity),
    /// Compute an aggregate over an empty global group.
    EmptyGlobalGroup,
    /// One shared grouping scope with zero or more independently-modeled results.
    AggregateGroups,
    /// String concatenation with an explicit separator and input multiplicity.
    GroupConcat(AggregateMultiplicity),
}

/// Language feature set. This describes a contract; it does not certify an engine.
#[derive(Clone, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct DatalogCapabilities(BTreeSet<DatalogFeature>);
impl DatalogCapabilities {
    /// Pure positive Datalog over flat terms, with no extension operations.
    #[must_use]
    pub fn positive() -> Self {
        Self::default()
    }
    /// Declare one additional supported feature.
    #[must_use]
    pub fn with(mut self, feature: DatalogFeature) -> Self {
        self.0.insert(feature);
        self
    }
    /// Inspect one exact feature.
    #[must_use]
    pub fn contains(&self, feature: &DatalogFeature) -> bool {
        self.0.contains(feature)
    }
    /// Inspect features in stable structural order.
    pub fn iter(&self) -> impl Iterator<Item = &DatalogFeature> {
        self.0.iter()
    }
    /// All features representable by this model, without claiming engine support.
    #[must_use]
    pub fn all_model_features() -> Self {
        let mut result = Self::positive()
            .with(DatalogFeature::StratifiedNegation)
            .with(DatalogFeature::TripleTerms)
            .with(DatalogFeature::SkolemGeneration);
        for form in HeadForm::ALL {
            if let Some(feature) = form.required_feature() {
                result.0.insert(feature);
            }
        }
        for kind in FilterKind::ALL {
            result.0.insert(DatalogFeature::Filter(*kind));
        }
        for kind in BindingKind::ALL {
            result.0.insert(DatalogFeature::Binding(*kind));
        }
        for &kind in Aggregator::ALL {
            result.0.insert(DatalogFeature::Aggregate(kind));
        }
        for &kind in KeyedAggregator::ALL {
            result.0.insert(DatalogFeature::KeyedAggregate(kind));
        }
        for &mode in AggregateMode::ALL {
            result.0.insert(DatalogFeature::AggregateMode(mode));
        }
        for &aggregator in PercentileAggregator::ALL {
            result
                .0
                .insert(DatalogFeature::PercentileAggregate(aggregator));
        }
        for multiplicity in [AggregateMultiplicity::All, AggregateMultiplicity::Distinct] {
            result.0.insert(DatalogFeature::RowCount(multiplicity));
            result.0.insert(DatalogFeature::TupleCount(multiplicity));
            result.0.insert(DatalogFeature::GroupConcat(multiplicity));
        }
        result.0.insert(DatalogFeature::EmptyGlobalGroup);
        result.0.insert(DatalogFeature::AggregateGroups);
        result
    }
    pub(crate) fn insert(&mut self, feature: DatalogFeature) {
        self.0.insert(feature);
    }
    pub(crate) fn missing_from(&self, supported: &Self) -> Self {
        Self(self.0.difference(&supported.0).copied().collect())
    }
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}
