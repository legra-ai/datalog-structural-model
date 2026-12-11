//! Datalog intermediate representation.

mod aggregate;
mod aggregate_computation;
mod aggregate_contract;
mod atom;
mod bind;
mod equality_mode;
mod error;
mod filter;
mod ground;
mod head;
mod keyed_aggregate;
mod literal;
mod program;
mod rule;
mod serde_input;
mod structural_term;
mod symbol_serde;
mod symbols;
mod term;
mod term_shape;
pub(crate) mod walk;

#[cfg(test)]
mod tests;

pub use aggregate::{
    AggregateBinding, AggregateBody, AggregateFunction, AggregateMultiplicity, Aggregator,
};
pub use aggregate_computation::AggregateComputation;
pub use atom::Atom;
pub use bind::BindExpr;
pub use equality_mode::EqualityMode;
pub use error::ProgramValidationError;
pub use filter::BuiltinFilter;
pub use ground::{GroundAtom, GroundTerm};
pub use head::{
    EmptyHeadCollection, ExistentialVariables, HeadCollectionKind, HeadConjunction,
    HeadDisjunction, HeadForm, RuleHead,
};
pub use keyed_aggregate::{KeyedAggregateFunction, KeyedAggregator};
pub use literal::Literal;
pub use program::Program;
pub use rule::Rule;
pub use symbols::{ConstantSymbol, PredicateSymbol, VariableSymbol};
pub use term::Term;

pub use structural_term::TermShapeError;

pub use aggregate_contract::{
    AggregateContractError, AggregateGrouping, AggregateMode, CountTuple, EmptyGroupPolicy,
    GroupKeys, Percentile, PercentileAggregator, PercentileFunction,
};
