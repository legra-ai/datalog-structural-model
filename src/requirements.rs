//! Exhaustive nested feature discovery, independent of evaluation.
use crate::ir::walk::Visitor;
use crate::{
    AggregateComputation, BindExpr, DatalogCapabilities, DatalogFeature, FilterKind, Literal,
    Program, Term,
};
#[derive(Default)]
struct Requirements(DatalogCapabilities);
impl Visitor for Requirements {
    fn term(&mut self, term: &Term) {
        match term {
            Term::Variable(_) | Term::Constant(_) => {}
            Term::TripleTerm(_) => self.0.insert(DatalogFeature::TripleTerms),
            Term::Skolem { .. } => self.0.insert(DatalogFeature::SkolemGeneration),
        }
    }
    fn binding(&mut self, expr: &BindExpr) {
        self.0.insert(DatalogFeature::Binding(expr.kind()));
    }
    fn filter(&mut self, kind: FilterKind) {
        self.0.insert(DatalogFeature::Filter(kind));
    }
    fn literal(&mut self, literal: &Literal) {
        match literal {
            Literal::Negative(_) => self.0.insert(DatalogFeature::StratifiedNegation),
            Literal::Aggregate(aggregate) => {
                self.0.insert(DatalogFeature::AggregateGroups);
                if matches!(
                    aggregate.grouping,
                    crate::AggregateGrouping::Global {
                        empty: crate::EmptyGroupPolicy::Emit
                    }
                ) {
                    self.0.insert(DatalogFeature::EmptyGlobalGroup);
                }
                for binding in &aggregate.bindings {
                    self.0.insert(DatalogFeature::AggregateMode(binding.mode));
                    self.0.insert(match &binding.computation {
                        AggregateComputation::Fold { aggregator, .. } => {
                            DatalogFeature::Aggregate(*aggregator)
                        }
                        AggregateComputation::Keyed { aggregator, .. } => {
                            DatalogFeature::KeyedAggregate(*aggregator)
                        }
                        AggregateComputation::Percentile { aggregator, .. } => {
                            DatalogFeature::PercentileAggregate(*aggregator)
                        }
                        AggregateComputation::CountRows { multiplicity } => {
                            DatalogFeature::RowCount(*multiplicity)
                        }
                        AggregateComputation::CountTuple { multiplicity, .. } => {
                            DatalogFeature::TupleCount(*multiplicity)
                        }
                        AggregateComputation::GroupConcat { multiplicity, .. } => {
                            DatalogFeature::GroupConcat(*multiplicity)
                        }
                    });
                }
            }
            Literal::Positive(_) | Literal::Filter(_) | Literal::Bind { .. } => {}
        }
    }
}
impl Program {
    /// Discover every required language feature, including inside aggregate scopes.
    /// This inspects authored structure and does not validate or execute it.
    #[must_use]
    pub fn required_capabilities(&self) -> DatalogCapabilities {
        let mut requirements = Requirements::default();
        for rule in &self.rules {
            rule.walk(&mut requirements);
            if let Some(feature) = rule.head_form().required_feature() {
                requirements.0.insert(feature);
            }
        }
        requirements.0
    }
}
